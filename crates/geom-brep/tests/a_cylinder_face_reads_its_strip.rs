//! **A cylinder face is its cylinder inside the feet of its boundary, and
//! the strip that joins the two** (`[geom-brep.face-anchored.strip]`). A
//! face whose stored edges stand off its record reads one real: the flux
//! and the vector area of the wall out to each boundary point's foot
//! (radially in or out, at its own level) with the strip between them, and
//! the area of the wall alone.
//!
//! The records are a band between two whole rims, a wall under a quarter of
//! its circle and one over half of it, a wall with a hole, and a metre of a
//! wall 250 m in radius. Every rim is off the axis, tipped, and at a radius
//! of its own, every ruling leans and stands off the wall, and every vertex
//! stands off its edges, each by up to `3e-7`. Each stands at home and
//! turned 1.3 rad about `(1, 2, 3)` and moved 600 m, with the axis' stored
//! origin at the face, 10 km and 200 km off. The references are 50-digit
//! quadratures of the definition over the stored records
//! (`scripts/oracles/cylinder_strip_mpmath.py`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{
    FaceContribution, LoopEdge, curved_face_about, planar_face_about, state_vertex_points,
};
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, DualInterval, Interval, Point3, Real, Tol, Vec3};

/// The band the faces are read in, pinned to how far their records stand
/// off rather than to the run's ε.
fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-6).unwrap()
}

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// Where a face stands: at home, its axis `z`, or turned and moved.
#[derive(Clone, Copy)]
struct Pose {
    placed: bool,
}

const HOME: Pose = Pose { placed: false };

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

    /// The cylinder of radius `r` about its `z` axis, its axis origin
    /// `lift` below the plane `z = 0`.
    fn wall(self, r: f64, lift: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                self.at(0.0, 0.0, -lift),
                self.dir(v3(0.0, 0.0, 1.0)),
                self.dir(v3(1.0, 0.0, 0.0)),
            ),
            radius: geom::Radius::new(r, band()).unwrap(),
        }
    }
}

/// How far an edge stands off its wall, in units of `1e-7`.
type Off = [f64; 6];

/// The rim near `(r, z)` from the azimuth `u0` to `u1`: `off` is its
/// centre's miss, its axis' tip over `r` along `x` and `y`, and its radius'
/// excess.
fn rim(pose: Pose, (r, z): (f64, f64), (u0, u1): (f64, f64), off: Off) -> Bare {
    let [dx, dy, dz, tx, ty, dr] = off.map(|x| x * 1e-7);
    let n = v3(tx / r, ty / r, 1.0);
    let n = n / n.norm();
    let u = v3(1.0, 0.0, 0.0) - n * n.x;
    let carrier = Curve3::circle(
        pose.at(dx, dy, z + dz),
        pose.dir(n),
        geom_core::Size::fixture(r + dr),
        pose.dir(u / u.norm()),
    );
    (carrier, u0, u1)
}

/// The ruling at the azimuth `u` from the level `z0` to `z1`, each end off
/// it by three of `off`.
fn ruling(pose: Pose, (r, u): (f64, f64), (z0, z1): (f64, f64), off: Off) -> Bare {
    let [ax, ay, az, bx, by, bz] = off.map(|x| x * 1e-7);
    let (s, c) = u.sin_cos();
    let a = pose.at(r * c + ax, r * s + ay, z0 + az);
    let b = pose.at(r * c + bx, r * s + by, z1 + bz);
    let d = b - a;
    let carrier = Curve3::line(a, geom::stated_direction(d / d.norm()));
    (carrier, 0.0, d.norm())
}

/// A carrier and the parameters its edge runs between.
type Bare = (Curve3<f64>, f64, f64);

