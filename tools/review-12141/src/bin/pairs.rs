//! Review 12141, claims 1 to 3, on `geom_brep::curve_pair::meet`:
//! `pairs bound|edge|record [draws]`.
use core::f64::consts::TAU;
use geom::{Curve3, Frame, NurbsCurve3, RingTorus, StoresFoot};
use geom_brep::curve_pair::{Sense, Span, SpanEnd, meet};
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize
    }
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
type V = [f64; 3];
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V) -> V {
    let n = dot(a, a).sqrt();
    a.map(|x| x / n)
}
/// A statement of an oval, held as numbers of this file's own.
#[derive(Clone, Copy, Debug)]
struct Oval {
    c: V,
    axis: V,
    u: V,
    major: f64,
    minor: f64,
    d: f64,
}
impl Oval {
    /// The place at `v`, with no kernel code: the torus's section by the plane
    /// `(p − c)·u = d`, on the side of `axis × u`.
    fn at(&self, v: f64) -> V {
        let (s, c) = v.sin_cos();
        let rho = self.major + self.minor * c;
        let f = ((rho - self.d) * (rho + self.d)).sqrt();
        let m = cross(self.axis, self.u);
        core::array::from_fn(|i| self.c[i] + self.u[i] * self.d + m[i] * f + self.axis[i] * self.minor * s)
    }
    fn back(&self) -> Self {
        Self { axis: self.axis.map(|x| -x), u: self.u.map(|x| -x), d: -self.d, ..*self }
    }
    fn curve<T: StoresFoot>(&self) -> Curve3<T> {
        let f = T::from_f64;
        let v = |a: V| Vec3::new(f(a[0]), f(a[1]), f(a[2]));
        Curve3::Spiric {
            frame: Frame::new(Point3::new(f(self.c[0]), f(self.c[1]), f(self.c[2])), v(self.axis), v(self.u)),
            ring: RingTorus::fixture_at(self.major, self.minor, Tol::witness()),
            offset: f(self.d),
        }
    }
}
fn far(a: V, b: V) -> f64 {
    let d: V = core::array::from_fn(|i| a[i] - b[i]);
    dot(d, d).sqrt()
}

fn bound(draws: usize, seed: u64) {
    let mut g = Rng(seed);
    let z = band().zero();
    let (mut yes, mut no, mut err, mut bad, mut worst) = (0, 0, 0, 0, 0.0f64);
    let mut kinds = [[0usize; 2]; 6];
    // The kernel's own place against this file's, once a draw.
    let mut eval_off = 0.0f64;
    for _ in 0..draws {
        let kind = g.pick(6);
        let axis = unit([g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)]);
        let u = unit(cross(axis, [g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)]));
        let (major, minor) = [(2.0, 1.0), (2.0, 0.02), (1.05, 1.0), (30.0, 4.0)][g.pick(4)];
        let hole = major - minor;
        let d = match kind {
            // Near the inner circle: the oval about to touch its twin.
            0 => hole * (1.0 - 10f64.powf(g.r(-9.0, -1.0))),
            1 => hole - z * g.r(1.0, 1e4),
            // Near the axis' plane.
            2 => z * g.r(-10.0, 10.0),
            _ => g.r(-0.95, 0.95) * hole,
        };
        let c = [g.r(-3.0, 3.0), g.r(-3.0, 3.0), g.r(-3.0, 3.0)];
        let a = Oval { c, axis, u, major, minor, d };
        // Each datum moved by its own share of the zero.
        let by = z * 10f64.powf(g.r(-3.0, 0.7));
        let mut o = |on: bool| if on { g.r(-by, by) } else { 0.0 };
        let which = kind;
        let axis2 = unit(core::array::from_fn(|i| axis[i] + o(which != 3)));
        let u2: V = core::array::from_fn(|i| u[i] + o(which != 3));
        let k = dot(u2, axis2);
        let u2 = unit(core::array::from_fn(|i| u2[i] - axis2[i] * k));
        let mut b = Oval {
            c: core::array::from_fn(|i| c[i] + o(which != 4)),
            axis: axis2,
            u: u2,
            major: major + o(true),
            minor: minor + o(which != 5),
            d: d + o(which != 5),
        };
        if which == 5 {
            // Radii against each other: one at the far side, parted round.
            b.minor = minor - (b.major - major);
        }
        if g.unit() < 0.5 {
            b = b.back();
        }
        let (ca, cb) = (a.curve::<f64>(), b.curve::<f64>());
        let v0 = g.r(-4.0, 4.0);
        let len = g.r(0.05, 6.0);
        let w0 = g.r(-4.0, 4.0);
        let wlen = g.r(0.05, 6.0);
        let p = ca.eval(v0);
        eval_off = eval_off.max(far([p.x, p.y, p.z], a.at(v0)));
        let met = meet(&Span::new(&ca, (v0, v0 + len)), &Span::new(&cb, (w0, w0 + wlen)), band());
        let shared = match &met {
            Ok(m) => m.shared,
            Err(e) => {
                err += 1;
                e.shared
            }
        };
        let Some(sense) = shared else {
            no += 1;
            kinds[kind][0] += 1;
            continue;
        };
        yes += 1;
        kinds[kind][1] += 1;
        let way = if sense == Sense::Same { 1.0 } else { -1.0 };
        let mut most = 0.0f64;
        for i in 0..1500 {
            let v = TAU * f64::from(i) / 1500.0;
            most = most.max(far(a.at(v), b.at(way * v)));
        }
        worst = worst.max(most / z);
        if !(most <= z * 1.0001 + 3e-14) {
            bad += 1;
            if bad < 5 {
                println!("BAD {most:e} zero {z:e} kind {kind}: {a:?} {b:?}");
            }
        }
        // A run it names: where the two spans really overlap.
        if let Ok(m) = &met {
            let (lo, hi) = if way > 0.0 { (w0, w0 + wlen) } else { (-w0 - wlen, -w0) };
            let overlap: f64 = (-4..=4)
                .map(|k| {
                    let s = TAU * f64::from(k);
                    ((v0 + len).min(hi + s) - v0.max(lo + s)).max(0.0)
                })
                .sum();
            if m.shares_a_run() != (overlap > 0.0) && (overlap == 0.0 || overlap > 1e-3) {
                println!("RUN {:?} overlap {overlap:e}: {a:?} ({v0},{len}) ({w0},{wlen})", m.shares_a_run());
            }
        }
    }
    println!("bound: {yes} one, {no} not, {err} refused, {bad} BAD, worst {worst:.3} zeros, eval off {eval_off:e}, by kind {kinds:?}");
}

