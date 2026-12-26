//! scratch probes
#![allow(warnings, clippy::all)]
use core::sync::atomic::Ordering::Relaxed;
use geom::NurbsSurface;
use geom_brep::{ChartAxis, SEAM_MUT, sides_apart, spline_net_closes, spline_net_opens};
use geom_core::test_support::RawEnds;
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use topo::test_support::*;

thread_local! { static TIME: std::time::Instant = std::time::Instant::now(); }
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
}
fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn env(k: &str, d: usize) -> usize { std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d) }
fn with_mut<X>(m: u8, f: impl FnOnce() -> X) -> X { let was = geom_brep_seam(); SEAM_MUT.store(m, Relaxed); let x = f(); SEAM_MUT.store(was, Relaxed); x }
fn geom_brep_seam() -> u8 { let m = SEAM_MUT.load(Relaxed); if m == 255 { env("SEAM_MUT", 0) as u8 } else { m } }
fn bound(n: &NurbsSurface<f64>, ax: ChartAxis) -> f64 { sides_apart(n, ax).unwrap().into_iter().fold(0.0, f64::max) }
fn truth(n: &NurbsSurface<f64>, ax: ChartAxis, k: usize) -> f64 {
    let (u, v) = (n.knot_values_u().domain(), n.knot_values_v().domain());
    (0..=k).map(|i| { let t = i as f64 / k as f64; match ax {
        ChartAxis::U => { let y = v.0 + (v.1 - v.0) * t; n.eval(u.0, y).distance(n.eval(u.1, y)) }
        ChartAxis::V => { let x = u.0 + (u.1 - u.0) * t; n.eval(x, v.0).distance(n.eval(x, v.1)) } } }).fold(0.0, f64::max)
}
fn net2(kv: &KnotVector, a: &[(Point3<f64>, f64)], b: &[(Point3<f64>, f64)]) -> NurbsSurface<f64> {
    NurbsSurface::new(KnotVector::unit_segment(core::num::NonZeroUsize::MIN), kv.clone(),
        a.iter().chain(b).map(|x| x.0).collect(), a.iter().chain(b).map(|x| x.1).collect()).unwrap()
}
fn knots(r: &mut R, p: usize, spans: usize) -> KnotVector {
    let mut k = vec![0.0; p + 1];
    let mut at = 0.0;
    for _ in 1..spans { at += r.r(0.05, 1.0); let m = 1 + r.n(p); k.extend(vec![at; m]); }
    at += r.r(0.05, 1.0); k.extend(vec![at; p + 1]);
    KnotVector::clamped(k, p).unwrap()
}

