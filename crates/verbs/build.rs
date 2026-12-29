//! Sets `cfg(shared_generics)` when rustc shares generic instantiations
//! across crates: by default at opt-level 0, 1, `s` and `z`. The
//! monomorphisation anchors (`src/mono_anchors.rs`) pay only there; at
//! opt-level 2 or 3 every crate codegens its own copies anyway, and an
//! anchored instantiation would be extra work nothing reads.

fn main() {
    println!("cargo::rustc-check-cfg=cfg(shared_generics)");
    println!("cargo::rerun-if-env-changed=OPT_LEVEL");
    let level = std::env::var("OPT_LEVEL").unwrap_or_default();
    if matches!(level.as_str(), "0" | "1" | "s" | "z") {
        println!("cargo::rustc-cfg=shared_generics");
    }
}
