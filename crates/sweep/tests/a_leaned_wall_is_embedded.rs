//! **The embedding question reads an elliptic wall**: bodies extruded along a
//! lean hold, and one whose leaned wall runs through another face does not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_plane_splits_a_leaned_wall::{DISC, LEAN, both, tol};
use crate::a_round_wall_clear_of_a_leaned_one_combines::{disc, solid};
use crate::an_arc_extrudes_along_any_lean::{BORE, Bulges, CONCAVE, OBROUND, ROUNDED};
use geom::Surface;
use geom_core::Band;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{Body, Geometric};

/// The question's verdict on every face of `body`, on fixture facts: a body
/// that crosses itself does not finish.
fn verdict(body: &Body<f64>) -> Embedding {
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 8192,
    };
    let faces = body.faces().map(|(f, _)| f).collect();
    embedded(
        &Geometric::fixture(body),
        faces,
        Band::linear(tol()).unwrap(),
        budgets,
    )
    .verdict
}

/// Each leaned body holds. Red if a reading the round wall has is not had by
/// the elliptic one.
#[test]
fn a_leaned_body_is_embedded() {
    let shapes: [(&str, &[Bulges]); 3] = [
        ("disc", &[DISC]),
        ("obround", &[OBROUND]),
        ("drawn-in plate", &[CONCAVE]),
    ];
    for (what, loops) in shapes {
        let [body, _] = both::<f64>(loops, LEAN);
        assert_eq!(verdict(&body), Embedding::Embedded, "{what}");
    }
}

/// Red if a body whose solids or walls cross reads embedded; the twin, clear
/// by `CLEAR`, reads embedded, so nothing but the crossing is refused.
const CLEAR: f64 = 1e-3;

/// The post along [`LEAN`], and a second solid with its near side `by` past
/// the post's wall: a peg beside it, touching away from every edge; the same
/// at the post's top rim; and a brick over its top vertex.
fn beside_the_post(by: f64) -> Vec<(&'static str, Body<f64>)> {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let run = LEAN[0].hypot(LEAN[1]);
    let (along, across) = (
        [LEAN[0] / run, LEAN[1] / run],
        [-LEAN[1] / run, LEAN[0] / run],
    );
    // The post's section at the height `z` is the unit disc `run·z/h` along.
    let peg = |z: f64| {
        let (t, s, r) = (run * z / LEAN[2], 1.2 - by, 0.2);
        let at = [0, 1].map(|k| along[k] * t + across[k] * s);
        solid::<f64>(&[disc(at[0], at[1], r)], -1.0, [0.0, 0.0, 4.0])
    };
    let (x, y) = (LEAN[0] + 1.0 - by, LEAN[1]);
    let brick = vec![
        (x, y - 0.3, 0.0),
        (x + 1.0, y - 0.3, 0.0),
        (x + 1.0, y + 0.3, 0.0),
        (x, y + 0.3, 0.0),
    ];
    let brick = solid::<f64>(&[brick], LEAN[2] - 0.5, [0.0, 0.0, 1.0]);
    [
        ("away from every edge", peg(1.0)),
        ("at the rim", peg(LEAN[2])),
        ("at the vertex", brick),
    ]
    .into_iter()
    .map(|(what, tool)| {
        let mut body: Body<f64> = (*post).clone().into_body();
        topo::graft_disjoint(&mut body, &tool).unwrap();
        (what, body)
    })
    .collect()
}

#[test]
fn a_solid_through_a_leaned_wall_is_never_embedded() {
    for (what, body) in beside_the_post(-CLEAR) {
        assert_eq!(verdict(&body), Embedding::Embedded, "{what}, clear");
    }
    for by in [1e-2, 1e-4] {
        for (what, body) in beside_the_post(by) {
            let got = verdict(&body);
            assert!(got != Embedding::Embedded, "{what}, {by} through");
        }
    }
}

/// `tan(asin(0.6)/2)`, the bulge of the unit circle's arc over a chord of 1.2.
const FLAT: f64 = 1.0 / 3.0;

#[test]
fn a_flat_turned_through_its_leaned_wall_is_never_embedded() {
    let bow: &'static [_] = vec![(0.8, -0.6, FLAT), (0.8, 0.6, 0.0)].leak();
    let [body, _] = both::<f64>(&[bow], LEAN);
    assert_eq!(verdict(&body), Embedding::Embedded, "as built");
    let flat = body
        .faces()
        .find(|&(f, _)| {
            matches!(body.face_surface(f), Ok(Surface::Plane { frame }) if frame.axis().z.abs() < 0.9)
        })
        .map(|(_, face)| face.surface)
        .unwrap();
    for turn in [0.3_f64, 0.05, 1e-3] {
        // A wedge with one wall on the chord turned about `(0.8, 0.6)`, into
        // the arc.
        let (sin, cos) = turn.sin_cos();
        let end = (0.8 + 1.2 * sin, 0.6 - 1.2 * cos);
        let wedge = vec![(0.8, 0.6, 0.0), (end.0, end.1, 0.0), (3.0, 0.0, 0.0)];
        let wedge = solid::<f64>(&[wedge], 0.0, LEAN);
        let plane = wedge
            .faces()
            .filter_map(|(f, _)| wedge.face_surface(f).ok())
            .find(|s| {
                let Surface::Plane { frame } = s else {
                    return false;
                };
                let off = |x: f64, y: f64| {
                    let d = geom_core::Point3::new(x, y, 0.0) - frame.origin();
                    d.dot(frame.axis()).abs() < 1e-12
                };
                off(0.8, 0.6) && off(end.0, end.1) && frame.axis().z.abs() < 0.9
            })
            .cloned()
            .unwrap();
        let moved = body.with_surface_moved_for_tests(flat, plane).unwrap();
        let got = verdict(&moved);
        assert!(got != Embedding::Embedded, "turned by {turn}");
    }
}

#[test]
fn an_oval_bore_through_its_blocks_side_is_never_embedded() {
    let [body, _] = both::<f64>(&[ROUNDED, BORE], LEAN);
    let sized = |by: f64| {
        let mut moved: Body<f64> = (*body).clone().into_body();
        for (f, face) in body.faces() {
            let Ok(&Surface::EllipticCylinder { frame, section }) = body.face_surface(f) else {
                continue;
            };
            // The bore's radius is 0.6; the corners' are 1 and 0.05.
            if (section.greatest() - 0.6).abs() > 0.1 {
                continue;
            }
            let section =
                geom::SectionAxes::fixture(section.semi_u() * by, section.semi_v() * by, tol());
            let wall = Surface::EllipticCylinder { frame, section };
            moved = moved
                .with_surface_moved_for_tests(face.surface, wall)
                .unwrap();
        }
        moved
    };
    assert_eq!(verdict(&sized(1.0)), Embedding::Embedded, "as built");
    assert!(verdict(&sized(4.0)) != Embedding::Embedded, "swollen");
}
