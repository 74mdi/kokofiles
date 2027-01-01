fn main() {
    // The UI source lives beside the app crate, not in here: ui/ is where a person edits
    // the window, and moving it into this crate would be moving the thing they open.
    println!("cargo:rerun-if-changed=../ui");
    println!("cargo:rerun-if-changed=../assets");
    slint_build::compile("../ui/app.slint").expect("slint build failed");
}