/// `sectors::one_edge` as the PR has it, on public readings.
fn one_edge(a: (&Curve3<f64>, (f64, f64), SpanEnd), b: (&Curve3<f64>, (f64, f64), SpanEnd)) -> bool {
    let far_end = |c: &Curve3<f64>, p: (f64, f64), f: SpanEnd| c.eval(if f == SpanEnd::Start { p.1 } else { p.0 });
    if (far_end(a.0, a.1, a.2) - far_end(b.0, b.1, b.2)).norm() > band().zero() {
        return false;
    }
    let out = if a.2 == b.2 { Sense::Same } else { Sense::Opposite };
    match meet(&Span::new(a.0, a.1), &Span::new(b.0, b.1), band()) {
        Ok(m) => m.shared == Some(out) && m.shares_a_run() && m.beside.is_empty(),
        Err(_) => false,
    }
}

fn edge(draws: usize, seed: u64) {
    let mut g = Rng(seed);
    let z = band().zero();
    let mut tally = [[0usize; 3]; 5];
    for _ in 0..draws {
        let kind = g.pick(5);
        let by = (z * [0.3, 0.9, 1.1, 2.0, 11.0, 30.0, 1e3, 1e6][g.pick(8)]).min(0.3);
        let (a, pa, b, pb) = match kind {
            // Splines alike but for some controls past the corner.
            0..=2 => {
                let n = 9;
                let mut p: Vec<Point3<f64>> = vec![Point3::new(0.0, 0.0, 0.0)];
                for i in 1..n {
                    let t = i as f64 * 0.3;
                    p.push(Point3::new(t, g.r(-0.3, 0.3), g.r(-0.3, 0.3)));
                }
                let mut q = p.clone();
                let first = [3, 6, 2][kind];
                for (i, q) in q.iter_mut().enumerate().take(n - 1).skip(first) {
                    if kind == 0 || i == first {
                        *q = *q + Vec3::new(0.0, g.r(-1.0, 1.0), 1.0) * by;
                    }
                }
                let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 6.0, 6.0, 6.0];
                let net = |p: Vec<Point3<f64>>| {
                    let k = KnotVector::clamped(knots.clone(), 3).unwrap();
                    Curve3::Nurbs(std::sync::Arc::new(NurbsCurve3::new(k, p, vec![1.0; n]).unwrap()))
                };
                (net(p), (0.0, 6.0), net(q), (0.0, 6.0))
            }
            // Ovals with one start and one far end, other radii.
            3 => {
                let o = Oval { c: [0.0; 3], axis: [0.0, 1.0, 0.0], u: [1.0, 0.0, 0.0], major: 2.0, minor: 1.0, d: 0.5 };
                // Bigger by `s` and smaller by `s`: alike at v = 0 alone.
                let q = Oval { major: 2.0 + by, minor: 1.0 - by, ..o };
                let len = g.r(1e-3, 6.0);
                (o.curve(), (0.0, len), q.curve(), (0.0, len))
            }
            // The two ways round one oval, or an arc and what is left of it.
            _ => {
                let o = Oval { c: [0.0; 3], axis: [0.0, 1.0, 0.0], u: [1.0, 0.0, 0.0], major: 2.0, minor: 1.0, d: 0.5 };
                let (s, l) = (g.r(-3.0, 3.0), g.r(0.1, 6.0));
                (o.curve(), (s, s + l), o.back().curve(), (-s, -s + TAU - l))
            }
        };
        for swap in [false, true] {
            let rev = b.reversed();
            let same = (&b, pb, SpanEnd::Start);
            let other = (&rev, (-pb.1, -pb.0), SpanEnd::Stop);
            let y = if swap { other } else { same };
            let said = one_edge((&a, pa, SpanEnd::Start), y);
            let most = (0..=600)
                .map(|i| {
                    let t = f64::from(i) / 600.0;
                    (a.eval(pa.0 + (pa.1 - pa.0) * t) - b.eval(pb.0 + (pb.1 - pb.0) * t)).norm()
                })
                .fold(0.0, f64::max);
            tally[kind][usize::from(said)] += 1;
            if said && most > z * 1.001 + 1e-14 {
                tally[kind][2] += 1;
                if tally[kind][2] < 4 {
                    println!("BAD one edge, {:.2} zeros apart: kind {kind} by {:.2} zeros swap {swap}", most / z, by / z);
                }
            }
        }
    }
    println!("edge [no, yes, BAD] by kind (spline tail, spline late, spline near, radii, other way round): {tally:?}");
}

