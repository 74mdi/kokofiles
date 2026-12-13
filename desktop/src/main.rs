// KFiles desktop: Rust and Slint, drawing the web client's design itself.
//
//   kfiles-desktop                       connect to the last server, or ask
//   kfiles-desktop --server http://host  start against a given server
//   kfiles-desktop --screenshot DIR      render the window to DIR and exit
//
// The window is the only thing this process draws; there is no webview and no
// native widget anywhere in it.

mod api;
mod app;
mod format;
mod theme;

use std::path::PathBuf;

slint::include_modules!();
pub use slint_generatedAppWindow::*;

fn main() {
    let mut server = String::new();
    let mut screenshot: Option<PathBuf> = None;
    let mut upload: Option<PathBuf> = None;
    let mut remote = String::from("/");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--server" => server = args.next().unwrap_or_default(),
            "--screenshot" => screenshot = args.next().map(PathBuf::from),
            "--upload" => upload = args.next().map(PathBuf::from),
            "--path" => remote = args.next().unwrap_or_else(|| "/".into()),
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

    if let Err(err) = app::run(app::Options { server, screenshot }) {
        eprintln!("kfiles-desktop: {}", err);
        std::process::exit(1);
    }
}
