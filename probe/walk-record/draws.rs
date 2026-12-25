#![allow(dead_code)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, StoresFoot, Surface};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Interval, Point3, Real, Size, Tol, Vec3};
use test_utils::fuzz::Rng;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn unit(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}
fn lift<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn pt<T: Real>(v: Vec3<f64>) -> Point3<T> {
    Point3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}

/// A conic: centre, normal, reference, semi-axes (`None`, a circle), span.
#[derive(Clone, Copy, Debug)]
struct Arc {
    c: Vec3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    a: f64,
    b: Option<f64>,
    span: (f64, f64),
}
/// What the box's parameter `d` moves.
#[derive(Clone, Copy, Debug)]
enum Moves {
    Conic(Vec3<f64>),
    Size,
}
fn arc<T: StoresFoot>(k: &Arc, m: Moves, d: T) -> Curve3<T> {
    let (c, a) = match m {
        Moves::Conic(w) => (pt::<T>(k.c) + lift::<T>(w) * d, T::from_f64(k.a)),
        Moves::Size => (pt(k.c), T::from_f64(k.a) + d),
    };
    match k.b {
        None => Curve3::circle(c, lift(k.n), Size::fixture(a), lift(k.u)),
        Some(b) => Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, lift(k.n), lift(k.u)),
            Size::fixture(a),
            Size::fixture(T::from_f64(b)),
        )),
    }
}
#[derive(Clone, Copy, Debug)]
struct Face {
    kind: usize,
    o: Vec3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    r: f64,
    small: f64,
}
fn face<T: geom_core::Decide>(f: &Face) -> Surface<T> {
    let frame = geom::Frame::new(pt::<T>(f.o), lift(f.n), lift(f.u));
    let k = T::from_f64;
    let tol = Tol::witness();
    match f.kind {
        0 => Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(k(f.r), tol),
        },
        1 => Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(k(f.r), tol),
        },
        2 => Surface::Cone {
            frame,
            half_angle: geom::HalfAngle::fixture(k(f.r)),
        },
        _ => Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(k(f.r), k(f.small), tol),
        },
    }
}

/// An answer's class, its verdicts and what it leaves open.
type Read = (String, Vec<String>, Vec<String>);
fn recorded(work: impl FnOnce() -> String) -> Read {
    let bracket = geom_core::k_stats::Bracket::open();
    let class = work();
    let record = bracket.finish();
    let verdicts = record.verdicts.iter();
    let verdicts = verdicts.map(|v| format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role));
    let open = record.escalations.iter();
    (
        class,
        verdicts.collect(),
        open.map(|e| e.predicate().to_string()).collect(),
    )
}
/// The conic against the face: the pose and how many meetings, or a refusal
/// and how many were found.
fn crossed<T: geom_brep::ScalarLanes + StoresFoot>(k: &Arc, f: &Face, m: Moves, d: T) -> Read {
    use geom_brep::curve_face::Pose;
    let (c, s) = (arc(k, m, d), face::<T>(f));
    let span = Span::new(&c, (T::from_f64(k.span.0), T::from_f64(k.span.1)));
    recorded(|| match geom_brep::curve_face::cross(&span, &s, band()) {
        Ok(x) => {
            let pose = match x.pose {
                Pose::Lies(_) => "lies",
                // One answer by the pose's contract.
                Pose::Apart => "none",
                Pose::Isolated(_) if x.meetings.is_empty() => "none",
                Pose::Tangent(_) => "tangent",
                Pose::Through(_) => "through",
                Pose::Isolated(_) => "isolated",
            };
            format!("{pose} {}", x.meetings.len())
        }
        Err(r) => format!("refused {}", r.found.len()),
    })
}
/// The two conics: how many meetings and whether they share a run.
fn met<T: StoresFoot>(a: &Arc, b: &Arc, m: Moves, d: T) -> Read {
    let still = Moves::Conic(Vec3::new(0.0, 0.0, 0.0));
    let (ca, cb) = (arc(a, m, d), arc(b, still, T::from_f64(0.0)));
    let k = T::from_f64;
    let sa = Span::new(&ca, (k(a.span.0), k(a.span.1)));
    let sb = Span::new(&cb, (k(b.span.0), k(b.span.1)));
    recorded(|| match geom_brep::curve_pair::meet(&sa, &sb, band()) {
        Ok(x) => format!("met {} {}", x.points.len(), x.shares_a_run()),
        Err(_) => "refused".to_string(),
    })
}

