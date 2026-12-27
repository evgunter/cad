//! Review probe: one population read at f64 (dumped, to compare two trees)
//! and over boxes against their members.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, unused)]
use super::pose::Coplanarity;
use super::{Hit, MeetRefusal, Meeting, MeetingKind, Meetings, Method, Span, SpanEnd, closed, meet, method};
use core::f64::consts::{PI, TAU};
use geom::{Curve3, StoresFoot};
use geom_core::{Band, Interval, Point3, Real, Size, UnitVec3, Vec3};
use geom_core::test_support::RawEnds;
use std::fmt::Write as _;
use std::io::Write as _;
use test_utils::fuzz::Rng;

#[derive(Clone, Copy, Debug)]
struct Shape { kind: u8, c: [f64; 3], n: Vec3<f64>, u: Vec3<f64>, ra: f64, rb: f64, t: [f64; 2], endless: bool, off: Option<(bool, [f64; 3])> }
#[derive(Clone, Debug)]
struct Case { a: Shape, b: Shape, given: bool, vert: Vec<(SpanEnd, SpanEnd)>, tag: &'static str }
/// Half widths: move of `a` (3), its turn, its ends (2), its size, `b`'s ends (2).
const N: usize = 9;

fn unit(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1., 1.), r.range(-1., 1.), r.range(-1., 1.));
        if v.norm() > 0.1 && v.norm() < 1.0 { return v.normalize(); }
    }
}
fn v3<T: Real>(v: Vec3<f64>) -> Vec3<T> { Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z)) }
fn at(s: &Shape, t: f64) -> Vec3<f64> {
    let c = Vec3::from_array(s.c);
    if s.kind == 0 { c + s.u * t } else { c + s.u * (s.ra * t.cos()) + s.n.cross(s.u) * (s.rb * t.sin()) }
}
fn tan(s: &Shape, t: f64) -> Vec3<f64> {
    if s.kind == 0 { s.u } else { (s.u * (-s.ra * t.sin()) + s.n.cross(s.u) * (s.rb * t.cos())).normalize() }
}
fn curve<T: Real + geom_core::Decide>(s: &Shape, d: &[T], turn: Option<T>, dr: Option<T>) -> Curve3<T> {
    let k = T::from_f64;
    let c = Point3::new(k(s.c[0]) + d[0], k(s.c[1]) + d[1], k(s.c[2]) + d[2]);
    let u = match turn { Some(w) => v3::<T>(s.u) * w.cos() + v3::<T>(s.n.cross(s.u)) * w.sin(), None => v3::<T>(s.u) };
    let dr = dr.unwrap_or(k(0.0));
    match s.kind {
        0 => Curve3::line(c, UnitVec3::along(u)),
        1 => Curve3::circle(c, v3::<T>(s.n), Size::fixture(k(s.ra) + dr), u),
        _ => Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(c, v3::<T>(s.n), u), Size::fixture(k(s.ra) + dr), Size::fixture(k(s.rb)))),
    }
}
fn read<T: StoresFoot>(c: &Case, d: &[Option<T>; N], swap: bool, band: Band) -> Result<Meetings<T>, MeetRefusal<T>> {
    let k = T::from_f64;
    let z = |x: Option<T>| x.unwrap_or(k(0.0));
    let (ca, cb) = (
        curve(&c.a, &[z(d[0]), z(d[1]), z(d[2])], d[3], d[6]),
        curve(&c.b, &[k(0.0); 3], None, None),
    );
    let add = |x: f64, e: Option<T>| match e { Some(e) => k(x) + e, None => k(x) };
    let span = |s: &Shape, cv, e: [Option<T>; 2]| -> Span<'_, T> {
        let sp = Span::new(cv, (add(s.t[0], e[0]), add(s.t[1], e[1])));
        if s.endless { return sp.endless(); }
        match s.off {
            Some((stop, o)) => {
                let which = if stop { SpanEnd::Stop } else { SpanEnd::Start };
                let p = sp.end(which).1 + v3::<T>(Vec3::from_array(o));
                sp.joined(which, p, band)
            }
            None => sp,
        }
    };
    let (mut a, mut b) = (span(&c.a, &ca, [d[4], d[5]]), span(&c.b, &cb, [d[7], d[8]]));
    let mut vert = c.vert.clone();
    if swap { core::mem::swap(&mut a, &mut b); vert.iter_mut().for_each(|v| *v = (v.1, v.0)); }
    if c.given {
        let Method::Closed(arm) = method(a.carrier().kind(), b.carrier().kind()) else { panic!() };
        closed(arm, (&a, &b), Coplanarity::Given, &vert, band)
    } else { meet(&a, &b, band) }
}
fn hit<T: Real>(h: &Hit<T>) -> char { match h { Hit::On { .. } => 'I', Hit::End(SpanEnd::Start) => 'S', Hit::End(SpanEnd::Stop) => 'E' } }
fn pt<T: Real>(m: &Meeting<T>) -> String {
    let k = match m.kind { MeetingKind::Crossing => 'X', MeetingKind::Touch { .. } => 'T', MeetingKind::AtEnd => 'e', MeetingKind::Along => 'A', MeetingKind::Undecided => 'U' };
    format!("{}{}{k}", hit(&m.on_a), hit(&m.on_b))
}
fn pts<T: Real>(m: &[Meeting<T>]) -> String { let v: Vec<_> = m.iter().map(pt).collect(); v.join(",") }
fn short<T: Real>(r: &Result<Meetings<T>, MeetRefusal<T>>) -> String {
    match r {
        Ok(m) => {
            let t: Vec<_> = m.took_in.iter().map(|(k, m)| format!("{k}{}", pt(m))).collect();
            format!("OK {:?} [{}] b[{}] t[{}] u{}", m.shared, pts(&m.points), pts(&m.beside), t.join(","), m.undecided.is_some())
        }
        Err(e) => format!("NO {:?} [{}] b[{}] up{} {}", e.shared, pts(&e.found), pts(&e.beside), e.unplaced, fault(&e.fault)),
    }
}
fn fault(f: &super::MeetFault) -> String {
    match f { super::MeetFault::Escalated(d) => format!("esc:{}", d.predicate), o => format!("{o:?}").chars().take(60).collect() }
}
fn hash(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3)) }

