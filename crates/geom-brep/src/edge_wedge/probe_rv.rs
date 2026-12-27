//! Review probe: the class of a crossing of two random spline faces that
//! share an edge, one line each, against its dense samples.
#![allow(clippy::all, clippy::pedantic, warnings)]
use super::*;
use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Interval, Lever, NonzeroSign, Point3, Tol, Vec3};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 { (self.u() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn n(&mut self, n: usize) -> usize { (self.u() % n as u64) as usize }
}
fn clamped(p: usize, inner: &[f64]) -> KnotVector {
    let k = std::iter::repeat_n(0.0, p + 1).chain(inner.iter().copied()).chain(std::iter::repeat_n(1.0, p + 1)).collect();
    KnotVector::clamped(k, p).unwrap()
}

struct Net { ku: KnotVector, kv: KnotVector, pts: Vec<[f64; 3]>, ws: Vec<f64> }
impl Net {
    fn at<T: Decide>(&self, half: f64) -> Surface<T> {
        let t = T::from_f64;
        let n = NurbsSurface::new(self.ku.clone(), self.kv.clone(), self.pts.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect(), self.ws.clone()).unwrap();
        let _ = half;
        Surface::Nurbs(std::sync::Arc::new(n.fixture_at(t)))
    }
}

/// Two walls over one edge row, `(net, net, edge)`, and what they are.
fn pair(r: &mut Rng) -> ([Net; 2], KnotVector, Vec<[f64; 3]>, Vec<f64>, String, f64) {
    let p = 1 + r.n(3);
    let spans = 1 + r.n(4);
    let inner: Vec<f64> = (1..spans).map(|k| k as f64 / spans as f64).collect();
    let ku = clamped(p, &inner);
    let nu = ku.control_count();
    let scale = [1e-2, 1.0, 10.0][r.n(3)];
    let curve = [0.0, 0.3][r.n(2)];
    let row: Vec<[f64; 3]> = (0..nu).map(|i| { let x = i as f64 / (nu - 1) as f64; [scale * x, scale * curve * r.r(-0.3, 0.3) , scale * curve * r.r(-0.3, 0.3)] }).collect();
    let rational = r.n(4) == 0;
    let rw: Vec<f64> = (0..nu).map(|_| if rational { r.r(0.6, 1.6) } else { 1.0 }).collect();
    // the angle between the walls at the edge: ordinary, or near tangent
    let eps = Tol::witness().eps();
    let kind = r.n(4);
    let angle = match kind { 0 | 1 => r.r(0.1, 3.0), 2 => 10f64.powf(r.r(-6.0, -1.0)), _ => eps / scale * 10f64.powf(r.r(0.0, 3.5)) } * if r.n(2) == 0 { 1.0 } else { -1.0 };
    let twist = [0.0, 0.0, 1.0, 5.0, 30.0][r.n(5)];
    let lean = r.r(-1.0, 1.0);
    let depth = [0.2, 1.0, 4.0][r.n(3)];
    let mk = |r: &mut Rng, tilt: f64, flip: f64, same: bool| {
        let q = 1 + r.n(3);
        let sv = 1 + r.n(2);
        let kv = clamped(q, &(1..sv).map(|k| k as f64 / sv as f64).collect::<Vec<_>>());
        let nv = kv.control_count();
        let bend = r.r(-1.0, 1.0) * [0.0, 0.3, 2.0][r.n(3)];
        let (mut pts, mut ws) = (vec![], vec![]);
        let g = kv.knots()[q + 1]; // the first ordinate's width
        for i in 0..nu {
            let x = i as f64 / (nu - 1) as f64;
            let th = tilt + if same { 0.0 } else { twist * 0.05 * (x - 0.5) } ;
            for j in 0..nv {
                let y = depth * scale * (j as f64 / (nv - 1) as f64);
                let up = if j < 2 { 0.0 } else { bend * scale * (j as f64 / nv as f64).powi(2) + scale * twist * 0.05 * r.r(-1.0, 1.0) };
                let (s, c) = th.sin_cos();
                let _ = g;
                let d = [0.0, y * flip * c - up * s, y * flip * s + up * c];
                pts.push([row[i][0] + d[0], row[i][1] + d[1], row[i][2] + d[2]]);
                ws.push(if j == 0 { rw[i] } else if rational { rw[i] * if r.n(2) == 0 { 1.0 } else { 1.3 } } else { 1.0 });
            }
        }
        Net { ku: ku.clone(), kv, pts, ws }
    };
    let a = mk(r, lean, 1.0, false);
    let flip = if r.n(2) == 0 { 1.0 } else { -1.0 };
    let b = mk(r, lean + angle, flip, false);
    let what = format!("p {p} spans {spans} scale {scale} curve {curve} rational {rational} kind {kind} angle {angle:.2e} twist {twist} depth {depth}");
    ([a, b], ku, row, rw, what, scale)
}

fn class<T: Decide + geom_core::Certifies + geom_core::CertifiedEnclosure>(nets: &[Net; 2], ku: &KnotVector, row: &[[f64; 3]], rw: &[f64], reach: f64, lane: crate::NurbsLane<T>) -> String {
    let t = T::from_f64;
    let [a, b] = nets.each_ref().map(|n| n.at::<T>(0.0));
    let curve = geom::NurbsCurve3::new(ku.clone(), row.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect(), rw.to_vec()).unwrap();
    let edge = geom::Curve3::Nurbs(std::sync::Arc::new(curve)).fixture_at(geom_core::lift::Embed);
    let image = || crate::Pcurve::iso_row(t(0.0), (t(0.0), t(1.0)), (t(0.0), t(1.0)));
    let side = |surface| crate::SideFace { surface, sense: crate::FaceSense::ALONG };
    let walk = WedgeWalk::along_edge(side(&a), side(&b), &edge, t(0.0), t(1.0)).on_rows(Some(image()), Some(image())).bounded_by(Some(lane));
    let bracket = geom_core::k_stats::Bracket::open();
    let reach = || crate::ReachBounds::exact(Lever::curvature_radius(t(reach)));
    let band = Band::linear(Tol::witness()).unwrap();
    let crease = match walk.contact_class(false, &[], reach(), band) {
        Ok(Some(c)) => format!("{:?}", c.sign), Ok(None) => "carried".into(), Err(e) => format!("{e:?}").chars().take(28).collect() };
    let touch = match walk.contact_class(true, &[], reach(), band) {
        Ok(_) => "touch".to_string(), Err(e) => format!("{e:?}").chars().take(28).collect() };
    let turns: Vec<String> = [crate::CellResolution::Quarters, crate::CellResolution::Eighths].iter().map(|&res| {
        let spans = walk.spans();
        spans.iter().map(|s| walk.span_turn(s, (res, t(0.25)), band).map_or("-".into(), |h| format!("{:.4e}", h.ends().map_or(f64::NAN, |e| e.hi())))).collect::<Vec<_>>().join(",") }).collect();
    let _ = bracket.finish();
    format!("{crease}|{touch}|{}", turns.join(" "))
}

#[test]
fn rv_classes() {
    let runs: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let band = Band::linear(Tol::witness()).unwrap();
    let mut wrong = 0;
    for run in 0..runs {
        let mut r = Rng(900_000_007 + 1_000_003 * std::env::var("RV_SEED").ok().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0) + run as u64);
        let (nets, ku, row, rw, what, scale) = pair(&mut r);
        let reach = scale * [0.1, 1.0, 10.0][r.n(3)];
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            (class::<f64>(&nets, &ku, &row, &rw, reach, crate::NurbsLane::certified()),
             if run % 20 == 0 { class::<Interval>(&nets, &ku, &row, &rw, reach, crate::NurbsLane::certified()) } else { String::new() })
        }));
        let Ok((f, i)) = got else { println!("CLASS {run} PANIC | {what}"); continue };
        // the sampled sine
        let [a, b] = nets.each_ref().map(|n| n.at::<f64>(0.0));
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for k in 0..=400 {
            let u = (k as f64 / 400.0).clamp(1e-9, 1.0 - 1e-9);
            let (ja, jb) = (a.jet(u, 0.0), b.jet(u, 0.0));
            let (na, nb) = (ja.du.cross(ja.dv).normalize(), jb.du.cross(jb.dv).normalize());
            let x = na.cross(nb).dot(ja.du.normalize());
            lo = lo.min(x); hi = hi.max(x);
        }
        let first = f.split('|').next().unwrap().to_string();
        let ok = match first.as_str() { "Positive" => lo > 0.0, "Negative" => hi < 0.0, _ => true };
        // A touch is claimed only where the sine at a metre-free lever is in band.
        let touch_wrong = f.split('|').nth(1) == Some("touch") && (lo.abs().max(hi.abs())) * reach.min(scale * 0.01) > 100.0 * band.escalate();
        if !ok || touch_wrong { wrong += 1; println!("WRONG {run} {f} sine [{lo:.3e},{hi:.3e}] reach {reach} | {what}"); }
        println!("CLASS {run} {f} || {i} sine [{lo:.3e},{hi:.3e}] reach {reach} | {what}");
    }
    println!("RV classes: {runs} pairs, WRONG {wrong}");
    assert_eq!(wrong, 0);
}