#[test]
fn p1_bound() {
    let mut r = R(0x1234_5678_9abc_def1);
    let mut worst = [0.0f64; 3]; let mut bad = 0; let mut badiv = 0; let mut n = 0;
    for it in 0..env("N", 3000) {
        let p = 1 + r.n(9); let spans = 1 + r.n(4);
        let kv = knots(&mut r, p, spans);
        let c = kv.control_count();
        let sp = r.r(0.0, 1.6);
        let big = 10f64.powf(r.r(-3.0, 3.0));
        let kind = r.n(4);
        let mut pt = |r: &mut R| Point3::new(big * r.r(-1., 1.), big * r.r(-1., 1.), big * r.r(-1., 1.));
        let a: Vec<_> = (0..c).map(|_| (pt(&mut r), 10f64.powf(r.r(-sp, sp)))).collect();
        let b: Vec<_> = match kind {
            0 => a.iter().map(|x| (x.0, 10f64.powf(r.r(-sp, sp)))).collect(),
            1 => a.iter().map(|_| (pt(&mut r), 10f64.powf(r.r(-sp, sp)))).collect(),
            2 => { let j = r.n(c); a.iter().enumerate().map(|(i, x)| (x.0, if i == j { x.1 * 3.0 } else { x.1 })).collect() }
            _ => { // points moved so as to undo a weight at its own middle: near closing by luck
                let j = r.n(c); let f = 10f64.powf(r.r(-1., 1.));
                let ctr = a[(j + 1) % c].0;
                a.iter().enumerate().map(|(i, x)| if i == j { (ctr + (x.0 - ctr) * (1.0 / f), x.1 * f) } else { *x }).collect() }
        };
        let net = net2(&kv, &a, &b);
        for (net, ax) in [(net.clone(), ChartAxis::U), (net.transposed(), ChartAxis::V)] {
            let t = truth(&net, ax, 1500); let bd = bound(&net, ax);
            n += 1;
            if t > bd * (1.0 + 1e-11) { bad += 1; if bad < 6 { println!("BAD p{p} spans{spans} kind{kind} t {t:e} bound {bd:e}"); } }
            if bd > 0.0 { worst[0] = worst[0].max(t / bd); }
            let iv = net.fixture_at(Interval::from_f64);
            let hi = sides_apart(&iv, ax).unwrap().into_iter().map(|x| x.hi()).fold(0.0, f64::max);
            let lo = sides_apart(&iv, ax).unwrap().into_iter().map(|x| x.lo()).fold(0.0, f64::max);
            if !(hi >= t * (1.0 - 1e-13)) || !(lo <= bd && bd <= hi) { badiv += 1; if badiv < 6 { println!("BADIV t {t:e} [{lo:e},{hi:e}] bd {bd:e}"); } }
        }
    }
    println!("P1 mut {} n {n} bad {bad} badiv {badiv} max true/bound {:.4}", geom_brep_seam(), worst[0]);
    // weights below sqrt(min subnormal), and above sqrt(max)
    let w = weighted(&barrel(1.0, 0.0), |i, j| if (i, j) == (17, 1) { 1.3 } else { 1.0 });
    for s in [1.0, 1e-140, 1e-155, 1e-160, 1e-161, 1.7e-162, 1e-163, 1e-200, 1e150, 1e155, 1e200] {
        let x = weighted(&w, |i, j| s * w.weights()[i * 3 + j]);
        println!("P8 scale {s:e} truth {:e} bound {:e} closes {}", truth(&x, ChartAxis::U, 100), bound(&x, ChartAxis::U), spline_net_closes(&x, ChartAxis::U, band()));
        let y = weighted(&w, |i, _| if i == 17 { 3.0 * s } else { s });
        println!("   proportional: truth {:e} bound {:e} closes {}", truth(&y, ChartAxis::U, 100), bound(&y, ChartAxis::U), spline_net_closes(&y, ChartAxis::U, band()));
    }
}

fn said(f: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| Err(format!("PANIC {}", e.downcast_ref::<String>().cloned().unwrap_or_default())))
}
fn finish(b: topo::Body<f64>) -> Result<(), String> { validate_completed(&b, Tol::witness()).map_err(|e| format!("{e:?}")) }
fn one(w: &NurbsSurface<f64>, ax: ChartAxis, side: bool) -> Result<(), String> {
    said(|| finish(barrel_solid_one_face(w, ax, side, Tol::witness()).map_err(|e| format!("mint {e:?}"))?))
}
fn short(e: &Result<(), String>) -> String { match e { Ok(()) => "OK".into(), Err(s) => s.chars().take(150).collect::<String>().replace('\n', " ") } }

