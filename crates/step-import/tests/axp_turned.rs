//! SCRATCH: turned outlines whose pieces meet at angles.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods, dead_code)]
use core::f64::consts::{PI, TAU};
use geom_core::{Band, Point2, Tol, Vec2, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use std::collections::BTreeMap;
use sweep::{Revolution, RevolveAxis};

type P = [f64; 2];
fn add(p: P, s: f64, h: f64) -> P { [p[0] + s * h.cos(), p[1] + s * h.sin()] }
fn dist(a: P, b: P) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }

/// A curve of the half-plane run with the solid on its left.
#[derive(Clone, Copy, Debug)]
enum C {
    /// Through `p`, heading `h`.
    L { p: P, h: f64 },
    /// About `c`, turning left where `left`.
    A { c: P, r: f64, left: bool },
}
impl C {
    fn moved(self, t: f64) -> C {
        match self {
            C::L { p, h } => C::L { p: add(p, t, h + PI / 2.0), h },
            C::A { c, r, left } => C::A { c, r: if left { r - t } else { r + t }, left },
        }
    }
    fn meets(self, o: C) -> Vec<P> {
        match (self, o) {
            (C::L { p, h }, C::L { p: q, h: k }) => {
                let det = (k - h).sin();
                if det.abs() < 1e-15 { return vec![]; }
                let s = ((q[0] - p[0]) * k.sin() - (q[1] - p[1]) * k.cos()) / det;
                vec![add(p, s, h)]
            }
            (C::L { p, h }, C::A { c, r, .. }) | (C::A { c, r, .. }, C::L { p, h }) => {
                let along = (c[0] - p[0]) * h.cos() + (c[1] - p[1]) * h.sin();
                let f = add(p, along, h);
                let d = dist(f, c);
                if d > r || r <= 0.0 { return vec![]; }
                let s = ((r - d) * (r + d)).sqrt();
                vec![add(f, s, h), add(f, -s, h)]
            }
            (C::A { c, r, .. }, C::A { c: e, r: q, .. }) => {
                let d = dist(c, e);
                if r <= 0.0 || q <= 0.0 || d > r + q || d < (r - q).abs() || d == 0.0 { return vec![]; }
                let x = (d * d + r * r - q * q) / (2.0 * d);
                let s = ((r - x) * (r + x)).max(0.0).sqrt();
                let u = (e[1] - c[1]).atan2(e[0] - c[0]);
                let f = add(c, x, u);
                vec![add(f, s, u + PI / 2.0), add(f, -s, u + PI / 2.0)]
            }
        }
    }
}
/// A piece between two corners.
#[derive(Clone, Copy, Debug)]
struct Pc { on: C, a: P, b: P, turn: f64 }
impl Pc {
    fn sweep(&self, near: f64) -> f64 {
        match self.on {
            C::L { .. } => 0.0,
            C::A { c, left, .. } => {
                let (x, y) = ((self.a[1] - c[1]).atan2(self.a[0] - c[0]), (self.b[1] - c[1]).atan2(self.b[0] - c[0]));
                let mut t = y - x;
                while t - near > PI { t -= TAU; }
                while t - near < -PI { t += TAU; }
                t
            }
        }
    }
    fn at(&self, s: f64) -> P {
        match self.on {
            C::L { .. } => [self.a[0] + s * (self.b[0] - self.a[0]), self.a[1] + s * (self.b[1] - self.a[1])],
            C::A { c, r, .. } => add(c, r, (self.a[1] - c[1]).atan2(self.a[0] - c[0]) + s * self.turn),
        }
    }
    fn climb(&self, s: f64) -> f64 {
        match self.on {
            C::L { .. } => self.b[1] - self.a[1],
            C::A { c, r, .. } => r * self.turn * ((self.a[1] - c[1]).atan2(self.a[0] - c[0]) + s * self.turn).cos(),
        }
    }
    fn heading(&self, s: f64) -> f64 {
        match self.on {
            C::L { h, .. } => h,
            C::A { c, left, .. } => (self.a[1] - c[1]).atan2(self.a[0] - c[0]) + s * self.turn + if left { PI / 2.0 } else { -PI / 2.0 },
        }
    }
}
fn int(ps: &[Pc], f: &dyn Fn(f64) -> f64) -> f64 {
    const N: usize = 2000;
    ps.iter().map(|q| (0..=N).map(|i| {
        let s = i as f64 / N as f64;
        (if i == 0 || i == N { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }) * f(q.at(s)[0]) * q.climb(s)
    }).sum::<f64>() / (3 * N) as f64).sum()
}
const AXIS: C = C::L { p: [0.0, 0.0], h: PI / 2.0 };
/// Each piece moved in by its own `t`, in small steps, each corner to the
/// crossing nearest where the last step left it. `Err` where that has none
/// or a piece turns round.
fn inset(ps: &[Pc], t: &[f64]) -> Result<Vec<Pc>, &'static str> {
    const STEPS: usize = 500;
    let n = ps.len();
    let mut at: Vec<P> = std::iter::once(ps[0].a).chain(ps.iter().map(|p| p.b)).collect();
    let curves = |s: f64| -> Vec<C> { ps.iter().zip(t).map(|(p, t)| p.on.moved(s * t)).collect() };
    for k in 1..=STEPS {
        let c = curves(k as f64 / STEPS as f64);
        for i in 0..=n {
            let (x, y) = (if i == 0 { AXIS } else { c[i - 1] }, if i == n { AXIS } else { c[i] });
            // A smooth joint moved alike only follows its normal.
            if i > 0 && i < n && t[i - 1] == t[i] {
                let turn = (ps[i].heading(0.0) - ps[i - 1].heading(1.0)).sin();
                if turn.abs() < 1e-3 && (ps[i].heading(0.0) - ps[i - 1].heading(1.0)).cos() > 0.0 {
                    at[i] = add(ps[i].a, k as f64 / STEPS as f64 * t[i], ps[i].heading(0.0) + PI / 2.0);
                    continue;
                }
            }
            let m = x.meets(y);
            at[i] = *m.iter().min_by(|a, b| dist(**a, at[i]).total_cmp(&dist(**b, at[i]))).ok_or("parted")?;
        }
    }
    let c = curves(1.0);
    let mut out = vec![];
    for i in 0..n {
        let mut p = Pc { on: c[i], a: at[i], b: at[i + 1], turn: 0.0 };
        p.turn = p.sweep(ps[i].turn);
        match c[i] {
            C::L { h, .. } => if (p.b[0] - p.a[0]) * h.cos() + (p.b[1] - p.a[1]) * h.sin() <= 1e-9 { return Err("a line is used up"); },
            C::A { r, left, .. } => if r <= 1e-9 || (p.turn > 0.0) != left || p.turn.abs() * r < 1e-9 { return Err("an arc is used up"); },
        }
        out.push(p);
    }
    for p in &out { for k in 0..=24 { if p.at(k as f64 / 24.0)[0] < -1e-9 { return Err("past the axis"); } } }
    let s: Vec<Vec<P>> = out.iter().map(|q| (0..=24).map(|i| q.at(i as f64 / 24.0)).collect()).collect();
    for i in 0..n { for j in i + 1..n { for a in s[i].windows(2) { for b in s[j].windows(2) {
        let cr = |o: P, u: P, v: P| (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0]);
        if cr(a[0], a[1], b[0]) * cr(a[0], a[1], b[1]) < 0.0 && cr(b[0], b[1], a[0]) * cr(b[0], b[1], a[1]) < 0.0 { return Err("crosses itself"); }
    } } } }
    Ok(out)
}
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn n(&mut self, n: usize) -> usize { ((self.u() * n as f64) as usize).min(n - 1) }
}
/// Chains from the axis to the axis. `size`: the scale. `kink`: how far a
/// joint may turn; `flat`: joints between arcs nearly smooth by up to `flat`.
fn outline(g: &mut Rng, size: f64, flat: Option<f64>) -> Option<(Vec<Pc>, String)> {
    let mut ps: Vec<Pc> = vec![];
    let mut tag = String::new();
    // The floor: a level flat, or an arc about a point of the axis.
    let mut p = [0.0, 0.0];
    let mut h = 0.0;
    if g.n(3) == 0 {
        let r = g.r(0.7, 2.0) * size;
        let up = g.n(3) > 0;
        let turn = g.r(0.4, 1.1) * if up { 1.0 } else { -1.0 };
        let c = [0.0, if up { r } else { -r }];
        let from = if up { -PI / 2.0 } else { PI / 2.0 };
        let b = add(c, r, from + turn);
        ps.push(Pc { on: C::A { c, r, left: up }, a: p, b, turn });
        p = b; h += turn; tag.push('S');
    } else {
        let b = [g.r(0.5, 1.2) * size, 0.0];
        ps.push(Pc { on: C::L { p, h: 0.0 }, a: p, b, turn: 0.0 });
        p = b; tag.push('F');
    }
    let n = 1 + g.n(3);
    for k in 0..n {
        let joint = match flat {
            Some(f) if k > 0 => f * [1.0, -1.0][g.n(2)],
            _ => g.r(-1.3, 1.6),
        };
        h += joint;
        if g.n(4) == 0 && flat.is_none() {
            let b = add(p, g.r(0.2, 0.8) * size, h);
            ps.push(Pc { on: C::L { p, h }, a: p, b, turn: 0.0 });
            p = b; tag.push('l');
        } else {
            let left = g.n(2) == 0;
            let s = if left { 1.0 } else { -1.0 };
            let r = g.r(0.12, 0.9) * size;
            let turn = s * g.r(0.4, 1.9);
            let c = add(p, r, h + s * PI / 2.0);
            let b = add(c, r, h - s * PI / 2.0 + turn);
            ps.push(Pc { on: C::A { c, r, left }, a: p, b, turn });
            p = b; h += turn; tag.push(if left { 'o' } else { 'i' });
        }
        h = h.rem_euclid(TAU);
    }
    if p[1] < 0.35 * size || p[0] < 0.3 * size { return None; }
    // The top: level, or an arc about the axis.
    if g.n(3) == 0 {
        let r = p[0] * g.r(1.05, 2.0);
        let dome = g.n(3) > 0;
        let c = [0.0, p[1] - (r * r - p[0] * p[0]).sqrt() * if dome { 1.0 } else { -1.0 }];
        let b = [0.0, c[1] + if dome { r } else { -r }];
        let mut q = Pc { on: C::A { c, r, left: dome }, a: p, b, turn: 0.0 };
        q.turn = q.sweep(if dome { 0.5 } else { -0.5 });
        ps.push(q); tag.push('S');
    } else {
        ps.push(Pc { on: C::L { p, h: PI }, a: p, b: [0.0, p[1]], turn: 0.0 });
        tag.push('F');
    }
    // Clear of the axis, of itself, every corner a corner, no spindle.
    for (i, q) in ps.iter().enumerate() {
        if let C::A { c, r, .. } = q.on {
            if i > 0 && i + 1 < ps.len() && c[0] < r * 1.02 { return None; }
        }
        for k in 1..24 { if q.at(k as f64 / 24.0)[0] < if i == 0 || i + 1 == ps.len() { 0.0 } else { 0.15 * size } { return None; } }
    }
    for w in ps.windows(2) {
        let t = (w[1].heading(0.0) - w[0].heading(1.0)).rem_euclid(TAU);
        let t = if t > PI { t - TAU } else { t };
        if t.abs() > 2.6 { return None; }
    }
    for i in 0..ps.len() { for j in i + 1..ps.len() { for a in 0..=24 { for b in 0..=24 {
        if j == i + 1 && a > 12 && b < 12 { continue; }
        if dist(ps[i].at(a as f64 / 24.0), ps[j].at(b as f64 / 24.0)) < 0.13 * size { return None; }
    } } } }
    // The solid stands on the left.
    if int(&ps, &|x| x) <= 0.0 { return None; }
    Some((ps, tag))
}
fn finished(body: topo::Body<f64>, tol: Tol) -> Result<topo::AtRestBody<f64>, String> {
    topo::finish(topo::Built::of(body), tol).map_err(|e| format!("finish: {}", format!("{e:?}").chars().take(100).collect::<String>()))
}
fn build(ps: &[Pc], turn: Option<f64>, tol: Tol) -> Result<topo::AtRestBody<f64>, String> {
    let cut = |s: String| s.chars().take(90).collect::<String>();
    let end = ps[ps.len() - 1].b;
    let pts = ps.iter().map(|q| (Point2::new(q.a[0], q.a[1]), (q.turn / 4.0).tan())).chain([(Point2::new(end[0].max(0.0), end[1]), 0.0)]).collect();
    let p = Profile::new(SketchPlane::xy(), vec![bulge_loop(pts)]).validate(tol).map_err(|e| format!("profile {}", cut(format!("{e:?}"))))?;
    let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let b = sweep::revolve(&p, axis, turn.map_or(Revolution::Full, Revolution::Partial), tol).map_err(|e| format!("revolve {}", cut(format!("{e:?}"))))?;
    finished(b.body.into_body(), tol)
}
fn why<E: std::fmt::Debug>(e: &E) -> String {
    let s = format!("{e:?}");
    for k in ["predicate: ", "what: "] { if let Some(i) = s.find(k) { return s[i..].chars().take(100).collect(); } }
    let s: String = s.split("error: ").last().unwrap().chars().take_while(|c| !"({".contains(*c)).take(60).collect();
    s
}
fn volume(b: &topo::AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure;
    (m.volume, m.volume_pad)
}
/// Which piece a face turned.
fn piece_of(ps: &[Pc], s: &geom::Surface<f64>) -> Option<usize> {
    let off = |q: P| match s {
        geom::Surface::Plane { frame, .. } => if frame.axis().y.abs() > 0.5 { (q[1] - frame.origin().y).abs() } else { 1e9 },
        geom::Surface::Cylinder { radius, .. } => (q[0] - radius.get()).abs(),
        geom::Surface::Cone(c) => { let (sn, cs) = c.slope().sin_cos(); (q[0] * cs - (q[1] - c.apex().y).abs() * sn.abs()).abs() }
        geom::Surface::Sphere { frame, radius, .. } => (dist(q, [0.0, frame.origin().y]) - radius.get()).abs(),
        geom::Surface::Torus { frame, ring, .. } => (dist(q, [ring.major_radius(), frame.origin().y]) - ring.minor_radius()).abs(),
        _ => 1e9,
    };
    (0..ps.len()).find(|&i| [0.2, 0.5, 0.9].iter().all(|&s| off(ps[i].at(s)) < 1e-5 * ps[0].b[0].max(1e-3)))
}
#[derive(Clone, Copy)]
struct Run { seed: u64, count: usize, size: f64, turn: Option<f64>, step: bool, flat: Option<f64>, wall: f64 }
/// Shells, sealed and opened, and the door moving each wall by its own amount.
fn run(name: &str, r: Run) {
    let tol = Tol::witness();
    let mut g = Rng(r.seed);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let (mut bad, mut odd) = (vec![], vec![]);
    let (mut made, mut tries) = (0, 0);
    while made < r.count && tries < 2_000_000 {
        tries += 1;
        let Some((ps, tag)) = outline(&mut g, r.size, r.flat) else { continue };
        made += 1;
        let body = match build(&ps, r.turn, tol) { Ok(b) => b, Err(e) => { *tally.entry(format!("operand {e}")).or_default() += 1; continue; } };
        let body = if r.step {
            let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol).unwrap();
            match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
                Ok(step_import::StepImport::Solid { body, .. }) => body,
                Ok(_) => panic!(),
                Err(e) => { *tally.entry(format!("import {}", format!("{e:?}").chars().take(90).collect::<String>())).or_default() += 1; continue; }
            }
        } else { body };
        let t = r.wall * r.size;
        let n = ps.len();
        let mut ways: Vec<(&str, Vec<f64>)> = vec![("sealed", vec![t; n])];
        for (how, i) in [("open floor", 0), ("open top", n - 1)] {
            if matches!(ps[i].on, C::L { .. }) { let mut v = vec![t; n]; v[i] = 0.0; ways.push((how, v)); }
        }
        if r.turn.is_none() && r.flat.is_none() {
            ways.push(("door unlike", (0..n).map(|_| t * g.r(-1.0, 1.0)).collect()));
            let still = g.n(n);
            ways.push(("door one held", (0..n).map(|i| if i == still { 0.0 } else { t }).collect()));
            ways.push(("door grown", vec![-t; n]));
        }
        for (how, v) in ways {
            let door = how.starts_with("door");
            let want = inset(&ps, &v);
            let got: Result<topo::AtRestBody<f64>, String> = if door {
                let mut groups: BTreeMap<String, (Vec<topo::FaceKey>, f64)> = BTreeMap::new();
                for (f, rec) in body.faces() {
                    let s = body.face_surface(f).unwrap();
                    let i = piece_of(&ps, s).unwrap_or_else(|| panic!("{ps:?} {s:?}"));
                    groups.entry(format!("{:?}", rec.surface)).or_insert((vec![], -v[i] * rec.sense.signed(1.0))).0.push(f);
                }
                let moves: Vec<_> = groups.into_values().map(|(faces, distance)| topo::ChartMove { faces, distance }).collect();
                let mut b = body.clone().into_body();
                topo::offset_charts_together(&mut b, &moves, Band::linear(tol).unwrap(), tol).map_err(|e| why(&e)).and_then(|_| finished(b, tol))
            } else {
                let open: Vec<_> = body.faces().filter(|&(f, _)| piece_of(&ps, body.face_surface(f).unwrap()).is_some_and(|i| v[i] == 0.0)).map(|(f, _)| f).collect();
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(&body, t, &open, tol, WorkAllowance::ONE).map(|s| s.body).map_err(|e| why(&e))))
                    .unwrap_or_else(|_| Err("PANIC".into()))
            };
            let key = match (&got, &want) {
                (Err(e), Ok(_)) => { odd.push(format!("{how} {tag}: {e} {ps:?} {v:?}")); format!("{how}: REFUSED a true offset: {e}") }
                (Err(e), Err(w)) => format!("{how}: none ({w}), refused"),
                (Ok(b), w) => {
                    let (vol, pad) = volume(b, tol);
                    match w {
                        Err(w) => { bad.push(format!("{how} {tag}: built {vol} where {w} {ps:?} {v:?}")); format!("{how}: BUILT where {w}") }
                        Ok(w) => {
                            let phi = r.turn.unwrap_or(TAU);
                            let left = |t: f64| {
                                let low = if t > 0.0 { t / (phi / 2.0).sin() } else { 0.0 };
                                let f = move |x: f64| phi * x * x / 2.0 - if t > 0.0 { x * x * (t / x).min(1.0).asin() + t * (x * x - t * t).max(0.0).sqrt() } else { 0.0 };
                                move |x: f64| if x > low { f(x) - f(low.max(t)) } else { 0.0 }
                            };
                            let side = if r.turn.is_some() { t } else { 0.0 };
                            let inner = int(w, &left(side));
                            let want = if door { inner } else { int(&ps, &left(0.0)) - inner };
                            let slack = r.size.powi(3) * if r.turn.is_some() { 1e-6 } else { 1e-10 } + 30.0 * tol.eps() * r.size.powi(2);
                            if (vol - want).abs() > pad + slack { bad.push(format!("{how} {tag}: {vol} against {want} pad {pad:e} {ps:?} {v:?}")); format!("{how}: WRONG VOLUME") } else { format!("{how}: builds") }
                        }
                    }
                }
            };
            *tally.entry(key).or_default() += 1;
        }
    }
    panic!("AXP eps {:e} {name}: {made} outlines of {tries}\n{tally:#?}\nbad {}: {:#?}\nodd {}: {:#?}\nEND", tol.eps(), bad.len(), &bad[..bad.len().min(6)], odd.len(), &odd[..odd.len().min(6)]);
}
const BASE: Run = Run { seed: 5, count: 150, size: 1.0, turn: None, step: false, flat: None, wall: 0.05 };
#[test] fn axp_full() { run("full", BASE) }
#[test] fn axp_thin_wall() { run("thin", Run { seed: 6, wall: 0.004, ..BASE }) }
#[test] fn axp_small() { run("small", Run { seed: 7, count: 80, size: 0.004, ..BASE }) }
#[test] fn axp_thick() { run("thick", Run { seed: 8, wall: 0.12, ..BASE }) }
#[test] fn axp_step() { run("step", Run { seed: 9, count: 60, step: true, ..BASE }) }
#[test] fn axp_wedge() { run("wedge 2", Run { seed: 10, count: 80, turn: Some(2.0), ..BASE }) }
#[test] fn axp_wedge_half() { run("wedge 1.2", Run { seed: 11, count: 60, turn: Some(1.2), ..BASE }) }
#[test] fn axp_flat_2() { run("off smooth 1e-2", Run { seed: 12, count: 60, flat: Some(1e-2), ..BASE }) }
#[test] fn axp_flat_4() { run("off smooth 1e-4", Run { seed: 13, count: 60, flat: Some(1e-4), ..BASE }) }
#[test] fn axp_flat_6() { run("off smooth 1e-6", Run { seed: 14, count: 60, flat: Some(1e-6), ..BASE }) }
#[test] fn axp_flat_8() { run("off smooth 1e-8", Run { seed: 15, count: 60, flat: Some(1e-8), ..BASE }) }
#[test] fn axp_flat_0() { run("smooth", Run { seed: 16, count: 60, flat: Some(0.0), ..BASE }) }