/// A loop through `edges`, each vertex off the end of the edge before it by
/// one of `off` along each of `x`, `y` and `z`.
fn closed(edges: Vec<Bare>, off: f64) -> Vec<LoopEdge<f64>> {
    let n = edges.len() as u32;
    let miss = off * 1e-7;
    let mut points: Vec<Point3<f64>> = edges
        .iter()
        .map(|(c, _, end)| c.eval(*end) + v3(miss, -miss, miss))
        .collect();
    points.rotate_right(1);
    let edges = edges
        .into_iter()
        .zip(0..)
        .map(|((c, from, to), i)| edge(c, from, to, i, (i + 1) % n))
        .collect();
    state_vertex_points(edges, points).unwrap()
}

/// The wall `u0..u1` by `z0..z1`, its boundary counterclockwise from
/// outside.
fn walled(pose: Pose, r: f64, (u0, u1): (f64, f64), (z0, z1): (f64, f64)) -> Vec<Bare> {
    vec![
        rim(pose, (r, z0), (u0, u1), [2.0, -1.0, 1.0, 2.0, -3.0, 2.0]),
        ruling(pose, (r, u1), (z0, z1), [1.0, -2.0, 1.0, -2.0, 1.5, -1.0]),
        rim(pose, (r, z1), (u1, u0), [-1.0, 2.0, -2.0, -1.0, -2.0, -3.0]),
        ruling(pose, (r, u0), (z1, z0), [2.0, 1.0, -1.0, 1.0, 2.5, 2.0]),
    ]
}

struct Face {
    name: String,
    surface: Surface<f64>,
    loops: Vec<Vec<LoopEdge<f64>>>,
    /// The point its flux is read about.
    about: Point3<f64>,
    /// How wide its interval reading may be, over its area: about twice the
    /// wider of its flux and its area as measured.
    width: f64,
}

impl Face {
    fn read(&self) -> FaceContribution<f64> {
        let loops: Vec<&[LoopEdge<f64>]> = self.loops.iter().map(Vec::as_slice).collect();
        read_about(&self.surface, &loops, self.about)
    }

    fn interval(&self) -> FaceContribution<Interval> {
        let loops: Vec<Vec<LoopEdge<Interval>>> = self
            .loops
            .iter()
            .map(|l| l.iter().map(|e| e.read_brackets()).collect())
            .collect();
        let loops: Vec<&[LoopEdge<Interval>]> = loops.iter().map(Vec::as_slice).collect();
        curved_face_about(
            &self.surface.read_brackets(),
            &loops,
            &[],
            FaceSense::ALONG,
            band(),
            self.about.map(Interval::from_f64),
        )
        .unwrap()
        .unwrap()
    }
}

fn read_about(
    surface: &Surface<f64>,
    loops: &[&[LoopEdge<f64>]],
    about: Point3<f64>,
) -> FaceContribution<f64> {
    curved_face_about(surface, loops, &[], FaceSense::ALONG, band(), about)
        .unwrap()
        .unwrap()
}

