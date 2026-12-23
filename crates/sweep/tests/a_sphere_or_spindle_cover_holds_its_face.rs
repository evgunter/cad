//! **A sphere's or a spindle sheet's face cover holds its face**, on every
//! shape the periodic chart window reads (`topo::cover`'s
//! `bounded_chart_window`): a cover that misses a point of its face is a
//! wrong answer no reader can see. Each row samples a face's own points,
//! placed by the region reading of its boundary arcs
//! ([`topo::curved_face_containment`]), which reads no chart window, and
//! holds every one in the cover, in the body's own pose and in turned
//! ones, on faces of both senses, at `f64` and at `Interval`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use geom::Surface;
use geom::cover::Site;
use geom_core::{Band, Interval, Point2, Point3, Real, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::Revolution;
use topo::{Body, FaceContainment, FaceKey};

use crate::common::cap_rims::face_edges;

/// How far a tight cover's support may stand past the farthest sampled
/// point: the sampling's own coarseness on faces of about unit size.
const COARSE: f64 = 0.03;

/// What a shape's cover is expected to be beside its face.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Fit {
    /// The face is its window's rectangle or zone, and the cover is as
    /// tight as the samples show, along every direction read.
    Tight,
    /// The face is less than its window; the cover is still less than its
    /// carrier's.
    Window,
    /// No window is read, so the cover is the carrier's.
    Carrier,
}

/// One face to sample: a name, the solid of revolution's profile (open on
/// the axis), its turn, and the fit of its sphere or spindle face.
struct Shape {
    name: &'static str,
    profile: Vec<((f64, f64), f64)>,
    turn: Option<f64>,
    fit: Fit,
}

fn shape(
    name: &'static str,
    profile: Vec<((f64, f64), f64)>,
    turn: Option<f64>,
    fit: Fit,
) -> Shape {
    Shape {
        name,
        profile,
        turn,
        fit,
    }
}

/// The bulge of a unit-circle arc from latitude `a` to `b`.
fn bulge(a: f64, b: f64) -> f64 {
    ((b - a) / 4.0).tan()
}

/// The unit ball between latitudes `lo` and `hi`, closed by discs where
/// an end is off its pole.
fn ball(lo: f64, hi: f64) -> Vec<((f64, f64), f64)> {
    let mut out = Vec::new();
    if lo > -FRAC_PI_2 {
        out.push(((0.0, lo.sin()), 0.0));
        out.push(((lo.cos(), lo.sin()), bulge(lo, hi)));
    } else {
        out.push(((0.0, -1.0), bulge(lo, hi)));
    }
    if hi < FRAC_PI_2 {
        out.push(((hi.cos(), hi.sin()), 0.0));
        out.push(((0.0, hi.sin()), 0.0));
    } else {
        out.push(((0.0, 1.0), 0.0));
    }
    out
}

/// A drum whose top is dished by the arc of bulge `b` from `(0.8, 1)` to
/// `(0, 0.2)`: a sphere cap at `−tan(π/8)`, a spindle's otherwise, its
/// face's sense against its chart.
fn dished(b: f64) -> Vec<((f64, f64), f64)> {
    vec![
        ((0.0, -1.0), 0.0),
        ((2.0, -1.0), 0.0),
        ((2.0, 1.0), 0.0),
        ((0.8, 1.0), b),
        ((0.0, 0.2), 0.0),
    ]
}

/// The arc of bulge `b` between the axis points `(0, ∓1)`: a lemon below
/// a semicircle's 1, an apple above it.
fn football(b: f64) -> Vec<((f64, f64), f64)> {
    vec![((0.0, -1.0), b), ((0.0, 1.0), 0.0)]
}

/// A football cut square to its axis at its equator: the cap of its
/// spindle sheet over its lower apex.
fn half_football(b: f64) -> Vec<((f64, f64), f64)> {
    // The arc's equator stands `b` off the axis (its sagitta over a chord
    // of 2), and half its sweep has bulge `tan(atan(b)/2)`.
    vec![
        ((0.0, -1.0), (b.atan() / 2.0).tan()),
        ((b, 0.0), 0.0),
        ((0.0, 0.0), 0.0),
    ]
}

