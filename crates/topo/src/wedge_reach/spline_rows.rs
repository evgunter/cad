//! **A face spans the closed spline it is bounded by** ([`spanned`]): the
//! run is granted where the boundary goes round the line taken for the
//! curve, is never past the curve's true distance from that line, and is
//! granted nowhere else. Each row at `f64` and at `Interval`.

use core::f64::consts::{PI, TAU};
use std::sync::Arc;

use super::*;
use geom_brep::ExtentBall;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Real as _};

type P = Point3<f64>;

/// `n` points of `at` over a turn, the first not repeated.
fn turn(n: u32, at: impl Fn(f64) -> P) -> Vec<P> {
    (0..n)
        .map(|i| at(TAU * f64::from(i) / f64::from(n)))
        .collect()
}

/// The closed spline through `points`, periodic, over its base turn.
fn periodic(points: &[P]) -> (Curve3<f64>, (f64, f64)) {
    let c = geom::PeriodicNurbs3::interpolate(points).unwrap();
    let span = c.base_span();
    (Curve3::Periodic(Arc::new(c)), span)
}

/// The clamped spline through `points` and back to the first: closed on
/// one vertex.
fn clamped(points: &[P]) -> (Curve3<f64>, (f64, f64)) {
    let mut points = points.to_vec();
    points.push(points[0]);
    let c = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
    let span = c.knot_values().domain();
    (Curve3::Nurbs(Arc::new(c)), span)
}

/// A boundary of `edges`, each used once.
fn once(edges: &[(Curve3<f64>, (f64, f64))]) -> Vec<Used<f64>> {
    edges.iter().map(|(c, s)| (c.clone(), *s, 1)).collect()
}

fn lifted(edges: &[Used<f64>]) -> Vec<Used<Interval>> {
    edges
        .iter()
        .map(|(c, (t0, t1), uses)| {
            let at = Interval::from_f64;
            let c = c.fixture_at(geom_core::lift::Stated(at));
            (c, (at(*t0), at(*t1)), *uses)
        })
        .collect()
}

/// No run known before.
fn none<T: Decide>() -> Lever<T> {
    ExtentBall::point(Point3::origin()).lever()
}

/// The run [`spanned`] grants the face bounded by `edges` from the curve
/// of the edge `k`, from below, the two scalars held to one answer.
fn run(edges: &[Used<f64>], k: usize) -> Option<f64> {
    let at_f64 = spanned(&RimPieces::of(edges), &edges[k].0, none()).map(|r| r.length());
    let wide = lifted(edges);
    let at_interval = spanned(&RimPieces::of(&wide), &wide[k].0, none()).map(|r| r.length().lo());
    assert_eq!(
        at_f64.is_some(),
        at_interval.is_some(),
        "one answer at both scalars: {at_f64:?}, {at_interval:?}"
    );
    if let (Some(a), Some(b)) = (at_f64, at_interval) {
        assert!((a - b).abs() < 1e-9, "one run at both scalars: {a}, {b}");
    }
    at_f64
}

/// The least of the curve's distances from its own line, over a fine
/// sampling: past it no run may be granted.
fn sampled(carrier: &Curve3<f64>, (t0, t1): (f64, f64)) -> f64 {
    let line = geom_brep::wound_line(carrier).unwrap().0;
    (0..4096)
        .map(|i| line.distance(carrier.eval(t0 + (t1 - t0) * f64::from(i) / 4096.0)))
        .fold(f64::INFINITY, f64::min)
}

/// The section of a ball of radius 0.5 through a wall of radius 2, up to a
/// spline: a loop bent to the wall, no conic.
fn section(a: f64) -> P {
    let (y, z) = (0.5 * a.cos(), 0.45 * a.sin());
    Point3::new((4.0 - y * y).sqrt(), y, z)
}

/// `p` turned so that `z` goes along `to`.
fn turned(to: Vec3<f64>) -> impl Fn(P) -> P {
    let w = to * (1.0 / to.norm());
    let (u, v) = w.orthonormal_basis();
    move |p| Point3::origin() + u * p.x + v * p.y + w * p.z
}

