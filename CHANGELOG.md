# Changelog

All notable changes to Soplos Repo Manager are documented in this file.

## [3.0.0-4] - 2026-12-09

### Fixed

- On real hardware the images of the window were drawn as black squares until
  something made them repaint. The previous revision forced the shared-memory
  rendering of WebKitGTK on every machine; it is now forced only in virtual
  machines, where it is needed, and on real hardware WebKitGTK uses its own
  renderer. Either variable set by the user is still respected.

## [3.0.0-3] - 2026-12-09

### Changed

- The fixed top banner now uses the same layout as the other 3.0 Soplos
  applications: the page icon and title stay at the head of the window, the
  window controls float at the top right, and the page scrolls below the hero.
- On virtual machines, WebKitGTK 2.54 keeps the renderer active and uses
  shared-memory DMA-BUF instead of disabling DMA-BUF, avoiding blank or
  partially painted windows.
- The screenshot set has been updated.

## [3.0.0-2] - 2026-12-02

### Added

- Adding or accepting kernels takes out the older kernels of the same variant,
  not only the metapackage. The image and the headers carry the version in
  their name (`linux-image-7.3.6-soplos-bore-ntsync-v4`), so reprepro kept them
  when `7.3.7` came in and they had to be removed one by one. After the new
  packages are included, whatever is older than the newest kernel of its
  variant is removed in the same call, and the indexes, the signature and the
  publication are made once. The variant is the name without the version, and
  the patch level of Zen (`zen1`) counts as part of the version. The long-term
  kernels (`lts` in the name) and the release candidates are variants of their
  own, so a `6.18` and a `7.3` never replace each other. Only the packages
  `linux-image-*-soplos-*` and `linux-headers-*-soplos-*` are looked at; any
  other package or repository is left as it is. The result lists what was taken
  out.
- Packages can be ticked in the list of the repository and removed together,
  with a box that ticks all the packages shown (the search narrows them). It is
  one call to reprepro and one signature and publication, not one for each
  package.
- A copy of the packages of an accepted proposal in a folder of choice, made
  before anything is added to the repository.
- The commit that publishes an accepted proposal is credited to whoever sent
  it, with its no-reply address of GitHub.
- The timer of the notifications is started when the program opens, if the
  session does not have it running: a session that was already open when the
  package was installed never started it.

### Changed

- A package above the 100 MB that GitHub accepts is not added to a repository
  published on GitHub (the review marks it as too big). Before, the push was
  refused afterwards and the repository was left with a commit that could not
  be published.
- When GitHub refuses a push, the error shows the reason it gives (`GH001`, the
  size limit of a file) and not only the last lines of git.
- The window of results of Packages says "Done" only when nothing failed, and
  "Finished with problems" otherwise.
- The number of proposals next to Proposals is read again as soon as one is
  accepted or rejected, and not every five minutes.
- The cleanups of a repository ask for its name to be typed. The deep one warns
  that every commit disappears and that the proposals of the team that are
  waiting lose their common history with the repository, so GitHub may close
  them.
- When the older kernels cannot be taken out as a proposal is accepted, the
  packages are published anyway and the problem is reported at the end, as it
  already was when packages are added.
- The review of Packages marks as "Older kernel" a package that would be taken
  out as soon as it is added, because a newer kernel of its variant is in the
  repository or in the same folder, and it is not added.
- The timer of the notifications is started when the program opens only if it
  is enabled: a timer that is masked, or that the package removed, is left
  alone.
- In Packages the search can be narrower, so that it and the three buttons fit
  in one row at the usual width of the window. Its text is one word in the
  eight languages, so it is not cut.
- The repository selector of Cleanup has an accessible name, and the statistics
  are read once when the repository changes, not twice.
- The commit message of the deep cleanup is in English.
- Eleven new screenshots, taken with this version in English, with the page of
  Accounts added. Several captions of the metainfo described the screenshot
  before or after their own; each one now matches what it shows, in the eight
  languages, and the README shows the eleven.
- The notes of this version in the metainfo list every change, in the eight
  languages.

### Fixed

- After a job was cancelled, the commands that do not start a job of their own
  failed with "Cancelled": Packages marked every package as not valid and the
  list of GPG keys could not be read. The cancel flag is now reset when a
  cancellable command starts and when the last one ends, and cancelling with
  nothing running does nothing.
