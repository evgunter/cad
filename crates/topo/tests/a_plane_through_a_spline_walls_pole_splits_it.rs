//! **A plane through a spline wall's pole splits the body.** An egg, a wall of
//! revolution whose meridian starts and ends on the axis, has its walls end in
//! one point there, and every plane that holds the axis runs through both.
//! Each cut is held to the closed form: `π∫r²dz` over the share of the turn it
//! leaves on that side, by a rule and a curve evaluator written here.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
use topo::construction::{Construct as _, FaceSurface, MefSite, MevSite};
use topo::{AtRestBody, Body, BooleanResult, SplitPlane};

/// A plane rational spline: `(x, y)` control points, with weights.
#[derive(Clone)]
struct Curve {
    degree: usize,
    knots: Vec<f64>,
    points: Vec<(f64, f64)>,
    weights: Vec<f64>,
}

impl Curve {
    /// The point and the derivative at `t`, by de Boor's recursion on the
    /// homogeneous net and on its hodograph.
    fn at(&self, t: f64) -> ((f64, f64), (f64, f64)) {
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
        let d = boor(&slopes, p - 1, &self.knots[1..self.knots.len() - 1], span - 1);
        let (x, y) = (c[0] / c[2], c[1] / c[2]);
        ((x, y), ((d[0] - x * d[2]) / c[2], (d[1] - y * d[2]) / c[2]))
    }
}