fn faces() -> Vec<Face> {
    let mut out = Vec::new();
    for placed in [false, true] {
        let pose = Pose { placed };
        let up = [1.0, 2.0, -1.0, 3.0, -1.0, 2.0];
        let down = [-2.0, 1.0, 2.0, -1.0, 2.5, -3.0];
        let band = vec![
            closed(vec![rim(pose, (1.0, 0.0), (0.0, TAU), up)], 1.0),
            closed(vec![rim(pose, (1.0, 1.0), (2.0 + TAU, 2.0), down)], -1.5),
        ];
        // The hole's own wall, walked the other way round.
        let mut hole = walled(pose, 1.0, (0.1, 0.6), (0.3, 0.8));
        hole.reverse();
        let hole = hole.into_iter().map(|(c, a, b)| (c, b, a)).collect();
        let quarter = walled(pose, 1.0, (-0.4, 1.1), (0.0, 1.0));
        let kinds = [
            ("band", 1.0, band, [2.5e-10, 7e-10]),
            (
                "under a quarter",
                1.0,
                vec![closed(quarter.clone(), 2.0)],
                [5e-10, 9e-10],
            ),
            (
                "over half",
                1.0,
                vec![closed(walled(pose, 1.0, (-2.0, 2.0), (0.0, 0.3)), -1.0)],
                [8e-10, 8e-10],
            ),
            (
                "holed",
                1.0,
                vec![closed(quarter, 1.0), closed(hole, -2.0)],
                [9e-10, 1.3e-9],
            ),
            (
                "a metre at 250 m",
                250.0,
                vec![closed(
                    walled(pose, 250.0, (-0.002, 0.002), (0.0, 1.0)),
                    1.0,
                )],
                [5e-8, 5e-8],
            ),
        ];
        for (kind, r, loops, [home, away]) in kinds {
            for (far, lift) in [
                ("at the face", 0.0),
                ("10 km off", 1e4),
                ("200 km off", 2e5),
            ] {
                let place = if placed { "turned, 600 m out" } else { "home" };
                out.push(Face {
                    name: format!("{kind}, {place}, axis origin {far}"),
                    surface: pose.wall(r, lift),
                    loops: loops.clone(),
                    about: pose.at(r + 0.5, -0.7, 0.4),
                    width: if placed { away } else { home },
                });
            }
        }
    }
    out
}

/// The 50-digit flux about each record's `about` and its area, in
/// [`faces`]' order.
#[rustfmt::skip]
const REFERENCES: [[f64; 2]; 30] = [
    // band, home, axis origin at the face
    [6.283185165808257, 6.283187192135288],
    // band, home, axis origin 10 km off
    [6.283185165808257, 6.283187192135288],
    // band, home, axis origin 200 km off
    [6.283185165808257, 6.283187192135288],
    // under a quarter, home, axis origin at the face
    [-0.09371285587112174, 1.499999701063249],
    // under a quarter, home, axis origin 10 km off
    [-0.09371285587112174, 1.499999701063249],
    // under a quarter, home, axis origin 200 km off
    [-0.09371285587112174, 1.499999701063249],
    // over half, home, axis origin at the face
    [0.38163110961084745, 1.199999343268191],
    // over half, home, axis origin 10 km off
    [0.38163110961084745, 1.199999343268191],
    // over half, home, axis origin 200 km off
    [0.38163110961084745, 1.199999343268191],
    // holed, home, axis origin at the face
    [-0.054490249515392386, 1.2499998043634208],
    // holed, home, axis origin 10 km off
    [-0.054490249515392386, 1.2499998043634208],
    // holed, home, axis origin 200 km off
    [-0.054490249515392386, 1.2499998043634208],
    // a metre at 250 m, home, axis origin at the face
    [-0.49983272993342964, 0.999999799800235],
    // a metre at 250 m, home, axis origin 10 km off
    [-0.49983272993342964, 0.999999799800235],
    // a metre at 250 m, home, axis origin 200 km off
    [-0.49983272993342964, 0.999999799800235],
    // band, turned, 600 m out, axis origin at the face
    [6.28318516580834, 6.283187192135371],
    // band, turned, 600 m out, axis origin 10 km off
    [6.28318516580834, 6.283187192135371],
    // band, turned, 600 m out, axis origin 200 km off
    [6.28318516580834, 6.283187192135371],
    // under a quarter, turned, 600 m out, axis origin at the face
    [-0.0937128558711974, 1.4999997010632637],
    // under a quarter, turned, 600 m out, axis origin 10 km off
    [-0.0937128558706646, 1.4999997010634414],
    // under a quarter, turned, 600 m out, axis origin 200 km off
    [-0.09371285582175486, 1.4999997010797446],
    // over half, turned, 600 m out, axis origin at the face
    [0.38163110961097024, 1.1999993432682485],
    // over half, turned, 600 m out, axis origin 10 km off
    [0.3816311096109918, 1.1999993432682556],
    // over half, turned, 600 m out, axis origin 200 km off
    [0.381631109624915, 1.1999993432728968],
    // holed, turned, 600 m out, axis origin at the face
    [-0.05449024951545866, 1.2499998043634317],
    // holed, turned, 600 m out, axis origin 10 km off
    [-0.054490249515022536, 1.249999804363577],
    // holed, turned, 600 m out, axis origin 200 km off
    [-0.0544902494749888, 1.2499998043769216],
    // a metre at 250 m, turned, 600 m out, axis origin at the face
    [-0.4998327299334636, 0.9999997998002504],
    // a metre at 250 m, turned, 600 m out, axis origin 10 km off
    [-0.49983272993342415, 0.9999997998002506],
    // a metre at 250 m, turned, 600 m out, axis origin 200 km off
    [-0.49983272990790406, 0.9999997998002845],
];

