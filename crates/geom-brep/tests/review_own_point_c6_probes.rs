//! Review probes for PR 11769 ("a span's end is on its own span by its
//! name"). They assert nothing: each writes what `curve_pair::meet` answers
//! over a population to the file named by `C6_OUT`, and does nothing where
//! that is unset. The same file builds on the PR's base, and the two outputs
//! are compared outside (`review/compare.py`).
//!
//! - `C6_MODE=f64`: each pair at `f64`, both orders, the whole answer and
//!   its record.
//! - `C6_MODE=box`: each pair over a box at `Interval`, and where the box
//!   answers, the members of the box at `f64`: its centre, its corners and
//!   random ones.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::expect_used,
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::print_stdout,
    clippy::type_complexity,
    missing_docs
)]

use core::f64::consts::TAU;
use std::fmt::Write as _;
use std::io::Write as _;

use geom::{Curve3, StoresFoot};
use geom_brep::curve_pair::{Hit, MeetRefusal, Meetings, Span, SpanEnd, meet};
use geom_core::{Band, Interval, Point3, Real, Size, Tol, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn lift<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn pt<T: Real>(v: Vec3<f64>) -> Point3<T> {
    Point3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn unit(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}
fn perp(r: &mut Rng, n: Vec3<f64>) -> Vec3<f64> {
    loop {
        let w = unit(r);
        let p = w - n * w.dot(n);
        if p.norm() > 0.2 {
            return p.normalize();
        }
    }
}

/// A curve and its span, with the half widths of what a box moves.
#[derive(Clone, Debug)]
struct Crv {
    /// 0 a line, 1 a circle, 2 an ellipse.
    kind: u8,
    c: Vec3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    a: f64,
    b: f64,
    span: (f64, f64),
    endless: bool,
    dir: Vec3<f64>,
    h_move: f64,
    h_size: f64,
    h_t0: f64,
    h_t1: f64,
}

/// Where a scalar of the pair comes from: a box, or one member of it.
trait Lane {
    type T: StoresFoot;
    fn v(&mut self, mid: f64, half: f64) -> Self::T;
    /// Whether to read as the PR's base did.
    fn base(&self) -> bool {
        std::env::var_os("C6_BASE").is_some()
    }
}
struct Boxed(bool);
impl Lane for Boxed {
    type T = Interval;
    fn base(&self) -> bool {
        self.0
    }
    fn v(&mut self, mid: f64, half: f64) -> Interval {
        if half == 0.0 {
            <Interval as Real>::from_f64(mid)
        } else {
            Interval::from_bounds(mid - half, mid + half)
        }
    }
}
/// The member at `s`, each in −1 to 1, one for each scalar in the order asked.
struct Member {
    s: [f64; 10],
    i: usize,
}
impl Lane for Member {
    type T = f64;
    fn v(&mut self, mid: f64, half: f64) -> f64 {
        let s = self.s[self.i];
        self.i += 1;
        if half == 0.0 { mid } else { mid + s * half }
    }
}

/// A member with its tangent: each boxed scalar moves at its half width.
struct Dualed {
    s: [f64; 10],
    i: usize,
    base: bool,
}
impl Lane for Dualed {
    type T = geom_core::Dual<f64>;
    fn base(&self) -> bool {
        self.base
    }
    fn v(&mut self, mid: f64, half: f64) -> Self::T {
        let s = self.s[self.i];
        self.i += 1;
        if half == 0.0 {
            geom_core::Dual::constant(mid)
        } else {
            geom_core::Dual::new(mid + s * half, half)
        }
    }
}
/// The box, each boxed scalar a symbol.
struct Symbolic {
    i: u32,
    base: bool,
}
impl Lane for Symbolic {
    type T = geom_core::Sym<Interval>;
    fn base(&self) -> bool {
        self.base
    }
    fn v(&mut self, mid: f64, half: f64) -> Self::T {
        self.i += 1;
        if half == 0.0 {
            <Self::T as Real>::from_f64(mid)
        } else {
            let (lo, hi) = (mid - half, mid + half);
            geom_core::Sym::param_over(
                geom_core::sym::ParamSymbol::new(u64::from(self.i)),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        }
    }
}

fn curve<L: Lane>(k: &Crv, lane: &mut L) -> (Curve3<L::T>, (L::T, L::T)) {
    let d = lane.v(0.0, k.h_move);
    let c = pt::<L::T>(k.c) + lift::<L::T>(k.dir) * d;
    let a = lane.v(k.a, k.h_size);
    let curve = match k.kind {
        0 => Curve3::line(c, UnitVec3::along(lift(k.u))),
        1 => Curve3::circle(c, lift(k.n), Size::fixture(a), lift(k.u)),
        _ => Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, lift(k.n), lift(k.u)),
            Size::fixture(a),
            Size::fixture(<L::T as Real>::from_f64(k.b)),
        )),
    };
    let span = (lane.v(k.span.0, k.h_t0), lane.v(k.span.1, k.h_t1));
    (curve, span)
}

