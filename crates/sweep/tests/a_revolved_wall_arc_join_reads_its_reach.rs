//! **A wall–arc join the profile reads tangent sweeps as a tangent
//! join.** A line 0.05 long runs into an arc of radius 1 sweeping 0.05
//! rad whose start heading is turned `φ` off the line's. The profile
//! reads the joint's turn at the shorter leg's arm, 0.05, so up to
//! `φ = 19ε` it records a tangent joint. The walls the joint sweeps part
//! by `φ·0.05` over the narrower one's width, whatever the depth or the
//! turn that lengthens them along their edge, so the join is smooth and
//! certified as a tangency. Past `φ = 20ε` the profile's pair pass
//! escalates the line's clearance from the arc's carrier, so no larger
//! turn reaches the sweeps as a tangent joint.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::EdgeDescription;
use geom_core::{Arc2, CertifiedBounds, Decide, Interval, Point2, Real, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{Body, CertifiedPolicy, validate_geometric};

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

/// What a sweep of the profile stores at the joint: every edge between
/// two walls that part by no more than the turn, one at least, holds a
/// tangency, and tier 3 finds nothing.
fn tangent_join<T: Decide + CertifiedPolicy + CertifiedBounds>(
    what: &str,
    body: &Body<T>,
    tol: Tol,
) {
    let joins = body
        .curves()
        .filter_map(|(_, curve)| curve.certified())
        .filter(|curve| {
            matches!(
                curve.description(),
                EdgeDescription::TangentIntersection { .. }
            )
        })
        .count();
    assert!(joins > 0, "{what}: the join is stored as a tangency");
    if let Err(errors) = validate_geometric(body, tol) {
        panic!("{what}: {errors:?}");
    }
}

fn sweeps<T: Decide + CertifiedPolicy + CertifiedBounds>(
    phi: f64,
    v: &ValidatedProfile<T>,
    tol: Tol,
) {
    let at = |x: f64| T::from_f64(x);
    for depth in [1.0, 4.0, 40.0] {
        let what = format!("φ = {phi}ε, {depth} deep");
        let along = Extrusion::Distance {
            depth: at(depth),
            side: ExtrudeSide::Along,
        };
        let got = extrude(v, along, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        tangent_join(&what, &got.body, tol);
    }
    let what = format!("φ = {phi}ε, a radian round");
    let got = revolve(v, axis(), Revolution::Partial(at(1.0)), tol)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    tangent_join(&what, &got.body, tol);
    let what = format!("φ = {phi}ε, all the way round");
    let got = revolve(v, axis(), Revolution::Full, tol);
    let got = got.unwrap_or_else(|e| panic!("{what}: {e:?}"));
    tangent_join(&what, &got.body, tol);
}

#[test]
fn a_join_the_profile_reads_tangent_is_swept_tangent() {
    let tol = Tol::witness();
    for phi in [5.0, 10.0, 15.0] {
        let (v, lifted) = validated(&wall_arc(20.0, phi * tol.eps()));
        assert_eq!(
            v.loops()[0].tangent_joints(),
            &[1],
            "φ = {phi}ε: the profile reads the joint tangent at the 0.05 arm"
        );
        sweeps(phi, &v, tol);
        sweeps(phi, &lifted, tol);
    }
}

/// At `φ = 19ε` the walls part by `0.95ε` over the narrow face, at the
/// band's edge: the extrusions and the partial revolution are proved
/// tangent and stand at rest, and the full turn, whose touch is not
/// proved, is refused at the join. Which refusal is not pinned: a decided
/// crossing there is read past the narrower face's run
/// (`work/restfront/the-contact-reader-decides-a-crossing-at-the-folded-arm-where-the-stations-read-the-parting.md`).
#[test]
fn a_join_at_the_bands_edge_is_a_tangency_or_refused() {
    let tol = Tol::witness();
    let (v, _) = validated(&wall_arc(20.0, 19.0 * tol.eps()));
    assert_eq!(v.loops()[0].tangent_joints(), &[1]);
    for depth in [1.0, 4.0, 40.0] {
        let along = Extrusion::Distance {
            depth,
            side: ExtrudeSide::Along,
        };
        let got = extrude(&v, along, tol).unwrap_or_else(|e| panic!("{depth} deep: {e:?}"));
        tangent_join(&format!("{depth} deep"), &got.body, tol);
    }
    let got = revolve(&v, axis(), Revolution::Partial(1.0), tol)
        .unwrap_or_else(|e| panic!("a radian round: {e:?}"));
    tangent_join("a radian round", &got.body, tol);
    let refused = revolve(&v, axis(), Revolution::Full, tol)
        .map(|_| ())
        .expect_err("the full turn is refused at the join");
    assert!(
        matches!(
            refused,
            sweep::RevolveError::SliverJoin { .. } | sweep::RevolveError::SmoothJoinRefuted { .. }
        ),
        "{refused:?}"
    );
}
