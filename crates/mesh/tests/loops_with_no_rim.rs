//! **A curved face whose loop has NO RIM**, and what the chart lane's
//! domain read answers for it, on every chart kind.
//!
//! A rim-free loop is all meridians. Two meridians on two distinct
//! columns that meet at the chart's poles bound a domain (the ball's
//! bands, the rimless lune); a loop on one column bounds nothing, and
//! its lift winds the chart or stores nothing to read:
//!
//! * **no junction on the chart axis** — a torus face bounded by one
//!   meridian circle, and a cylinder face bounded by one generator.
//!   Neither chart has a pole for a meridian to end on: the torus's lift
//!   winds the chart once (`DomainUnread { OuterOpen }`), and the
//!   cylinder's stores no row (`Gap`).
//! * **one edge's openings** — the one-face cone whose loop is a single
//!   generator from the apex, which stores no row and refuses `Gap`. The
//!   one-face sphere whose loop is a single seam walked both ways is not
//!   in the class: its two ends are the chart's poles, and its lift
//!   places the seam's two traversals a period apart (the one-face ball,
//!   `the_one_face_ball.rs`).
//! * **the positive controls**, which must still mesh: the ball's two
//!   pole-to-pole bands and the rimless lune, and the spur-wearing cap in
//!   `loops_the_meridian_guard_admits.rs`, whose loop carries a rim.
//!
//! Two members are rowed for what answers: a slit bounded by two
//! COINCIDENT edges stores no lift and cannot be minted one
//! (`work/tesslane/two-coincident-edges-open-two-columns-that-are-one.md`),
//! and the sphere cut along a whole great circle through both poles,
//! tier-3 VALID, whose meridian arc carries a pole mid-edge: its lift
//! winds the chart. The bodies come through the Euler doors.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use common::{ball, sphere_wedge};
use geom_core::Tol;

/// **The positive controls: rim-free loops that mesh.** The ball's one
/// face, its loop walking one wrap meridian pole to pole and back, and
/// the rimless lune, whose two meridians are two edges meeting at the
/// poles, are rim-free loops, and they mesh watertight. Their u-extents
/// are the whole turn and the wedge angle, so nothing about the guard
/// reads a width: these pass it on the same incidence question the
/// refusals fail.
#[test]
fn a_rim_free_loop_whose_openings_are_two_edges_still_meshes() {
    let tol = Tol::witness();
    for (name, body) in [
        ("ball, one wrap meridian", ball()),
        ("rimless lune over theta = 2", sphere_wedge(2.0)),
    ] {
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()), "{name}");
        let mesh = mesh::tessellate(&body, 0.05, tol).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for patch in &mesh.patches {
            assert!(
                !patch.triangles.is_empty(),
                "{name}: every face emits triangles"
            );
        }
    }
}