fn arc_len(r: &mut Rng, ra: f64, eps: f64) -> f64 {
    match r.below(6) {
        0 => TAU - r.range(0.0, 20.0) * eps / ra,
        1 => TAU - r.log_uniform(1e-6, 1e-1),
        2 => r.range(0.0, 20.0) * eps / ra + 1.5 * eps / ra,
        3 => r.log_uniform(1e-6, 1e-1),
        _ => r.range(0.1, 6.0),
    }
}
fn case(r: &mut Rng, eps: f64) -> Case {
    let given = r.below(3) == 0;
    let flat = given || r.below(2) == 0;
    let z = Vec3::new(0., 0., 1.);
    let nrm = |r: &mut Rng| if flat { z * [1.0, -1.0][r.below(2)] } else { unit(r) };
    let perp = |r: &mut Rng, n: Vec3<f64>| { let (x, y) = n.orthonormal_basis(); let p = r.range(-PI, PI); x * p.cos() + y * p.sin() };
    let scale = [1.0, 1.0, 0.01, 10.0][r.below(4)];
    let mk = |r: &mut Rng| {
        let kind = r.below(3) as u8;
        let n = nrm(r);
        let u = perp(r, n);
        let ra = scale * r.range(0.3, 2.0);
        let rb = if kind == 2 { ra * r.range(0.2, 0.99) } else { ra };
        let c = if flat { [r.range(-1., 1.) * scale, r.range(-1., 1.) * scale, 0.0] } else { [r.range(-1., 1.) * scale, r.range(-1., 1.) * scale, r.range(-1., 1.) * scale] };
        let t0 = r.range(-PI, PI);
        let len = if kind == 0 { if r.below(6) == 0 { r.range(1.5, 25.0) * eps } else { scale * r.range(0.05, 3.0) } } else { arc_len(r, ra, eps) };
        let endless = kind != 0 && r.below(12) == 0;
        Shape { kind, c, n, u, ra, rb, t: [t0, if endless { t0 + TAU } else { t0 + len }], endless, off: None }
    };
    let b = mk(r);
    let mut a = mk(r);
    let unit_len = |s: &Shape| if s.kind == 0 { 1.0 } else { 1.0 / s.ra };
    let tag;
    if r.below(6) == 0 {
        // One carrier, the ends about each other's.
        tag = "one";
        a = b;
        a.endless = false;
        let j = |r: &mut Rng| [0.0, r.range(-20.0, 20.0) * eps, r.range(-1.0, 1.0) * eps][r.below(3)] * unit_len(&b);
        let l = b.t[1] - b.t[0];
        let (t0, t1) = match r.below(5) {
            0 => (b.t[0] + j(r), b.t[1] + j(r)),
            1 => (b.t[1] + j(r), b.t[1] + l * r.range(0.1, 0.9)),
            2 => (b.t[0] - l * r.range(0.1, 0.9), b.t[0] + j(r)),
            3 if b.kind != 0 => (b.t[1] + j(r), b.t[0] + TAU + j(r)),
            _ => (b.t[0] + l * r.range(0.1, 0.9), b.t[1] + j(r)),
        };
        if t1 - t0 > 1.2 * eps * unit_len(&b) { a.t = [t0, t1] }
        if a.kind != 0 && a.t[1] - a.t[0] > TAU { a.t[1] = a.t[0] + TAU }
        if r.below(3) == 0 { let o = perp(r, z) * (r.range(0.0, 12.0) * eps); a.c = [a.c[0] + o.x, a.c[1] + o.y, a.c[2]]; }
    } else {
        // An end of `a` placed about a point of `b`.
        tag = "end";
        let g = r.range(0.0, 20.0) * eps * [0.0, 0.05, 1.0, 1.0][r.below(4)];
        let q = [b.t[0], b.t[1], b.t[0] + (b.t[1] - b.t[0]) * r.unit(), b.t[0] - r.range(0.0, 20.0) * eps * unit_len(&b), b.t[1] + r.range(-20.0, 20.0) * eps * unit_len(&b)][r.below(5)];
        let (p, tb) = (at(&b, q), tan(&b, q));
        let side = b.n.cross(tb);
        let dir = [side, side * -1.0, tb, perp(r, b.n)][r.below(4)];
        let p = p + dir * g;
        // The tangent of `a` there.
        let lean = [0.0, PI, r.log_uniform(1e-9, 1e-2), -r.log_uniform(1e-9, 1e-2), r.range(-PI, PI), r.range(-PI, PI), PI / 2.0][r.below(7)];
        let in_b = tb * lean.cos() + side * lean.sin();
        let ta = if flat || r.below(2) == 0 { in_b } else { unit(r) };
        if flat { a.n = b.n * [1.0, -1.0][r.below(2)] } else { let w = unit(r); a.n = (w - ta * w.dot(ta)).normalize(); }
        let len = a.t[1] - a.t[0];
        if a.kind == 0 {
            a.c = [p.x, p.y, p.z]; a.u = ta;
            a.t = [(0.0, len), (-len, 0.0), (-len, len), (-len * r.unit(), len)][r.below(4)].into();
        } else {
            let phi = r.range(-PI, PI);
            let (mut x, mut y) = (-a.ra * phi.sin(), a.rb * phi.cos());
            let h = x.hypot(y); x /= h; y /= h;
            let w = a.n.cross(ta);
            a.u = (ta * x - w * y).normalize();
            let v = a.n.cross(a.u);
            let c = p - a.u * (a.ra * phi.cos()) - v * (a.rb * phi.sin());
            a.c = [c.x, c.y, c.z];
            a.t = [(phi, phi + len), (phi - len, phi), (phi - len * r.unit(), 0.0)][r.below(3)].into();
            if a.t[1] == 0.0 { a.t[1] = a.t[0] + len }
        }
    }
    let mut c = Case { a, b, given, vert: vec![], tag };
    for s in [&mut c.a, &mut c.b] {
        if !s.endless && r.below(8) == 0 {
            let o = if flat { perp(r, z) } else { unit(r) } * (0.95 * eps * r.unit());
            s.off = Some((r.below(2) == 0, [o.x, o.y, o.z]));
        }
    }
    if given && r.below(3) == 0 && !c.a.endless && !c.b.endless {
        // The ends within the zero of one another are named one vertex.
        let e = |s: &Shape, k: usize| at(s, s.t[k]) + s.off.map_or(Vec3::new(0., 0., 0.), |(st, o)| if usize::from(st) == k { Vec3::from_array(o) } else { Vec3::new(0., 0., 0.) });
        for i in 0..2 { for j in 0..2 {
            let w = [SpanEnd::Start, SpanEnd::Stop];
            if (e(&c.a, i) - e(&c.b, j)).norm() < eps && c.vert.iter().all(|v| v.0 != w[i] && v.1 != w[j]) { c.vert.push((w[i], w[j])) }
        } }
    }
    c
}
fn env(n: &str, d: f64) -> f64 { std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }
fn out(n: &str) -> std::io::BufWriter<std::fs::File> { std::io::BufWriter::new(std::fs::File::create(format!("{}.{n}", std::env::var("PROBE_OUT").unwrap())).unwrap()) }