/// **A cap's run from the fitted section that bounds it is near the
/// section's distance from its line, and never past it**: the section held
/// periodic, held clamped and closed on one vertex, and cut in two edges
/// that lie on the one carrier; and the periodic one's edge begun off its
/// carrier's base turn, whose cuts are no round numbers. Red where a spline
/// has no line, where the clearance is read past the curve, or where a cut
/// a rounding wide reads a piece as the whole curve.
#[test]
fn a_cap_runs_from_its_fitted_section() {
    let points = turn(24, section);
    for (what, (c, span)) in [
        ("periodic", periodic(&points)),
        ("clamped", clamped(&points)),
    ] {
        let truth = sampled(&c, span);
        assert!((0.4..0.5).contains(&truth), "{what}: {truth}");
        let mid = 0.5 * (span.0 + span.1);
        let whole = once(&[(c.clone(), span)]);
        if what == "periodic" {
            let by = 0.1 * (span.1 - span.0);
            let begun = once(&[(c.clone(), (span.0 + by, span.1 + by))]);
            assert_eq!(run(&begun, 0), run(&whole, 0), "begun off its base turn");
        }
        let cut = once(&[(c.clone(), (span.0, mid)), (c.clone(), (mid, span.1))]);
        for (edges, k) in [(&whole, 0), (&cut, 0), (&cut, 1)] {
            let got = run(edges, k).expect("the cap spans its section");
            assert!(
                got <= truth + 1e-12 && got > 0.95 * truth,
                "{what}, {} edges: {got} against {truth}",
                edges.len()
            );
        }
    }
}

/// **A run already past the line's distance from the curve is not raised,
/// and nothing is cut to say so**: a cap known to run a metre. Red where the
/// curve is cut first, which every face beside a spline would pay for.
#[test]
fn a_run_past_the_clearance_cuts_nothing() {
    let wide = lifted(&once(&[periodic(&turn(24, section))]));
    let asked = |run: f64| {
        let run = ExtentBall::fixture(Point3::origin(), Interval::from_f64(run)).lever();
        geom_core::spline::restrictions::taken_by(|| {
            spanned(&RimPieces::of(&wide), &wide[0].0, run).is_some()
        })
    };
    assert_eq!(asked(1.0), (0, false));
    let (taken, raised) = asked(0.1);
    assert!(raised && taken > 0, "{taken} restrictions");
}

/// **What does not go round its line is granted nothing**, though each
/// curve reads a line:
/// - an annulus between two loops, which goes round it twice, from either
///   loop; with a third loop inside, three times, the run is granted again;
/// - a loop the face lies on both sides of;
/// - a loop bent like a `C`, whose middle is outside it.
///
/// Red where the parity is read of the shared edge alone, or a line is
/// taken to be gone round because it was chosen for the curve.
#[test]
fn a_face_that_does_not_go_round_the_line_has_no_run_from_it() {
    let ring = |r: f64| {
        periodic(&turn(24, move |a| {
            Point3::new(r * a.cos(), r * a.sin(), 0.1 * (2.0 * a).cos())
        }))
    };
    let two = once(&[ring(2.0), ring(1.0)]);
    let three = once(&[ring(2.0), ring(1.0), ring(0.5)]);
    for k in 0..2 {
        assert!(run(&two, k).is_none(), "an annulus, from its loop {k}");
    }
    assert!(run(&three, 0).is_some(), "three loops round the line");
    let mut both = once(&[ring(2.0)]);
    both[0].2 = 2;
    assert!(run(&both, 0).is_none(), "both sides of its loop");
    assert!(run(&once(&[bent(1.5 * PI)]), 0).is_none(), "a C");
}

/// The rim of a band 0.3 wide bent round `sweep` of a circle of radius
/// 0.85.
fn bent(sweep: f64) -> (Curve3<f64>, (f64, f64)) {
    let along = |r: f64, a: f64| Point3::new(r * a.cos(), r * a.sin(), 0.0);
    let n = 24;
    let out = (0..=n).map(|i| along(1.0, sweep * (f64::from(i) / f64::from(n) - 0.5)));
    let back = (0..=n).map(|i| along(0.7, sweep * (0.5 - f64::from(i) / f64::from(n))));
    periodic(&out.chain(back).collect::<Vec<_>>())
}

