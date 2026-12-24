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
use topo::{Body, FaceContainment, FaceKey, FinishedBody as _};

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
    // A point of the face is read off its `f64` carrier, so it stands a
    // rounding off the face; or off its edge's, which may stand off the
    // face's carrier by what the edge certifies.
    let whole = body.face_surface(face).unwrap().cover().unwrap();
    let off = |cover: &geom::cover::Cover<T>, p| {
        let near = cover.distance_range(&Site::Point(lift(p))).0;
        near.structure_ends().unwrap().lo()
    };
    let round = 1e-12 + points.iter().map(|&p| off(&whole, p)).fold(0.0, f64::max);
    assert!(
        round <= 1e-12 + band().zero(),
        "{what}: samples {round:e} off"
    );
    for &p in points {
        let near = off(&cover, p);
        assert!(near <= round, "{what}: {p:?} stands {near:e} off the cover");
    }
    for d in directions() {
        let support = cover
            .support(d.map(T::from_f64))
            .structure_ends()
            .unwrap()
            .hi();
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
        let axis = UnitVec3::new(
            axis.map(T::from_f64),
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap();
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
/// its pole and holding none, and faces holding a ring, on a sphere and on a
/// torus. Each holds its samples and is narrower than its carrier.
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
            UnitVec3::new(
                Vec3::unit_x(),
                geom_core::test_support::StandIn::Reading,
                band(),
            )
            .unwrap(),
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
        ),
        (
            "a ball cut square to its poles",
            cut(
                Cut::Intersect,
                whole(),
                brick((-3.0, 3.0), (0.3, 3.0), (-3.0, 3.0)),
            ),
        ),
        (
            "a ball cut tilted to its poles, a pole kept",
            cut(Cut::Intersect, whole(), tilted.clone()),
        ),
        (
            "a ball cut tilted to its poles, the rest",
            cut(Cut::Subtract, whole(), tilted),
        ),
        (
            "a ball cut beside its poles",
            cut(
                Cut::Intersect,
                whole(),
                brick((0.3, 3.0), (-3.0, 3.0), (-3.0, 3.0)),
            ),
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
        ),
        (
            "a cap with a pin's hole in it",
            cut(
                Cut::Subtract,
                ball_of(0.0, FRAC_PI_2),
                brick((0.2, 0.4), (-3.0, 3.0), (0.1, 0.3)),
            ),
        ),
    ];
    let mut rng = test_utils::fuzz::start("every_cut_face_lies_in_its_cover");
    for (name, home) in cases {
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
            assert!(narrow > 1e-3, "{name}, {pose}: narrowed by {narrow}");
        }
    }
}

/// **A torus face bounded by a spiric edge**, a ring cut beside its axis,
/// lies in its cover and is narrower than its carrier.
///
/// *Breaks if* a spiric image's side is read off its chord, or the whole
/// tube is read for it.
#[test]
fn a_ring_cut_beside_its_axis_lies_in_its_cover() {
    let ring = vec![((2.8, 0.0), 1.0), ((3.2, 0.0), 1.0)];
    let body = cut(
        Cut::Intersect,
        built::<f64>(&shape("", ring, None, Fit::Tight)),
        sweep::test_support::brick::<f64>((0.4, 1.7), (-1.0, 1.0), (1.7, 3.4), Tol::witness()),
    );
    let mut rng = test_utils::fuzz::start("a_ring_cut_beside_its_axis_lies_in_its_cover");
    let faces = curved(&body);
    assert!(!faces.is_empty(), "no curved face");
    for face in faces {
        let what = format!("{face:?}; {}", test_utils::fuzz::replay());
        let count = test_utils::fuzz::scaled(200).max(200);
        let points = samples(&body, face, count, &mut rng);
        assert!(points.len() > 20, "{what}: {} samples", points.len());
        holds(&what, &body, face, &points);
        let narrow = narrowed(&body, face);
        assert!(narrow > 1.0, "{what}: narrowed by {narrow}");
    }
}

/// **The ball about the origin poled on `y`, less what lies past the
/// planes `(tilt, turn, off)`** (`keep` false) or only that. Each plane
/// stands `off` from the centre, square to the direction `tilt` from the
/// north pole and `turn` round it; the ball's seam is at the turn
/// `−π/2`. The boolean's refusal where a cut does not build.
fn planed<T>(planes: &[((f64, f64, f64), bool)]) -> Result<Body<T>, topo::BooleanError>
where
    T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy + geom_brep::ScalarLanes,
{
    let tol = Tol::witness();
    let spun = |axis: Vec3<T>, angle: f64| {
        let axis = UnitVec3::new(axis, geom_core::test_support::StandIn::Reading, band()).unwrap();
        RigidMotion::rotation(axis, T::from_f64(angle)).unwrap()
    };
    let mut body = sweep::test_support::ball_poled_y::<T>(T::one(), Vec3::zero(), tol);
    for &((tilt, turn, off), keep) in planes {
        let block = sweep::test_support::brick::<T>((-3.0, 3.0), (off, 3.0), (-3.0, 3.0), tol);
        let at = spun(Vec3::unit_y(), turn)
            .compose(spun(Vec3::unit_x(), tilt))
            .unwrap();
        let (ball, block) = (
            sweep::test_support::finished("the ball", body, tol),
            sweep::test_support::finished(
                "the block",
                topo::transform_rigid(&block, &at).unwrap(),
                tol,
            ),
        );
        let cut = if keep {
            topo::intersect(&ball, &block, tol)
        } else {
            topo::subtract(&ball, &block, tol)
        }?;
        body = cut.body().expect("a cut ball").body.clone().into_body();
    }
    Ok(body)
}