#[test]
#[ignore = "review probe"]
fn probe_f64() {
    let eps = env("PROBE_EPS", 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut r = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let mut f = out("f64");
    let seed = env("PROBE_SEED", 1.0) as u64;
    for i in 0..env("PROBE_N", 1000.0) as usize {
        r = Rng::from_seed(hash(&format!("{seed}/{i}")));
        let c = case(&mut r, eps);
        {
            // The same pair at a dual, each number moved with a slope of its own.
            let d: [Option<geom_core::Dual64>; N] = core::array::from_fn(|k| Some(geom_core::Dual64::new(0.0, (k as f64 * 1.7 + 0.3).sin())));
            let br = geom_core::k_stats::Bracket::open();
            let got = read::<geom_core::Dual64>(&c, &d, false, band);
            let rec = br.finish();
            let whole = match &got { Ok(m) => format!("{m:?}"), Err(e) => format!("{:?}{:?}{:?}{}", e.found, e.shared, e.beside, e.unplaced) };
            writeln!(f, "{i}dual|{}|{:x}|{}|0|", short(&got), hash(&whole), verdict_line(&rec)).unwrap();
        }
        for swap in [false, true] {
            let br = geom_core::k_stats::Bracket::open();
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read::<f64>(&c, &[None; N], swap, band)));
            let rec = br.finish();
            let Ok(got) = got else { writeln!(f, "{i}{swap}|PANIC").unwrap(); continue };
            let mut v = String::new();
            for x in &rec.verdicts { write!(v, "{}:{:?} ", x.predicate, x.sign).unwrap(); }
            let e: Vec<_> = rec.escalations.iter().map(|e| e.predicate().to_string()).collect();
            // The answer whole, but a refusal's own margin and reading.
            let whole = match &got { Ok(m) => format!("{m:?}"), Err(e) => format!("{:?}{:?}{:?}{}", e.found, e.shared, e.beside, e.unplaced) };
            writeln!(f, "{i}{swap}|{}|{:x}|{}|{:x}|{}{}{}{}", short(&got), hash(&whole), e.join(","), hash(&v), c.a.kind, c.b.kind, c.tag, if c.given {"G"} else {"R"}).unwrap();
        }
    }
}

