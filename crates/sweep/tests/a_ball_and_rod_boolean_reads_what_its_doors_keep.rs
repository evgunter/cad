//! **A boolean's doors read the proofs that its edges' curves hold**
//! (`geom_brep::locus_certificate`), counted on this thread around one
//! operation. A ball's boolean with a rod derives no locus certificate:
//! its search proves the section's curves, and every door that mints or
//! keeps a piece of one reads that proof: the join, the restatement, the
//! rebase, the graft and the gate. The gate reads each pcurve row's as
//! well. Beside it, two operations whose section has no proof to hand
//! down, where a chord reads an edge's.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use geom_brep::Certified;
use geom_brep::locus_certificate::counts;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, RawLoop as _, SketchPlane};
use sweep::test_support::{at_rest, ball_poled, ball_poled_z, extruded, finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};

use crate::revolve_common::{axis_y, validated};

/// The unit ball about the origin.
fn unit_ball(tol: Tol) -> topo::AtRestBody<f64> {
    let (o, z) = (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    finished("a", ball_poled(1.0, o, z, tol), tol)
}

/// The rod and the stub of `the_door_reads_seam_regions_as_tier_3_does.rs`.
fn rod(tol: Tol) -> topo::AtRestBody<f64> {
    cylinder((0.1, 0.0), 0.3, (-2.0, 4.0), tol)
}

fn stub(tol: Tol) -> topo::AtRestBody<f64> {
    cylinder((0.5, 0.2), 0.4, (0.3, 1.7), tol)
}

/// A cylinder along `z` about `(x, y)`, from `z` up by `depth`.
fn cylinder((x, y): (f64, f64), r: f64, (z, depth): (f64, f64), tol: Tol) -> topo::AtRestBody<f64> {
    let lp = profile::circle(Point2::new(x, y), r, tol).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let profile = Profile::new(plane, vec![lp.into()]).validate(tol).unwrap();
    let body = extrude(
        &profile,
        Extrusion::straight(depth, ExtrudeSide::Along),
        tol,
    )
    .unwrap()
    .body
    .into_body();
    at_rest(&body, tol)
}

/// The locus and row certificates `op` read and derived, each
/// `(reads, derivations)`.
fn counted(op: impl FnOnce()) -> ((u64, u64), (u64, u64)) {
    let now = || (counts::of(Certified::Locus), counts::of(Certified::Row));
    let since = |now: (u64, u64), then: (u64, u64)| (now.0 - then.0, now.1 - then.1);
    let then = now();
    op();
    let now = now();
    (since(now.0, then.0), since(now.1, then.1))
}

/// **The unit ball ∪ the rod proves no edge again**: every locus
/// certificate of the operation's intersection edges is read, 52 times, and
/// none is derived; the gate reads the 8 projected rows the mint derived.
/// The counts are this thread's, taken around the one operation. The reads
/// are held at least at the count measured, so a door that stops asking is
/// seen, and the derivations at none. Red where the join drops the
/// component's certificate, and where a door drops the parent edge's.
///
/// **Nor does it bound a certified curve's speed again**: the gate reads
/// each of the result's spline edges at `Interval` as the one curve the
/// edge holds, so no knot span is cut twice at a scalar that proves,
/// whichever curve holds it. Red where a face reads a certified curve of
/// its own.
///
/// **And at `f64` it cuts few spans again**: each reader of an edge reads
/// a view of its loop, and a view reads the loop's cells on the spans it
/// does not cut. Red where a cell is not held, or a view shares none. The
/// rest are cut again because the loop's whole opening and its two-turn
/// one hold cells of their own, and each view cuts the windows at its own
/// two ends (`work/sect/a-spline-built-again-cuts-its-speeds-again.md`).
/// Those are as many whatever the loop's spans, so on a loop of few they
/// are about as many as the spans cut first ([`assert_cut_once`]).
///
/// Both by `geom::test_support::speed_cuts_by`; a cut on a worker thread
/// is not counted.
/// Its components are loops: an open one's chord is held by
/// `chord_join::wall_ring_rows`.
#[test]
fn the_unit_ball_and_the_rod_read_what_their_doors_keep() {
    let tol = Tol::witness();
    let (ball, rod) = (unit_ball(tol), rod(tol));
    let (cuts, (locus, row)) = geom::test_support::speed_cuts_by(|| {
        counted(|| {
            topo::boolean::union(&ball, &rod, tol).expect("the union");
        })
    });
    assert_cut_once(cuts);
    assert!(
        locus.0 >= 52 && locus.1 == 0,
        "locus (reads, derivations): {locus:?}"
    );
    assert!(row.0 >= 8, "the gate's row reads: {row:?}");
}

/// No span cut twice at a scalar that proves, and at `f64` no more again
/// than half as many as first and 280 more. Those cut again are a share of
/// the loop's spans and, however few its spans, the windows at the views'
/// ends, so a bound on the ratio alone would hold short nets to less than
/// long ones.
///
/// Spans cut first and again, and again where a view shares none of its
/// loop's cells (local):
///
/// | ε | rod | none shared | stub | none shared |
/// |---|---|---|---|---|
/// | 1e-6 | 157, 333 | 477 | 206, 291 | 507 |
/// | 1e-9 | 323, 389 | 1125 | 465, 424 | 1256 |
/// | 1.37e-12 | 1190, 674 | 4482 | 1305, 665 | 3657 |
///
/// The 280 is fitted to these and not traced. It leaves 25 spans at the
/// nearest, the rod at 1e-6, and the fault is 119 past it there. What a
/// test build's check of a held reading cuts is not counted
/// (`geom_core::k_stats::held_check`).
fn assert_cut_once(
    geom::test_support::SpeedCuts { certified, read }: geom::test_support::SpeedCuts,
) {
    assert!(
        certified.spans > 0 && certified.again == 0,
        "certified: {certified:?}"
    );
    let first = read.spans - read.again;
    assert!(
        first > 0 && read.again <= first / 2 + 280,
        "read at f64: {read:?}"
    );
}

/// **Nor does the unit ball ∖ the stub bound a curve's speed again**,
/// counted as above.
#[test]
fn the_unit_ball_less_the_stub_bounds_each_certified_curve_once() {
    let tol = Tol::witness();
    let (ball, stub) = (unit_ball(tol), stub(tol));
    let (cuts, _) = geom::test_support::speed_cuts_by(|| {
        topo::boolean::subtract(&ball, &stub, tol).expect("the difference");
    });
    assert_cut_once(cuts);
}

/// **A chord along an edge reads that edge's proof**: two half-round rods
/// stacked on one split rim, whose union divides each cap along the
/// partner's arcs, in both senses. No search ran, so the rim's edges hold
/// the only proofs. Two derivations are left, one an arc: the mating
/// circle's edges, restated on the other rod's wall, which is another
/// surface record (its frame stands at the other end) and a proof of its
/// own. Red where the join drops the copied edge's certificate, and where
/// a circle run back reads nothing.
#[test]
fn a_stack_of_half_round_rods_reads_the_proof_of_the_rim_they_share() {
    let tol = Tol::witness();
    let rod = |z0: f64| {
        let rim = profile::circle_split(Point2::new(0.0, 0.0), 1.0, 2, 0.0, tol).unwrap();
        let body = extruded(sketch_at(z0), vec![rim.into()], 1.0, tol);
        finished("a rod", body, tol)
    };
    let (lower, upper) = (rod(0.0), rod(1.0));
    let (locus, _) = counted(|| {
        let made = topo::boolean::union(&lower, &upper, tol).expect("the union");
        assert!(made.body().is_some(), "the stack is one body");
    });
    assert!(
        locus.0 >= 20 && locus.1 <= 2,
        "locus (reads, derivations): {locus:?}"
    );
}

/// **Where a section's own proof does not serve, its second chord reads
/// its first's**: a cone and a ball meet in one marched loop, whose
/// search proves the double cone and so covers no edge. Each arc is
/// proved once, by the operand that mints it first, and the partner's
/// copy, run back, reads that. Red where the join drops what the
/// partner's edge holds.
#[test]
fn a_cone_and_a_balls_arcs_are_proved_by_one_operand_alone() {
    let tol = Tol::witness();
    let outline = profile::ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.0, 2.0),
    ]);
    let body = sweep::revolve(
        &validated(vec![outline]),
        axis_y(),
        sweep::Revolution::Full,
        tol,
    )
    .unwrap()
    .body;
    let quarter = geom_core::Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_y(),
        core::f64::consts::FRAC_PI_2,
    );
    let turned =
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&quarter, tol)).unwrap();
    let cone = finished("the cone", turned, tol);
    let ball = finished(
        "the ball",
        ball_poled_z(0.4, Vec3::new(0.9, 0.6, 0.0), tol),
        tol,
    );
    let (locus, _) = counted(|| {
        topo::boolean::intersect(&cone, &ball, tol).expect("the intersection");
    });
    assert!(
        locus.0 >= 20 && locus.1 <= 6,
        "locus (reads, derivations): {locus:?}"
    );
}
