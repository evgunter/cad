//! **A nearly round ellipse arc sweeps the walls of a circle's arc**:
//! validation stores it as one where one stands in for it to within ε, so
//! every sweep that refuses an ellipse arc as unbuilt builds this one, and
//! the body passes tier 3, its smooth joints included.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use geom_core::{Arc2, Ellipse2, Point2, Point3, Tol, UnitVec2, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SegmentKind, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis};

/// Distances of the stretch from 1, in ε, that a circle stands in for.
const ROUND: [f64; 3] = [-0.49, 0.0, 0.49];

/// The unit ellipse about `(x, 0)`, `step` ε longer along x.
fn oval(x: f64, step: f64, sweep: f64) -> Ellipse2<f64> {
    Ellipse2 {
        centre: Point2::new(x, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0 + step * Tol::witness().eps(),
        semi_v: 1.0,
        sweep,
    }
}

fn whole(x: f64, step: f64) -> ProfileLoop<f64> {
    let arc = oval(x, step, TAU);
    RawLoop::new([(Point2::new(x + arc.semi_u, 0.0), Segment::Ellipse(arc))])
}

fn validated(lp: ProfileLoop<f64>) -> ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap_or_else(|e| panic!("{e}"))
}

/// Whether a validated profile holds an ellipse arc, which no sweep takes.
fn holds_an_ellipse(profile: &ValidatedProfile<f64>) -> bool {
    let mut segments = profile.loops().flat_map(|lp| lp.segments());
    segments.any(|s| matches!(s.kind, SegmentKind::Ellipse { .. }))
}

fn sound(body: &topo::Body<f64>, what: &str) {
    let got = topo::validate_geometric(body, Tol::witness());
    assert!(got.is_ok(), "{what}: {got:?}");
}

fn extruded(lp: ProfileLoop<f64>, what: &str) {
    let pull = Extrusion::Distance {
        depth: 1.0,
        slide: Vec2::new(0.0, 0.0),
        side: ExtrudeSide::Along,
    };
    let built = sweep::extrude(&validated(lp), pull, Tol::witness())
        .unwrap_or_else(|e| panic!("{what}: {e}"));
    sound(&built.body, what);
}

#[test]
fn a_round_whole_ellipse_extrudes_and_revolves() {
    let tol = Tol::witness();
    for step in ROUND {
        let what = |door: &str| format!("{door} at {step}");
        extruded(whole(0.0, step), &what("extrude"));
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        let ring = sweep::revolve(&validated(whole(3.0, step)), axis, Revolution::Full, tol)
            .unwrap_or_else(|e| panic!("{}: {e}", what("revolve")));
        sound(&ring.body, &what("revolve"));
    }
}

/// **Just past the circle, and in the band**, a whole ellipse is stored as
/// one and refuses only as unbuilt: the change of form leaves no gap where a
/// build refuses for the band.
#[test]
fn past_the_circle_only_the_unbuilt_wall_refuses() {
    for step in [-20.0, -3.0, -0.51, 0.51, 3.0, 20.0] {
        let pull = Extrusion::Distance {
            depth: 1.0,
            slide: Vec2::new(0.0, 0.0),
            side: ExtrudeSide::Along,
        };
        let got = sweep::extrude(&validated(whole(0.0, step)), pull, Tol::witness());
        assert!(
            matches!(got, Err(sweep::ExtrudeError::EllipseUnbuilt { .. })),
            "at {step}: {:?}",
            got.err()
        );
    }
}

