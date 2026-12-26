//! **A plane face is its plane inside the feet of its boundary, and the
//! strip that joins the two** (`[geom-brep.face-anchored.strip]`). A face
//! whose stored edges stand off its record reads one real: the plane's part,
//! its height times the projected area, and the strip's
//! `∮ h·(x − c)·(n × dx)`, wherever its anchor stands, wherever the
//! record's origin does, and however many vertices its edges carry.
//!
//! The records are a leaning square, and faces bounded by every carrier the
//! closed form reads (lines, a circle's arc, an ellipse's, splines of degree
//! 1 to 5, a whole circle for a hole), every edge off the plane by up to a
//! micrometre and every vertex off its edges, at home and turned 1.3 rad
//! about `(1, 2, 3)` and moved 600 m, with the record's origin at the face
//! and 10 km and 200 km off along the plane; and a square with a shallow
//! arc of a kilometre's radius for an edge. The references are 50-digit
//! quadratures of the definition over the stored records
//! (`scripts/oracles/plane_face_mpmath.py`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::TAU;
use geom::{Curve3, NurbsCurve3};
use geom_brep::props::{
    FaceContribution, LoopEdge, planar_face, planar_face_about, state_vertex_points,
};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real, Vec3};

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// Where a face stands: at home, or turned and moved.
#[derive(Clone, Copy)]
struct Pose {
    placed: bool,
}

impl Pose {
    fn dir(self, v: Vec3<f64>) -> Vec3<f64> {
        if self.placed {
            let n = v3(1.0, 2.0, 3.0);
            turn(v, n / n.norm(), 1.3)
        } else {
            v
        }
    }

    fn at(self, x: f64, y: f64, z: f64) -> Point3<f64> {
        let far = if self.placed { 600.0 } else { 0.0 };
        p3(far, 0.0, 0.0) + self.dir(v3(x, y, z))
    }
}

type Loops = Vec<Vec<LoopEdge<f64>>>;

/// A record: its name, origin, normal, loops, and the point its flux is
/// read about.
struct Face {
    name: String,
    origin: Point3<f64>,
    normal: Vec3<f64>,
    loops: Loops,
    about: Point3<f64>,
    /// What its `f64` reading may miss by, over its area: a rounding of the
    /// largest length its carriers are evaluated at.
    rounding: f64,
    /// How wide its interval reading may be, over its area: about twice the
    /// wider of its flux and its area as measured.
    width: f64,
}

impl Face {
    fn read(&self) -> FaceContribution<f64> {
        planar_face_about(self.origin, self.normal, &self.loops, self.about).unwrap()
    }

    fn interval(&self) -> FaceContribution<Interval> {
        let i = Interval::from_f64;
        let loops: Vec<Vec<LoopEdge<Interval>>> = self
            .loops
            .iter()
            .map(|l| {
                l.iter()
                    .map(geom_core::scalar_map::Reads::read_brackets)
                    .collect()
            })
            .collect();
        planar_face_about(
            self.origin.map(i),
            self.normal.map(i),
            &loops,
            self.about.map(i),
        )
        .unwrap()
    }
}

fn line(a: Point3<f64>, b: Point3<f64>, tags: (u32, u32)) -> LoopEdge<f64> {
    let d = b - a;
    edge(
        Curve3::line(a, geom::stated_direction(d / d.norm())),
        0.0,
        d.norm(),
        tags.0,
        tags.1,
    )
}

fn spline(points: Vec<Point3<f64>>, degree: usize) -> Curve3<f64> {
    let n = points.len();
    // One inner knot where there is a point more than one span takes.
    let mut knots = vec![0.0; degree + 1];
    knots.extend((degree + 1..n).map(|_| 0.4));
    knots.extend(vec![1.0; degree + 1]);
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(knots, degree).unwrap(),
            points,
            vec![1.0; n],
        )
        .unwrap(),
    ))
}

/// The unit square with `z = lean·x`, its second edge cut at its middle
/// where `cut` says.
fn leaning_square(lean: f64, cut: bool, pose: Pose) -> Loops {
    let p = |x: f64, y: f64| pose.at(x, y, lean * x);
    let mut points = vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
    let mut edges: Vec<LoopEdge<f64>> = (0..4u32)
        .map(|i| {
            let j = (i + 1) % 4;
            line(points[i as usize], points[j as usize], (i, j))
        })
        .collect();
    if cut {
        let whole = edges.remove(1);
        let half = 0.5 * whole.t1;
        points.push(whole.carrier.eval(half));
        edges.insert(1, edge(whole.carrier.clone(), 0.0, half, 1, 4));
        edges.insert(2, edge(whole.carrier, half, 2.0 * half, 4, 2));
    }
    vec![state_vertex_points(edges, points).unwrap()]
}

