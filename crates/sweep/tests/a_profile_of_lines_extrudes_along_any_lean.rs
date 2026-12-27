//! **A profile of lines extrudes along any vector that leaves its
//! sketch plane.** Each wall is the plane holding its segment and the
//! vector, each cap its station's frame, so the volume is the region's
//! area times the vector's component along the sketch normal, however
//! far the vector leans, and the build's tangents are its own
//! derivative. A profile that holds an arc refuses a leaning vector,
//! whichever loop holds it.
//!
//! The walls' sides, the struts' directions and the box lane at a real
//! lean are `a_sweep_keeps_the_frame_it_is_handed`'s rows, over the same
//! door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{
    Decide, Dual, Point2, Point3, Real, RigidMotion, Tol, UnitVec3, Vec3, WorkAllowance,
};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use sweep::test_support::brick;
use sweep::{ExtrudeError, Extruded, Extrusion, ExtrusionRead, SideWall, extrude};
use topo::test_support::{assert_volume_near, volume_at};
use topo::{AtRestBody, AtRestPolicy, Body, BooleanResult};

/// Rounding on a volume of a few units, past the certified pad.
const ROUNDING: f64 = 1e-13;

fn tol() -> Tol {
    Tol::witness()
}

fn polygon<T: Real>(corners: &[(f64, f64)]) -> ProfileLoop<T> {
    ProfileLoop::polygon(
        corners
            .iter()
            .map(|&(x, y)| Point2::new(T::from_f64(x), T::from_f64(y))),
    )
}

/// A loop's area, by the shoelace sum.
fn area(corners: &[(f64, f64)]) -> f64 {
    let n = corners.len();
    (0..n)
        .map(|i| {
            let ((x0, y0), (x1, y1)) = (corners[i], corners[(i + 1) % n]);
            x0 * y1 - x1 * y0
        })
        .sum::<f64>()
        .abs()
        / 2.0
}

fn validated<T: geom::StoresFoot>(
    plane: SketchPlane<T>,
    loops: Vec<ProfileLoop<T>>,
) -> ValidatedProfile<T> {
    Profile::new(plane, loops).validate(tol()).unwrap()
}

/// A plane turned about `x`, off the origin.
fn turned() -> SketchPlane<f64> {
    SketchPlane::from_frame(
        RigidMotion::rotation(UnitVec3::exact_x(), 0.4)
            .unwrap()
            .translated(Vec3::new(0.3, -1.0, 2.0))
            .unwrap(),
    )
}

/// `loops` on `xy`, extruded along `v`.
fn along<T: Decide + AtRestPolicy>(
    loops: Vec<ProfileLoop<T>>,
    v: Vec3<T>,
) -> Result<Extruded<T>, ExtrudeError> {
    extrude(
        &validated(SketchPlane::xy(), loops),
        Extrusion::Vector(v),
        tol(),
    )
}

fn assert_volume(what: &str, body: &AtRestBody<f64>, want: f64) {
    let got = volume_at(what, body, tol(), tol().eps());
    assert_volume_near(what, got.volume, got.volume_pad, want, ROUNDING);
}

/// An L with a reflex corner and no edge pair the lean treats alike.
const ELL: [(f64, f64); 6] = [
    (0.0, 0.0),
    (3.0, 0.2),
    (2.8, 1.1),
    (1.2, 1.0),
    (1.0, 2.5),
    (-0.2, 2.4),
];

/// A hole through the L's corner.
const HOLE: [(f64, f64); 3] = [(0.3, 0.3), (1.1, 0.4), (0.5, 0.9)];

/// **A holed leaning prism holds its base area times its height**, on
/// `xy` and on a plane no axis of which is a world axis, on both sides
/// of the plane, from a slight lean to one of nearly 80°, and its top cap
/// is the sketch's frame carried along the vector. The body is finished:
/// the door's leaf at `f64` is tier 3's.
#[test]
fn a_holed_leaning_prism_holds_its_base_times_its_height() {
    let base = area(&ELL) - area(&HOLE);
    for (on, plane) in [("xy", SketchPlane::xy()), ("turned", turned())] {
        let frame = plane.frame();
        let profile = validated(plane, vec![polygon(&ELL), polygon(&HOLE)]);
        for (a, b) in [(1e-6, 0.0), (0.7, -0.4), (0.0, 1.5), (-3.0, 2.0)] {
            for rise in [0.65, -0.65] {
                let what = format!("({a}, {b}, {rise}) on {on}");
                let v = frame.transform_vec(Vec3::new(a, b, rise));
                let built = extrude(&profile, Extrusion::Vector(v), tol())
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                assert_eq!(built.reversed, rise < 0.0, "{what}: the side");
                let geom::Surface::Plane { frame: top } =
                    built.body.face_surface(built.regions[0].top).unwrap()
                else {
                    panic!("{what}: a cap is a plane")
                };
                let carried = frame.transform_point(Point3::new(0.0, 0.0, 0.0)) + v;
                assert!(
                    (top.origin() - carried).norm() <= ROUNDING,
                    "{what}: the top cap's origin is the sketch's, carried along the vector: {:?}",
                    top.origin()
                );
                assert_volume(&what, &built.body, base * rise.abs());
            }
        }
    }
}

