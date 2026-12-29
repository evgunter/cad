//! Review probes of PR 12060: `probe12060 <mode> <seed> <count>`.
//! Volumes come from strips clipped by the planes, and use no kernel code.
#![allow(warnings, clippy::all, clippy::pedantic)]

use geom::{Curve3, Surface};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{ball_poled, brick, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, FaceKey};

type B = AtRestBody<f64>;
const HALF: f64 = 4.0;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T { xs[(self.u() * xs.len() as f64) as usize] }
}

#[derive(Clone, Copy, Debug)]
struct Rods { r: f64, tilt: f64, lift: f64 }
/// Everything with `n.p > h` for every plane is taken away.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pl { n: [f64; 3], h: f64 }

// ---- the reference volume ----
type Poly = Vec<(f64, f64)>;
fn clip(p: &Poly, a: f64, b: f64, c: f64) -> Poly {
    // keep a x + b z >= c
    let mut out = Vec::new();
    for i in 0..p.len() {
        let (p0, p1) = (p[i], p[(i + 1) % p.len()]);
        let (d0, d1) = (a * p0.0 + b * p0.1 - c, a * p1.0 + b * p1.1 - c);
        if d0 >= 0.0 { out.push(p0); }
        if (d0 >= 0.0) != (d1 >= 0.0) {
            let t = d0 / (d0 - d1);
            out.push((p0.0 + t * (p1.0 - p0.0), p0.1 + t * (p1.1 - p0.1)));
        }
    }
    out
}
fn area(p: &Poly) -> f64 {
    let mut s = 0.0;
    for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); s += a.0 * b.1 - b.0 * a.1; }
    0.5 * s.abs()
}
fn volume(j: Rods, removals: &[Vec<Pl>]) -> f64 {
    let half = |r: f64, y: f64| (r * r - y * y).max(0.0).sqrt();
    let (ct, st) = (j.tilt.cos(), j.tilt.sin());
    // strip 2: along (ct, st), across (-st, ct)
    let in2 = |p: &Poly, w: f64| {
        let p = clip(p, -st, ct, -w);
        let p = clip(&p, st, -ct, -w);
        let p = clip(&p, ct, st, -HALF);
        clip(&p, -ct, -st, -HALF)
    };
    let at = |y: f64| -> f64 {
        let (a, b) = (half(1.0, y), half(j.r, y - j.lift));
        let one: Poly = vec![(-a, -HALF), (a, -HALF), (a, HALF), (-a, HALF)];
        let big: Poly = vec![(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)];
        let two = in2(&big, b);
        let both = in2(&one, b);
        let mut total = 0.0;
        let k = removals.len();
        for mask in 0..(1usize << k) {
            let mut s = 1.0;
            let mut ps = [one.clone(), two.clone(), both.clone()];
            for (i, r) in removals.iter().enumerate() {
                if mask >> i & 1 == 1 {
                    s = -s;
                    for pl in r { for p in &mut ps { *p = clip(p, pl.n[0], pl.n[2], pl.h - pl.n[1] * y); } }
                }
            }
            total += s * (area(&ps[0]) + area(&ps[1]) - area(&ps[2]));
        }
        total
    };
    let mut stops = vec![-1.0f64, 1.0];
    for s in [j.lift - j.r, j.lift + j.r] { if s > -1.0 && s < 1.0 { stops.push(s); } }
    for r in removals { for p in r { if p.n[1].abs() > 0.9999 { let y = p.h / p.n[1]; if y > -1.0 && y < 1.0 { stops.push(y); } } } }
    if j.lift + j.r > 1.0 { stops.push(j.lift + j.r); }
    stops.sort_by(f64::total_cmp);
    let n = 6000;
    stops.windows(2).map(|w| {
        let (m, h) = (0.5 * (w[0] + w[1]), 0.5 * (w[1] - w[0]));
        let st = std::f64::consts::PI / n as f64;
        (0..n).map(|k| { let t = (k as f64 + 0.5) * st; at(m + h * t.cos()) * h * t.sin() * st }).sum::<f64>()
    }).sum()
}

