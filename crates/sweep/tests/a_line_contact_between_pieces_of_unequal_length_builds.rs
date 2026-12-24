//! **A line contact between pieces of unequal length builds**
//! (`work/band/a-contact-between-pieces-of-unequal-length-refuses-its-ends.md`).
//!
//! Where only one piece stops at an end of the touch, the band ends where
//! that piece's cap meets the other piece's wall: an arc in the one cap,
//! and a trim across the wall that runs on. Each row unions two pieces
//! that touch along `z` over a span shorter than one of them, fillets the
//! contact, and checks the volume the fillet added against the crescents'
//! closed form times the length of the touch (the band's end faces are
//! planes square to the line, so its material is a prism), the result's
//! one solid, the contact's three records consumed, and the lineage the
//! carve states. Every row is read in both union orders, and the two
//! orders must agree.
//!
//! The rows are the cases the tracker row names: a tube shorter than its
//! partner (stopping at either end), a tube offset along the line (each
//! piece stops at one end), a short tube in the middle of a long one (the
//! long one runs on at both ends), and a short rod on a long plate (the
//! commonest arrangement of touching stock), with the rod in a bore
//! beside them. The equal-end rows stay in their own files.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use crate::line_contact_support::*;

use geom_core::Point3;
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::blend::{ContactUnbuilt, Meet};
use sweep::test_support::{extruded, finished};
use topo::{AtRestBody, Cell, Contact, ContactKind};

/// A slab of `loops` over `z ∈ [z0, z0 + h]`.
fn slab_over(loops: Vec<ProfileLoop<f64>>, z0: f64, h: f64) -> AtRestBody<f64> {
    finished(
        "a slab",
        extruded(
            SketchPlane::xy_at(Point3::new(0.0, 0.0, z0)),
            loops,
            h,
            tol(),
        ),
        tol(),
    )
}

/// The one record of `body` that touches along the line: no vertex
/// cell, and an edge cell runs along `z` (a rim's touch is at a point).
fn the_line(what: &str, body: &AtRestBody<f64>) -> Contact {
    let along_z = |e: topo::EdgeKey| {
        let (v0, v1) = body.edge_vertices(e).unwrap();
        let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let (a, b) = (p(v0), p(v1));
        (a.z - b.z).abs() > 1e-3 && (a.x - b.x).hypot(a.y - b.y) < 1e-9
    };
    let found: Vec<Contact> = body
        .records()
        .rows()
        .iter()
        .map(|r| r.record)
        .filter(|c| {
            matches!(
                c.kind(),
                ContactKind::EdgeEdge(..) | ContactKind::EdgeFace(..) | ContactKind::FaceFace(..)
            ) && c.cells().iter().all(|cell| match *cell {
                Cell::Edge(e) => along_z(e),
                Cell::Face(_) => true,
                Cell::Vertex(_) => false,
            })
        })
        .collect();
    let [c] = found[..] else {
        panic!(
            "{what}: one line contact, found {found:?} among {:?}",
            records_of(body)
        );
    };
    c
}

