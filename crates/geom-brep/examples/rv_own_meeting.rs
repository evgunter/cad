//! Review hunt for PR 11671: boxes against their members, of a meeting's
//! point (`meet`) and of the enclosure of the members' own (`own_meeting`).
//! `rv_own_meeting <eps> <draws> <seed> [family]`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::many_single_char_names
)]

use std::collections::BTreeMap;

use geom::{Curve3, NurbsCurve3, StoresFoot};
use geom_brep::curve_pair::{Hit, MeetingKind, Span, meet, own_meeting};
use geom_core::k_stats::Bracket;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real, Size, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

type V = Vec3<f64>;

fn v<T: Real>(x: V) -> Vec3<T> {
    Vec3::new(T::from_f64(x.x), T::from_f64(x.y), T::from_f64(x.z))
}
fn p<T: Real>(x: V) -> Point3<T> {
    Point3::new(T::from_f64(x.x), T::from_f64(x.y), T::from_f64(x.z))
}
fn unit(r: &mut Rng) -> V {
    loop {
        let x = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if x.norm() > 0.1 && x.norm() < 1.0 {
            return x.normalize();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Line,
    Circle,
    Ellipse,
    Spline,
}

/// A curve through `at` with the unit tangent `u` there, bending to `n`.
#[derive(Clone, Copy, Debug)]
struct C {
    kind: Kind,
    at: V,
    u: V,
    n: V,
    /// Radius, other semi-axis, parameter at `at`.
    r: f64,
    b: f64,
    t0: f64,
    /// The spline's rate change and third-order terms.
    q: f64,
    c3: V,
    /// The span, in the carrier's parameter.
    span: (f64, f64),
    /// What the box moves: a shift, and a line's turn.
    shift: V,
    turn: V,
}

impl C {
    fn curve<T: StoresFoot>(&self, d: T) -> Curve3<T> {
        let k = T::from_f64;
        let shift = v::<T>(self.shift) * d;
        let conic = |a: f64, b: f64| {
            let (s, c) = self.t0.sin_cos();
            let t = Vec3::new(-a * s, b * c, 0.0).normalize();
            let x = self.u * t.x - self.n * t.y;
            let y = self.u * t.y + self.n * t.x;
            let centre = self.at - x * (a * c) - y * (b * s);
            (centre, x, self.u.cross(self.n))
        };
        match self.kind {
            Kind::Line => Curve3::Line(geom::Line {
                origin: p::<T>(self.at - self.u * self.t0) + shift,
                dir: UnitVec3::squared(v::<T>(self.u) + v::<T>(self.turn) * d),
            }),
            Kind::Circle => {
                let (c, x, axis) = conic(self.r, self.r);
                Curve3::circle(p::<T>(c) + shift, v(axis), Size::fixture(k(self.r)), v(x))
            }
            Kind::Ellipse => {
                let (c, x, axis) = conic(self.r, self.b);
                Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(p::<T>(c) + shift, v(axis), v(x)),
                    Size::fixture(k(self.r)),
                    Size::fixture(k(self.b)),
                ))
            }
            Kind::Spline => {
                // P(τ) = at + u(Lτ + qLτ²) + n(L²/2r)τ² + c3 τ³, τ = t − t0.
                let l = 1.0;
                let o = self.t0;
                let (c1, c2, c3) = (self.u * l, self.u * (self.q * l) + self.n * (0.5 / self.r), self.c3);
                // In powers of t.
                let a0 = self.at - c1 * o + c2 * (o * o) - c3 * (o * o * o);
                let a1 = c1 - c2 * (2.0 * o) + c3 * (3.0 * o * o);
                let a2 = c2 - c3 * (3.0 * o);
                let a3 = c3;
                let net = [
                    a0,
                    a0 + a1 * (1.0 / 3.0),
                    a0 + a1 * (2.0 / 3.0) + a2 * (1.0 / 3.0),
                    a0 + a1 + a2 + a3,
                ];
                let knots = Knots::from(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                        .unwrap(),
                )
                .fixture_at(k);
                let net = net.map(|x| p::<T>(x) + shift).to_vec();
                Curve3::Nurbs(std::sync::Arc::new(
                    NurbsCurve3::new(knots, net, vec![T::one(); 4]).unwrap(),
                ))
            }
        }
    }
    fn on<T: Real>(&self) -> (T, T) {
        (T::from_f64(self.span.0), T::from_f64(self.span.1))
    }
}