// ---- bodies ----
fn v3(a: [f64; 3]) -> Vec3<f64> { Vec3::new(a[0], a[1], a[2]) }
fn place(b: &Body<f64>, m: &Affine3<f64>, tol: Tol) -> Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol)).expect("placed")
}
fn rod(r: f64, tol: Tol) -> Body<f64> {
    prism_at(vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)], -HALF, 2.0 * HALF, tol)
}
fn fin(b: Body<f64>, tol: Tol) -> Result<B, String> {
    topo::finish(topo::Built::of(b), tol).map_err(|e| short(&e))
}
fn short<E: std::fmt::Debug>(e: &E) -> String {
    let s = format!("{e:?}");
    let s: String = s.chars().filter(|c| !c.is_ascii_digit()).collect();
    s.replace("EdgeKey(v)", "e").chars().take(110).collect()
}
fn kept(r: topo::BooleanResult<f64>, tol: Tol) -> Result<B, String> {
    fin((*r.body().ok_or("empty")?.body).clone(), tol)
}
fn joint(j: Rods, tol: Tol) -> Result<B, String> {
    let lean = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), std::f64::consts::FRAC_PI_2 - j.tilt);
    let up = Affine3::translation(Vec3::new(0.0, j.lift, 0.0));
    let two = place(&place(&rod(j.r, tol), &lean, tol), &up, tol);
    kept(topo::union(&fin(rod(1.0, tol), tol)?, &fin(two, tol)?, tol).map_err(|e| short(&e))?, tol)
}
/// The slab that a plane takes away.
fn past(p: Pl, tol: Tol) -> Result<B, String> {
    let b = brick::<f64>((-9.0, 9.0), (0.0, 12.0), (-9.0, 9.0), tol);
    let y = Vec3::unit_y();
    let n = v3(p.n);
    let ax = y.cross(n);
    let b = if ax.norm() < 1e-14 {
        if n.y > 0.0 { b } else { place(&b, &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), std::f64::consts::PI), tol) }
    } else {
        place(&b, &Affine3::rotation_about_axis(Point3::origin(), ax.normalize(), ax.norm().atan2(y.dot(n))), tol)
    };
    fin(place(&b, &Affine3::translation(n * p.h), tol), tol)
}
fn cut(b: &B, r: &[Pl], tol: Tol) -> Result<B, String> {
    let mut tool = past(r[0], tol)?;
    for p in &r[1..] {
        tool = kept(topo::intersect(&tool, &past(*p, tol)?, tol).map_err(|e| short(&e))?, tol)?;
    }
    kept(topo::subtract(b, &tool, tol).map_err(|e| short(&e))?, tol)
}
fn flat(b: &Body<f64>, p: Pl) -> Vec<FaceKey> {
    b.faces().map(|(f, _)| f).filter(|&f| match b.face_surface(f) {
        Ok(Surface::Plane { frame, .. }) => {
            frame.axis().dot(v3(p.n)).abs() > 1.0 - 1e-9 && ((frame.origin() - Point3::origin()).dot(v3(p.n)) - p.h).abs() < 1e-6
        }
        _ => false,
    }).collect()
}
/// The door; `Err(("door"|"finish"), words)`.
fn push(b: &B, p: Pl, d: f64, tol: Tol) -> Result<B, (&'static str, String)> {
    let mut m = (**b).clone();
    let f = flat(&m, p);
    if f.is_empty() { return Err(("no face", String::new())); }
    match catch_unwind(AssertUnwindSafe(|| topo::replace_faces_offset(&mut m, &f, d, tol, WorkAllowance::ONE).map(|_| ()))) {
        Err(_) => return Err(("PANIC", "door".into())),
        Ok(Err(e)) => return Err(("door", short(&e))),
        Ok(Ok(())) => {}
    }
    match catch_unwind(AssertUnwindSafe(|| fin(m, tol))) {
        Err(_) => Err(("PANIC", "finish".into())),
        Ok(r) => r.map_err(|e| ("NOT AT REST", e)),
    }
}
/// Whether an outward push's body, cut at the old plane, is the old body.
fn extends(m: &B, old: &B, p: Pl, tol: Tol) -> Option<bool> {
    let back = cut(m, &[p], tol).ok()?;
    Some((vol(&back, tol).0 - vol(old, tol).0).abs() < 3e-7 && census(&back) == census(old))
}
fn vol(b: &B, tol: Tol) -> (f64, f64) {
    let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).expect("measures").enclosure;
    (m.volume, m.volume_pad)
}
fn arcs(b: &Body<f64>) -> Vec<(char, f64, f64, f64)> {
    let mut v: Vec<_> = b.edge_views().filter_map(|e| {
        let c = e.certified()?;
        let k = match c.stored_carrier().curve() { Curve3::Periodic(_) => 'P', Curve3::Nurbs(_) => 'N', _ => return None };
        let (a, b) = c.params();
        Some((k, a, b, c.stored_carrier().curve().period().map_or(0.0, |p| p.length())))
    }).collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
    v
}
fn census(b: &Body<f64>) -> (usize, usize, usize) { (b.vertices().count(), b.edges().count(), b.faces().count()) }

