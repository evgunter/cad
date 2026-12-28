//! **What a face reads beside an edge of the other solid that lies in it**
//! ([`super::beside_edges`], [`super::super::join::material_beside`]): on one
//! stepped solid, whose top at `z = 1` ends at an edge where the solid rises
//! and at one where it drops.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/boolean/shell_witness.rs",
    "crates/topo/src/boolean/join.rs",
    "crates/topo/src/boolean/tables.rs",
    "crates/topo/src/link.rs",
];

use super::super::join::{LineAt, material_beside};
use super::{Against, Beside, Settled, beside_edges, complex_side};
use crate::body::Body;
use crate::boolean::{Operand, RidingEdge};
use crate::entity::{EdgeKey, FaceKey};
use crate::face_boxes::Indexed;
use crate::stands::Strict;
use crate::test_support_fixtures::{FaceGeometry, brick, prism_ops};
use geom_core::ladder::Rung;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Band, Bounds, Decide, Interval, ParamSymbol, Point3, Real, Sym, SymBudget, Tol, Vec3,
};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A length in the middle of the band.
fn in_band() -> f64 {
    0.5 * (band().zero() + band().escalate())
}

/// The edge of the rows at `(x, 1)`, along `y`, read as far out as `len`.
fn edge_line(x: f64, len: f64) -> LineAt<f64> {
    let at = |y| Point3::new(x, y, 1.0);
    LineAt {
        at: at(0.5),
        along: Vec3::new(0.0, 1.0, 0.0),
        extent: geom_core::test_support::fixture_lever(len),
        ends: [at(0.0), at(1.0)],
    }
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
    // Off the top by this over the edge's metre: in band.
    let off = in_band();
    let left = Vec3::new(-1.0, 0.0, 0.0);
    let right = -left;
    let up = Vec3::new(0.0, 0.0, 1.0);
    for (x, into, want) in [
        (1.0, left, Some(Some(Strict::Out))),
        (1.0, right, Some(None)),
        (1.0, right - up, Some(Some(Strict::In))),
        (1.0, left - up, Some(Some(Strict::Out))),
        (2.0, right, Some(Some(Strict::In))),
        (2.0, left, Some(None)),
        (2.0, right - up, Some(Some(Strict::In))),
        (2.0, left + up, Some(Some(Strict::Out))),
        (1.0, right + up * off, None),
        (1.0, right - up * off, None),
        (2.0, left + up * off, None),
        // One face in band, and the other settles the side.
        (1.0, left + up * off, Some(Some(Strict::Out))),
        (1.0, left - up * off, Some(Some(Strict::Out))),
        (2.0, right + up * off, Some(Some(Strict::In))),
    ] {
        let line = edge_line(x, 1.0);
        let near = indexed.near().holding(line.at);
        let (read, run) = geom_core::k_stats::detached(|| {
            material_beside((&body, Operand::B), &near, &line, into, band()).unwrap()
        });
        let left = run.recorded().escalations.len();
        let read = match read {
            Rung::Answers(side) => Some(Some(side.unwrap())),
            Rung::Passes => Some(None),
            Rung::InBand(()) => None,
            other => panic!("{x} {into:?}: {other:?}"),
        };
        assert_eq!(read, want, "at x = {x}, {into:?}");
        // One that answers or runs along rests on nothing that it left in band.
        assert_eq!(
            left > 0,
            want.is_none(),
            "at x = {x}, {into:?}: {left} open"
        );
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
        let riding = [drop, rise].map(|edge| RidingEdge {
            of: Operand::B,
            edge,
            face,
        });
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
    assert_eq!(side(read((0.5, 1.5))), Some(Strict::Out));
    assert_eq!(side(read((1.5, 2.5))), Some(Strict::In));
    assert_eq!(side(read((1.2, 1.8))), None);
}

/// A solid whose top at `z = 1` bends down past `x = 2` by `slope`, with a slot
/// in the top between `x = 0.6` and `0.7` where `slotted`.
fn creased<T: Decide + crate::props::AtRestPolicy>(slope: T, slotted: bool) -> Body<T> {
    let mut profile = vec![(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (2.0, 1.0)];
    if slotted {
        profile.extend([(0.7, 1.0), (0.7, 0.5), (0.6, 0.5), (0.6, 1.0)]);
    }
    profile.push((0.0, 1.0));
    let k = T::from_f64;
    let map = |x, z, y: f64| {
        let bent = x == 3.0 && z == 1.0;
        Point3::new(k(x), k(1.0 - y), if bent { k(z) - slope } else { k(z) })
    };
    let mut body = Body::new();
    let faces = FaceGeometry::Certified;
    prism_ops(&mut body, &profile, (0.0, 1.0), map, faces, tol());
    body
}

/// **Two faces that lie in band of each other leave a direction between them
/// open**, on an arm long enough to part it from each. One in front of both or
/// behind both needs no order of the two.
#[test]
fn a_crease_in_band_leaves_a_direction_between_its_faces_open() {
    // The crease is read on an arm of two to three metres here.
    let bend = in_band() / 2.5;
    let body = creased(bend, false);
    let indexed = Indexed::fresh(&body, band());
    let line = edge_line(2.0, 1e4);
    let read = |down: f64| {
        let into = Vec3::new(1.0, 0.0, -down * bend);
        let near = indexed.near().holding(line.at);
        material_beside((&body, Operand::B), &near, &line, into, band()).unwrap()
    };
    assert!(matches!(read(0.5), Rung::InBand(())), "between the two");
    assert!(
        matches!(read(2.0), Rung::Answers(Ok(Strict::In))),
        "under both"
    );
    assert!(
        matches!(read(-1.0), Rung::Answers(Ok(Strict::Out))),
        "over both"
    );
}

/// What a slab's foot, on the creased solid from `x = 0.5` to a tenth past the
/// crease, is to that solid. A crease in band drops from it there by less than ε,
/// so every point of it tried is on the solid's top, and by more than ε over the
/// crease's own metre. `Some(None)` for
/// no side, `None` undecided.
// bounds: driver — a row that calls `Indexed::fresh`, which carries the bound
fn beside_the_crease<T: Decide + Bounds + crate::props::AtRestPolicy>(
    slope: T,
    slotted: bool,
) -> Option<Option<Strict>> {
    let building = geom_core::k_stats::Bracket::open();
    let other = creased(slope, slotted);
    let slab = brick::<T>((0.5, 2.1), (0.0, 1.0), (1.0, 1.5), tol());
    // On `z = 1`, over the box too.
    let level = |p: Point3<T>| p.z.lo() == 1.0 && p.z.hi() == 1.0;
    let flat = |f: &FaceKey| {
        let edges = slab.proven_face(*f).edges();
        let mut ends = edges.iter().flat_map(|e| e.ends);
        ends.all(|v| level(*slab.get_point(slab.get_vertex(v).unwrap().point).unwrap()))
    };
    let face = slab.faces().map(|(f, _)| f).find(flat).unwrap();
    let edges = other.edges().map(|(edge, _)| edge);
    let riding: Vec<_> = (edges.map(|edge| RidingEdge {
        of: Operand::B,
        edge,
        face,
    }))
    .filter(|line| {
        let curve = other.edge(line.edge).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        let ends = [t0, t1].map(|t| curve.carrier().eval(t));
        ends.into_iter().all(level)
    })
    .collect();
    drop(building);
    let indexed = Indexed::fresh(&other, band());
    let settled = Settled {
        pairs: &[],
        riding: &riding,
        working: &other,
    };
    let shell = slab.get_face(face).unwrap().shell;
    let other = (&indexed, Operand::B);
    let read = complex_side(&slab, &[face], other, Some((shell, settled)), band(), tol());
    match read.unwrap() {
        Against::Off(side) => Some(Some(side)),
        Against::NoSide => Some(None),
        Against::Undecided(_) => None,
    }
}

/// **A line left in band keeps the question open where no other answers**, and
/// one that answers settles it.
#[test]
fn a_line_in_band_keeps_the_question_open() {
    let bend = in_band();
    assert_eq!(beside_the_crease(bend, false), None);
    assert_eq!(beside_the_crease(0.0, false), Some(None));
    assert_eq!(beside_the_crease(bend, true), Some(Some(Strict::Out)));
}

/// **One line open while another answers.** At a point the answer stands, and
/// the open line leaves nothing on the record. Over a box the open line may
/// answer otherwise at a member, so the question stays open, and the box is
/// split. A box over which the line reads one thing, past the band or within
/// its zero, takes the record of each member whole.
#[test]
fn a_line_open_beside_one_that_answers_is_open_over_a_box_and_not_at_a_point() {
    let recorded = |read: &dyn Fn() -> Option<Option<Strict>>| {
        let (side, run) = geom_core::k_stats::detached(read);
        let recorded = run.recorded();
        let verdicts = recorded.verdicts.iter();
        let record: Vec<_> = verdicts.map(|v| (v.predicate, v.sign, v.role)).collect();
        (side, record, recorded.escalations.len())
    };
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 32,
    };
    let over = |middle: f64, half: f64| {
        geom_core::sym::with_session(budget, || {
            let p = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("beside_edges_rows")),
                Interval::from_bounds(-half, half),
                -half,
                half,
            );
            let bend = Sym::<Interval>::from_f64(middle) + p;
            recorded(&|| beside_the_crease(bend, true))
        })
        .0
    };
    let member = |bend: f64| recorded(&|| beside_the_crease(bend, true));
    let past = 20.0 * band().escalate();
    let zero = 0.5 * tol().eps();
    let out = member(0.0);
    assert_eq!((out.0, out.2), (Some(Some(Strict::Out)), 0));
    for bend in [zero, in_band(), past, 3.0 * past] {
        assert_eq!(member(bend), out, "at {bend:e}");
    }
    assert_eq!(
        over(0.5 * past, 0.5 * past).0,
        None,
        "from none past the band"
    );
    assert_eq!(over(0.0, zero), out, "within the zero");
    assert_eq!(over(2.0 * past, past), out, "past the band");
}
