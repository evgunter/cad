//! **A profile that holds arcs extrudes along any vector that leaves its
//! sketch plane.** An arc's wall is the cylinder over an ellipse, ruled
//! along the vector as it is written, and is stored circular only where a
//! circular cylinder holds the wall and its rims to within half of ε.
//!
//! What a leaned body is held to here shares no code with the build: its
//! volume is the region's area times the distance between the end planes,
//! its walls' area is what each arc sweeps, integrated point by point, and
//! a wall's points are the arc's own plus `t` times the vector.
//!
//! A profile of lines alone is `a_profile_of_lines_extrudes_along_any_lean`'s,
//! and STEP and the mesh of such a body are
//! `step-import`'s `a_leaning_round_body_crosses_the_wire`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::common::cap_rims::description;
use geom::Surface;
use geom_brep::EdgeDescription;
use geom_core::Arc2;
use geom_core::sym::with_session;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Decide, Dual, Interval, ParamSymbol, Point2, Point3, Real, RigidMotion, Sym, SymBudget, Tol,
    UnitVec3, Vec3,
};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeError, ExtrudeSide, Extruded, Extrusion, extrude};
use topo::test_support::volume_at;
use topo::{AtRestPolicy, ContactMark, ContactRecords};

/// Rounding on a measure of a few units.
const ROUNDING: f64 = 2e-12;

fn tol() -> Tol {
    Tol::witness()
}

/// A loop as `(x, y, bulge)` per vertex, the bulge of the segment that
/// leaves it.
pub(crate) type Bulges = &'static [(f64, f64, f64)];

/// `tan(π/8)`, a quarter turn's bulge.
const QUARTER: f64 = core::f64::consts::SQRT_2 - 1.0;

/// Two lines closed by two half turns, every joint smooth.
pub(crate) const OBROUND: Bulges = &[
    (-1.0, -0.5, 0.0),
    (1.0, -0.5, 1.0),
    (1.0, 0.5, 0.0),
    (-1.0, 0.5, 1.0),
];

/// A rounded rectangle whose corners have radii 1 and 0.05 by turns, so a
/// slight lean puts its two sorts of wall on the two sides of the choice of
/// form.
pub(crate) const ROUNDED: Bulges = &[
    (-1.0, -2.0, 0.0),
    (1.95, -2.0, QUARTER),
    (2.0, -1.95, 0.0),
    (2.0, 1.0, QUARTER),
    (1.0, 2.0, 0.0),
    (-1.95, 2.0, QUARTER),
    (-2.0, 1.95, 0.0),
    (-2.0, -1.0, QUARTER),
];

/// A bore through the rounded rectangle, as two arcs of one circle.
pub(crate) const BORE: Bulges = &[(0.6, 0.1, 1.0), (-0.6, 0.1, 1.0)];

/// A plate with a side drawn in: its arc's material is outside the circle.
pub(crate) const CONCAVE: Bulges = &[
    (0.0, 0.0, 0.0),
    (3.0, 0.0, 0.0),
    (3.0, 2.0, 0.0),
    (0.0, 2.0, -0.4),
];

/// An arc of far more than a half turn on its chord.
const WIDE: Bulges = &[(-0.5, 0.0, 2.5), (0.5, 0.3, 0.0)];

/// A disc with two flats: two arcs of one circle that share no vertex.
const FLATTED: Bulges = &[
    (0.8, -0.6, FLAT),
    (0.8, 0.6, 0.0),
    (-0.8, 0.6, FLAT),
    (-0.8, -0.6, 0.0),
];

/// `tan(asin(0.6)/2)`: the bulge of the unit circle's arc over a chord of
/// `1.2`.
const FLAT: f64 = 1.0 / 3.0;

const SHAPES: [(&str, &[Bulges]); 5] = [
    ("obround", &[OBROUND]),
    ("bored rounded rectangle", &[ROUNDED, BORE]),
    ("drawn-in plate", &[CONCAVE]),
    ("wide arc", &[WIDE]),
    ("flatted disc", &[FLATTED]),
];