static TOPS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
type Tally = BTreeMap<String, (usize, f64)>;
fn note(t: &mut Tally, k: String, off: f64) { let e = t.entry(k).or_default(); e.0 += 1; e.1 = e.1.max(off); }

fn judge(b: &B, want: f64, tol: Tol) -> (bool, f64) {
    let (v, pad) = vol(b, tol);
    ((v - want).abs() <= pad + 3e-6, (v - want).abs())
}
fn unit(a: [f64; 3]) -> [f64; 3] { let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt(); [a[0] / l, a[1] / l, a[2] / l] }

fn some_rods(g: &mut Rng) -> Rods {
    Rods { r: g.pick(&[0.3, 0.5, 0.8, 0.95, 0.99]), tilt: g.pick(&[0.0, 0.3, 0.7, 1.0]), lift: g.pick(&[0.0, 0.004, 0.15, 0.45, 0.7]) }
}

/// Random flats, square, leaning a little, and leaning a lot; moved once and moved on.
fn tilted(seed: u64, count: usize, tol: Tol) {
    let mut t = Tally::new();
    for i in 0..count {
        if std::env::var("ONLY").is_ok_and(|v| v.parse() != Ok(i)) { continue }
        let mut g = Rng(seed.wrapping_mul(1_000_003).wrapping_add(i as u64));
        let j = some_rods(&mut g);
        let lean = g.pick(&[0.0, 0.05, 0.3, 1.0, 3.0]);
        let base = g.pick(&[[0.0, 1.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]);
        let (j, base, lean) = if TOPS.load(std::sync::atomic::Ordering::Relaxed) {
            (Rods { r: g.pick(&[0.3, 0.5, 0.8, 0.9, 0.97, 0.99, 0.999]), tilt: g.pick(&[0.0, 0.05, 0.3]), lift: g.pick(&[0.0, 0.01, 0.1]) }, g.pick(&[[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]]), g.pick(&[0.0, 0.05, 0.15]))
        } else { (j, base, lean) };
        let n = unit([base[0] + lean * g.r(-1.0, 1.0), base[1] + lean * g.r(-1.0, 1.0), base[2] + lean * g.r(-1.0, 1.0)]);
        let p = if TOPS.load(std::sync::atomic::Ordering::Relaxed) { let c = (1.0 - j.r * j.r).sqrt(); Pl { n, h: g.pick(&[1.0, -1.0]) * g.r(c - 0.1, 1.05) } } else { Pl { n, h: g.r(-0.95, 1.05) } };
        let what = format!("#{i} {j:?} {p:?}");
        let Ok(whole) = joint(j, tol) else { note(&mut t, "joint not built".into(), 0.0); continue };
        let body = match cut(&whole, &[p], tol) { Ok(b) => b, Err(e) => { note(&mut t, "cut not built".into(), 0.0); continue } };
        let (ok, off) = judge(&body, volume(j, &[vec![p]]), tol);
        if !ok { println!("CUT WRONG {what} {off:e}"); continue }
        if !arcs(&body).iter().any(|a| a.0 == 'P') { note(&mut t, "no loop".into(), 0.0); continue }
        for _ in 0..4 {
            let d = g.r(-1.0, 1.0) * g.pick(&[0.02, 0.1, 0.4, 0.8]);
            let q = Pl { h: p.h + d, ..p };
            let dir = if d > 0.0 { "out" } else { "in" };
            match push(&body, p, d, tol) {
                Err((k, e)) => {
                    note(&mut t, format!("{dir} {k} {}", e.chars().take(70).collect::<String>()), 0.0);
                    println!("ROW {i} {d:.6} {dir} {k} {e}");
                    // is the direct body one of the same shape?
                    if k == "door" || k == "PANIC" || k == "NOT AT REST" {
                        if let Ok(c) = cut(&whole, &[q], tol) {
                            let same = census(&c) == census(&body) && arcs(&c).len() == arcs(&body).len();
                            if same { note(&mut t, format!("{dir} REFUSED THOUGH SAME CENSUS {}", e.chars().take(70).collect::<String>()), 0.0); println!("SAMECENSUS {what} d {d}: {e}"); }
                        }
                    }
                }
                Ok(b) => {
                    let (ok, off) = judge(&b, volume(j, &[vec![q]]), tol);
                    let mut ok = ok;
                    if !ok && d > 0.0 { if let Some(w) = extends(&b, &body, p, tol) { ok = w; note(&mut t, format!("{dir} another extension, cut back gives the old={w}"), off); } }
                    let nets = arcs(&b).iter().any(|a| a.0 == 'N');
                    note(&mut t, format!("{dir} ok={ok} nets={nets}"), off);
                    println!("ROW {i} {d:.6} {dir} ok {:.9}", vol(&b, tol).0);
                    if !ok { println!("WRONG {what} d {d} off {off:e} census {:?} from {:?}", census(&b), census(&body)); }
                    if let Ok(c) = cut(&whole, &[q], tol) {
                        if census(&c) != census(&b) { note(&mut t, format!("{dir} census differs"), off); println!("CENSUS {what} d {d}: moved {:?} cut {:?}", census(&b), census(&c)); }
                    }
                    // on, and to a second place
                    let d2 = g.r(-1.0, 1.0) * 0.5;
                    let q2 = Pl { h: q.h + d2, ..p };
                    let two = push(&b, q, d2, tol);
                    let one = push(&body, p, d + d2, tol);
                    match (&two, &one) {
                        (Ok(a), Ok(c)) => {
                            let (ok, off) = judge(a, volume(j, &[vec![q2]]), tol);
                            let (x, y) = (arcs(a), arcs(c));
                            let far = x.iter().zip(&y).fold(0.0f64, |m, (p, q)| m.max((p.1 - q.1).abs()).max((p.2 - q.2).abs()));
                            let same = x.len() == y.len() && far < 1e-6;
                            note(&mut t, format!("two steps ok={ok} spans same={same}"), off.max(far));
                            if !ok || !same { println!("TWO {what} d {d} d2 {d2} off {off:e} {x:?} {y:?}"); }
                        }
                        (Err(e), Ok(_)) => { note(&mut t, format!("two steps refuse, one serves: {} {}", e.0, e.1.chars().take(60).collect::<String>()), 0.0); println!("TWOREF {what} d {d} d2 {d2} {e:?}"); }
                        (Ok(_), Err(e)) => { note(&mut t, format!("one step refuses, two serve: {} {}", e.0, e.1.chars().take(60).collect::<String>()), 0.0); println!("ONEREF {what} d {d} d2 {d2} {e:?}"); }
                        _ => note(&mut t, "both ways refuse".into(), 0.0),
                    }
                }
            }
        }
    }
    show(&t);
}
fn show(t: &Tally) { for (k, (n, o)) in t { println!("SUM {n:5}  {k}  ({o:.1e})"); } }

/// A notch of two planes, or a body cut by two: each plane moved.
fn notch(seed: u64, count: usize, tol: Tol) {
    let mut t = Tally::new();
    for i in 0..count {
        if std::env::var("ONLY").is_ok_and(|v| v.parse() != Ok(i)) { continue }
        let mut g = Rng(seed.wrapping_mul(7_000_003).wrapping_add(i as u64));
        let j = Rods { r: g.pick(&[0.3, 0.5, 0.8]), tilt: g.pick(&[0.0, 0.3, 0.7]), lift: g.pick(&[0.0, 0.15, 0.45]) };
        let two_cuts = g.u() < 0.5;
        let a = Pl { n: [0.0, 1.0, 0.0], h: j.lift + j.r * g.r(-0.9, 0.9) };
        let b = Pl { n: unit([g.r(-0.3, 0.3), g.r(-0.3, 0.3), g.pick(&[-1.0, 1.0])]), h: j.r * g.r(-0.9, 0.9) };
        let rem = |a: Pl, b: Pl| if two_cuts { vec![vec![a], vec![b]] } else { vec![vec![a, b]] };
        let Ok(whole) = joint(j, tol) else { continue };
        let build = |a: Pl, b: Pl| rem(a, b).iter().try_fold(whole.clone(), |w, r| cut(&w, r, tol));
        let Ok(body) = build(a, b) else { note(&mut t, "not built".into(), 0.0); continue };
        let what = format!("#{i} {} {j:?} a {:?} b {:?}", if two_cuts { "two cuts" } else { "notch" }, a, b);
        let (ok, off) = judge(&body, volume(j, &rem(a, b)), tol);
        if !ok { println!("CUT WRONG {what} {off:e}"); continue }
        if !arcs(&body).iter().any(|a| a.0 == 'P') { note(&mut t, "no loop".into(), 0.0); continue }
        for _ in 0..6 {
            let which = g.u() < 0.5;
            let d = g.r(-1.0, 1.0) * g.pick(&[0.05, 0.3, 0.9]);
            let (p, a2, b2) = if which { (a, Pl { h: a.h + d, ..a }, b) } else { (b, a, Pl { h: b.h + d, ..b }) };
            let tag = format!("{} {}", if two_cuts { "cuts" } else { "notch" }, if d > 0.0 { "out" } else { "in" });
            match push(&body, p, d, tol) {
                Err((k, e)) => {
                    note(&mut t, format!("{tag} {k} {}", e.chars().take(90).collect::<String>()), 0.0);
                    println!("ROW {i} {d:.6} {tag} {k} {e}");
                    if e.contains("ReanchorCollapse") || e.contains("MovedCornersPass") || k != "door" { println!("GUARD {what} which {which} d {d}: {k} {e}\n   arcs {:?}", arcs(&body)); }
                    if let Ok(c) = build(a2, b2) {
                        if census(&c) == census(&body) && arcs(&c).len() == arcs(&body).len() { note(&mut t, format!("{tag} REFUSED THOUGH SAME CENSUS {}", e.chars().take(70).collect::<String>()), 0.0); println!("SAMECENSUS {what} which {which} d {d}: {e}"); }
                    }
                }
                Ok(m) => {
                    let (ok, off) = judge(&m, volume(j, &rem(a2, b2)), tol);
                    note(&mut t, format!("{tag} ok={ok}"), off);
                    println!("ROW {i} {d:.6} {tag} ok {:.9}", vol(&m, tol).0);
                    let mut ok = ok;
                    if !ok && d > 0.0 { if let Some(w) = extends(&m, &body, p, tol) { ok = w; note(&mut t, format!("{tag} another extension, cut back gives the old={w}"), off); } }
                    if !ok { println!("WRONG {what} which {which} d {d} off {off:e} {:?} {:?}", arcs(&body), arcs(&m)); }
                    for a in arcs(&m) { if a.0 == 'P' && !(a.2 > a.1 && a.2 - a.1 <= a.3 + 1e-9) { println!("SPAN {what} {a:?}"); } }
                }
            }
        }
    }
    show(&t);
}

fn read_back(b: &B, tol: Tol) -> Result<B, String> {
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol).map_err(|e| format!("export {}", short(&e)))?;
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
        Ok(step_import::StepImport::Solid { body, .. }) => Ok(body),
        Ok(o) => Err("no solid".into()),
        Err(e) => Err(format!("import {}", e.render().chars().take(120).collect::<String>())),
    }
}