fn verdict_line(rec: &geom_core::k_stats::Recorded) -> String {
    rec.escalations.iter().map(|e| e.predicate().to_string()).collect::<Vec<_>>().join(",")
}
/// The box's half widths.
fn widths(r: &mut Rng, eps: f64, c: &Case) -> [f64; N] {
    let mut w = [0.0; N];
    let top = [1e2 * eps, 1e4 * eps, 1e-3, 0.3][r.below(4)];
    let bottom = 0.01 * eps;
    loop {
        for (i, x) in w.iter_mut().enumerate() {
            if c.given && i == 2 { continue; }
            if r.below(4) == 0 { *x = r.log_uniform(bottom, top) }
        }
        if w.iter().any(|x| *x > 0.0) { return w; }
    }
}
fn lanes(w: &[f64; N]) -> [Option<Interval>; N] { w.map(|w| (w > 0.0).then(|| Interval::from_bounds(-w, w))) }


/// What a box's reading said: its line, what is open, its found names, and
/// where its points are.
struct Said { short: String, ok: bool, one: bool, open: String, found: Vec<String>, at: Vec<[(f64, f64); 3]> }
fn said<T: StoresFoot>(c: &Case, d: &[Option<T>; N], swap: bool, band: Band, ends: fn(T) -> (f64, f64)) -> Said {
    let br = geom_core::k_stats::Bracket::open();
    let got = read::<T>(c, d, swap, band);
    let rec = br.finish();
    let list = match &got { Ok(m) => &m.points, Err(e) => &e.found };
    Said {
        short: short(&got), ok: got.is_ok(), one: got.as_ref().is_ok_and(|m| m.shared.is_some()), open: verdict_line(&rec),
        found: list.iter().map(pt).collect(),
        at: list.iter().map(|m| [m.point.x, m.point.y, m.point.z].map(ends)).collect(),
    }
}
fn boxed(sym: bool) {
    let eps = env("PROBE_EPS", 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut f = out(if sym { "sym" } else { "box" });
    let members = env("PROBE_MEMBERS", 24.0) as usize;
    let seed = env("PROBE_SEED", 1.0) as u64;
    let only = env("PROBE_ONLY", -1.0);
    for i in 0..env("PROBE_N", 1000.0) as usize {
        if only >= 0.0 && only as usize != i { continue }
        let mut r = Rng::from_seed(hash(&format!("{seed}/{i}")));
        let mut c = case(&mut r, eps);
        let mut w = widths(&mut r, eps, &c);
        if r.below(3) == 0 && c.b.kind == 0 {
            // `a` slides along the line `b`, which is made the x axis.
            w = [0.0; N];
            let e1 = c.b.u;
            let (e2, e3) = if c.b.n.dot(e1).abs() < 1e-9 { (c.b.n.cross(e1), c.b.n) } else { e1.orthonormal_basis() };
            let rot = |v: Vec3<f64>| Vec3::new(v.dot(e1), v.dot(e2), v.dot(e3));
            for s in [&mut c.a, &mut c.b] {
                s.c = rot(Vec3::from_array(s.c)).to_array(); s.n = rot(s.n); s.u = rot(s.u);
                if let Some((_, o)) = &mut s.off { *o = rot(Vec3::from_array(*o)).to_array() }
                if s.n.z.abs() > 1.0 - 1e-9 { s.n = Vec3::new(0., 0., s.n.z.signum()) }
            }
            c.b.u = Vec3::new(1., 0., 0.);
            w[0] = r.log_uniform(eps, 0.2);
        }
        if sym { let mut n = 0; for x in &mut w { if *x > 0.0 { n += 1; if n > 2 { *x = 0.0 } } } }
        for swap in [false, true] {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if sym {
                    use geom_core::sym::{ParamSymbol, with_session_retry};
                    use geom_core::{Sym, SymBudget, SymRetry, SymRules};
                    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
                    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
                        let d: [Option<Sym<Interval>>; N] = core::array::from_fn(|k| (w[k] > 0.0).then(|| Sym::param_over(ParamSymbol::new(k as u32 as _), Interval::from_bounds(-w[k], w[k]), -w[k], w[k])));
                        said(&c, &d, swap, band, |_| (f64::NEG_INFINITY, f64::INFINITY))
                    }).0
                } else { said(&c, &lanes(&w), swap, band, |x| (x.lo(), x.hi())) }
            }));
            let Ok(got) = got else { writeln!(f, "{i}{swap}|PANIC").unwrap(); continue };
            let mut bad: Vec<String> = vec![];
            if (got.ok || !got.found.is_empty()) && members > 0 {
                for m in 0..members {
                    let x: Vec<f64> = w.iter().map(|w| w * match m { 0 => 0.0, 1 => 1.0, 2 => -1.0, m if m < 12 => [1.0, -1.0][r.below(2)], _ => r.range(-1.0, 1.0) }).collect();
                    let dm: [Option<f64>; N] = core::array::from_fn(|k| (w[k] > 0.0).then_some(x[k]));
                    let gm = read::<f64>(&c, &dm, swap, band);
                    let sm = short(&gm);
                    let flag = match (&gm, got.ok) {
                        (Ok(_), true) if sm != got.short => Some("DIFF"),
                        (Ok(g), true) if !got.one => {
                            let far = |p: &[(f64, f64); 3], q: Point3<f64>| p.iter().zip([q.x, q.y, q.z]).any(|(p, q)| q < p.0 - 10.0 * eps || q > p.1 + 10.0 * eps);
                            got.at.iter().zip(&g.points).any(|(p, q)| far(p, q.point)).then_some("PLACE")
                        }
                        (Ok(_), true) => None,
                        (Err(_), true) => Some("MREF"),
                        (_, false) => {
                            let all: Vec<String> = match &gm { Ok(g) => g.points.iter().chain(&g.beside).chain(g.took_in.iter().map(|t| &t.1)).map(pt).collect(), Err(e) => e.found.iter().chain(&e.beside).map(pt).collect() };
                            let run = gm.as_ref().is_ok_and(|g| g.shares_a_run());
                            let lost = got.found.iter().any(|p| !all.iter().any(|q| q[..2] == p[..2]));
                            (lost && !run).then_some(if gm.is_ok() { "FOUND" } else { "FOUNDREF" })
                        }
                    };
                    if let Some(k) = flag { bad.push(format!("{k}<{sm}>")); if only >= 0.0 { println!("{swap} member {x:?}: {k} {gm:?}") } }
                }
            }
            bad.sort(); bad.dedup();
            writeln!(f, "{i}{swap}|{}|{}|{}|{}{}{}{}", got.short, got.open, bad.join(";"), c.a.kind, c.b.kind, c.tag, if c.given { "G" } else { "R" }).unwrap();
            if only >= 0.0 { println!("{swap} {c:?}\nw {w:?}\n{} {:?}", got.short, got.at); }
        }
    }
}
#[test]
#[ignore = "review probe"]
fn probe_box() { boxed(false) }
#[test]
#[ignore = "review probe"]
fn probe_sym() { boxed(true) }

