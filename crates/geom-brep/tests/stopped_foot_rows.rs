//! **What a projection run's best iterate is, read through the one
//! door** (`geom_brep::stopped_foot`): the facts the tolerance-free
//! projector and its reading door are pinned to, each red under a named
//! `PROJECT_MUTANT` site (`geom::PROJECT_MUTANT_SITES`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsCurve3, NurbsSurface, ProjectionStop};
use geom_brep::stopped_foot::{foot, foot_on, nearest_foot};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

use crate::shared::tol::band;

/// A planar curve over `[lo, hi]`, its control points `(x, y)` and
/// weights given.
fn planar(control: &[(f64, f64)], weights: &[f64], (lo, hi): (f64, f64)) -> NurbsCurve3<f64> {
    let p = control.len() - 1;
    let mut knots = vec![lo; p + 1];
    knots.extend(vec![hi; p + 1]);
    NurbsCurve3::new(
        KnotVector::clamped(knots, p).unwrap(),
        control
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect(),
        weights.to_vec(),
    )
    .unwrap()
}

/// A pose a few hundred metres from the origin.
fn far(shift: f64) -> Vec3<f64> {
    Vec3::new(1.0, -0.7, 0.3) * shift
}

/// **Newton's 2-cycle is no foot.** The parabola `y = x²/2 − 2`-like
/// Bézier over `[−2, 2]` projected from `(−1, 2)` with the seed `0`:
/// Newton steps `0 → 1 → 0` exactly, a repeat, at points where the
/// distance is far from stationary (the true foot is near `0.884`). The
/// run stops on the repeat and the door refuses it. Red under
/// `PROJECT_MUTANT=repeat-settles` (the door takes a repeat as a foot)
/// and `no-repeat-stop` (the run never names the repeat).
#[test]
fn the_parabolas_two_cycle_refuses() {
    let c = planar(
        &[(-2.0, 2.0), (0.0, -2.0), (2.0, 2.0)],
        &[1.0; 3],
        (-2.0, 2.0),
    );
    let run = c.project_from_seed(Point3::new(-1.0, 2.0, 0.0), 0.0);
    assert_eq!(run.stop, ProjectionStop::Repeat, "{run:?}");
    assert!(
        foot(run, band(), geom_core::test_support::StandIn::Reading).is_err(),
        "a 2-cycle is read as a foot: {run:?}"
    );
}

/// **A point a micron off a surface 300 m out ends at its foot.** The
/// `m5_pr7` bump patch posed 300 m from the origin, the point a micron
/// along its normal at `(0.4, 0.6)`: the residual is formed locally, so
/// the run ends on its own progress well inside its budget and the door
/// reads a foot at the planted place, a micron off. Red under
/// `PROJECT_MUTANT=world-residual`, where the run wanders over hundreds
/// of floats for its whole budget.
#[test]
fn a_point_a_micron_off_a_surface_300_m_out_ends_at_its_foot() {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let mut control = Vec::with_capacity(16);
    for iu in 0..4 {
        for iv in 0..4 {
            let (x, y) = (f64::from(iu) / 3.0, f64::from(iv) / 3.0);
            control.push(Point3::new(x, y, 3.6 * (x * (1.0 - x)) * (y * (1.0 - y))));
        }
    }
    let near = NurbsSurface::new(k(), k(), control, vec![1.0; 16]).unwrap();
    let o = far(300.0);
    let wall = near.map_points(|q| q + o);
    let jet = near.ders(0.4, 0.6);
    let n = jet.du.cross(jet.dv);
    let p = jet.point + o + n * (1e-6 / n.norm());
    let run = wall.project(p);
    assert!(run.stop != ProjectionStop::Budget, "{run:?}");
    let f = foot(run, band(), geom_core::test_support::StandIn::Reading).expect("a foot");
    let f = f.iterate();
    assert!((f.distance - 1e-6).abs() < 1e-12, "{f:?}");
    assert!(
        (f.u - 0.4).abs() < 1e-9 && (f.v - 0.6).abs() < 1e-9,
        "{f:?}"
    );
}

/// **An edge foot is stationary along its edge.** `store_rows`' saddle,
/// `S(u, v) = (u, v, 0.6uv)` over the unit square, projected from
/// `(1.2, 0.5, 0.5)`: the distance falls past `u = 1`, so the foot is on
/// that edge where it is stationary along `v`, at `v = 0.8/1.36`. The
/// active-set step reaches it. Red under
/// `PROJECT_MUTANT=clamped-edge-step`, where the clamped coupled step
/// pins `v ≈ 0.1516` with an exactly zero step while the distance still
/// falls along the edge, and the door refuses that.
#[test]
fn the_saddles_edge_foot_is_stationary_along_the_edge() {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, 0.6),
    ];
    let saddle = NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap();
    let run = saddle.project(Point3::new(1.2, 0.5, 0.5));
    let f = foot(run, band(), geom_core::test_support::StandIn::Reading).expect("an edge foot");
    let f = f.iterate();
    assert!(f.u == 1.0, "{f:?}");
    assert!((f.v - 0.8 / 1.36).abs() < 1e-9, "{f:?}");
}