/// **`a` and `b` unioned in both orders, the line filleted at each `r`**:
/// each order builds to `want(r)` (one solid, the three records consumed,
/// the lineage sane), and the two orders add one volume.
fn both_orders(
    fails: &mut Vec<String>,
    what: &str,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    rs: &[f64],
    want: impl Fn(f64) -> f64,
) {
    for r in rs.iter().copied() {
        let mut added = Vec::new();
        for (order, body) in [("a, b", union(what, a, b)), ("b, a", union(what, b, a))] {
            let what = format!("{what} ({order}) at r = {r}");
            assert_eq!(body.solids().count(), 2, "{what}: two solids before");
            let c = the_line(&what, &body);
            let (o, bad) = fillet(&what, &body, &[Meet::Contact(c)], r);
            match o {
                Outcome::Built(built, dv) => {
                    if !close(dv, want(r)) {
                        fails.push(format!("{what}: dV {dv} want {}", want(r)));
                    }
                    if built.solids().count() != 1 {
                        fails.push(format!("{what}: {} solids", built.solids().count()));
                    }
                    if built.records().len() + 3 != body.records().len() {
                        fails.push(format!(
                            "{what}: records {} -> {}",
                            body.records().len(),
                            built.records().len()
                        ));
                    }
                    if !no_orphaned_ends(&built) {
                        fails.push(format!("{what}: an end record is orphaned"));
                    }
                    added.push(dv);
                }
                Outcome::Refused(v) => fails.push(format!("{what}: refused {v}")),
            }
            for b in bad {
                fails.push(format!("{what}: lineage: {b}"));
            }
        }
        if let [x, y] = added[..]
            && !close(x, y)
        {
            fails.push(format!("{what} at r = {r}: the two orders add {x} and {y}"));
        }
    }
}

/// **A tube shorter than its partner**: tube B over `[0, 0.6]` against
/// A's `[0, 1]` ends where B's top cap meets A's wall, and B over
/// `[0.4, 1]` where its bottom cap does. The band runs the touch's length.
#[test]
fn a_tube_shorter_than_its_partner_fillets_over_its_own_length() {
    let mut fails = Vec::new();
    let a = slab_over(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0);
    for (z0, h) in [(0.0, 0.6), (0.4, 0.6)] {
        let b = slab_over(vec![circle((2.0, 0.0), 1.0, PI / 2.0)], z0, h);
        both_orders(
            &mut fails,
            &format!("tube B over [{z0}, {}]", z0 + h),
            (&a, &b),
            &[0.05, 0.3],
            |r| 2.0 * tube_horn(r) * h,
        );
    }
    report("shorter tube", &fails);
    assert!(fails.is_empty());
}

/// **A tube offset along the line**: B over `[0.3, 1.3]` against A's
/// `[0, 1]`. Each piece stops at one end and runs on at the other.
#[test]
fn a_tube_offset_along_the_line_fillets_over_the_overlap() {
    let mut fails = Vec::new();
    let a = slab_over(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0);
    let b = slab_over(vec![circle((2.0, 0.0), 1.0, PI / 2.0)], 0.3, 1.0);
    both_orders(
        &mut fails,
        "tube B over [0.3, 1.3]",
        (&a, &b),
        &[0.05, 0.3],
        |r| 2.0 * tube_horn(r) * 0.7,
    );
    report("offset tube", &fails);
    assert!(fails.is_empty());
}

/// **A short tube in the middle of a long one**: B over `[0.3, 0.6]`
/// against A's `[0, 1]`. A runs on past both ends, so its wall keeps the
/// band's outline as a hole.
#[test]
fn a_short_tube_in_the_middle_of_a_long_one_fillets_over_its_length() {
    let mut fails = Vec::new();
    let a = slab_over(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0);
    let b = slab_over(vec![circle((2.0, 0.0), 1.0, PI / 2.0)], 0.3, 0.3);
    both_orders(
        &mut fails,
        "tube B over [0.3, 0.6]",
        (&a, &b),
        &[0.05, 0.3],
        |r| 2.0 * tube_horn(r) * 0.3,
    );
    report("short tube in the middle", &fails);
    assert!(fails.is_empty());
}