- Cancelling while packages are being added no longer signs and publishes what
  had already gone in.
- A cleanup or a publication that failed after its job had started left the
  job "running" for good, with its Cancel button and its moving bar. The job
  now ends as failed, with the reason.
- The backup of a secret key is created readable by its owner only from the
  first byte. Before, the file was written with the default permissions and
  restricted afterwards.
- A short key ID is no longer taken as the reference to a GPG key: it needs at
  least 16 characters, so it can never match more than one key.
- A cleanup stops, before committing or pushing anything, if the empty indexes
  of the repository cannot be signed. Before, that error was ignored.
- A notification that could not be shown is tried again in the next check.
  Before, its proposals were marked as told anyway and never came again.
- The style of the toolbar of Send was written inside the page, so it applied
  to the whole window. It now belongs to the page.
- The dialogs that remove or delete something put the focus on Cancel, so
  Enter no longer confirms them by mistake. Removing an account or a
  destination asks in the window of the program, not in a dialog of the
  browser.
- A repository whose creation or edit fails keeps its form open, a
  destination can no longer take the identifier of another one, and an error
  reading the destinations is shown.
- The interface applies the same rule as the backend for GPG keys: a short key
  ID is no longer taken as the reference to a key.

### Removed

- The texts of the box "clean before importing" of Proposals, in the eight
  languages: the box went away in 3.0.0 and they were no longer used.
- Code that nobody called or that repeated other code: two functions that were
  never used, the wrappers `conf_value` and `export_signed`, the readers of the
  codename and the components that `layout` already does, and the copies of the
  limit of GitHub and of the folder of the settings.
- Ten texts that nothing used, in the eight languages: `accounts.changeToken`,
  `accounts.connectedSuccess`, `accounts.disconnectConfirm`,
  `accounts.disconnectedNotice`, `accounts.statusConnected`,
  `accounts.statusNotConfigured`, `accounts.testSuccess`,
  `cleanup.statsTitle`, `packages.historyConfirm` and `packages.historyWarning`.

## [3.0.0-1] - 2026-11-29

### Changed

- Packages, Check and Send share one drop zone: while files are dragged over
  the window, the section of the page under its buttons is blurred and a large
  dashed orange frame over it says what dropping there does (and, in Packages
  and Send, to which repository or destination). The sidebar, the banner and
  the buttons stay in sight.

### Fixed

- In Packages the drop zone was a small card in the middle of the window, which
  the icon being dragged could cover.
- In Check, once there were results, nothing showed that files could still be
  dropped.
- The corner of the window showed the Debian revision of a version without a
  stage ("3.0.0-1"). It now shows "3.0.0"; About still shows the whole version.

## [3.0.0] - 2026-11-18

First stable release.

### Added

- AppStream metainfo in the eight languages, with the ten screenshots, so the program shows in software centers.
- Manual page (`man soplos-repo-manager`), installed compressed.
- README with the screenshots, the pages, how a repository is published, the security of the tokens and the shortcuts.

- Notification of the proposals of the team. A systemd user timer, turned on for every user when the package is installed, as Soplos Store does with its updates, runs `soplos-repo-manager --check-proposals` two minutes after the session starts and every 15 minutes: it asks GitHub, with the account of the keyring, for the open pull requests of every repository of the user, and shows a desktop notification for the ones not told yet, each one once, in the language of the session. Its button opens the program on the Proposals page (`--proposals`, also with the program already open). What it looked at and what failed goes to its log (`journalctl --user -u soplos-repo-manager-proposals`). Without a GitHub account it does nothing.
- The number of open proposals of the team next to the Proposals page, read when the window opens and every five minutes.

### Changed

- The toolbar of Send looks at the room it has, not at the width of the window: the destination and the buttons share one row while their measured widths fit, and below that they take two cells that fill the bar, so the buttons grow instead of leaving empty space. The destination is short on purpose and cuts a long name.
- Sending a proposal is made with the GitHub API and no longer with Git: each `.deb` goes up as a blob, a tree is made over the one of the base branch, the commit is created there and the branch is a reference to it. Only the package travels; nothing of the repository is downloaded, so a destination that holds gigabytes of packages costs the package itself.
- Accepting a proposal no longer fetches its branch: the packages of the pull request are downloaded with the GitHub API, by the commit of the proposal, so it also works when the proposal comes from a fork. The branch is removed through the API instead of a `git push --delete` in the local copy.
- The green notices of Proposals, Send and Cleanup go away by themselves after five seconds and have a close button, instead of staying on the page.