#[test]
fn p2_torn_bodies() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut r = R(0xfeed_beef_1234_0001 ^ env("SEED", 0) as u64);
    let eps = Tol::witness().eps();
    let (mut built_torn, mut ref_sound, mut cells) = (0, 0, std::collections::BTreeMap::<String, usize>::new());
    for it in 0..env("N", 120) {
        if TIME.with(|t| t.elapsed().as_secs()) > env("SECS", 9999) as u64 { println!("stopped after {it}"); break; }
        let mut w = barrel(1.0, 0.0);
        let shape = r.n(3);
        if shape == 1 { w = w.refine_knots_v(&[0.3, 0.7]).unwrap(); }
        if shape == 2 { w = w.elevate_degree_v(1).unwrap(); }
        if shape == 3 { w = w.refine_knots_v(&[0.5, 0.5]).unwrap(); }
        let nv = w.control_counts().1; let nu = w.control_counts().0;
        let base: Vec<f64> = (0..nv).map(|_| r.r(0.5, 2.0)).collect();
        w = weighted(&w, |_, j| base[j]);
        let sound = w.clone();
        let mag = if env("NEAR", 0) == 1 { eps * 10f64.powf(r.r(-0.5, 1.3)) } else { 10f64.powf(r.r(eps.log10() - 1.0, 0.3)) };
        let kind = r.n(7);
        let row = if kind == 2 { 0 } else { nu - 1 };
        let j0 = r.n(nv);
        let c = if r.u() < 0.5 { 1.0 } else { r.r(0.3, 3.0) };
        let f: Vec<f64> = (0..nv).map(|j| c * match kind {
            0 | 2 => if j == j0 { 1.0 + mag } else { 1.0 },
            1 => 1.0 + mag * r.u(),
            3 | 6 => if j == j0 { 1.0 + mag } else { 1.0 },
            4 => if j == 0 || j == nv - 1 { 1.0 + mag } else { 1.0 },
            _ => 1.0 }).collect();
        let ws = w.weights().to_vec();
        w = weighted(&w, |i, j| ws[i * nv + j] * if i == row { f[j] } else { 1.0 });
        if kind == 3 || kind == 5 { // inner points too, rims kept
            let d = mag * 0.3; let j1 = 1 + r.n(nv - 2);
            w = w.map_points_indexed(|i, p| if i == row * nv + j1 { Point3::new(p.x - d, p.y, p.z) } else { p });
        }
        let ax = if r.u() < 0.5 { ChartAxis::U } else { ChartAxis::V }; let side = r.u() < 0.5;
        let gap = truth(&w, ChartAxis::U, 400); let bd = bound(&w, ChartAxis::U);
        let got = one(&w, ax, side); 
        let class = if gap > eps { "torn" } else if gap > 0.5 * eps { "band" } else { "whole" };
        let gk = got.is_ok();
        if class == "torn" && gk { built_torn += 1; println!("TORN BUILDS kind {kind} shape {shape} mag {mag:e} gap {gap:e} bd {bd:e}"); }
        if class == "whole" && !gk {
            let ctl = with_mut(1, || one(&w, ax, side)); let snd = one(&sound, ax, side);
            ref_sound += 1; println!("WHOLE REFUSED kind {kind} shape {shape} mag {mag:e} gap/eps {:.3} bd/eps {:.3}: {} | points-only: {} | unperturbed: {}", gap / eps, bd / eps, short(&got), short(&ctl), short(&snd)); }
        *cells.entry(format!("{class} kind{kind} built={gk}")).or_default() += 1;
    }
    println!("P2 eps {eps:e} mut {} torn built {built_torn}, whole refused {ref_sound}\n{cells:#?}", geom_brep_seam());
}

#[test]
fn p3_other_holders() {
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness(); let eps = tol.eps();
    for f in [1.0, 3.0, 1.0001, 1.0 + 100.0 * eps, 0.2] {
        let w = weighted(&barrel(1.0, 0.0), |i, j| if (i, j) == (17, 1) { f } else { 1.0 });
        let u = ChartAxis::U; let v = ChartAxis::V;
        for ax in [u, v] {
            let split = said(|| finish(barrel_solid_split_on_the_seam(&w, ax, (0.3, 0.6), tol)));
            let win = said(|| finish(barrel_solid_windowed(&w, ax, (0.3, 0.6), ((0.9, 1.1), (0.3, 0.6)), tol)));
            println!("P3 {f} {ax:?} split: {} | window: {}", short(&split), short(&win));
        }
        let across = said(|| finish(barrel_solid(&w, (0.3, 0.6), tol)));
        println!("P3 {f} across: {} ", short(&across));
    }
}