/// A gap near the band: zero, within ε, about Kε and past it, or far.
fn gap(r: &mut Rng) -> f64 {
    let e = band().escalate();
    let s = if r.unit() < 0.5 { 1.0 } else { -1.0 };
    s * match (r.unit() * 6.0) as usize {
        0 => 0.0,
        1 => r.range(0.0, 0.15) * e,
        2 => r.range(0.1, 1.2) * e,
        3 => r.range(0.9, 4.0) * e,
        4 => r.log_uniform(4.0, 1e4) * e,
        _ => r.log_uniform(1e-5, 1e-1),
    }
}
fn span(r: &mut Rng) -> (f64, f64) {
    if r.unit() < 0.4 {
        return (-PI, PI);
    }
    let lo = r.range(-PI, PI);
    (lo, lo + r.range(0.05, TAU))
}
fn width(r: &mut Rng) -> f64 {
    r.log_uniform(1e-4, 1e4) * band().escalate()
}

/// A conic beside a surface.
fn face_draw(r: &mut Rng, case: usize) -> (Arc, Face, Moves) {
    let e = band().zero();
    let kind = case % 4;
    let n = unit(r);
    let (u, v) = n.orthonormal_basis();
    let phi = r.range(-PI, PI);
    let (u, v) = (u * phi.cos() + v * phi.sin(), v * phi.cos() - u * phi.sin());
    let o = unit(r)
        * if r.unit() < 0.3 {
            0.0
        } else {
            r.log_uniform(0.1, 50.0)
        };
    let size = |r: &mut Rng| {
        if r.unit() < 0.25 {
            r.log_uniform(20.0 * e, 1e-4)
        } else {
            r.log_uniform(1e-3, 1e3)
        }
    };
    let big = if kind == 3 {
        r.log_uniform(1e-2, 1e3)
    } else {
        size(r)
    };
    let f = Face {
        kind,
        o,
        n,
        u,
        r: if kind == 2 { r.range(0.15, 1.4) } else { big },
        small: big * r.range(0.05, 0.9),
    };
    let a = match r.unit() {
        x if x < 0.4 => size(r),
        x if x < 0.7 => big * r.range(0.05, 0.95),
        _ => big,
    };
    let g = gap(r);
    // A point on the surface, its outward normal and the two tangents.
    let along = if kind == 2 {
        a * r.range(0.5, 4.0)
    } else {
        r.range(-2.0, 2.0) * big
    };
    let (p, w, t1, t2) = match kind {
        0 => (o + u * f.r, u, v, n),
        1 => (o + u * f.r + n * along, u, v, n),
        2 => {
            let (s, c) = f.r.sin_cos();
            let gen_ = n * c + u * s;
            (o + gen_ * along, u * c - n * s, v, gen_)
        }
        _ => {
            let psi = r.range(-PI, PI);
            let w = u * psi.cos() + n * psi.sin();
            (
                o + u * f.r + w * f.small,
                w,
                v,
                n * psi.cos() - u * psi.sin(),
            )
        }
    };
    let turn = r.range(-PI, PI);
    let t = if r.unit() < 0.4 {
        if r.unit() < 0.5 { t1 } else { t2 }
    } else {
        t1 * turn.cos() + t2 * turn.sin()
    };
    let mut dir = w;
    let (c, nn, uu, a) = match (r.unit() * 8.0) as usize {
        // Beside it outside, plane through the normal: touches from outside.
        0 | 1 => (p + w * (a + g), t, w * -1.0, a),
        // Inside: touches from inside, or crosses.
        2 => (p - w * (a + g), t, w, a),
        // A circle on it: great, rim or tube circle, moved off by the gap.
        3 | 4 => match kind {
            0 => (o + w * g, t, w, f.r),
            1 => (o + n * along, n, u, (f.r + g).max(f.r * 0.1)),
            2 => {
                dir = n;
                (
                    o + n * (along * f.r.cos() + g),
                    n,
                    u,
                    along.abs().max(1e-6) * f.r.sin(),
                )
            }
            _ if r.unit() < 0.5 => (o + u * (f.r + g), v, u, f.small),
            _ => {
                let psi = r.range(-PI, PI);
                dir = n;
                (
                    o + n * (f.small * psi.sin() + g),
                    n,
                    u,
                    f.r + f.small * psi.cos(),
                )
            }
        },
        // In the tangent plane, touching at its own rim.
        5 => (p + w * g + t1 * a, w, t1 * -1.0, a),
        // Through the axis' point (a cone's apex), or across it at large.
        6 if kind == 2 => (o + t * (a + g), unit(r), t * -1.0, a),
        6 => (p + unit(r) * a * r.range(0.0, 1.5), unit(r), t, a),
        // Tilted, crossing at p.
        _ => {
            let m = unit(r);
            let q = m.orthonormal_basis().0;
            (p + q * a + w * g, m, q * -1.0, a)
        }
    };
    let uu = (uu - nn * uu.dot(nn)).normalize();
    let spun = r.range(-PI, PI);
    let uu = if r.unit() < 0.5 {
        uu
    } else {
        uu * spun.cos() + nn.cross(uu) * spun.sin()
    };
    let b = (r.unit() < 0.3).then(|| a * r.range(0.2, 0.999));
    let m = match r.unit() {
        x if x < 0.6 => Moves::Conic(dir),
        x if x < 0.8 => Moves::Conic(unit(r)),
        _ => Moves::Size,
    };
    (
        Arc {
            c,
            n: nn,
            u: uu,
            a,
            b,
            span: span(r),
        },
        f,
        m,
    )
}