fn record() {
    let z = band().zero();
    let o = Oval { c: [0.0; 3], axis: [0.0, 1.0, 0.0], u: [1.0, 0.0, 0.0], major: 2.0, minor: 1.0, d: 0.5 };
    let f = Interval::from_f64;
    use geom_core::Real;
    for (what, lift) in [("one oval", 0.0), ("lifted 3 zeros", 3.0), ("lifted 5 zeros", 5.0), ("lifted 100 zeros", 100.0)] {
        for (name, s, t) in [
            ("apart", (0.0, 1.0), (2.0, 3.0)),
            ("crossing nowhere, near", (0.0, 1.0), (1.01, 2.0)),
            ("copies", (0.0, 1.0), (0.0, 1.0)),
        ] {
            let q = Oval { c: [0.0, lift * z, 0.0], ..o };
            let (a, b) = (o.curve::<Interval>(), q.curve::<Interval>());
            let log = geom_core::k_stats::Bracket::open();
            let met = meet(&Span::new(&a, (f(s.0), f(s.1))), &Span::new(&b, (f(t.0), f(t.1))), band());
            let left = log.finish();
            let said: Vec<String> = left.escalations.iter().take(2).map(|e| format!("{:?} terminal={}", e.predicate(), e.source.terminal_sliver)).collect();
            let ans = match met {
                Ok(m) => format!("ok shared {:?} points {}", m.shared, m.points.len()),
                Err(e) => format!("refused {:?}", e.fault).chars().take(160).collect(),
            };
            println!("{what}, {name}: {ans}; escalations {} {said:?}", left.escalations.len());
        }
    }
}

/// One oval of a torus whose tube is a box `w` wide, and two spans of it.
fn boxed() {
    use geom_core::{Bounds, Real};
    let f = Interval::from_f64;
    for w in [0.0, 1e-12, 1e-10, 1e-9, 1e-8, 1e-7, 1e-5, 1e-3] {
        let minor = Interval::from_bounds(1.0 - w, 1.0 + w);
        let oval = || Curve3::Spiric {
            frame: Frame::new(
                Point3::new(f(0.0), f(0.0), f(0.0)),
                Vec3::new(f(0.0), f(1.0), f(0.0)),
                Vec3::new(f(1.0), f(0.0), f(0.0)),
            ),
            ring: RingTorus::fixture(f(2.0), minor, Tol::witness()),
            offset: f(0.5),
        };
        for (name, s, t) in [
            ("apart", (0.0, 1.0), (2.0, 3.0)),
            ("abutting", (0.0, 1.5), (1.5, 3.0)),
            ("two halves", (0.0, core::f64::consts::PI), (core::f64::consts::PI, TAU)),
            ("copies", (0.0, 1.5), (0.0, 1.5)),
        ] {
            let (a, b) = (oval(), oval());
            let log = geom_core::k_stats::Bracket::open();
            let met = meet(&Span::new(&a, (f(s.0), f(s.1))), &Span::new(&b, (f(t.0), f(t.1))), band());
            let left = log.finish().escalations;
            let said: Vec<String> = left.iter().take(2).map(|e| format!("{:?} terminal={}", e.predicate(), e.source.terminal_sliver)).collect();
            let ans = match met {
                Ok(m) => format!("ok shared {:?} points {}", m.shared, m.points.len()),
                Err(e) => format!("refused {:?}", e.fault).chars().take(60).collect(),
            };
            println!("tube 1 +- {w:e}, {name}: {ans}; escalations {} {said:?}", left.len());
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = a.get(2).map_or(20000, |n| n.parse().unwrap());
    let seed = a.get(3).map_or(1, |n| n.parse().unwrap());
    match a[1].as_str() {
        "bound" => bound(n, seed),
        "edge" => edge(n, seed),
        "boxed" => boxed(),
        _ => record(),
    }
}