### Fixed

- Accepting a proposal emptied the repository: the "clean first" box came ticked and removed every package before adding the ones of the proposal, so a pull request with new kernels left the repository with those kernels alone. Accepting now only adds: the packages of the proposal go in next to the ones the repository has, and a newer version replaces only the older one of the same package. The box is gone.
- A proposal could not be sent to a large repository: the base branch was downloaded whole before anything else — with git, even a clone without files made Git ask for every missing object when writing the tree — so the job never reached the pull request and no error explained why.
- The pull request is created with the owner in its head (`owner:branch`), so a collaborator account can open it; when the branch already has one, its number is returned instead of failing.
- A refused pull request now shows the reason GitHub gives, with the detail of a validation failure, instead of a generic message.
- Every request to the GitHub API looks at the answer: when GitHub refuses it (no permission, not found, validation), the job fails with the reason GitHub gives. Before, a refusal was taken as done: rejecting a proposal with a token that could not close pull requests said "rejected" while the pull request stayed open.
- Accepting a proposal never publishes an empty or half repository. Every package is checked before the repository is touched (a valid package, with Section and Priority, for an architecture of the repository); with "clean first" the packages the repository had are set aside next to it and put back if anything fails before publishing, and a package reprepro refuses stops the job instead of being a warning.
- Accepting a proposal makes the data of the software centers (DEP-11) and signs the Release again, as adding packages does, so an application in a proposal shows in the Store.
- Accepting a proposal reads every file of the pull request, page after page, and not only the first hundred; the list of proposals shows all of them too.
- When accepting fails half way, the job bar says so and the temporary folder of the packages is removed, instead of staying "running" and leaving the folder in the repository.
- Rejecting a proposal also deletes its branch, as accepting does.
- Send: adding a folder, by its button or by dropping it on the window, failed with "invalid args `paths` for command `scan_packages`": the page still called that command with the folder alone, as it was before it took a list, and the command needs a repository, which a collaborator of the team may not have. The page now uses a command of its own, `find_debs`, that lists the .deb files of the folder and its subfolders without a repository.
- A proposal with a large package could not be sent: in base64 inside a JSON body, a kernel of 92 MB passed what the blobs API of GitHub takes in one request, and GitHub answered 422 ("your input was too large to process"). Packages above 25 MB now go up with git, all of them in one push of a commit that holds only those files and has no parent, so nothing of the repository is downloaded; the proposal is then made with the API over those blobs as before, and the branch that carried them is deleted. The smaller ones still go through the API. A package above 100 MB, which GitHub refuses anyway, stops the sending before anything goes up, with its size.
- Texts that showed their key or a fixed Spanish sentence: the save button of a destination, the loading line of Destinations and Accounts, the copy button of a destination and the description placeholder, now in the eight languages.

## [3.0.0-alpha] - 2026-11-18

### Added