/// Every shape a revolve builds.
fn shapes() -> Vec<Shape> {
    use Fit::{Carrier, Tight};
    let near = FRAC_PI_2 - 1e-2;
    vec![
        shape("a whole ball", ball(-FRAC_PI_2, FRAC_PI_2), None, Tight),
        shape(
            "a north cap on its strut",
            ball(0.4, FRAC_PI_2),
            None,
            Tight,
        ),
        shape(
            "a south cap on its strut",
            ball(-FRAC_PI_2, 0.4),
            None,
            Tight,
        ),
        shape("a zone on its seam", ball(-0.5, 0.7), None, Tight),
        shape("a zone to near its pole", ball(-0.5, near), None, Tight),
        shape("a zone wedge", ball(-0.5, 0.7), Some(1.1), Tight),
        shape("a reflex zone wedge", ball(-0.5, 0.7), Some(4.4), Tight),
        shape("a one-pole wedge", ball(0.4, FRAC_PI_2), Some(1.1), Tight),
        shape(
            "a reflex one-pole wedge",
            ball(-FRAC_PI_2, 0.2),
            Some(4.0),
            Tight,
        ),
        shape(
            "a wedge to near its pole",
            ball(0.4, near),
            Some(1.1),
            Tight,
        ),
        shape(
            "a wedge near both poles",
            ball(-near, near),
            Some(1.1),
            Tight,
        ),
        shape(
            "a pole-to-pole wedge",
            ball(-FRAC_PI_2, FRAC_PI_2),
            Some(1.1),
            Tight,
        ),
        shape(
            "a reflex pole-to-pole wedge",
            ball(-FRAC_PI_2, FRAC_PI_2),
            Some(5.0),
            Tight,
        ),
        shape("a dished drum", dished(-(PI / 8.0).tan()), None, Tight),
        shape(
            "a dished wedge",
            dished(-(PI / 8.0).tan()),
            Some(1.3),
            Tight,
        ),
        shape("a lemon", football(0.4), None, Tight),
        shape("a lemon wedge", football(0.4), Some(1.1), Fit::Window),
        shape("half a lemon", half_football(0.4), None, Tight),
        shape("an apple", football(1.6), None, Tight),
        shape("an apple wedge", football(1.6), Some(1.1), Carrier),
        shape("half an apple", half_football(1.6), None, Tight),
        shape("a spindle-dished drum", dished(-0.25), None, Tight),
        shape("a deep spindle-dished drum", dished(-0.7), None, Tight),
    ]
}

fn built<T: geom_core::Decide + topo::AtRestPolicy>(shape: &Shape) -> Body<T> {
    let at = T::from_f64;
    let verts = shape
        .profile
        .iter()
        .map(|&((x, y), b)| (Point2::new(at(x), at(y)), at(b)))
        .collect();
    let turn = shape
        .turn
        .map_or(Revolution::Full, |t| Revolution::Partial(at(t)));
    sweep::test_support::try_revolved_about_y_at(verts, turn, Tol::witness())
        .unwrap_or_else(|e| panic!("{}: {e:?}", shape.name))
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `body`'s faces on a sphere, a spindle sheet or a torus.
fn curved<T: Real>(body: &Body<T>) -> Vec<FaceKey> {
    body.faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            matches!(
                body.face_surface(k),
                Ok(Surface::Sphere { .. } | Surface::Spindle { .. } | Surface::Torus { .. })
            )
        })
        .collect()
}

/// A point of the carrier at a chart place drawn over its sheet, one in
/// four beside a pole or apex, where a window's caps are.
fn draw(surface: &Surface<f64>, rng: &mut test_utils::fuzz::Rng) -> Point3<f64> {
    let end = match surface {
        Surface::Sphere { .. } => FRAC_PI_2,
        Surface::Spindle { sheet, .. } => {
            geom::sheet_apex(sheet.major_radius(), sheet.minor_radius()).v
        }
        Surface::Torus { .. } => PI,
        other => panic!("a tube's surface: {:?}", other.kind()),
    };
    let v = match rng.below(8) {
        0 => end - rng.log_uniform(1e-10, 1e-1),
        1 => rng.log_uniform(1e-10, 1e-1) - end,
        _ => rng.range(-end, end),
    };
    surface.eval(rng.range(0.0, TAU), v)
}

/// The points of `surface` where a direction of [`directions`] is
/// normal to it, where its reach along the direction is an extreme.
fn extremes(surface: &Surface<f64>) -> Vec<Point3<f64>> {
    let (Surface::Sphere { frame, .. }
    | Surface::Spindle { frame, .. }
    | Surface::Torus { frame, .. }) = surface
    else {
        panic!("a tube's surface: {:?}", surface.kind())
    };
    let axis = frame.axis();
    directions()
        .into_iter()
        .flat_map(|d| {
            let flat = d - axis * d.dot(axis);
            let u = d.dot(axis.cross(frame.u_ref())).atan2(d.dot(frame.u_ref()));
            [(u, flat.norm()), (u + PI, -flat.norm())]
                .map(|(u, out)| surface.eval(u, d.dot(axis).atan2(out)))
        })
        .collect()
}