/// A line that translates over a box wider than it is long, a metre clear of
/// an ellipse arc.
#[test]
#[ignore = "review probe"]
fn a_short_line_clear_of_an_arc() {
    let k = Interval::from_f64;
    let band = Band::new(1e-9, 1e-8).unwrap();
    let e = Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(Point3::new(k(0.), k(0.), k(0.)), Vec3::unit_z(), Vec3::unit_x()), Size::fixture(k(2.0)), Size::fixture(k(1.0))));
    let arc = Span::new(&e, (k(0.0), k(PI)));
    for len in [2.5, 0.05, 1e-3] {
        for wide in [0.0, 1e-3, 1e-2, 0.1] {
            let l = Curve3::line(Point3::new(k(3.0) + Interval::from_bounds(-wide, wide), k(0.5), k(0.0)), UnitVec3::exact_x());
            let line = Span::new(&l, (k(0.0), k(len)));
            for (how, a, b) in [("line first", &line, &arc), ("arc first", &arc, &line)] {
                let br = geom_core::k_stats::Bracket::open();
                let got = meet(a, b, band);
                println!("{how} len {len} ±{wide}: {} | open: {}", short(&got), verdict_line(&br.finish()));
            }
        }
    }
}
/// The changed row's pair over its box and at its members, names and all.
#[test]
#[ignore = "review probe"]
fn the_changed_row_at_its_members() {
    fn one<T: StoresFoot>(gap: T, round: bool) -> [(String, String); 2] {
        let f = T::from_f64;
        let (r, e) = (f(0.875), 1e-9);
        let band = Band::new(e, 10.0 * e).unwrap();
        let c = Curve3::circle(Point3::new(f(0.), f(0.), f(0.)), Vec3::unit_z(), Size::fixture(r), Vec3::unit_x());
        let l = Curve3::line(Point3::new(r, f(0.), f(0.)), UnitVec3::along(Vec3::unit_y()));
        let back = Span::new(&l, (f(-0.5), f(0.0)));
        let arc = Span::new(&c, if round { (f(0.0), f(TAU) - gap / r) } else { (f(0.0) - gap / r, f(0.0)) });
        [(&arc, &back), (&back, &arc)].map(|(a, b)| {
            let br = geom_core::k_stats::Bracket::open();
            let s = short(&meet(a, b, band));
            (s, verdict_line(&br.finish()))
        })
    }
    for (lo, hi) in [(1.2, 12.0), (3.0, 3.05), (0.5, 12.0), (0.05, 12.0), (0.05, 0.3), (1.2, 1e6)] {
        for round in [false, true] {
            println!("box {lo}..{hi} K, round {round}: {:?}", one(Interval::from_bounds(lo * 1e-8, hi * 1e-8), round));
            let mut m: Vec<_> = (0..=40).map(|i| format!("{:?}", one((lo + (hi - lo) * f64::from(i) / 40.0) * 1e-8, round))).collect();
            m.dedup();
            println!("   members {m:?}");
        }
    }
}
/// An arc whose chord is boxed about the zero, and a line at its stop.
#[test]
#[ignore = "review probe"]
fn a_boxed_chord_about_the_zero() {
    fn one<T: StoresFoot>(gap: T, below: f64) -> [(String, String); 2] {
        let f = T::from_f64;
        let (r, e) = (f(0.875), 1e-9);
        let band = Band::new(e, 10.0 * e).unwrap();
        let c = Curve3::circle(Point3::new(f(0.), f(0.), f(0.)), Vec3::unit_z(), Size::fixture(r), Vec3::unit_x());
        let l = Curve3::line(Point3::new(f(0.), f(-below * e), f(0.)), UnitVec3::exact_x());
        let (arc, line) = (Span::new(&c, (f(0.0), f(TAU) - gap / r)), Span::new(&l, (f(0.5), f(1.5))));
        [(&arc, &line), (&line, &arc)].map(|(a, b)| {
            let br = geom_core::k_stats::Bracket::open();
            let s = short(&meet(a, b, band));
            (s, verdict_line(&br.finish()))
        })
    }
    for (lo, hi, below) in [(0.8, 2.3, 1.6), (0.9, 1.9, 1.5), (0.95, 1.1, 1.05), (0.5, 20.0, 1.2)] {
        println!("box {lo}..{hi}: {:?}", one(Interval::from_bounds(lo * 1e-9, hi * 1e-9), below));
        for t in [0.0, 0.5, 1.0] { println!("   member {t}: {:?}", one((lo + (hi - lo) * t) * 1e-9, below)) }
    }
}