fn tear(body: &mut topo::Body<f64>, mark: f64, f: f64) -> usize {
    let n = core::cell::Cell::new(0);
    restate_geometry(body, |s, x| { if s != Stored::Surface || x != mark { return x; } n.set(n.get() + 1); if n.get() == 2 { x * f } else { x } });
    n.get()
}

#[test]
fn p4_transforms() {
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    let w = weighted(&barrel(1.0, 0.0), |i, _| if i == 17 { 1.25 } else { 1.0 });
    let body = barrel_solid_one_face(&w, ChartAxis::U, false, tol).unwrap();
    for f in [1.0, 3.0, 1.0001] {
        let mut b = body.clone(); tear(&mut b, 1.25, f);
        let mv = geom_core::RigidMotion::<f64>::half_turn_x();
        let m = topo::transform_rigid(&b, &mv);
        println!("P4 {f} rigid: {}", match m { Ok(m) => short(&finish(m)), Err(e) => format!("door {e:?}").chars().take(200).collect() });
        let rf = geom_core::Reflection::across(Point3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0), tol).unwrap();
        let m = topo::mirror_body(&b, &rf, tol);
        println!("P4 {f} mirror: {}", match m { Ok(m) => short(&finish(m)), Err(e) => format!("door {e:?}").chars().take(200).collect() });
    }
}

fn round_sig(text: &str, k: usize, only_weights: bool) -> String {
    let (mut out, mut i) = (String::new(), 0); let b = text.as_bytes();
    let data = text.find("DATA;").unwrap();
    let rs: Vec<(usize, usize)> = text.match_indices("RATIONAL_B_SPLINE_").map(|(a, _)| (a, a + text[a..].find(';').unwrap().min(text[a..].find(") REP").unwrap_or(1 << 40)))).collect();
    while i < b.len() {
        let c = b[i];
        if i > data && (c.is_ascii_digit() || (c == b'-' && b[i + 1].is_ascii_digit())) && !(b[i - 1] == b'#' || b[i - 1].is_ascii_alphanumeric() || b[i-1] == b'_') {
            let mut e = i + 1; while e < b.len() && (b[e].is_ascii_digit() || b".eE".contains(&b[e]) || (b"+-".contains(&b[e]) && b"eE".contains(&b[e - 1]))) { e += 1; }
            let t = &text[i..e];
            if t.contains('.') && (!only_weights || rs.iter().any(|&(a, b)| a < i && i < b)) { let x: f64 = t.parse().unwrap(); let y: f64 = format!("{:.*e}", k - 1, x).parse().unwrap(); 
                let mut s = format!("{y:?}"); if !s.contains('.') { s = s.replace('e', ".0e"); } out += &s.replace('e', "E"); } else { out += t; }
            i = e; } else { out.push(c as char); i += 1; }
    }
    out
}

/// a sound rational barrel posed and scaled
fn posed(r: &mut R, scale: f64, c: f64) -> (NurbsSurface<f64>, [(Point3<f64>, Vec3<f64>, Vec3<f64>); 2]) {
    let (a, b) = (r.r(0.0, 6.28), r.r(-1.0, 1.0));
    let n = Vec3::new(a.cos() * (1.0 - b * b).sqrt(), a.sin() * (1.0 - b * b).sqrt(), b);
    let h = if n.x.abs() < 0.6 { Vec3::unit_x() } else { Vec3::unit_y() };
    let x = n.cross(h); let x = x / x.norm(); let y = n.cross(x);
    let far = if r.u() < 0.5 { 0.0 } else if scale > 10.0 { scale } else { scale * 10f64.powf(r.r(0.0, 1.5)) };
    let o = Point3::new(far * r.r(-1., 1.), far * r.r(-1., 1.), far * r.r(-1., 1.));
    let ws: Vec<f64> = (0..3).map(|_| r.r(0.5, 2.0)).collect();
    let w = weighted(&barrel(1.0, 0.0), |i, j| ws[j] * if i == 17 { c } else { 1.0 });
    let w = w.map_points(|p| o + x * (p.x * scale) + y * (p.y * scale) + n * (p.z * scale));
    (w, [(o, -n, x), (o + n * scale, n, x)])
}