/// `one <1|2: cuts, 3: notch> 0 r tilt lift ax ay az ah [bx by bz bh] which d`, told in full.
fn one(shape: usize, a: &[String], tol: Tol) {
    let v: Vec<f64> = a.iter().map(|x| x.parse().unwrap()).collect();
    let j = Rods { r: v[0], tilt: v[1], lift: v[2] };
    let pa = Pl { n: unit([v[3], v[4], v[5]]), h: v[6] };
    let (rest, pb) = if shape == 1 { (&v[7..], None) } else { (&v[11..], Some(Pl { n: unit([v[7], v[8], v[9]]), h: v[10] })) };
    let rem = |a: Pl, b: Option<Pl>| match (b, shape) { (None, _) => vec![vec![a]], (Some(b), 3) => vec![vec![a, b]], (Some(b), _) => vec![vec![a], vec![b]] };
    let whole = joint(j, tol).unwrap();
    let build = |r: &[Vec<Pl>]| r.iter().try_fold(whole.clone(), |w, r| cut(&w, r, tol));
    let body = build(&rem(pa, pb)).unwrap();
    println!("body {:?} arcs {:?} vol {:?} want {}", census(&body), arcs(&body), vol(&body, tol), volume(j, &rem(pa, pb)));
    for d in &rest[1..] {
        let (p, a2, b2) = if rest[0] == 0.0 { (pa, Pl { h: pa.h + d, ..pa }, pb) } else { let b = pb.unwrap(); (b, pa, Some(Pl { h: b.h + d, ..b })) };
        let want = volume(j, &rem(a2, b2));
        match build(&rem(a2, b2)) { Ok(c) => println!("d {d}: direct {:?} arcs {:?} vol {} want {want}", census(&c), arcs(&c), vol(&c, tol).0), Err(e) => println!("d {d}: direct {e}") }
        let mut m = (*body).clone();
        let f = flat(&m, p);
        match topo::replace_faces_offset(&mut m, &f, *d, tol, WorkAllowance::ONE) {
            Err(e) => println!("  door: {e}\n  {e:?}"),
            Ok(_) => match fin(m, tol) { Err(e) => println!("  NOT AT REST {e}"), Ok(m) => println!("  moved {:?} arcs {:?} vol {:?}", census(&m), arcs(&m), vol(&m, tol)) },
        }
    }
}