/// Two conics that share a point, or stand a gap apart there, their spans
/// ending at it or running through it.
fn pair_draw(r: &mut Rng) -> (Arc, Arc, Moves) {
    let p = unit(r) * r.log_uniform(0.01, 50.0);
    let na = unit(r);
    let (ua, _) = na.orthonormal_basis();
    let ta = na.cross(ua);
    // `b`'s tangent at the point: across `a`, along it, or shallow to it.
    let lean = match (r.unit() * 4.0) as usize {
        0 => PI / 2.0,
        1 => 0.0,
        2 => r.log_uniform(1e-8, 1e-1),
        _ => r.range(0.0, PI),
    };
    let tilt = match (r.unit() * 4.0) as usize {
        0 => PI / 2.0,
        1 => r.log_uniform(1e-8, 1e-1),
        _ => r.range(0.0, PI),
    };
    let ub = ua * lean.cos() + (ta * lean.sin());
    let ub = if r.unit() < 0.5 { ub } else { unit(r) };
    let perp = (na - ub * na.dot(ub)).normalize();
    let nb = perp * tilt.cos() + ub.cross(perp) * tilt.sin();
    let (a, b) = (
        r.log_uniform(1e-3, 1e3),
        if r.unit() < 0.3 {
            0.0
        } else {
            r.log_uniform(1e-2, 1e2)
        },
    );
    let b = if b == 0.0 { a } else { b };
    let g = gap(r);
    let off = match (r.unit() * 3.0) as usize {
        0 => na,
        1 => ua,
        _ => unit(r),
    };
    let ends = |r: &mut Rng| match (r.unit() * 4.0) as usize {
        0 => (0.0, r.range(0.05, PI)),
        1 => (-r.range(0.05, PI), 0.0),
        2 => (-PI, PI),
        _ => (-r.range(0.02, 3.0), r.range(0.02, 3.0)),
    };
    let (sa, sb) = (ends(r), ends(r));
    let e = |r: &mut Rng, x: f64| (r.unit() < 0.25).then(|| x * r.range(0.2, 0.999));
    let (ea, eb) = (e(r, a), e(r, b));
    let m = match r.unit() {
        x if x < 0.4 => Moves::Conic(off),
        x if x < 0.8 => Moves::Conic(unit(r)),
        _ => Moves::Size,
    };
    (
        Arc {
            c: p - ua * a + off * g,
            n: na,
            u: ua,
            a,
            b: ea,
            span: sa,
        },
        Arc {
            c: p - ub * b,
            n: nb,
            u: ub,
            a: b,
            b: eb,
            span: sb,
        },
        m,
    )
}