/// **A short rod on a long plate**: the rod over `[0.3, 0.6]` in the
/// middle of the plate's `[0, 1]`, over `[0, 0.6]` from one end, and the
/// plate the shorter piece, the rod running on past it. The rod's seam
/// lies on the line and off it.
#[test]
fn a_short_rod_on_a_long_plate_fillets_over_its_length() {
    let mut fails = Vec::new();
    for (form, seam) in [("seam on the line", -PI / 2.0), ("seam off the line", 0.0)] {
        let plate = slab_over(vec![rect(-2.0, -1.0, 2.0, 0.0)], 0.0, 1.0);
        for (z0, h) in [(0.3, 0.3), (0.0, 0.6)] {
            let rod = slab_over(vec![circle((0.0, 1.0), 1.0, seam)], z0, h);
            both_orders(
                &mut fails,
                &format!("rod over [{z0}, {}], {form}", z0 + h),
                (&plate, &rod),
                &[0.2],
                |r| 2.0 * rod_horn(r) * h,
            );
        }
    }
    let rod = slab_over(vec![circle((0.0, 1.0), 1.0, 0.0)], 0.0, 1.0);
    let plate = slab_over(vec![rect(-2.0, -1.0, 2.0, 0.0)], 0.2, 0.5);
    both_orders(
        &mut fails,
        "plate over [0.2, 0.7] under a rod over [0, 1]",
        (&plate, &rod),
        &[0.2],
        |r| 2.0 * rod_horn(r) * 0.5,
    );
    report("short rod on a long plate", &fails);
    assert!(fails.is_empty());
}

/// **A short rod in a deep bore**: the rod over `[0, 0.6]` and over
/// `[0.3, 0.6]` in a unit bore through a block over `[0, 1]`.
#[test]
fn a_short_rod_in_a_deep_bore_fillets_over_its_length() {
    let mut fails = Vec::new();
    let block = slab_over(
        vec![
            rect(-2.0, -2.0, 2.0, 2.0),
            circle((0.0, 0.0), 1.0, PI / 2.0),
        ],
        0.0,
        1.0,
    );
    for (z0, h) in [(0.0, 0.6), (0.3, 0.3)] {
        let rod = slab_over(vec![circle((0.5, 0.0), 0.5, PI / 2.0)], z0, h);
        both_orders(
            &mut fails,
            &format!("rod over [{z0}, {}] in the bore", z0 + h),
            (&block, &rod),
            &[0.05],
            |r| 2.0 * bore_horn(r) * h,
        );
    }
    report("short rod in a deep bore", &fails);
    assert!(fails.is_empty());
}

/// **A side that runs on past an end as a seam of its surface refuses
/// typed**: a rod whose seam lies on the line, on a plate shorter than
/// it, makes the rod's side an edge running on past both of the plate's
/// ends, whose trim across the wall would cross that seam at the touch.
/// The carve does not build it, and says so.
#[test]
fn a_seam_running_on_past_an_end_refuses_typed() {
    let rod = slab_over(vec![circle((0.0, 1.0), 1.0, -PI / 2.0)], 0.0, 1.0);
    let plate = slab_over(vec![rect(-2.0, -1.0, 2.0, 0.0)], 0.2, 0.5);
    for (order, body) in [
        ("plate, rod", union("seam", &plate, &rod)),
        ("rod, plate", union("seam", &rod, &plate)),
    ] {
        let what = format!("the rod's seam on the line, running on ({order})");
        let c = the_line(&what, &body);
        let got = sweep::blend::fillet_edges(&body, &[Meet::Contact(c)], 0.2, tol())
            .err()
            .map(|e| e.error);
        assert!(
            matches!(
                got,
                Some(sweep::blend::BlendError::ContactUnbuilt {
                    why: ContactUnbuilt::RunsOnASeam,
                    ..
                })
            ),
            "{what}: refuses ContactUnbuilt::RunsOnASeam, got {got:?}"
        );
    }
}