/// One segment of a loop, for the oracle: its ends, and for an arc its
/// centre, radius, start angle and signed turn.
struct Seg {
    ends: [(f64, f64); 2],
    arc: Option<((f64, f64), f64, f64, f64)>,
}

impl Seg {
    /// The sketch point at `s` in `[0, 1]`, and its derivative.
    fn at(&self, s: f64) -> [f64; 4] {
        let [(x0, y0), (x1, y1)] = self.ends;
        match self.arc {
            None => [x0 + s * (x1 - x0), y0 + s * (y1 - y0), x1 - x0, y1 - y0],
            Some(((x, y), r, from, turn)) => {
                let (sin, cos) = (from + s * turn).sin_cos();
                [x + r * cos, y + r * sin, -r * turn * sin, r * turn * cos]
            }
        }
    }
}

fn segs(lp: &[(f64, f64, f64)]) -> Vec<Seg> {
    let n = lp.len();
    (0..n)
        .map(|i| {
            let ((x0, y0, bulge), (x1, y1, _)) = (lp[i], lp[(i + 1) % n]);
            let turn = 4.0 * bulge.atan();
            let arc = (bulge != 0.0).then(|| {
                // The centre stands off the chord's middle by `h` chords
                // along its left normal.
                let h = 0.5 / (turn / 2.0).tan();
                let (cx, cy) = (
                    f64::midpoint(x0, x1) - h * (y1 - y0),
                    f64::midpoint(y0, y1) + h * (x1 - x0),
                );
                let from = (y0 - cy).atan2(x0 - cx);
                ((cx, cy), (x0 - cx).hypot(y0 - cy), from, turn)
            });
            Seg {
                ends: [(x0, y0), (x1, y1)],
                arc,
            }
        })
        .collect()
}

/// `f` over `[0, 1]`, by Gauss–Legendre on four nodes in each of 1024 parts:
/// a wall leaned far turns its swept width through a corner as narrow as
/// the sine of the vector's angle to the plane.
fn integral(f: impl Fn(f64) -> f64) -> f64 {
    let nodes = [
        (0.339_981_043_584_856_3, 0.652_145_154_862_546_1),
        (0.861_136_311_594_052_6, 0.347_854_845_137_453_85),
    ];
    let parts = 1024;
    let half = 0.5 / f64::from(parts);
    (0..parts)
        .map(|i| {
            let mid = (2.0 * f64::from(i) + 1.0) * half;
            nodes
                .iter()
                .map(|&(x, w)| w * (f(mid - x * half) + f(mid + x * half)))
                .sum::<f64>()
                * half
        })
        .sum()
}

/// The region's area, by Green's theorem over its loops, the first the
/// outer.
fn area(loops: &[Bulges]) -> f64 {
    let of = |lp: Bulges| {
        segs(lp)
            .iter()
            .map(|s| {
                integral(|t| {
                    let [x, y, dx, dy] = s.at(t);
                    0.5 * (x * dy - y * dx)
                })
            })
            .sum::<f64>()
            .abs()
    };
    of(loops[0]) - loops[1..].iter().map(|lp| of(lp)).sum::<f64>()
}

/// The walls' area along `v` in sketch coordinates: `∫ |c′ × v|`.
fn walls_area(loops: &[Bulges], v: [f64; 3]) -> f64 {
    loops
        .iter()
        .flat_map(|lp| segs(lp))
        .map(|s| {
            integral(|t| {
                let [_, _, dx, dy] = s.at(t);
                (dy * v[2]).hypot(dx * v[2]).hypot(dx * v[1] - dy * v[0])
            })
        })
        .sum()
}

pub(crate) fn profile<T: geom::StoresFoot>(
    plane: SketchPlane<T>,
    loops: &[Bulges],
) -> ValidatedProfile<T> {
    let loops: Vec<ProfileLoop<T>> = loops
        .iter()
        .map(|lp| {
            let at = |&(x, y, b): &(f64, f64, f64)| {
                (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b))
            };
            bulge_loop(lp.iter().map(at).collect())
        })
        .collect();
    Profile::new(plane, loops).validate(tol()).unwrap()
}

