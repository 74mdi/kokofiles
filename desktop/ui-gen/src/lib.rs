// The window's Slint UI as Rust, in a crate of its own.
//
// Why this is not part of the app. Slint turns ui/app.slint into one Rust module, 158k
// lines and 14 MB of it today, and rustc wants most of this box's memory to type-check
// that module. While it sat in the same crate as the app, every change to the app
// recompiled both together and the compile was killed before it finished, so a desktop
// change could not be looked at here at all; the published release was the first time
// anyone saw it. Split out, the generated module is compiled once and cached, and a
// change to the app recompiles the app.
//
// The items keep the names they had: the app re-exports them at its own root, so
// AppWindow and the rest are where they always were.

include!(concat!(env!("OUT_DIR"), "/app.rs"));

pub use slint_generatedAppWindow::*;
