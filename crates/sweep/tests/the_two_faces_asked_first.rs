//! **The interior-loop guard asks about the two faces first**, driven from
//! bodies: where a face of each implicit kind ends is read off the body's
//! own cover or chart window (`topo::cover::face_ends`), and a graze of the
//! two surfaces past that end is nothing to the pair. The stage's own
//! families are `geom_brep`'s
//! (`pair_section::spline_implicit::faces::rows`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::{Affine3, Mat3, Point2, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, finished, revolved_about_y, stacked_at};
use topo::Body;

fn tol() -> Tol {
    Tol::witness()
}

/// A block whose lofted top wall crests at the point `p` with the outward
/// normal `−n`, so that it grazes there a surface through `p` with the
/// normal `n`, and curves off it every way. It runs 0.3 to each side.
fn crest(p: Vec3<f64>, n: Vec3<f64>) -> topo::AtRestBody<f64> {
    let zs = [-0.3, 0.0, 0.3];
    let section = |z: f64| {
        let side = -0.1 - 0.5 * z * z;
        let at = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
        vec![bulge_loop(vec![
            at(-0.3, -0.5, 0.0),
            at(0.3, -0.5, 0.0),
            at(0.3, side, 1.0 / 3.0),
            at(-0.3, side, 0.0),
        ])]
    };
    let lofted = sweep::loft_body(
        &zs.map(section),
        &stacked_at(&zs),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("it lofts");
    // The block's up is `−n`, and its loft runs along the partner's face.
    let up = -n;
    let across = if n.z.abs() > 1e-3 {
        Vec3::unit_y()
    } else {
        Vec3::unit_z()
    };
    let along = across.cross(up);
    let placed = geom_core::test_support::rigid(
        &Affine3::from_parts(Mat3::from_cols(across, up, along), p),
        tol(),
    );
    let moved = topo::transform_rigid(&lofted.body, &placed).expect("it moves");
    finished("the crest", moved, tol())
}

/// A solid of revolution about the `y` axis whose wall runs from `from` to
/// `to` with the given bulge, closed square to the axis at both.
fn turned(from: (f64, f64), to: (f64, f64), bulge: f64) -> Body<f64> {
    let at = |(x, y): (f64, f64), bulge: f64| (Point2::new(x, y), bulge);
    revolved_about_y(
        vec![
            at((0.0, from.1), 0.0),
            at(from, bulge),
            at(to, 0.0),
            at((0.0, to.1), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// The partner's face of `kind`, ended `short` of the graze (or past it,
/// where `short` is negative), in metres or, round a circle of its section,
/// in radians, and the graze: its point and the partner's
/// outward normal there.
fn partner(kind: Partner, short: f64) -> (Body<f64>, Vec3<f64>, Vec3<f64>) {
    let round = |c: f64, r: f64, a: f64| (c + r * a.cos(), r * a.sin());
    let out = |a: f64| Vec3::new(a.cos(), a.sin(), 0.0);
    let arc = |c: f64, r: f64, at: f64| {
        let (lo, hi) = (-0.6, at - short);
        let wall = turned(round(c, r, lo), round(c, r, hi), ((hi - lo) / 4.0).tan());
        let (x, y) = round(c, r, at);
        (wall, Vec3::new(x, y, 0.0), out(at))
    };
    let end = -short;
    match kind {
        Partner::Plane => (
            topo::test_support::brick((0.0, 1.0), (-1.0, end), (-1.0, 1.0), tol()),
            Vec3::unit_x(),
            Vec3::unit_x(),
        ),
        Partner::Cylinder => (
            turned((1.0, -1.0), (1.0, end), 0.0),
            Vec3::unit_x(),
            Vec3::unit_x(),
        ),
        Partner::Cone => (
            turned((1.4, -1.0), (1.0 - 0.4 * end, end), 0.0),
            Vec3::unit_x(),
            Vec3::new(1.0, 0.4, 0.0) / 1.16_f64.sqrt(),
        ),
        Partner::Sphere => arc(0.0, 1.0, 0.5),
        Partner::TorusTube => arc(0.7, 0.3, 0.5),
        Partner::TorusTurn => {
            let at = 0.9;
            let elbow = revolved_about_y(
                vec![(Point2::new(1.0, -0.3), 1.0), (Point2::new(1.0, 0.3), 1.0)],
                Revolution::Partial(at - short / 1.3),
                tol(),
            );
            // A turn about `y` takes `x` toward `−z`.
            let n = Vec3::new(at.cos(), 0.0, -at.sin());
            (elbow, n * 1.3, n)
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Partner {
    Plane,
    Cylinder,
    Cone,
    Sphere,
    /// A torus's face, ended round its tube.
    TorusTube,
    /// A torus's face, ended about its axis.
    TorusTurn,
}

impl Partner {
    fn surface(self) -> SurfaceKind {
        match self {
            Self::Plane => SurfaceKind::Plane,
            Self::Cylinder => SurfaceKind::Cylinder,
            Self::Cone => SurfaceKind::Cone,
            Self::Sphere => SurfaceKind::Sphere,
            Self::TorusTube | Self::TorusTurn => SurfaceKind::Torus,
        }
    }
}

/// The guard's verdict of every pair of a face of `kind` with a lofted wall.
fn verdicts(kind: Partner, short: f64) -> Vec<String> {
    let (a, p, n) = partner(kind, short);
    let a = finished("the partner", a, tol());
    let b = crest(p, n);
    let is = |body: &Body<f64>, face, kind| body.face_surface(face).unwrap().kind() == kind;
    topo::test_support::no_event_section_report(&a, &b, &[], tol())
        .expect("the section pass reads every pair")
        .into_iter()
        .filter(|(fa, fb, _)| is(&a, *fa, kind.surface()) && is(&b, *fb, SurfaceKind::Nurbs))
        .map(|(_, _, verdict)| verdict)
        .collect()
}

/// Asserts that a graze 0.2 past the end of the partner's face is nothing to
/// the guard, by the two faces' own reading, and one 0.2 inside it is a
/// tangency, so the surfaces do touch.
fn a_graze_counts_only_in_the_face(kind: Partner) {
    let past = verdicts(kind, 0.2);
    assert!(
        !past.is_empty() && past.iter().all(|v| v == "Ok([Faces])"),
        "{kind:?}, past the end: {past:?}"
    );
    let within = verdicts(kind, -0.2);
    assert!(
        within.iter().any(|v| v.contains("Tangent")),
        "{kind:?}, in the face: {within:?}"
    );
}

/// **A graze past the end of the partner's face clears by the two faces'
/// reading, and one in it is refused**, the end read off the body. Red with
/// the stage saying nothing (the older reading lists the first as a touch off
/// the face), and with an end read 0.4 short (the second clears).
#[test]
fn a_graze_past_the_end_of_a_planes_face_clears() {
    a_graze_counts_only_in_the_face(Partner::Plane);
}

/// [`a_graze_past_the_end_of_a_planes_face_clears`], of a cylinder.
#[test]
fn a_graze_past_the_end_of_a_cylinders_face_clears() {
    a_graze_counts_only_in_the_face(Partner::Cylinder);
}

/// [`a_graze_past_the_end_of_a_planes_face_clears`], of a cone.
#[test]
fn a_graze_past_the_end_of_a_cones_face_clears() {
    a_graze_counts_only_in_the_face(Partner::Cone);
}

/// [`a_graze_past_the_end_of_a_planes_face_clears`], of a sphere.
#[test]
fn a_graze_past_the_end_of_a_spheres_face_clears() {
    a_graze_counts_only_in_the_face(Partner::Sphere);
}

/// [`a_graze_past_the_end_of_a_planes_face_clears`], of a torus's face at an
/// end round its tube, read off its chart window.
#[test]
fn a_graze_past_the_end_of_a_torus_faces_tube_clears() {
    a_graze_counts_only_in_the_face(Partner::TorusTube);
}

/// [`a_graze_past_the_end_of_a_planes_face_clears`], of a torus's face at an
/// end about its axis.
#[test]
fn a_graze_past_the_end_of_a_torus_faces_turn_clears() {
    a_graze_counts_only_in_the_face(Partner::TorusTurn);
}

/// The rim's radius.
const R: f64 = 0.5;

/// The cylinder of radius [`R`] about `(0, y)`, `z ∈ [0, 1]`.
fn post(y: f64) -> topo::AtRestBody<f64> {
    let circle = vec![bulge_loop(vec![
        (Point2::new(R, y), 1.0),
        (Point2::new(-R, y), 1.0),
    ])];
    let profile = profile::Profile::new(profile::SketchPlane::<f64>::xy(), circle)
        .validate(tol())
        .unwrap();
    let along = sweep::Extrusion::Distance {
        depth: 1.0,
        side: sweep::ExtrudeSide::Along,
    };
    finished(
        "the post",
        sweep::extrude(&profile, along, tol()).unwrap().body,
        tol(),
    )
}

/// A stack of discs lofted from the height `from`, of radius `radius(z)`.
fn plug(from: f64, radius: impl Fn(f64) -> f64) -> topo::AtRestBody<f64> {
    let zs = [from, from + 0.2, from + 0.4];
    let section = |z: f64| {
        let r = radius(z);
        vec![bulge_loop(vec![
            (Point2::new(-r, 0.0), 1.0),
            (Point2::new(r, 0.0), 1.0),
        ])]
    };
    let lofted = sweep::loft_body(
        &zs.map(section),
        &stacked_at(&zs),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .unwrap();
    finished("the plug", lofted.body, tol())
}

fn volume(body: &topo::AtRestBody<f64>) -> f64 {
    topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("its volume reads")
        .enclosure
        .volume
}

/// Whether every pair of `a`'s walls on a surface of `kind` and a lofted
/// one clears.
fn walls_clear(a: &topo::AtRestBody<f64>, kind: SurfaceKind, b: &topo::AtRestBody<f64>) -> bool {
    topo::test_support::no_event_section_report(a, b, &[], tol())
        .unwrap()
        .iter()
        .filter(|(f, g, _)| {
            (
                a.face_surface(*f).unwrap().kind(),
                b.face_surface(*g).unwrap().kind(),
            ) == (kind, SurfaceKind::Nurbs)
        })
        .all(|(_, _, verdict)| verdict.starts_with("Ok"))
}

/// **What the section does wholly at an end is the edge's to answer, and the
/// boolean answers it**: the guard clears each of these, and the reading of
/// the rim refuses it or builds it right. A plug standing on the post goes
/// on from its wall at a tangent, all along the rim; the union, where it
/// builds, holds the two volumes and no more. (At ε = 1e-6 it is refused.)
#[test]
fn a_wall_going_on_at_a_tangent_from_the_rim_is_the_rims_to_answer() {
    let (post, plug) = (post(0.0), plug(1.0, |z| R + 0.5 * (z - 1.0) * (z - 1.0)));
    assert!(walls_clear(&post, SurfaceKind::Cylinder, &plug));
    match topo::union(&post, &plug, tol()) {
        Ok(union) => {
            let union = &union.body().expect("a union").body;
            let (got, want) = (volume(union), volume(&post) + volume(&plug));
            assert!((got - want).abs() < 1e-7, "{got} against {want}");
        }
        Err(refusal) => assert!(
            matches!(tol().eps(), 1e-6),
            "refused at the run's ε: {refusal:?}"
        ),
    }
}

/// [`a_wall_going_on_at_a_tangent_from_the_rim_is_the_rims_to_answer`], of a
/// closed loop round the axis half an ε under the rim, the plug crossing the
/// post's wall there, and of a touch at one point of the rim: both refused.
#[test]
fn a_loop_or_a_touch_on_the_rim_is_refused_by_the_rim() {
    let at = 1.0 - 0.5 * tol().eps();
    let crossing = plug(at - 0.2, |z| R + (z - at));
    let touching = {
        let zs = [1.0, 1.2, 1.4];
        let section = |z: f64| {
            let side = -0.1 - 0.5 * (z - 1.0) * (z - 1.0);
            let at = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
            vec![bulge_loop(vec![
                at(-0.3, -1.0, 0.0),
                at(0.3, -1.0, 0.0),
                at(0.3, side, 1.0 / 3.0),
                at(-0.3, side, 0.0),
            ])]
        };
        let lofted = sweep::loft_body(
            &zs.map(section),
            &stacked_at(&zs),
            &sweep::LoftMatch::InOrder,
            2,
            tol(),
        )
        .unwrap();
        finished("the touching block", lofted.body, tol())
    };
    for (what, post, wall) in [
        ("a loop", post(0.0), crossing),
        ("a touch", post(R), touching),
    ] {
        assert!(walls_clear(&post, SurfaceKind::Cylinder, &wall), "{what}");
        let union = topo::union(&post, &wall, tol()).map(|_| ());
        assert!(union.is_err(), "{what}: the union builds");
        let common = topo::intersect(&post, &wall, tol()).map(|_| ());
        assert!(common.is_err(), "{what}: the intersection builds");
    }
}

/// **A sphere's face ends at its rim to within the band**: a plate whose
/// hole goes on at a tangent from the equator of a half ball is the rim's to
/// answer, so the guard clears it, and one whose hole reaches 2ε below the
/// equator, into the half ball's face, it does not clear. Red at the rim
/// with the face's end read off a cover that runs on past it by more than
/// the band.
#[test]
fn a_hole_tangent_at_a_half_balls_rim_clears_and_one_two_eps_past_it_does_not() {
    let ball = finished(
        "the ball",
        ball_poled_z(R, Vec3::new(0.0, 0.0, 1.0), tol()),
        tol(),
    );
    let below = topo::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.0, 1.0), tol());
    let half = topo::intersect(&ball, &finished("the slab", below, tol()), tol())
        .expect("the ball is cut at its equator");
    let half = &half.body().expect("a half ball").body;
    for (enters, clears) in [(0.0, true), (2.0, false)] {
        let from = 1.0 - enters * tol().eps();
        let zs = [from, from + 0.2, from + 0.4];
        let section = |z: f64| {
            let r = R + 0.5 * (z - from) * (z - from);
            let ring = |r: f64, turn: f64| {
                bulge_loop(vec![
                    (Point2::new(-r * turn, 0.0), turn),
                    (Point2::new(r * turn, 0.0), turn),
                ])
            };
            vec![ring(1.0, 1.0), ring(r, -1.0)]
        };
        let lofted = sweep::loft_body(
            &zs.map(section),
            &stacked_at(&zs),
            &sweep::LoftMatch::InOrder,
            2,
            tol(),
        )
        .unwrap();
        let plate = finished("the plate", lofted.body, tol());
        assert_eq!(
            walls_clear(half, SurfaceKind::Sphere, &plate),
            clears,
            "the hole reaching {enters} ε into the face"
        );
    }
}