fn along<T: Decide + AtRestPolicy>(
    loops: &[Bulges],
    v: Vec3<T>,
) -> Result<Extruded<T>, ExtrudeError> {
    extrude(
        &profile(SketchPlane::xy(), loops),
        Extrusion::Vector(v),
        tol(),
    )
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

/// Which form every arc's wall of `built` took: `(circular, elliptic)`.
fn forms<T: AtRestPolicy>(built: &Extruded<T>) -> (usize, usize) {
    let mut forms = (0, 0);
    for wall in built.walls.iter().flatten() {
        match built.body.face_surface(wall.face).unwrap() {
            Surface::Cylinder { .. } => forms.0 += 1,
            Surface::EllipticCylinder { .. } => forms.1 += 1,
            Surface::Plane { .. } => {}
            other => panic!("a wall is a plane or a cylinder, got {other:?}"),
        }
    }
    forms
}

/// The square of a point's offset from the wall's axis over the section's
/// own, one where the point is on the wall; and the wall's least radius.
fn on_wall(wall: &Surface<f64>, p: Point3<f64>) -> (f64, f64) {
    let (a, b) = match wall {
        Surface::Cylinder { radius, .. } => (radius.get(), radius.get()),
        Surface::EllipticCylinder { section, .. } => (section.semi_u(), section.semi_v()),
        other => panic!("an arc's wall is a cylinder, got {other:?}"),
    };
    let f = wall.frame().unwrap();
    let q = p - f.origin();
    let form = (q.dot(f.u_ref()) / a).powi(2) + (q.dot(f.v_ref()) / b).powi(2);
    (form, a.min(b))
}

/// **What every leaned body is held to**: its volume and its area by the
/// closed forms, every arc's wall through the arc's points moved along the
/// vector, every smooth joint of the profile smooth along its strut, and no
/// face near another (the census).
fn holds(
    what: &str,
    built: &Extruded<f64>,
    loops: &[Bulges],
    frame: RigidMotion<f64>,
    v: [f64; 3],
) {
    let eps = tol().eps();
    let got = volume_at(what, &built.body, tol(), eps);
    let base = area(loops);
    let want = base * v[2].abs();
    assert!(
        (got.volume - want).abs() <= ROUNDING + got.volume_pad,
        "{what}: volume {} against {want}",
        got.volume
    );
    // A circular stand-in's radius is within a quarter of ε of the wall's.
    let want = 2.0 * base + walls_area(loops, v);
    let slack = ROUNDING * want + 10.0 * eps * want + got.area_pad;
    assert!(
        (got.surface_area - want).abs() <= slack,
        "{what}: area {} against {want}",
        got.surface_area
    );
    assert_eq!(built.reversed, v[2] < 0.0, "{what}: the side");

    let faces = built.canonical_side_faces();
    let swept = frame.transform_vec(Vec3::new(v[0], v[1], v[2]));
    // The validated loops may start and run elsewhere, so each arc finds
    // its own wall: some wall of its loop holds all its points.
    for (lp, faces) in loops.iter().zip(&faces) {
        for s in segs(lp).iter().filter(|s| s.arc.is_some()) {
            let off = |f: &topo::FaceKey| {
                let wall = built.body.face_surface(*f).unwrap();
                if matches!(wall, Surface::Plane { .. }) {
                    return f64::INFINITY;
                }
                (0..=12)
                    .map(|i| {
                        let t = f64::from(i) / 12.0;
                        let [x, y, ..] = s.at(t);
                        let foot = frame.transform_point(Point3::new(x, y, 0.0));
                        let (form, least) = on_wall(wall, foot + swept * (1.7 * t - 0.3));
                        // At most how far the point is off the wall.
                        (form.sqrt() - 1.0).abs() * least
                    })
                    .fold(0.0, f64::max)
            };
            let least = faces.iter().map(off).fold(f64::INFINITY, f64::min);
            assert!(
                least <= 0.25 * eps + 1e-13,
                "{what}: an arc swept along the vector is {least:e} off its wall"
            );
        }
    }
    topo::validate_pseudomanifold(&built.body, &ContactRecords::default(), tol())
        .unwrap_or_else(|e| panic!("{what}: the census: {e:?}"));
}

/// `loops` along `v` on `plane`, held to [`holds`], its arcs' walls all
/// elliptic where the vector leans and all circular where it does not.
fn a_leaned_body_holds(name: &str, loops: &[Bulges], plane: SketchPlane<f64>, v: [f64; 3]) {
    let frame = plane.frame();
    let what = format!("{name} along {v:?}");
    let world = frame.transform_vec(Vec3::new(v[0], v[1], v[2]));
    let built = extrude(&profile(plane, loops), Extrusion::Vector(world), tol())
        .unwrap_or_else(|e| panic!("{what}: {e}"));
    holds(&what, &built, loops, frame, v);
    let (round, elliptic) = forms(&built);
    let leans = v[0] != 0.0 || v[1] != 0.0;
    assert_eq!(
        (round > 0, elliptic > 0),
        (!leans, leans),
        "{what}: {round} circular walls and {elliptic} elliptic"
    );
}

/// **A leaned body holds its base times its height**, and the rest of
/// [`holds`].
#[test]
fn a_leaned_obround_holds_its_closed_forms() {
    a_leaned_body_holds("obround", &[OBROUND], SketchPlane::xy(), [0.7, -0.4, 1.5]);
}

/// [`a_leaned_obround_holds_its_closed_forms`] of every shape, above `xy`
/// and below a turned plane, from upright to a lean of nearly 90°.
#[test]
fn every_leaned_body_holds_its_closed_forms() {
    for (name, loops) in SHAPES {
        for [a, b, rise] in [
            [0.0, 0.0, 1.5],
            [0.7, -0.4, 1.5],
            [0.0, 0.5, 1.0],
            [-3.0, 2.0, 0.65],
            [6.0, 2.0, 0.3],
        ] {
            a_leaned_body_holds(name, loops, SketchPlane::xy(), [a, b, rise]);
            a_leaned_body_holds(name, loops, turned(), [a, b, -rise]);
        }
    }
}

/// The struts between a line's wall and an arc's of `built`, by whether
/// tier 3 marks each a smooth joint: its stored description says only that
/// it is a row of both walls.
fn line_arc_struts(built: &Extruded<f64>) -> (usize, usize) {
    let marks = topo::contact_marks(&built.body, tol()).unwrap();
    let mut struts = (0, 0);
    for walls in &built.walls {
        let n = walls.len();
        let plane = |i: usize| {
            matches!(
                built.body.face_surface(walls[i].face).unwrap(),
                Surface::Plane { .. }
            )
        };
        for (i, wall) in walls.iter().enumerate() {
            if plane(i) == plane((i + n - 1) % n) {
                continue;
            }
            match marks.get(wall.strut) {
                Some(ContactMark::Tangent) => struts.0 += 1,
                _ => struts.1 += 1,
            }
        }
    }
    struts
}

/// **No lean refuses for being slight, and a smooth joint stays smooth at
/// every one.** The lean runs through both bands that a slight one meets:
/// the wall's form, read off how far the arc rises along it, and whether
/// the difference of the section's semi-axes tells it from round, which is
/// the lean's square. Three leans in each decade, on two axes and between,
/// on both sides of the plane.
///
/// Mutants: the form read off the semi-axes alone, which leaves a circular
/// wall whose rims are tilted by a thousand times ε and refuses; the form
/// read at ε rather than at half of it; the rim's chart image refusing
/// where whether it is level is in band.
#[test]
fn a_slight_lean_builds_and_keeps_its_smooth_joints() {
    let eps = tol().eps();
    let (from, to) = (0.01 * eps, 3.0 * (2.0 * eps * tol().k()).sqrt());
    let steps = (3.0 * (to / from).log10()).ceil();
    let mut leans = vec![
        0.5 * eps,
        eps,
        2.0 * eps,
        10.0 * eps,
        20.0 * eps,
        eps.sqrt(),
    ];
    let mut l = from;
    while l < to {
        leans.push(l);
        l *= (to / from).powf(1.0 / steps);
    }
    let mut mixed = 0;
    for (name, loops, smooth) in [
        ("obround", &[OBROUND][..], 4),
        ("bored rounded rectangle", &[ROUNDED, BORE][..], 8),
    ] {
        for (i, &l) in leans.iter().enumerate() {
            let toward = [(1.0, 0.0), (0.0, 1.0), (0.6, 0.8)][i % 3];
            let v = [
                l * toward.0,
                l * toward.1,
                if i % 2 == 0 { 1.0 } else { -1.0 },
            ];
            let what = format!("{name} along {v:?}");
            let built =
                along(loops, Vec3::new(v[0], v[1], v[2])).unwrap_or_else(|e| panic!("{what}: {e}"));
            holds(&what, &built, loops, RigidMotion::identity(), v);
            assert_eq!(
                line_arc_struts(&built),
                (smooth, 0),
                "{what}: smooth joints"
            );
            let (round, elliptic) = forms(&built);
            mixed += usize::from(round > 0 && elliptic > 0);
        }
    }
    assert!(
        mixed > 0,
        "some lean puts one profile's walls on both sides of the form"
    );
}

/// **Two arcs of one circle sweep one surface**, whether they meet or not:
/// one form at every lean, and the same axis line, semi-axes and section
/// direction to rounding.
#[test]
fn two_arcs_of_one_circle_sweep_one_wall() {
    let eps = tol().eps();
    for l in [
        0.0,
        0.2 * eps,
        0.45 * eps,
        0.55 * eps,
        3.0 * eps,
        1e-3,
        0.8,
        6.0,
    ] {
        let built = along(&[FLATTED], Vec3::new(0.6 * l, 0.8 * l, 1.0)).unwrap();
        let walls: Vec<&Surface<f64>> = built.walls[0]
            .iter()
            .map(|w| built.body.face_surface(w.face).unwrap())
            .filter(|s| !matches!(s, Surface::Plane { .. }))
            .collect();
        let [one, other] = walls[..] else {
            panic!("the disc has two arcs left, not {}", walls.len())
        };
        assert_eq!(one.kind(), other.kind(), "at {l}: one form");
        // The wall's points are the other's: read at the angles of one.
        for i in 0..24 {
            let p = one.eval(f64::from(i) * PI / 12.0, 0.3 * f64::from(i));
            let (form, least) = on_wall(other, p);
            assert!(
                (form.sqrt() - 1.0).abs() * least <= 1e-15 * 40.0,
                "at {l}: a point of one wall is off the other"
            );
        }
    }
}

/// **A leaned circle is one wall with one seam**, the strut from its one
/// vertex, wherever on the section that stands.
#[test]
fn a_leaned_circle_is_one_wall_with_a_seam() {
    let eps = tol().eps();
    // One segment each, their vertices at different phases, so that no
    // lean stands both, or either, at an end of its section's axes.
    let disc = |r: f64, phase: f64| {
        RawLoop::new([(
            Point2::new(0.2 + r * phase.cos(), 0.1 + r * phase.sin()),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.2, 0.1),
                radius: r,
                sweep: 2.0 * PI,
            }),
        )])
    };
    let ring = Profile::new(SketchPlane::xy(), vec![disc(1.0, 0.0), disc(0.4, 2.2)])
        .validate(tol())
        .unwrap();
    let base = PI * (1.0 - 0.16);
    for l in [0.0, 0.3 * eps, 2.0 * eps, 5.0 * eps, 1e-4, 0.5, 30.0] {
        for (c, s) in [(1.0, 0.0), (0.0, 1.0), (-0.6, 0.8)] {
            for rise in [1.25, -1.25] {
                let what = format!("a ring leaned {l} toward ({c}, {s}), rise {rise}");
                let v = Vec3::new(l * c, l * s, rise);
                let built = extrude(&ring, Extrusion::Vector(v), tol())
                    .unwrap_or_else(|e| panic!("{what}: {e}"));
                let got = volume_at(&what, &built.body, tol(), eps);
                assert!(
                    (got.volume - base * 1.25).abs() <= ROUNDING + got.volume_pad,
                    "{what}: volume {}",
                    got.volume
                );
                for walls in &built.walls {
                    assert_eq!(walls.len(), 1, "{what}: one wall a circle");
                    let strut = description(&built.body, walls[0].strut);
                    let wall = built.body.get_face(walls[0].face).unwrap().surface;
                    assert!(
                        matches!(&strut, EdgeDescription::Chart(c) if c.surface == wall),
                        "{what}: the seam is its wall's: {strut:?}"
                    );
                }
            }
        }
    }
}