/// **An all-line profile asks nothing of the lean's size**: an in-plane
/// part inside the band builds, where the same vector over a profile
/// that holds an arc cannot be read as leaning or not.
#[test]
fn a_lean_in_the_band_builds_from_lines_and_escalates_from_an_arc() {
    let v = Vec3::new(3.0 * tol().eps(), 0.0, 2.0);
    let built = along(vec![polygon(&ELL)], v).expect("lines take any lean");
    assert_volume("a lean in the band", &built.body, 2.0 * area(&ELL));
    let disc = profile::circle(Point2::new(0.0, 0.0), 1.0, tol()).unwrap();
    let err = along(vec![disc.into()], v).expect_err("an arc's wall needs the lean decided");
    assert!(
        matches!(&err, ExtrudeError::ExtrusionEscalated { source }
            if source.predicate == ExtrusionRead::Obliquity.erased()),
        "{err:?}"
    );
}

/// **A lean that closes a corner refuses at its join.** A corner's walls
/// open by less the shallower the vector: this triangle's sharp corner,
/// definite in the sketch, swept a unit along the plane at a height of
/// `1.1·K·ε`, is a wedge inside the band, on either side of the plane.
/// Three hundred times higher the same lean builds.
#[test]
fn a_lean_that_closes_a_corner_refuses_at_its_join() {
    let corners = [(0.0, 0.0), (1.0, 0.0), (0.5, 0.1)];
    let low = 1.1 * tol().k() * tol().eps();
    for side in [1.0, -1.0] {
        let toward = |rise: f64| Vec3::new(-0.3, 0.9, side * rise);
        let err = along(vec![polygon(&corners)], toward(low)).expect_err("a closed corner");
        assert!(
            matches!(
                err,
                ExtrudeError::SliverJoin {
                    loop_index: 0,
                    vertex_index: 0,
                    ..
                }
            ),
            "side {side}: {err:?}"
        );
        let built = along(vec![polygon(&corners)], toward(300.0 * low)).expect("an open corner");
        assert_volume("an open corner", &built.body, area(&corners) * 300.0 * low);
    }
}

/// **A closed corner is named by its canonical vertex, on either side of
/// the plane.** Vertex 0 is swept first both ways, so a row on it cannot
/// tell the canonical index from the swept one: this corner is vertex 1,
/// which the reversed traversal reaches third.
#[test]
fn a_closed_corner_past_the_first_is_named_canonically_on_both_sides() {
    let corners = [(0.0, 0.0), (1.0, 0.05), (0.0, 0.1)];
    let low = 1.1 * tol().k() * tol().eps();
    for side in [1.0, -1.0] {
        let err = along(vec![polygon(&corners)], Vec3::new(0.1, 0.9, side * low))
            .expect_err("a closed corner");
        assert!(
            matches!(
                err,
                ExtrudeError::SliverJoin {
                    loop_index: 0,
                    vertex_index: 1,
                    ..
                }
            ),
            "side {side}: {err:?}"
        );
    }
}

/// **One arc anywhere refuses a leaning vector**, in the outer loop or
/// in a hole of an outer of lines, on either side of the plane, and the
/// refusal says which profiles lean.
#[test]
fn an_arc_in_any_loop_refuses_a_leaning_vector() {
    let circle = |x, r| ProfileLoop::from(profile::circle(Point2::new(x, 0.0), r, tol()).unwrap());
    let square = polygon(&[(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)]);
    let triangle = polygon(&[(-0.2, -0.2), (0.2, -0.2), (0.0, 0.2)]);
    for (what, loops) in [
        ("a disc", vec![circle(0.0, 1.0)]),
        ("a square bored by a circle", vec![square, circle(0.5, 0.5)]),
        (
            "a disc with a hole of lines",
            vec![circle(0.0, 1.0), triangle],
        ),
    ] {
        for rise in [1.0, -1.0] {
            let err = along(loops.clone(), Vec3::new(0.5, 0.0, rise)).expect_err(what);
            assert_eq!(err, ExtrudeError::ObliqueExtrusion, "{what} at {rise}");
        }
    }
    let text = ExtrudeError::ObliqueExtrusion.render(geom_brep::recourse::Reading::Build);
    assert!(
        text.contains("takes a profile of straight segments only"),
        "{text}"
    );
}