/// `face`'s own points: its edges', 17 along each, and of its carrier's
/// [`extremes`] and `n` draws over it those the region reading places in
/// the face or on its boundary.
fn samples(
    body: &Body<f64>,
    face: FaceKey,
    n: usize,
    rng: &mut test_utils::fuzz::Rng,
) -> Vec<Point3<f64>> {
    let surface = body.face_surface(face).unwrap().clone();
    let edges = face_edges(body, face)
        .into_iter()
        .filter_map(|e| body.get_curve_geom(body.get_edge(e)?.curve)?.certified())
        .flat_map(|c| {
            let (t0, t1) = c.params();
            (0..=16).map(move |i| c.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 16.0))
        });
    let drawn = extremes(&surface)
        .into_iter()
        .chain((0..n).map(|_| draw(&surface, rng)))
        .filter(|&p| {
            matches!(
                topo::curved_face_containment(body, face, p, band()),
                Ok(Some(at)) if at != FaceContainment::Out
            )
        });
    edges.chain(drawn).collect()
}

/// The directions a support is read along: the 26 of a cube's faces,
/// edges and corners.
fn directions() -> Vec<Vec3<f64>> {
    let mut out = Vec::new();
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                let d = Vec3::new(f64::from(i), f64::from(j), f64::from(k));
                if d.norm() > 0.0 {
                    out.push(d * (1.0 / d.norm()));
                }
            }
        }
    }
    out
}

/// Every one of `points` lies in `face`'s cover: the cover's distance
/// from it is zero, and its support reaches it along every direction.
/// Each is read at the end a consumer reads it by: a distance from below,
/// a support from above.
fn holds<T: geom_brep::ScalarLanes>(
    what: &str,
    body: &Body<T>,
    face: FaceKey,
    points: &[Point3<f64>],
) {
    let cover = topo::face_cover(body, face, band()).unwrap();
    let lift = |p: Point3<f64>| p.map(T::from_f64);
    // A point of the face is read off its `f64` carrier or its edge's, so
    // it stands a rounding off the face.
    let round = 1e-12;
    for &p in points {
        let near = cover
            .distance_range(&Site::Point(lift(p)))
            .0
            .structure_bracket()
            .unwrap()
            .0;
        assert!(near <= round, "{what}: {p:?} stands {near:e} off the cover");
    }
    for d in directions() {
        let support = cover
            .support(d.map(T::from_f64))
            .structure_bracket()
            .unwrap()
            .1;
        for &p in points {
            let reach = (p - Point3::origin()).dot(d);
            assert!(
                reach <= support + round,
                "{what}: {p:?} reaches {reach} along {d:?}, the cover {support}"
            );
        }
    }
}

/// The greatest a cover's support stands past the farthest of `points`,
/// over [`directions`].
fn excess(body: &Body<f64>, face: FaceKey, points: &[Point3<f64>]) -> f64 {
    let cover = topo::face_cover(body, face, band()).unwrap();
    directions()
        .into_iter()
        .map(|d| {
            let far = points
                .iter()
                .map(|&p| (p - Point3::origin()).dot(d))
                .fold(f64::NEG_INFINITY, f64::max);
            cover.support(d) - far
        })
        .fold(0.0, f64::max)
}

/// How much less than its carrier's cover a face's is: the greatest their
/// supports differ over [`directions`].
fn narrowed(body: &Body<f64>, face: FaceKey) -> f64 {
    let cover = topo::face_cover(body, face, band()).unwrap();
    let whole = body.face_surface(face).unwrap().cover().unwrap();
    directions()
        .into_iter()
        .map(|d| whole.support(d) - cover.support(d))
        .fold(0.0, f64::max)
}

/// The poses a body is read in: its own, and turned ones.
fn poses<T: Real + geom_core::Decide>() -> Vec<(&'static str, Option<RigidMotion<T>>)> {
    let turned = |axis: Vec3<f64>, angle: f64, by: Vec3<f64>| {
        let axis = UnitVec3::new(axis.map(T::from_f64), "cover_rows_pose", band()).unwrap();
        RigidMotion::translation(by.map(T::from_f64))
            .unwrap()
            .compose(RigidMotion::rotation(axis, T::from_f64(angle)).unwrap())
            .unwrap()
    };
    vec![
        ("at home", None),
        (
            "turned",
            Some(turned(
                Vec3::new(0.3, -0.7, 0.5),
                1.234,
                Vec3::new(3.0, -2.0, 1.5),
            )),
        ),
        (
            "turned about its axis",
            Some(turned(Vec3::unit_y(), 3.0, Vec3::new(0.0, 0.0, 0.0))),
        ),
    ]
}

