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
    let mut screenshot: Option<PathBuf> = None;
    let mut upload: Option<PathBuf> = None;
    let mut size: Option<(f32, f32)> = None;
    let mut tab_probe: Option<PathBuf> = None;
    let mut dialog_probe: Option<PathBuf> = None;
    let mut menu_probe: Option<PathBuf> = None;
    let mut search_probe: Option<PathBuf> = None;
    let mut select_probe: Option<PathBuf> = None;
    let mut preview_probe: Option<PathBuf> = None;
    let mut login_probe: Option<PathBuf> = None;
    let mut zip_shot: Option<(PathBuf, String)> = None;
    let mut nav_probe: Option<PathBuf> = None;
    let mut keys_probe: Option<PathBuf> = None;
    let mut webhooks_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut confirm_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut account_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut settings_probe: Option<PathBuf> = None;
    #[cfg(debug_assertions)]
    let mut empty_probe: Option<PathBuf> = None;
    let mut options_probe: Option<PathBuf> = None;
    let mut options_flip_probe: Option<PathBuf> = None;
    let mut sheet_scroll_probe: Option<PathBuf> = None;
    let mut destroy_probe: Option<PathBuf> = None;
    let mut install_probe: Option<PathBuf> = None;
    let mut sort_probe: Option<PathBuf> = None;
    let mut copy_probe: Option<PathBuf> = None;
    let mut revoke_probe: Option<PathBuf> = None;
    let mut refuse_probe: Option<PathBuf> = None;
    let mut move_probe: Option<PathBuf> = None;
    let mut upload_probe: Option<(PathBuf, PathBuf)> = None;
    let mut resume_probe: Option<PathBuf> = None;
    let mut zip_probe: Option<(PathBuf, String)> = None;
    let mut downloads_probe: Option<PathBuf> = None;
    let mut scroll: Option<f32> = None;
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
            "--screenshot" => screenshot = args.next().map(PathBuf::from),
            "--upload" => upload = args.next().map(PathBuf::from),
            // Review tool: prove a continued upload skips the chunks the server holds.
            "--resume-probe" => resume_probe = args.next().map(PathBuf::from),
            // Review tool: download a folder as a zip and print what came back.
            "--zip-probe" => {
                let dir = args.next().map(PathBuf::from);
                let folder = args.next();
                if let (Some(dir), Some(folder)) = (dir, folder) {
                    zip_probe = Some((dir, folder));
                }
            }
            // Review tool: what Export all and Backup all really return.
            "--downloads-probe" => downloads_probe = args.next().map(PathBuf::from),
            // Review tool: walk the focus chain and capture every stop.
            "--tab-probe" => tab_probe = args.next().map(PathBuf::from),
            "--dialog-probe" => dialog_probe = args.next().map(PathBuf::from),
            "--menu-probe" => menu_probe = args.next().map(PathBuf::from),
            "--search-probe" => search_probe = args.next().map(PathBuf::from),
            "--select-probe" => select_probe = args.next().map(PathBuf::from),
            "--preview-probe" => preview_probe = args.next().map(PathBuf::from),
            "--login-probe" => login_probe = args.next().map(PathBuf::from),
            // Review tool: photograph the window while a folder zip downloads.
            // Review tool: open the destinations menu and photograph it.
            "--nav-probe" => nav_probe = args.next().map(PathBuf::from),
            "--keys-probe" => keys_probe = args.next().map(PathBuf::from),
            "--webhooks-probe" => webhooks_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--confirm-probe" => confirm_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--account-probe" => account_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--settings-probe" => settings_probe = args.next().map(PathBuf::from),
            #[cfg(debug_assertions)]
            "--empty-probe" => empty_probe = args.next().map(PathBuf::from),
            "--sort-probe" => sort_probe = args.next().map(PathBuf::from),
            "--copy-probe" => copy_probe = args.next().map(PathBuf::from),
            "--revoke-probe" => revoke_probe = args.next().map(PathBuf::from),
            // Review tool: open the expiry list and photograph it.
            "--options-probe" => options_probe = args.next().map(PathBuf::from),
            "--options-flip-probe" => options_flip_probe = args.next().map(PathBuf::from),
            // Review tool: scroll the sheet body and photograph the field that was below the fold.
            "--sheet-scroll-probe" => sheet_scroll_probe = args.next().map(PathBuf::from),
            // Review tool: the three destructive actions, each confirmed and photographed.
            "--destroy-probe" => destroy_probe = args.next().map(PathBuf::from),
            // Review tool: sign in from the login form and list a file, for a packaged build.
            "--install-probe" => install_probe = args.next().map(PathBuf::from),
            "--zip-shot" => {
                let dir = args.next().map(PathBuf::from);
                let folder = args.next();
                if let (Some(dir), Some(folder)) = (dir, folder) {
                    zip_shot = Some((dir, folder));
                }
            }
            "--refuse-probe" => refuse_probe = args.next().map(PathBuf::from),
            "--move-probe" => move_probe = args.next().map(PathBuf::from),
            // Review tool: upload a file and capture the window while it runs.
            "--upload-probe" => {
                let dir = args.next().map(PathBuf::from);
                let file = args.next().map(PathBuf::from);
                if let (Some(dir), Some(file)) = (dir, file) {
                    upload_probe = Some((dir, file));
                }
            }
            "--path" => remote = args.next().unwrap_or_else(|| "/".into()),
            // The window a screenshot is taken at: most layout defects only show up
            // when the window is narrow, so the audit runs at two sizes.
            // Review tool: scroll the page before the shot, for the bottom of a tall page.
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

    if let Some(local) = upload {
        match app::upload_once(&server, &local, &remote) {
            Ok(()) => return,
            Err(err) => {
                eprintln!("kfiles-desktop: {}", err);
                std::process::exit(1);
            }
        }
    }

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
        screenshot,
        scroll,
        size,
        tab_probe,
        dialog_probe,
        menu_probe,
        search_probe,
        select_probe,
        preview_probe,
        login_probe,
        zip_shot,
        nav_probe,
        keys_probe,
        #[cfg(debug_assertions)]
        confirm_probe,
        #[cfg(debug_assertions)]
        account_probe,
        #[cfg(debug_assertions)]
        settings_probe,
        webhooks_probe,
        #[cfg(debug_assertions)]
        empty_probe,
        options_probe,
        options_flip_probe,
        sheet_scroll_probe,
        destroy_probe,
        install_probe,
        sort_probe,
        copy_probe,
        revoke_probe,
        refuse_probe,
        move_probe,
        upload_probe,
    }) {
        eprintln!("kfiles-desktop: {}", err);
        std::process::exit(1);
    }
}