/// A face bounded by a line, a circle's arc walked backwards, a line, an
/// ellipse's arc and a cubic spline, a whole circle for its hole: every
/// carrier leans or stands off `z = 0` by up to a micrometre, and every
/// vertex stands off its edges.
fn mixed(pose: Pose) -> Loops {
    let z = v3(0.0, 0.0, 1.0);
    let lean = |v: Vec3<f64>| pose.dir(v / v.norm());
    let size = geom_core::Size::fixture;
    // Centred at (2, 0.5), from (2, 1.5) back to (2, −0.5) by its right.
    let arc = {
        let n = z + v3(4e-7, -7e-7, 0.0);
        let u = v3(1.0, 0.0, 0.0) - n * (n.x / n.norm_squared());
        Curve3::circle(pose.at(2.0, 0.5, 3e-7), lean(n), size(1.0), lean(u))
    };
    // Centred at (0.5, 1.5), half-width 0.5 and half-height 0.25, its top.
    let bump = {
        let n = z + v3(-5e-7, 2e-7, 0.0);
        let u = v3(1.0, 0.0, 0.0) - n * (n.x / n.norm_squared());
        Curve3::ellipse(
            pose.at(0.5, 1.5, -2e-7),
            lean(n),
            size(0.5),
            size(0.25),
            lean(u),
        )
        .unwrap()
    };
    let side = spline(
        vec![
            pose.at(0.0, 1.5, 6e-7),
            pose.at(-0.6, 1.0, -9e-7),
            pose.at(0.3, 0.4, 2e-7),
            pose.at(-0.2, 0.0, 8e-7),
            pose.at(0.0, -0.5, -3e-7),
        ],
        3,
    );
    let vertices = vec![
        pose.at(0.0, -0.5, 1e-7),
        pose.at(2.0, -0.5, 5e-7),
        pose.at(2.0, 1.5, -4e-7),
        pose.at(1.0 + 3e-7, 1.5, 2e-7),
        pose.at(0.0, 1.5 - 2e-7, 0.0),
    ];
    let outer = state_vertex_points(
        vec![
            line(pose.at(1e-7, -0.5, -2e-7), pose.at(2.0, -0.5, 7e-7), (0, 1)),
            edge(arc, -0.25 * TAU, 0.25 * TAU, 1, 2),
            line(pose.at(2.0, 1.5, 0.0), pose.at(1.0, 1.5, 3e-7), (2, 3)),
            edge(bump, 0.0, 0.5 * TAU, 3, 4),
            edge(side, 0.0, 1.0, 4, 0),
        ],
        vertices,
    )
    .unwrap();
    let hole = {
        let n = z + v3(8e-7, 3e-7, 0.0);
        let u = v3(1.0, 0.0, 0.0) - n * (n.x / n.norm_squared());
        let circle = Curve3::circle(pose.at(1.7, 0.4, -5e-7), lean(n), size(0.6), lean(u));
        let at = circle.eval(0.0);
        state_vertex_points(vec![edge(circle, TAU, 0.0, 0, 0)], vec![at]).unwrap()
    };
    vec![outer, hole]
}

/// A face bounded by splines of degree 1, 2, 4 and 5, off `z = 0` by up to
/// a micrometre, the third walked backwards.
fn splined(pose: Pose) -> Loops {
    let run = |points: &[(f64, f64, f64)], degree| {
        spline(
            points
                .iter()
                .map(|&(x, y, z)| pose.at(x, y, z * 1e-6))
                .collect(),
            degree,
        )
    };
    let one = run(&[(0.0, 0.0, 0.3), (0.7, -0.2, -0.8), (2.0, 0.0, 0.5)], 1);
    let two = run(
        &[
            (2.0, 0.0, 0.4),
            (2.5, 0.5, 0.9),
            (1.7, 1.0, -0.6),
            (2.0, 2.0, 0.1),
        ],
        2,
    );
    let four = run(
        &[
            (0.0, 2.0, -0.2),
            (0.4, 2.6, 0.7),
            (0.9, 1.5, -0.9),
            (1.3, 2.2, 0.2),
            (1.6, 2.3, 0.6),
            (2.0, 2.0, -0.5),
        ],
        4,
    );
    let five = run(
        &[
            (0.0, 2.0, 0.8),
            (-0.5, 1.6, -0.1),
            (0.4, 1.2, 0.5),
            (-0.3, 0.8, -0.7),
            (0.2, 0.5, 0.9),
            (-0.1, 0.2, -0.4),
            (0.0, 0.0, 0.2),
        ],
        5,
    );
    vec![
        state_vertex_points(
            vec![
                edge(one, 0.0, 1.0, 0, 1),
                edge(two, 0.0, 1.0, 1, 2),
                edge(four, 1.0, 0.0, 2, 3),
                edge(five, 0.0, 1.0, 3, 0),
            ],
            vec![
                pose.at(0.0, 0.0, 0.0),
                pose.at(2.0, 0.0, 1e-7),
                pose.at(2.0, 2.0, -1e-7),
                pose.at(0.0, 2.0, 2e-7),
            ],
        )
        .unwrap(),
    ]
}