/// **Every shape a revolve builds, at `f64` and at `Interval`, in every
/// pose**, holds its samples; and each reads the window it is stated to:
/// the reflex and the partial wedges, the wedge through both poles, the
/// rim beside a pole, the cap on its strut, the dish (whose sense is
/// against its chart), and a spindle's sheet.
///
/// *Breaks if* a cap of the window is dropped (the wedges through a pole),
/// the caps' rim is read short, a pole held by a winding loop is not
/// reached, or a face against its chart is read as its complement.
#[test]
fn every_revolved_shape_lies_in_its_cover() {
    let mut rng = test_utils::fuzz::start("every_revolved_shape_lies_in_its_cover");
    for shape in shapes() {
        let home = built::<f64>(&shape);
        let boxed = built::<Interval>(&shape);
        let faces = curved(&home);
        assert!(!faces.is_empty(), "{}: no curved face", shape.name);
        for ((pose, at), (_, boxed_at)) in poses::<f64>().into_iter().zip(poses::<Interval>()) {
            let body = at.map_or_else(
                || home.clone(),
                |m| topo::transform_rigid(&home, &m).unwrap(),
            );
            let boxed = boxed_at.map_or_else(
                || boxed.clone(),
                |m| topo::transform_rigid(&boxed, &m).unwrap(),
            );
            for &face in &faces {
                let what = format!("{}, {pose}; {}", shape.name, test_utils::fuzz::replay());
                let points = samples(
                    &body,
                    face,
                    test_utils::fuzz::scaled(200).max(200),
                    &mut rng,
                );
                assert!(points.len() > 25, "{what}: {} samples", points.len());
                holds(&format!("{what}, f64"), &body, face, &points);
                // A box is read at a fraction of the points: its cost is many
                // times a value's.
                let some: Vec<_> = points.iter().step_by(5).copied().collect();
                holds(&format!("{what}, Interval"), &boxed, face, &some);
                let (excess, narrowed) = (excess(&body, face, &points), narrowed(&body, face));
                match shape.fit {
                    Fit::Tight => assert!(
                        excess < COARSE,
                        "{what}: the cover stands {excess} past the face"
                    ),
                    Fit::Window => assert!(narrowed > 1e-3, "{what}: the carrier's cover"),
                    Fit::Carrier => assert!(narrowed < 1e-6, "{what}: narrowed by {narrowed}"),
                }
            }
        }
    }
}

/// Which boolean cuts an operand.
#[derive(Clone, Copy)]
enum Cut {
    Intersect,
    Subtract,
}

/// `operand` cut by `tool`.
fn cut(op: Cut, operand: Body<f64>, tool: Body<f64>) -> Body<f64> {
    let tol = Tol::witness();
    let (a, b) = (
        sweep::test_support::finished("the operand", operand, tol),
        sweep::test_support::finished("the tool", tool, tol),
    );
    match op {
        Cut::Intersect => topo::intersect(&a, &b, tol),
        Cut::Subtract => topo::subtract(&a, &b, tol),
    }
    .expect("the cut builds")
    .body()
    .expect("the cut is a body")
    .body
    .clone()
    .into_body()
}

/// **The faces a boolean leaves**: an outline that turns back on itself
/// (a dome with a coaxial block out of it), a cap whose one rim winds the
/// turn with no strut, a cap past a circle tilted to the poles, holding
/// its pole and holding none, and faces holding a ring, on a sphere and
/// on a torus. Each holds its samples, and those the window reads are
/// narrower than their carrier. A tilted rim whose cap keeps the ball's
/// seam as a strut to its pole reads no window: its loop winds nothing,
/// and its area is not enclosed over the rim's image.
///
/// *Breaks if* the ringed face's window is read off its ring, or a
/// tilted rim's latitudes are read off its ends alone.
#[test]
fn every_cut_face_lies_in_its_cover() {
    let tol = Tol::witness();
    let ball_of = |lo, hi| built::<f64>(&shape("", ball(lo, hi), None, Fit::Tight));
    let brick = |x, y, z| sweep::test_support::brick::<f64>(x, y, z, tol);
    let sector = built::<f64>(&shape(
        "",
        vec![
            ((0.0, 0.8), 0.0),
            ((1.5, 0.8), 0.0),
            ((1.5, 1.5), 0.0),
            ((0.0, 1.5), 0.0),
        ],
        Some(1.0),
        Fit::Tight,
    ));
    let tilted = topo::transform_rigid(
        &brick((-3.0, 3.0), (0.3, 3.0), (-3.0, 3.0)),
        &RigidMotion::rotation(
            UnitVec3::new(Vec3::unit_x(), "cover_rows_tilt", band()).unwrap(),
            0.4,
        )
        .unwrap(),
    )
    .unwrap();
    let whole = || ball_of(-FRAC_PI_2, FRAC_PI_2);
    let cases = [
        (
            "a dome less a sector",
            cut(Cut::Subtract, ball_of(0.3, FRAC_PI_2), sector),
            true,
        ),
        (
            "a ball cut square to its poles",
            cut(
                Cut::Intersect,
                whole(),
                brick((-3.0, 3.0), (0.3, 3.0), (-3.0, 3.0)),
            ),
            true,
        ),
        (
            "a ball cut tilted to its poles, a pole kept",
            cut(Cut::Intersect, whole(), tilted.clone()),
            false,
        ),
        (
            "a ball cut tilted to its poles, the rest",
            cut(Cut::Subtract, whole(), tilted),
            false,
        ),
        (
            "a ball cut beside its poles",
            cut(
                Cut::Intersect,
                whole(),
                brick((0.3, 3.0), (-3.0, 3.0), (-3.0, 3.0)),
            ),
            false,
        ),
        (
            "an elbow with a pin's hole in it",
            cut(
                Cut::Subtract,
                built::<f64>(&shape(
                    "",
                    vec![((2.0, 0.0), 1.0), ((4.0, 0.0), 1.0)],
                    Some(1.5),
                    Fit::Tight,
                )),
                brick((2.0, 5.0), (0.3, 0.5), (1.4, 1.8)),
            ),
            true,
        ),
        (
            "a cap with a pin's hole in it",
            cut(
                Cut::Subtract,
                ball_of(0.0, FRAC_PI_2),
                brick((0.2, 0.4), (-3.0, 3.0), (0.1, 0.3)),
            ),
            true,
        ),
    ];
    let mut rng = test_utils::fuzz::start("every_cut_face_lies_in_its_cover");
    for (name, home, windowed) in cases {
        for (pose, at) in poses::<f64>() {
            let body = at.map_or_else(
                || home.clone(),
                |m| topo::transform_rigid(&home, &m).unwrap(),
            );
            let faces = curved(&body);
            assert!(!faces.is_empty(), "{name}: no curved face");
            let mut narrow = 0.0_f64;
            for face in faces {
                let what = format!("{name}, {pose}, {face:?}; {}", test_utils::fuzz::replay());
                let points = samples(
                    &body,
                    face,
                    test_utils::fuzz::scaled(200).max(200),
                    &mut rng,
                );
                assert!(points.len() > 20, "{what}: {} samples", points.len());
                holds(&what, &body, face, &points);
                narrow = narrow.max(narrowed(&body, face));
            }
            assert_eq!(
                narrow > 1e-3,
                windowed,
                "{name}, {pose}: narrowed by {narrow}"
            );
        }
    }
}

