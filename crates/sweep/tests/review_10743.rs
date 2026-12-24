//! Review probes for PR 10743. Each `probe_*` prints a census.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, unused)]
use core::f64::consts::*;
use geom_core::{Arc2, Ellipse2, Point2, Point3, Tol, UnitVec2, Vec2};
use profile::*;
use std::collections::BTreeMap;
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn log(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn pick<T: Copy>(&mut self, s: &[T]) -> T { s[(self.u() * s.len() as f64) as usize] }
}
fn tol() -> Tol { Tol::witness() }
fn eps() -> f64 { tol().eps() }
fn rot(v: Vec2<f64>, t: f64) -> Vec2<f64> { let (s, c) = t.sin_cos(); Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c) }
fn qt(v: Vec2<f64>) -> Vec2<f64> { Vec2::new(-v.y, v.x) }
fn draws(d: usize) -> usize { std::env::var("DRAWS").ok().and_then(|s| s.parse().ok()).unwrap_or(d) }

/// An ellipse leg, then an arc of radius rho tangent to it but for `turn`
/// (in eps over the radius), then lines home through the centre.
#[derive(Clone, Copy, Debug)]
struct Case { size: f64, g: f64, phi: f64, e0: f64, e1: f64, rho: f64, same: bool, sw: f64, turn: f64, next: Next, back: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Next { Arc, Oval(f64, f64), Line }
fn chain(c: Case) -> Vec<(Point2<f64>, Segment<f64>)> {
    let e = eps();
    let el = Ellipse2 { centre: Point2::new(0.0, 0.0), principal: UnitVec2::of_angle(c.phi), semi_u: c.size + c.g * e, semi_v: c.size, sweep: c.e1 - c.e0 };
    let on = |t: f64| el.on_phase(UnitVec2::of_angle(t));
    let (a, b) = (on(c.e0), on(c.e1));
    let (s, k) = c.e1.sin_cos();
    let u = el.principal.get();
    let v = qt(u);
    let tan = (u * (-el.semi_u * s) + v * (el.semi_v * k)).normalize();
    let tan = rot(tan, c.turn * e / c.size);
    let mid = c.phi + 0.5 * (c.e0 + c.e1);
    // inside point: on the bisector, well inside the disc sector
    let home = Point2::new(0.0, 0.0) + Vec2::new(mid.cos(), mid.sin()) * (-0.3 * c.size);
    match c.next {
        Next::Line => {
            let far = b + tan * (c.rho * c.size);
            vec![(a, Segment::Ellipse(el)), (b, Segment::Line), (far, Segment::Line), (home, Segment::Line)]
        }
        _ => {
            let n = qt(tan);
            let rho = c.rho * c.size;
            let sgn = if c.same { 1.0 } else { -1.0 };
            let (cen, seg, end);
            match c.next {
                Next::Oval(g2, ph) => {
                    // place an ellipse whose tangent at phase ph is tan
                    let (s2, k2) = ph.sin_cos();
                    let (au, bv) = (rho + g2 * e, rho);
                    let local = Vec2::new(-au * s2, bv * k2) * sgn;
                    let ang = tan.y.atan2(tan.x) - local.y.atan2(local.x);
                    let pr = UnitVec2::of_angle(ang);
                    let mk = |t: f64| pr.get() * (au * t.cos()) + qt(pr.get()) * (bv * t.sin());
                    cen = b - mk(ph);
                    let sweep = sgn * c.sw;
                    end = cen + mk(ph + sweep);
                    seg = Segment::Ellipse(Ellipse2 { centre: cen, principal: pr, semi_u: au, semi_v: bv, sweep });
                }
                _ => {
                    cen = b + n * (rho * sgn);
                    end = cen + rot(b - cen, sgn * c.sw);
                    seg = Segment::Arc(Arc2 { centre: cen, radius: rho, sweep: sgn * c.sw });
                }
            }
            vec![(a, Segment::Ellipse(el)), (b, seg), (end, Segment::Line), (home, Segment::Line)]
        }
    }
}
fn back(ch: &[(Point2<f64>, Segment<f64>)]) -> Vec<(Point2<f64>, Segment<f64>)> {
    let n = ch.len();
    (0..n).map(|i| { let k = n - 1 - i; (ch[(k + 1) % n].0, match ch[k].1 {
        Segment::Line => Segment::Line,
        Segment::Arc(a) => Segment::Arc(Arc2 { sweep: -a.sweep, ..a }),
        Segment::Ellipse(a) => Segment::Ellipse(Ellipse2 { sweep: -a.sweep, ..a }),
    }) }).collect()
}
fn valid(ch: Vec<(Point2<f64>, Segment<f64>)>) -> Result<ValidatedProfile<f64>, ProfileError> {
    Profile::new(SketchPlane::xy(), vec![RawLoop::new(ch)]).validate(tol())
}
fn key(e: &impl core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let mut k: String = s.chars().take_while(|c| *c != '{' && *c != '(').collect();
    for w in ["predicate: Some(", "gate: "] { if let Some(i) = s.find(w) { k += &s[i..].chars().take(70).collect::<String>(); break; } }
    k
}
fn draw(r: &mut Rng) -> Case {
    let e0 = r.r(-1.5, 0.5); 
    Case {
        size: r.pick(&[1.0, 1.0, 0.02, 40.0]),
        g: r.pick(&[-0.49, -0.3, -0.1, 0.1, 0.3, 0.45, 0.49, 0.0]),
        phi: r.r(0.0, TAU), e0, e1: e0 + r.r(0.4, 1.6),
        rho: if r.u() < 0.3 { 1.0 + r.pick(&[-1.0, 1.0]) * r.log(1e-6, 0.3) } else { r.log(0.01, 30.0) },
        same: r.u() < 0.6, sw: 0.0,
        turn: if r.u() < 0.5 { 0.0 } else { r.r(-0.95, 0.95) },
        next: match (r.u() * 3.0) as i32 { 0 => Next::Line, 1 => Next::Arc, _ => Next::Oval(r.r(-0.45, 0.45), r.r(-3.0, 3.0)) },
        back: r.u() < 0.5,
    }
}
fn sized(r: &mut Rng) -> Case {
    let mut c = draw(r);
    c.sw = r.r(0.15, 0.5) * (1.0 / c.rho).min(1.0) .max(0.02);
    c
}

/// Every converted leg against its control (g = 0 and the neighbour round,
/// same turn): what does the profile say?
#[test]
fn probe_joint_census() {
    let mut r = Rng(0x9e3779b97f4a7c15);
    let mut census: BTreeMap<String, (usize, Vec<Case>)> = BTreeMap::new();
    for _ in 0..draws(20000) {
        let c = sized(&mut r);
        let go = |c: Case| { let ch = chain(c); valid(if c.back { back(&ch) } else { ch }) };
        let got = go(c);
        let mut plain = c; plain.g = 0.0;
        if let Next::Oval(_, p) = c.next { plain.next = Next::Oval(0.0, p); }
        let ctl = go(plain);
        let k = |x: &Result<ValidatedProfile<f64>, ProfileError>| match x {
            Ok(v) => format!("Ok smooth={}", v.loops()[0].tangent_joints().len()), Err(e) => key(e) };
        let line = format!("got {} | control {}", k(&got), k(&ctl));
        let en = census.entry(line).or_default();
        en.0 += 1;
        if en.1.len() < 3 { en.1.push(c); }
    }
    for (k, (n, ex)) in &census { println!("{n:7} {k}"); if k.contains("got Ok") && k.contains("control Ok") || k.contains("PairUnbuilt") { continue; } for e in ex { println!("          {e:?}"); } }
}

/// `[coincidence.structural]`, EX3: a circle's arc taken where two sizes
/// typed apart read equal rests on that Zero.
#[test]
fn probe_the_circle_names_its_zero() {
    use geom_core::sym::deferred::{rests_or_why, with_deferred_session};
    use geom_core::sym::resting::Rests;
    use geom_core::{ParamSymbol, Real, Sym, SymBudget, SymRetry, SymRules};
    type S = Sym<f64>;
    for apart in [true, false] {
        with_deferred_session(SymBudget { max_terms: 512, max_degree: 128 }, SymRules::shipped(), SymRetry::none(), || {
            let p = |n: &str| S::param(ParamSymbol::new(test_utils::symbol_id(n)), 1.0);
            let (a, b) = (p("a"), if apart { p("b") } else { p("a") });
            let z = S::from_f64(0.0);
            let el = profile::ellipse(Point2::new(z, z), Vec2::new(S::from_f64(1.0), z), a, b, tol()).unwrap();
            let v = ConstructedProfile::new(SketchPlane::xy(), vec![el.loop_]).validate(tol()).unwrap();
            match v.loops()[0].segments()[0].kind {
                SegmentKind::Arc { arc, .. } => println!("sizes apart {apart}: a circle's arc, its Zeros all discharged: {:?}", rests_or_why(Rests::of_all(&arc)).is_ok()),
                _ => println!("sizes apart {apart}: ellipse"),
            }
        });
    }
}

fn dist_el(e: &Ellipse2<f64>, a: Point2<f64>, n: usize) -> Vec<Point2<f64>> { (0..=n).map(|i| e.point_from(a, i as f64 / n as f64)).collect() }
fn seg_d(p: Point2<f64>, a: Point2<f64>, b: Point2<f64>) -> f64 { let d = b - a; let t = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0); p.distance(a + d * t) }