/// Small moves, at places round the loop, a knot and the seam of its opening among them.
fn small(tol: Tol) {
    let mut t = Tally::new();
    let e = tol.eps();
    for j in [Rods { r: 0.5, tilt: 0.0, lift: 0.0 }, Rods { r: 0.8, tilt: 0.3, lift: 0.45 }] {
        let whole = joint(j, tol).unwrap();
        for h in [-0.3, 0.0, 0.1, 0.25, 0.49, 0.499999] {
            let p = Pl { n: [0.0, 1.0, 0.0], h: j.lift + h };
            let Ok(b) = cut(&whole, &[p], tol) else { continue };
            for k in [0.3, 3.0, 10.0, 30.0, 100.0, 1e3, 1e4, 1e5] { for s in [1.0, -1.0] {
                let d = s * k * e;
                let a0 = arcs(&b);
                match push(&b, p, d, tol) {
                    Ok(m) => { let (ok, off) = judge(&m, volume(j, &[vec![Pl { h: p.h + d, ..p }]]), tol);
                        let a1 = arcs(&m);
                        let far = a0.iter().zip(&a1).fold(0.0f64, |m, (p, q)| m.max((p.1 - q.1).abs()).max((p.2 - q.2).abs()));
                        note(&mut t, format!("{k:e} eps ok={ok}"), far); }
                    Err(x) => note(&mut t, format!("{k:e} eps {} {}", x.0, x.1), 0.0),
                }
            } }
        }
    }
    show(&t);
}