/// **A wedge through a pole is held at every azimuth near the pole, and
/// only there.** Its stored rows may sit `ε` off its edges, so an edge
/// through the pole may pass it by `ε` on the side away from the wedge:
/// every point of the sphere that near the axis lies in the cover. The
/// cover reaches past the axis by its caps' radius, `√(π·ε)` and `2ε`, and
/// no farther.
///
/// *Breaks if* the window's caps are dropped, are hulled in at one pole
/// alone, or stand wider than the slack asks.
#[test]
fn a_wedge_reaches_past_its_axis_by_its_caps_alone() {
    let wedge = built::<f64>(&shape(
        "",
        ball(-FRAC_PI_2, FRAC_PI_2),
        Some(FRAC_PI_4),
        Fit::Tight,
    ));
    let [face] = curved(&wedge)[..] else {
        panic!("a wedge has one sphere face")
    };
    let mid = {
        let mut rng = test_utils::fuzz::pinned("a_wedge_reaches_past_its_axis", 7);
        let points = samples(&wedge, face, 400, &mut rng);
        let sum = points
            .iter()
            .fold(Vec3::new(0.0, 0.0, 0.0), |s, &p| s + (p - Point3::origin()));
        let flat = Vec3::new(sum.x, 0.0, sum.z);
        flat * (1.0 / flat.norm())
    };
    let cover = topo::face_cover(&wedge, face, band()).unwrap();
    let eps = Tol::witness().eps();
    for pole in [1.0, -1.0] {
        for i in 0..12 {
            let (u, rho) = (TAU * f64::from(i) / 12.0, eps);
            let p = Point3::new(
                rho * u.cos(),
                pole * (1.0 - rho * rho).sqrt(),
                rho * u.sin(),
            );
            let off = cover.distance_range(&Site::Point(p)).0;
            assert!(
                off <= 1e-15,
                "{p:?}, by the pole, stands {off:e} off the cover"
            );
        }
    }
    let past = cover.support(-mid);
    let cap = (PI * eps).sqrt() + 2.0 * eps;
    assert!(
        (cap * 0.99..=cap * 1.01 + 1e-11).contains(&past),
        "the wedge's cover reaches {past} past its axis, its caps' radius {cap}"
    );
}

// ======================= REVIEW PROBES (not the author's) =======================

fn try_cut(op: Cut, operand: &Body<f64>, tool: &Body<f64>) -> Option<Body<f64>> {
    let (a, b) = (operand.clone(), tool.clone());
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || cut(op, a, b))).ok()
}

