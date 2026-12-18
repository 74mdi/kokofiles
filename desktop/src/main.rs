// KFiles desktop: Rust and Slint, drawing the web client's design itself.
//
//   kfiles-desktop                       connect to the last server, or ask
//   kfiles-desktop --server http://host  start against a given server
//   kfiles-desktop --screenshot DIR      render the window to DIR and exit
//
// The window is the only thing this process draws; there is no webview and no
// native widget anywhere in it.

// Windows: this is a window, not a console program. Without this the linker marks the
// image console-subsystem and Windows opens a black console window behind the client.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod api;
mod app;
mod format;
mod theme;

#[cfg(debug_assertions)]
use std::path::PathBuf;

slint::include_modules!();
pub use slint_generatedAppWindow::*;

/// Windows starts a GUI-subsystem image with no console attached, so anything this process
/// prints would go nowhere when it is run from a terminal. Attaching to the parent's console
/// gives stdout and stderr back. A double-click has no parent console, the attach fails, and
/// that is not an error: the window is the point.
#[cfg(windows)]
fn attach_parent_console() {
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }
    // Safety: the call takes an integer and touches no memory of ours.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() {
    #[cfg(windows)]
    attach_parent_console();

    let mut server = String::new();
    #[cfg(debug_assertions)]
    let mut screenshot: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut upload: Option<PathBuf> = None;
    let mut size: Option<(f32, f32)> = None;
    #[cfg(debug_assertions)]
    let mut tab_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut dialog_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut menu_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut search_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut select_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut preview_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut login_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut zip_shot: Option<(PathBuf, String)> = None;
    #[cfg(debug_assertions)]
    let mut nav_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut keys_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut webhooks_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut confirm_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut audit_fixture = false;
    #[cfg(debug_assertions)]
    let mut trash_notice_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut card_clip_probe = false;
    #[cfg(debug_assertions)]
    let mut fixture_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut save_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut drop_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut keys_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut account_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut settings_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut empty_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut options_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut options_flip_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut sheet_scroll_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    #[cfg(debug_assertions)]
    let mut install_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut sort_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut copy_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut error_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut gone_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut expired_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut design_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut slow_walk: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut token_double_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut press_double_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut zip_stop_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut press_audit_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut hang_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut revoke_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut refuse_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut move_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut upload_probe: Option<(PathBuf, PathBuf)> = None;
    #[cfg(debug_assertions)]
    let mut download_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut resume_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut zip_probe: Option<(PathBuf, String)> = None;
    #[cfg(debug_assertions)]
    let mut downloads_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut scroll: Option<f32> = None;
    #[cfg(debug_assertions)]
    let mut remote = String::from("/");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        // What a packaged binary has to be able to say about itself: which build this is.
        // Without it there was no answer to "the version the binary prints".
        if arg == "--version" || arg == "-V" {
            println!("kfiles-desktop {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        match arg.as_str() {
            "--server" => server = args.next().unwrap_or_default(),
            #[cfg(debug_assertions)]
            "--screenshot" => screenshot = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--upload" => upload = args.next().map(PathBuf::from),
            // Review tool: prove a continued upload skips the chunks the server holds.
            #[cfg(debug_assertions)]
            "--resume-probe" => resume_probe = args.next().map(PathBuf::from),
            // Review tool: download a folder as a zip and print what came back.
            #[cfg(debug_assertions)]
            "--zip-probe" => {
                let dir = args.next().map(PathBuf::from);
                let folder = args.next();
                if let (Some(dir), Some(folder)) = (dir, folder) {
                    zip_probe = Some((dir, folder));
                }
            }
            // Review tool: what Export all and Backup all really return.
            #[cfg(debug_assertions)]
            "--downloads-probe" => downloads_probe = args.next().map(PathBuf::from),
            // Review tool: walk the focus chain and capture every stop.
            #[cfg(debug_assertions)]
            "--tab-probe" => tab_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--dialog-probe" => dialog_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--menu-probe" => menu_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--search-probe" => search_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--select-probe" => select_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--preview-probe" => preview_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--login-probe" => login_probe = args.next().map(PathBuf::from),
            // Review tool: photograph the window while a folder zip downloads.
            // Review tool: open the destinations menu and photograph it.
            #[cfg(debug_assertions)]
            "--nav-probe" => nav_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--keys-probe" => keys_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--webhooks-probe" => webhooks_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--confirm-probe" => confirm_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--audit-fixture" => audit_fixture = true,
            #[cfg(debug_assertions)]
            "--card-clip-probe" => card_clip_probe = true,
            #[cfg(debug_assertions)]
            "--trash-notice-probe" => trash_notice_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--fixture-probe" => fixture_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--save-probe" => save_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--drop-probe" => drop_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--keys-probe" => keys_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--account-probe" => account_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--settings-probe" => settings_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--empty-probe" => empty_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--sort-probe" => sort_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--copy-probe" => copy_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--error-probe" => error_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--gone-probe" => gone_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--expired-probe" => expired_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--design-probe" => design_probe = args.next().map(PathBuf::from),
            // Review tool: every screen twice, while its request is out and after it.
            #[cfg(debug_assertions)]
            "--slow-walk" => slow_walk = args.next().map(PathBuf::from),
            // Review tool: press the token button twice and count what the server holds.
            #[cfg(debug_assertions)]
            "--token-double-probe" => token_double_probe = args.next().map(PathBuf::from),
            // Review tool: press the Files buttons twice and count what went out.
            #[cfg(debug_assertions)]
            "--press-double-probe" => press_double_probe = args.next().map(PathBuf::from),
            // Review tool: kill the zip worker and watch the button come back.
            #[cfg(debug_assertions)]
            "--zip-stop-probe" => zip_stop_probe = args.next().map(PathBuf::from),
            // Review tool: the double-press count on the actions that change something.
            #[cfg(debug_assertions)]
            "--press-audit-probe" => press_audit_probe = args.next().map(PathBuf::from),
            // Review tool: how long the window waits on a server that never answers.
            #[cfg(debug_assertions)]
            "--hang-probe" => hang_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--revoke-probe" => revoke_probe = args.next().map(PathBuf::from),
            // Review tool: open the expiry list and photograph it.
            #[cfg(debug_assertions)]
            "--options-probe" => options_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--options-flip-probe" => options_flip_probe = args.next().map(PathBuf::from),
            // Review tool: scroll the sheet body and photograph the field that was below the fold.
            #[cfg(debug_assertions)]
            "--sheet-scroll-probe" => sheet_scroll_probe = args.next().map(PathBuf::from),
            // Review tool: the three destructive actions, each confirmed and photographed.
            // Review tool: sign in from the login form and list a file, for a packaged build.
            #[cfg(debug_assertions)]
            "--install-probe" => install_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--zip-shot" => {
                let dir = args.next().map(PathBuf::from);
                let folder = args.next();
                if let (Some(dir), Some(folder)) = (dir, folder) {
                    zip_shot = Some((dir, folder));
                }
            }
            #[cfg(debug_assertions)]
            "--refuse-probe" => refuse_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--move-probe" => move_probe = args.next().map(PathBuf::from),
            // Review tool: upload a file and capture the window while it runs.
            #[cfg(debug_assertions)]
            "--upload-probe" => {
                let dir = args.next().map(PathBuf::from);
                let file = args.next().map(PathBuf::from);
                if let (Some(dir), Some(file)) = (dir, file) {
                    upload_probe = Some((dir, file));
                }
            }
            // Review tool: upload a file of its own, download it, and capture the strip
            // while the bytes are moving.
            #[cfg(debug_assertions)]
            "--download-probe" => download_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--path" => remote = args.next().unwrap_or_else(|| "/".into()),
            // The window a screenshot is taken at: most layout defects only show up
            // when the window is narrow, so the audit runs at two sizes.
            // Review tool: scroll the page before the shot, for the bottom of a tall page.
            #[cfg(debug_assertions)]
            "--scroll" => scroll = args.next().and_then(|v| v.parse::<f32>().ok()),
            "--size" => {
                if let Some(value) = args.next() {
                    let mut parts = value.split('x');
                    let w = parts.next().and_then(|v| v.parse::<f32>().ok());
                    let h = parts.next().and_then(|v| v.parse::<f32>().ok());
                    if let (Some(w), Some(h)) = (w, h) {
                        size = Some((w, h));
                    }
                }
            }
            "--help" | "-h" => {
                println!("kfiles-desktop [--server URL] [--screenshot DIR]");
                return;
            }
            other => {
                eprintln!("unknown argument: {}", other);
                std::process::exit(2);
            }
        }
    }

    #[cfg(debug_assertions)]
    if let Some(local) = upload {
        match app::upload_once(&server, &local, &remote) {
            Ok(()) => return,
            Err(err) => {
                eprintln!("kfiles-desktop: {}", err);
                std::process::exit(1);
            }
        }
    }

    #[cfg(debug_assertions)]
    if let Some(dir) = downloads_probe {
        match app::downloads_probe(&server, &dir) {
            Ok(log) => {
                print!("{}", log);
                return;
            }
            Err(err) => {
                eprintln!("kfiles-desktop: {}", err);
                std::process::exit(1);
            }
        }
    }

    #[cfg(debug_assertions)]
    if let Some((dir, folder)) = zip_probe {
        match app::zip_probe(&server, &dir, &folder) {
            Ok(log) => {
                println!("{}", log);
                return;
            }
            Err(err) => {
                eprintln!("kfiles-desktop: {}", err);
                std::process::exit(1);
            }
        }
    }

    #[cfg(debug_assertions)]
    if let Some(dir) = resume_probe {
        match app::resume_probe(&server, &dir) {
            Ok(log) => {
                print!("{}", log);
                return;
            }
            Err(err) => {
                eprintln!("kfiles-desktop: {}", err);
                std::process::exit(1);
            }
        }
    }

    if let Err(err) = app::run(app::Options {
        server,
        #[cfg(debug_assertions)]
        screenshot,
        #[cfg(debug_assertions)]
        scroll,
        size,
        #[cfg(debug_assertions)]
        tab_probe,
        #[cfg(debug_assertions)]
        dialog_probe,
        #[cfg(debug_assertions)]
        menu_probe,
        #[cfg(debug_assertions)]
        search_probe,
        #[cfg(debug_assertions)]
        select_probe,
        #[cfg(debug_assertions)]
        preview_probe,
        #[cfg(debug_assertions)]
        login_probe,
        #[cfg(debug_assertions)]
        zip_shot,
        #[cfg(debug_assertions)]
        nav_probe,
        #[cfg(debug_assertions)]
        keys_probe,
        #[cfg(debug_assertions)]
        confirm_probe,
        #[cfg(debug_assertions)]
        audit_fixture,
        #[cfg(debug_assertions)]
        card_clip_probe,
        #[cfg(debug_assertions)]
        trash_notice_probe,
        #[cfg(debug_assertions)]
        fixture_probe,
        #[cfg(debug_assertions)]
        save_probe,
        drop_probe,
        keys_probe,
        #[cfg(debug_assertions)]
        account_probe,
        #[cfg(debug_assertions)]
        settings_probe,
        #[cfg(debug_assertions)]
        webhooks_probe,
        #[cfg(debug_assertions)]
        empty_probe,
        #[cfg(debug_assertions)]
        options_probe,
        #[cfg(debug_assertions)]
        options_flip_probe,
        #[cfg(debug_assertions)]
        sheet_scroll_probe,
        #[cfg(debug_assertions)]
        install_probe,
        #[cfg(debug_assertions)]
        sort_probe,
        #[cfg(debug_assertions)]
        copy_probe,
        #[cfg(debug_assertions)]
        error_probe,
        #[cfg(debug_assertions)]
        gone_probe,
        #[cfg(debug_assertions)]
        expired_probe,
        #[cfg(debug_assertions)]
        design_probe,
        #[cfg(debug_assertions)]
        slow_walk,
        #[cfg(debug_assertions)]
        token_double_probe,
        #[cfg(debug_assertions)]
        press_double_probe,
        #[cfg(debug_assertions)]
        zip_stop_probe,
        #[cfg(debug_assertions)]
        press_audit_probe,
        #[cfg(debug_assertions)]
        hang_probe,
        #[cfg(debug_assertions)]
        revoke_probe,
        #[cfg(debug_assertions)]
        refuse_probe,
        #[cfg(debug_assertions)]
        move_probe,
        #[cfg(debug_assertions)]
        upload_probe,
        #[cfg(debug_assertions)]
        download_probe,
    }) {
        eprintln!("kfiles-desktop: {}", err);
        std::process::exit(1);
    }
}