fn hit<T>(h: &Hit<T>) -> &'static str {
    match h {
        Hit::On { .. } => "On",
        Hit::End(SpanEnd::Start) => "S",
        Hit::End(SpanEnd::Stop) => "E",
    }
}
fn head(s: &str) -> String {
    s.split(['(', '{', ' ']).next().unwrap_or("").to_owned()
}

/// An answer: its shape, the whole of it, its verdicts and what it left open.
struct Out {
    shape: String,
    whole: String,
    verdicts: Vec<String>,
    open: Vec<String>,
}

fn shape<T: Real + core::fmt::Debug>(got: &Result<Meetings<T>, MeetRefusal<T>>) -> String {
    match got {
        Ok(m) => {
            let mut s = format!("met {} run={}", m.points.len(), m.shared.is_some());
            for p in &m.points {
                let kind = head(&format!("{:?}", p.kind));
                let _ = write!(s, " ({},{},{kind})", hit(&p.on_a), hit(&p.on_b));
            }
            let _ = write!(s, " beside={}", m.beside.len());
            if m.undecided.is_some() {
                s.push_str(" undecided");
            }
            s
        }
        Err(r) => format!("refused {}", head(&format!("{:?}", r.fault))),
    }
}

fn run<L: Lane>(a: &Crv, b: &Crv, lane: &mut L, swap: bool) -> Out
where
    L::T: core::fmt::Debug,
{
    let (ca, ra) = curve(a, lane);
    let (cb, rb) = curve(b, lane);
    let work = std::panic::AssertUnwindSafe(|| {
        let (mut sa, mut sb) = (Span::new(&ca, ra), Span::new(&cb, rb));
        if a.endless {
            sa = sa.endless();
        }
        if b.endless {
            sb = sb.endless();
        }
        geom_brep::curve_pair::C6_BASE.store(lane.base(), core::sync::atomic::Ordering::Relaxed);
        let bracket = geom_core::k_stats::Bracket::open();
        let got = if swap {
            meet(&sb, &sa, band())
        } else {
            meet(&sa, &sb, band())
        };
        let record = bracket.finish();
        (shape(&got), format!("{got:?}"), record)
    });
    match std::panic::catch_unwind(work) {
        Ok((shape, whole, record)) => Out {
            shape,
            whole,
            verdicts: record
                .verdicts
                .iter()
                .map(|v| format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role))
                .collect(),
            open: record
                .escalations
                .iter()
                .map(|e| e.predicate().to_string())
                .collect(),
        },
        Err(_) => Out {
            shape: "PANIC".to_owned(),
            whole: "PANIC".to_owned(),
            verdicts: Vec::new(),
            open: Vec::new(),
        },
    }
}

/// A distance in zeros: at, inside, about and past each edge of the band.
fn zeros(r: &mut Rng) -> f64 {
    const AT: [f64; 18] = [
        0.0, 0.0, 0.2, 0.5, 0.9, 0.99, 1.0, 1.01, 1.5, 3.0, 5.0, 9.0, 9.9, 10.0, 10.1, 12.0, 15.0,
        20.0,
    ];
    let k = band().k() / 10.0;
    if r.unit() < 0.7 {
        let x = AT[r.below(AT.len())];
        if x > 1.5 { x * k } else { x }
    } else {
        r.range(0.0, 20.0) * k
    }
}

fn at(k: &Crv, t: f64) -> (Vec3<f64>, Vec3<f64>) {
    let mut lane = Member { s: [0.0; 10], i: 0 };
    let (c, _) = curve(k, &mut lane);
    let p = c.eval(t);
    let d = c.deriv(t);
    (
        Vec3::new(p.x, p.y, p.z),
        Vec3::new(d.x, d.y, d.z),
    )
}

fn blank(kind: u8) -> Crv {
    let z = Vec3::new(0.0, 0.0, 0.0);
    Crv {
        kind,
        c: z,
        n: Vec3::new(0.0, 0.0, 1.0),
        u: Vec3::new(1.0, 0.0, 0.0),
        a: 1.0,
        b: 0.5,
        span: (0.0, 1.0),
        endless: false,
        dir: z,
        h_move: 0.0,
        h_size: 0.0,
        h_t0: 0.0,
        h_t1: 0.0,
    }
}