/// Holds with a rounding scaled to the body, returns (misses, narrowed).
fn probe_holds(what: &str, body: &Body<f64>, face: FaceKey, points: &[Point3<f64>], round: f64) -> usize {
    let Ok(cover) = topo::face_cover(body, face, band()) else {
        println!("NOCOVER {what}");
        return 0;
    };
    let mut miss = 0;
    for &p in points {
        let near = cover.distance_range(&Site::Point(p)).0;
        if !(near <= round) {
            miss += 1;
            if miss <= 3 {
                println!("MISS {what}: {p:?} stands {near:e} off the cover");
            }
        }
    }
    for d in directions() {
        let support = cover.support(d);
        for &p in points {
            let reach = (p - Point3::origin()).dot(d);
            if !(reach <= support + round) {
                miss += 1;
                if miss <= 6 {
                    println!("MISS-SUPPORT {what}: {p:?} reaches {reach} along {d:?}, cover {support}");
                }
            }
        }
    }
    miss
}

fn probe_body(name: &str, home: &Body<f64>, rng: &mut test_utils::fuzz::Rng, n: usize, round: f64) -> (usize, usize, usize) {
    let (mut misses, mut faces_n, mut windowed) = (0, 0, 0);
    for (pose, at) in poses::<f64>() {
        let body = at.map_or_else(|| home.clone(), |m| topo::transform_rigid(home, &m).unwrap());
        for face in curved(&body) {
            let what = format!("{name}, {pose}, {face:?}");
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut r2 = test_utils::fuzz::pinned("probe", 11);
                let points = samples(&body, face, n, &mut r2);
                let m = probe_holds(&what, &body, face, &points, round);
                (m, points.len(), narrowed(&body, face))
            }));
            let _ = &rng;
            match got {
                Ok((m, len, nar)) => {
                    misses += m;
                    faces_n += 1;
                    if nar > 1e-3 { windowed += 1; }
                    println!("  face {what}: {len} samples, {m} misses, narrowed {nar:.4}");
                }
                Err(_) => println!("  PANIC reading {what}"),
            }
        }
    }
    (misses, faces_n, windowed)
}

#[test]
fn review_probe_named_cuts() {
    let tol = Tol::witness();
    let ball_of = |lo, hi| built::<f64>(&shape("", ball(lo, hi), None, Fit::Tight));
    let brick = |x, y, z| sweep::test_support::brick::<f64>(x, y, z, tol);
    let big = (-3.0, 3.0);
    let tools: Vec<(&str, Body<f64>)> = vec![
        ("corner on axis above 0.3", brick((0.0, 3.0), (0.3, 3.0), (0.0, 3.0))),
        ("corner on axis below 0.3", brick((0.0, 3.0), (-3.0, 0.3), (0.0, 3.0))),
        ("quarter lune", brick((0.0, 3.0), big, (0.0, 3.0))),
        ("half through axis", brick((0.0, 3.0), big, big)),
        ("corner past axis above 0.3", brick((-0.2, 3.0), (0.3, 3.0), (-0.2, 3.0))),
        ("corner short of axis above 0.3", brick((0.1, 3.0), (0.3, 3.0), (0.1, 3.0))),
        ("corner short of axis", brick((0.1, 3.0), big, (0.1, 3.0))),
        ("corner past axis", brick((-0.2, 3.0), big, (-0.2, 3.0))),
        ("pin off axis through", brick((0.2, 0.4), big, (0.1, 0.3))),
        ("pin round both poles", brick((-0.2, 0.2), big, (-0.2, 0.2))),
        ("pin round north pole", brick((-0.2, 0.2), (0.0, 3.0), (-0.2, 0.2))),
        ("pin edge on axis", brick((0.0, 0.3), big, (0.0, 0.3))),
        ("pin face on axis", brick((0.0, 0.3), big, (-0.2, 0.3))),
        ("slab on axis", brick((0.0, 0.3), big, big)),
        ("slab round axis", brick((-0.2, 0.3), big, big)),
        ("slab off axis", brick((0.2, 0.5), big, big)),
        ("lid slab", brick(big, (0.2, 0.5), big)),
        ("near pole lid", brick(big, (0.999, 3.0), big)),
        ("near pole corner", brick((0.0, 3.0), (0.9999, 3.0), (0.0, 3.0))),
    ];
    let operands: Vec<(&str, Body<f64>)> = vec![
        ("ball", ball_of(-FRAC_PI_2, FRAC_PI_2)),
        ("zone", ball_of(-0.5, 0.7)),
        ("dome", ball_of(0.1, FRAC_PI_2)),
        ("lemon", built::<f64>(&shape("", football(0.4), None, Fit::Tight))),
        ("apple", built::<f64>(&shape("", football(1.6), None, Fit::Tight))),
        ("ball wedge", built::<f64>(&shape("", ball(-FRAC_PI_2, FRAC_PI_2), Some(4.0), Fit::Tight))),
    ];
    let mut rng = test_utils::fuzz::pinned("review_probe_named_cuts", 3);
    let (mut total, mut built_n, mut failed) = (0, 0, 0);
    for (on, operand) in &operands {
        for (tn, tool) in &tools {
            for (opn, op) in [("∩", Cut::Intersect), ("−", Cut::Subtract)] {
                let name = format!("{on} {opn} {tn}");
                match try_cut(op, operand, tool) {
                    None => { failed += 1; println!("NOBUILD {name}"); }
                    Some(body) => {
                        built_n += 1;
                        let (m, f, w) = probe_body(&name, &body, &mut rng, 300, 1e-11);
                        println!("CASE {name}: faces {f}, windowed {w}, misses {m}");
                        total += m;
                    }
                }
            }
        }
    }
    println!("SUMMARY built {built_n}, failed {failed}, misses {total}");
    assert_eq!(total, 0);
}

