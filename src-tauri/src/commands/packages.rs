// The packages of the repository in use: what it holds, the check of the
// packages that are dropped on the window (whole folders too) and adding or
// removing them with reprepro. The indexes are signed once, at the end, and
// not after each package.

use super::run::{run, JobLogger};
use super::{appstream, gpg, publish, repos};
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::Emitter;
use tauri_plugin_dialog::DialogExt;

const READ_TIMEOUT: Duration = Duration::from_secs(20);
// A kernel image is about 90 MB: copying it into the pool takes a moment.
const INCLUDE_TIMEOUT: Duration = Duration::from_secs(300);
/// GitHub refuses any file above 100 MiB, in a push or through the API.
pub(crate) const GITHUB_FILE_LIMIT: u64 = 100 * 1024 * 1024;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RepoPackage {
    pub name: String,
    pub version: String,
    pub architecture: String,
    pub size: u64,
    /// The first line of the description.
    pub summary: String,
    /// The file in the pool, relative to the repository.
    #[serde(skip)]
    pub filename: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageList {
    pub repo: String,
    pub architectures: Vec<String>,
    pub packages: Vec<RepoPackage>,
}

/// Reads the Packages indexes of the repository, which reprepro writes in
/// dists/<codename>/<component>/binary-<arch>/. A package of the architecture
/// "all" is in the index of every architecture, and is listed once.
fn read_indexes(dir: &Path) -> Vec<RepoPackage> {
    let layout = repos::layout(dir);
    let mut seen: HashMap<(String, String), RepoPackage> = HashMap::new();
    for component in &layout.components {
        for arch in &layout.architectures {
            let file = dir.join("dists").join(&layout.codename).join(component).join(format!("binary-{arch}")).join("Packages");
            let Ok(text) = fs::read_to_string(file) else { continue };
            for stanza in text.split("\n\n") {
                let field = |name: &str| {
                    stanza.lines().find_map(|l| l.strip_prefix(&format!("{name}: "))).unwrap_or_default().trim().to_string()
                };
                let name = field("Package");
                if name.is_empty() {
                    continue;
                }
                let package = RepoPackage {
                    version: field("Version"),
                    architecture: field("Architecture"),
                    size: field("Size").parse().unwrap_or(0),
                    summary: field("Description"),
                    filename: field("Filename"),
                    name,
                };
                seen.entry((package.name.clone(), package.architecture.clone())).or_insert(package);
            }
        }
    }
    let mut packages: Vec<RepoPackage> = seen.into_values().collect();
    packages.sort_by(|a, b| a.name.cmp(&b.name).then(a.architecture.cmp(&b.architecture)));
    packages
}

#[tauri::command(async)]
pub fn list_packages() -> Result<PackageList, String> {
    let repo = repos::active()?;
    let dir = PathBuf::from(&repo.dir);
    Ok(PackageList { architectures: repos::layout(&dir).architectures, packages: read_indexes(&dir), repo: repo.name })
}

/// The order of two Debian versions, as dpkg sees it.
fn compare_versions(a: &str, b: &str) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    let less = run("dpkg", &["--compare-versions", a, "lt", b], None, None, READ_TIMEOUT).map(|r| r.ok).unwrap_or(false);
    if less {
        return Ordering::Less;
    }
    let equal = run("dpkg", &["--compare-versions", a, "eq", b], None, None, READ_TIMEOUT).map(|r| r.ok).unwrap_or(false);
    if equal {
        Ordering::Equal
    } else {
        Ordering::Greater
    }
}

