//! Reviewer harness of PR 12176: the author's builder, opened up.
#![allow(
    dead_code,
    missing_docs,
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
use core::f64::consts::{FRAC_1_SQRT_2, PI};
use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
use std::sync::Arc;
use topo::construction::{Construct as _, FaceSurface, MefSite, MevSite};
use topo::{AtRestBody, Body, SplitPlane};

/// A plane rational spline: `(x, y)` control points, with weights.
#[derive(Clone)]
pub struct Curve {
    pub degree: usize,
    pub knots: Vec<f64>,
    pub points: Vec<(f64, f64)>,
    pub weights: Vec<f64>,
}

impl Curve {
    /// The point and the derivative at `t`, by de Boor's recursion on the
    /// homogeneous net and on its hodograph.
    pub fn at(&self, t: f64) -> ((f64, f64), (f64, f64)) {
        let (p, n) = (self.degree, self.points.len());
        let span = (p..n)
            .rev()
            .find(|&k| self.knots[k] <= t && self.knots[k] < self.knots[k + 1])
            .unwrap();
        let net: Vec<[f64; 3]> = self
            .points
            .iter()
            .zip(&self.weights)
            .map(|(&(x, y), &w)| [x * w, y * w, w])
            .collect();
        let boor = |c: &[[f64; 3]], p: usize, u: &[f64], span: usize| {
            let mut d: Vec<[f64; 3]> = c[span - p..=span].to_vec();
            for r in 1..=p {
                for j in (r..=p).rev() {
                    let i = j + span - p;
                    let a = (t - u[i]) / (u[i + p + 1 - r] - u[i]);
                    d[j] = core::array::from_fn(|k| (1.0 - a) * d[j - 1][k] + a * d[j][k]);
                }
            }
            d[p]
        };
        let c = boor(&net, p, &self.knots, span);
        let slopes: Vec<[f64; 3]> = (0..n - 1)
            .map(|i| {
                let h = self.knots[i + p + 1] - self.knots[i + 1];
                core::array::from_fn(|k| p as f64 * (net[i + 1][k] - net[i][k]) / h)
            })
            .collect();
        let d = boor(
            &slopes,
            p - 1,
            &self.knots[1..self.knots.len() - 1],
            span - 1,
        );
        let (x, y) = (c[0] / c[2], c[1] / c[2]);
        ((x, y), ((d[0] - x * d[2]) / c[2], (d[1] - y * d[2]) / c[2]))
    }
}

/// `walls` equal arcs once round the unit circle: quarters, by quadratics, or
/// halves, by cubics of positive weight.
pub fn round(walls: usize) -> Vec<Curve> {
    let turn = |q: usize| [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][q % 4];
    (0..walls)
        .map(|i| match walls {
            4 => {
                let (a, b) = (turn(i), turn(i + 1));
                Curve {
                    degree: 2,
                    knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                    points: vec![a, (a.0 + b.0, a.1 + b.1), b],
                    weights: vec![1.0, FRAC_1_SQRT_2, 1.0],
                }
            }
            2 => {
                let s = turn(2 * i).0;
                Curve {
                    degree: 3,
                    knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    points: vec![(s, 0.0), (s, 2.0 * s), (-s, 2.0 * s), (-s, 0.0)],
                    weights: vec![1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0],
                }
            }
            _ => panic!("no turn in {walls} walls"),
        })
        .collect()
}

/// An egg's meridian as `(r, z)`, south to north: blunter at its foot, and
/// square to the axis at both ends.
pub fn egg() -> Curve {
    Curve {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        points: vec![
            (0.0, -1.0),
            (0.95, -1.0),
            (1.0, 0.35),
            (0.5, 1.3),
            (0.0, 1.3),
        ],
        weights: vec![1.0, 1.1, 0.9, 1.05, 1.0],
    }
}

/// A spheroid's, of polar radius 1.6 and equatorial radius 1.
pub fn spheroid() -> Curve {
    Curve {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        points: vec![(0.0, -1.6), (2.0, -1.6), (2.0, 1.6), (0.0, 1.6)],
        weights: vec![1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0],
    }
}

/// A meridian that leaves the axis aslant at both ends: each is an apex.
pub fn apexes() -> Curve {
    Curve {
        points: vec![(0.0, -1.0), (0.6, -0.4), (0.6, 0.5), (0.0, 1.0)],
        weights: vec![1.0; 4],
        ..spheroid()
    }
}