/// The box of one draw, its ends, and three members inside.
struct Held {
    over: (f64, f64),
    members: [f64; 5],
}
/// A box about the drawn place, no wider than a tenth of `size`.
fn held(r: &mut Rng, size: f64) -> Held {
    let w = width(r).min(size * 0.1);
    let shift = r.range(-1.0, 1.0) * w;
    let (lo, hi) = (shift - w / 2.0, shift + w / 2.0);
    let members = [lo, hi, shift, lo + w * r.unit(), lo + w * r.unit()];
    Held {
        over: (lo, hi),
        members,
    }
}
impl Held {
    /// Every member of a box that leaves nothing open, beside what the box
    /// reads: `told` says what is wrong with one. Nothing for a box left open.
    fn first_wrong(
        &self,
        over: impl Fn(Interval) -> Read,
        at: impl Fn(f64) -> Read,
        told: impl Fn(&Read, &Read) -> bool,
    ) -> Option<String> {
        let (lo, hi) = self.over;
        let whole = over(Interval::from_bounds(lo, hi));
        if !whole.2.is_empty() {
            return None;
        }
        self.members.iter().find_map(|&d| {
            let one = at(d);
            told(&whole, &one).then(|| {
                let same = whole.1.iter().zip(&one.1).take_while(|(x, y)| x == y);
                let i = same.count();
                format!(
                    "box ({lo:e}, {hi:e}) reads {}, its member {d:e} {}; at verdict {i} {:?} against {:?}; the member leaves open {:?}",
                    whole.0, one.0, whole.1.get(i), one.1.get(i), one.2
                )
            })
        })
    }
}

/// Whether a member refuses, and leaves nothing open but its own walk's cuts and
/// where the window they left stands.
fn refused_by_its_own_walk(member: &Read) -> bool {
    let walks = |name: &String| name.contains("::Sub") || name.contains("WindowRead::Gap");
    member.0.starts_with("refused") && !member.2.is_empty() && member.2.iter().all(walks)
}

/// The draw of `seed` against a surface of `kind` (sphere, wall, cone, torus).
///
/// **What it does not hold of:** a member that refuses by its own walk
/// ([`refused_by_its_own_walk`]). A walk refuses the piece that it could not
/// settle, and a member that cuts elsewhere refuses another. The box's stands
/// clear of the span, and no member has a meeting on it; a member's own may
/// reach the span's end.
fn face_case(kind: usize, seed: u64) -> Option<String> {
    let mut r = Rng::from_seed(seed);
    let (k, f, m) = face_draw(&mut r, kind);
    held(&mut r, k.a.min(k.b.unwrap_or(k.a))).first_wrong(
        |d| crossed(&k, &f, m, d),
        |d| crossed(&k, &f, m, d),
        |whole, one| whole != one && !refused_by_its_own_walk(one),
    )
}
/// The draw of `seed`, two conics.
///
/// **What it does not hold of, neither of them the window's or the planes'
/// screen's:** a member that is left open itself, whose box is not, by its
/// spans' ends (`SpanRead::On`); and a record that parts by which conic is read
/// across the other
/// (`work/boxfinish/which-conic-is-read-across-the-other-parts-a-box-from-its-members.md`)
/// or by which road says that the found meetings are all.
fn pair_case(seed: u64) -> Option<String> {
    let mut r = Rng::from_seed(seed);
    let (a, b, m) = pair_draw(&mut r);
    held(&mut r, a.a.min(b.a)).first_wrong(
        |d| met(&a, &b, m, d),
        |d| met(&a, &b, m, d),
        |whole, one| whole.0 != one.0 && one.2.is_empty(),
    )
}


