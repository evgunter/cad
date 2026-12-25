//! **A donut notched at any pose is answered alike**: hand-built rims
//! across either seam, round more than half of the torus, and on images
//! stored whole turns away.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom::{Curve3, Frame, RingTorus, Surface};
use geom_brep::{EdgeCurveSpec, FaceSense, StatedCurve};
use geom_core::{Point3, Size, Tol, Vec3};
use std::f64::consts::PI;
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, FaceKey, ValidationError};
const MAJOR: f64 = 1.5;
const MINOR: f64 = 0.5;

/// The donut with a notch in its top, made by hand, and its torus face: one
/// face whose one loop is the notch's rim, four arcs. The notch lies between
/// the azimuths `u` and above the tube angles `v0` and `π − v0`.
pub fn notched(u: (f64, f64), v0: f64, turns: [f64; 4], tol: Tol) -> (Body<f64>, FaceKey) {
    let v1 = PI - v0;
    let torus = Surface::Torus {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: RingTorus::fixture(MAJOR, MINOR, tol),
    };
    let at = |u: f64, v: f64| torus.eval(u, v);
    let radial = |u: f64| Vec3::new(u.cos(), u.sin(), 0.0);
    let arc = |centre, axis: Vec3<f64>, radius, from, (a, b): (f64, f64), k: f64| {
        let (a, b) = (a + k * 2.0 * PI, b + k * 2.0 * PI);
        let s = (b - a).signum();
        let circle = Curve3::circle(centre, axis * s, Size::fixture(radius), from);
        EdgeCurveSpec::arc_of_circle(StatedCurve::new(circle), s * a, s * b).unwrap()
    };
    let parallel = |v: f64, span, k| {
        let centre = Point3::new(0.0, 0.0, MINOR * v.sin());
        let radius = MAJOR + MINOR * v.cos();
        arc(centre, Vec3::unit_z(), radius, Vec3::unit_x(), span, k)
    };
    let meridian = |u: f64, span, k| {
        let r = radial(u);
        arc(
            Point3::origin() + r * MAJOR,
            r.cross(Vec3::unit_z()),
            MINOR,
            r,
            span,
            k,
        )
    };
    // The rim, which parts the torus into the notch's patch and the rest.
    let mut b = Body::<f64>::new();
    let seed = b.mvfs(at(u.0, v0), FaceSense::ALONG).unwrap();
    let whole = FaceSurface::New {
        surface: torus.clone(),
        sense: FaceSense::ALONG,
    };
    b.set_face_surface(seed.face, whole).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let e1 = b
        .mev(lone, at(u.1, v0), parallel(v0, u, turns[0]), tol)
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let e2 = b
        .mev(
            fan(e1.he_minus),
            at(u.1, v1),
            meridian(u.1, (v0, v1), turns[1]),
            tol,
        )
        .unwrap();
    let e3 = b
        .mev(
            fan(e2.he_minus),
            at(u.0, v1),
            parallel(v1, (u.1, u.0), turns[2]),
            tol,
        )
        .unwrap();
    let chord = |b: &mut Body<f64>, he1, he2, curve| {
        b.mef(
            MefSite::Chords { he1, he2 },
            curve,
            FaceSurface::Inherit,
            tol,
        )
        .unwrap()
    };
    let e4 = chord(
        &mut b,
        e3.he_minus,
        e1.he_plus,
        meridian(u.0, (v1, v0), turns[3]),
    );
    // The patch, parted into the notch's three planes.
    let line = |u| EdgeCurveSpec::line_between(at(u, v0), at(u, v1));
    let near = EdgeCurveSpec::line_between(at(u.0, v1), at(u.0, v0));
    let near = chord(&mut b, e4.he_plus, e1.he_plus, near).face;
    let far = chord(&mut b, e2.he_plus, e3.he_plus, line(u.1)).face;
    let along = |u: f64| Vec3::unit_z().cross(radial(u));
    for (face, origin, normal, x) in [
        (near, at(u.0, v0), along(u.0), radial(u.0)),
        (far, at(u.1, v0), -along(u.1), radial(u.1)),
        (seed.face, at(u.0, v0), Vec3::unit_z(), Vec3::unit_x()),
    ] {
        let surface = Surface::Plane {
            frame: Frame::new(origin, normal, x),
        };
        let plane = FaceSurface::New {
            surface,
            sense: FaceSense::ALONG,
        };
        b.set_face_surface_unvouched_for_tests(face, plane).unwrap();
    }
    let edges: Vec<_> = b.edges().map(|(e, _)| e).collect();
    for e in edges {
        b.describe_at_rest(e, tol).unwrap();
    }
    topo::mint_pcurves(&mut b, tol).unwrap();
    (b, e4.face)
}