/// Case 496 of seed 21, by each way alone, its whole record.
#[test]
#[ignore = "review probe"]
fn trace_496() {
    fn go<T: StoresFoot>(d: [Option<T>; N], other: bool) {
        let mut r = Rng::from_seed(hash("21/496"));
        let c = case(&mut r, 1e-9);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let k = T::from_f64;
        let z = |x: Option<T>| x.unwrap_or(k(0.0));
        let (ca, cb) = (curve(&c.a, &[z(d[0]), z(d[1]), z(d[2])], d[3], d[6]), curve(&c.b, &[k(0.0); 3], None, None));
        let a = Span::new(&ca, (k(c.a.t[0]) + z(d[4]), k(c.a.t[1])));
        let b = Span::new(&cb, (k(c.b.t[0]) + z(d[7]), k(c.b.t[1])));
        let br = geom_core::k_stats::Bracket::open();
        let Method::Closed(arm) = method(a.carrier().kind(), b.carrier().kind()) else { panic!() };
        let mut found = super::Found::default();
        let ends = super::pose::end_candidates(&a, &b, &[], band);
        for e in &ends { found.read_end(&a, &b, e, band); }
        let way = super::pose::Way::new(other);
        let got = super::posed_meetings(arm, (&a, &b), (Coplanarity::Read, &way), (found, &super::pose::feet(&ends)), band);
        let rec = br.finish();
        println!("way {other}: {}", short(&got));
        for v in &rec.verdicts { print!("{}:{:?} ", v.predicate.to_string().rsplit("::").next().unwrap(), v.sign) }
        println!("| open {}", verdict_line(&rec));
        let p = super::pose::closed(arm, (&a, &b), (Coplanarity::Read, &super::pose::Way::new(other)), (&[], &super::pose::feet(&ends)), band);
        println!("pose {p:?}");
    }
    for other in [false, true] {
        for s in [1.0, 0.1, 1e-3, 1e-6] {
            let w = [0.006590419663779415 * s, 0., 0., 0., 0.0017118148001588438, 0., 0., 6.448299862593945e-9, 0.];
            println!("--- x scaled by {s}");
            go::<Interval>(lanes(&w), other);
        }
        go::<f64>([None; N], other);
    }
}