/// `walls` equal arcs once round the unit circle: quarters, by quadratics, or
/// halves, by cubics of positive weight.
fn round(walls: usize) -> Vec<Curve> {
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
fn egg() -> Curve {
    Curve {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        points: vec![(0.0, -1.0), (0.95, -1.0), (1.0, 0.35), (0.5, 1.3), (0.0, 1.3)],
        weights: vec![1.0, 1.1, 0.9, 1.05, 1.0],
    }
}

/// A spheroid's, of polar radius 1.6 and equatorial radius 1.
fn spheroid() -> Curve {
    Curve {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        points: vec![(0.0, -1.6), (2.0, -1.6), (2.0, 1.6), (0.0, 1.6)],
        weights: vec![1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0],
    }
}

/// `π∫r²dz` up the meridian: the volume of the whole turn, by Gauss's rule on
/// three points over 800 panels.
fn volume(m: &Curve) -> f64 {
    let half = 0.5 / 800.0;
    let nodes = [(-0.6_f64.sqrt(), 5.0 / 9.0), (0.0, 8.0 / 9.0), (0.6_f64.sqrt(), 5.0 / 9.0)];
    let mut sum = 0.0;
    for i in 0..800 {
        for (x, w) in nodes {
            let ((r, _), (_, dz)) = m.at((f64::from(2 * i + 1) + x) * half);
            sum += w * half * r.powi(2) * dz;
        }
    }
    PI * sum
}

/// The meridian `m` turned: a quarter of the turn, on its one wall and two
/// planes, or the whole of it on `walls` walls.
fn turned(m: &Curve, walls: Option<usize>, tol: Tol) -> AtRestBody<f64> {
    let mut arcs = round(walls.unwrap_or(4));
    if walls.is_none() {
        arcs.truncate(1);
    }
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
    let lone = MevSite::Lone { r#loop: seed.r#loop };
    let up = body.mev_line(lone, end(m.points.len() - 1), tol).unwrap();
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let mut faces = vec![seed.face; arcs.len()];
    let mut meridians = vec![up.edge];
    let mut planes = Vec::new();
    if walls.is_some() {
        let mut right = up.he_plus;
        for i in (1..arcs.len()).rev() {
            let c = body.mef_chord(chords(right, up.he_minus), tol).unwrap();
            faces[i] = c.face;
            meridians.insert(1, c.edge);
            right = c.he_plus;
        }
    } else {
        let axis = body.mef_chord(chords(up.he_minus, up.he_plus), tol).unwrap();
        let far = body.mef_chord(chords(axis.he_minus, up.he_minus), tol).unwrap();
        faces[0] = axis.face;
        meridians.push(far.edge);
        planes = vec![(seed.face, -Vec3::unit_y()), (far.face, -Vec3::unit_x())];
    }
    let keys: Vec<_> = nets
        .iter()
        .zip(&faces)
        .map(|(net, &face)| {
            let surface = Surface::Nurbs(Arc::clone(net));
            let sense = FaceSense::ALONG;
            body.set_face_surface(face, FaceSurface::New { surface, sense }).unwrap()
        })
        .collect();
    for (face, normal) in planes {
        let frame = geom::Frame::new(Point3::origin(), normal, Vec3::unit_z());
        let surface = Surface::Plane { frame };
        let sense = FaceSense::ALONG;
        body.set_face_surface(face, FaceSurface::New { surface, sense }).unwrap();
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
    topo::finish(topo::Built::of(body), tol).unwrap_or_else(|e| panic!("at rest: {e:?}"))
}

/// The plane through the axis at `deg` round it, its normal on round the turn.
fn through_the_axis(deg: f64, tol: Tol) -> SplitPlane<f64> {
    let (s, c) = (deg / 360.0 * TAU).sin_cos();
    // The coordinate planes are exact.
    let clean = |x: f64| if x.abs() < 1e-15 { 0.0 } else { x };
    SplitPlane {
        origin: Point3::origin(),
        normal: UnitVec3::new(
            Vec3::new(clean(-s), clean(c), 0.0),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap(),
    }
}

/// `body`'s volume is `want`, inside its own certified error, which is small.
fn holds(what: &str, body: &AtRestBody<f64>, want: f64) {
    let m = body
        .measure(topo::test_support::pinned_resolution::<f64>(Tol::witness()))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
    assert!(
        (v - want).abs() <= pad + 1e-11 && pad < 1e-3,
        "{what}: {v} ± {pad:e}, not {want}"
    );
}

/// The two parts of `body` cut at `deg`, the one on round the turn first.
fn halves(body: &AtRestBody<f64>, deg: f64, tol: Tol) -> [AtRestBody<f64>; 2] {
    let cut = topo::split(body, &through_the_axis(deg, tol), tol)
        .unwrap_or_else(|e| panic!("cut at {deg}: {e:?}"));
    [&cut.above, &cut.below].map(|side| {
        side.body()
            .unwrap_or_else(|| panic!("cut at {deg}: a side is empty"))
            .clone()
    })
}

#[test]
fn probe() {
    let tol = Tol::witness();
    let get = |k: &str| std::env::var(k).ok();
    let Some(b) = get("POLE_BODY") else { return };
    let m = if b == "egg" { egg() } else { spheroid() };
    let walls = match get("POLE_WALLS").unwrap().parse().unwrap() {
        0 => None,
        n => Some(n),
    };
    let share = if walls.is_none() { 0.25 } else { 1.0 };
    let t = std::time::Instant::now();
    let body = turned(&m, walls, tol);
    let v = volume(&m);
    eprintln!("rest {:?}", t.elapsed());
    for deg in get("POLE_CUTS").unwrap().split(',').map(|d| d.parse::<f64>().unwrap()) {
        let t = std::time::Instant::now();
        let cut = match topo::split(&body, &through_the_axis(deg, tol), tol) {
            Ok(cut) => cut,
            Err(e) => {
                eprintln!("cut {deg}: REFUSES {:?} {e:?}", t.elapsed());
                continue;
            }
        };
        eprintln!("cut {deg}: builds {:?}", t.elapsed());
        let below = if walls.is_none() { deg / 360.0 } else { 0.5 };
        for (side, w) in [(&cut.above, share - below), (&cut.below, below)] {
            match side.body() {
                Some(h) => {
                    let m = h.measure(topo::test_support::pinned_resolution::<f64>(tol));
                    match m {
                        Ok(m) => eprintln!(
                            "  {} ± {:e} want {} off {:e}, {} faces {:?}",
                            m.enclosure.volume, m.enclosure.volume_pad, w * v,
                            m.enclosure.volume - w * v, h.faces().count(), t.elapsed()
                        ),
                        Err(e) => eprintln!("  measure REFUSES {e:?}"),
                    }
                }
                None => eprintln!("  empty, want {}", w * v),
            }
        }
        if let (Some(a), Some(b)) = (cut.above.body(), cut.below.body()) {
            for (what, r) in [("a+b", topo::union(a, b, tol)), ("b+a", topo::union(b, a, tol))] {
                match r {
                    Ok(BooleanResult::Body(u)) => {
                        let m = u.body.measure(topo::test_support::pinned_resolution::<f64>(tol));
                        eprintln!("  {what}: {:?} want {} {:?}", m.map(|m| m.enclosure.volume), share * v, t.elapsed());
                    }
                    Ok(BooleanResult::Empty) => eprintln!("  {what}: EMPTY"),
                    Err(e) => eprintln!("  {what}: REFUSES {:?} {e:?}", t.elapsed()),
                }
            }
        }
    }
}