/// **A vector shallow enough to flatten an arc's wall refuses typed**, on
/// either side of the plane, named by the canonical segment: at the wall
/// where its section is no thicker than the band, and at the rim where the
/// section is thicker and its fold over the cap is not. A steeper vector
/// builds.
#[test]
fn a_vector_that_flattens_an_arcs_wall_refuses_by_name() {
    // The section's shorter semi-axis is the radius by the sine of the
    // vector's angle to the plane.
    let (eps, k) = (tol().eps(), tol().k());
    let radius = 1.0;
    for side in [1.0, -1.0] {
        let steep = |thick: f64| Vec3::new(0.6, 0.8, side * thick / radius);
        let err = along(&[FLATTED], steep(0.5 * k * eps)).expect_err("too low to sweep");
        assert!(
            matches!(err, ExtrudeError::ExtrusionEscalated { .. }),
            "{err:?}"
        );
        // High enough to leave the plane, and the small corners' walls flat.
        let err = along(&[ROUNDED], steep(4.0 * k * eps)).expect_err("a flattened wall");
        let ExtrudeError::WallFlattened {
            loop_index: 0,
            segment_index,
            ..
        } = err
        else {
            panic!("side {side}: {err:?}")
        };
        let vp = profile::<f64>(SketchPlane::xy(), &[ROUNDED]);
        let profile::SegmentKind::Arc { arc, .. } = vp.loops()[0].segments()[segment_index].kind
        else {
            panic!("segment {segment_index} is an arc")
        };
        assert!(
            (arc.radius - 0.05).abs() < 1e-12,
            "the small corner: {}",
            arc.radius
        );
        let text = err_text(&along(&[ROUNDED], steep(4.0 * k * eps)).unwrap_err());
        assert!(text.contains("keeps a positive thickness"), "{text}");
        assert!(text.contains("extrude more steeply"), "{text}");

        let err = along(&[OBROUND], steep(40.0 * k * eps)).expect_err("a rim folded on its cap");
        let text = err_text(&err);
        assert!(text.contains("extrude more steeply"), "{text}");
        assert!(text.contains("arc's radius larger"), "{text}");
        let ExtrudeError::SliverRim {
            loop_index: 0,
            segment_index,
            ..
        } = err
        else {
            panic!("side {side}: {err:?}")
        };
        let vp = profile::<f64>(SketchPlane::xy(), &[OBROUND]);
        let kind = &vp.loops()[0].segments()[segment_index].kind;
        assert!(matches!(kind, profile::SegmentKind::Arc { .. }), "{kind:?}");
        assert!(along(&[OBROUND], steep(0.05)).is_ok(), "a steeper vector");
    }
}