- Skeleton of the 3.0 version, a rewrite with Tauri 2, Rust and Svelte that joins two programs of the 2.x family, both in Python 3 and GTK3: Soplos Repo Manager and Soplos Packager.
- Window with no frame of the system: a card with rounded corners and its own minimize, maximize and close buttons. Only one window of the program opens; a second launch brings the first one to the front.
- Sidebar with the pages in five groups: Repository (Repositories, Packages), Build (Build, Check), Team (Proposals, Send), Publish (Destinations, Accounts) and Tools (GPG keys, Cleanup).
- A banner over every page, with the picture of the program, the icon of the page and its title.
- Light and dark theme that follows the one of the desktop, with a button in the sidebar to switch it.
- Interface in eight languages: English, Spanish, German, French, Italian, Portuguese, Romanian and Russian.
- The text of the interface cannot be selected or copied, and the context menu is off, as in a desktop application. Only the fields where text is typed keep the selection.
- About dialog (F1), Ctrl+Q to quit, Ctrl+1 to Ctrl+9 for the pages, Ctrl+Tab and Ctrl+Shift+Tab to move between pages.
- The icon and the banner picture of the program, drawn in the style of the Soplos 3.0 applications.
- Live job execution bar (`JobBar`) streaming stdout and stderr from git, reprepro, and signing tasks, with detail log drawer and immediate process cancellation (`cancel_current_job`).
- Deep and normal repository cleanup tool (`Cleanup`), allowing package emptying and git history reset to a single clean orphan commit.
- Secure GitHub personal access token (PAT) storage in `~/.config/org.soplos.repomanager/credentials.json` (mode 0600), with automatic authentication injection during remote git push operations to avoid HTTP 403 errors.
- Modern DEB822 repository configuration generator (`.sources` format) and automated bash installation script with public key download and dearmoring to `/usr/share/keyrings/`.
- Sticky action toolbars in Packages, Keys, and Repositories views to keep search and actions accessible during scrolling.
- Team package submission view (`Send`), allowing developers to bundle compiled Debian packages (by file, folder scan or drag & drop), create an isolated proposal branch, push to GitHub, and open an automated Pull Request.
- Team proposal review view (`Proposals`), allowing repository maintainers to view open Pull Requests, inspect included `.deb` packages, accept and publish with GPG signing and reprepro integration, or reject with feedback comments. Includes optional automatic pre-cleaning of existing packages to avoid accumulating obsolete kernel builds.
- Complete localization across all 8 supported languages (English, Spanish, German, French, Italian, Portuguese, Romanian, Russian) for all tools and dialogs.

- Check page: drop .deb packages or folders (gone through with every folder inside) and each one gets a verdict, correct, warnings or errors, with the reasons. It looks at what reprepro would skip (no Section or Priority), at what GitHub refuses (files over 100 MiB, a warning from 50 MiB), at the control fields and the version, and at what software centers need: the menu entry, the icon, and a metainfo whose launchable names a desktop file of the package, with screenshots and a release that matches the version, validated with appstreamcli. lintian runs only when it is asked for and does not decide the verdict. Progress shows in the job bar and it can be cancelled. The packages without errors go to Packages, where its own review decides what is added.
- Build page: a Debian package from one program (installed in /usr/bin), from a program in a folder (installed in /opt with a launcher in /usr/bin) or from a folder laid out as the system. The control file is written from the form (name and version checked as Debian requires, section, priority, dependencies, a description wrapped as Debian writes it, and no field can add a line of its own). The optional desktop integration writes the menu entry, the icon in every size of the hicolor theme and the AppStream metainfo, all named by the same application id. The package is built with root as owner and checked; it can then be added to the repository in use. The maintainer is remembered for the next package.
- Packages marks a .deb with no Section or Priority as not valid in its review, instead of letting reprepro skip it in silence. The package depends on reprepro and curl.

### Changed

- GitHub tokens live only in the keyring of the system (Secret Service: GNOME Keyring, KWallet, KeePassXC). `credentials.json` keeps just the list of accounts. The tokens a previous build wrote there are moved into the keyring the first time the program starts, and they leave the file only after the keyring gives them back. With no keyring, Accounts explains how to install one and does not let an account be added.
- A token never goes on a command line or into a URL: git gets it as an HTTP header through its environment and curl reads it from its standard input. It no longer shows in `ps`, in the log of a job or in the `.git/config` of the repositories, and the remote URLs with a token written by earlier builds are cleaned on the next publication.
- Accounts is the only place for tokens: the token card of Repositories and the quick token of Send are gone, and both point to Accounts.
- The steps a job writes to its log, its title and the texts the program leaves on GitHub (the end of a pull request and the comments when one is accepted or rejected) follow the language of the interface. The error messages of the backend that were in Spanish are in English, like the others.

### Fixed

- Sending a proposal looked for the token in a field that was always empty after the accounts were introduced, so it never found it.
- Replaced full-tree squash push on large repositories with incremental git commits and pushes.
- Fixed job listener initialization lifecycle in the root application component to prevent missing early background job events.
- Added active process PID tracking to immediately terminate running git operations on user cancellation.
- Fixed two-way binding on dynamic type inputs for password/text token visibility toggle.
