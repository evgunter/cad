//! Review probes of PR 11692. Prints a table; asserts nothing.
#![allow(warnings, clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::sync::Arc;
use std::time::Instant;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, UnitVec3, WorkAllowance};
use topo::construction::{Construct, FaceSurface};
use topo::{AtRestBody, Body, EdgeKey, FaceKey};

type P = (f64, f64);

#[derive(Clone, Debug)]
pub struct Side {
    pub poles: Vec<P>,
    pub w: Vec<f64>,
    pub deg: usize,
}
impl Side {
    fn line(a: P, b: P) -> Self { Side { poles: vec![a, b], w: vec![1.0; 2], deg: 1 } }
    fn spline(poles: &[P], deg: usize) -> Self {
        Side { poles: poles.to_vec(), w: vec![1.0; poles.len()], deg }
    }
    fn knots(&self) -> Vec<f64> {
        let (n, d) = (self.poles.len(), self.deg);
        let s = n - d;
        let mut k = vec![0.0; d + 1];
        k.extend((1..s).map(|i| i as f64 / s as f64));
        k.extend(vec![1.0; d + 1]);
        k
    }
    /// My own de Boor.
    fn at(&self, u: f64) -> P {
        let (k, d, n) = (self.knots(), self.deg, self.poles.len());
        let mut s = d;
        while s + 1 < n && u >= k[s + 1] { s += 1; }
        let mut q: Vec<[f64; 3]> = (0..=d).map(|j| {
            let i = s - d + j; let w = self.w[i];
            [self.poles[i].0 * w, self.poles[i].1 * w, w]
        }).collect();
        for r in 1..=d { for j in (r..=d).rev() {
            let i = s - d + j;
            let a = (u - k[i]) / (k[i + d - r + 1] - k[i]);
            for c in 0..3 { q[j][c] = (1.0 - a) * q[j - 1][c] + a * q[j][c]; }
        }}
        (q[d][0] / q[d][2], q[d][1] / q[d][2])
    }
    fn offset(&self, t: f64, n: usize) -> Vec<P> {
        let h = 1e-6;
        (0..=n).map(|i| {
            let u = i as f64 / n as f64;
            let (a, b) = (self.at((u - h).max(0.0)), self.at((u + h).min(1.0)));
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = dx.hypot(dy);
            let p = self.at(u);
            (p.0 - t * dy / l, p.1 + t * dx / l)
        }).collect()
    }
}

/// Proper crossings of a polyline with itself, by a grid.
fn crossings(p: &[P]) -> usize {
    let n = p.len() - 1;
    let long = p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).fold(0.0, f64::max);
    if long == 0.0 { return 0; }
    let cell = |q: P| ((q.0 / long).floor() as i64, (q.1 / long).floor() as i64);
    let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
    for i in 0..n { grid.entry(cell(p[i])).or_default().push(i); }
    let o = |a: P, b: P, c: P| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let mut found = 0;
    for i in 0..n {
        let c = cell(p[i]);
        for dx in -2..=2 { for dy in -2..=2 {
            let Some(v) = grid.get(&(c.0 + dx, c.1 + dy)) else { continue };
            for &j in v {
                if j <= i + 1 || (i == 0 && j == n - 1) { continue; }
                let (a, b, e, f) = (p[i], p[i + 1], p[j], p[j + 1]);
                if o(a, b, e) * o(a, b, f) < 0.0 && o(e, f, a) * o(e, f, b) < 0.0 { found += 1; if std::env::var("RV_WHERE").is_ok() { eprintln!("  cross {i} {j} of {n}: {a:?} {b:?} {e:?} {f:?} long {long}"); } }
            }
        }}
    }
    found
}

pub fn unit() -> f64 {
    let n: f64 = std::env::var("RV_UNIT").ok().and_then(|s| s.parse().ok()).unwrap_or(300.0);
    n * Tol::witness().eps()
}