fn draw(r: &mut Rng, kind: Kind, at: V, u: V, plane: Option<V>) -> C {
    let n = plane.unwrap_or_else(|| unit(r));
    let n = (n - u * n.dot(u)).normalize();
    let n = if r.below(2) == 0 { n } else { -n };
    let rad = r.log_uniform(0.05, 20.0);
    let b = rad * r.log_uniform(0.05, 1.0);
    let t0 = match kind {
        Kind::Line => [0.0, r.range(-2.0, 2.0)][r.below(2)],
        Kind::Circle | Kind::Ellipse => match r.below(4) {
            0 => r.log_uniform(1e-10, 1e-2),
            1 => 0.0,
            _ => r.range(0.1, 6.1),
        },
        Kind::Spline => r.range(0.2, 0.8),
    };
    // How far the span runs either side, sometimes ending beside the pair.
    let far = |r: &mut Rng| match kind {
        Kind::Line => r.range(0.1, 2.0),
        Kind::Circle | Kind::Ellipse => r.range(0.3, 2.8),
        Kind::Spline => 10.0,
    };
    let run = |r: &mut Rng| if r.below(6) == 0 { r.log_uniform(1e-10, 1e-3) } else { far(r) };
    let mut span = (t0 - run(r), t0 + run(r));
    if kind == Kind::Spline {
        span = (span.0.max(0.0), span.1.min(1.0));
    }
    C {
        kind,
        at,
        u,
        n,
        r: rad,
        b,
        t0,
        q: r.range(-0.3, 0.3),
        c3: match plane {
            None => unit(r) * r.range(0.0, 0.3),
            Some(_) => (u * r.range(-0.2, 0.2)) + n * r.range(-0.2, 0.2),
        },
        span,
        shift: Vec3::new(0.0, 0.0, 0.0),
        turn: Vec3::new(0.0, 0.0, 0.0),
    }
}

/// The closest pair of two carriers beside `(s, t)`.
fn closest(a: &Curve3<f64>, b: &Curve3<f64>, (mut s, mut t): (f64, f64)) -> (f64, f64) {
    for _ in 0..12 {
        let ((pa, da), (pb, db)) = (a.ders1(s), b.ders1(t));
        let (w, n) = (pb - pa, da.cross(db));
        let (ba, bb) = (w.dot(a.deriv2(s)), w.dot(b.deriv2(t)));
        let (aa, cc) = (da.dot(da), db.dot(db));
        let det = n.dot(n) + aa * bb - cc * ba - ba * bb;
        s += (w.cross(db).dot(n) + w.dot(da) * bb) / det;
        t += (w.cross(da).dot(n) + w.dot(db) * ba) / det;
    }
    (s, t)
}

/// `q`'s distance from the carrier, by feet from `t`.
fn from_carrier(c: &Curve3<f64>, q: Point3<f64>, mut t: f64) -> f64 {
    for _ in 0..12 {
        let (x, d) = c.ders1(t);
        t += (q - x).dot(d) / (d.dot(d) - (q - x).dot(c.deriv2(t)));
    }
    (c.eval(t) - q).norm()
}

fn off(q: Point3<f64>, b: Point3<Interval>) -> f64 {
    let g = |x: f64, y: Interval| (y.lo() - x).max(x - y.hi()).max(0.0);
    Vec3::new(g(q.x, b.x), g(q.y, b.y), g(q.z, b.z)).norm()
}
fn mid(x: Interval) -> f64 {
    0.5 * (x.lo() + x.hi())
}
fn wide(b: Point3<Interval>) -> f64 {
    Vec3::new(b.x.hi() - b.x.lo(), b.y.hi() - b.y.lo(), b.z.hi() - b.z.lo()).norm()
}

#[derive(Default, Debug)]
struct Tally {
    right: usize,
    wrong: usize,
    open: usize,
    none: usize,
    worst: f64,
    at: String,
    ratio: Vec<f64>,
}
impl Tally {
    fn say(&mut self, over: f64, at: impl FnOnce() -> String) {
        if over > 1.0 + 1e-6 {
            self.wrong += 1;
        } else {
            self.right += 1;
        }
        if over > self.worst {
            self.worst = over;
            self.at = at();
        }
    }
    fn print(&mut self, name: &str) {
        self.ratio.sort_by(f64::total_cmp);
        let q = |f: f64| {
            let n = self.ratio.len();
            if n == 0 { f64::NAN } else { self.ratio[((n - 1) as f64 * f) as usize] }
        };
        println!(
            "{name:46} right {:6} wrong {:5} open {:6} none {:6} worst {:9.3}ε ratio 10/50/90/99% {:.2}/{:.2}/{:.2}/{:.2}",
            self.right, self.wrong, self.open, self.none, self.worst, q(0.1), q(0.5), q(0.9), q(0.99)
        );
        if self.wrong > 0 && std::env::var_os("RV_WHERE").is_some() {
            println!("    {}", self.at);
        }
    }
}