/// Claim 1, by coordinates relative to the centre and an exact foot: the
/// circle's arc against the ellipse arc, both ways, over whole tables
/// with vertices off the ellipse, any place and size.
#[test]
fn probe_locus() {
    let e = eps();
    let mut r = Rng(0xabcdef0123456789);
    let (mut worst, mut n_round, mut kept) = ((0.0f64, String::new()), 0, 0);
    let mut hist = [0usize; 12];
    for _ in 0..draws(20000) {
        let size = r.pick(&[1.0, 0.1, 30.0, 1e3 * e, 40.0 * e, 15.0 * e]).max(12.0 * e);
        let g = r.r(-0.6, 0.6);
        let (cx, cy) = r.pick(&[(0.0, 0.0), (1.0, -2.0), (50.0, 7.0)]);
        let sweep = r.r(0.05, 6.1) * r.pick(&[1.0, -1.0]);
        let el = Ellipse2 { centre: Point2::new(cx, cy), principal: UnitVec2::of_angle(r.r(0.0, TAU)), semi_u: size + g * e, semi_v: size, sweep };
        let e0 = r.r(0.0, TAU);
        let on = |t: f64| el.on_phase(UnitVec2::of_angle(t));
        let j = |r: &mut Rng, p: Point2<f64>| if r.u() < 0.5 { p } else { let t = r.r(0.0, TAU); p + Vec2::new(t.cos(), t.sin()) * (r.r(0.0, 1.0) * e) };
        let (a, b) = (j(&mut r, on(e0)), j(&mut r, on(e0 + sweep)));
        // home by corners well off the ellipse
        let mid = Vec2::new((b - a).y, -(b - a).x);
        let home = el.centre + (a - el.centre) * 0.3 + (b - el.centre) * 0.3;
        let Ok(v) = valid(vec![(a, Segment::Ellipse(el)), (b, Segment::Line), (home, Segment::Line)]) else { kept += 1; continue };
        let lp = &v.loops()[0];
        let Some((s, k)) = lp.segments().iter().enumerate().find_map(|(k, s)| match s.kind { SegmentKind::Arc { arc, .. } => Some((arc, k)), _ => None }) else { kept += 1; continue };
        n_round += 1;
        let a2 = lp.vertices()[k];
        let fwd = a2.distance(a) <= a2.distance(b);
        let s = if fwd { s } else { Arc2 { sweep: -s.sweep, ..s } };
        let n = 64;
        let foot = el.phase_at(a).get(); let f0 = foot.y.atan2(foot.x);
        let ra = (a - s.centre).normalize();
        let (pe, pc): (Vec<_>, Vec<_>) = ((0..=n).map(|i| on(f0 + sweep * i as f64 / n as f64)).collect(), (0..=n).map(|i| s.centre + rot(ra, s.sweep * i as f64 / n as f64) * s.radius).collect());
        let same_param = pe.iter().zip(&pc).map(|(x, y)| x.distance(*y)).fold(0.0, f64::max) / e;
        hist[(same_param * 10.0).min(11.0) as usize] += 1;
        let ends = pc[n].distance(b).max(pe[n].distance(b)) / e;
        if same_param > worst.0 { worst = (same_param, format!("size {size:e} g {g} sweep {sweep} at {cx} ends {ends}")); }
    }
    println!("eps {e:e}: {n_round} round, {kept} not; worst apart {:.4} eps at {}; histogram by 0.1 eps {hist:?}", worst.0, worst.1);
}

