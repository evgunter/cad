//! **A wall–arc join the profile reads tangent revolves whatever its walls'
//! angle** (DESIGN `[edges]`). A line 0.05 long runs into an arc of radius
//! 1 sweeping 0.05 rad whose start heading is turned `φ` off the line's. The
//! profile reads the joint's turn at the shorter leg's arm, 0.05, so at
//! `φ = 5ε` and `10ε` it records a tangent joint. Revolved 20 m off the
//! axis, the walls' dihedral is read at the faces' reach, which runs about
//! the rim and exceeds the profile's arm: there the walls part by `φ·1`, in
//! band. They run on to opposite sides of the rim, so the join builds, full
//! and partial, at `f64` and at `Interval`, and its class stays undecided.
//! Past `φ = 20ε` the profile's pair pass escalates the line's clearance
//! from the arc's carrier, so no larger turn reaches the revolve as a
//! tangent joint.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Interval, Point2, Real, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane, ValidatedProfile};
use sweep::{Revolution, RevolveAxis, revolve};

/// The loop, `x0` off the y axis: up the line, round the arc, and two
/// lines home.
fn wall_arc(x0: f64, phi: f64) -> Profile<f64> {
    let h = std::f64::consts::FRAC_PI_2 + phi;
    let p1 = Point2::new(x0, 0.05);
    let c = Point2::new(p1.x - h.sin(), p1.y + h.cos());
    let a0 = (p1.y - c.y).atan2(p1.x - c.x);
    let q = Point2::new(c.x + (a0 + 0.05).cos(), c.y + (a0 + 0.05).sin());
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new(vec![
            (Point2::new(x0, 0.0), Segment::Line),
            (
                p1,
                Segment::Arc(Arc2 {
                    centre: c,
                    radius: 1.0,
                    sweep: 0.05,
                }),
            ),
            (q, Segment::Line),
            (Point2::new(x0 - 0.1, 0.0), Segment::Line),
        ])],
    )
}

fn validated(p: &Profile<f64>) -> (ValidatedProfile<f64>, ValidatedProfile<Interval>) {
    let tol = Tol::witness();
    let v = p.validate(tol).expect("the profile validates");
    let lifted = Profile::new(
        SketchPlane::xy(),
        p.loops
            .iter()
            .map(|lp| lp.fixture_at(geom_core::Interval::from_f64))
            .collect(),
    )
    .validate(tol)
    .expect("the profile validates at Interval");
    (v, lifted)
}

fn axis<T: Real>() -> RevolveAxis<T> {
    RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: Vec2::new(T::zero(), T::one()),
    }
}

#[test]
fn a_join_the_profile_reads_tangent_revolves_undecided() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for m in [5.0, 10.0] {
        let (v, lifted) = validated(&wall_arc(20.0, m * eps));
        assert_eq!(
            v.regions()[0].outer().tangent_joints(),
            &[1],
            "φ = {m}ε: the profile reads the joint tangent at the 0.05 arm"
        );
        for turn in [Revolution::Full, Revolution::Partial(1.0)] {
            let body = revolve(&v, axis(), turn, tol)
                .unwrap_or_else(|e| panic!("φ = {m}ε, {turn:?}: {e:?}"))
                .body;
            assert_eq!(
                crate::common::contact_edges::rows_marked(&body, topo::ContactMark::Unmarked),
                1,
                "φ = {m}ε, {turn:?}: the join's rim, undecided at the walls' reach"
            );
        }
        for turn in [
            Revolution::Full,
            Revolution::Partial(Interval::from_f64(1.0)),
        ] {
            revolve(&lifted, axis(), turn, tol)
                .unwrap_or_else(|e| panic!("φ = {m}ε, {turn:?} at Interval: {e:?}"));
        }
    }
}