/// **A tube stopping a hair short of its partner refuses typed, and one
/// stopping a thousand ε short builds over its own length**: B over
/// `[0, 1 − kε]` against A's `[0, 1]` leaves a strip of A's wall `kε`
/// tall above the trim. At `k = 16` the strip is inside the band the
/// face-clearance reading escalates in, and the fillet refuses it typed;
/// at `k = 1024` it clears that band and the fillet builds to the closed
/// form over B's length, not A's: the two differ by `2·horn·1024ε`, under
/// the volume rows' `1e-9` at the tightest ε, so the row reads the added
/// volume within a quarter of that difference, at every ε.
#[test]
fn a_tube_stopping_a_hair_short_refuses_typed_and_a_thousand_eps_short_builds() {
    let eps = tol().eps();
    let mut fails = Vec::new();
    let a = slab_over(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0);
    for (k, builds) in [(16.0, false), (1024.0, true)] {
        let h = 1.0 - k * eps;
        let b = slab_over(vec![circle((2.0, 0.0), 1.0, PI / 2.0)], 0.0, h);
        for (order, body) in [
            ("a, b", union("hair", &a, &b)),
            ("b, a", union("hair", &b, &a)),
        ] {
            let what = format!("tube B over [0, 1 - {k}ε] ({order})");
            let c = the_line(&what, &body);
            let (o, bad) = fillet(&what, &body, &[Meet::Contact(c)], 0.05);
            match o {
                Outcome::Built(_, _) if !builds => {
                    fails.push(format!("{what}: built inside the clearance band"));
                }
                Outcome::Built(built, dv) => {
                    let want = 2.0 * tube_horn(0.05) * h;
                    let over_a = 2.0 * tube_horn(0.05);
                    if (dv - want).abs() >= (over_a - want).abs() / 4.0 {
                        fails.push(format!(
                            "{what}: dV {dv} want {want}, not A's length's {over_a}"
                        ));
                    }
                    if built.solids().count() != 1 {
                        fails.push(format!("{what}: {} solids", built.solids().count()));
                    }
                    for b in bad {
                        fails.push(format!("{what}: lineage: {b}"));
                    }
                }
                Outcome::Refused(v) if builds || v != "Escalated" => {
                    fails.push(format!("{what}: refused {v}"));
                }
                Outcome::Refused(_) => {}
            }
        }
    }
    report("a hair short", &fails);
    assert!(fails.is_empty());
}

/// **A seam of a wall running on, in the strip the band replaces,
/// refuses typed; one just past the trim's foot builds**: tube A, its
/// chart split at a seam angle `s` (and `s + π`), against tube B over
/// `[0.3, 0.6]` (A running on past both ends) and over `[0, 0.6]` (past
/// one), at `r = 0.3`, whose feet stand at `±φ` on A, `cos φ = 1/1.3`. A
/// seam between the line and a foot (`±0.3`, `φ − 64ε`) or on the foot
/// (`φ`) refuses `ContactUnbuilt::Foot`, one within a few ε of the foot
/// refuses typed (`Foot`, or `Escalated` in the clearance reading's
/// band), and one `64ε` past it builds to the closed form. The offsets
/// are the session's ε.
#[test]
fn a_seam_in_a_running_walls_strip_refuses_typed_and_one_past_the_foot_builds() {
    // Pinned red where the arc between the foot and the seam, `64ε` long, is
    // shorter than the smallest cell the embedding question cuts, so no cell
    // parts its two ends
    // (`work/embedgate/a-short-shared-arc-between-a-tangent-arc-and-its-own-conic-is-read-by-no-corner.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-9, 1e-12],
        "the seam 64ε past the foot",
        &[
            "2 failed:",
            "B over [0, 0.6], A's seam at φ + 64ε (a, b): refused NotFinished, want builds",
            "B over [0, 0.6], A's seam at φ + 64ε (b, a): refused NotFinished, want builds",
        ],
        a_seam_in_a_running_walls_strip_as_written,
    );
}