fn bodies(v: &ValidatedProfile<f64>, size: f64, xmin: f64) -> Vec<(&'static str, Result<Vec<usize>, String>)> {
    let say = |b: &topo::Body<f64>| match topo::validate_geometric(b, tol()) { Ok(_) => Ok(vec![b.faces().count()]), Err(e) => Err(format!("TIER3 {}", key(&e))) };
    let mut out = Vec::new();
    out.push(("extrude", match sweep::extrude(v, Extrusion::Distance { depth: size, side: ExtrudeSide::Along }, tol()) { Ok(b) => say(&b.body), Err(e) => Err(key(&e)) }));
    let axis = RevolveAxis { origin: Point2::new(xmin - size, 0.0), dir: Vec2::new(0.0, 1.0) };
    out.push(("revolve", match sweep::revolve(v, axis, Revolution::Full, tol()) { Ok(b) => say(&b.body), Err(e) => Err(key(&e)) }));
    out.push(("partial", match sweep::revolve(v, axis, Revolution::Partial(1.0), tol()) { Ok(b) => say(&b.body), Err(e) => Err(key(&e)) }));
    out
}

/// Claim 2: every converted profile through extrude and revolve, beside a
/// control whose ellipses are round exactly.
#[test]
fn probe_bodies() {
    let mut r = Rng(0x0f1e2d3c4b5a6978 ^ (std::env::var("SEED").ok().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0) << 20));
    let mut census: BTreeMap<String, (usize, Vec<Case>)> = BTreeMap::new();
    for _ in 0..draws(1500) {
        let c = sized(&mut r);
        let go = |c: Case| { let ch = chain(c); let x = ch.iter().map(|p| p.0.x).fold(0.0, f64::min) - c.size * (1.2 + c.rho.min(3.0)); (valid(if c.back { back(&ch) } else { ch }), x) };
        let mut plain = c; plain.g = 0.0;
        if let Next::Oval(_, p) = c.next { plain.next = Next::Oval(0.0, p); }
        let ((Ok(got), x), (Ok(ctl), y)) = (go(c), go(plain)) else { continue };
        if got.loops()[0].segments().iter().any(|s| matches!(s.kind, SegmentKind::Ellipse { .. })) { continue }
        for ((d, g), (_, k)) in bodies(&got, c.size, x).into_iter().zip(bodies(&ctl, c.size, y)) {
            let same = match (&g, &k) { (Ok(a), Ok(b)) if a == b => "same faces", (Ok(_), Ok(_)) => "OTHER FACES", _ => "" };
            let line = format!("{d}: got {} | control {} {same}", g.as_ref().map_or_else(|e| e.clone(), |_| "Ok".into()), k.as_ref().map_or_else(|e| e.clone(), |_| "Ok".into()));
            let en = census.entry(line).or_default(); en.0 += 1; if en.1.len() < 3 { en.1.push(c); }
        }
    }
    for (k, (n, ex)) in &census { println!("{n:6} {k}"); if !(k.contains("got Ok") && k.contains("same faces")) { for e in ex { println!("          {e:?}"); } } }
}

