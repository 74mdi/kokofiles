fn main() {
    // One gate for every probe. A probe is review machinery: it drives the window and
    // photographs it, and it must not be in a shipped binary. It used to be
    // #[cfg(debug_assertions)] written beside each probe, which is one fact in three
    // hundred places - a probe could be added without it, or given it twice, and both
    // happened. Now the whole program asks one question, `cfg(probes)`, answered here and
    // nowhere else. Debug builds have probes; release builds do not.
    println!("cargo:rerun-if-env-changed=PROFILE");
    if std::env::var("PROFILE").as_deref() == Ok("debug") {
        println!("cargo:rustc-cfg=probes");
    }
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=assets");
    slint_build::compile("ui/app.slint").expect("slint build failed");
}