/// Prism over `sides` (counterclockwise), `z -> scale` taper on the walls.
fn prism(sides: &[Side], tall: f64) -> (AtRestBody<f64>, Vec<FaceKey>) {
    let (body, faces) = raw(sides, tall);
    (sweep::test_support::finished("the prism", body, Tol::witness()), faces)
}
fn raw(sides: &[Side], tall: f64) -> (Body<f64>, Vec<FaceKey>) {
    let (tol, s) = (Tol::witness(), unit());
    let tall = tall * s;
    let corners: Vec<P> = sides.iter().map(|x| (x.poles[0].0 * s, x.poles[0].1 * s)).collect();
    let made = topo::test_support::prism::<f64>(&corners, tall, tol);
    let mut body = made.body;
    let walls = made.side_faces.clone();
    let mut done: std::collections::BTreeSet<EdgeKey> = Default::default();
    let mut charts = vec![];
    for (side, &wall) in sides.iter().zip(&walls) {
        if side.deg == 1 { continue; }
        let net: Vec<_> = side.poles.iter()
            .flat_map(|&(x, y)| [0.0, tall].map(|z| Point3::new(x * s, y * s, z))).collect();
        let w: Vec<f64> = side.w.iter().flat_map(|&w| [w, w]).collect();
        let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ku = KnotVector::clamped(side.knots(), side.deg).unwrap();
        let surface = NurbsSurface::new(ku, across, net, w).unwrap();
        let chart = body.set_face_surface_unvouched_for_tests(wall, FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(surface)), sense: FaceSense::ALONG }).unwrap();
        charts.push((side, wall, chart));
    }
    for (side, wall, chart) in charts {
        let edges: Vec<EdgeKey> = body.face(wall).unwrap().half_edges().into_iter()
            .map(|he| body.get_half_edge(he).unwrap().edge).collect();
        let p0 = (side.poles[0].0 * s, side.poles[0].1 * s);
        let far = |p: Point3<f64>| (p.x - p0.0).hypot(p.y - p0.1) > 0.0;
        for edge in edges {
            if !done.insert(edge) { continue; }
            let he = body.get_half_edge(body.get_edge(edge).unwrap().he_plus).unwrap();
            let end = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let (from, to) = (end(he.start), end(body.get_half_edge(he.next).unwrap().start));
            let u = if far(from) { 1.0 } else { 0.0 };
            let (carrier, image, stop) = if from.z == to.z {
                let mut run: Vec<_> = side.poles.iter().map(|&(x, y)| Point3::new(x * s, y * s, from.z)).collect();
                let mut w = side.w.clone();
                let du = 1.0 - 2.0 * u;
                if du < 0.0 { run.reverse(); w.reverse(); }
                let ku = KnotVector::clamped(side.knots(), side.deg).unwrap();
                let c = geom::NurbsCurve3::new(ku, run, w).unwrap();
                (Curve3::Nurbs(Arc::new(c)), ([u, from.z / tall], [du, 0.0]), 1.0)
            } else {
                let (dir, long) = UnitVec3::chord(to - from);
                (Curve3::Line(geom::Line { origin: from, dir }), ([u, from.z / tall], [0.0, dir.get().z / tall]), long)
            };
            let image = Pcurve::iso_line_for_tests(image.0, image.1).unwrap();
            body.set_edge_curve(edge, EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart_image(chart, image),
                carrier: StatedCurve::new(carrier), param_start: 0.0, param_end: stop }, tol).unwrap();
        }
    }
    topo::mint_pcurves(&mut body, tol).unwrap();
    (body, walls)
}

fn read_back(body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol).unwrap();
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
        Ok(step_import::StepImport::Solid { body, .. }) => body,
        other => panic!("one solid reads back, got {other:?}"),
    }
}

fn short(s: String) -> String { s.replace('\n', " ").chars().take(230).collect() }