/// The simplest case: one nearly round leg, met exactly smooth at 45
/// degrees by an ordinary arc of another radius on the same side.
#[test]
fn probe_one_leg_and_an_arc() {
    for rho in [0.2, 0.5, 0.7, 0.8, 0.9, 0.95, 0.99, 1.01, 1.05, 1.1, 1.2, 1.5, 2.0, 5.0] {
        let mut line = String::new();
        for g in [-0.49, -0.4, -0.3, -0.2, -0.1, 0.0, 0.1, 0.2, 0.3, 0.4, 0.49, 0.6, 3.0] {
            let c = Case { size: 1.0, g, phi: 0.0, e0: -0.6, e1: FRAC_PI_4, rho, same: true, sw: 0.3, turn: 0.0, next: Next::Arc, back: false };
            line += &match valid(chain(c)) { Ok(_) => " ok".to_string(), Err(e) => { let k = key(&e); if k.starts_with("EllipseP") { " ell".into() } else { format!(" [{}]", k.rsplit("::").next().unwrap().replace("\") } }", "")) } } };
        }
        println!("rho {rho}: {line}");
    }
    let c = Case { size: 1.0, g: 0.45, phi: 0.0, e0: -0.6, e1: FRAC_PI_4, rho: 1.2, same: true, sw: 0.3, turn: 0.0, next: Next::Arc, back: false };
    println!("{:?}", valid(chain(c)).map(|_| ()).map_err(|e| e.to_string()));
}

