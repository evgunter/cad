//! Export the M2 acceptance bodies as binary STL for external
//! verification (the CI admesh job): builds each body through the
//! public profile/sweep APIs, pre-flights our own validators
//! (tier 1–3 incl. the +V invariant, `mesh::validate::check_mesh`),
//! then writes `<outdir>/<name>.stl` through `mesh::read_bounds`, which
//! is what says each solid's mesh bounds a region.
//!
//! Usage: `cargo run -p stl --example export_acceptance -- <outdir>`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// The same acceptance-body builders the export tests use (shared by
// include — examples and integration tests are sibling targets).
#[path = "../tests/common/mod.rs"]
mod common;

use geom_core::Tol;
use mesh::validate::{check_mesh, signed_volume, triangle_count};

/// The resolution the exported bodies' exact volume and area are read
/// at: 1024·ε of mean boundary displacement. The printed numbers stand
/// beside admesh's mesh-side ones, which agree only to the tessellation's
/// chord tolerance, so any resolution far finer than the mesh serves;
/// this one is the suites' (`topo::test_support::pinned_resolution`),
/// stated here because an example is no test and carries no test
/// vocabulary.
fn resolution(tol: Tol) -> topo::Question<f64> {
    topo::Settle::Resolution(quantity::Length::from_meters(1024.0 * tol.eps()))
        .within(topo::Budget::readings(65536.0))
}

fn main() {
    let tol = Tol::try_witness().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });
    let outdir = std::env::args()
        .nth(1)
        .expect("usage: export_acceptance <outdir>");
    std::fs::create_dir_all(&outdir).expect("create outdir");
    for (name, body, delta) in common::acceptance_bodies() {
        let body = topo::finish(topo::Built::of(body), tol)
            .unwrap_or_else(|e| panic!("{name}: tier-3 validation failed: {e:?}"));
        let props = topo::mass_properties(&body, tol, resolution(tol))
            .expect("mass properties")
            .met()
            .expect("the resolution is met");
        let mesh = mesh::tessellate(&body, delta, tol).expect("tessellate");
        check_mesh(&mesh).unwrap_or_else(|e| panic!("{name}: check_mesh failed: {e:?}"));
        let v = signed_volume(&mesh);
        let path = format!("{outdir}/{name}.stl");
        let mut file = std::fs::File::create(&path).expect("create stl file");
        stl::write_binary(
            &mesh::read_bounds(&mesh).expect("the mesh bounds a region"),
            &stl::BinaryOptions::default(),
            &mut file,
        )
        .expect("write stl");
        println!(
            "exported {path}: {} triangles, V_exact = {:.6}, V_mesh = {v:.6}, A_exact = {:.6}",
            triangle_count(&mesh),
            props.volume,
            props.surface_area,
        );
    }
}