/// `π∫r²dz` up the meridian: the volume of the whole turn, by Gauss's rule on
/// three points over 800 panels.
pub fn volume(m: &Curve) -> f64 {
    let half = 0.5 / 800.0;
    let nodes = [
        (-0.6_f64.sqrt(), 5.0 / 9.0),
        (0.0, 8.0 / 9.0),
        (0.6_f64.sqrt(), 5.0 / 9.0),
    ];
    let mut sum = 0.0;
    // Every knot span by itself, so a short one is not one panel's corner.
    for run in m.knots.windows(2).filter(|r| r[1] > r[0]) {
        let len = run[1] - run[0];
        for i in 0..800 {
            for (x, w) in nodes {
                let ((r, _), (_, dz)) = m.at(run[0] + (f64::from(2 * i + 1) + x) * half * len);
                sum += w * half * len * r.powi(2) * dz;
            }
        }
    }
    PI * sum
}

/// How a meridian is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    /// The whole turn, on this many walls.
    Whole(usize),
    /// A quarter, on one wall and two planes.
    Quarter,
    /// Three quarters, on one wall and two planes.
    ThreeQuarters,
}

impl Turn {
    /// The arcs of its walls.
    pub fn arcs(self) -> Vec<Curve> {
        match self {
            Self::Whole(walls) => round(walls),
            Self::Quarter => round(4)[..1].to_vec(),
            // Each quarter by quartics: the quadratic's homogeneous net times
            // `1 + 2(1 − c)·t(1 − t)`, with which the quarters meet with one
            // derivative.
            Self::ThreeQuarters => {
                let factor = [1.0, 2.0 - FRAC_1_SQRT_2, 1.0];
                let choose = [[1.0, 2.0, 1.0, 0.0, 0.0], [1.0, 4.0, 6.0, 4.0, 1.0]];
                let mut net: Vec<[f64; 3]> = Vec::new();
                for q in &round(4)[..3] {
                    let mut h = [[0.0; 3]; 5];
                    for (i, (&(x, y), &w)) in q.points.iter().zip(&q.weights).enumerate() {
                        for (j, f) in factor.iter().enumerate() {
                            let c = choose[0][i] * choose[0][j] / choose[1][i + j] * f;
                            for (h, p) in h[i + j].iter_mut().zip([x * w, y * w, w]) {
                                *h += c * p;
                            }
                        }
                    }
                    // The joint is the middle of its neighbours, and no point of
                    // the net.
                    net.pop();
                    net.extend(&h[usize::from(!net.is_empty())..]);
                }
                let mut knots = vec![0.0; 5];
                knots.extend([1.0 / 3.0; 3]);
                knots.extend([2.0 / 3.0; 3]);
                knots.extend([1.0; 5]);
                let mut points: Vec<_> = net.iter().map(|p| (p[0] / p[2], p[1] / p[2])).collect();
                points[0] = (1.0, 0.0);
                *points.last_mut().unwrap() = (0.0, -1.0);
                vec![Curve {
                    degree: 4,
                    knots,
                    points,
                    weights: net.iter().map(|p| p[2]).collect(),
                }]
            }
        }
    }

    pub fn share(self) -> f64 {
        match self {
            Self::Whole(_) => 1.0,
            Self::Quarter => 0.25,
            Self::ThreeQuarters => 0.75,
        }
    }
}