#[test]
fn probe_refusal_scan() {
    let (mut n, mut bad, mut unbuilt) = (0, 0, 0);
    let mut first: Vec<String> = vec![];
    let mut per: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..200 { let rho = 0.5 + i as f64 * 0.01; if (rho - 1.0).abs() < 0.005 { continue }
        for g in [-0.49, -0.45, -0.4, -0.3, -0.2, 0.2, 0.3, 0.4, 0.45, 0.49] { for e1 in [0.3, 0.5, FRAC_PI_4, 1.0, 1.3] { for next in [Next::Arc, Next::Oval(g, e1), Next::Oval(g, e1 + FRAC_PI_2), Next::Oval(-g, e1)] { for same in [true, false] {
            let c = Case { size: 1.0, g, phi: 0.0, e0: -0.6, e1, rho, same, sw: 0.3, turn: 0.0, next, back: false };
            n += 1;
            if let Err(e) = valid(chain(c)) { let k = key(&e); if k.starts_with("EllipseP") { unbuilt += 1; continue } bad += 1; *per.entry(format!("{k} next {}", if next == Next::Arc { "arc" } else { "oval" })).or_default() += 1; if first.len() < 6 || (next == Next::Arc && first.len() < 12) { first.push(format!("{c:?}\n     {e}")); } }
        }}}}
    }
    println!("{n} smooth joints beside a nearly round leg: {unbuilt} kept the ellipse, {bad} refused otherwise: {per:#?}"); for f in first { println!("  {f}"); }
}

/// A round leg met exactly smooth by an ordinary arc: the profile
/// validates; does it extrude? Beside it the ordinary arc in the leg's
/// place, turned at the joint by as much as the change of form turns it.
#[test]
fn probe_smooth_arc_extrudes() {
    let pull = Extrusion::Distance { depth: 1.0, side: ExtrudeSide::Along };
    let say = |ch: Vec<(Point2<f64>, Segment<f64>)>| match valid(ch) { Err(_) => "PROFILE".to_string(), Ok(v) => match sweep::extrude(&v, pull, tol()) { Ok(b) => if topo::validate_geometric(&b.body, tol()).is_ok() { "ok".into() } else { "TIER3".into() }, Err(e) => { let s = format!("{e:?}"); if s.contains("EllipseUnbuilt") { "ell".into() } else { "REFUSED".into() } } } };
    let mut told = false;
    for rho in [0.3, 0.6, 0.8, 0.9, 0.95, 1.05, 1.2, 1.5, 3.0] {
        let mut l = format!("rho {rho}:");
        for g in [0.0, 0.02, 0.1, 0.2, 0.45, -0.1, -0.45] {
            let c = Case { size: 1.0, g, phi: 0.0, e0: -0.6, e1: FRAC_PI_4, rho, same: true, sw: 0.4, turn: 0.0, next: Next::Arc, back: false };
            let a = say(chain(c));
            // the ordinary arc: g = 0, turned
            let mut o = c; o.g = 0.0; o.turn = -g;
            let mut ch = chain(o);
            if let Segment::Ellipse(e) = ch[0].1 { ch[0].1 = Segment::Arc(Arc2 { centre: e.centre, radius: 1.0, sweep: e.sweep }); }
            l += &format!("  g {g}: {a}/{}", say(ch));
            if a == "REFUSED" && !told { told = true; println!("{}", sweep::extrude(&valid(chain(c)).unwrap(), pull, tol()).err().unwrap().render(geom_brep::recourse::Reading::Build)); println!("{c:?}"); }
        }
        println!("{l}");
    }
}