/// A chain of moves on one flat; after each, the single step's body, its mesh, and every reader.
fn chain(seed: u64, count: usize, tol: Tol) {
    let mut t = Tally::new();
    for i in 0..count {
        if std::env::var("ONLY").is_ok_and(|v| v.parse() != Ok(i)) { continue }
        let mut g = Rng(seed.wrapping_mul(9_000_011).wrapping_add(i as u64));
        let mut j = some_rods(&mut g);
        if j.r > 0.96 { j.r = 0.6; }
        let lean = g.pick(&[0.0, 0.0, 0.2]);
        let n = unit([lean * g.r(-1.0, 1.0), 1.0, lean * g.r(-1.0, 1.0)]);
        let start = j.lift + j.r * g.r(-0.8, 0.9);
        let p0 = Pl { n, h: start };
        let what = format!("#{i} {j:?} {p0:?}");
        let Ok(whole) = joint(j, tol) else { continue };
        let Ok(first) = cut(&whole, &[p0], tol) else { note(&mut t, "not built".into(), 0.0); continue };
        if !arcs(&first).iter().any(|a| a.0 == 'P') { continue }
        let (mut b, mut h) = (first.clone(), start);
        for step in 0..8 {
            let to = j.lift + j.r * g.r(-0.95, 0.99);
            let next = push(&b, Pl { n, h }, to - h, tol);
            let once = push(&first, p0, to - start, tol);
            match (next, once) {
                (Ok(m), Ok(o)) => {
                    let (ok, off) = judge(&m, volume(j, &[vec![Pl { n, h: to }]]), tol);
                    let (x, y) = (arcs(&m), arcs(&o));
                    let far = x.iter().zip(&y).fold(0.0f64, |m, (p, q)| m.max((p.1 - q.1).abs()).max((p.2 - q.2).abs()));
                    let same = x.len() == y.len() && far < 1e-6;
                    note(&mut t, format!("chain ok={ok} same={same}"), off.max(far));
                    if !ok || !same { println!("CHAIN {what} step {step} to {to} {x:?} {y:?}"); }
                    b = m; h = to;
                }
                (Err(e), Ok(_)) => { note(&mut t, format!("chain refuses, single serves {} {}", e.0, e.1.chars().take(60).collect::<String>()), 0.0); println!("CHREF {what} {h} to {to} {e:?}"); }
                (Ok(_), Err(e)) => note(&mut t, format!("single refuses, chain serves {} {}", e.0, e.1.chars().take(60).collect::<String>()), 0.0),
                (Err(e), Err(_)) => note(&mut t, "both refuse".into(), 0.0),
            }
        }
        if h == start { continue }
        // The readers, on the moved body against the body cut there.
        let Ok(direct) = cut(&whole, &[Pl { n, h }], tol) else { note(&mut t, "no direct".into(), 0.0); continue };
        let want = volume(j, &[vec![Pl { n, h }]]);
        let mut both = |name: &str, f: &dyn Fn(&B) -> Result<f64, String>| {
            let go = |b: &B| catch_unwind(AssertUnwindSafe(|| f(b))).unwrap_or_else(|_| Err("PANIC".into()));
            match (go(&b), go(&direct)) {
                (Ok(x), Ok(y)) => { let ok = (x - y).abs() < 2e-6 * x.abs().max(1.0); note(&mut t, format!("reader {name} alike={ok}"), (x - y).abs()); if !ok { println!("READER {name} {what} at {h}: moved {x} direct {y}"); } }
                (Err(x), Err(y)) => note(&mut t, format!("reader {name} both refuse"), 0.0),
                (x, y) => { note(&mut t, format!("reader {name} moved {} direct {}", if x.is_ok() { "ok" } else { "REFUSES" }, if y.is_ok() { "ok" } else { "refuses" }), 0.0); println!("READER {name} {what} at {h}: moved {x:?} direct {y:?} {:?}", arcs(&b)); }
            }
        };
        both("mesh", &|b| { let m = mesh::tessellate(b, 1e-2, tol).map_err(|e| short(&e))?; mesh::validate::check_mesh(&m).map_err(|e| short(&e))?; let a = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure.surface_area; mesh::validate::check_volume(&m, want, a, 1e-2).map_err(|e| short(&e))?; Ok(1.0) });
        let q = Pl { n: unit([0.2, 0.3, 1.0]), h: 0.1 };
        both("cut across", &|b| Ok(vol(&cut(b, &[q], tol)?, tol).0));
        both("cut lower", &|b| Ok(vol(&cut(b, &[Pl { n, h: h - 0.2 * j.r }], tol)?, tol).0));
        both("union brick", &|b| { let br = fin(brick((-0.6, 0.6), (h - 0.3, h + 0.4), (-0.7, 0.2), tol), tol)?; Ok(vol(&kept(topo::union(b, &br, tol).map_err(|e| short(&e))?, tol)?, tol).0) });
        both("turned, moved", &|b| {
            let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, 0.5, 0.8).normalize(), 1.1);
            let turned = fin(place(b, &m, tol), tol)?;
            let nn = m.linear * v3(n);
            let p = Pl { n: [nn.x, nn.y, nn.z], h };
            Ok(vol(&push(&turned, p, 0.05 * j.r, tol).map_err(|e| format!("{e:?}"))?, tol).0)
        });
        both("mirrored, moved", &|b| {
            let r = geom_core::Reflection::across(Point3::origin(), Vec3::unit_z(), tol).unwrap();
            let m = fin(topo::mirror_body(b, &r, tol).map_err(|e| short(&e))?, tol)?;
            Ok(vol(&push(&m, Pl { n: [n[0], n[1], -n[2]], h }, 0.05 * j.r, tol).map_err(|e| format!("{e:?}"))?, tol).0)
        });
        both("shell", &|b| { let s = topo::shell(b, 0.02, tol, WorkAllowance::ONE).map_err(|e| short(&e))?; Ok(vol(&s.body, tol).0) });
        both("step", &|b| Ok(vol(&read_back(b, tol)?, tol).0));
        both("step then in", &|b| Ok(vol(&push(&read_back(b, tol)?, Pl { n, h }, -0.1 * j.r, tol).map_err(|e| format!("{e:?}"))?, tol).0));
        both("step then out", &|b| Ok(vol(&push(&read_back(b, tol)?, Pl { n, h }, 0.05 * j.r, tol).map_err(|e| format!("{e:?}"))?, tol).0));
        both("step twice", &|b| Ok(vol(&read_back(&read_back(b, tol)?, tol)?, tol).0));
    }
    show(&t);
}