/// The edges of a body whose carriers, sampled, cross themselves.
fn edges_crossing(body: &Body<f64>) -> usize {
    let mut n = 0;
    for (e, _) in body.edges() {
        let Ok(c) = body.stored_curve(e) else { continue };
        let (a, b) = c.params();
        if matches!(c.carrier(), Curve3::Line(_)) { continue; }
        let p: Vec<P> = (0..=20000).map(|i| {
            let q = c.carrier().eval(a + (b - a) * i as f64 / 20000.0); (q.x, q.y) }).collect();
        let run: f64 = p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        if run > 1e-3 * unit() && crossings(&p) > 0 { n += 1; }
    }
    n
}

fn tier3(body: &Body<f64>) -> String {
    match topo::validate_geometric(body, Tol::witness()) {
        Ok(()) => "tier3 ok".into(),
        Err(e) => short(format!("tier3 {}: {:?}", e.len(), e.first())),
    }
}

fn offset(body: &Body<f64>, faces: Option<&[FaceKey]>, t: f64) -> (String, Option<Body<f64>>) {
    let tol = Tol::witness();
    let mut out = body.clone();
    let mut out = out;
    let inward = |f| body.get_face(f).unwrap().sense.signed(-t * unit());
    let r = match faces {
        Some([f]) => topo::replace_face_offset(&mut out, *f, inward(*f), tol, WorkAllowance::ONE).map(|_| ()),
        other => {
            let all: Vec<FaceKey> = other.map_or_else(|| body.faces().map(|(f, _)| f).collect(), |f| f.to_vec());
            let moves: Vec<_> = all.into_iter().map(|f| topo::ChartMove { faces: vec![f], distance: inward(f) }).collect();
            topo::offset_surfaces_together(&mut out, &moves, geom_core::Band::linear(tol).unwrap(), tol, WorkAllowance::ONE).map(|_| ())
        }
    };
    match r {
        Ok(()) => { let m = topo::mint_pcurves(&mut out, tol); let m = if m.is_ok() { "" } else { "UNMINTED " }; (format!("OK {m}edges-crossing={} {}", edges_crossing(&out), tier3(&out)), Some(out)) }
        Err(e) => (short(format!("ERR {e:?}")), None),
    }
}

fn shelled(body: &AtRestBody<f64>, t: f64, open: bool) -> (String, Option<AtRestBody<f64>>) {
    let end = body.faces().map(|(f, _)| f).find(|f| matches!(body.face_surface(*f), Ok(Surface::Plane { frame }) if frame.axis().z.abs() > 0.5));
    let ends: Vec<FaceKey> = if open { end.into_iter().collect() } else { vec![] };
    match topo::shell_open(body, t * unit(), &ends, Tol::witness(), WorkAllowance::ONE) {
        Ok(m) => {
            let v = topo::mass_properties(&m.body, Tol::witness(), topo::test_support::pinned_resolution(Tol::witness()))
                .map(|r| (r.enclosure.volume / unit().powi(3), r.enclosure.volume_pad / unit().powi(3)));
            (format!("OK edges-crossing={} vol={v:?}", edges_crossing(&m.body)), Some(m.body))
        }
        Err(e) => (short(format!("ERR {e:?}  SAYS {e}")).chars().take(400).collect(), None),
    }
}