/// **A line the curve touches is on no side of it, and grants nothing**:
/// the band of [`bent`] bent until its own middle lies on its inner rim.
/// Nearer than that by a little on one side the run is granted, small, and
/// on the other it is not. And a line taken through a point of the curve
/// reads no count.
#[test]
fn a_line_the_curve_touches_reads_no_count() {
    // Straight enough, the middle is in the band; bent enough, outside.
    let (mut inside, mut outside) = (0.5, 1.5 * PI);
    assert!(run(&once(&[bent(inside)]), 0).is_some());
    for _ in 0..60 {
        let mid = 0.5 * (inside + outside);
        let line = geom_brep::wound_line(&bent(mid).0).unwrap().0;
        // The inner rim's middle is the point 0.7 along x, and the bend is
        // symmetric about it.
        if (line.origin - Point3::origin()).norm() > 0.7 {
            inside = mid;
        } else {
            outside = mid;
        }
    }
    let (c, span) = bent(inside);
    assert!(
        sampled(&c, span) < 1e-3,
        "it touches: {}",
        sampled(&c, span)
    );
    assert!(run(&once(&[(c, span)]), 0).is_none(), "a line it touches");
    assert!(run(&once(&[bent(outside + 0.2)]), 0).is_none(), "past it");

    let (c, span) = periodic(&turn(24, section));
    let through = geom::Line {
        origin: c.eval(0.3 * span.1),
        ..geom_brep::wound_line(&c).unwrap().0
    };
    let edges = once(&[(c, span)]);
    assert_eq!(RimPieces::of(&edges).crosses_oddly(&through), None);
}

/// **Each undecided side withholds the count**: a half-plane that runs
/// through a piece's end, and a line with no direction, which a loop that
/// crosses itself in a figure of eight reads (its two halves go round equal
/// areas, opposite ways).
#[test]
fn an_undecided_side_is_no_count() {
    let (c, span) = periodic(&turn(24, section));
    let line = geom_brep::wound_line(&c).unwrap().0;
    let edges = once(&[(c.clone(), span)]);
    let pieces = RimPieces::of(&edges);
    let (cuts, _) = geom_brep::span_pieced(&c, span);
    let off = c.eval(cuts[7].0) - line.origin;
    assert_eq!(pieces.crossings(&line, off), None, "an end in the plane");
    assert_eq!(
        pieces.crossings(&line, line.dir.get()),
        None,
        "a half-plane along the line is none"
    );
    let eight = periodic(&turn(24, |a| {
        Point3::new(a.sin(), 0.5 * (2.0 * a).sin(), 0.0)
    }));
    assert!(run(&once(&[eight]), 0).is_none(), "a figure of eight");
}

/// **The one pose the count's fixed vector does not read**: a flat loop
/// whose line lies along it ([`RimPieces::crosses_oddly`]) is granted
/// nothing, and the same loop a tenth of a radian off is. Read at
/// `Interval`, the lane the question reads a run on: there the half-plane's
/// normal holds zero, where at `f64` it is a rounding's own direction.
#[test]
fn a_line_along_the_fixed_vector_reads_no_count() {
    // Begun off its quarter turns, so that no cut's end is in the half-plane.
    let flat = turn(24, |a| {
        Point3::new((a + 0.3).cos(), 0.7 * (a + 0.3).sin(), 0.0)
    });
    let granted = |to: Vec3<f64>| {
        let pose = turned(to);
        let edges = once(&[periodic(&flat.iter().map(|&p| pose(p)).collect::<Vec<_>>())]);
        let wide = lifted(&edges);
        spanned(&RimPieces::of(&wide), &wide[0].0, none()).map(|r| r.length().lo())
    };
    let along = world_off::<f64>();
    assert!(granted(along).is_none(), "along it");
    let near = along + Vec3::new(0.0, 0.1, 0.0);
    let beside = granted(near);
    assert!(beside.is_some_and(|r| r > 0.6), "beside it: {beside:?}");
}