/// A pair: an end of the first stands a few zeros from the second, at a
/// point inside it or beside one of its ends, in one plane or not.
fn draw(r: &mut Rng) -> (Crv, Crv, String) {
    let e = band().zero();
    let size = |r: &mut Rng| {
        if r.unit() < 0.15 {
            r.log_uniform(1e-3, 1e-1)
        } else {
            r.log_uniform(0.1, 30.0)
        }
    };
    let mut a = blank(r.below(3) as u8);
    a.n = unit(r);
    a.u = perp(r, a.n);
    a.c = unit(r)
        * if r.unit() < 0.3 {
            0.0
        } else {
            r.log_uniform(0.1, 30.0)
        };
    a.a = size(r);
    a.b = a.a * r.range(0.2, 0.9);
    let mut note = String::new();
    let lo = r.range(-3.0, 3.0);
    if a.kind == 0 {
        a.span = (lo, lo + r.log_uniform(1e-3, 10.0));
    } else if r.unit() < 0.45 {
        // All but closed: the two ends a few zeros apart.
        a.span = (lo, lo + TAU);
        let speed = at(&a, lo).1.norm();
        let chord = zeros(r);
        a.span = (lo, lo + TAU - chord * e / speed);
        let _ = write!(note, "closes {chord:.3} ");
    } else if r.unit() < 0.1 {
        a.span = (lo, lo + TAU);
        a.endless = true;
        note.push_str("endless ");
    } else {
        a.span = (lo, lo + r.range(0.05, 6.0));
    }
    // The point the second passes by: an end of the first, or a point of it.
    let which = r.below(5);
    let t = match which {
        0 | 1 => a.span.0,
        2 | 3 => a.span.1,
        _ => r.range(a.span.0, a.span.1),
    };
    let (p, tangent) = at(&a, t);
    let tangent = tangent.normalize();
    let off = zeros(r);
    let _ = write!(note, "at {which} off {off:.3} ");
    let coplanar = r.unit() < 0.5;
    let side = if coplanar && a.kind != 0 {
        a.n.cross(tangent).normalize()
    } else {
        perp(r, tangent)
    };
    let q = p + side * (off * e);
    let mut b = blank(r.below(3) as u8);
    b.a = size(r);
    b.b = b.a * r.range(0.2, 0.9);
    // Its direction at the point: across, along, or nearly along.
    let lean = match r.below(4) {
        0 => 0.0,
        1 => r.log_uniform(1e-9, 1e-2),
        _ => r.range(0.05, 3.09),
    };
    let across = if coplanar && a.kind != 0 {
        a.n.cross(tangent).normalize()
    } else {
        perp(r, tangent)
    };
    let w = (tangent * lean.cos() + across * lean.sin()).normalize();
    let _ = write!(note, "lean {lean:.2e} coplanar {coplanar} ");
    let s0 = r.range(-3.0, 3.0);
    if b.kind == 0 {
        b.u = w;
    } else {
        b.n = if coplanar && a.kind != 0 {
            a.n
        } else {
            perp(r, w)
        };
        b.u = perp(r, b.n);
    }
    if b.kind != 0 {
        // Turned about its axis until its tangent at `s0` is `w`.
        let d0 = at(&b, s0).1.normalize();
        let v = b.n.cross(b.u);
        let (x, y) = (d0.dot(b.u), d0.dot(v));
        let (wx, wy) = (w.dot(b.u), w.dot(v));
        let turn = wy.atan2(wx) - y.atan2(x);
        if b.kind == 1 {
            b.u = b.u * turn.cos() + v * turn.sin();
        }
    }
    let p0 = at(&b, s0).0;
    b.c = q - p0;
    let speed = at(&b, s0).1.norm();
    let reach = if b.kind == 0 {
        r.log_uniform(1e-3, 10.0)
    } else {
        r.range(0.05, 3.0)
    };
    let mode = r.below(6);
    let by = zeros(r) * e / speed * if r.unit() < 0.5 { 1.0 } else { -1.0 };
    b.span = match mode {
        0 | 1 => (s0 - reach * r.unit(), s0 + reach),
        2 => (s0 + by, s0 + by.abs() + reach),
        3 => (s0 - by.abs() - reach, s0 + by),
        4 if b.kind != 0 => {
            let chord = zeros(r);
            let _ = write!(note, "b closes {chord:.3} ");
            (s0 + by, s0 + by + TAU - chord * e / speed)
        }
        _ => (s0 - reach, s0 + reach * r.unit()),
    };
    if b.kind != 0 && r.unit() < 0.04 {
        b.span = (s0 - 1.0, s0 - 1.0 + TAU);
        b.endless = true;
        note.push_str("b endless ");
    }
    let _ = write!(note, "mode {mode} kinds {}{}", a.kind, b.kind);
    (a, b, note)
}