/// **A ball cut by a plane at any tilt to its poles lies in its cover**,
/// each side of the cut, with a pole inside the circle, outside it, and
/// close beside it, and so does a ball cut twice, at `f64` in every pose and
/// at `Interval`. Its loop is a circle tilted to the chart, alone or run
/// with the ball's seam as a strut to a pole. Toward each pole of its chart
/// the cover stops where the face does.
///
/// *Breaks if* a tilted circle's side is read off its chord, or its
/// latitudes are read off its ends.
#[test]
fn a_ball_cut_at_any_tilt_lies_in_its_cover() {
    let eps = Tol::witness().eps();
    let near = 1e4 * eps.max(1e-9);
    // The planes, and whether the ball is cut at `Interval` too: once cut,
    // it is cut again there at no band as fine as 1e-12.
    let mut cases = Vec::new();
    for tilt in [0.4, 1.2, FRAC_PI_2, 2.5] {
        for (turn, off, boxed) in [(0.0, 0.3, true), (1.0, -0.5, false), (3.0, 0.9, false)] {
            cases.push((vec![(tilt, turn, off)], boxed));
        }
    }
    // As near a pole as a cut's circle keeps a certified chart image.
    for (past, boxed) in [(near, true), (-near, false)] {
        cases.push((vec![(0.7, 1.0, 0.7_f64.cos() + past)], boxed));
    }
    cases.push((vec![(1.2, 1.0, 0.5), (2.0, 3.0, 0.4)], eps > 1e-11));
    cases.push((vec![(0.4, 0.5, 0.2), (0.9, 2.5, 0.3)], false));
    let mut rng = test_utils::fuzz::start("a_ball_cut_at_any_tilt_lies_in_its_cover");
    let mut narrower = 0;
    for (planes, at_interval) in cases {
        for keep in [true, false] {
            let cuts: Vec<_> = planes.iter().map(|&plane| (plane, keep)).collect();
            let name = format!("the ball cut at {planes:?}, kept past {keep}");
            let home = planed::<f64>(&cuts).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            let boxed = at_interval
                .then(|| planed::<Interval>(&cuts).unwrap_or_else(|e| panic!("{name}: {e:?}")));
            for (pose, at) in poses::<f64>() {
                let body = at.map_or_else(
                    || home.clone(),
                    |m| topo::transform_rigid(&home, &m).unwrap(),
                );
                for face in curved(&body) {
                    let what = format!("{name}, {pose}, {face:?}; {}", test_utils::fuzz::replay());
                    let count = test_utils::fuzz::scaled(200).max(200);
                    let points = samples(&body, face, count, &mut rng);
                    assert!(points.len() > 16, "{what}: {} samples", points.len());
                    holds(&what, &body, face, &points);
                    if let (None, Some(boxed)) = (at, &boxed) {
                        let some: Vec<_> = points.iter().step_by(5).copied().collect();
                        holds(&format!("{what}, Interval"), boxed, face, &some);
                    }
                    let Ok(Surface::Sphere { frame, .. }) = body.face_surface(face) else {
                        panic!("{what}: a ball's face")
                    };
                    let cover = topo::face_cover(&body, face, band()).unwrap();
                    let whole = body.face_surface(face).unwrap().cover().unwrap();
                    for pole in [frame.axis(), -frame.axis()] {
                        let far = points
                            .iter()
                            .map(|&p| (p - Point3::origin()).dot(pole))
                            .fold(f64::NEG_INFINITY, f64::max);
                        let (support, carrier) = (cover.support(pole), whole.support(pole));
                        assert!(
                            support - far < 2.0 * COARSE,
                            "{what}: reaches {far} toward {pole:?}, its cover {support}"
                        );
                        narrower += usize::from(carrier - support > 0.1);
                    }
                }
            }
        }
    }
    assert!(narrower > 60, "{narrower} faces stop short of a pole");
}

/// **A thin face reads its window too**: the slab between two parallel
/// planes across a ball, tilted to its poles, and the crescent between two
/// planes that turn by a little, down to a thousandth of the radius. Each
/// lies in its cover, which is narrower than the ball.
///
/// *Breaks if* the reading of a loop's side gives up on an area this small
/// beside its length.
#[test]
fn a_thin_face_of_a_ball_reads_its_window() {
    let mut rng = test_utils::fuzz::start("a_thin_face_of_a_ball_reads_its_window");
    let (tilt, turn, off) = (1.1, 0.5, 0.3);
    for thin in [1e-2, 1e-3] {
        for (name, past) in [
            ("slab", (tilt, turn, off + thin)),
            ("crescent", (tilt + thin, turn, off + 0.1 * thin)),
        ] {
            let what = format!("a {name} {thin} thin; {}", test_utils::fuzz::replay());
            let body = planed::<f64>(&[((tilt, turn, off), true), (past, false)])
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let faces = curved(&body);
            assert!(!faces.is_empty(), "{what}: no curved face");
            for face in faces {
                let points = samples(&body, face, 50, &mut rng);
                holds(&what, &body, face, &points);
                let narrow = narrowed(&body, face);
                assert!(narrow > 0.1, "{what}: narrowed by {narrow}");
            }
        }
    }
}

/// The unit direction off the `y` axis that `face`, a wedge about it,
/// stands along.
fn across(wedge: &Body<f64>, face: FaceKey) -> Vec3<f64> {
    let mut rng = test_utils::fuzz::pinned("a_wedge_reaches_past_its_axis", 7);
    let sum = samples(wedge, face, 400, &mut rng)
        .iter()
        .fold(Vec3::zero(), |s, &p| s + (p - Point3::origin()));
    let flat = Vec3::new(sum.x, 0.0, sum.z);
    flat * (1.0 / flat.norm())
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
    let mid = across(&wedge, face);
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