/// Two arcs that cross at right angles where the first is not moved: the
/// first a short one of the unit circle in `z = 0`, moved along its tangent
/// there by `±wide`.
#[test]
#[ignore = "review probe"]
fn a_short_arc_that_crosses_another_at_the_middle_of_its_box() {
    fn one<T: StoresFoot>(d: T, len: f64, swap: bool) -> (String, String) {
        let f = T::from_f64;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let ca = Curve3::circle(Point3::new(f(0.), d, f(0.)), Vec3::unit_z(), Size::fixture(f(1.0)), Vec3::unit_x());
        let cb = Curve3::circle(Point3::new(f(2.), f(0.), f(0.)), Vec3::unit_y(), Size::fixture(f(1.0)), Vec3::unit_x());
        let (a, b) = (Span::new(&ca, (f(-len), f(len))), Span::new(&cb, (f(PI - 1.0), f(PI + 1.0))));
        let br = geom_core::k_stats::Bracket::open();
        let s = short(&if swap { meet(&b, &a, band) } else { meet(&a, &b, band) });
        (s, verdict_line(&br.finish()))
    }
    for len in [0.01, 0.1] {
        for wide in [1e-6, 1e-3, 0.02, 0.05, 0.2] {
            for swap in [false, true] {
                println!("len {len} ±{wide} {swap}: box {:?} | the middle {:?}", one(Interval::from_bounds(-wide, wide), len, swap), one(0.0, len, swap));
            }
        }
    }
}