/// A loft reads its sections as validation stores them, round ones too.
#[test]
fn a_round_whole_ellipse_lofts() {
    let places = [0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    let sections = [vec![whole(0.0, 0.4)], vec![whole(0.0, 0.0)]];
    let lofted = sweep::loft_body(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the loft: {e}"));
    sound(&lofted.body, "the loft");
}

/// A quarter arc between lines, entered and left smooth at its axes' ends: exactly, and
/// with a turn at its far joint that the tolerance still reads as none.
/// The wedge over that joint's edge reads as the joint does.
#[test]
fn a_round_leg_between_walls_builds_smooth() {
    let eps = Tol::witness().eps();
    for (step, turn) in ROUND
        .map(|s| (s, 0.0))
        .into_iter()
        .chain([(0.05, 0.8), (-0.05, -0.8)])
    {
        let arc = oval(0.0, step, FRAC_PI_2);
        let (from, to) = (Point2::new(arc.semi_u, 0.0), Point2::new(0.0, 1.0));
        let (s, c) = (turn * eps).sin_cos();
        let far = to + Vec2::new(-c, -s) * 3.0;
        let lp: ProfileLoop<f64> = RawLoop::new([
            (Point2::new(arc.semi_u, -2.0), Segment::Line),
            (from, Segment::Ellipse(arc)),
            (to, Segment::Line),
            (far, Segment::Line),
        ]);
        let what = format!("{step} from a circle, turned {turn}");
        assert_eq!(
            validated(lp.clone())
                .loops()
                .next()
                .unwrap()
                .tangent_joints(),
            [1, 2],
            "{what}"
        );
        extruded(lp, &what);
    }
}

/// **A leg that took a circle's arc beside another arc builds**: smooth on
/// into an arc of radius `rho` at an eighth of a turn from the axes, where
/// the change of form turns the joint, and the certificate of the edge there
/// reads that turn at a lever which grows as the two radii near each other.
/// Where the lever takes it past ε the profile keeps the ellipse arc, which
/// validates or is too near its neighbour to be told from it, and nothing
/// refuses for any other reason.
///
/// Red where the turn is read over the leg's own radius alone, and where
/// nothing is left for the bounds that the readers put above it.
#[test]
fn a_round_leg_beside_an_arc_builds_or_stays_an_ellipse() {
    let tol = Tol::witness();
    let (mut built, mut kept) = (0, 0);
    // Smooth on, and turned at the joint, where the readers' own bounds stand
    // above the turn.
    let smooth = [0.3, 0.69, 0.95, 1.05, 3.0, -0.9]
        .into_iter()
        .flat_map(|rho| [0.0, 0.02, 0.45, -0.1].map(|step| (rho, step, 0.0)));
    let turned = [0.9, 0.95, 0.98, 0.999]
        .into_iter()
        .flat_map(|turn| [(-1.0, 0.0, turn), (-1.0, 0.0, -turn), (-0.9, 0.02, turn)]);
    for (rho, step, turn) in smooth.chain(turned) {
        let what = format!("{step} from a circle, beside an arc of radius {rho}, turned {turn}");
        let (first, last) = (-0.6, FRAC_PI_4);
        let leg = oval(0.0, step, last - first);
        let on = |e: f64| leg.on_phase(UnitVec2::of_angle(e));
        let end = on(last);
        let along = Vec2::new(-leg.semi_u * last.sin(), last.cos()).normalize();
        let along = along + Vec2::new(-along.y, along.x) * (turn * tol.eps());
        let next = Arc2 {
            centre: end + Vec2::new(-along.y, along.x) * rho,
            radius: f64::abs(rho),
            sweep: 0.4 * f64::signum(rho),
        };
        let lp: ProfileLoop<f64> = RawLoop::new([
            (on(first), Segment::Ellipse(leg)),
            (end, Segment::Arc(next)),
            (next.landing(end), Segment::Line),
            (Point2::new(-0.3, 0.0), Segment::Line),
        ]);
        let profile = Profile::new(SketchPlane::xy(), vec![lp.clone()]);
        match profile.validate(tol) {
            Ok(profile) if !holds_an_ellipse(&profile) => {
                extruded(lp, &what);
                let axis = RevolveAxis {
                    origin: Point2::new(-3.0, 0.0),
                    dir: Vec2::new(0.0, 1.0),
                };
                let turned = sweep::revolve(&profile, axis, Revolution::Full, tol)
                    .unwrap_or_else(|e| panic!("{what}, revolved: {e}"));
                sound(&turned.body, &what);
                built += 1;
            }
            Ok(_)
            | Err(
                profile::ProfileError::MeetingUndecided { .. }
                | profile::ProfileError::MeetingUnread { .. },
            ) => {
                assert!(step != 0.0 || turn != 0.0, "{what}: a circle is one");
                kept += 1;
            }
            Err(e) => panic!("{what}: {e}"),
        }
    }
    assert!(built > 10 && kept > 3, "{built} built, {kept} kept");
}

/// A round half against the axis revolves to a ball.
#[test]
fn a_round_half_revolves_to_a_ball() {
    for step in ROUND {
        let arc = oval(0.0, step, PI);
        let lp = RawLoop::new([
            (Point2::new(arc.semi_u, 0.0), Segment::Ellipse(arc)),
            (Point2::new(-arc.semi_u, 0.0), Segment::Line),
        ]);
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(1.0, 0.0),
        };
        let ball = sweep::revolve(&validated(lp), axis, Revolution::Full, Tol::witness())
            .unwrap_or_else(|e| panic!("at {step}: {e}"));
        sound(&ball.body, &format!("the ball at {step}"));
    }
}