/// **An arc's centre answers its radius.** The rational quadratic
/// quarter circle of radius 1 projected from its own centre, at the
/// origin and 300 m out: every point of the arc is a foot there, the
/// along-curve residual is rounding, and the door reads a foot at
/// distance 1, as a fillet's centre needs. Red under
/// `PROJECT_MUTANT=along-is-step`: the Newton step there is rounding
/// over rounding, and a step rule refuses the radius.
#[test]
fn an_arcs_centre_answers_its_radius() {
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let arc = planar(
        &[(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        &[1.0, w, 1.0],
        (0.0, 1.0),
    );
    for shift in [0.0, 300.0] {
        let o = far(shift);
        let arc = arc.map_points(|q| q + o);
        let run = arc.project(Point3::origin() + o);
        let f = foot(run, band(), geom_core::test_support::StandIn::Reading)
            .unwrap_or_else(|run| panic!("{shift} m: the centre reads no foot: {run:?}"));
        assert!(
            (f.iterate().distance - 1.0).abs() < 1e-9,
            "{shift} m: {f:?}"
        );
    }
}

/// **A curve end where the distance falls inward is no foot.** The
/// parabola `(t, t²)` over `[0, 1]` projected from `(0.01, 10)`, seeded
/// at `t = 0`: Newton's step points out of the domain (the distance is
/// near a maximum there), so the clamp pins `t = 0` with a zero step,
/// yet the distance falls moving into the domain. The door refuses it,
/// on the point too. Red under `PROJECT_MUTANT=edge-unsigned` (the door
/// takes an end whatever its sign) and `no-zero-stop` (the run names a
/// repeat, not the zero step).
#[test]
fn a_curve_end_where_the_distance_falls_inward_is_no_foot() {
    let c = planar(&[(0.0, 0.0), (0.5, 0.0), (1.0, 1.0)], &[1.0; 3], (0.0, 1.0));
    let p = Point3::new(0.01, 10.0, 0.0);
    let run = c.project_from_seed(p, 0.0);
    assert_eq!(run.stop, ProjectionStop::Zero, "{run:?}");
    assert!(run.best.is_some_and(|b| b.t == 0.0), "{run:?}");
    assert!(
        foot(run, band(), geom_core::test_support::StandIn::Reading).is_err(),
        "{run:?}"
    );
    assert!(
        foot_on(run, band(), geom_core::test_support::StandIn::Reading).is_err(),
        "{run:?}"
    );
}

/// **A far foot of a projection that wasn't read for the nearest is no
/// foot**, for the stored root's certificate and for the reader it takes it
/// through. A flat net's foot a metre under the point is stationary, and
/// [`foot`] reads it. Where a corner far along the net is no number, nothing
/// was read of a nearer foot there.
///
/// Red against the certificate's foot read by [`foot`], and against a net's
/// size taken from a corner that is infinite.
#[test]
fn a_far_foot_not_read_for_the_nearest_is_no_foot() {
    let row = geom_core::test_support::StandIn::Reading;
    let lane = geom_brep::NurbsLane::<f64>::certified();
    for (corner, read) in [(0.0, true), (f64::NAN, false), (f64::INFINITY, false)] {
        let rows = [(0.0, 0.0), (1.0, 0.0), (2.0, corner)];
        let flat = NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            rows.into_iter()
                .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
                .collect(),
            vec![1.0; 6],
        )
        .unwrap();
        let p = Point3::new(0.25, 0.5, 1.0);
        let run = flat.project(p);
        assert_eq!(run.nearest, read, "corner at {corner}: {run:?}");
        assert!(
            foot(run, band(), row).is_ok(),
            "corner at {corner}: {run:?}"
        );
        assert_eq!(nearest_foot(run, band(), row).is_ok(), read, "{corner}");
        assert_eq!(
            lane.surface_foot(&flat, p, band()).is_ok(),
            read,
            "{corner}"
        );
        let on = flat.project_from_seed(Point3::new(0.25, 0.5, 0.0), 0.4, 0.9);
        assert!(
            !on.nearest && nearest_foot(on, band(), row).is_ok(),
            "{corner}"
        );
    }
}