#[test]
fn a_notch_at_any_pose_is_the_rest_round_its_rim() {
    let tol = Tol::witness();
    let none = [0.0; 4];
    let mut bad = vec![];
    for (u, v0, turns) in [
        ((0.4, 1.3), 0.9, none),
        ((-0.5, 0.6), 0.9, none),
        ((5.9, 6.9), 0.9, none),
        ((0.4, 1.3), 0.1, none),
        ((0.4, 1.3), -0.9, none),
        ((0.2, 6.0), -1.2, none),
        ((-3.0, 2.9), -1.2, none),
        ((0.4, 1.3), 0.9, [1.0, 0.0, 0.0, 0.0]),
        ((0.4, 1.3), 0.9, [0.0, -1.0, 0.0, 1.0]),
        ((0.4, 1.3), -0.9, [-1.0, 1.0, 1.0, 0.0]),
        ((0.2, 6.0), -1.2, [0.0, 0.0, 1.0, -1.0]),
        ((0.4, 0.401), 1.5, none),
    ] {
        let at = format!("{u:?} above {v0}, turns {turns:?}");
        let (body, face) = notched(u, v0, turns, tol);
        let raw = |b: &Body<f64>| {
            let to = topo::test_support::pinned_resolution(tol);
            // Raw door: tier 3 refuses the notched donut by name as a limit.
            topo::test_support::measure_unvalidated(b, tol, to).map(|m| m.enclosure.volume)
        };
        let plug = MINOR.powi(2) * (PI - 2.0 * v0 - (2.0 * v0).sin()) / 2.0 * MAJOR * (u.1 - u.0);
        // The segment is symmetric about the core circle: Pappus at the major radius.
        let want = 2.0 * PI.powi(2) * MAJOR * MINOR.powi(2) - plug;
        let mut check = |ok: bool, said: String| {
            if !ok {
                bad.push(format!("{at}: {said}"))
            }
        };
        let found = topo::validate_geometric(&body, tol);
        check(
            found == Err(vec![ValidationError::TorusFaceOutsideItsLoops { face }]),
            format!("notched {found:?}"),
        );
        let got = raw(&body);
        check(
            got.as_ref().is_ok_and(|g| (g - want).abs() < 1e-9),
            format!("notched {got:?} is {want}"),
        );
        // The material on the other side of all: the plug, whose face is the patch.
        let other = body
            .revert()
            .unwrap()
            .flipped_face_sense_for_tests(face, tol)
            .unwrap();
        let found = topo::validate_geometric(&other, tol);
        check(found == Ok(()), format!("plug {found:?}"));
        let got = raw(&other);
        check(
            got.as_ref().is_ok_and(|g| (g - plug).abs() < 1e-9),
            format!("plug {got:?} is {plug}"),
        );
        // The plug with its torus face's bit wrong.
        let bit = other.flipped_face_sense_for_tests(face, tol).unwrap();
        let found = topo::validate_geometric(&bit, tol);
        check(
            found == Err(vec![ValidationError::TorusFaceOutsideItsLoops { face }]),
            format!("plug turned {found:?}"),
        );
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
