//! **A body turned inside out or mirrored states every chart image in its
//! own charts.**
//!
//! An edge's description can state images in surfaces' charts: a chart
//! image's one, or a shared row's one per wall
//! ([`EdgeDescription::stated_images`]). A reversal turns a plane's chart
//! and a reflection turns an analytic wall's, and each owes the
//! restatement to every image stated there. Tier 3 certifies the stated
//! images again, so it is what these rows ask.
//!
//! Two forms, each by a body that states it:
//!
//! - a shared row between a plane and an analytic wall: a D and a triangle
//!   swept along a line, a turn and a line, whose joints are such rows;
//! - a projected image: an oblique circle drawn on a ball's one sphere, so
//!   both its sides lie on one surface and it is described in that chart.
//!
//! Mutants they red: a reversal that restates chart images and leaves a
//! shared row's; a mirror that leaves a projected image as its map does,
//! or a shared row's in the period its negation lands in.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom::{Circle, Curve3, Frame, Surface};
use geom_brep::{
    CurveSelector, EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, Pcurve, Structural,
};
use geom_core::{Bounds, Decide, Interval, Point2, Point3, Size, Tol, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{PathLeg, RevolveAxis, path_sweep};
use topo::construction::{Construct as _, FaceSurface, MefSite};
use topo::{AtRestPolicy, Body, FinishedBody as _, Reflection, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

/// `points`, each with the bulge of the segment that leaves it, swept
/// along a line of 2, a turn of `angle` about the line `x = pole` and a
/// line of 2.
fn along_an_l<T: Decide + Bounds + AtRestPolicy>(
    points: &[(f64, f64, f64)],
    pole: f64,
    angle: f64,
) -> Body<T> {
    let at = |x, y| Point2::new(T::from_f64(x), T::from_f64(y));
    let section = bulge_loop(
        points
            .iter()
            .map(|&(x, y, bulge)| (at(x, y), T::from_f64(bulge)))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![section])
        .validate(tol())
        .unwrap();
    let line = PathLeg::Line {
        length: T::from_f64(2.0),
    };
    let turn = PathLeg::Turn {
        axis: RevolveAxis {
            origin: at(pole, 0.0),
            dir: Vec2::new(T::zero(), T::one()),
        },
        angle: T::from_f64(angle),
    };
    let swept = path_sweep(&profile, &[line, turn, line], tol()).unwrap();
    (*swept.body).clone()
}

/// A D, whose turned walls are planes, a cylinder and a torus, and a
/// triangle, whose turned walls are cones.
fn swept<T: Decide + Bounds + AtRestPolicy>() -> [(&'static str, Body<T>); 2] {
    let d = [
        (-0.5, -0.5, 0.0),
        (0.5, -0.5, 0.0),
        (0.5, 0.5, 0.0),
        (-0.5, 0.5, 1.0),
    ];
    let triangle = [(-0.5, -0.4, 0.0), (0.7, -0.3, 0.0), (0.1, 0.6, 0.0)];
    [
        ("the D", along_an_l(&d, 3.0, FRAC_PI_2)),
        ("the triangle", along_an_l(&triangle, 2.5, 1.1)),
    ]
}

/// Three planes: one along a chart's axis, one oblique, one generic.
fn planes<T: Decide>() -> [(&'static str, Reflection<T>); 3] {
    [
        ("x = 0", [0.0; 3], [1.0, 0.0, 0.0]),
        ("an oblique plane", [0.1, -0.2, 0.4], [1.0, 2.0, 3.0]),
        ("a generic plane", [0.2, -0.1, 0.3], [0.3, -0.5, 0.81]),
    ]
    .map(|(what, [x, y, z], [a, b, c])| {
        let across = Reflection::across(
            Point3::new(x, y, z).map(T::from_f64),
            Vec3::new(a, b, c).map(T::from_f64),
            tol(),
        );
        (what, across.unwrap())
    })
}

/// Tier 3's findings on `body` once its rows are complete.
fn findings<T: Decide + Bounds + AtRestPolicy>(body: Body<T>) -> Vec<ValidationError> {
    let body = topo::test_support::completed(body, tol()).unwrap();
    topo::geometric(&body, tol())
        .err()
        .map_or_else(Vec::new, |found| found.to_vec())
}

fn descriptions<T: Decide>(body: &Body<T>) -> impl Iterator<Item = &EdgeDescription<T>> {
    body.edges().map(|(_, edge)| {
        let curve = body.get_curve_geom(edge.curve).unwrap();
        curve.certified().unwrap().description()
    })
}

/// How many edges of `body` are a shared row with a plane on one side.
fn rows_on_a_plane<T: Decide>(body: &Body<T>) -> usize {
    descriptions(body)
        .filter(|d| {
            matches!(
                d,
                EdgeDescription::Intersection {
                    selector: CurveSelector::Structural(Structural::SharedRow(_)),
                    ..
                }
            ) && d
                .stated_images()
                .any(|(k, _)| matches!(body.get_surface(k), Ok(Surface::Plane { .. })))
        })
        .count()
}

fn a_shared_row_on_a_plane_reverses_and_mirrors<T: Decide + Bounds + AtRestPolicy>() {
    for (what, body) in swept::<T>() {
        assert!(rows_on_a_plane(&body) > 0, "{what}: a joint on a plane");
        let found = findings(body.clone());
        assert!(found.is_empty(), "{what}: {found:?}");
        // The complement of a body is no body at rest, but its edges are
        // edges.
        let edges: Vec<_> = findings(body.revert().unwrap())
            .into_iter()
            .filter(|f| matches!(f, ValidationError::EdgeCertification { .. }))
            .collect();
        assert!(edges.is_empty(), "{what} reverted: {edges:?}");
        for (across, reflection) in planes::<T>() {
            let image = topo::mirror_body(&body, &reflection, tol()).unwrap();
            assert_eq!(rows_on_a_plane(&image), rows_on_a_plane(&body), "{what}");
            let found = findings(image);
            assert!(found.is_empty(), "{what} across {across}: {found:?}");
        }
    }
}

#[test]
fn a_shared_row_on_a_plane_is_its_reversed_bodys_own() {
    a_shared_row_on_a_plane_reverses_and_mirrors::<f64>();
}

#[test]
fn a_shared_row_on_a_plane_is_its_reversed_bodys_own_at_the_interval_scalar() {
    a_shared_row_on_a_plane_reverses_and_mirrors::<Interval>();
}

/// **A boolean that reverses such a body, and one that takes its mirror
/// image, read its joints.** The sweep cut out of a block that holds it
/// is a cavity bounded by the reverted sweep, and a union with a block
/// far off keeps the mirror's edges as they are.
#[test]
fn a_boolean_takes_a_shared_row_on_a_plane_reversed_or_mirrored() {
    let block = |x: (f64, f64)| {
        let brick = sweep::test_support::brick::<f64>(x, (-9.0, 9.0), (-9.0, 9.0), tol());
        topo::test_support::finished("the block", brick, tol())
    };
    for (what, body) in swept::<f64>() {
        let body = topo::test_support::finished(what, body, tol());
        let cavity = topo::subtract(&block((-9.0, 9.0)), &body, tol())
            .unwrap_or_else(|e| panic!("{what} cut out of a block: {e:?}"));
        assert!(
            findings(Body::clone(&cavity.body().unwrap().body)).is_empty(),
            "{what}"
        );
        let (across, reflection) = planes().into_iter().next_back().unwrap();
        let image = body.mirrored(&reflection, tol()).unwrap();
        let both = topo::union(&image, &block((20.0, 21.0)), tol())
            .unwrap_or_else(|e| panic!("{what} across {across}, beside a block: {e:?}"));
        assert!(
            findings(Body::clone(&both.body().unwrap().body)).is_empty(),
            "{what}"
        );
    }
}

/// The unit ball with a circle of angular radius 0.3 drawn on its sphere
/// from a point of its seam.
fn drawn_ball<T: Decide + Bounds + AtRestPolicy>() -> Body<T> {
    let origin = Vec3::new(T::zero(), T::zero(), T::zero());
    let mut body = sweep::test_support::ball_poled_z_at::<T>(T::one(), origin, tol());
    let (seam, record) = body.edges().next().unwrap();
    let curve = body.get_curve_geom(record.curve).unwrap();
    let (t0, t1) = curve.certified().unwrap().params();
    let split = body
        .split_edge(seam, t0 + (t1 - t0) * T::from_f64(0.45), tol())
        .unwrap();
    let at = *body.get_point(split.point).unwrap() - Point3::origin();
    let north = (Vec3::new(T::zero(), T::zero(), T::one()) - at * at.z).normalize();
    let (cos, sin) = (T::from_f64(0.3_f64.cos()), T::from_f64(0.3_f64.sin()));
    // The circle's axis, 0.3 off the point along the parallel, so the
    // circle leaves the point along the seam and to one side of it.
    let axis = at * cos + at.cross(north) * sin;
    let centre = axis * cos;
    let circle = |axis| {
        let frame = Frame::new(Point3::origin() + centre, axis, (at - centre).normalize());
        Curve3::Circle(Circle::new(frame, Size::new(sin).unwrap()))
    };
    // The loop corner and the turning that keep the circle's inside on its
    // left are the seam's to say, so each is offered.
    let corners = [
        split.he_plus,
        body.get_half_edge(split.he_minus).unwrap().next,
    ];
    for corner in corners {
        let face = body.face_of_half_edge(corner).unwrap();
        let sphere = body.get_face(face).unwrap().surface;
        for axis in [axis, -axis] {
            let mut drawn = body.clone();
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart(sphere),
                carrier: geom_brep::StatedCurve::new(circle(axis)),
                param_start: T::zero(),
                param_end: T::tau(),
            };
            let site = MefSite::Chords {
                he1: corner,
                he2: corner,
            };
            if drawn.mef(site, spec, FaceSurface::Inherit, tol()).is_ok()
                && certified(&drawn).is_empty()
            {
                return drawn;
            }
        }
    }
    panic!("no corner takes the circle")
}

/// Tier 3's findings but those a circle drawn inside one surface makes:
/// its two faces could merge and its seam's vertex could go.
fn certified<T: Decide + Bounds + AtRestPolicy>(body: &Body<T>) -> Vec<ValidationError> {
    findings(body.clone())
        .into_iter()
        .filter(|f| {
            !matches!(
                f,
                ValidationError::MergeableFacesAtRest { .. }
                    | ValidationError::JoinableVertexAtRest { .. }
            )
        })
        .collect()
}

fn a_projected_image_mirrors<T: Decide + Bounds + AtRestPolicy>() {
    let body = drawn_ball::<T>();
    let projected = |b: &Body<T>| {
        descriptions(b)
            .flat_map(|d| d.stated_images())
            .filter(|(_, image)| matches!(image, Pcurve::Projected(_)))
            .count()
    };
    assert_eq!(projected(&body), 1, "the drawn circle's image");
    for (across, reflection) in planes::<T>() {
        let image = topo::mirror_body(&body, &reflection, tol()).unwrap();
        assert_eq!(projected(&image), 1, "across {across}");
        let found = certified(&image);
        assert!(found.is_empty(), "across {across}: {found:?}");
    }
}

#[test]
fn a_projected_image_is_its_mirrored_bodys_own() {
    a_projected_image_mirrors::<f64>();
}

#[test]
fn a_projected_image_is_its_mirrored_bodys_own_at_the_interval_scalar() {
    a_projected_image_mirrors::<Interval>();
}