/// A pair with a boxed end that stays on the other span as it moves: two
/// spans of one curve whose overlap ends in a box; a short arc beside its
/// tangent line, its far end boxed; and a curve that ends on a line and
/// slides along it.
fn draw_slide(r: &mut Rng) -> (Crv, Crv, String) {
    let e = band().zero();
    let k = band().k();
    let mut a = blank(r.below(3) as u8);
    a.n = unit(r);
    a.u = perp(r, a.n);
    a.c = unit(r) * r.range(0.0, 3.0);
    a.a = r.log_uniform(0.1, 10.0);
    a.b = a.a * r.range(0.3, 0.9);
    let width = |r: &mut Rng| match r.below(4) {
        0 => r.log_uniform(1e-3, 1.0) * e,
        1 => r.log_uniform(1.0, 30.0) * e,
        2 => r.log_uniform(30.0, 1e5) * e,
        _ => r.log_uniform(1e-4, 1e-1),
    };
    let variant = if std::env::var_os("C6_SAME").is_some() {
        6 + r.below(2)
    } else if std::env::var_os("C6_AXIS").is_some() {
        3 + r.below(3)
    } else {
        r.below(3)
    };
    let mut note = format!("slide {variant} ");
    let lo = r.range(-3.0, 3.0);
    match variant {
        0 => {
            // One curve, two spans.
            let len = if a.kind == 0 { r.log_uniform(1e-2, 5.0) } else { r.range(0.3, 4.0) };
            a.span = (lo, lo + len);
            let mut b = a.clone();
            let speed = at(&a, lo + len).1.norm();
            let x = match r.below(5) {
                0 => r.range(0.1, 0.9) * len,
                1 => len + zeros(r) * e / speed,
                2 => len - zeros(r) * e / speed,
                3 => -zeros(r) * e / speed,
                _ => r.range(-0.5, 1.5) * len,
            };
            let m = if a.kind == 0 { r.log_uniform(1e-2, 5.0) } else { r.range(0.3, 4.0) };
            b.span = (lo + x, lo + x + m);
            if b.kind != 0 && r.unit() < 0.2 {
                let chord = zeros(r);
                b.span.1 = b.span.0 + TAU - chord * e / speed;
                let _ = write!(note, "b closes {chord:.3} ");
            }
            for _ in 0..=r.below(2) {
                let w = width(r) / speed;
                let what = r.below(5);
                let _ = write!(note, "box{what} {w:.2e} ");
                match what {
                    0 => a.h_t1 = w,
                    1 => b.h_t0 = w,
                    2 => a.h_t0 = w,
                    3 => b.h_t1 = w,
                    _ => {
                        if b.kind == 0 {
                            b.dir = b.u;
                            b.h_move = w * speed;
                        } else {
                            a.h_t1 = w;
                        }
                    }
                }
            }
            (a, b, note)
        }
        1 => {
            // A short arc beside the tangent at its near end.
            a.kind = 1 + r.below(2) as u8;
            let near = lo;
            let speed = at(&a, near).1.norm();
            let g = r.range(1.0, 40.0) * k * e;
            let half = g * r.range(0.0, 0.95);
            let round = r.unit() < 0.5;
            let before = r.unit() < 0.5;
            if round {
                a.span = if before {
                    (near - TAU + g / speed, near)
                } else {
                    (near, near + TAU - g / speed)
                };
            } else if before {
                a.span = (near - g / speed, near);
            } else {
                a.span = (near, near + g / speed);
            }
            if (round && !before) || (!round && !before) {
                a.h_t1 = half / speed;
            } else {
                a.h_t0 = half / speed;
            }
            let (p, tangent) = at(&a, near);
            let mut b = blank(0);
            b.u = tangent.normalize() * if r.unit() < 0.5 { 1.0 } else { -1.0 };
            let s0 = r.range(-1.0, 1.0);
            b.c = p - b.u * s0;
            let reach = r.log_uniform(1e-2, 2.0);
            b.span = match r.below(3) {
                0 => (s0, s0 + reach),
                1 => (s0 - reach, s0),
                _ => (s0 - reach, s0 + reach),
            };
            let _ = write!(note, "gap {:.2}K half {:.2}K round {round} before {before}", g / k / e, half / k / e);
            (a, b, note)
        }
        3 => {
            // A curve that ends on the x axis, and slides along it: the
            // end's box is a segment of the axis.
            a = blank(0);
            a.span = (lo, lo + r.log_uniform(0.5, 5.0));
            let t = r.range(a.span.0 + 0.2, a.span.1 - 0.2);
            let tangent = Vec3::new(1.0, 0.0, 0.0);
            let off = if r.unit() < 0.5 { 0.0 } else { zeros(r) };
            let side = if r.unit() < 0.5 { Vec3::new(0.0, 1.0, 0.0) } else { perp(r, tangent) };
            let q = tangent * t + side * (off * e);
            let mut b = blank(r.below(3) as u8);
            b.a = r.log_uniform(0.1, 10.0);
            b.b = b.a * r.range(0.3, 0.9);
            let lean = if r.unit() < 0.3 { r.log_uniform(1e-6, 0.05) } else { r.range(0.05, 3.09) };
            let across = if r.unit() < 0.5 { Vec3::new(0.0, 1.0, 0.0) } else { perp(r, tangent) };
            let w = (tangent * lean.cos() + across * lean.sin()).normalize();
            let s0 = r.range(-3.0, 3.0);
            if b.kind == 0 {
                b.u = w;
            } else {
                b.n = if r.unit() < 0.5 { Vec3::new(0.0, 0.0, 1.0) } else { perp(r, w) };
                b.u = perp(r, b.n);
            }
            b.c = q - at(&b, s0).0;
            let reach = if b.kind == 0 { r.log_uniform(1e-2, 5.0) } else { r.range(0.1, 3.0) };
            b.span = if r.unit() < 0.5 { (s0, s0 + reach) } else { (s0 - reach, s0) };
            b.dir = tangent;
            b.h_move = (width(r)).min(0.15);
            let _ = write!(note, "off {off:.3} lean {lean:.2e} kinds 0{} move {:.2e}", b.kind, b.h_move);
            (a, b, note)
        }
        4 => {
            // The changed row's shape: a circle about the origin, an arc of
            // it that ends at (r, 0), its other end a boxed gap away, and
            // the tangent line there.
            a = blank(1);
            a.a = r.log_uniform(0.1, 10.0);
            let g = r.range(0.2, 40.0) * k * e;
            let half = g * r.range(0.0, 0.95);
            let round = r.unit() < 0.5;
            a.span = if round { (0.0, TAU - g / a.a) } else { (-g / a.a, 0.0) };
            if round {
                a.h_t1 = half / a.a;
            } else {
                a.h_t0 = half / a.a;
            }
            let mut b = blank(0);
            b.u = Vec3::new(0.0, 1.0, 0.0);
            b.c = Vec3::new(a.a, 0.0, 0.0);
            let reach = r.log_uniform(1e-2, 2.0);
            b.span = match r.below(4) {
                0 => (0.0, reach),
                1 | 2 => (-reach, 0.0),
                _ => (-reach, reach),
            };
            let _ = write!(note, "gap {:.2}K half {:.2}K round {round} line {:?}", g / k / e, half / k / e, b.span);
            (a, b, note)
        }
        5 => {
            // An arc that all but closes, its chord boxed, and a line by
            // its seam.
            a = blank(1);
            a.a = r.log_uniform(0.1, 10.0);
            let chord = zeros(r);
            let half = if r.unit() < 0.3 { 0.0 } else { r.range(0.0, 1.0) * chord.max(0.5) };
            a.span = (0.0, TAU - chord * e / a.a);
            a.h_t1 = half * e / a.a;
            let below = zeros(r) * if r.unit() < 0.5 { 1.0 } else { -1.0 };
            let lean = if r.unit() < 0.5 { 0.0 } else { r.range(-1.5, 1.5) };
            let mut b = blank(0);
            b.u = Vec3::new(lean.cos(), lean.sin(), 0.0);
            let through = Vec3::new(a.a, below * e, 0.0);
            let s0 = 1.0;
            b.c = through - b.u * s0;
            b.span = match r.below(3) {
                0 => (0.5, 1.5),
                1 => (s0 + zeros(r) * e * if r.unit() < 0.5 { 1.0 } else { -1.0 }, 1.5),
                _ => (0.5, s0 + zeros(r) * e * if r.unit() < 0.5 { 1.0 } else { -1.0 }),
            };
            let _ = write!(note, "chord {chord:.3} half {half:.3} below {below:.3} lean {lean:.2} line {:?}", b.span);
            (a, b, note)
        }
        6 => {
            // Two spans of the x axis, an end of each boxed.
            a = blank(0);
            let len = r.log_uniform(1e-2, 5.0);
            a.span = (0.0, len);
            let mut b = blank(0);
            let x = match r.below(5) {
                0 => r.range(0.1, 0.9) * len,
                1 => len + zeros(r) * e,
                2 => len - zeros(r) * e,
                3 => -zeros(r) * e,
                _ => r.range(-0.5, 1.5) * len,
            };
            let m = r.log_uniform(1e-2, 5.0);
            b.span = (x, x + m);
            if r.unit() < 0.5 {
                b.u = Vec3::new(-1.0, 0.0, 0.0);
                b.span = (-x - m, -x);
                note.push_str("back ");
            }
            for _ in 0..=r.below(2) {
                let w = r.log_uniform(0.3, 3e4) * e;
                let what = r.below(4);
                let _ = write!(note, "box{what} {:.2}z ", w / e);
                match what {
                    0 => a.h_t1 = w,
                    1 => b.h_t0 = w,
                    2 => a.h_t0 = w,
                    _ => b.h_t1 = w,
                }
            }
            let _ = write!(note, "x {:.4e} over {:.3}z", x, (len - x) / e);
            (a, b, note)
        }
        7 => {
            // Two spans of one circle about the origin, ends near the x
            // axis, where an end's box is a segment across it.
            a = blank(1);
            a.a = r.log_uniform(0.1, 10.0);
            let mut b = a.clone();
            let (far, near) = (zeros(r), zeros(r));
            let big = |r: &mut Rng, z: f64| if r.unit() < 0.3 { z * r.log_uniform(1.0, 1e3) } else { z };
            let (far, near) = (big(r, far), big(r, near));
            let whole = r.below(3);
            a.span = match whole {
                0 => (0.0, TAU),
                1 => (0.0, r.range(0.5, 3.0)),
                _ => (-r.range(0.5, 3.0), 0.0),
            };
            b.span = match r.below(3) {
                0 => (-far * e / a.a, near * e / a.a),
                1 => (near * e / a.a, r.range(0.5, 3.0)),
                _ => (-r.range(0.5, 3.0), -far * e / a.a),
            };
            for _ in 0..=r.below(2) {
                let w = r.log_uniform(0.3, 3e3) * e / a.a;
                let what = r.below(4);
                let _ = write!(note, "box{what} {:.2}z ", w * a.a / e);
                match what {
                    0 => b.h_t1 = w,
                    1 => b.h_t0 = w,
                    2 => a.h_t0 = w,
                    _ => a.h_t1 = w,
                }
            }
            let _ = write!(note, "far {far:.3} near {near:.3} a {:?} b {:?}", a.span, b.span);
            (a, b, note)
        }
        _ => {
            // A curve that ends on a line, and slides along it.
            a.kind = 0;
            a.span = (lo, lo + r.log_uniform(0.5, 5.0));
            let t = r.range(a.span.0 + 0.2, a.span.1 - 0.2);
            let (p, tangent) = at(&a, t);
            let tangent = tangent.normalize();
            let off = if r.unit() < 0.6 { 0.0 } else { zeros(r) };
            let side = perp(r, tangent);
            let q = p + side * (off * e);
            let mut b = blank(r.below(3) as u8);
            b.a = r.log_uniform(0.1, 10.0);
            b.b = b.a * r.range(0.3, 0.9);
            let lean = r.range(0.05, 3.09);
            let across = perp(r, tangent);
            let w = (tangent * lean.cos() + across * lean.sin()).normalize();
            let s0 = r.range(-3.0, 3.0);
            if b.kind == 0 {
                b.u = w;
            } else {
                b.n = perp(r, w);
                b.u = perp(r, b.n);
            }
            b.c = q - at(&b, s0).0;
            let reach = if b.kind == 0 { r.log_uniform(1e-2, 5.0) } else { r.range(0.1, 3.0) };
            b.span = if r.unit() < 0.5 { (s0, s0 + reach) } else { (s0 - reach, s0) };
            b.dir = tangent;
            b.h_move = (width(r)).min(0.15);
            let _ = write!(note, "off {off:.3} lean {lean:.2} kinds 0{} move {:.2e}", b.kind, b.h_move);
            (a, b, note)
        }
    }
}