fn err_text(err: &ExtrudeError) -> String {
    err.render(geom_brep::recourse::Reading::Build)
}

/// **A vector along the normal is the depth it writes**: every wall's
/// carrier and every rim's bit for bit, on the sketch's own axes. An arc's
/// wall is turned by the lean, and a zero lean turns nothing.
#[test]
fn an_upright_vector_keeps_the_depths_walls_bit_for_bit() {
    for (name, loops) in SHAPES {
        for (side, rise) in [(ExtrudeSide::Along, 1.3), (ExtrudeSide::Against, -1.3)] {
            let vp = profile::<f64>(SketchPlane::xy(), loops);
            let read = |e: Extrusion<f64>| {
                let built = extrude(&vp, e, tol()).unwrap();
                let walls: Vec<String> = built
                    .walls
                    .iter()
                    .flatten()
                    .map(|w| format!("{:?}", built.body.face_surface(w.face).unwrap()))
                    .filter(|s| !s.starts_with("Plane"))
                    .collect();
                walls
            };
            let depth = read(Extrusion::straight(1.3, side));
            let vector = read(Extrusion::Vector(Vec3::new(0.0, 0.0, rise)));
            assert!(!depth.is_empty());
            assert_eq!(depth, vector, "{name}, {side:?}");
        }
    }
}

