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
        Extrusion::Distance {
            depth,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body
    .into_body();
    at_rest(&body, tol)
}

/// The knot spans of `body`'s spline edges, one count an edge.
fn spline_spans(body: &topo::Body<f64>) -> u64 {
    body.edges()
        .filter_map(|(_, edge)| body.get_curve_geom(edge.curve)?.certified())
        .map(|edge| match edge.stored_carrier() {
            geom::Curve3::Periodic(lap) => lap.knot_count() as u64,
            geom::Curve3::Nurbs(net) => net.knot_values().breakpoints().count() as u64 - 1,
            _ => 0,
        })
        .sum()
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
/// **Nor does it bound a certified curve's speed again**: the result's
/// faces read each of its four spline edges at `Interval` as the one
/// curve the edge holds, so this thread cuts each knot span of the four
/// at a scalar that proves at most once: the gate's side readings fill
/// what the volume then reads. Red where a face reads a certified curve
/// of its own (`geom::test_support::certified_speed_cuts_by`). A cut on a
/// worker thread is not counted, nor one at `f64`.
/// Its components are loops: an open one's chord is held by
/// `chord_join::wall_ring_rows`.
#[test]
fn the_unit_ball_and_the_rod_read_what_their_doors_keep() {
    let tol = Tol::witness();
    let (ball, rod) = (unit_ball(tol), rod(tol));
    let mut spans = 0;
    let (cuts, (locus, row)) = geom::test_support::certified_speed_cuts_by(|| {
        counted(|| {
            let made = topo::boolean::union(&ball, &rod, tol).expect("the union");
            spans = spline_spans(&made.body().expect("the union is one body").body);
        })
    });
    assert!(
        (1..=spans).contains(&cuts),
        "knot spans cut for a certified speed bound: {cuts}, of the edges' {spans}"
    );
    assert!(
        locus.0 >= 52 && locus.1 == 0,
        "locus (reads, derivations): {locus:?}"
    );
    assert!(row.0 >= 8, "the gate's row reads: {row:?}");
}

/// **Nor does the unit ball ∖ the stub bound a certified curve's speed
/// again**: each knot span of its spline edges cut at most once, counted
/// as above.
#[test]
fn the_unit_ball_less_the_stub_bounds_each_certified_curve_once() {
    let tol = Tol::witness();
    let (ball, stub) = (unit_ball(tol), stub(tol));
    let (cuts, spans) = geom::test_support::certified_speed_cuts_by(|| {
        let made = topo::boolean::subtract(&ball, &stub, tol).expect("the difference");
        spline_spans(&made.body().expect("the difference is one body").body)
    });
    assert!(
        (1..=spans).contains(&cuts),
        "knot spans cut for a certified speed bound: {cuts}, of the edges' {spans}"
    );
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