/// A unit square whose bottom edge is an arc of a circle of a kilometre's
/// radius, stored a micrometre high and leaning by `1e-5` about its chord.
fn shallow(pose: Pose) -> Loops {
    let (r, lean) = (1e3_f64, 1e-5_f64);
    let (s, c) = lean.sin_cos();
    let rise = (r * r - 0.25).sqrt();
    let half = (0.5 / r).asin();
    let arc = Curve3::circle(
        pose.at(0.5, rise * c, 1e-6 + rise * s),
        pose.dir(v3(0.0, -s, c)),
        geom_core::Size::fixture(r),
        pose.dir(v3(1.0, 0.0, 0.0)),
    );
    let corner = |x, y| pose.at(x, y, 0.0);
    let points = vec![
        corner(0.0, 0.0),
        corner(1.0, 0.0),
        corner(1.0, 1.0),
        corner(0.0, 1.0),
    ];
    let bottom = -0.25 * TAU;
    let mut edges = vec![edge(arc, bottom - half, bottom + half, 0, 1)];
    edges.extend((1..4u32).map(|i| {
        let j = (i + 1) % 4;
        line(points[i as usize], points[j as usize], (i, j))
    }));
    vec![state_vertex_points(edges, points).unwrap()]
}

fn faces() -> Vec<Face> {
    let mut out = Vec::new();
    for placed in [false, true] {
        let pose = Pose { placed };
        let about = pose.at(3.0, -2.0, 1.0);
        let normal = pose.dir(v3(0.0, 0.0, 1.0));
        for (kind, loops, [home, away]) in [
            (
                "leaning square",
                leaning_square(1e-6, false, pose),
                [2e-15, 6e-14],
            ),
            ("mixed", mixed(pose), [3e-14, 4e-13]),
            ("splined", splined(pose), [2.5e-13, 2e-12]),
        ] {
            for (far, along) in [
                ("at the face", 0.0),
                ("10 km off", 1e4),
                ("200 km off", 2e5),
            ] {
                let place = if placed { "turned, 600 m out" } else { "home" };
                out.push(Face {
                    name: format!("{kind}, {place}, origin {far}"),
                    origin: pose.at(0.0, 0.0, 0.0) + pose.dir(v3(0.6, 0.8, 0.0)) * along,
                    normal,
                    loops: loops.clone(),
                    about,
                    rounding: 2e-15,
                    width: if placed { away } else { home },
                });
            }
        }
        out.push(Face {
            name: format!(
                "shallow, {}",
                if placed { "turned, 600 m out" } else { "home" }
            ),
            origin: pose.at(0.0, 0.0, 0.0),
            normal,
            loops: shallow(pose),
            about,
            rounding: 1e-13,
            width: if placed { 6e-11 } else { 4e-12 },
        });
    }
    out
}

