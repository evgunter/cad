#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, dead_code)]
// REVIEW probe (PR 11156, never merged): the PR's own rows, linked alone.
// `cargo test -p sweep --example review_rows`

#[path = "../tests/a_join_builds_one_body_in_every_order.rs"]
mod a_join_builds_one_body_in_every_order;
/// The helpers the rows take from that file, copied.
mod join_pierce_runs_sweep {
use geom_core::{Point3, Tol};
use topo::Body;
use topo::test_support as fixtures;
pub(crate) const SIDE: f64 = 4.0;
pub(crate) fn tol() -> Tol {
    Tol::witness()
}
fn unit(m: [f64; 3]) -> [f64; 3] {
    let n = m.iter().map(|c| c * c).sum::<f64>().sqrt();
    m.map(|c| c / n)
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(crate) fn frame(m: [f64; 3], psi: f64) -> [[f64; 3]; 3] {
    let m = unit(m);
    let seed = if m[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u0 = unit(cross(seed, m));
    let w0 = cross(m, u0);
    let (c, s) = (psi.cos(), psi.sin());
    let u = [0, 1, 2].map(|i| c * u0[i] + s * w0[i]);
    let w = cross(m, u);
    [u, w, m]
}
pub(crate) fn cube_at(v: [f64; 3], f: [[f64; 3]; 3], lo: [f64; 3]) -> Body<f64> {
    cube_sized(v, f, lo, SIDE)
}
fn cube_sized(v: [f64; 3], f: [[f64; 3]; 3], lo: [f64; 3], side: f64) -> Body<f64> {
    let [u, w, m] = f;
    fixtures::mapped_cube::<f64>(
        move |x, y, z| {
            let (a, b, c) = (lo[0] + side * x, lo[1] + side * y, lo[2] + side * z);
            Point3::new(
                v[0] + a * u[0] + b * w[0] + c * m[0],
                v[1] + a * u[1] + b * w[1] + c * m[1],
                v[2] + a * u[2] + b * w[2] + c * m[2],
            )
        },
        tol(),
    )
}
pub(crate) fn direction(i: u32, j: u32) -> [f64; 3] {
    let theta = std::f64::consts::TAU * (f64::from(i) + 0.37) / 12.0;
    let phi = (f64::from(j) - 3.0) * 0.4 + 0.05;
    [theta.cos() * phi.cos(), theta.sin() * phi.cos(), phi.sin()]
}
}
fn main() {}
#[path = "../tests/a_bored_prism_meets_a_round_body_in_every_order.rs"]
mod a_bored_prism_meets_a_round_body_in_every_order;
#[path = "../tests/a_lump_cut_by_a_slab_is_one_body_however_it_is_written.rs"]
mod a_lump_cut_by_a_slab_is_one_body_however_it_is_written;
#[path = "../tests/a_ring_joined_along_its_face_goes_with_its_partner.rs"]
mod a_ring_joined_along_its_face_goes_with_its_partner;