#[test]
fn p5_sound_poses() {
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness(); let eps = tol.eps();
    let mut r = R(0xabc_def0_1234_567 ^ env("SEED", 0) as u64);
    let mut cells = std::collections::BTreeMap::<String, usize>::new();
    for it in 0..env("N", 60) {
        let scale = [1e-3, 1.0, 3e2, 3e2][r.n(4)]; if TIME.with(|t| t.elapsed().as_secs()) > env("SECS", 9999) as u64 { println!("stopped after {it}"); break; }
        let c = [1.0, 2.0, 3.0, core::f64::consts::SQRT_2, 1.0 / 3.0, 0.1, 0.7, 1e-3][r.n(8)];
        let (w, caps) = posed(&mut r, scale, c);
        CAPS.set(Some(caps));
        let (gap, bd) = (truth(&w, ChartAxis::U, 200), bound(&w, ChartAxis::U));
        let ax = if r.u() < 0.5 { ChartAxis::U } else { ChartAxis::V }; let side = r.u() < 0.5;
        let now = one(&w, ax, side); let was = if now.is_ok() { Ok(()) } else { with_mut(1, || one(&w, ax, side)) };
        *cells.entry(format!("native scale {scale:e} was {} now {}", was.is_ok(), now.is_ok())).or_default() += 1;
        if now.is_ok() != was.is_ok() { println!("NEW native scale {scale:e} c {c} gap/eps {:.3e} bd/eps {:.3e} now {} was {}", gap / eps, bd / eps, short(&now), short(&was)); }
        if let Err(e) = &now { println!("native both refuse scale {scale:e}: {}", &e.chars().take(300).collect::<String>()); continue; }
        let body = barrel_solid_one_face(&w, ax, side, tol).unwrap();
        let text = match step_export::step_string(&finished("b", body, tol), &step_export::StepOptions::default(), tol) { Ok(t) => t, Err(e) => { println!("no export {e:?}"); continue; } };
        for (what, k, only) in [("full", 0, false), ("w6", 6, true), ("w9", 9, true), ("w12", 12, true), ("w15", 15, true), ("all9", 9, false), ("all15", 15, false)] {
            let t = if k == 0 { text.clone() } else { round_sig(&text, k, only) };
            let read = |t: &str| said(|| match import_step(t, &ImportOptions::default(), tol) { Ok(StepImport::Solid { .. }) => Ok(()), Ok(_) => Err("not solid".into()), Err(e) => Err(e.render()) });
            if r.u() < 0.55 { continue; } let now = read(&t); let was = if now.is_ok() { Ok(()) } else { with_mut(1, || read(&t)) };
            *cells.entry(format!("{what} scale {scale:e} was {} now {}", was.is_ok(), now.is_ok())).or_default() += 1;
            if now.is_err() && was.is_err() { println!("both {what} {scale:e}: {}", now.as_ref().err().unwrap().chars().skip(100).take(330).collect::<String>()); }
            if now.is_ok() != was.is_ok() {
                // the net as read
                let at = t.find("RATIONAL_B_SPLINE_SURFACE((").unwrap() + 27; let end = at + t[at..].find("))").unwrap();
                let ws: Vec<f64> = t[at..end].split(|c: char| "(), ".contains(c)).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
                let q = if ax == ChartAxis::U { w.clone() } else { w.transposed() };
                let nv = q.control_counts().1; let q = weighted(&q, |i, j| ws[i * nv + j]);
                println!("NEW {what} scale {scale:e} c {c:.4} gap/eps {:.3e} bd/eps {:.3e}: {}", truth(&q, ax, 200) / eps, bound(&q, ax) / eps, now.err().unwrap_or_default().chars().skip(150).take(260).collect::<String>());
            }
        }
        CAPS.set(None);
    }
    println!("P5 eps {eps:e}\n{cells:#?}");
}