/// What a leaned build derives of its first loop's walls, coordinate by
/// coordinate: each axis, a point of it at a stated height, the section's
/// quadratic form in world axes, and each strut's far end. None names the
/// section's principal directions, which turn freely on a round one.
fn wall_reads<T: Decide + AtRestPolicy>(built: &Extruded<T>) -> Vec<T> {
    let mut out = Vec::new();
    for wall in &built.walls[0] {
        let surface = built.body.face_surface(wall.face).unwrap();
        let strut = built
            .body
            .get_curve_geom(built.body.get_edge(wall.strut).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap();
        let far = strut.carrier().eval(strut.params().1);
        out.extend([far.x, far.y, far.z]);
        let (a, b) = match surface {
            Surface::Cylinder { radius, .. } => (radius.get(), radius.get()),
            Surface::EllipticCylinder { section, .. } => (section.semi_u(), section.semi_v()),
            _ => continue,
        };
        let f = surface.frame().unwrap();
        let (n, o) = (f.axis(), f.origin());
        out.extend([n.x, n.y, n.z, o.x, o.y, o.z]);
        let (u, v) = (f.u_ref() * a, f.v_ref() * b);
        for e in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
            for g in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
                out.push(u.dot(e) * u.dot(g) + v.dot(e) * v.dot(g));
            }
        }
    }
    out
}

