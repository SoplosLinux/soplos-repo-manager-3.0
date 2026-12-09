// Entry point delegates to the library so integration tests can reuse it.

fn main() {
    // WebKitGTK's DMA-BUF renderer can leave the window blank on virtual GPUs, and
    // turning it off makes WebKitGTK 2.54 draw only the parts that change, so the
    // window shows in pieces. The renderer stays on and uses shared memory instead
    // of the GPU, unless the environment already says otherwise.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
        && std::env::var_os("WEBKIT_DMABUF_RENDERER_FORCE_SHM").is_none()
    {
        std::env::set_var("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1");
    }

    // The systemd user timer asks for the proposals of the team, with no
    // window: it notifies the new ones and exits.
    if std::env::args().nth(1).as_deref() == Some("--check-proposals") {
        std::process::exit(soplos_repo_manager_lib::check_proposals());
    }

    soplos_repo_manager_lib::run();
}