/// A kernel image or headers package of Soplos, told into its kind, its variant
/// and its release: `linux-image-7.3.7-zen1-soplos-zen-v4` is
/// ("image", "soplos-zen-v4", "7.3.7-zen1"). The release is read from the name
/// and not from the version of the package, which in these kernels is a plain
/// "1" for all of them. The patch level of Zen (`zen1`) goes with the release,
/// so a newer one of the same variant is told by it. The channel (`lts`, `rc`,
/// `eol`) is part of the name after `soplos`, so each channel is a variant of
/// its own and never competes with the others. Anything not named like this (a package of Debian,
/// an application) is None, and is never touched.
pub(crate) fn kernel_variant(name: &str) -> Option<(&'static str, String, String)> {
    let (kind, rest) = match (name.strip_prefix("linux-image-"), name.strip_prefix("linux-headers-")) {
        (Some(rest), _) => ("image", rest),
        (_, Some(rest)) => ("headers", rest),
        _ => return None,
    };
    let mut parts = rest.split('-');
    let version = parts.next()?;
    let numbers: Vec<&str> = version.split('.').collect();
    if !(2..=3).contains(&numbers.len()) || numbers.iter().any(|n| n.is_empty() || !n.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    let zen_tag = |part: &str| part.strip_prefix("zen").is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    let tail: Vec<&str> = parts.collect();
    let index = tail.iter().take_while(|part| zen_tag(*part)).count();
    if tail.get(index) != Some(&"soplos") {
        return None;
    }
    let release = std::iter::once(version).chain(tail[..index].iter().copied()).collect::<Vec<&str>>().join("-");
    Some((kind, tail[index..].join("-"), release))
}

/// Of the names of the packages of a distribution, the kernels that a newer
/// one of the same variant leaves behind: the image and the headers of 7.3.6
/// when 7.3.7 is there. Only a release strictly lower than the newest of its
/// variant goes; an equal one stays.
pub(crate) fn old_kernels(names: &[String]) -> Vec<String> {
    let mut newest: HashMap<(&'static str, String), String> = HashMap::new();
    for name in names {
        let Some((kind, variant, release)) = kernel_variant(name) else { continue };
        let key = (kind, variant);
        let better = match newest.get(&key) {
            Some(best) => compare_versions(&release, best) == Ordering::Greater,
            None => true,
        };
        if better {
            newest.insert(key, release);
        }
    }
    let mut old: Vec<String> = names
        .iter()
        .filter(|name| {
            let Some((kind, variant, release)) = kernel_variant(name) else { return false };
            newest.get(&(kind, variant)).is_some_and(|best| compare_versions(&release, best) == Ordering::Less)
        })
        .cloned()
        .collect();
    old.sort();
    old.dedup();
    old
}

/// The names of the packages reprepro holds in a distribution, once each. It
/// is asked to reprepro and not read from the indexes, which are not exported
/// until the end of a job.
fn reprepro_names(dir_text: &str, codename: &str) -> Result<Vec<String>, String> {
    let r = run("reprepro", &["-b", dir_text, "list", codename], None, None, READ_TIMEOUT)?;
    if !r.ok {
        return Err(r.error("reprepro"));
    }
    let mut found: Vec<String> = Vec::new();
    for line in r.stdout.lines() {
        // "stable|main|amd64: linux-image-7.3.7-soplos-v1 1"
        let Some((_, entry)) = line.split_once(": ") else { continue };
        let Some(name) = entry.split_whitespace().next() else { continue };
        if !found.iter().any(|n| n == name) {
            found.push(name.to_string());
        }
    }
    Ok(found)
}

/// After kernels come in: takes out of the distribution the older kernels of
/// each variant, the image and the headers (the metapackage keeps its name and
/// is replaced by reprepro itself). One call to reprepro, and the indexes are
/// exported once afterwards, with the rest of the job. Returns what it took out.
pub(crate) fn retire_old_kernels(dir: &Path, codename: &str) -> Result<Vec<String>, String> {
    let dir_text = dir.to_string_lossy().to_string();
    let old = old_kernels(&reprepro_names(&dir_text, codename)?);
    if old.is_empty() {
        return Ok(old);
    }
    let mut args = vec!["-b", dir_text.as_str(), "--export=silent-never", "remove", codename];
    args.extend(old.iter().map(String::as_str));
    let r = run("reprepro", &args, None, None, INCLUDE_TIMEOUT)?;
    if !r.ok {
        return Err(r.error("reprepro"));
    }
    Ok(old)
}

/// The .deb files inside the folders and files given, in every subfolder, for
/// the Send page. Unlike scan_packages it needs no repository: whoever sends a
/// proposal may have none (a collaborator of the team), and nothing is compared
/// with what a repository has.
#[tauri::command]
pub fn find_debs(paths: Vec<String>) -> Vec<String> {
    let mut found: Vec<(PathBuf, String)> = Vec::new();
    for path in &paths {
        collect_debs(Path::new(path), "", &mut found);
    }
    let mut debs: Vec<String> = found.into_iter().map(|(path, _)| path.to_string_lossy().to_string()).collect();
    debs.sort();
    debs.dedup();
    debs
}

/// Every .deb inside `path` (or `path` itself), with the folder it sits in,
/// written from the name of the dropped folder: "7.3.4/V1".
pub(crate) fn collect_debs(path: &Path, root_label: &str, out: &mut Vec<(PathBuf, String)>) {
    if path.is_file() {
        if path.extension().is_some_and(|x| x == "deb") {
            out.push((path.to_path_buf(), root_label.to_string()));
        }
        return;
    }
    let Ok(entries) = fs::read_dir(path) else { return };
    let mut entries: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            let name = entry.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            // Hidden folders (.git and the like) are not looked into.
            if !name.starts_with('.') {
                collect_debs(&entry, &format!("{root_label}/{name}"), out);
            }
        } else {
            collect_debs(&entry, root_label, out);
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub path: String,
    pub file: String,
    /// The folder it came from, from the dropped folder down.
    pub group: String,
    pub name: String,
    pub version: String,
    pub architecture: String,
    pub size: u64,
    /// new, upgrade, same, older, duplicate, wrongArch, noSection, tooBig,
    /// olderKernel or invalid. Only new and upgrade are added. tooBig: a file
    /// above the limit of GitHub for a repository that is published there.
    /// olderKernel: a kernel older than the newest of its variant, which would
    /// be taken out as soon as it is added.
    pub status: String,
    /// The version the repository has now, when it has one.
    pub current: Option<String>,
}

/// Looks at the packages found in `paths` (files and folders, gone through
/// with every folder inside them) and says what adding each one would do.
#[tauri::command(async)]
pub fn scan_packages(paths: Vec<String>) -> Result<Vec<Candidate>, String> {
    let repo = repos::active()?;
    let dir = PathBuf::from(&repo.dir);
    let architectures = repos::layout(&dir).architectures;
    let current: HashMap<(String, String), String> =
        read_indexes(&dir).into_iter().map(|p| ((p.name, p.architecture), p.version)).collect();

    let mut found: Vec<(PathBuf, String)> = Vec::new();
    for path in &paths {
        let path = PathBuf::from(path);
        let label = if path.is_dir() {
            path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
        } else {
            path.parent().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
        };
        collect_debs(&path, &label, &mut found);
    }
    found.dedup_by(|a, b| a.0 == b.0);

    let mut candidates: Vec<Candidate> = found
        .into_iter()
        .map(|(path, group)| {
            let path_text = path.to_string_lossy().to_string();
            let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            let fields = run("dpkg-deb", &["-f", &path_text, "Package", "Version", "Architecture", "Section", "Priority"], None, None, READ_TIMEOUT)
                .ok()
                .filter(|r| r.ok)
                .map(|r| r.stdout);
            let field = |text: &str, name: &str| {
                text.lines().find_map(|l| l.strip_prefix(&format!("{name}: "))).unwrap_or_default().trim().to_string()
            };
            let mut c = Candidate {
                path: path_text,
                file,
                group,
                name: String::new(),
                version: String::new(),
                architecture: String::new(),
                size,
                status: "invalid".to_string(),
                current: None,
            };
            if let Some(text) = fields {
                c.name = field(&text, "Package");
                c.version = field(&text, "Version");
                c.architecture = field(&text, "Architecture");
                if !c.name.is_empty() && !c.version.is_empty() {
                    // reprepro skips a package with no Section or Priority, with
                    // only a line in its output ("No section given"): it is
                    // marked here so the package is not lost in silence.
                    c.status = if field(&text, "Section").is_empty() || field(&text, "Priority").is_empty() {
                        "noSection".to_string()
                    } else {
                        String::new()
                    };
                }
            }
            c
        })
        .collect();

    // The same package twice: the highest version is the one that counts.
    let mut best: HashMap<(String, String), usize> = HashMap::new();
    for i in 0..candidates.len() {
        if candidates[i].status == "invalid" || candidates[i].status == "noSection" {
            continue;
        }
        let key = (candidates[i].name.clone(), candidates[i].architecture.clone());
        match best.get(&key).copied() {
            None => {
                best.insert(key, i);
            }
            Some(j) => {
                if compare_versions(&candidates[i].version, &candidates[j].version) == Ordering::Greater {
                    candidates[j].status = "duplicate".to_string();
                    best.insert(key, i);
                } else {
                    candidates[i].status = "duplicate".to_string();
                }
            }
        }
    }

    let on_github = repo.git_url.contains("github.com");
    for c in candidates.iter_mut().filter(|c| c.status.is_empty()) {
        if c.architecture != "all" && !architectures.contains(&c.architecture) {
            c.status = "wrongArch".to_string();
            continue;
        }
        // GitHub would refuse the push and the repository would be left with
        // a commit that cannot be published.
        if on_github && c.size > GITHUB_FILE_LIMIT {
            c.status = "tooBig".to_string();
            continue;
        }
        c.current = current.get(&(c.name.clone(), c.architecture.clone())).cloned();
        c.status = match &c.current {
            None => "new",
            Some(now) => match compare_versions(&c.version, now) {
                Ordering::Greater => "upgrade",
                Ordering::Equal => "same",
                Ordering::Less => "older",
            },
        }
        .to_string();
    }
    // A kernel older than the newest of its variant, in the repository or among
    // the packages dropped, would be taken out as soon as it is added.
    let mut names: Vec<String> = current.keys().map(|(name, _)| name.clone()).collect();
    names.extend(candidates.iter().filter(|c| c.status == "new" || c.status == "upgrade").map(|c| c.name.clone()));
    let older = old_kernels(&names);
    for c in candidates.iter_mut().filter(|c| c.status == "new" || c.status == "upgrade") {
        if older.contains(&c.name) {
            c.status = "olderKernel".to_string();
        }
    }
    candidates.sort_by(|a, b| a.group.cmp(&b.group).then(a.name.cmp(&b.name)));
    Ok(candidates)
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    repo: String,
    /// adding, store, signing or publishing.
    stage: String,
    done: usize,
    total: usize,
    file: String,
}

fn tell(app: &tauri::AppHandle, repo: &str, stage: &str, done: usize, total: usize, file: &str) {
    let _ = app.emit(
        "packages-progress",
        Progress { repo: repo.to_string(), stage: stage.to_string(), done, total, file: file.to_string() },
    );
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    pub file: String,
    pub error: String,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RepoResult {
    pub repo: String,
    pub added: usize,
    /// Packages that this repository already had at the same or a newer version.
    pub skipped: usize,
    pub failed: Vec<Failure>,
    /// Kernels taken out because a newer one of their variant came in.
    pub retired: Vec<String>,
    pub published: bool,
    /// Why it was not published: no Git address, or the error of the push.
    pub publish_error: Option<String>,
    /// An error that stopped the work on this repository.
    pub error: Option<String>,
}

/// Imports the AppStream files of the packages of the repository that have no
/// metainfo in it yet, so none is left out of the software centers. Each file
/// of the pool is looked at once: the ones that are not applications are
/// written down in db/ (which is not published), and not opened again.
fn import_missing(dir: &Path, packages: &[RepoPackage]) {
    let record = dir.join("db").join("soplos-no-metainfo");
    let mut checked: Vec<String> = fs::read_to_string(&record).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default();
    let before = checked.len();
    for p in packages {
        let has = dir.join("appstream").join(format!("{}.metainfo.xml", p.name)).is_file();
        if has || p.filename.is_empty() || checked.contains(&p.filename) {
            continue;
        }
        let deb = dir.join(&p.filename);
        let _ = appstream::import_package(dir, &deb.to_string_lossy(), &p.name);
        if !dir.join("appstream").join(format!("{}.metainfo.xml", p.name)).is_file() {
            checked.push(p.filename.clone());
        }
    }
    if checked.len() != before {
        let _ = fs::create_dir_all(dir.join("db"));
        let _ = fs::write(&record, checked.join("\n") + "\n");
    }
}

/// Signs, prepares the data for the software centers and publishes a
/// repository without changing its packages.
#[tauri::command(async)]
pub fn republish(app: tauri::AppHandle, name: String) -> RepoResult {
    let _scope = super::run::cancel_scope();
    let mut result = RepoResult { repo: name.clone(), ..Default::default() };
    let work = repos::by_name(&name).and_then(|repo| finish(&app, &repo, "Update repository", &mut result));
    if let Err(e) = work {
        result.error = Some(e);
    }
    result
}

/// The signed indexes, the data for the software centers (DEP-11) made from
/// the packages, and the Release signed again with it. What Packages and an
/// accepted proposal both do before publishing.
pub(crate) fn export_with_store(dir: &Path, repo: &repos::Repo) -> Result<(), String> {
    repos::export(dir)?;
    let packages = read_indexes(dir);
    import_missing(dir, &packages);
    let names: Vec<String> = packages.into_iter().map(|p| p.name).collect();
    let files = appstream::regenerate(dir, repo, &names)?;
    let key = gpg::key_for(&repo.gpg_key)?;
    appstream::sign_release(dir, &files, &key.fingerprint)
}

/// After its packages change: the indexes, the data for the software centers
/// (DEP-11), the signature and the publication, in that order.
fn finish(app: &tauri::AppHandle, repo: &repos::Repo, message: &str, result: &mut RepoResult) -> Result<(), String> {
    let logger = JobLogger::new_step(app.clone(), "publishTitle", &[("repo", &repo.name)]);
    logger.step("publishStart", &[("repo", &repo.name)]);
    let dir = PathBuf::from(&repo.dir);
    tell(app, &repo.name, "signing", 0, 0, "");
    logger.step("signExport", &[]);
    tell(app, &repo.name, "store", 0, 0, "");
    logger.step("appstream", &[]);
    if let Err(e) = export_with_store(&dir, repo) {
        logger.step("error", &[("error", &e)]);
        logger.done(false);
        return Err(e);
    }
    if repo.git_url.trim().is_empty() {
        result.publish_error = Some("no-git".to_string());
        logger.step("localOnly", &[]);
        logger.done(true);
        return Ok(());
    }
    tell(app, &repo.name, "publishing", 0, 0, "");
    logger.step("gitSync", &[]);
    match publish::publish(Some(&logger), repo, message) {
        Ok(()) => {
            result.published = true;
            logger.done(true);
        }
        Err(e) => {
            result.publish_error = Some(e.clone());
            logger.step("error", &[("error", &e.to_string())]);
            logger.done(false);
        }
    }
    Ok(())
}

/// Adds the packages to each of `repos`, publishes each one, and tells every
/// step to the window as "packages-progress". A repository gets only the
/// packages it does not have at the same or a newer version. A package that
/// fails does not stop the rest, and a repository that fails does not stop
/// the others.
#[tauri::command(async)]
pub fn add_packages(app: tauri::AppHandle, paths: Vec<String>, repos: Vec<String>) -> Vec<RepoResult> {
    let _scope = super::run::cancel_scope();
    // What each file is, read once for every repository.
    let debs: Vec<(String, String, Option<(String, String, String)>)> = paths
        .iter()
        .map(|path| {
            let file = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let fields = run("dpkg-deb", &["-f", path, "Package", "Version", "Architecture"], None, None, READ_TIMEOUT)
                .ok()
                .filter(|r| r.ok && path.ends_with(".deb"))
                .map(|r| {
                    let f = |n: &str| r.stdout.lines().find_map(|l| l.strip_prefix(&format!("{n}: "))).unwrap_or_default().trim().to_string();
                    (f("Package"), f("Version"), f("Architecture"))
                })
                .filter(|(p, v, _)| !p.is_empty() && !v.is_empty());
            (path.clone(), file, fields)
        })
        .collect();

    repos
        .iter()
        .map(|name| {
            let mut result = RepoResult { repo: name.clone(), ..Default::default() };
            let work = (|| -> Result<(), String> {
                let repo = repos::by_name(name)?;
                let dir = PathBuf::from(&repo.dir);
                let dir_text = dir.to_string_lossy().to_string();
                let layout = repos::layout(&dir);
                let current: HashMap<(String, String), String> =
                    read_indexes(&dir).into_iter().map(|p| ((p.name, p.architecture), p.version)).collect();
                let mut included = Vec::new();
                for (i, (path, file, fields)) in debs.iter().enumerate() {
                    tell(&app, name, "adding", i, debs.len(), file);
                    let Some((package, version, arch)) = fields else {
                        result.failed.push(Failure { file: file.clone(), error: "Not a valid package".to_string() });
                        continue;
                    };
                    let fits = arch == "all" || layout.architectures.contains(arch);
                    let newer = current
                        .get(&(package.clone(), arch.clone()))
                        .map_or(true, |now| compare_versions(version, now) == Ordering::Greater);
                    if !fits || !newer {
                        result.skipped += 1;
                        continue;
                    }
                    let args = ["-b", &dir_text, "--ignore=unknownfield", "--export=silent-never", "includedeb", &layout.codename, path];
                    match run("reprepro", &args, None, None, INCLUDE_TIMEOUT) {
                        Ok(r) if r.ok => {
                            result.added += 1;
                            included.push((path.clone(), package.clone()));
                        }
                        Ok(r) => result.failed.push(Failure { file: file.clone(), error: r.error("reprepro") }),
                        Err(e) => result.failed.push(Failure { file: file.clone(), error: e }),
                    }
                }
                if super::run::IS_CANCELLED.load(std::sync::atomic::Ordering::SeqCst) {
                    return Err("Cancelled".to_string());
                }
                if included.is_empty() {
                    return Ok(());
                }
                // After adding, the older kernels are taken out of the whole
                // repository: any image or headers whose release is lower than the
                // newest of its variant, whether or not that variant came in now.
                // They carry the version in their name, so reprepro would keep them.
                match retire_old_kernels(&dir, &layout.codename) {
                    Ok(old) => result.retired = old,
                    Err(e) => result.failed.push(Failure { file: "old kernels".to_string(), error: e }),
                }
                // The metainfo, icon and screenshots of each application, for the software centers.
                tell(&app, name, "store", 0, 0, "");
                for (path, package) in &included {
                    if let Err(e) = appstream::import_package(&dir, path, package) {
                        let file = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        result.failed.push(Failure { file, error: e });
                    }
                }
                let message = if result.retired.is_empty() {
                    format!("Add {} packages", included.len())
                } else {
                    format!("Add {} packages, retire {} older ones", included.len(), result.retired.len())
                };
                finish(&app, &repo, &message, &mut result)
            })();
            if let Err(e) = work {
                result.error = Some(e);
            }
            result
        })
        .collect()
}

/// Whether this can be the name of a Debian package: it starts with a letter
/// or a digit, so it is never taken for an option of reprepro.
fn is_package_name(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) && name.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
}

/// Takes one or several packages out of the repository in use at once: one call to
/// reprepro, and the indexes, the signature and the publication are made once,
/// not once for each package.
#[tauri::command(async)]
pub fn remove_packages(app: tauri::AppHandle, names: Vec<String>) -> Result<RepoResult, String> {
    let _scope = super::run::cancel_scope();
    if names.is_empty() || names.iter().any(|n| !is_package_name(n)) {
        return Err("Not a name of a package".to_string());
    }
    let repo = repos::active()?;
    let dir = PathBuf::from(&repo.dir);
    let dir_text = dir.to_string_lossy().to_string();
    let codename = repos::layout(&dir).codename;
    let mut args = vec!["-b", dir_text.as_str(), "--export=silent-never", "remove", codename.as_str()];
    args.extend(names.iter().map(String::as_str));
    let r = run("reprepro", &args, None, None, INCLUDE_TIMEOUT)?;
    if !r.ok {
        return Err(r.error("reprepro"));
    }
    let mut result = RepoResult { repo: repo.name.clone(), ..Default::default() };
    let message = if names.len() == 1 { format!("Remove {}", names[0]) } else { format!("Remove {} packages", names.len()) };
    finish(&app, &repo, &message, &mut result)?;
    Ok(result)
}

#[tauri::command]
pub async fn pick_deb_files(app: tauri::AppHandle) -> Vec<String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .add_filter("Debian packages", &["deb"])
            .blocking_pick_files()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|fp| fp.into_path().ok())
            .map(|p| p.to_string_lossy().to_string())
            .collect()
    })
    .await
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_debs_of_a_folder_are_found_with_their_subfolder() {
        let root = std::env::temp_dir().join(format!("rm3-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("7.3.4/V1")).unwrap();
        fs::create_dir_all(root.join("7.3.4/V2")).unwrap();
        fs::create_dir_all(root.join("7.3.4/.git")).unwrap();
        fs::write(root.join("7.3.4/V1/a_1_amd64.deb"), b"x").unwrap();
        fs::write(root.join("7.3.4/V2/b_1_amd64.deb"), b"x").unwrap();
        fs::write(root.join("7.3.4/.git/c_1_amd64.deb"), b"x").unwrap();
        fs::write(root.join("7.3.4/notes.txt"), b"x").unwrap();
        let mut found = Vec::new();
        collect_debs(&root.join("7.3.4"), "7.3.4", &mut found);
        let groups: Vec<&str> = found.iter().map(|(_, g)| g.as_str()).collect();
        assert_eq!(groups, vec!["7.3.4/V1", "7.3.4/V2"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_kernel_is_told_by_its_variant_and_its_release() {
        let v = |name: &str| kernel_variant(name);
        let k = |kind: &'static str, variant: &str, release: &str| Some((kind, variant.to_string(), release.to_string()));
        assert_eq!(v("linux-image-7.3.7-soplos-bore-ntsync-v4"), k("image", "soplos-bore-ntsync-v4", "7.3.7"));
        assert_eq!(v("linux-headers-7.3.7-soplos-bore-ntsync-v4"), k("headers", "soplos-bore-ntsync-v4", "7.3.7"));
        // The long-term kernels are variants of their own.
        assert_eq!(v("linux-image-6.18.66-soplos-lts-bore-ntsync-v4"), k("image", "soplos-lts-bore-ntsync-v4", "6.18.66"));
        // The patch level of Zen goes with the release.
        assert_eq!(v("linux-image-7.3.7-zen1-soplos-zen-v4"), k("image", "soplos-zen-v4", "7.3.7-zen1"));
        assert_eq!(v("linux-image-6.18.66-zen1-soplos-lts-zen-v1"), k("image", "soplos-lts-zen-v1", "6.18.66-zen1"));
        assert_eq!(v("linux-image-7.3.7-soplos-v3"), k("image", "soplos-v3", "7.3.7"));
        // What is not a kernel of Soplos is left alone.
        assert_eq!(v("linux-soplos-bore-ntsync-v4"), None);
        assert_eq!(v("linux-libc-dev"), None);
        assert_eq!(v("linux-image-6.1.0-18-amd64"), None);
        assert_eq!(v("linux-image-amd64"), None);
        assert_eq!(v("soplos-welcome"), None);
        assert_eq!(v("linux-image-7.3.x-soplos-v1"), None);
    }

    fn names(items: &[&str]) -> Vec<String> {
        items.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn the_older_kernel_of_a_variant_goes_when_a_newer_one_comes() {
        // The version of the package is "1" in all of them: the release is in the name.
        let repo = names(&[
            "linux-image-7.3.6-soplos-bore-ntsync-v4",
            "linux-headers-7.3.6-soplos-bore-ntsync-v4",
            "linux-image-7.3.7-soplos-bore-ntsync-v4",
            "linux-headers-7.3.7-soplos-bore-ntsync-v4",
            // The long-term kernel of the same flavour stays.
            "linux-image-6.18.66-soplos-lts-bore-ntsync-v4",
            "linux-headers-6.18.66-soplos-lts-bore-ntsync-v4",
            // The metapackage has one name for all versions: reprepro replaces it.
            "linux-soplos-bore-ntsync-v4",
        ]);
        assert_eq!(old_kernels(&repo), vec!["linux-headers-7.3.6-soplos-bore-ntsync-v4", "linux-image-7.3.6-soplos-bore-ntsync-v4"]);
    }

    #[test]
    fn a_new_series_takes_the_place_of_the_old_one_in_its_variant() {
        let repo = names(&["linux-image-7.3.7-soplos-v3", "linux-image-7.4.0-soplos-v3", "linux-image-7.4.0-soplos-v2"]);
        assert_eq!(old_kernels(&repo), vec!["linux-image-7.3.7-soplos-v3"]);
    }

    #[test]
    fn two_digit_releases_are_compared_as_numbers() {
        let repo = names(&["linux-image-6.18.9-soplos-lts-v3", "linux-image-6.18.10-soplos-lts-v3"]);
        assert_eq!(old_kernels(&repo), vec!["linux-image-6.18.9-soplos-lts-v3"]);
    }

    #[test]
    fn a_zen_kernel_is_replaced_by_the_next_release() {
        let repo = names(&["linux-image-7.3.7-zen1-soplos-zen-v4", "linux-image-7.3.8-zen1-soplos-zen-v4"]);
        assert_eq!(old_kernels(&repo), vec!["linux-image-7.3.7-zen1-soplos-zen-v4"]);
    }

    #[test]
    fn nothing_that_is_not_a_kernel_of_soplos_is_removed() {
        let repo = names(&["linux-image-6.1.0-18-amd64", "linux-image-6.5.0-18-amd64", "soplos-welcome", "linux-libc-dev"]);
        assert!(old_kernels(&repo).is_empty());
        assert!(old_kernels(&[]).is_empty());
    }

    #[test]
    fn the_same_name_twice_removes_nothing() {
        let repo = names(&["linux-image-7.3.7-soplos-v1", "linux-image-7.3.7-soplos-v1"]);
        assert!(old_kernels(&repo).is_empty());
    }

    #[test]
    fn the_names_of_packages_that_can_be_removed() {
        assert!(is_package_name("linux-image-7.3.7-soplos-bore-ntsync-v4"));
        assert!(is_package_name("g++"));
        assert!(!is_package_name(""));
        assert!(!is_package_name("a b"));
        assert!(!is_package_name("a;b"));
        assert!(!is_package_name("-b"));
    }

    #[test]
    fn debian_versions_are_compared_as_dpkg_does() {
        assert_eq!(compare_versions("1.0.0-9", "1.0.1"), Ordering::Less);
        assert_eq!(compare_versions("1.0.0-10", "1.0.0-9"), Ordering::Greater);
        assert_eq!(compare_versions("3.0.0-beta", "3.0.0"), Ordering::Greater);
        assert_eq!(compare_versions("3.0.0~beta", "3.0.0"), Ordering::Less);
        assert_eq!(compare_versions("2.0", "2.0"), Ordering::Equal);
    }
}