/// **A leaned build's tangents are the build's own derivative**, a lean
/// seeded at zero included, where the wall is circular at the value and
/// elliptic on either side of it.
#[test]
fn a_leaned_arcs_tangents_match_its_differences() {
    /// The difference's half-step.
    const H: f64 = 1e-6;
    let at = |v: [f64; 3]| wall_reads(&along(&[OBROUND], Vec3::new(v[0], v[1], v[2])).unwrap());
    for v in [[0.0, 0.0, 1.2], [0.7, -0.4, 1.2], [-3.0, 2.0, -0.65]] {
        for slot in 0..3 {
            let d = |i: usize| Dual::new(v[i], if i == slot { 1.0 } else { 0.0 });
            let built = along(&[OBROUND], Vec3::new(d(0), d(1), d(2))).unwrap();
            let step = |by: f64| {
                let mut moved = v;
                moved[slot] += by;
                at(moved)
            };
            let (lo, hi) = (step(-H), step(H));
            for (i, x) in wall_reads(&built).into_iter().enumerate() {
                let slope = (hi[i] - lo[i]) / (2.0 * H);
                assert!(
                    (x.deriv - slope).abs() <= 1e-7 * (1.0 + slope.abs()),
                    "{v:?} along {slot}, read {i}: {} against {slope}",
                    x.deriv
                );
            }
        }
    }
}

fn vector<T: Real>([x, y, z]: [T; 3]) -> Vec3<T> {
    Vec3::new(x, y, z)
}

/// The walls of an obround along `v`, as [`wall_reads`], each enclosing
/// `at`'s to `slack`.
fn held_by_the_build<T: Decide + AtRestPolicy>(
    what: &str,
    v: Vec3<T>,
    at: &[f64],
    ends: impl Fn(T) -> (f64, f64),
) {
    let built = along(&[OBROUND], v).unwrap_or_else(|e| panic!("{what}: {e}"));
    for (i, (x, read)) in at.iter().zip(wall_reads(&built)).enumerate() {
        let (lo, hi) = ends(read);
        assert!(
            lo - 1e-13 <= *x && *x <= hi + 1e-13 && hi - lo <= 1e-6,
            "{what}: read {i}: {x} in [{lo}, {hi}]"
        );
    }
}