use geom_brep::curve_face::carrier_distance::{departure, Leaves};
use geom_brep::curve_pair::SpanEnd;
use geom_core::sym::{with_session_retry, ParamSymbol, SymBudget, SymRetry, SymRules};
use geom_core::Sym;
use std::collections::BTreeMap;

fn leaves<T: geom_brep::ScalarLanes + StoresFoot>(k: &Arc, f: &Face, m: Moves, from: SpanEnd, d: T) -> Read {
    let (c, s) = (arc(k, m, d), face::<T>(f));
    let span = Span::new(&c, (T::from_f64(k.span.0), T::from_f64(k.span.1)));
    recorded(|| match departure(geom_brep::curve_face::CrossRead::Apart, &span, from, &s, band()) {
        Ok(Leaves::Above) => "Above".into(), Ok(Leaves::Below) => "Below".into(), Ok(Leaves::On) => "On".into(),
        Err(_) => "refused".into(),
    })
}
/// The span's end moved to (or just beside) a place the whole turn meets the surface at.
fn snapped(r: &mut Rng, k: &mut Arc, f: &Face, m: Moves, d: f64) {
    if r.unit() < 0.35 { return; }
    let mut whole = *k; whole.span = (-PI, PI);
    let (c, s) = (arc(&whole, m, d), face::<f64>(f));
    let span = Span::new(&c, whole.span);
    let at: Vec<f64> = match geom_brep::curve_face::cross(&span, &s, band()) {
        Ok(x) => x.meetings.iter().map(|q| q.place.value()).collect(),
        Err(x) => x.windows.iter().map(|w| 0.5 * (w.window.0 + w.window.1)).chain(x.found.iter().map(|q| q.place.value())).collect(),
    };
    let mut at = at; at.sort_by(f64::total_cmp);
    if at.is_empty() { return; }
    let t = at[(r.unit() * at.len() as f64) as usize % at.len()];
    let e = band().zero() / k.a;
    let off = match (r.unit() * 5.0) as usize {
        0 | 1 => 0.0,
        2 => r.range(-3.0, 3.0) * e,
        3 => r.range(-30.0, 30.0) * e,
        _ => r.log_uniform(1e-7, 1e-2) * if r.unit() < 0.5 { 1.0 } else { -1.0 },
    };
    let len = if r.unit() < 0.15 { TAU } else { r.range(0.05, 6.0) };
    k.span = if r.unit() < 0.5 { (t + off, t + off + len) } else { (t + off - len, t + off) };
}
type Tally = BTreeMap<String, (usize, String)>;
fn note(t: &mut Tally, k: &str, w: impl FnOnce() -> String) { let w = w(); if std::env::var_os("ALL").is_some() && !w.is_empty() { eprintln!("{k}\t{w}"); } let w = || w; let e = t.entry(k.into()).or_insert_with(|| (0, w())); e.0 += 1; }
fn sym(lo: f64, hi: f64, go: impl FnOnce(Sym<Interval>) -> Read) -> Read {
    let b = SymBudget { max_terms: 4096, max_degree: 128 };
    with_session_retry(b, SymRules::shipped(), SymRetry::kept_atom(), || go(Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi))).0
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (mode, n, base) = (a[1].as_str(), a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap());
    let out: Vec<(Tally, String)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..4u64).map(|w| std::thread::Builder::new().stack_size(16 << 20).spawn_scoped(s, move || {
            let mut t = Tally::new(); let mut t_ = Tally::new(); let mut dump = String::new();
            for i in (w..n).step_by(4) {
                let seed = (base + i).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let kind = (i / 4 % 4) as usize;
                let mut r = Rng::from_seed(seed);
                if mode == "pairs" {
                    let (a, b, m) = pair_draw(&mut r);
                    let h = held(&mut r, a.a.min(b.a));
                    let nom = met(&a, &b, m, h.members[2]);
                    let said = met(&a, &b, m, Interval::from_bounds(h.over.0, h.over.1));
                    dump += &format!("{i} {}\n", nom.0);
                    if !said.2.is_empty() { note(&mut t, "pair box open", String::new); continue }
                    note(&mut t, &format!("pair box closed: {}", said.0), String::new);
                    for d in h.members { let one = met(&a, &b, m, d);
                        if one.0 != said.0 && one.2.is_empty() { note(&mut t, "PAIR WRONG", || format!("i={i} box {} member {} same-rec-as-nominal {}", said.0, one.0, said.1 == nom.1)); }
                        else if one.0 != said.0 { note(&mut t, "pair member open and other", || format!("i={i} box {} member {} {:?}", said.0, one.0, one.2)); } }
                    continue;
                }
                let (mut k, f, m) = face_draw(&mut r, kind);
                let h = held(&mut r, k.a.min(k.b.unwrap_or(k.a)));
                snapped(&mut r, &mut k, &f, m, h.members[2]);
                if mode == "touch" {
                    // Whole turns that start at a touch or just beside one, both ends.
                    let d = h.members[2];
                    let (c, s) = (arc(&k, m, d), face::<f64>(&f));
                    if reach_none(&s) { continue }
                    let dist = |t: f64| geom_brep::curve_face::carrier_distance::distance(&s, c.eval(t)).map_or(0.0, |q| q.0);
                    let at: Vec<f64> = match geom_brep::curve_face::cross(&Span::new(&c, (-PI, PI)), &s, band()) {
                        Ok(x) => x.meetings.iter().filter(|_| matches!(x.pose, geom_brep::curve_face::Pose::Tangent(_))).map(|q| q.place.value()).collect(),
                        Err(x) => x.windows.iter().map(|w| 0.5 * (w.window.0 + w.window.1)).collect(),
                    };
                    if at.is_empty() { continue }
                    let mut t0 = at[(r.unit() * at.len() as f64) as usize % at.len()];
                    let mut st = 1e-3; for _ in 0..40 { for q in [t0 - st, t0 + st] { if dist(q).abs() < dist(t0).abs() { t0 = q; } } st *= 0.7; }
                    let e = band().zero() / k.a;
                    let off = if r.unit() < 0.2 { 0.0 } else { r.log_uniform(0.1, 1e2) * e * if r.unit() < 0.5 { 1.0 } else { -1.0 } };
                    k.span = (t0 + off, t0 + off + TAU);
                    let (lo, hi) = h.over;
                    // The first side the arc is decided on, walking from an end.
                    let truth = |from: SpanEnd, d: f64| -> &'static str {
                        let (c, s) = (arc(&k, m, d), face::<f64>(&f));
                        let mut u = 1e-9f64.max(1e-10 / k.a);
                        while u < PI { let t = if from == SpanEnd::Start { k.span.0 + u } else { k.span.1 - u };
                            let v = geom_brep::curve_face::carrier_distance::distance(&s, c.eval(t)).map_or(0.0, |q| q.0);
                            if v > band().escalate() { return "Above" } if v < -band().escalate() { return "Below" }
                            u = u * 1.003 + 1e-7; }
                        "none"
                    };
                    for from in [SpanEnd::Start, SpanEnd::Stop] {
                        let one = leaves(&k, &f, m, from, d); let want = truth(from, d);
                        let v = if one.0 == "refused" { "refused" } else if one.0 == want || (one.0 == "On" && want == "none") { "right" } else { "WRONG" };
                        let over = one.1.iter().any(|v| v.contains("WindowAtEnd:Zero"));
                        note(&mut t_, &format!("touch f64 {from:?} over={over} {v}"), || format!("i={i} kind {kind} a {:e} off/eps {:.2} got {} want {want} least {:e} open {}", k.a, off / e, one.0, dist(t0), one.2.len()));
                        let b = leaves(&k, &f, m, from, Interval::from_bounds(lo, hi));
                        if !b.2.is_empty() { note(&mut t_, "touch box open", String::new); continue }
                        for d in h.members { let one = leaves(&k, &f, m, from, d); let want = truth(from, d);
                            let over = b.1.iter().any(|v| v.contains("WindowAtEnd:Zero"));
                            let v = if b.0 == "refused" { "refused" } else if one.0 == b.0 { "as member" } else { "PARTS" };
                            note(&mut t_, &format!("touch box closed over={over} {v}"), || format!("i={i} kind {kind} {from:?} box {} member {} want {want} {:?} over {:?}", b.0, one.0, one.2, h.over)); }
                    }
                    continue;
                }
                if mode == "seam" {
                    // f64 alone: a whole turn from a found root; the side just inside each end.
                    let d = h.members[2];
                    let (c, s) = (arc(&k, m, d), face::<f64>(&f));
                    let Ok(x) = geom_brep::curve_face::cross(&Span::new(&c, (-PI, PI)), &s, band()) else { continue };
                    let at: Vec<f64> = x.meetings.iter().map(|q| q.place.value()).collect();
                    if at.len() != 2 || (at[0] - at[1]).abs() < 0.2 || (at[0] - at[1]).abs() > TAU - 0.2 { continue }
                    k.span = (at[0], at[0] + TAU);
                    let gap = (at[1] - at[0]).rem_euclid(TAU);
                    let side = |t: f64| geom_brep::curve_face::carrier_distance::distance(&s, c.eval(t)).map(|q| q.0);
                    for (from, t) in [(SpanEnd::Start, at[0] + gap / 2.0), (SpanEnd::Stop, at[0] + (gap + TAU) / 2.0)] {
                        let Some(true_side) = side(t) else { continue };
                        if true_side.abs() < 1e-6 { continue }
                        let got = leaves(&k, &f, m, from, d);
                        let want = if true_side > 0.0 { "Above" } else { "Below" };
                        note(&mut t_, &format!("seam {from:?} {} open={}", if got.0 == want { "right" } else if got.0 == "refused" { "refused" } else { "WRONG" }, got.2.len().min(1)), || format!("i={i} kind {kind} got {} want {want} by {true_side:e}", got.0));
                    }
                    continue;
                }
                if mode == "show" { if ![34515u64, 38179].contains(&i) { continue }
                    let (c, s) = (arc(&k, m, h.members[2]), face::<f64>(&f));
                    println!("i={i} a {} f.r {:e} span {:?}", k.a, f.r, k.span);
                    for q in [1e-11, 1e-10, 3e-10, 1e-9, 3e-9, 1e-8, 1e-7] { println!("   stop-{q:e}: {:e}", geom_brep::curve_face::carrier_distance::distance(&s, c.eval(k.span.1 - q)).map_or(0.0, |q| q.0)); }
                    continue; }
                if mode == "judge" {
                    if reach_none(&face::<f64>(&f)) { continue }
                    let d = h.members[2];
                    let (c, s) = (arc(&k, m, d), face::<f64>(&f));
                    let dist = |t: f64| geom_brep::curve_face::carrier_distance::distance(&s, c.eval(t)).map_or(0.0, |q| q.0);
                    let len = k.span.1 - k.span.0;
                    for from in [SpanEnd::Start, SpanEnd::Stop] {
                        let end = if from == SpanEnd::Start { k.span.0 } else { k.span.1 };
                        let mut u = 1e-9f64.max(1e-10 / k.a); let (mut want, mut deep, mut upto) = ("none", 0.0f64, 0.0);
                        while u < len { let v = dist(if from == SpanEnd::Start { end + u } else { end - u });
                            if want == "none" && v.abs() > band().escalate() { want = if v > 0.0 { "Above" } else { "Below" }; }
                            if want != "none" { if v.signum() == if want == "Above" { 1.0 } else { -1.0 } { deep = deep.max(v.abs()); upto = u } else { break } }
                            u = u * 1.003 + 1e-7; }
                        let one = leaves(&k, &f, m, from, d);
                        let v = if one.0 == "refused" { "refused" } else if one.0 == want { "right" } else if want == "none" || one.0 == "On" { "On-or-none" } else { "WRONG" };
                        let near = if deep < 3.0 * band().escalate() { "first stretch under 3Ke" } else if upto * k.a < 100.0 * band().escalate() { "first stretch under 100Ke long" } else { "plain" };
                        let over = one.1.iter().any(|v| v.contains("WindowAtEnd:Zero"));
                        let first = if v == "WRONG" || v == "refused" { near } else { "" };
                        note(&mut t_, &format!("judge {from:?} {v} over={over} {first}"), || format!("i={i} kind {kind} a {:e} at-end {:e} got {} want {want} deep {deep:e} upto {upto:e} open {:?}", k.a, dist(end), one.0, one.2.iter().take(2).collect::<Vec<_>>()));
                    }
                    continue;
                }
                if mode == "f64" {
                    let (c, s) = (arc(&k, m, h.members[2]), face::<f64>(&f));
                    let span = Span::new(&c, k.span);
                    let x = geom_brep::curve_face::cross(&span, &s, band());
                    let d = |e| leaves(&k, &f, m, e, h.members[2]).0;
                    let refused = x.is_err();
                    dump += &format!("{i} {refused} {} {} {}\n", format!("{x:?}").replace('\n', " "), d(SpanEnd::Start), d(SpanEnd::Stop));
                    continue;
                }
                let lane = |go: &dyn Fn(Lane) -> Read| if mode == "sym" { sym(h.over.0, h.over.1, |d| go(Lane::S(d))) } else { go(Lane::I(Interval::from_bounds(h.over.0, h.over.1))) };
                let whole = lane(&|l| match l { Lane::S(d) => crossed(&k, &f, m, d), Lane::I(d) => crossed(&k, &f, m, d) });
                if whole.2.is_empty() {
                    note(&mut t, &format!("cross box closed: {}", whole.0), String::new);
                    for d in h.members { let one = crossed(&k, &f, m, d);
                        if one == whole { continue }
                        let tell = || format!("i={i} kind {kind} box {} member {} open {:?}", whole.0, one.0, one.2);
                        if refused_by_its_own_walk(&one) { note(&mut t, &format!("cross exempt, box {}", whole.0), tell); }
                        else if one.0 != whole.0 { note(&mut t, "CROSS WRONG ANSWER", tell); } else { note(&mut t, "cross record parts, answer same", || { let at = whole.1.iter().zip(&one.1).take_while(|(x, y)| x == y).count(); format!("i={i} kind {kind} {}: parts at {:?} | {:?}", whole.0, whole.1.get(at), one.1.get(at)) }); } }
                } else { note(&mut t, if whole.0.starts_with("refused") { "cross box open, refused" } else { "cross box open, answered" }, String::new); }
                for from in [SpanEnd::Start, SpanEnd::Stop] {
                    let b = lane(&|l| match l { Lane::S(d) => leaves(&k, &f, m, from, d), Lane::I(d) => leaves(&k, &f, m, from, d) });
                    if !b.2.is_empty() { note(&mut t, "departure box open", String::new); continue }
                    note(&mut t, &format!("departure box closed: {}", b.0), String::new);
                    let nom = leaves(&k, &f, m, from, h.members[2]);
                    let at_end = b.1.iter().any(|v| v.contains("WindowAtEnd:Zero"));
                    for d in h.members { let one = leaves(&k, &f, m, from, d);
                        if one.0 == b.0 { continue }
                        let tag = format!("DEPARTURE {} at_end={at_end} rec==nominal {}", if b.0 == "refused" || one.0 == "refused" { "refusal parts" } else { "WRONG SIDE" }, b.1 == nom.1);
                        note(&mut t, &tag, || format!("i={i} kind {kind} {from:?} box {} member {} {:?} over {:?} d={d:e} box-verdicts {:?} member {:?} box-cross {} member-cross {} arc {k:?} face {f:?}", b.0, one.0, one.2, h.over, b.1, one.1, whole.0, crossed(&k, &f, m, d).0)); }
                }
            }
            t.extend(t_); (t, dump)
        }).unwrap()).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut all = Tally::new(); let mut dump = String::new();
    for (t, d) in out { dump += &d; for (k, (n, w)) in t { let e = all.entry(k).or_insert((0, w)); e.0 += n; } }
    for (k, (n, w)) in all { println!("{n:>7}  {k}   {}", w.chars().take(700).collect::<String>()); }
    if let Some(p) = a.get(4) { std::fs::write(p, dump).unwrap(); }
}
enum Lane { S(Sym<Interval>), I(Interval) }

fn reach_none(s: &Surface<f64>) -> bool { matches!(s, Surface::Cone { .. }) }