/// The volume of the closed / opened shell by Steiner's formula with mitred corners.
fn want(sides: &[Side], tall: f64, t: f64) -> (f64, f64) {
    let n = 20000;
    let pts: Vec<Vec<P>> = sides.iter().map(|s| if s.deg == 1 { s.poles.clone() } else { s.offset(0.0, n) }).collect();
    let all: Vec<P> = pts.iter().flat_map(|p| p[..p.len() - 1].to_vec()).collect();
    let mut a = 0.0; let mut per = 0.0;
    for i in 0..all.len() { let (p, q) = (all[i], all[(i + 1) % all.len()]); a += 0.5 * (p.0 * q.1 - q.0 * p.1); per += (q.0 - p.0).hypot(q.1 - p.1); }
    let ang = |p: P, q: P, r: P| { let (a, b) = ((q.0 - p.0, q.1 - p.1), (r.0 - q.0, r.1 - q.1)); (a.0 * b.1 - a.1 * b.0).atan2(a.0 * b.0 + a.1 * b.1) };
    let mut bend = 0.0;
    for (i, p) in pts.iter().enumerate() {
        for w in p.windows(3) { bend += 0.5 * ang(w[0], w[1], w[2]); }
        let q = &pts[(i + 1) % pts.len()];
        bend += (0.5 * ang(p[p.len() - 2], p[p.len() - 1], q[1])).tan();
    }
    let inner = a - per * t + bend * t * t;
    (a * tall - inner * (tall - 2.0 * t), a * tall - inner * (tall - t))
}

const BULB: [P; 8] = [(2.5, 0.0), (-1.635, 1.6), (3.4, 1.6), (1.2, 4.0), (-1.2, 4.0), (-3.4, 1.6), (1.635, 1.6), (-2.5, 0.0)];
const FINGER: [P; 8] = [(2.0, 0.0), (0.9, 0.5), (0.4, 2.0), (0.25, 3.0), (-0.25, 3.0), (-0.4, 2.0), (-0.9, 0.5), (-2.0, 0.0)];

/// `poles` right to left, closed under by lines through `under`.
fn over(side: Side, under: &[P]) -> Vec<Side> {
    let (r, l) = (side.poles[0], *side.poles.last().unwrap());
    let mut c = vec![l]; c.extend(under); c.push(r);
    let mut v = vec![side];
    v.extend(c.windows(2).map(|w| Side::line(w[0], w[1])));
    v
}

fn outlines() -> Vec<(&'static str, Vec<Side>, Vec<f64>)> {
    let b = |p: &[P], d| Side::spline(p, d);
    let low = [(0.0, -2.0)];
    let mut v = vec![];
    v.push(("bulb", over(b(&BULB, 3), &low), vec![0.1, 0.19, 0.197, 0.2, 0.205, 0.21, 0.22, 0.3, -0.1]));
    // The tracker row's own body: thirteen poles, height 3 with RV_TALL=3.
    let half = [(-2.5, 0.0), (-1.6, 0.5), (-0.12, 1.0), (-0.12, 2.2), (-1.7, 2.5), (-1.9, 4.3)];
    let row: Vec<P> = half.iter().map(|&(x, y)| (-x, y)).chain([(0.0, 5.2)]).chain(half.iter().rev().copied()).collect();
    v.push(("row", over(b(&row, 3), &low), vec![0.1, 0.2, 0.22]));
    v.push(("bulb-quintic", over(b(&BULB, 5), &low), vec![0.1, 0.3, 0.6, 0.9]));
    let mut r = b(&BULB, 3); r.w = vec![1.0, 1.0, 2.0, 0.7, 0.7, 2.0, 1.0, 1.0];
    v.push(("bulb-rational", over(r, &low), vec![0.05, 0.1, 0.2, 0.3, 0.4, 0.5]));
    v.push(("finger", over(b(&FINGER, 3), &low), vec![0.1, 0.15, 0.165, 0.17, 0.18, 0.2, -0.2]));
    // S-bend: near itself across the middle, on the inside of one lobe and the outside of the other.
    let s = [(4.0, 0.0), (4.0, 2.0), (3.0, 4.0), (-2.5, 4.2), (-2.5, 2.3), (1.6, 2.3), (1.6, 0.9), (-4.0, 1.2), (-4.0, 0.0)];
    v.push(("s-bend", over(b(&s, 3), &[(0.0, -3.0)]), vec![0.1, 0.2, 0.3, 0.4, 0.5, -0.1, -0.2, -0.3, -0.4]));
    let notch: Vec<P> = BULB.iter().map(|&(x, y)| (x, -y)).collect();
    v.push(("notch", over(b(&notch, 3), &[(-6.0, 0.0), (-6.0, -6.0), (6.0, -6.0), (6.0, 0.0)]), vec![0.1, -0.1, -0.19, -0.2, -0.205, -0.22, -0.3]));
    let wave: Vec<P> = (0..40).map(|i| { let x = 4.0 - 8.0 * i as f64 / 39.0; (x, 1.0 + 0.25 * (i as f64 * 1.3).sin()) }).collect();
    v.push(("wave40", over(b(&wave, 3), &[(-3.0, -3.0), (3.0, -3.0)]), vec![0.02, 0.05, 0.1, 0.2]));
    let thin = [(1.0, 0.0), (0.5, 0.4), (0.3, 5.0), (0.3, 12.0), (-0.3, 12.0), (-0.3, 5.0), (-0.5, 0.4), (-1.0, 0.0)];
    v.push(("long-finger", over(b(&thin, 3), &[(-0.7, -2.0), (0.7, -2.0)]), vec![0.05, 0.1, 0.15, 0.2, 0.25]));
    // A neck over a long, almost parallel run, and one with 60 poles.
    let long: Vec<P> = { let mut r = vec![(2.5, 0.0), (0.0, 1.0)]; r.extend((0..8).map(|i| (0.6, 2.0 + i as f64))); r.extend([(3.0, 11.0), (2.0, 13.0)]); let l: Vec<P> = r.iter().rev().map(|&(x, y)| (-x, y)).collect(); r.extend(l); r };
    v.push(("long-neck", over(b(&long, 3), &low), vec![0.1, 0.3, 0.35, 0.4, 0.45, 0.5]));
    let fine = { let s = Side::spline(&BULB, 3); (0..60).map(|i| s.at(i as f64 / 59.0)).collect::<Vec<P>>() };
    v.push(("bulb60", over(b(&fine, 3), &low), vec![0.05, 0.1, 0.19, 0.2, 0.22, 0.3]));
    v
}