/// **A leaned arc builds at a point, over a box and at a symbol of one**,
/// and each number of its walls holds the `f64` build's. A box is on every
/// component, and no wider than a strut is shown on its wall
/// (`work/boxwidth/a-leaned-arcs-wall-over-a-boxed-lean-is-not-shown-to-hold-its-strut.md`).
/// The symbols, which cost far the most, are asked at one lean of each form.
#[test]
fn a_leaned_arc_builds_at_the_enclosure_scalars() {
    let eps = tol().eps();
    for ([a, b, rise], half) in [
        ([0.0, 0.0, 1.2], 1e-3 * eps),
        ([0.3 * eps, 0.0, 1.2], 1e-3 * eps),
        // A slight lean's direction is as uncertain as the box is wide
        // beside it, so this one is read at a point alone.
        ([4.0 * eps, 3.0 * eps, 1.2], 0.0),
        ([1e-3, 0.0, 1.0], 1e-5 * eps),
        ([0.7, -0.4, 1.2], 1e-3 * eps),
        ([-3.0, 2.0, -0.65], 1e-3 * eps),
    ] {
        let what = format!("({a}, {b}, {rise})");
        let at = wall_reads(&along(&[OBROUND], Vec3::new(a, b, rise)).unwrap());
        let iv = Interval::from_f64;
        let ends = |x: Interval| (x.lo(), x.hi());
        held_by_the_build(
            &format!("{what} at a point"),
            vector([a, b, rise].map(iv)),
            &at,
            ends,
        );
        let boxed = [a, b, rise].map(|c| Interval::from_bounds(c - half, c + half));
        held_by_the_build(&format!("{what} over a box"), vector(boxed), &at, ends);
        if ![0.3 * eps, 1e-3].contains(&a) {
            continue;
        }
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        with_session(budget, || {
            let mut id = 0xa5c0;
            let symbols = boxed.map(|c| {
                id += 1;
                Sym::param(ParamSymbol::new(id), c)
            });
            let ends = |x: Sym<Interval>| (x.value().lo(), x.value().hi());
            held_by_the_build(&format!("{what} at symbols"), vector(symbols), &at, ends);
        });
    }
}

/// **A plate combines with a leaned pin through its elliptic walls** at the
/// closed forms: what they share is the pin's section by the plate's
/// height, wherever the pin's lean stands it. A plate clear of the walls
/// adds.
#[test]
fn a_boolean_across_a_leaned_pin_holds_its_closed_forms() {
    let pin = along(&[OBROUND], Vec3::new(0.5, 0.2, 2.0)).unwrap().body;
    let plate = |z: (f64, f64)| {
        topo::test_support::finished(
            "the plate",
            sweep::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), z, tol()),
            tol(),
        )
    };
    let section = 2.0 + PI / 4.0;
    let (across, clear) = (plate((0.5, 1.0)), plate((2.5, 3.0)));
    for (what, made, volume) in [
        (
            "union",
            topo::union(&across, &pin, tol()),
            18.0 + 1.5 * section,
        ),
        (
            "cut",
            topo::subtract(&across, &pin, tol()),
            18.0 - 0.5 * section,
        ),
        ("meet", topo::intersect(&across, &pin, tol()), 0.5 * section),
        (
            "clear",
            topo::union(&clear, &pin, tol()),
            18.0 + 2.0 * section,
        ),
    ] {
        let topo::BooleanResult::Body(made) = made.unwrap_or_else(|e| panic!("{what}: {e}")) else {
            panic!("{what}: nothing");
        };
        let got = topo::test_support::pinned_volume(what, &made.body, tol());
        assert!(
            (got.volume - volume).abs() <= got.volume_pad + 1e-10,
            "{what}: {} against {volume}",
            got.volume
        );
    }
}

/// Scratch: the slight lean, outside the slow set's list.
#[test]
fn zz_the_slight_lean() {
    a_slight_lean_builds_and_keeps_its_smooth_joints();
}
