//! Review probes for PR 11151 at the kernel, as a test target of their own:
//! a blend of a `⊔` against points sampled in what the blend of each piece
//! alone adds.
#![allow(dead_code, unused_imports, unused_macros, clippy::all, clippy::pedantic, clippy::restriction)]

#[path = "../tests/common/mod.rs"]
mod common;
#[path = "../tests/mate2_common/mod.rs"]
mod mate2_common;
#[path = "../tests/revolve_common/mod.rs"]
mod revolve_common;
#[path = "../tests/seam_region_common/mod.rs"]
mod seam_region_common;
#[path = "../tests/band_mixed_corner.rs"]
mod band_mixed_corner;
/// The one helper `band_mixed_corner` takes from this suite.
mod band_mixed_vertex {
    use topo::{Body, VertexKey};
    pub(crate) fn vertex_at(body: &Body<f64>, q: [f64; 3]) -> VertexKey {
    body.vertices()
        .find(|(_, v)| {
            let p = body.get_point(v.point).unwrap();
            (p.x - q[0]).abs() + (p.y - q[1]).abs() + (p.z - q[2]).abs() < 1e-12
        })
        .map(|(k, _)| k)
        .unwrap_or_else(|| panic!("a vertex at {q:?}"))
}
}
#[path = "../tests/band_mixed_corner_reach.rs"]
mod band_mixed_corner_reach;
#[path = "../tests/blend_band_reach_oracle.rs"]
mod blend_band_reach_oracle;

#[path = "../tests/blend_band_reach.rs"]
mod blend_band_reach;
#[path = "../tests/blend_band_reach_rows.rs"]
mod blend_band_reach_rows;
#[path = "../tests/band_reads_three_ways.rs"]
mod band_reads_three_ways;
#[path = "../tests/blend_per_shell_carry.rs"]
mod blend_per_shell_carry;
#[path = "../tests/line_contact_support.rs"]
mod line_contact_support;
#[path = "../tests/a_blend_names_a_line_contact_as_its_site.rs"]
mod a_blend_names_a_line_contact_as_its_site;
#[path = "../tests/a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs"]
mod a_line_contact_fuses_its_caps_whatever_rings_they_hold;
#[path = "../tests/what_a_band_adds_is_read_whole.rs"]
mod what_a_band_adds_is_read_whole;
#[path = "fuzz.rs"]
mod fuzz;