fn filter(name: &str) -> bool { std::env::var("RV_ONLY").map_or(true, |s| s.split(',').any(|x| x == name)) }

#[test]
fn doors() {
    let shells = std::env::var("RV_SHELL").is_ok();
    let back = std::env::var("RV_BACK").is_ok();
    for (name, sides, ts) in outlines() {
        if !filter(name) { continue; }
        let tall: f64 = std::env::var("RV_TALL").ok().and_then(|s| s.parse().ok()).unwrap_or(0.8);
        let made = std::panic::catch_unwind(|| prism(&sides, tall));
        let Ok((mut body, walls)) = made else { println!("{name}: NO BODY"); continue };
        let mut wall = walls[0];
        if back {
            body = read_back(&body);
            wall = body.faces().map(|(f, _)| f).find(|f| matches!(body.face_surface(*f), Ok(Surface::Nurbs(_)))).unwrap();
        }
        println!("== {name} wall {wall:?} own crossings {}", crossings(&sides[0].offset(0.0, 20000)));
        let ts = std::env::var("RV_TS").map_or(ts, |s| s.split(',').map(|x| x.parse().unwrap()).collect());
        for t in ts {
            let t: f64 = t;
            let truth = crossings(&sides[0].offset(t, 40000));
            let go = |label: &str, f: &dyn Fn() -> String| {
                let at = Instant::now();
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or("PANIC".into());
                println!("{name} t={t} true-cross={truth} {label}: {r} [{:.2}s]", at.elapsed().as_secs_f64());
            };
            go("alone", &|| offset(&body, Some(&[wall]), t).0);
            go("all", &|| offset(&body, None, t).0);
            if shells && t > 0.0 && t < 0.4 * tall {
                let (c, o) = want(&sides, tall, t);
                go("shell", &|| format!("{} want {c:.4}", shelled(&body, t, false).0));
                go("open", &|| format!("{} want {o:.4}", shelled(&body, t, true).0));
            }
        }
    }
}
include!("more.rs");