/// **Every record reads its strip**, at `f64` within what the second order
/// leaves and a rounding, and at the interval scalar enclosed, however far
/// off its axis' origin stands. Read with no strip the fluxes miss by about
/// `3e-7` of the area.
#[test]
fn every_cylinder_face_reads_its_strip() {
    let faces = faces();
    assert_eq!(faces.len(), REFERENCES.len());
    for (face, [flux, area]) in faces.iter().zip(REFERENCES) {
        let (name, got) = (&face.name, face.read());
        for (what, got, want) in [("flux", got.flux, flux), ("area", got.area, area)] {
            assert!(
                (got - want).abs() <= 2e-12 * area,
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

/// **A cut edge reads as the whole one**: each edge of each face of
/// [`faces`] is cut at a point of its own span, on its carrier, and no
/// reading moves by more than the second order leaves.
#[test]
fn a_vertex_added_on_an_edge_moves_nothing() {
    for face in faces() {
        let whole = face.read();
        for (i, j) in
            (0..face.loops.len()).flat_map(|i| (0..face.loops[i].len()).map(move |j| (i, j)))
        {
            let mut loops = face.loops.clone();
            loops[i] = cut(&loops[i], j);
            let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
            let read = read_about(&face.surface, &slices, face.about);
            for (what, read, whole) in [
                ("flux", read.flux, whole.flux),
                ("area", read.area, whole.area),
            ] {
                assert!(
                    (read - whole).abs() <= 1e-11 * face.read().area,
                    "{}: edge {j} of loop {i} cut moves the {what} from {whole:e} to {read:e}",
                    face.name
                );
            }
        }
    }
}

/// The loop with its edge `j` cut three tenths along, at a vertex on its
/// carrier.
fn cut(lp: &[LoopEdge<f64>], j: usize) -> Vec<LoopEdge<f64>> {
    let tag = lp.len() as u32;
    let mut points = vec![p3(0.0, 0.0, 0.0); lp.len()];
    for e in lp {
        points[e.start as usize] = e.vertex_points().unwrap().0;
    }
    let e = &lp[j];
    let (from, to) = if e.forward {
        (e.t0, e.t1)
    } else {
        (e.t1, e.t0)
    };
    let at = from + 0.3 * (to - from);
    points.push(e.carrier.eval(at));
    let mut edges: Vec<LoopEdge<f64>> = lp
        .iter()
        .map(|e| LoopEdge {
            vertices: None,
            ..e.clone()
        })
        .collect();
    let (start, end) = (e.start, e.end);
    edges[j] = edge(e.carrier.clone(), from, at, start, tag);
    edges.insert(j + 1, edge(e.carrier.clone(), at, to, tag, end));
    state_vertex_points(edges, points).unwrap()
}

/// **A band whose top rim is stored at the radius `1 + δ` reads its strip,
/// wherever its anchor stands**: its flux about the axis' point at its foot
/// is `π·(3 − (1 + δ)²)`, which is `2π − 2πδ` to the first order, and its
/// area `2π`. Cutting the top rim into arcs draws the anchor toward it and
/// round it. Read with no strip it was `2π − πδ`.
#[test]
fn a_band_whose_top_rim_is_stored_wide_reads_its_strip() {
    for delta in [0.0, 1e-9, -3e-7, 5e-7] {
        let want = PI * (3.0 - (1.0 + delta) * (1.0 + delta));
        for arcs in [1u32, 2, 3, 7] {
            let wide = [0.0, 0.0, 0.0, 0.0, 0.0, delta * 1e7];
            let step = TAU / f64::from(arcs);
            let top = (0..arcs)
                .rev()
                .map(|i| {
                    let from = f64::from(i) * step;
                    rim(HOME, (1.0, 1.0), (from + step, from), wide)
                })
                .collect();
            let foot = closed(vec![rim(HOME, (1.0, 0.0), (0.0, TAU), [0.0; 6])], 0.0);
            let loops = [foot, closed(top, 0.0)];
            let slices: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
            let got = read_about(&HOME.wall(1.0, 0.0), &slices, p3(0.0, 0.0, 0.0));
            for (what, got, want) in [("flux", got.flux, want), ("area", got.area, TAU)] {
                assert!(
                    (got - want).abs() <= 8.0 * f64::EPSILON * TAU,
                    "top rim at 1 + {delta:e} in {arcs}: the {what} reads {got} against {want}"
                );
            }
        }
    }
}

/// **Sliding a boundary along the wall's normal moves the strip's term
/// alone**: a ruling of a quarter wall slid out by `δ` leaves the area and
/// moves the flux about a point `c` by the slid strip's own: it stands at
/// `x = 0` and faces along `x`, so `−c_x·δ` over its height of 1.
#[test]
fn a_ruling_slid_along_the_normal_moves_the_strip_alone() {
    let (delta, c) = (3e-7, p3(0.4, -0.3, 0.2));
    let read = |delta: f64| {
        let (u0, u1) = (0.0, 0.25 * TAU);
        let none = [0.0; 6];
        let out = [0.0, delta * 1e7, 0.0, 0.0, delta * 1e7, 0.0];
        let edges = vec![
            rim(HOME, (1.0, 0.0), (u0, u1), none),
            ruling(HOME, (1.0, u1), (0.0, 1.0), out),
            rim(HOME, (1.0, 1.0), (u1, u0), none),
            ruling(HOME, (1.0, u0), (1.0, 0.0), none),
        ];
        let lp = closed(edges, 0.0);
        read_about(&HOME.wall(1.0, 0.0), &[&lp], c)
    };
    let (flat, slid) = (read(0.0), read(delta));
    let want = -c.x * delta;
    assert!(
        (slid.area - flat.area).abs() <= 1e-12,
        "area {} to {}",
        flat.area,
        slid.area
    );
    assert!(
        (slid.flux - flat.flux - want).abs() <= 1e-12,
        "flux moved by {:e} against {want:e}",
        slid.flux - flat.flux
    );
}

/// **A drum whose rims are stored wide reads the solid its surfaces
/// bound**: the unit cylinder between `z = 0` and `z = 1`, its top rim
/// stored at the radius `1 + δ` and `δ` over the plane. Its volume is `π`
/// less the `δ × δ` square that the wall's strip and the cap's turn about
/// the axis, `2π·δ²`, about the drum's middle and about a point off it. Read
/// with no strip its wall alone put it `δ·π/3` off.
#[test]
fn a_drum_whose_top_rim_is_stored_wide_reads_the_solid_its_surfaces_bound() {
    let delta = 4e-7;
    let up = v3(0.0, 0.0, 1.0);
    let off = [0.0, 0.0, delta * 1e7, 0.0, 0.0, delta * 1e7];
    let low = |from, to| closed(vec![rim(HOME, (1.0, 0.0), (from, to), [0.0; 6])], 0.0);
    let top = |from, to| closed(vec![rim(HOME, (1.0, 1.0), (from, to), off)], 0.0);
    for about in [p3(0.0, 0.0, 0.5), p3(0.6, -2.0, 0.7)] {
        let (foot, head) = (low(0.0, TAU), top(TAU, 0.0));
        let wall = read_about(&HOME.wall(1.0, 0.0), &[&foot, &head], about);
        let caps = [(0.0, low(TAU, 0.0)), (1.0, top(0.0, TAU))].map(|(z, lp)| {
            planar_face_about(p3(0.0, 0.0, z), up, &[lp], about)
                .unwrap()
                .flux
        });
        let volume = (wall.flux + caps[0] + caps[1]) / 3.0;
        let want = PI - 2.0 * PI * delta * delta;
        assert!(
            (volume - want).abs() <= 2e-15,
            "about {about:?}: {volume}, off by {:e}",
            volume - want
        );
    }
}

/// The band between the whole rims at `z = 0` and `z = 1` of the unit wall,
/// the top one's centre `p` off the axis along `x` and its axis leaning by
/// `tip` along `x`.
fn leaning_band<T: Decide>(p: T, tip: T) -> FaceContribution<T> {
    let c = T::from_f64;
    let at = |x: T, z: f64| Point3::new(x, c(0.0), c(z));
    let [x, z] = [(1.0, 0.0), (0.0, 1.0)].map(|(x, z)| Vec3::new(c(x), c(0.0), c(z)));
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(at(c(0.0), 0.0), z, x),
        radius: geom::Radius::new(c(1.0), band()).unwrap(),
    };
    let rim = |centre: Point3<T>, tip: T, (from, to): (f64, f64)| {
        let long = (T::one() + tip.powi(2)).sqrt();
        let (n, u) = ((z + x * tip) / long, (x - z * tip) / long);
        vec![edge(
            Curve3::circle(centre, n, geom_core::Size::new(c(1.0)).unwrap(), u),
            from,
            to,
            0,
            0,
        )]
    };
    let low = rim(at(c(0.0), 0.0), c(0.0), (0.0, TAU));
    let top = rim(at(p, 1.0), tip, (TAU, 0.0));
    curved_face_about(
        &wall,
        &[&low, &top],
        &[],
        FaceSense::ALONG,
        band(),
        at(c(0.0), 0.0),
    )
    .unwrap()
    .unwrap()
}

/// **What the first order leaves out has its rate in a dual's enclosure**
/// ([`geom_core::RestsOn`]). A top rim whose centre stands `p` off the axis
/// and whose axis leans by `t` the same way bounds `2π + π·t·p` of the unit
/// wall, less `t³p` and `t·p³`, and no first-order term holds its `π·t·p`. So
/// the area's rate in `p` is `π·t`, `9e-7` here, where the reading's own is
/// zero. Red where a remainder's rate is left out.
#[test]
fn a_remainders_rate_is_enclosed() {
    let (p, t) = (3e-7, 3e-7);
    let of = |x: f64, moves: bool| {
        let x = Interval::from_f64(x);
        if moves {
            DualInterval::variable(x)
        } else {
            DualInterval::constant(x)
        }
    };
    assert!((leaning_band(p, t).area - TAU).abs() <= 4.0 * f64::EPSILON);
    for (moved, want) in [([true, false], PI * t), ([false, true], PI * p)] {
        let area = leaning_band(of(p, moved[0]), of(t, moved[1])).area;
        let (lo, hi) = (area.deriv.lo(), area.deriv.hi());
        assert!(
            lo <= want && want <= hi,
            "{moved:?}: [{lo:e}, {hi:e}] must hold {want:e}"
        );
        assert!(
            hi - lo <= 2e-2,
            "{moved:?}: [{lo:e}, {hi:e}] is no reading of a rate"
        );
        assert!(lo > want - 1.0 && area.value.lo() <= TAU + want * p && TAU <= area.value.hi());
    }
    // Where nothing stands off, the rate is the reading's own.
    let still = leaning_band(of(0.0, true), of(0.0, false)).area.deriv;
    assert!(
        still.lo() <= 0.0 && 0.0 <= still.hi() && still.hi() - still.lo() <= 1e-10,
        "{still:?}"
    );
}

/// A face's anchor: its lever, and its offset from it.
type Anchor = (Point3<f64>, Vec3<f64>);

/// **One record's stored values, for
/// `scripts/oracles/cylinder_strip_mpmath.py`**: a `CYLSTRIP` JSON line of its
/// cylinder, its loops as traversed (an edge no vertex is stated for ends
/// where its neighbour starts), the point `about` its flux is read about and,
/// where its shape term is asked, its `anchor` as lever and offset, with its
/// `f64` and interval readings. Every `what` the dumps print comes through
/// here.
#[allow(clippy::disallowed_methods)]
pub(crate) fn oracle_line(
    what: &str,
    (surface, loops): (&Surface<f64>, &[Vec<LoopEdge<f64>>]),
    (about, anchor): (Point3<f64>, Option<Anchor>),
    (f, i): (&FaceContribution<f64>, &FaceContribution<Interval>),
) -> String {
    let p = |p: Point3<f64>| format!("[{:?},{:?},{:?}]", p.x, p.y, p.z);
    let v = |v: Vec3<f64>| format!("[{:?},{:?},{:?}]", v.x, v.y, v.z);
    let Surface::Cylinder { frame, radius } = surface else {
        unreachable!("every face here is a cylinder's")
    };
    let carrier = |c: &Curve3<f64>| match c {
        Curve3::Line(l) => format!("{{\"line\":{},\"dir\":{}}}", p(l.origin), v(l.dir.get())),
        Curve3::Circle(_) => {
            let k = c.conic().unwrap();
            let (a, b) = k.semi_axes();
            format!(
                "{{\"centre\":{},\"axis\":{},\"u\":{},\"semi\":[{a:?},{b:?}]}}",
                p(k.frame().origin()),
                v(k.axis()),
                v(k.frame().u_ref())
            )
        }
        _ => unreachable!("no other carrier here"),
    };
    let edge = |e: &LoopEdge<f64>, next: &LoopEdge<f64>| {
        let (a, b) = e
            .vertex_points()
            .unwrap_or_else(|| (e.traversal_start(), next.traversal_start()));
        format!(
            "{{\"on\":{},\"t0\":{:?},\"t1\":{:?},\"forward\":{},\"ends\":[{},{}]}}",
            carrier(&e.carrier),
            e.t0,
            e.t1,
            e.forward,
            p(a),
            p(b)
        )
    };
    let loops: Vec<String> = loops
        .iter()
        .map(|l| {
            let edges: Vec<String> = (0..l.len())
                .map(|i| edge(&l[i], &l[(i + 1) % l.len()]))
                .collect();
            format!("[{}]", edges.join(","))
        })
        .collect();
    let anchor = anchor.map_or(String::new(), |(lever, offset)| {
        format!("\"anchor\":[{},{}],", p(lever), v(offset))
    });
    format!(
        "CYLSTRIP {{\"name\":{what:?},\"origin\":{},\"axis\":{},\"radius\":{:?},\"about\":{},{anchor}\"loops\":[{}],\"flux\":{:?},\"area\":{:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
        p(frame.origin()),
        v(frame.axis()),
        radius.get(),
        p(about),
        loops.join(","),
        f.flux,
        f.area,
        i.flux.lo(),
        i.flux.hi(),
        i.area.lo(),
        i.area.hi()
    )
}

/// The dump of [`faces`] ([`oracle_line`]).
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_cylinder_strip_oracle)' --no-capture"]
fn dump_for_the_cylinder_strip_oracle() {
    for face in faces() {
        let record = (&face.surface, &face.loops[..]);
        let read = (&face.read(), &face.interval());
        println!(
            "{}",
            oracle_line(&face.name, record, (face.about, None), read)
        );
    }
}