/// Boxes on a pair: one or two of its scalars, from under a zero to wide.
fn boxes(r: &mut Rng, a: &mut Crv, b: &mut Crv) -> String {
    let e = band().zero();
    let width = |r: &mut Rng| match r.below(4) {
        0 => r.log_uniform(1e-3, 1.0) * e,
        1 => r.log_uniform(1.0, 30.0) * e,
        2 => r.log_uniform(30.0, 1e5) * e,
        _ => r.log_uniform(1e-4, 1e-1),
    };
    let mut note = String::new();
    for _ in 0..=r.below(2) {
        let w = width(r);
        let what = r.below(8);
        let _ = write!(note, "box{what} {w:.2e} ");
        match what {
            0 | 1 => {
                b.dir = unit(r);
                b.h_move = w;
            }
            2 => {
                a.dir = unit(r);
                a.h_move = w;
            }
            3 => a.h_t0 = w / a.a.max(1.0),
            4 => a.h_t1 = w / a.a.max(1.0),
            5 => b.h_t0 = w / b.a.max(1.0),
            6 => b.h_t1 = w / b.a.max(1.0),
            _ => {
                if b.kind != 0 {
                    b.h_size = w.min(b.a * 0.05);
                } else {
                    a.h_size = if a.kind != 0 { w.min(a.a * 0.05) } else { 0.0 };
                }
            }
        }
    }
    if a.endless {
        a.h_t0 = 0.0;
        a.h_t1 = 0.0;
    }
    if b.endless {
        b.h_t0 = 0.0;
        b.h_t1 = 0.0;
    }
    note
}