#[test]
fn review_probe_random_cuts() {
    let tol = Tol::witness();
    let seed: u64 = std::env::var("PROBE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let cases: usize = std::env::var("PROBE_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let mut rng = test_utils::fuzz::pinned("review_probe_random_cuts", seed);
    let (mut total, mut built_n, mut failed) = (0, 0, 0);
    for case in 0..cases {
        let lat = |rng: &mut test_utils::fuzz::Rng, lo: bool| match rng.below(3) {
            0 => if lo { -FRAC_PI_2 } else { FRAC_PI_2 },
            _ => if lo { rng.range(-1.4, -0.1) } else { rng.range(0.1, 1.4) },
        };
        let (lo, hi) = (lat(&mut rng, true), lat(&mut rng, false));
        let turn = if rng.below(3) == 0 { Some(rng.range(0.5, 5.5)) } else { None };
        let profile = match rng.below(5) {
            0 => football(0.4),
            1 => football(1.6),
            _ => ball(lo, hi),
        };
        let operand = match std::panic::catch_unwind(|| built::<f64>(&shape("", profile, turn, Fit::Tight))) {
            Ok(b) => b,
            Err(_) => { failed += 1; continue; }
        };
        let mut body = operand;
        let cuts = 1 + rng.below(2);
        let mut name = format!("case {case} seed {seed}: lat ({lo:.3},{hi:.3}) turn {turn:?}");
        let mut ok = true;
        for _ in 0..cuts {
            let mut side = |rng: &mut test_utils::fuzz::Rng| {
                let a = match rng.below(4) { 0 => 0.0, 1 => -3.0, _ => rng.range(-1.1, 1.1) };
                let b = match rng.below(3) { 0 => 3.0, 1 => 0.0, _ => rng.range(-1.1, 1.1) };
                if (a - b).abs() < 0.05 { (a.min(b) - 0.3, a.max(b) + 0.3) } else { (a.min(b), a.max(b)) }
            };
            let (x, y, z) = (side(&mut rng), side(&mut rng), side(&mut rng));
            let mut tool = sweep::test_support::brick::<f64>(x, y, z, tol);
            let tilt = rng.below(3) == 0;
            if tilt {
                let axis = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                if let Ok(axis) = UnitVec3::new(axis, "probe_tilt", band()) {
                    tool = topo::transform_rigid(&tool, &RigidMotion::rotation(axis, rng.range(0.0, 3.0)).unwrap()).unwrap();
                }
            }
            let op = if rng.below(2) == 0 { Cut::Intersect } else { Cut::Subtract };
            name += &format!(" | {} x{x:?} y{y:?} z{z:?} tilt {tilt}", if matches!(op, Cut::Intersect) { "∩" } else { "−" });
            match try_cut(op, &body, &tool) {
                Some(b) => body = b,
                None => { ok = false; break; }
            }
        }
        if !ok { failed += 1; println!("NOBUILD {name}"); continue; }
        if curved(&body).is_empty() { continue; }
        built_n += 1;
        let (m, f, w) = probe_body(&name, &body, &mut rng, 250, 1e-11);
        println!("CASE {name}: faces {f}, windowed {w}, misses {m}");
        total += m;
    }
    println!("SUMMARY seed {seed}: built {built_n}, failed {failed}, misses {total}");
    assert_eq!(total, 0);
}

#[test]
fn review_probe_scaled_radii() {
    let mut total = 0;
    for &s in &[1e-6, 1e-5, 1e-4, 1e-2, 1e2, 1e4, 1e6] {
        for base in shapes() {
            let profile: Vec<_> = base.profile.iter().map(|&((x, y), b)| ((x * s, y * s), b)).collect();
            let sh = shape(base.name, profile, base.turn, base.fit);
            let body = match std::panic::catch_unwind(|| built::<f64>(&sh)) {
                Ok(b) => b,
                Err(_) => { println!("NOBUILD scale {s:e} {}", base.name); continue; }
            };
            let mut rng = test_utils::fuzz::pinned("review_probe_scaled", 5);
            let name = format!("scale {s:e} {}", base.name);
            let (m, f, w) = probe_body(&name, &body, &mut rng, 200, 1e-11 * s.max(1.0) + 1e-12);
            println!("CASE {name}: faces {f}, windowed {w}, misses {m}");
            total += m;
        }
    }
    assert_eq!(total, 0);
}

/// Random cuts by revolved sectors about the operand's own axis, whose
/// traces on the sphere are rims and meridians: reflex outlines, rings,
/// complements, poles at vertices.
#[test]
fn review_probe_latlon_cuts() {
    let seed: u64 = std::env::var("PROBE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let cases: usize = std::env::var("PROBE_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let mut rng = test_utils::fuzz::pinned("review_probe_latlon_cuts", seed);
    let (mut total, mut built_n, mut failed, mut win) = (0, 0, 0, 0);
    for case in 0..cases {
        let profile = match rng.below(8) {
            0 => football(0.4),
            1 => football(1.6),
            2 => ball(-0.5, 0.7),
            3 => ball(0.1, FRAC_PI_2),
            _ => ball(-FRAC_PI_2, FRAC_PI_2),
        };
        let turn = if rng.below(4) == 0 { Some(rng.range(0.5, 5.5)) } else { None };
        let Ok(mut body) = std::panic::catch_unwind(|| built::<f64>(&shape("", profile, turn, Fit::Tight))) else {
            failed += 1;
            continue;
        };
        let mut name = format!("case {case} seed {seed}: turn {turn:?}");
        let mut ok = true;
        for _ in 0..(1 + rng.below(3)) {
            let x0 = match rng.below(3) { 0 => 0.0, _ => rng.range(0.05, 0.9) };
            let x1 = if rng.below(3) == 0 { rng.range(x0 + 0.05, 1.0) } else { 2.5 };
            let (ya, yb) = (rng.range(-1.2, 1.2), rng.range(-1.2, 1.2));
            let (y0, y1) = match rng.below(4) {
                0 => (-2.0, ya),
                1 => (ya, 2.0),
                _ if (ya - yb).abs() > 0.05 => (ya.min(yb), ya.max(yb)),
                _ => (ya - 0.2, ya + 0.2),
            };
            let t = if rng.below(4) == 0 { None } else { Some(rng.range(0.3, 5.8)) };
            let about = rng.range(0.0, TAU);
            let prof = vec![((x0, y0), 0.0), ((x1, y0), 0.0), ((x1, y1), 0.0), ((x0, y1), 0.0)];
            let Ok(tool) = std::panic::catch_unwind(|| built::<f64>(&shape("", prof, t, Fit::Tight))) else {
                ok = false;
                break;
            };
            let tool = topo::transform_rigid(
                &tool,
                &RigidMotion::rotation(UnitVec3::new(Vec3::unit_y(), "probe_about", band()).unwrap(), about).unwrap(),
            )
            .unwrap();
            let op = if rng.below(2) == 0 { Cut::Intersect } else { Cut::Subtract };
            name += &format!(
                " | {} x({x0:.3},{x1:.3}) y({y0:.3},{y1:.3}) turn {t:?} about {about:.3}",
                if matches!(op, Cut::Intersect) { "∩" } else { "−" }
            );
            match try_cut(op, &body, &tool) {
                Some(b) => body = b,
                None => { ok = false; break; }
            }
        }
        if !ok { failed += 1; println!("NOBUILD {name}"); continue; }
        if curved(&body).is_empty() { continue; }
        built_n += 1;
        let (m, f, w) = probe_body(&name, &body, &mut rng, 250, 1e-11);
        println!("CASE {name}: faces {f}, windowed {w}, misses {m}");
        total += m;
        win += w;
    }
    println!("SUMMARY seed {seed}: built {built_n}, failed {failed}, windowed {win}, misses {total}");
    assert_eq!(total, 0);
}

/// Every revolved shape, turned inside out (`Body::revert`): the same
/// faces, their senses flipped and their loops reversed.
#[test]
fn review_probe_reverted() {
    let mut total = 0;
    let mut win = 0;
    for base in shapes() {
        let home = built::<f64>(&base);
        let Ok(body) = home.revert() else {
            println!("NOREVERT {}", base.name);
            continue;
        };
        let mut rng = test_utils::fuzz::pinned("review_probe_reverted", 5);
        let name = format!("reverted {}", base.name);
        let (m, f, w) = probe_body(&name, &body, &mut rng, 200, 1e-11);
        let (_, _, w0) = probe_body(&format!("plain {}", base.name), &home, &mut rng, 30, 1e-11);
        println!("CASE {name}: faces {f}, windowed {w} (plain {w0}), misses {m}");
        total += m;
        win += w;
    }
    println!("SUMMARY reverted windowed {win} misses {total}");
    assert_eq!(total, 0);
}