#[test]
fn p7_knot_algebra() {
    let mut r = R(0x77_1234_abcd_0001); let eps = Tol::witness().eps();
    let mut cells = std::collections::BTreeMap::<String, (usize, f64, usize)>::new();
    for _ in 0..env("N", 300) {
        let scale = [1e-3, 1.0, 1e3][r.n(3)]; let c = [1.0, 2.0, 3.0, 0.1, 1.41421356][r.n(5)];
        let (w, _) = posed(&mut r, scale, c);
        let ops: Vec<(&str, NurbsSurface<f64>)> = vec![
            ("refine_v", w.refine_knots_v(&[0.137, 0.42, 0.42]).unwrap()), ("refine_u", w.refine_knots_u(&[0.011, 0.973, 0.5]).unwrap()),
            ("elev_v", w.elevate_degree_v(2).unwrap()), ("elev_u", w.elevate_degree_u(2).unwrap()),
            ("elev_ref", w.elevate_degree_v(1).unwrap().refine_knots_v(&[0.31]).unwrap().elevate_degree_u(1).unwrap()),
            ("rev", w.reversed_u().reversed_v().transposed().transposed()),
        ];
        for (name, x) in ops {
            let e = cells.entry(format!("{name} c{}", c != 1.0)).or_default();
            let nv = x.control_counts().1; let last = (x.control_counts().0 - 1) * nv;
            e.0 += 1; e.1 = e.1.max((0..nv).map(|j| (x.weights()[j] / x.weights()[last + j] * c - 1.0).abs()).fold(0.0, f64::max));
            if !spline_net_closes(&x, ChartAxis::U, band()) && with_mut(1, || spline_net_closes(&x, ChartAxis::U, band())) { e.2 += 1; println!("NEW open {name} scale {scale:e} bd/eps {:e}", bound(&x, ChartAxis::U) / eps); }
        }
    }
    println!("P7 eps {eps:e} (count, worst weight ratio off, newly open)\n{cells:#?}");
}

#[test]
fn p8_tiny_weights() {
    std::panic::set_hook(Box::new(|_| {}));
    for s in [1.0, 1e-140, 1e-160, 1e-161, 3e-162, 2e-162, 1.7e-162, 1e155] {
        for f in [1.0, 1.0001, 1.1, 1.3] {
            let w = weighted(&barrel(1.0, 0.0), |i, j| s * if (i, j) == (17, 1) { f } else { 1.0 });
            println!("P8 s {s:e} f {f}: gap {:e} bound {:e} -> {}", truth(&w, ChartAxis::U, 100), bound(&w, ChartAxis::U), short(&one(&w, ChartAxis::U, false)));
        }
    }
    let tol = Tol::witness();
    let w = weighted(&barrel(1.0, 0.0), |_, j| if j == 1 { 2.0 } else { 1.0 });
    let body = finished("b", barrel_solid_one_face(&w, ChartAxis::U, false, tol).unwrap(), tol);
    let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol).unwrap();
    let at = text.find("RATIONAL_B_SPLINE_SURFACE((").unwrap() + 26; let end = at + text[at..].find("))").unwrap() + 2;
    for s in [1e-160, 1e-161, 1.0] { for (m, f) in [(1.0, 1.0), (2.0, 1.2), (2.0, 2.6)] {
        let mut l = String::from("(");
        for i in 0..18 { let x = if i == 17 && m == 2.0 { f } else { 2.0 }; let z = if m == 1.0 { 2.0 } else { x }; let g = |x: f64| { let t = format!("{x:E}"); if t.contains('.') { t } else { t.replace('E', ".0E") } };
            l += &format!("({}, {}, {}){}", g(s), g(s * z), g(s), if i < 17 { "," } else { "" }); }
        l += ")";
        let t = format!("{}{}{}", &text[..at], l, &text[end..]);
        let got = said(|| match import_step(&t, &ImportOptions::default(), tol) { Ok(StepImport::Solid { .. }) => Ok(()), Ok(_) => Err("not solid".into()), Err(e) => Err(e.render()) });
        println!("P8 STEP s {s:e} last-mid {f} (m {m}): {}", short(&got));
    } }
}