fn out() -> Option<std::io::BufWriter<std::fs::File>> {
    let path = std::env::var("C6_OUT").ok()?;
    Some(std::io::BufWriter::new(std::fs::File::create(path).unwrap()))
}
fn count() -> usize {
    std::env::var("C6_N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(2000)
}
fn seed() -> u64 {
    std::env::var("C6_SEED")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0xC6)
}

#[test]
fn c6_probe_f64() {
    if std::env::var("C6_MODE").as_deref() != Ok("f64") {
        return;
    }
    let Some(mut file) = out() else { return };
    let mut r = Rng::from_seed(seed());
    for case in 0..count() {
        let (a, b, note) = draw(&mut r);
        for swap in [false, true] {
            let mut lane = Member { s: [0.0; 10], i: 0 };
            let got = run(&a, &b, &mut lane, swap);
            writeln!(
                file,
                "{case}\t{swap}\t{note}\t{}\t{}\t{}\t{}",
                got.shape,
                got.whole,
                got.verdicts.join(","),
                got.open.join(",")
            )
            .unwrap();
        }
    }
}

#[test]
fn c6_probe_box() {
    if std::env::var("C6_MODE").as_deref() != Ok("box") {
        return;
    }
    let Some(mut file) = out() else { return };
    let mut r = Rng::from_seed(seed());
    let slide = std::env::var("C6_SLIDE").is_ok();
    for case in 0..count() {
        let (a, b, note) = if slide {
            draw_slide(&mut r)
        } else {
            let (mut a, mut b, mut note) = draw(&mut r);
            note.push_str(" | ");
            note.push_str(&boxes(&mut r, &mut a, &mut b));
            (a, b, note)
        };
        // The members' draws are taken whatever the box answers, so the
        // base and the head read the same population.
        let mut members: Vec<[f64; 10]> = vec![[0.0; 10]];
        for corner in 0..64_u32 {
            let mut s = [0.0; 10];
            for (i, s) in s.iter_mut().enumerate() {
                *s = if corner >> (i % 6) & 1 == 1 { 1.0 } else { -1.0 };
            }
            // Ten scalars and six bits: the rest alternate.
            for i in 6..10 {
                s[i] = if (corner >> (i - 6)) & 1 == 1 { -1.0 } else { 1.0 };
            }
            members.push(s);
        }
        for _ in 0..12 {
            let mut s = [0.0; 10];
            for s in &mut s {
                *s = r.range(-1.0, 1.0);
            }
            members.push(s);
        }
        for swap in [false, true] {
            let was = run(&a, &b, &mut Boxed(true), swap);
            let over = run(&a, &b, &mut Boxed(false), swap);
            let mut line = format!(
                "{case}\t{swap}\t{note}\t{}\t{}\t{}\t{}",
                was.shape,
                was.open.join(","),
                over.shape,
                over.open.join(",")
            );
            if over.shape.starts_with("met") {
                let mut seen: Vec<(String, usize, [f64; 10])> = Vec::new();
                for s in &members {
                    let mut lane = Member { s: *s, i: 0 };
                    let got = run(&a, &b, &mut lane, swap);
                    match seen.iter_mut().find(|(shape, ..)| *shape == got.shape) {
                        Some((_, n, _)) => *n += 1,
                        None => seen.push((got.shape, 1, *s)),
                    }
                }
                for (shape, n, s) in &seen {
                    let _ = write!(line, "\t{n}x {shape} @{s:?}");
                }
            }
            writeln!(file, "{line}").unwrap();
        }
        if case % 200 == 0 {
            file.flush().unwrap();
        }
    }
}