/// The pair above at the drive's own lane, the move one parameter: over
/// `PROBE_LENS` and `PROBE_WIDES`.
#[test]
#[ignore = "review probe"]
fn a_short_arc_over_a_symbolic_box() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Sym, SymBudget, SymRetry, SymRules};
    type L = Sym<Interval>;
    let list = |k: &str, d: &str| -> Vec<f64> {
        std::env::var(k).unwrap_or(d.into()).split(',').map(|x| x.parse().unwrap()).collect()
    };
    for len in list("PROBE_LENS", "0.1") {
        for wide in list("PROBE_WIDES", "0.02,0.05") {
            for swap in [false, true] {
                let budget = SymBudget { max_terms: 4096, max_degree: 128 };
                let said = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
                    let f = L::from_f64;
                    let d = L::param_over(ParamSymbol::new(1), Interval::from_bounds(-wide, wide), -wide, wide);
                    let band = Band::new(1e-9, 1e-8).unwrap();
                    let ca = Curve3::circle(Point3::new(f(0.), d, f(0.)), Vec3::unit_z(), Size::fixture(f(1.0)), Vec3::unit_x());
                    let cb = Curve3::circle(Point3::new(f(2.), f(0.), f(0.)), Vec3::unit_y(), Size::fixture(f(1.0)), Vec3::unit_x());
                    let (a, b) = (Span::new(&ca, (f(-len), f(len))), Span::new(&cb, (f(PI - 1.0), f(PI + 1.0))));
                    let br = geom_core::k_stats::Bracket::open();
                    let s = short(&if swap { meet(&b, &a, band) } else { meet(&a, &b, band) });
                    (s, verdict_line(&br.finish()))
                }).0;
                println!("len {len} ±{wide} {swap} at Sym<Interval>: {said:?}");
            }
        }
    }
}