/// The 50-digit flux about each record's `about` and its area, in
/// [`faces`]' order.
const REFERENCES: [[f64; 2]; 20] = [
    // leaning square, home, origin at the face
    [-0.9999985, 1.0],
    // leaning square, home, origin 10 km off
    [-0.9999985, 1.0],
    // leaning square, home, origin 200 km off
    [-0.9999985, 1.0],
    // mixed, home, origin at the face
    [-4.910275315303022, 4.910272512351807],
    // mixed, home, origin 10 km off
    [-4.910275315303022, 4.910272512351807],
    // mixed, home, origin 200 km off
    [-4.910275315303022, 4.910272512351807],
    // splined, home, origin at the face
    [-4.672206472015917, 4.672204444444445],
    // splined, home, origin 10 km off
    [-4.672206472015917, 4.672204444444445],
    // splined, home, origin 200 km off
    [-4.672206472015917, 4.672204444444445],
    // shallow, home
    [-1.000081335172773, 1.0000833333395647],
    // leaning square, turned, 600 m out, origin at the face
    [-0.9999984999999388, 1.000000000000003],
    // leaning square, turned, 600 m out, origin 10 km off
    [-0.999998500000083, 1.000000000000003],
    // leaning square, turned, 600 m out, origin 200 km off
    [-0.9999985000122557, 1.000000000000003],
    // mixed, turned, 600 m out, origin at the face
    [-4.910275315302868, 4.910272512351865],
    // mixed, turned, 600 m out, origin 10 km off
    [-4.910275315303576, 4.910272512351865],
    // mixed, turned, 600 m out, origin 200 km off
    [-4.9102753153633465, 4.910272512351865],
    // splined, turned, 600 m out, origin at the face
    [-4.67220647201588, 4.6722044444443975],
    // splined, turned, 600 m out, origin 10 km off
    [-4.672206472016553, 4.6722044444443975],
    // splined, turned, 600 m out, origin 200 km off
    [-4.672206472073427, 4.6722044444443975],
    // shallow, turned, 600 m out
    [-1.000081335172532, 1.000083333339564],
];

/// **Every record reads its strip**, at `f64` within a rounding of its own
/// size and at the interval scalar enclosed, however far off the record's
/// origin stands. Read with no strip the leaning square's flux misses by
/// `1e-6` of its area, and the others' by as much.
#[test]
fn every_plane_face_reads_its_strip() {
    for (face, [flux, area]) in faces().iter().zip(REFERENCES) {
        let (name, got) = (&face.name, face.read());
        for (what, got, want) in [("flux", got.flux, flux), ("area", got.area, area)] {
            assert!(
                (got - want).abs() <= face.rounding * area,
                "{name}: the {what} reads {got:e} against {want:e}, off by {:e} of the area",
                (got - want).abs() / area
            );
        }
        let got = face.interval();
        for (what, got, want) in [("flux", got.flux, flux), ("area", got.area, area)] {
            let (lo, hi) = (got.lo(), got.hi());
            assert!(
                lo <= want && want <= hi && hi - lo <= face.width * area,
                "{name}: the {what} [{lo:e}, {hi:e}] must hold {want:e}, {:e} of the area wide",
                (hi - lo) / area
            );
        }
    }
}

/// **A vertex added on an edge's carrier moves nothing, and the anchor
/// moves nothing**: the unit square leaning off its record by `z = δ·x`
/// reads `−1.5·δ` about its corner with and without a vertex at an edge's
/// middle, whose mean moves by a tenth of the square. Every term is a
/// short dyadic at `δ = 2⁻²⁰`, so the readings are the exact number bit for
/// bit. Read at the vertices' mean with no strip they were `−0.5·δ` and
/// `−0.6·δ`.
#[test]
fn a_vertex_added_on_a_leaning_squares_edge_moves_nothing() {
    let delta = 2f64.powi(-20);
    let up = v3(0.0, 0.0, 1.0);
    let read = |cut| {
        let p = |x: f64, y: f64| p3(x, y, delta * x);
        let points = vec![
            p(0.0, 0.0),
            p(1.0, 0.0),
            p(1.0, 1.0),
            p(0.0, 1.0),
            p(1.0, 0.5),
        ];
        // The loop's carriers, each exactly along its edge: the leaning
        // ones as splines of degree 1, whose ends are their points.
        let chord = |a: usize, b: usize| {
            edge(
                spline(vec![points[a], points[b]], 1),
                0.0,
                1.0,
                a as u32,
                b as u32,
            )
        };
        let mut edges = vec![chord(0, 1)];
        if cut {
            edges.extend([chord(1, 4), chord(4, 2)]);
        } else {
            edges.push(chord(1, 2));
        }
        edges.extend([chord(2, 3), chord(3, 0)]);
        let loops = [state_vertex_points(edges, points).unwrap()];
        planar_face(p3(0.0, 0.0, 0.0), up, &loops).unwrap()
    };
    for cut in [false, true] {
        let got = read(cut);
        for (what, got, want) in [("flux", got.flux, -1.5 * delta), ("area", got.area, 1.0)] {
            assert!(
                (got - want).abs() <= 2f64.powi(-72),
                "cut {cut}: the {what} reads {got:e} against {want:e}"
            );
        }
    }
}