fn a_seam_in_a_running_walls_strip_as_written() {
    let eps = tol().eps();
    let r: f64 = 0.3;
    let phi = (1.0 / (1.0 + r)).acos();
    let mut fails = Vec::new();
    for (z0, h) in [(0.3, 0.3), (0.0, 0.6)] {
        let b = slab_over(vec![circle((2.0, 0.0), 1.0, PI / 2.0)], z0, h);
        for (name, s, outcome) in [
            ("+0.3", 0.3, "Foot"),
            ("-0.3", -0.3, "Foot"),
            ("φ - 64ε", phi - 64.0 * eps, "Foot"),
            ("φ", phi, "Foot"),
            ("φ - 4ε", phi - 4.0 * eps, "typed"),
            ("φ + 4ε", phi + 4.0 * eps, "typed"),
            ("φ + 64ε", phi + 64.0 * eps, "builds"),
        ] {
            let a = slab_over(vec![circle_at((0.0, 0.0), 1.0, &[s, s + PI])], 0.0, 1.0);
            for (order, body) in [
                ("a, b", union("seam", &a, &b)),
                ("b, a", union("seam", &b, &a)),
            ] {
                let what = format!("B over [{z0}, {}], A's seam at {name} ({order})", z0 + h);
                let c = the_line(&what, &body);
                let (o, bad) = fillet(&what, &body, &[Meet::Contact(c)], r);
                let refused = |v: &str| v == "ContactUnbuilt::Foot" || v == "Escalated";
                match (outcome, o) {
                    ("builds", Outcome::Built(built, dv)) => {
                        let want = 2.0 * tube_horn(r) * h;
                        if !close(dv, want) || built.solids().count() != 1 || !bad.is_empty() {
                            fails.push(format!("{what}: dV {dv} want {want}, lineage {bad:?}"));
                        }
                    }
                    ("Foot", Outcome::Refused(v)) if v == "ContactUnbuilt::Foot" => {}
                    ("typed", Outcome::Refused(v)) if refused(&v) => {}
                    (_, Outcome::Built(_, dv)) => {
                        fails.push(format!("{what}: built (dV {dv}), want {outcome}"));
                    }
                    (_, Outcome::Refused(v)) => {
                        fails.push(format!("{what}: refused {v}, want {outcome}"));
                    }
                }
            }
        }
    }
    report("seam in a running wall's strip", &fails);
    assert!(
        fails.is_empty(),
        "{} failed:\n{}",
        fails.len(),
        fails.join("\n")
    );
}

/// **A trim across a wall running on builds past a quarter turn**: where
/// the ball is large against the running wall's radius, each foot of the
/// band on that wall stands past a quarter turn from the touch, and the
/// trim across the wall is the arc between the feet that passes the
/// touch, longer than a half turn. A tube of radius `ra` against a unit
/// tube, with the feet on the small tube at 90° (`ra = 0.2`, `r = 0.3`),
/// 94° (`0.5`, `2`), 113° (`0.2`, `1`) and 121° (`0.1`, `0.5`), and a
/// unit rod running on past a shorter plate at 90° (`r = 1`), 101.5°
/// (`1.5`) and 109.5° (`2`), each where the running piece runs on past
/// one end and past both, build to the closed form in both orders.
#[test]
fn a_trim_across_a_running_wall_builds_past_a_quarter_turn() {
    let mut fails = Vec::new();
    for (ra, r) in [(0.2, 0.3), (0.5, 2.0), (0.2, 1.0), (0.1, 0.5)] {
        let horn = horn((0.0, 0.0), ra, ((ra + 1.0, 0.0), 1.0, false), (ra, 0.0), r);
        // The small tube's seams at its back, clear of a strip past a
        // half turn.
        let a = slab_over(vec![circle_at((0.0, 0.0), ra, &[2.6, 3.0, 3.4])], 0.0, 1.0);
        for (z0, h) in [(0.0, 0.6), (0.3, 0.3)] {
            let b = slab_over(vec![circle((ra + 1.0, 0.0), 1.0, PI / 2.0)], z0, h);
            both_orders(
                &mut fails,
                &format!(
                    "tube of radius {ra} running on past a unit tube over [{z0}, {}]",
                    z0 + h
                ),
                (&a, &b),
                &[r],
                |_| 2.0 * horn * h,
            );
        }
    }
    for r in [1.0, 1.5, 2.0] {
        // The rod's seams at its top, the touch at its bottom.
        let rod = slab_over(vec![circle_at((0.0, 1.0), 1.0, &[1.2, 1.6, 2.0])], 0.0, 1.0);
        for (z0, h) in [(0.0, 0.6), (0.3, 0.3)] {
            let plate = slab_over(vec![rect(-5.0, -1.0, 5.0, 0.0)], z0, h);
            both_orders(
                &mut fails,
                &format!("a rod running on past a plate over [{z0}, {}]", z0 + h),
                (&plate, &rod),
                &[r],
                |r| 2.0 * rod_horn(r) * h,
            );
        }
    }
    report("past a quarter turn", &fails);
    assert!(fails.is_empty());
}