/// Claim 3: the forms from every start and both ways.
#[test]
fn probe_start_and_way() {
    let mut r = Rng(0x77777777aaaaaaaa);
    let (mut n, mut differ) = (0, 0);
    for _ in 0..draws(6000) {
        let c = sized(&mut r);
        if !matches!(c.next, Next::Oval(..)) { continue }
        let ch = chain(c);
        let say = |ch: Vec<(Point2<f64>, Segment<f64>)>| match valid(ch) { Ok(v) => format!("ok {} {}", v.loops()[0].tangent_joints().len(), v.loops()[0].segments().iter().filter(|s| matches!(s.kind, SegmentKind::Arc { .. })).count()), Err(e) => key(&e) };
        let first = say(ch.clone());
        n += 1;
        let mut bad = vec![];
        for k in 0..ch.len() { for b in [false, true] {
            let mut x = if b { back(&ch) } else { ch.clone() }; x.rotate_left(k);
            let s = say(x); if s != first { bad.push(format!("start {k} back {b}: {s}")); }
        }}
        if !bad.is_empty() { differ += 1; if differ < 5 { println!("{first} but {bad:?}\n   {c:?}"); } }
    }
    println!("{n} loops with two round legs in a row, {differ} differ");
}

/// Claim 5: a recorded form over a box of the semi-axis, beside smooth lines.
#[test]
fn probe_boxes() {
    use geom_core::{Interval, Real, Decide};
    fn slot<T: Decide>(a: T) -> Profile<T> {
        let v = T::from_f64; let p = |x: f64, y: f64| Point2::new(v(x), v(y));
        let el = Ellipse2 { centre: p(0.0, 0.0), principal: UnitVec2::exact_x(), semi_u: a, semi_v: v(1.0), sweep: T::pi() };
        Profile::new(SketchPlane::<T>::xy(), vec![RawLoop::new([(p(0.0, 1.0), Segment::Ellipse(el)), (p(0.0, -1.0), Segment::Line), (p(3.0, -1.0), Segment::Line), (p(3.0, 1.0), Segment::Line)])])
    }
    let mut r = Rng(0x1357924680abcdef); let e = eps();
    let mut c: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..draws(3000) {
        let (x, y) = (r.r(-0.7, 0.7), r.r(-0.7, 0.7)); let (lo, hi) = (x.min(y), x.max(y));
        let at = r.r(lo, hi);
        let Ok((_, rec)) = slot(1.0 + at * e).validate_recording(tol()) else { *c.entry("not recorded (ellipse)".into()).or_default() += 1; continue };
        let got = slot(Interval::from_bounds(1.0 + lo * e, 1.0 + hi * e)).validate_guided(tol(), &rec);
        let all_round = lo > -0.4999 && hi < 0.4999;
        let k = format!("every member round {all_round}: {}", match got { Ok(v) => if v.loops()[0].segments().iter().any(|s| matches!(s.kind, SegmentKind::Ellipse { .. })) { "kept ellipse".into() } else { "circle".to_string() }, Err(e) => { let s = format!("{e:?}"); s.chars().take(60).collect() } });
        *c.entry(k).or_default() += 1;
    }
    println!("{c:#?}");
}

/// Claim 8: a table with round legs lifts, and what it lifts to draws the
/// same loop to a rounding.
#[test]
fn probe_lift() {
    use profile::lift::{lift_checked, LiftOutcome};
    let mut r = Rng(0x2468ace013579bdf);
    let mut c: BTreeMap<String, (usize, Vec<Case>)> = BTreeMap::new();
    for _ in 0..draws(4000) {
        let mut k = sized(&mut r);
        if let Ok(g) = std::env::var("G") { k.g = g.parse().unwrap(); }
        let ch = chain(k); let ch = if k.back { back(&ch) } else { ch };
        let table: ProfileLoop<f64> = RawLoop::new(ch.clone());
        let v = valid(ch.clone());
        let forms = |v: &Result<ValidatedProfile<f64>, ProfileError>| match v { Ok(v) => format!("ok {} smooth", v.loops()[0].tangent_joints().len()), Err(e) => key(e) };
        let say = match lift_checked(&table, tol()) {
            LiftOutcome::Lifted { program, .. } => {
                match profile::replay(&program, tol()) {
                    Ok(again) => {
                        let lp = again.clone();
                        let far = lp.vertices().iter().zip(table.vertices()).map(|(a, b)| a.distance(*b)).fold(0.0, f64::max);
                        let w = ConstructedProfile::new(SketchPlane::xy(), vec![again]).validate(tol());
                        format!("lifted, {} vertices, {}", if far <= 1e-12_f64.max(eps() * 1e-2) * k.size.max(1.0) { "same" } else { "MOVED" }, if forms(&w) == forms(&v) { format!("same answer ({})", forms(&v)) } else { format!("ANSWER {} was {}", forms(&w), forms(&v)) })
                    }
                    Err(e) => format!("REPLAY REFUSED {}", key(&e)),
                }
            }
            LiftOutcome::Mismatch { worst_abs, .. } => format!("mismatch, off by {} (table: {})", if worst_abs < eps() { "less than eps" } else { "MORE" }, forms(&v)),
            o => format!("not lifted: {} (table: {})", format!("{o:?}").chars().take(60).collect::<String>(), forms(&v)),
        };
        let en = c.entry(say).or_default(); en.0 += 1; if en.1.len() < 1 { en.1.push(k); }
    }
    for (k, (n, x)) in &c { println!("{n:6} {k}"); if !k.contains("same answer") { println!("       {:?}", x[0]); } }
}