/// **A cut edge reads as the whole one on every carrier**: each edge of
/// each face of [`faces`] is cut at a point of its own span, on its
/// carrier, and no reading moves by more than a rounding of its size.
#[test]
fn a_vertex_added_on_any_carrier_moves_nothing() {
    for face in faces() {
        let whole = face.read();
        for (i, j) in
            (0..face.loops.len()).flat_map(|i| (0..face.loops[i].len()).map(move |j| (i, j)))
        {
            let mut loops = face.loops.clone();
            let lp = &mut loops[i];
            let tag = lp.len() as u32;
            let mut points: Vec<Point3<f64>> = lp
                .iter()
                .map(|e| (e.start, e.vertex_points().unwrap().0))
                .fold(vec![p3(0.0, 0.0, 0.0); lp.len()], |mut v, (t, p)| {
                    v[t as usize] = p;
                    v
                });
            let e = lp.remove(j);
            let at = e.t0 + 0.3 * (e.t1 - e.t0);
            points.push(e.carrier.eval(at));
            let (from, to) = if e.forward {
                (e.t0, e.t1)
            } else {
                (e.t1, e.t0)
            };
            lp.insert(j, edge(e.carrier.clone(), from, at, e.start, tag));
            lp.insert(j + 1, edge(e.carrier, at, to, tag, e.end));
            let cleared = lp
                .drain(..)
                .map(|e| LoopEdge {
                    vertices: None,
                    ..e
                })
                .collect();
            *lp = state_vertex_points(cleared, points).unwrap();
            let cut = Face {
                loops,
                ..face_like(&face)
            }
            .read();
            for (what, cut, whole) in [
                ("flux", cut.flux, whole.flux),
                ("area", cut.area, whole.area),
            ] {
                assert!(
                    (cut - whole).abs() <= face.rounding * face.read().area,
                    "{}: edge {j} of loop {i} cut moves the {what} from {whole:e} to {cut:e}",
                    face.name
                );
            }
        }
    }
}

fn face_like(face: &Face) -> Face {
    Face {
        name: face.name.clone(),
        loops: Vec::new(),
        ..*face
    }
}

/// **Sliding a boundary point along the normal moves the strip's term
/// alone.** One corner of the unit square on `z = 0` is lifted by
/// `t = 2⁻¹⁰`, its two edges with it. The feet stay, so the area is 1 to
/// the bit; and about the opposite corner the plane's part is zero, so the
/// flux is the strip's, `−∮ h dω`: `h` is `t/2` on average over each of the
/// two edges, each sweeping a `dω` of 1, so `−t`.
#[test]
fn a_boundary_point_slid_along_the_normal_moves_the_strip_alone() {
    let square = |t: f64| {
        let points = vec![
            p3(0.0, 0.0, 0.0),
            p3(1.0, 0.0, 0.0),
            p3(1.0, 1.0, t),
            p3(0.0, 1.0, 0.0),
        ];
        let edges = (0..4usize)
            .map(|i| {
                let j = (i + 1) % 4;
                edge(
                    spline(vec![points[i], points[j]], 1),
                    0.0,
                    1.0,
                    i as u32,
                    j as u32,
                )
            })
            .collect();
        let loops = [state_vertex_points(edges, points).unwrap()];
        planar_face(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), &loops).unwrap()
    };
    let (flat, t) = (square(0.0), 2f64.powi(-10));
    let slid = square(t);
    assert_eq!((flat.flux, flat.area), (0.0, 1.0));
    assert!(
        (slid.area - 1.0).abs() <= f64::EPSILON,
        "area {}",
        slid.area
    );
    assert!(
        (slid.flux + t).abs() <= f64::EPSILON * t,
        "flux {:e} against {:e}",
        slid.flux,
        -t
    );
}