/// The pairs of the box probe, as `C6_SLIDE` and the rest choose them.
fn pair(r: &mut Rng) -> (Crv, Crv, String) {
    if std::env::var_os("C6_SLIDE").is_some() {
        draw_slide(r)
    } else {
        let (mut a, mut b, mut note) = draw(r);
        note.push_str(" | ");
        note.push_str(&boxes(r, &mut a, &mut b));
        (a, b, note)
    }
}

/// At `Dual`: a member with a tangent answers as the member, at the head
/// and as the base read it.
#[test]
fn c6_probe_dual() {
    if std::env::var("C6_MODE").as_deref() != Ok("dual") {
        return;
    }
    let Some(mut file) = out() else { return };
    let mut r = Rng::from_seed(seed());
    for case in 0..count() {
        let (a, b, note) = pair(&mut r);
        let mut s = [0.0; 10];
        for s in &mut s {
            *s = r.range(-1.0, 1.0);
        }
        for swap in [false, true] {
            let member = run(&a, &b, &mut Member { s, i: 0 }, swap);
            let was = run(&a, &b, &mut Dualed { s, i: 0, base: true }, swap);
            let now = run(&a, &b, &mut Dualed { s, i: 0, base: false }, swap);
            writeln!(
                file,
                "{case}\t{swap}\t{note}\t{}\t{}\t{}\t{}\t{}\t{}",
                member.shape,
                member.open.join(","),
                was.shape,
                was.open.join(","),
                now.shape,
                now.open.join(","),
            )
            .unwrap();
        }
    }
}