/// Tears the all-ones net's weight at (last, 1) by f, after the body is built.
fn tear_ones(body: &mut topo::Body<f64>, ax: ChartAxis, f: f64) {
    let seen = core::cell::RefCell::new(Vec::new());
    restate_geometry(body, |s, x| { if s == Stored::Surface { seen.borrow_mut().push(x); } x });
    let seen = seen.into_inner();
    let (mut run, mut end) = (0, None);
    for (i, &x) in seen.iter().enumerate() { if x == 1.0 { run += 1; } else { if run >= 54 { end = Some(i); } run = 0; } }
    if run >= 54 { end = Some(seen.len()); }
    let end = end.expect("weights");
    // a following 1.0 is possible: checked by the caller's f = 1 control and by the found net
    let at = end - 54 + if ax == ChartAxis::U { 52 } else { 35 };
    let n = core::cell::Cell::new(0);
    restate_geometry(body, |s, x| { if s != Stored::Surface { return x; } let i = n.get(); n.set(i + 1); if i == at { x * f } else { x } });
    let net = body.faces().find_map(|(k, _)| match body.face_surface(k) { Ok(geom::Surface::Nurbs(n)) => Some(n.clone()), _ => None }).unwrap();
    let (cl, op) = (spline_net_closes(&net, ax, band()), spline_net_opens(&net, ax, band()));
    println!("   torn net: {ax:?} truth {:e} closes {cl} opens {op}", truth(&net, ax, 200));
}

#[test]
fn p9_holders_torn_under() {
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    let w = barrel(1.0, 0.0);
    for ax in [ChartAxis::U, ChartAxis::V] {
        for which in 3..5 {
            let build = || -> topo::Body<f64> { match which {
                0 => barrel_solid_one_face(&w, ax, false, tol).unwrap(),
                1 => barrel_solid_split_on_the_seam(&w, ax, (0.3, 0.6), tol),
                2 => barrel_solid_windowed(&w, ax, (0.3, 0.6), ((0.9, 1.1), (0.3, 0.6)), tol),
                3 => { SPLIT.set(Some((w.clone(), ax, false))); let b = std::panic::catch_unwind(|| barrel_solid_split_on_the_seam(&w, ax, (0.3, 0.6), tol)); SPLIT.set(None); b.unwrap() }
                _ => { SPLIT.set(Some((w.clone(), ax, true))); let b = std::panic::catch_unwind(|| barrel_solid_split_on_the_seam(&w, ax, (0.3, 0.6), tol)); SPLIT.set(None); b.unwrap() }
            } };
            let b = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)) { Ok(b) => b, Err(e) => { println!("P9 {which} {ax:?} builder panics {:?}", e.downcast_ref::<String>()); continue; } };
            for f in [1.0, 3.0, 1.0001] {
                let mut t = b.clone(); if f != 1.0 { tear_ones(&mut t, ax, f); }
                let at_rest = topo::validate_geometric(&t, tol).map_err(|e| format!("{e:?}"));
                let points = with_mut(1, || topo::validate_geometric(&t, tol).map_err(|e| format!("{e:?}")));
                let mut again = t.clone();
                let re = topo::mint_pcurves(&mut again, tol).map_err(|e| format!("{e:?}")).map(|_| ()).and_then(|_| finish(again));
                println!("P9 {which} {ax:?} f {f}: tier3 {} | re-minted {} | points-only tier3 {}", short(&at_rest), short(&re), short(&points));
            }
        }
    }
}
