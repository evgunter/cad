//! **What a face reads beside an edge of the other solid that lies in it**
//! ([`super::beside_edges`], [`super::super::join::out_of_boundary`]): on one
//! stepped solid, whose top at `z = 1` ends at an edge where the solid rises
//! and at one where it drops.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/boolean/shell_witness.rs",
    "crates/topo/src/boolean/join.rs",
    "crates/topo/src/boolean/tables.rs",
    "crates/topo/src/edge_wedge.rs",
];

use super::super::join::out_of_boundary;
use super::{Beside, Settled, beside_edges};
use crate::body::Body;
use crate::boolean::{EfContact, Operand, SideCode};
use crate::entity::{EdgeKey, FaceKey};
use crate::face_boxes::Indexed;
use crate::test_support_fixtures::{FaceGeometry, brick, prism_ops};
use geom_core::ladder::Rung;
use geom_core::{Band, Point3, Tol, Vec3};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The solid under the steps: it drops at `x = 1` and rises at `x = 2`.
fn stepped() -> Body<f64> {
    let profile = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 2.0),
        (2.0, 2.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 0.5),
        (0.0, 0.5),
    ];
    let mut body = Body::new();
    let map = |x, z, y: f64| Point3::new(x, 1.0 - y, z);
    prism_ops(
        &mut body,
        &profile,
        (0.0, 1.0),
        map,
        FaceGeometry::Certified,
        tol(),
    );
    body
}

/// The solid's edge at `x`, `z = 1`.
fn edge_at(body: &Body<f64>, x: f64) -> EdgeKey {
    let on = |p: Point3<f64>| (p.x - x).abs().max((p.z - 1.0).abs()) < 1e-12;
    let mut found = body.edges().map(|(e, _)| e).filter(|&e| {
        let curve = body.edge(e).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        on(curve.carrier().eval(t0)) && on(curve.carrier().eval(t1))
    });
    let edge = found.next().unwrap();
    assert!(found.next().is_none(), "one edge at {x}");
    edge
}

/// **Every side a line can leave a direction to**, and a side in band kept.
/// At the drop the material fills a quarter turn, at the rise three.
#[test]
fn a_line_reads_each_side_and_keeps_one_in_band() {
    let body = stepped();
    let indexed = Indexed::fresh(&body, band());
    // Off the top by three times the zero over the edge's metre: in band.
    let off = 3.0 * tol().eps();
    let left = Vec3::new(-1.0, 0.0, 0.0);
    let right = -left;
    let up = Vec3::new(0.0, 0.0, 1.0);
    for (x, into, want) in [
        (1.0, left, Some(Some(SideCode::Out))),
        (1.0, right, Some(None)),
        (1.0, right - up, Some(Some(SideCode::In))),
        (1.0, left - up, Some(Some(SideCode::Out))),
        (2.0, right, Some(Some(SideCode::In))),
        (2.0, left, Some(None)),
        (2.0, right - up, Some(Some(SideCode::In))),
        (2.0, left + up, Some(Some(SideCode::Out))),
        (1.0, right + up * off, None),
        (1.0, right - up * off, None),
        (2.0, left + up * off, None),
    ] {
        let q = Point3::new(x, 0.5, 1.0);
        let read = out_of_boundary((&indexed, Operand::B), q, (into, 1.0), band()).unwrap();
        let read = match read {
            Rung::Answers(side) => Some(Some(side.unwrap())),
            Rung::Passes => Some(None),
            Rung::InBand(()) => None,
            other => panic!("{x} {into:?}: {other:?}"),
        };
        assert_eq!(read, want, "at x = {x}, {into:?}");
    }
}

/// **A face over both edges reads two sides, and names both.** A face that
/// ends between them reads the one it holds, and one that holds neither reads
/// along.
#[test]
fn a_face_over_a_rise_and_a_drop_takes_neither_side() {
    let other = stepped();
    let indexed = Indexed::fresh(&other, band());
    let [drop, rise] = [1.0, 2.0].map(|x| edge_at(&other, x));
    let read = |x: (f64, f64)| {
        let slab = brick::<f64>(x, (0.0, 1.0), (0.0, 1.0), tol());
        let top = |f: &FaceKey| {
            crate::face_normal::face_plane(&slab, *f).is_some_and(|p| p.normal.z == 1.0)
        };
        let face = slab.faces().map(|(f, _)| f).find(top).unwrap();
        let riding = [drop, rise].map(|edge| (Operand::B, EfContact { edge, face }));
        let edges = Settled {
            pairs: &[],
            riding: &riding,
            working: &other,
        };
        beside_edges(&slab, &[face], (&indexed, Operand::B), edges, band()).unwrap()
    };
    match read((0.5, 2.5)) {
        Beside::Parted(edges) => assert_eq!(edges, [drop, rise].map(|e| (Operand::B, e))),
        _ => panic!("over both"),
    }
    let side = |read| match read {
        Beside::Side(side) => Some(side),
        Beside::Along => None,
        _ => panic!("a side or none"),
    };
    assert_eq!(side(read((0.5, 1.5))), Some(super::Strict::Out));
    assert_eq!(side(read((1.5, 2.5))), Some(super::Strict::In));
    assert_eq!(side(read((1.2, 1.8))), None);
}