/// A cone, a ball or a ring... joined to a rod, against the body cut there.
fn others(seed: u64, count: usize, tol: Tol) {
    let mut t = Tally::new();
    for i in 0..count {
        if std::env::var("ONLY").is_ok_and(|v| v.parse() != Ok(i)) { continue }
        let mut g = Rng(seed.wrapping_mul(5_000_011).wrapping_add(i as u64));
        let kind = g.pick(&["cone", "ball"]);
        let r = g.pick(&[0.2, 0.35, 0.5]);
        let first = match kind {
            // about y, and turned to stand along z
            "cone" => {
                let b = revolved_about_y(vec![(Point2::new(0.0, -2.0), 0.0), (Point2::new(1.4, -2.0), 0.0), (Point2::new(0.4, 2.0), 0.0), (Point2::new(0.0, 2.0), 0.0)], sweep::Revolution::Full, tol);
                if g.u() < 0.5 { b } else { place(&b, &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), std::f64::consts::FRAC_PI_2), tol) }
            }
            _ => ball_poled(1.0, Vec3::new(0.0, 0.0, 0.0), g.pick(&[Vec3::unit_y(), Vec3::unit_z()]), tol),
        };
        let lean = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), std::f64::consts::FRAC_PI_2 - g.pick(&[0.0, 0.4]));
        let up = Affine3::translation(Vec3::new(0.0, g.pick(&[0.0, 0.2, 0.45]), g.pick(&[0.0, 0.25])));
        let second = place(&place(&rod(r, tol), &lean, tol), &up, tol);
        let lift = up.translation.y;
        let whole = match (|| kept(topo::union(&fin(first, tol)?, &fin(second, tol)?, tol).map_err(|e| short(&e))?, tol))() { Ok(w) => w, Err(e) => { note(&mut t, format!("{kind} not joined {e}"), 0.0); continue } };
        let k = g.pick(&[0.0, 0.0, 0.3, 1.0]);
        let p = Pl { n: unit([k * g.r(-1.0, 1.0), 1.0, k * g.r(-1.0, 1.0)]), h: lift + r * g.r(-0.9, 0.95) };
        let what = format!("#{i} {kind} r {r} lift {lift} {p:?}");
        let Ok(body) = cut(&whole, &[p], tol) else { note(&mut t, format!("{kind} not cut"), 0.0); continue };
        if !arcs(&body).iter().any(|a| a.0 == 'P') { note(&mut t, format!("{kind} no loop"), 0.0); continue }
        for _ in 0..5 {
            let d = r * g.r(-1.0, 1.0) * g.pick(&[0.1, 0.5, 1.5]);
            let q = Pl { h: p.h + d, ..p };
            let dir = if d > 0.0 { "out" } else { "in" };
            let direct = cut(&whole, &[q], tol);
            match (push(&body, p, d, tol), &direct) {
                (Ok(m), Ok(c)) => {
                    let off = (vol(&m, tol).0 - vol(c, tol).0).abs();
                    let ok = off < 3e-7;
                    note(&mut t, format!("{kind} {dir} ok={ok} census={}", census(&m) == census(c)), off);
                    println!("ROW {i} {d:.6} {kind} {dir} ok {:.9}", vol(&m, tol).0);
                    if !ok { println!("WRONG {what} d {d} {off:e} moved {:?} {:?} direct {:?} {:?} extension of the old: {:?}", census(&m), arcs(&m), census(c), arcs(c), extends(&m, &body, p, tol)); }
                    let back = push(&m, q, -1.4 * d, tol);
                    let one = push(&body, p, -0.4 * d, tol);
                    match (back, one) {
                        (Ok(a), Ok(b)) => { let off = (vol(&a, tol).0 - vol(&b, tol).0).abs(); note(&mut t, format!("{kind} back alike={}", off < 1e-7), off); }
                        (Err(e), Ok(_)) => { note(&mut t, format!("{kind} back refuses {}", e.1.chars().take(70).collect::<String>()), 0.0); println!("BACKREF {what} d {d} {e:?}"); }
                        _ => {}
                    }
                }
                (Ok(m), Err(e)) => note(&mut t, format!("{kind} {dir} served, no direct"), 0.0),
                (Err((k, e)), c) => {
                    println!("ROW {i} {d:.6} {kind} {dir} {k} {e}");
                    let same = c.as_ref().is_ok_and(|c| census(c) == census(&body) && arcs(c).len() == arcs(&body).len());
                    note(&mut t, format!("{kind} {dir} {k} same={same} {}", e.chars().take(80).collect::<String>()), 0.0);
                    if same { println!("SAMECENSUS {what} d {d}: {k} {e}"); }
                }
            }
        }
    }
    show(&t);
}

fn main() {
    let tol = Tol::witness();
    std::panic::set_hook(Box::new(|i| { let s = format!("{i}"); eprintln!("panic: {}", s.chars().take(300).collect::<String>()); }));
    let a: Vec<String> = std::env::args().collect();
    let (seed, count) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    match a[1].as_str() {
        "tilted" => tilted(seed, count, tol),
        "chain" => chain(seed, count, tol),
        "others" => others(seed, count, tol),
        "tops" => { TOPS.store(true, std::sync::atomic::Ordering::Relaxed); tilted(seed, count, tol) }
        "small" => small(tol),
        "one" => one(seed as usize, &a[4..], tol),
        "notch" => notch(seed, count, tol),
        m => panic!("{m}"),
    }
}