/// Claims 2 and 10: lofts beside neighbours, and face counts through 1 of a
/// half with its chord, a half and an ordinary half on one circle, and two
/// round halves.
#[test]
fn probe_lofts_and_faces() {
    let raw = |ch: Vec<(Point2<f64>, Segment<f64>)>| -> ProfileLoop<f64> { RawLoop::new(ch) };
    let loft = |a: ProfileLoop<f64>, b: ProfileLoop<f64>| {
        let places = [0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
        match sweep::loft_body(&[vec![a], vec![b]], &places, 1, tol()) {
            Ok(l) => match topo::validate_geometric(&l.body, tol()) { Ok(_) => "sound".to_string(), Err(e) => format!("TIER3 {}", format!("{e:?}").chars().take(120).collect::<String>()) },
            Err(e) => format!("refuses: {}", e.to_string().chars().take(330).collect::<String>()),
        }
    };
    for rho in [0.3, 1.2, 3.0] { for g in [0.0, 0.02, 0.1, 0.45, -0.45] {
        let c = Case { size: 1.0, g, phi: 0.0, e0: -0.6, e1: FRAC_PI_4, rho, same: true, sw: 0.3, turn: 0.0, next: Next::Arc, back: false };
        println!("loft rho {rho} g {g}: twin sections {} | to the circle's {}", loft(raw(chain(c)), raw(chain(c))), loft(raw(chain(c)), raw(chain(Case { g: 0.0, ..c }))));
    }}
    let half = |g: f64, up: bool| { let a = 1.0 + g * eps(); (Point2::new(if up { a } else { -a }, 0.0), Segment::Ellipse(Ellipse2 { centre: Point2::new(0.0, 0.0), principal: UnitVec2::exact_x(), semi_u: a, semi_v: 1.0, sweep: PI })) };
    let arc = |g: f64| (Point2::new(-1.0 - g * eps(), 0.0), Segment::Arc(Arc2 { centre: Point2::new(0.0, 0.0), radius: 1.0 + g * eps(), sweep: PI }));
    let chord = |g: f64| (Point2::new(-1.0 - g * eps(), 0.0), Segment::Line);
    for (name, f) in [("half and chord", 0), ("half and an arc of radius a", 1), ("two halves", 2)] {
        for g in [-3.0, -0.6, -0.49, -0.1, 0.0, 0.1, 0.49, 0.6, 3.0] {
            let ch = vec![half(g, true), match f { 0 => chord(g), 1 => arc(g), _ => half(g, false) }];
            let say = match valid(ch) { Err(e) => key(&e), Ok(v) => match sweep::extrude(&v, Extrusion::Distance { depth: 1.0, side: ExtrudeSide::Along }, tol()) {
                Ok(b) => format!("{} pieces, {} faces, tier 3 {}", v.loops()[0].segments().len(), b.body.faces().count(), topo::validate_geometric(&b.body, tol()).is_ok()),
                Err(e) => format!("extrude refuses: {}", e.to_string().chars().take(200).collect::<String>()) } };
            println!("{name} g {g}: {say}");
        }
    }
}
