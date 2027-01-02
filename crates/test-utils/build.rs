//! Hands the crate the optimisation level cargo builds it at, so a row
//! can state a budget for the levels the product ships at
//! (`test_utils::own_thread::LIBRARY_OPT_LEVEL`).

fn main() {
    // Cargo sets `OPT_LEVEL` for a build script to the level of the
    // crate it builds: 0 in a plain dev build, 1 in the per-PR gate's
    // libraries, 3 in release.
    let level = std::env::var("OPT_LEVEL").unwrap_or_else(|_| "unknown".to_owned());
    println!("cargo:rustc-env=CAD_TEST_UTILS_OPT_LEVEL={level}");
}