/// **The band's end cap is a horn of two arcs, at `Interval`**: where a
/// piece runs on past the other, the cap's region between the fillet's
/// arc and the running wall's circle closes at the foot, where the two are
/// tangent. A unit rod running on past a shorter plate, a unit tube past a
/// shorter tube, and a bore's wall past a short rod inside it (the arcs
/// there bend one way) each finish, one solid. Red where the at-rest gate
/// reads the cap from neither of its two arcs.
#[test]
fn a_cap_closing_in_a_horn_of_two_arcs_finishes_at_interval() {
    let x = <geom_core::Interval as geom_core::Real>::from_f64;
    let slab = |loops: Vec<ProfileLoop<geom_core::Interval>>, z0: f64, h: f64| {
        finished(
            "a slab",
            extruded(
                SketchPlane::xy_at(Point3::new(x(0.0), x(0.0), x(z0))),
                loops,
                x(h),
                tol(),
            ),
            tol(),
        )
    };
    let points = |ps: &[(f64, f64, f64)]| {
        bulge_loop(
            ps.iter()
                .map(|&(a, b, bulge)| (geom_core::Point2::new(x(a), x(b)), x(bulge)))
                .collect(),
        )
    };
    let rect = |a: f64, b: f64, c: f64, d: f64| {
        points(&[(a, b, 0.0), (c, b, 0.0), (c, d, 0.0), (a, d, 0.0)])
    };
    // Its seams above and below its centre, off every line of touch.
    let ring = |cx: f64, cy: f64, r: f64| points(&[(cx, cy + r, 1.0), (cx, cy - r, 1.0)]);
    // Its seams beside its centre.
    let rod = |cx: f64, cy: f64, r: f64| points(&[(cx + r, cy, 1.0), (cx - r, cy, 1.0)]);
    let cases = [
        (
            "a rod past a plate",
            slab(vec![rect(-2.0, -1.0, 2.0, 0.0)], 0.2, 0.5),
            slab(vec![rod(0.0, 1.0, 1.0)], 0.0, 1.0),
            0.2,
        ),
        (
            "a tube past a tube",
            slab(vec![ring(0.0, 0.0, 1.0)], 0.0, 1.0),
            slab(vec![ring(2.0, 0.0, 1.0)], 0.0, 0.6),
            0.3,
        ),
        (
            "a bore past a rod",
            slab(
                vec![rect(-2.0, -2.0, 2.0, 2.0), ring(0.0, 0.0, 1.0)],
                0.0,
                1.0,
            ),
            slab(vec![ring(0.5, 0.0, 0.5)], 0.3, 0.3),
            0.05,
        ),
    ];
    for (what, a, b, r) in cases {
        let body = match topo::union(&a, &b, tol()) {
            Ok(topo::BooleanResult::Body(u)) => u.body,
            other => panic!("{what}: {other:?}"),
        };
        let lines: Vec<Contact> = body
            .records()
            .rows()
            .iter()
            .map(|row| row.record)
            .filter(|c| matches!(c.kind(), ContactKind::FaceFace(..)))
            .collect();
        let [line] = lines[..] else {
            panic!("{what}: one line of touch, found {lines:?}")
        };
        let built = sweep::blend::fillet_edges(&body, &[Meet::Contact(line)], x(r), tol())
            .unwrap_or_else(|e| panic!("{what}: the fillet finishes: {:?}", e.error));
        assert_eq!(built.body.solids().count(), 1, "{what}: one solid");
    }
}