/// **A leaning post through a plate, by every operation.** The post's
/// base is a unit square and it crosses the unit-thick plate whole, so
/// the plate keeps a slanted tunnel and the shared part is a leaning
/// prism of the plate's thickness: `1`, whatever the lean.
#[test]
fn a_leaning_post_through_a_plate_adds_cuts_and_meets_in_closed_form() {
    let tol = tol();
    let plate = topo::test_support::finished(
        "the plate",
        brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.0, 1.0), tol),
        tol,
    );
    let post = extrude(
        &validated(
            SketchPlane::xy_at(Point3::new(-0.8, -0.6, -0.5)),
            vec![polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])],
        ),
        Extrusion::Vector(Vec3::new(0.9, 0.5, 2.0)),
        tol,
    )
    .expect("the post")
    .body;
    for (what, made, want) in [
        ("union", topo::union(&plate, &post, tol), 37.0),
        ("cut", topo::subtract(&plate, &post, tol), 35.0),
        ("meet", topo::intersect(&plate, &post, tol), 1.0),
    ] {
        let BooleanResult::Body(made) = made.unwrap_or_else(|e| panic!("{what}: {e:?}")) else {
            panic!("{what}: a body")
        };
        assert_volume(what, &made.body, want);
    }
}

/// **A leaning box hollows to its closed form**: the cavity is the box
/// scaled in each direction by its walls' own distance apart, so every
/// wall's plane is read by its offset and not only by the volume it
/// bounds.
#[test]
fn a_leaning_box_shells_to_its_closed_form() {
    let (side, wall) = (2.0, 0.1);
    let square = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
    for (a, b, rise) in [(0.8, 0.5, 1.5), (0.8, -0.5, -1.5), (6.0, 2.0, 1.5)] {
        let what = format!("({a}, {b}, {rise})");
        let v = turned().frame().transform_vec(Vec3::new(a, b, rise));
        let built = extrude(
            &validated(turned(), vec![polygon(&square)]),
            Extrusion::Vector(v),
            tol(),
        )
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let hollow =
            topo::shell(&built.body, wall, tol(), WorkAllowance::ONE).expect("the box hollows");
        let height: f64 = rise.abs();
        let apart = |lean: f64| side * height / f64::hypot(lean, height);
        let inner = [apart(a), apart(b), height]
            .iter()
            .map(|d| 1.0 - 2.0 * wall / d)
            .product::<f64>();
        assert_volume(&what, &hollow.body, side * side * height * (1.0 - inner));
    }
}

/// Every wall's normal and the far end of the strut it begins at,
/// coordinate by coordinate.
fn normals_and_strut_ends<T: Decide + AtRestPolicy>(body: &Body<T>, walls: &[SideWall]) -> Vec<T> {
    let mut out = Vec::new();
    for wall in walls {
        let geom::Surface::Plane { frame } = body.face_surface(wall.face).unwrap() else {
            panic!("a wall is a plane")
        };
        let n = frame.axis();
        let strut = body
            .get_curve_geom(body.get_edge(wall.strut).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap();
        let far = strut.carrier().eval(strut.params().1);
        out.extend([n.x, n.y, n.z, far.x, far.y, far.z]);
    }
    out
}

/// **A leaning build's tangents are the build's own derivative**: every
/// wall normal and strut end at `Dual` carries what a centred difference
/// of the `f64` builds reads, along the lean and along the rise, at a
/// zero lean and at a far one.
#[test]
fn a_leaning_builds_tangents_match_its_differences() {
    /// The difference's half-step.
    const H: f64 = 1e-6;
    let at = |v: [f64; 3]| {
        let built = along(vec![polygon(&ELL)], Vec3::new(v[0], v[1], v[2])).unwrap();
        normals_and_strut_ends(&built.body, &built.walls[0])
    };
    for v in [[0.0, 0.0, 1.2], [0.7, -0.4, 1.2], [-3.0, 2.0, -0.65]] {
        for slot in 0..3 {
            let d = |i: usize| Dual::new(v[i], if i == slot { 1.0 } else { 0.0 });
            let built = along(vec![polygon(&ELL)], Vec3::new(d(0), d(1), d(2))).unwrap();
            let step = |by: f64| {
                let mut moved = v;
                moved[slot] += by;
                at(moved)
            };
            let (lo, hi) = (step(-H), step(H));
            for (i, x) in normals_and_strut_ends(&built.body, &built.walls[0])
                .into_iter()
                .enumerate()
            {
                let slope = (hi[i] - lo[i]) / (2.0 * H);
                assert!(
                    (x.deriv - slope).abs() <= 1e-8 * (1.0 + slope.abs()),
                    "{v:?} along {slot}, read {i}: {} against {slope}",
                    x.deriv
                );
            }
        }
    }
}