/// At `Sym<Interval>`: the box as symbols, as the base read it and at the
/// head, and the members where the head answers.
#[test]
fn c6_probe_sym() {
    use geom_core::sym::with_session_retry;
    use geom_core::{SymBudget, SymRetry, SymRules};
    if std::env::var("C6_MODE").as_deref() != Ok("sym") {
        return;
    }
    let Some(mut file) = out() else { return };
    let mut r = Rng::from_seed(seed());
    for case in 0..count() {
        let (a, b, note) = pair(&mut r);
        let mut members: Vec<[f64; 10]> = vec![[0.0; 10], [1.0; 10], [-1.0; 10]];
        for _ in 0..12 {
            let mut s = [0.0; 10];
            for s in &mut s {
                *s = r.range(-1.0, 1.0);
            }
            members.push(s);
        }
        for swap in [false, true] {
            let over = |base: bool| {
                let budget = SymBudget {
                    max_terms: 4096,
                    max_degree: 128,
                };
                let read = || {
                    let got = run(&a, &b, &mut Symbolic { i: 0, base }, swap);
                    (got.shape, got.open.join(","))
                };
                with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0
            };
            let (was, now) = (over(true), over(false));
            let mut line = format!("{case}\t{swap}\t{note}\t{}\t{}\t{}\t{}", was.0, was.1, now.0, now.1);
            if now.0.starts_with("met") {
                let mut seen: Vec<(String, usize, [f64; 10])> = Vec::new();
                for s in &members {
                    let got = run(&a, &b, &mut Member { s: *s, i: 0 }, swap);
                    match seen.iter_mut().find(|(shape, ..)| *shape == got.shape) {
                        Some((_, n, _)) => *n += 1,
                        None => seen.push((got.shape, 1, *s)),
                    }
                }
                for (shape, n, s) in &seen {
                    let _ = write!(line, "\t{n}x {shape} @{s:?}");
                }
            }
            writeln!(file, "{line}").unwrap();
        }
    }
}

/// The changed row (`a_gap_is_read_over_a_box_and_an_open_one_joins_nothing`,
/// its last line), printed: the box, as the base read it and at the head, and
/// members across it, with each meeting's places and what was taken in.
#[test]
fn c6_claim3_printed() {
    if std::env::var("C6_MODE").as_deref() != Ok("claim3") {
        return;
    }
    fn read<T: StoresFoot + core::fmt::Debug>(gap: T, base: bool) -> [String; 2] {
        let f = <T as Real>::from_f64;
        let r = f(0.875);
        let c = Curve3::circle(
            Point3::new(f(0.0), f(0.0), f(0.0)),
            Vec3::unit_z(),
            Size::fixture(r),
            Vec3::unit_x(),
        );
        let l = Curve3::line(Point3::new(r, f(0.0), f(0.0)), UnitVec3::along(Vec3::unit_y()));
        let back = Span::new(&l, (f(-0.5), f(0.0)));
        let arc = Span::new(&c, (f(0.0) - gap / r, f(0.0)));
        geom_brep::curve_pair::C6_BASE.store(base, core::sync::atomic::Ordering::Relaxed);
        let say = |got: Result<Meetings<T>, MeetRefusal<T>>, open: Vec<String>| match got {
            Ok(m) => {
                let mut s = shape(&Ok(m.clone()));
                let _ = write!(s, " took_in {:?} open {open:?}", m.took_in.iter().map(|(k, m)| (*k, hit(&m.on_a), hit(&m.on_b))).collect::<Vec<_>>());
                s
            }
            Err(r) => format!("refused {:?} open {open:?}", head(&format!("{:?}", r.fault))),
        };
        let recorded = |swap: bool| {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = if swap { meet(&back, &arc, band()) } else { meet(&arc, &back, band()) };
            let record = bracket.finish();
            say(got, record.escalations.iter().map(|e| e.predicate().to_string()).collect())
        };
        let out = [recorded(false), recorded(true)];
        geom_brep::curve_pair::C6_BASE.store(false, core::sync::atomic::Ordering::Relaxed);
        out
    }
    let ke = band().k() * band().zero();
    for (lo, hi) in [(1.2, 12.0), (3.0, 3.05), (30.0, 30.05), (1.01, 400.0), (0.2, 0.9), (0.9, 1.2)] {
        let boxed = Interval::from_bounds(lo * ke, hi * ke);
        println!("C6C3 box {lo}..{hi} K");
        println!("C6C3   base (arc, line): {}", read(boxed, true)[0]);
        println!("C6C3   base (line, arc): {}", read(boxed, true)[1]);
        println!("C6C3   head (arc, line): {}", read(boxed, false)[0]);
        println!("C6C3   head (line, arc): {}", read(boxed, false)[1]);
        for i in 0..=8 {
            let g = lo + (hi - lo) * f64::from(i) / 8.0;
            let got = read(g * ke, false);
            println!("C6C3   member {g:.4} K: (arc, line) {} | (line, arc) {}", got[0], got[1]);
        }
    }
}