/// **A kiss is one line record whichever pieces' seams lie on it**: both
/// orders of the union record one line contact, of two edges where both
/// seams lie on the line, two faces where neither does, and the seam's
/// edge in the other wall where one does. The fillet names it and adds
/// one volume whatever the seams; it refuses
/// [`ContactUnbuilt::RunsOnASeam`] where the piece that runs on past an
/// end has its seam there.
#[test]
fn a_kiss_records_one_line_whichever_seams_lie_on_it() {
    const ON: f64 = 0.0;
    const OFF: f64 = PI / 2.0;
    let tube = |seam| slab_over(vec![circle((0.0, 0.0), 1.0, seam)], 0.0, 1.0);
    let bore = |seam| {
        let block = rect(-2.0, -2.0, 2.0, 2.0);
        slab_over(vec![block, circle((0.0, 0.0), 1.0, seam)], 0.0, 1.0)
    };
    let round = |c, r, seam, z0, h| slab_over(vec![circle((c, 0.0), r, seam)], z0, h);
    type Piece<'a> = &'a dyn Fn(f64) -> AtRestBody<f64>;
    let poses: [(&str, Piece<'_>, Piece<'_>, bool); 5] = [
        (
            "tubes of radius 1 and 1/2",
            &tube,
            &|s| round(1.5, 0.5, s, 0.0, 1.0),
            false,
        ),
        (
            "a rod in a bore",
            &bore,
            &|s| round(0.5, 0.5, s, 0.0, 1.0),
            false,
        ),
        (
            "equal tubes",
            &tube,
            &|s| round(2.0, 1.0, s, 0.0, 1.0),
            false,
        ),
        (
            "a tube over [0, 0.6]",
            &tube,
            &|s| round(2.0, 1.0, s, 0.0, 0.6),
            true,
        ),
        (
            "a tube over [0.3, 0.6]",
            &tube,
            &|s| round(2.0, 1.0, s, 0.3, 0.3),
            true,
        ),
    ];
    for (pose, a, b, a_runs_on) in poses {
        let mut added = Vec::new();
        for (sa, sb) in [(ON, ON), (ON, OFF), (OFF, ON), (OFF, OFF)] {
            let (x, y) = (a(sa), b(sb));
            for (order, body) in [("a, b", union(pose, &x, &y)), ("b, a", union(pose, &y, &x))] {
                let what = format!("{pose}, seams at {sa} and {sb} ({order})");
                let c = the_line(&what, &body);
                assert!(
                    match c.kind() {
                        ContactKind::EdgeEdge(..) => (sa, sb) == (ON, ON),
                        ContactKind::EdgeFace(..) => (sa == ON) != (sb == ON),
                        ContactKind::FaceFace(..) => (sa, sb) == (OFF, OFF),
                        _ => false,
                    },
                    "{what}: the record's cells follow the seams: {c:?}"
                );
                let (o, bad) = fillet(&what, &body, &[Meet::Contact(c)], 0.05);
                assert!(bad.is_empty(), "{what}: lineage: {bad:?}");
                match o {
                    Outcome::Built(built, dv) => {
                        assert!(!(a_runs_on && sa == ON), "{what}: built past the seam");
                        assert_eq!(built.solids().count(), 1, "{what}: one solid");
                        added.push(dv);
                    }
                    Outcome::Refused(v) => assert!(
                        a_runs_on && sa == ON && v == "ContactUnbuilt::RunsOnASeam",
                        "{what}: refused {v}"
                    ),
                }
            }
        }
        assert!(
            added.iter().all(|&dv| dv > 0.0 && close(dv, added[0])),
            "{pose}: the seams add one volume: {added:?}"
        );
    }
}