/// **A box whose top rim is stored high reads the solid its surfaces
/// bound**: the unit box's six records, its top rim and so its sides'
/// upper vertices stored `δ` over the plane `z = 1`. The volume is 1, about
/// the box's corner and about a point off it. Read with no strip it was
/// `1 + 2δ/3`.
#[test]
fn a_box_whose_top_rim_is_stored_high_reads_the_solid_its_surfaces_bound() {
    let delta = 1e-6;
    let z = [0.0, 1.0 + delta];
    let p = |x: f64, y: f64, k: usize| p3(x, y, z[k]);
    let (o, x, y, k) = (
        p3(0.0, 0.0, 0.0),
        v3(1.0, 0.0, 0.0),
        v3(0.0, 1.0, 0.0),
        v3(0.0, 0.0, 1.0),
    );
    let sides = [
        (
            o,
            k,
            [p(0., 0., 0), p(0., 1., 0), p(1., 1., 0), p(1., 0., 0)],
        ),
        (
            o + k,
            k,
            [p(0., 0., 1), p(1., 0., 1), p(1., 1., 1), p(0., 1., 1)],
        ),
        (
            o,
            y,
            [p(0., 0., 0), p(1., 0., 0), p(1., 0., 1), p(0., 0., 1)],
        ),
        (
            o + y,
            y,
            [p(0., 1., 0), p(0., 1., 1), p(1., 1., 1), p(1., 1., 0)],
        ),
        (
            o,
            x,
            [p(0., 0., 0), p(0., 0., 1), p(0., 1., 1), p(0., 1., 0)],
        ),
        (
            o + x,
            x,
            [p(1., 0., 0), p(1., 1., 0), p(1., 1., 1), p(1., 0., 1)],
        ),
    ];
    for about in [o, p3(0.3, -2.0, 0.7)] {
        let volume: f64 = sides
            .iter()
            .map(|&(origin, normal, ring)| {
                let edges = (0..4usize)
                    .map(|i| line(ring[i], ring[(i + 1) % 4], (i as u32, ((i + 1) % 4) as u32)))
                    .collect();
                let loops = [state_vertex_points(edges, ring.to_vec()).unwrap()];
                planar_face_about(origin, normal, &loops, about)
                    .unwrap()
                    .flux
            })
            .sum::<f64>()
            / 3.0;
        assert!(
            (volume - 1.0).abs() <= 4.0 * f64::EPSILON,
            "about {about:?}: {volume}, off by {:e}",
            volume - 1.0
        );
    }
}

/// **The records' stored values, for `scripts/oracles/plane_face_mpmath.py`**:
/// one `PLANEDUMP` JSON line per record.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_plane_oracle)' --no-capture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_plane_oracle() {
    let p = |p: Point3<f64>| format!("[{:?},{:?},{:?}]", p.x, p.y, p.z);
    let v = |v: Vec3<f64>| format!("[{:?},{:?},{:?}]", v.x, v.y, v.z);
    for face in faces() {
        let carrier = |c: &Curve3<f64>| match c {
            Curve3::Line(l) => format!("{{\"line\":{},\"dir\":{}}}", p(l.origin), v(l.dir.get())),
            Curve3::Circle(_) | Curve3::Ellipse(_) => {
                let k = c.conic().unwrap();
                let (a, b) = k.semi_axes();
                format!(
                    "{{\"centre\":{},\"axis\":{},\"u\":{},\"semi\":[{a:?},{b:?}]}}",
                    p(k.frame().origin()),
                    v(k.axis()),
                    v(k.frame().u_ref())
                )
            }
            Curve3::Nurbs(n) => format!(
                "{{\"degree\":{},\"knots\":{:?},\"control\":[{}]}}",
                n.degree(),
                n.knot_values().values(),
                n.control()
                    .iter()
                    .map(|&q| p(q))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            _ => unreachable!("no other carrier here"),
        };
        let loops: Vec<String> = face
            .loops
            .iter()
            .map(|l| {
                let edges: Vec<String> = l
                    .iter()
                    .map(|e| {
                        let (a, b) = e.vertex_points().unwrap();
                        format!(
                            "{{\"on\":{},\"t0\":{:?},\"t1\":{:?},\"forward\":{},\"ends\":[{},{}]}}",
                            carrier(&e.carrier),
                            e.t0,
                            e.t1,
                            e.forward,
                            p(a),
                            p(b)
                        )
                    })
                    .collect();
                format!("[{}]", edges.join(","))
            })
            .collect();
        let (f, i) = (face.read(), face.interval());
        println!(
            "PLANEDUMP {{\"name\":{:?},\"origin\":{},\"normal\":{},\"about\":{},\"loops\":[{}],\"flux\":{:?},\"area\":{:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
            face.name,
            p(face.origin),
            v(face.normal),
            p(face.about),
            loops.join(","),
            f.flux,
            f.area,
            i.flux.lo(),
            i.flux.hi(),
            i.area.lo(),
            i.area.hi()
        );
    }
}