const MEMBERS: [f64; 7] = [-1.0, -0.6, -0.2, 0.0, 0.3, 0.7, 1.0];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let eps: f64 = args[1].parse().unwrap();
    let draws: usize = args[2].parse().unwrap();
    let mut r = Rng::from_seed(args[3].parse().unwrap());
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let kinds = [Kind::Line, Kind::Circle, Kind::Ellipse, Kind::Spline];
    let mut tally: BTreeMap<String, Tally> = BTreeMap::new();
    for _ in 0..draws {
        let (ka, kb) = (kinds[r.below(4)], kinds[r.below(4)]);
        let sine = r.log_uniform(1e-4, 1.0);
        let u = unit(&mut r);
        let n = {
            let x = unit(&mut r);
            (x - u * x.dot(u)).normalize()
        };
        let side = n.cross(u);
        let w = u * (1.0 - sine * sine).max(0.0).sqrt() + side * sine;
        let coplanar = r.below(2) == 0;
        // The gap between the two at the box's middle.
        let h = if coplanar { 0.0 } else { eps * r.range(0.0, 0.95) };
        let at = unit(&mut r) * r.range(0.0, 2.0);
        let plane = |s: V| coplanar.then(|| n.cross(s));
        let mut a = draw(&mut r, ka, at, u, plane(u));
        let mut b = draw(&mut r, kb, at + n * h, w, plane(w));
        // What moves: b by a shift in or across the plane, or a line turned.
        let much = r.log_uniform(1e-6, 1.0) * eps;
        let left = (eps - h) * r.range(0.0, 0.9);
        b.shift = u * r.range(-much, much) + side * r.range(-much, much)
            + if coplanar { n * 0.0 } else { n * r.range(-left, left) };
        let turned = ka == Kind::Line && r.below(3) == 0;
        if turned {
            a.turn = if coplanar { side } else { unit(&mut r) } * (sine * r.log_uniform(1e-6, 0.3));
        }
        let still = r.below(4) == 0 && turned;
        if still {
            // Both curves pass through fixed points, read there: `a` turns
            // about its own, and the two points stand apart across the plane,
            // in it, or both.
            b.shift = b.shift * 0.0;
            if r.below(2) == 0 {
                a.t0 = 0.0;
                a.span = (-1.0, 1.0);
                b.at = b.at + (u * r.range(-1.0, 1.0) + side * r.range(-1.0, 1.0)) * (0.5 * (eps - h));
            }
        }
        let i = Interval::from_bounds(-1.0, 1.0);
        let (ba, bb) = (a.curve::<Interval>(i), b.curve::<Interval>(i));
        let (sa, sb) = (Span::new(&ba, a.on()), Span::new(&bb, b.on()));
        let shape = format!("{ka:?}×{kb:?}{}", if coplanar { " flat" } else { " space" });
        let pose = || format!("sine {sine:e} h {:.2}ε still {still} a {a:?} b {b:?}", h / eps);
        let members: Vec<_> = MEMBERS.map(|m| (a.curve::<f64>(m), b.curve::<f64>(m))).into();

        // 1. `own_meeting` at a pair in the band at every member.
        let (mut s, mut t) = (a.t0, b.t0);
        if r.below(2) == 0 && !still {
            // Another pair of the band's, along both.
            let x = r.range(-0.7, 0.7) * eps / sine;
            let (va, vb) = (members[3].0.ders1(s).1.norm(), members[3].1.ders1(t).1.norm());
            (s, t) = (s + x / va, t + x / vb);
        }
        let k = Interval::from_f64;
        let gap = (bb.eval(k(t)) - ba.eval(k(s))).norm().hi();
        if gap <= eps {
            let got = own_meeting((&sa, &sb), (k(s), k(t)), band);
            for name in [format!("own {shape}"), "own ALL".into(), if still && a.t0 == 0.0 { "own turned about fixed points".into() } else { "own the rest".into() }] {
                let e = tally.entry(name).or_default();
                match &got {
                    Err(_) => e.open += 1,
                    Ok(None) => e.none += 1,
                    Ok(Some((own_s, own))) => {
                        let mut worst = 0.0f64;
                        let mut ends = (f64::INFINITY, f64::NEG_INFINITY);
                        for (ma, mb) in &members {
                            let (x, _) = closest(ma, mb, (s, t));
                            let q = ma.eval(x);
                            let speed = ma.ders1(x).1.norm();
                            ends = (ends.0.min(x * speed), ends.1.max(x * speed));
                            let ds = (own_s.lo() - x).max(x - own_s.hi()).max(0.0) * speed;
                            worst = worst.max(off(q, *own)).max(ds);
                        }
                        let slide = ends.1 - ends.0;
                        if slide > 5.0 * eps {
                            let speed = members[3].0.ders1(s).1.norm();
                            e.ratio.push((own_s.hi() - own_s.lo()) * speed / slide);
                        }
                        e.say(worst / eps, pose);
                    }
                }
            }
        }

        // 2. `meet` over the box: the promise, and `own_meeting` at what it found.
        let bracket = Bracket::open();
        let met = meet(&sa, &sb, band);
        let left_open = !bracket.finish().escalations.is_empty();
        let whole = met.is_ok();
        let points = match &met {
            Ok(m) => m.points.clone(),
            Err(x) => x.found.clone(),
        };
        if !whole {
            tally.entry("meet over the box".into()).or_default().open += 1;
        }
        for m in &points {
            let kind = match (m.on_a, m.on_b) {
                (Hit::On { .. }, Hit::On { .. }) => match m.kind {
                    MeetingKind::Crossing => "crossing",
                    MeetingKind::Undecided => "undecided",
                    MeetingKind::Touch { .. } => "touch",
                    _ => "along",
                },
                (Hit::End(_), Hit::On { .. }) => "end of a",
                (Hit::On { .. }, Hit::End(_)) => "end of b",
                _ => "both ends",
            };
            let (hs, ht) = (sa.at(m.on_a), sb.at(m.on_b));
            let q = Point3::new(mid(m.point.x), mid(m.point.y), mid(m.point.z));
            let narrow = wide(m.point) < 0.01 * eps;
            let (mut on_a, mut near_b, mut way) = (0.0f64, 0.0f64, 0.0f64);
            for (ma, mb) in &members {
                if narrow {
                    on_a = on_a.max(from_carrier(ma, q, mid(hs)));
                    near_b = near_b.max(from_carrier(mb, q, mid(ht)));
                }
                if kind == "crossing" || kind == "undecided" {
                    let (x, y) = closest(ma, mb, (mid(hs), mid(ht)));
                    for i in 0..=20 {
                        let f = f64::from(i) / 20.0;
                        let c = ma.eval(mid(hs) * (1.0 - f) + x * f);
                        way = way.max(from_carrier(mb, c, mid(ht) * (1.0 - f) + y * f));
                    }
                }
            }
            let tag = if whole && !left_open { "closed" } else { "open" };
            if narrow {
                tally.entry(format!("promise: off the first, {kind} ({tag})")).or_default().say(on_a / eps, pose);
                // Red past a thousandth of the zero.
                let e = tally.entry(format!("  on the first to 1e-3ε, {kind} ({tag})")).or_default();
                if on_a > 1e-3 * eps { e.wrong += 1; e.at = pose(); } else { e.right += 1; }
                tally.entry(format!("promise: off the second, {kind} ({tag})")).or_default().say(near_b / eps, pose);
            }
            if kind == "crossing" || kind == "undecided" {
                tally.entry(format!("promise: the way between, {kind} ({tag})")).or_default().say(way / eps, pose);
                let got = own_meeting((&sa, &sb), (hs, ht), band);
                let e = tally.entry(format!("own at meet's, {kind} ({tag})")).or_default();
                match got {
                    Err(_) => e.open += 1,
                    Ok(None) => e.none += 1,
                    Ok(Some((_, own))) => {
                        let mut worst = 0.0f64;
                        for (ma, mb) in &members {
                            let (sa, sb) = (Span::new(ma, a.span), Span::new(mb, b.span));
                            // The member's own, by its own reading.
                            if let Ok(n) = meet(&sa, &sb, band)
                                && let [n] = n.points[..]
                                && let (Hit::On { .. }, Hit::On { .. }) = (n.on_a, n.on_b)
                            {
                                worst = worst.max(off(n.point, own));
                            }
                        }
                        e.say(worst / eps, pose);
                    }
                }
            }
        }

        // 3. At `f64`: is the point handed back, bit for bit?
        let (ma, mb) = &members[4];
        let (sa, sb) = (Span::new(ma, a.span), Span::new(mb, b.span));
        if let Ok(met) = meet(&sa, &sb, band) {
            for m in &met.points {
                if let Hit::On { t: s, .. } = m.on_a {
                    let t = sb.at(m.on_b);
                    let (o, q) = own_meeting((&sa, &sb), (s, t), band).unwrap().unwrap();
                    let same = o.to_bits() == s.to_bits() && [q.x, q.y, q.z].map(f64::to_bits) == [m.point.x, m.point.y, m.point.z].map(f64::to_bits);
                    let at = if matches!(m.on_b, Hit::End(_)) { "end of b" } else { "inside" };
                    let e = tally.entry(format!("f64 bits as found, {at} {ka:?}×{kb:?}")).or_default();
                    if same { e.right += 1 } else { e.wrong += 1; let d = (q - m.point).norm() / eps; if d > e.worst { e.worst = d; e.at = format!("{} apart", d); } }
                }
            }
        }
    }
    println!("eps {eps:e}, {draws} draws");
    for (name, t) in &mut tally {
        t.print(name);
    }
}