/// The meridian `m` turned.
pub fn turned(m: &Curve, turn: Turn, tol: Tol) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(raw(m, turn, tol)), tol)
        .unwrap_or_else(|e| panic!("at rest: {e:?}"))
}
pub fn raw(m: &Curve, turn: Turn, tol: Tol) -> Body<f64> {
    let arcs = turn.arcs();
    let knots = |c: &Curve| KnotVector::clamped(c.knots.clone(), c.degree).unwrap();
    let nets: Vec<Arc<NurbsSurface<f64>>> = arcs
        .iter()
        .map(|a| {
            let (mut points, mut weights) = (Vec::new(), Vec::new());
            for (&(x, y), &wa) in a.points.iter().zip(&a.weights) {
                for (&(r, z), &wm) in m.points.iter().zip(&m.weights) {
                    // A foot on the axis is one point, no `-0` among its zeros.
                    points.push(Point3::new(r * x + 0.0, r * y + 0.0, z));
                    weights.push(wa * wm);
                }
            }
            Arc::new(NurbsSurface::new(knots(a), knots(m), points, weights).unwrap())
        })
        .collect();
    let end = |k: usize| Point3::new(0.0, 0.0, m.points[k].1);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(end(0), FaceSense::ALONG).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let up = body.mev_line(lone, end(m.points.len() - 1), tol).unwrap();
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let mut faces = vec![seed.face; arcs.len()];
    let mut meridians = vec![up.edge];
    let mut planes = Vec::new();
    if turn.share() == 1.0 {
        let mut right = up.he_plus;
        for i in (1..arcs.len()).rev() {
            let c = body.mef_chord(chords(right, up.he_minus), tol).unwrap();
            faces[i] = c.face;
            meridians.insert(1, c.edge);
            right = c.he_plus;
        }
    } else {
        let axis = body
            .mef_chord(chords(up.he_minus, up.he_plus), tol)
            .unwrap();
        let far = body
            .mef_chord(chords(axis.he_minus, up.he_minus), tol)
            .unwrap();
        faces[0] = axis.face;
        meridians.push(far.edge);
        planes = vec![
            (seed.face, -Vec3::unit_y()),
            (
                far.face,
                if turn == Turn::Quarter {
                    -Vec3::unit_x()
                } else {
                    Vec3::unit_x()
                },
            ),
        ];
    }
    let keys: Vec<_> = nets
        .iter()
        .zip(&faces)
        .map(|(net, &face)| {
            let surface = Surface::Nurbs(Arc::clone(net));
            let sense = FaceSense::ALONG;
            body.set_face_surface(face, FaceSurface::New { surface, sense })
                .unwrap()
        })
        .collect();
    for (face, normal) in planes {
        let frame = geom::Frame::new(Point3::origin(), normal, Vec3::unit_z());
        let surface = Surface::Plane { frame };
        let sense = FaceSense::ALONG;
        body.set_face_surface(face, FaceSurface::New { surface, sense })
            .unwrap();
    }
    for (i, &edge) in meridians.iter().enumerate() {
        let last = i == nets.len();
        let wall = if last { i - 1 } else { i };
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::iso(
                keys[wall],
                if last { 1.0 } else { 0.0 },
                0.0,
                1.0,
                0.0,
                1.0,
            ),
            carrier: StatedCurve::new(Curve3::Nurbs(Arc::new(
                geom_brep::boundary_iso_u(&nets[wall], last).unwrap(),
            ))),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(edge, spec, tol).unwrap();
    }
    let edges: Vec<_> = body.edges().map(|(edge, _)| edge).collect();
    for edge in edges {
        let sides = topo::edge_faces(&body, edge).map(|f| body.get_face(f).unwrap().surface);
        let band = Band::linear(tol).unwrap();
        // A smooth join of two walls keeps its chart line.
        if let Ok(across) = body.dihedral_across(edge, sides, band).unwrap()
            && let geom_brep::MustCarryDescription::Intrinsic(spec) = across.description
        {
            body.restate_stored_edge(edge, spec, tol).unwrap();
        }
    }
    body
}

impl Curve {
    /// `z -> k z + dz`, `r -> kr r`; a negative `k` runs the meridian back.
    pub fn placed(&self, kr: f64, k: f64, dz: f64) -> Curve {
        let mut c = self.clone();
        for p in &mut c.points {
            *p = (p.0 * kr, p.1 * k + dz);
        }
        if k < 0.0 {
            c.points.reverse();
            c.weights.reverse();
            c.knots = self.knots.iter().rev().map(|t| 1.0 - t).collect();
        }
        c
    }
}
pub fn plane(o: [f64; 3], n: [f64; 3], tol: Tol) -> SplitPlane<f64> {
    SplitPlane {
        origin: Point3::new(o[0], o[1], o[2]),
        normal: UnitVec3::new(
            Vec3::new(n[0], n[1], n[2]).normalize(),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap(),
    }
}
pub fn axial(deg: f64, tol: Tol) -> SplitPlane<f64> {
    let (s, c) = (deg / 180.0 * PI).sin_cos();
    let clean = |x: f64| if x.abs() < 1e-15 { 0.0 } else { x };
    plane([0.0; 3], [clean(-s), clean(c), 0.0], tol)
}
pub fn vol(b: &AtRestBody<f64>) -> Result<(f64, f64), String> {
    b.measure(topo::test_support::resolution(1e-6))
        .map(|m| (m.enclosure.volume, m.enclosure.volume_pad))
        .map_err(|e| short(&e))
}
pub fn short(e: &impl core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    s.chars().take(420).collect()
}
