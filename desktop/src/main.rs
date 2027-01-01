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

#[cfg(probes)]
use std::path::PathBuf;

pub use kfiles_ui_gen::*;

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
    #[cfg(probes)]
    let mut screenshot: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut upload: Option<PathBuf> = None;
    let mut size: Option<(f32, f32)> = None;
    #[cfg(probes)]
    let mut tab_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut dialog_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut menu_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut search_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut select_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut preview_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut login_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut zip_shot: Option<(PathBuf, String)> = None;
    #[cfg(probes)]
    let mut nav_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut keys_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut webhooks_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut confirm_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut audit_fixture = false;
    #[cfg(probes)]
    let mut trash_notice_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut card_clip_probe = false;
    #[cfg(probes)]
    let mut fixture_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut save_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut drop_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut open_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut login_refused_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut pagination_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut motion_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut name_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut preview_gone_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut account_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut settings_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut empty_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut options_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut options_flip_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut sheet_scroll_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut install_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut sort_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut copy_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut error_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut gone_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut expired_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut design_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut slow_walk: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut token_double_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut press_double_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut zip_stop_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut press_audit_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut hang_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut revoke_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut refuse_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut move_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut upload_probe: Option<(PathBuf, PathBuf)> = None;
    #[cfg(probes)]
    let mut download_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut resume_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut zip_probe: Option<(PathBuf, String)> = None;
    #[cfg(probes)]
    let mut downloads_probe: Option<PathBuf> = None;
    #[cfg(probes)]
    let mut scroll: Option<f32> = None;
    #[cfg(probes)]
    let mut remote = String::from("/");
    // A probe flag with nothing after it cannot do its work, and silently opening the window
    // instead is how a run that was meant to measure something sat until it was killed. The
    // last token is the one case a per-flag check cannot see from inside the loop.
    if let Some(last) = std::env::args().last() {
        if last.starts_with("--") && last.ends_with("-probe") && last != "--probe-check" {
            eprintln!("kfiles-desktop: {} needs a value and got none", last);
            std::process::exit(2);
        }
    }
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        // What a packaged binary has to be able to say about itself: which build this is.
        // Without it there was no answer to "the version the binary prints".
        if arg == "--version" || arg == "-V" {
            println!("kfiles-desktop {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        match arg.as_str() {
            // A probe build says so, in one line, before it opens a window. A run that
            // leans on a probe asks this first: a binary compiled without the probes
            // answers "unknown argument" and exits non-zero, so the run fails loudly
            // instead of reading a probe that was never compiled in as a probe that
            // found nothing. The release build is expected to refuse it.
            #[cfg(probes)]
            "--probe-check" => {
                println!("probes on");
                return;
            }
            "--server" => server = args.next().unwrap_or_default(),
            #[cfg(probes)]
            "--screenshot" => screenshot = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--upload" => upload = args.next().map(PathBuf::from),
            // Review tool: prove a continued upload skips the chunks the server holds.
            #[cfg(probes)]
            "--resume-probe" => resume_probe = args.next().map(PathBuf::from),
            // Review tool: download a folder as a zip and print what came back.
            #[cfg(probes)]
            "--zip-probe" => {
                // Two values, and a missing one used to be ignored: the flag did nothing, the
                // window opened, and a run that was meant to measure a zip sat there until it
                // was killed. A flag that cannot do its work says so and stops.
                let dir = args.next().map(PathBuf::from);
                let folder = args.next();
                match (dir, folder) {
                    (Some(dir), Some(folder)) => zip_probe = Some((dir, folder)),
                    _ => {
                        eprintln!("kfiles-desktop: --zip-probe needs a directory and a folder: --zip-probe DIR FOLDER");
                        std::process::exit(2);
                    }
                }
            }
            // Review tool: what Export all and Backup all really return.
            #[cfg(probes)]
            "--downloads-probe" => downloads_probe = args.next().map(PathBuf::from),
            // Review tool: walk the focus chain and capture every stop.
            #[cfg(probes)]
            "--tab-probe" => tab_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--dialog-probe" => dialog_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--menu-probe" => menu_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--search-probe" => search_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--select-probe" => select_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--preview-probe" => preview_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--login-probe" => login_probe = args.next().map(PathBuf::from),
            // Review tool: photograph the window while a folder zip downloads.
            // Review tool: open the destinations menu and photograph it.
            #[cfg(probes)]
            "--nav-probe" => nav_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--keys-probe" => keys_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--webhooks-probe" => webhooks_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--confirm-probe" => confirm_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--audit-fixture" => audit_fixture = true,
            #[cfg(probes)]
            "--card-clip-probe" => card_clip_probe = true,
            #[cfg(probes)]
            "--trash-notice-probe" => trash_notice_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--fixture-probe" => fixture_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--save-probe" => save_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--drop-probe" => drop_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--open-probe" => open_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--login-refused-probe" => login_refused_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--pagination-probe" => pagination_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--motion-probe" => motion_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--name-probe" => name_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--preview-gone-probe" => preview_gone_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--account-probe" => account_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--settings-probe" => settings_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--empty-probe" => empty_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--sort-probe" => sort_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--copy-probe" => copy_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--error-probe" => error_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--gone-probe" => gone_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--expired-probe" => expired_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--design-probe" => design_probe = args.next().map(PathBuf::from),
            // Review tool: every screen twice, while its request is out and after it.
            #[cfg(probes)]
            "--slow-walk" => slow_walk = args.next().map(PathBuf::from),
            // Review tool: press the token button twice and count what the server holds.
            #[cfg(probes)]
            "--token-double-probe" => token_double_probe = args.next().map(PathBuf::from),
            // Review tool: press the Files buttons twice and count what went out.
            #[cfg(probes)]
            "--press-double-probe" => press_double_probe = args.next().map(PathBuf::from),
            // Review tool: kill the zip worker and watch the button come back.
            #[cfg(probes)]
            "--zip-stop-probe" => zip_stop_probe = args.next().map(PathBuf::from),
            // Review tool: the double-press count on the actions that change something.
            #[cfg(probes)]
            "--press-audit-probe" => press_audit_probe = args.next().map(PathBuf::from),
            // Review tool: how long the window waits on a server that never answers.
            #[cfg(probes)]
            "--hang-probe" => hang_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--revoke-probe" => revoke_probe = args.next().map(PathBuf::from),
            // Review tool: open the expiry list and photograph it.
            #[cfg(probes)]
            "--options-probe" => options_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--options-flip-probe" => options_flip_probe = args.next().map(PathBuf::from),
            // Review tool: scroll the sheet body and photograph the field that was below the fold.
            #[cfg(probes)]
            "--sheet-scroll-probe" => sheet_scroll_probe = args.next().map(PathBuf::from),
            // Review tool: the three destructive actions, each confirmed and photographed.
            // Review tool: sign in from the login form and list a file, for a packaged build.
            #[cfg(probes)]
            "--install-probe" => install_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--zip-shot" => {
                let dir = args.next().map(PathBuf::from);
                let folder = args.next();
                if let (Some(dir), Some(folder)) = (dir, folder) {
                    zip_shot = Some((dir, folder));
                }
            }
            #[cfg(probes)]
            "--refuse-probe" => refuse_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--move-probe" => move_probe = args.next().map(PathBuf::from),
            // Review tool: upload a file and capture the window while it runs.
            #[cfg(probes)]
            "--upload-probe" => {
                let dir = args.next().map(PathBuf::from);
                let file = args.next().map(PathBuf::from);
                match (dir, file) {
                    (Some(dir), Some(file)) => upload_probe = Some((dir, file)),
                    _ => {
                        eprintln!("kfiles-desktop: --upload-probe needs a directory and a file: --upload-probe DIR FILE");
                        std::process::exit(2);
                    }
                }
            }
            // Review tool: upload a file of its own, download it, and capture the strip
            // while the bytes are moving.
            #[cfg(probes)]
            "--download-probe" => download_probe = args.next().map(PathBuf::from),
            #[cfg(probes)]
            "--path" => remote = args.next().unwrap_or_else(|| "/".into()),
            // The window a screenshot is taken at: most layout defects only show up
            // when the window is narrow, so the audit runs at two sizes.
            // Review tool: scroll the page before the shot, for the bottom of a tall page.
            #[cfg(probes)]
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

    #[cfg(probes)]
    if let Some(local) = upload {
        match app::upload_once(&server, &local, &remote) {
            Ok(()) => return,
            Err(err) => {
                eprintln!("kfiles-desktop: {}", err);
                std::process::exit(1);
            }
        }
    }

    #[cfg(probes)]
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

    #[cfg(probes)]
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

    #[cfg(probes)]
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
        #[cfg(probes)]
        screenshot,
        #[cfg(probes)]
        scroll,
        size,
        #[cfg(probes)]
        tab_probe,
        #[cfg(probes)]
        dialog_probe,
        #[cfg(probes)]
        menu_probe,
        #[cfg(probes)]
        search_probe,
        #[cfg(probes)]
        select_probe,
        #[cfg(probes)]
        preview_probe,
        #[cfg(probes)]
        login_probe,
        #[cfg(probes)]
        zip_shot,
        #[cfg(probes)]
        nav_probe,
        #[cfg(probes)]
        keys_probe,
        #[cfg(probes)]
        confirm_probe,
        #[cfg(probes)]
        audit_fixture,
        #[cfg(probes)]
        card_clip_probe,
        #[cfg(probes)]
        trash_notice_probe,
        #[cfg(probes)]
        fixture_probe,
        #[cfg(probes)]
        save_probe,
        #[cfg(probes)]
        drop_probe,
        #[cfg(probes)]
        open_probe,
        #[cfg(probes)]
        login_refused_probe,
        #[cfg(probes)]
        pagination_probe,
        #[cfg(probes)]
        motion_probe,
        #[cfg(probes)]
        name_probe,
        #[cfg(probes)]
        preview_gone_probe,
        #[cfg(probes)]
        account_probe,
        #[cfg(probes)]
        settings_probe,
        #[cfg(probes)]
        webhooks_probe,
        #[cfg(probes)]
        empty_probe,
        #[cfg(probes)]
        options_probe,
        #[cfg(probes)]
        options_flip_probe,
        #[cfg(probes)]
        sheet_scroll_probe,
        #[cfg(probes)]
        install_probe,
        #[cfg(probes)]
        sort_probe,
        #[cfg(probes)]
        copy_probe,
        #[cfg(probes)]
        error_probe,
        #[cfg(probes)]
        gone_probe,
        #[cfg(probes)]
        expired_probe,
        #[cfg(probes)]
        design_probe,
        #[cfg(probes)]
        slow_walk,
        #[cfg(probes)]
        token_double_probe,
        #[cfg(probes)]
        press_double_probe,
        #[cfg(probes)]
        zip_stop_probe,
        #[cfg(probes)]
        press_audit_probe,
        #[cfg(probes)]
        hang_probe,
        #[cfg(probes)]
        revoke_probe,
        #[cfg(probes)]
        refuse_probe,
        #[cfg(probes)]
        move_probe,
        #[cfg(probes)]
        upload_probe,
        #[cfg(probes)]
        download_probe,
    }) {
        eprintln!("kfiles-desktop: {}", err);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod the_probe_gate {
    // A probe drives the window and photographs it: review machinery, never shipped. One
    // question answers it for the whole program - `cfg(probes)`, set in build.rs - so a
    // probe asks that question instead of each one remembering an attribute. These tests
    // read the source, because the mistake they exist for is a probe that compiles in
    // release: three were found in one, and one carried its gate twice while the probe
    // beside it had none.

    fn sources() -> Vec<(String, String)> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).expect("src directory") {
            let path = entry.expect("entry").path();
            if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                let text = std::fs::read_to_string(&path).expect("read source");
                out.push((path.display().to_string(), text));
            }
        }
        assert!(!out.is_empty(), "no sources read from {dir}");
        out
    }

    #[test]
    fn every_probe_asks_the_gate() {
        let mut ungated = Vec::new();
        for (path, text) in sources() {
            let lines: Vec<&str> = text.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                if !line.starts_with("fn ") {
                    continue;
                }
                let name = line[3..].split('(').next().unwrap_or("");
                if !name.contains("probe") {
                    continue;
                }
                let before = lines[..i].iter().rev().find(|l| !l.trim().is_empty());
                if before.map(|l| l.trim()) != Some("#[cfg(probes)]") {
                    ungated.push(format!("{}:{} {}", path, i + 1, name));
                }
            }
        }
        assert!(
            ungated.is_empty(),
            "probe functions with no gate:\n{}",
            ungated.join("\n")
        );
    }

    #[test]
    fn the_old_attribute_decides_nothing() {
        let needle = ["debug", "_assertions"].concat();
        let mut left = Vec::new();
        for (path, text) in sources() {
            for (i, line) in text.lines().enumerate() {
                if line.contains(&needle) {
                    left.push(format!("{}:{} {}", path, i + 1, line.trim()));
                }
            }
        }
        assert!(
            left.is_empty(),
            "the old attribute still decides something:\n{}",
            left.join("\n")
        );
    }
}
