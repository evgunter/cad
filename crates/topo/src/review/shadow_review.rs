//! Review probe: `shadow::covered` held to sampled points and discs, by code
//! that shares nothing with its reading. Child of `shadow`, for its boxes.
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::cast_precision_loss)]
use super::*;
use geom_core::Interval;

type P2 = [f64; 2];
#[derive(Clone, Debug)]
pub enum E {
    L(P2, P2),
    /// centre, radius, start angle, signed turn, start, end
    A(P2, f64, f64, f64, P2, P2),
}
type Shape = Vec<Vec<E>>; // loops, inside on the left

pub struct R(u64);
impl R {
    fn n(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn u(&mut self) -> f64 {
        (self.n() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn k(&mut self, n: usize) -> usize {
        ((self.n() >> 20) as usize) % n
    }
}

fn hyp(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// corners with the turn of the side that leaves each
fn edges(c: &[(P2, f64)]) -> Vec<E> {
    let n = c.len();
    // One corner is a whole circle: its middle and its radius.
    if n == 1 {
        let ((o, t), tau) = (c[0], core::f64::consts::TAU);
        let a = [o[0] + t.abs(), o[1]];
        return vec![E::A(o, t.abs(), 0.0, tau * t.signum(), a, a)];
    }
    (0..n)
        .map(|k| {
            let ((a, t), (b, _)) = (c[k], c[(k + 1) % n]);
            if t == 0.0 {
                return E::L(a, b);
            }
            let d = [b[0] - a[0], b[1] - a[1]];
            let up = 0.5 / (t / 2.0).tan();
            let o = [(a[0] + b[0]) / 2.0 - d[1] * up, (a[1] + b[1]) / 2.0 + d[0] * up];
            E::A(o, hyp(a, o), (a[1] - o[1]).atan2(a[0] - o[0]), t, a, b)
        })
        .collect()
}
fn poly(c: &[P2]) -> Vec<(P2, f64)> {
    c.iter().map(|&x| (x, 0.0)).collect()
}
fn rev(c: &[(P2, f64)]) -> Vec<(P2, f64)> {
    let n = c.len();
    (0..n).map(|k| (c[(n - k) % n].0, -c[n - 1 - k].1)).collect()
}
fn on_arc(ang: f64, from: f64, turn: f64) -> bool {
    let d = if turn > 0.0 { ang - from } else { from - ang };
    d.rem_euclid(core::f64::consts::TAU) <= turn.abs()
}
fn inside(s: &Shape, x: P2) -> bool {
    let mut c = 0;
    for e in s.iter().flatten() {
        match *e {
            E::L(a, b) => {
                if (a[1] > x[1]) != (b[1] > x[1])
                    && x[0] < a[0] + (x[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
                {
                    c += 1;
                }
            }
            E::A(o, r, _, _, a, b) if a == b => c += usize::from(hyp(x, o) < r),
            E::A(o, r, from, turn, a, b) => {
                // the chord's crossing, and whether x is between chord and arc
                if (a[1] > x[1]) != (b[1] > x[1])
                    && x[0] < a[0] + (x[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
                {
                    c += 1;
                }
                // segment of the disc cut off by the chord on the arc's side
                let side = (b[0] - a[0]) * (x[1] - a[1]) - (b[1] - a[1]) * (x[0] - a[0]);
                let in_seg = hyp(x, o) < r && if turn > 0.0 { side < 0.0 } else { side > 0.0 };
                let _ = from;
                if in_seg {
                    c += 1;
                }
            }
        }
    }
    c % 2 == 1
}
fn dist(s: &Shape, x: P2) -> f64 {
    let mut m = f64::INFINITY;
    for e in s.iter().flatten() {
        let d = match *e {
            E::L(a, b) => {
                let d = [b[0] - a[0], b[1] - a[1]];
                let t = ((x[0] - a[0]) * d[0] + (x[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]);
                let t = t.clamp(0.0, 1.0);
                hyp(x, [a[0] + t * d[0], a[1] + t * d[1]])
            }
            E::A(o, r, from, turn, a, b) => {
                let ang = (x[1] - o[1]).atan2(x[0] - o[0]);
                if on_arc(ang, from, turn) {
                    (hyp(x, o) - r).abs()
                } else {
                    hyp(x, a).min(hyp(x, b))
                }
            }
        };
        m = m.min(d);
    }
    m
}
fn at(e: &E, t: f64) -> (P2, P2) {
    match *e {
        E::L(a, b) => {
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0].hypot(d[1]);
            ([a[0] + t * d[0], a[1] + t * d[1]], [-d[1] / l, d[0] / l])
        }
        E::A(o, r, from, turn, ..) => {
            let g = from + t * turn;
            let n = [g.cos(), g.sin()];
            let s = -turn.signum();
            ([o[0] + r * n[0], o[1] + r * n[1]], [s * n[0], s * n[1]])
        }
    }
}

fn drawn<T: ScalarLanes>(s: &Shape) -> Region<T> {
    let c = T::from_f64;
    let p = |x: P2| Point2::new(c(x[0]), c(x[1]));
    Region::new(
        s.iter()
            .map(|l| {
                l.iter()
                    .map(|e| match *e {
                        E::L(a, b) => Drawn { pieces: vec![Side::Straight([p(a), p(b)])], hollow: false },
                        E::A(o, r, from, turn, ..) => {
                            let w = |k: u32| {
                                let g = from + turn * f64::from(k) / 4.0;
                                Vec2::new(c(g).cos(), c(g).sin())
                            };
                            Drawn {
                                pieces: (0..4)
                                    .map(|k| {
                                        let o2 = if turn > 0.0 { [w(k), w(k + 1)] } else { [w(k + 1), w(k)] };
                                        Side::round(p(o), (c(r), c(r)), o2)
                                    })
                                    .collect(),
                                hollow: turn < 0.0,
                            }
                        }
                    })
                    .collect()
            })
            .collect(),
    )
}

/// `covered` by the sides of the second, with the boxes it ends with.
fn boxes(a: &Region<f64>, b: &Region<f64>, cap: f64, out: f64) -> Option<(f64, Vec<Boxed<f64>>)> {
    let pair = Pair::new(a, b, cap)?;
    let said = pair.covered(1, out)?;
    let mut slots = vec![None; b.edges.len()];
    let boxes: Vec<_> = pair.near[1].iter().map(|&k| Boxed::least(b, k, out)).collect();
    for (slot, at) in boxes.iter().enumerate() {
        slots[at.at] = Some(slot);
    }
    let work = Work(Cell::new(usize::MAX));
    let mut read = Reading { a, b, boxes, slots, cap, out, clear: out * 0.125, work: &work };
    for &k in &pair.near[0] {
        let side = &a.edges[k].side;
        let near = b.reached(&side.extent(), cap, &work)?;
        read.box_in(side, &near, side.halvings(out * 0.125)?)?;
    }
    Some((said, read.boxes))
}

fn said_of<T: ScalarLanes>(a: &Region<T>, b: &Region<T>, cap: T, out: T) -> Option<T> {
    Pair::new(a, b, cap)?.covered(1, out)
}

/// Whether x is in the box, own reading; `slack` wider.
fn in_box(b: &Boxed<f64>, x: P2, out: f64, slack: f64) -> bool {
    match b.edge.side {
        Side::Straight([p, q]) => {
            let (p, q) = ([p.x, p.y], [q.x, q.y]);
            let l = hyp(p, q);
            let w = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
            let v = [x[0] - p[0], x[1] - p[1]];
            let (s, h) = (v[0] * w[0] + v[1] * w[1], v[1] * w[0] - v[0] * w[1]);
            h > -out - slack && h < b.deep + slack && s > -b.past[0] - slack && s < l + b.past[1] + slack
        }
        Side::Round { centre, radii, out: w, .. } => {
            let v = [x[0] - centre.x, x[1] - centre.y];
            let r = v[0].hypot(v[1]);
            let (lo, hi) = if b.edge.hollow { (radii.0 - out, radii.1 + b.deep) } else { (radii.0 - b.deep, radii.1 + out) };
            let s0 = w[0].x * v[1] - w[0].y * v[0];
            let s1 = v[0] * w[1].y - v[1] * w[1].x;
            r > lo - slack && r < hi + slack && s0 > -b.past[0] - slack && s1 > -b.past[1] - slack
                && v[0] * (w[0].x + w[1].x) + v[1] * (w[0].y + w[1].y) > 0.0
        }
    }
}

fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> Vec<(P2, f64)> {
    poly(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

/// Every corner that turns enough rounded by an arc of about this radius.
fn round(c: &[P2], r: f64, rng: &mut R, share: f64) -> Vec<(P2, f64)> {
    let n = c.len();
    let mut o = vec![];
    for i in 0..n {
        let (a, x, b) = (c[(i + n - 1) % n], c[i], c[(i + 1) % n]);
        let (u, v) = ([x[0] - a[0], x[1] - a[1]], [b[0] - x[0], b[1] - x[1]]);
        let (lu, lv) = (hyp(a, x), hyp(x, b));
        let t = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        let cut = r * (t.abs() / 2.0).tan();
        if t.abs() < 0.1 || cut > 0.4 * lu.min(lv) || rng.u() > share {
            o.push((x, 0.0));
        } else {
            o.push(([x[0] - u[0] / lu * cut, x[1] - u[1] / lu * cut], t));
            o.push(([x[0] + v[0] / lv * cut, x[1] + v[1] / lv * cut], 0.0));
        }
    }
    o
}

fn base(rng: &mut R, cap: f64) -> (&'static str, Vec<(P2, f64)>, bool) {
    let small = cap * [0.3, 1.0, 2.0, 3.0, 5.0, 11.0, 30.0][rng.k(7)];
    let small = small.min(0.2);
    match rng.k(14) {
        0 => ("L", poly(&[[-0.6, -0.6], [0.6, -0.6], [0.6, 0.0], [0.0, 0.0], [0.0, 0.6], [-0.6, 0.6]]), true),
        1 => ("U", poly(&[[-0.6, -0.5], [0.6, -0.5], [0.6, 0.5], [0.2, 0.5], [0.2, -0.1], [-0.2, -0.1], [-0.2, 0.5], [-0.6, 0.5]]), true),
        2 => {
            // comb with thin teeth and thin gaps
            let mut c = vec![[0.8, -0.5], [0.8, -0.2]];
            let n = 2 + rng.k(4);
            let p = 1.6 / n as f64;
            for k in (0..n).rev() {
                let x = -0.8 + p * k as f64;
                let w = if rng.k(2) == 0 { small.min(0.4 * p) } else { p * 0.5 };
                c.extend([[x + 0.1 * p + w, -0.2], [x + 0.1 * p + w, 0.5], [x + 0.1 * p, 0.5], [x + 0.1 * p, -0.2]]);
            }
            c.extend([[-0.8, -0.2], [-0.8, -0.5]]);
            ("comb", poly(&c), true)
        }
        3 => {
            // a slot, of this width: narrow gap
            let w = small;
            ("slot", poly(&[[-0.6, -0.5], [0.6, -0.5], [0.6, 0.5], [w / 2.0, 0.5], [w / 2.0, -0.2], [-w / 2.0, -0.2], [-w / 2.0, 0.5], [-0.6, 0.5]]), true)
        }
        4 => {
            let w = small;
            ("fin", poly(&[[-0.6, -0.5], [0.6, -0.5], [0.6, 0.0], [w / 2.0, 0.0], [w / 2.0, 0.6], [-w / 2.0, 0.6], [-w / 2.0, 0.0], [-0.6, 0.0]]), true)
        }
        5 => {
            // sharp reflex
            let w = small;
            ("notch", poly(&[[-0.6, -0.5], [0.6, -0.5], [0.6, 0.5], [w / 2.0, 0.5], [0.05, -0.2], [-w / 2.0, 0.5], [-0.6, 0.5]]), true)
        }
        6 => {
            let w = small;
            ("spike", poly(&[[-0.6, -0.5], [0.6, -0.5], [0.6, 0.0], [w / 2.0, 0.0], [0.1, 0.7], [-w / 2.0, 0.0], [-0.6, 0.0]]), true)
        }
        7 => {
            // a round room behind a neck: nearly closed arcs, in or out
            let (r, half) = (0.2, (small / 2.0).min(0.1));
            let t = core::f64::consts::TAU - 2.0 * (half / r).asin();
            let y = 0.5;
            ("keyhole", vec![([-0.6, -0.5], 0.0), ([0.6, -0.5], 0.0), ([0.6, y], 0.0), ([half, y], -t), ([-half, y], 0.0), ([-0.6, y], 0.0)], true)
        }
        8 => {
            let (r, half) = (0.2, (small / 2.0).min(0.1));
            let t = core::f64::consts::TAU - 2.0 * (half / r).asin();
            ("knob", vec![([-0.6, -0.5], 0.0), ([0.6, -0.5], 0.0), ([0.6, 0.0], 0.0), ([half, 0.0], t), ([-half, 0.0], 0.0), ([-0.6, 0.0], 0.0)], true)
        }
        9 => {
            // step as small as this in a long side
            let w = small;
            ("small step", poly(&[[-0.6, -0.5], [0.6, -0.5], [0.6, 0.5], [0.1, 0.5], [0.1, 0.5 - w], [-0.6, 0.5 - w]]), true)
        }
        10 => {
            let w = small;
            ("small bump", poly(&[[-0.6, -0.5], [0.6, -0.5], [0.6, 0.5], [0.1 + w, 0.5], [0.1 + w, 0.5 + w], [0.1, 0.5 + w], [0.1, 0.5], [-0.6, 0.5]]), true)
        }
        11 => {
            // chain of short sides, some arcs
            let n = 5 + rng.k(9);
            let c: Vec<P2> = (0..n)
                .map(|k| {
                    let t = core::f64::consts::TAU * (k as f64 + rng.r(-0.3, 0.3)) / n as f64;
                    let r = rng.r(0.25, 0.75);
                    [r * t.cos(), r * t.sin()]
                })
                .collect();
            let mut c = poly(&c);
            for x in &mut c {
                x.1 = [0.0, 0.0, 0.3, -0.3][rng.k(4)];
            }
            ("drawn", c, false)
        }
        12 => {
            // tiny whole part
            let w = small * 3.0;
            ("tiny L", poly(&[[-w, -w], [w, -w], [w, 0.0], [0.0, 0.0], [0.0, w], [-w, w]]), true)
        }
        _ => {
            let n = 4 + rng.k(5);
            let t = if rng.k(2) == 0 { -rng.r(0.5, 1.4) } else { rng.r(1.0, 3.0) };
            let c = (0..n)
                .map(|k| {
                    let g = core::f64::consts::TAU * k as f64 / n as f64;
                    ([0.6 * g.cos(), 0.6 * g.sin()], t)
                })
                .collect();
            ("flower", c, false)
        }
    }
}

/// Loops of a few caps, next to one another, each off its fellow by a bit.
fn tiny(rng: &mut R, cap: f64) -> (&'static str, Shape, Shape) {
    let kind = rng.k(4);
    let many = 1 + rng.k(4);
    let far = cap * [0.0, 1e-4, 1e-3, 0.01, 0.05, 0.2, 0.6][rng.k(7)];
    let wide = cap * 12.0 * many as f64;
    let mut a = vec![edges(&rect(-wide, wide, -wide, wide))];
    let mut b = a.clone();
    // A post in its hole, the hole over the post, or one post on another.
    let how = rng.k(4);
    let hollow = how < 2;
    if !hollow {
        b.clear();
    }
    if how == 3 {
        a.clear();
    }
    let pitch = cap * [4.0, 6.0, 9.0][rng.k(3)];
    for k in 0..many {
        let at = [pitch * (k % 2) as f64 + rng.r(-0.1, 0.1) * cap, pitch * (k / 2) as f64];
        let r = cap * rng.r(0.3, 0.45 * pitch / cap);
        let c: Vec<(P2, f64)> = match if kind == 3 { rng.k(3) } else { kind } {
            0 => vec![([0.0, 0.0], r)],
            1 => {
                let n = 3 + rng.k(20);
                let round = 6.283 / n as f64;
                let t = [0.0, 0.1, -0.1, round, 1.01 * round, 1.1 * round, 0.9 * round][rng.k(7)];
                (0..n).map(|k| { let g = core::f64::consts::TAU * k as f64 / n as f64; ([r * g.cos(), r * g.sin()], t) }).collect()
            }
            _ => {
                let n = 3 + rng.k(8);
                (0..n).map(|k| { let g = core::f64::consts::TAU * k as f64 / n as f64; let r = r * rng.r(0.5, 1.0); ([r * g.cos(), r * g.sin()], [0.0, 0.3, -0.3][rng.k(3)]) }).collect()
            }
        };
        let g = rng.r(0.0, 6.3);
        let c = moved(&c, at, g, 1.0);
        let mut d = moved(&c, [rng.r(-far, far), rng.r(-far, far)], 0.0, 1.0);
        if c.len() == 1 {
            d[0].1 += rng.r(-far, far);
        } else {
            for x in &mut d {
                x.0 = [x.0[0] + rng.r(-far, far), x.0[1] + rng.r(-far, far)];
            }
        }
        // A post in its hole, or a hole over a hole that has a post in it.
        if hollow {
            b.push(edges(&rev(&c)));
            if k == 0 {
                a.clear();
            }
            a.push(edges(&d));
        } else {
            b.push(edges(&c));
            a.push(edges(&if how == 3 { d } else { rev(&d) }));
        }
    }
    (["tiny circles", "tiny gons", "tiny drawn", "tiny mixed"][kind], a, b)
}

/// The most of a disc of this radius that is in boxes, over `πρ`.
fn share(all: &[Boxed<f64>], x: P2, r: f64, out: f64) -> f64 {
    const N: i32 = 48;
    let h = r / f64::from(N);
    let mut n = 0u32;
    for i in -N..N {
        for j in -N..N {
            let d = [(f64::from(i) + 0.5) * h, (f64::from(j) + 0.5) * h];
            if d[0].hypot(d[1]) < r && all.iter().any(|k| in_box(k, [x[0] + d[0], x[1] + d[1]], out, 0.0)) {
                n += 1;
            }
        }
    }
    f64::from(n) * h * h / (core::f64::consts::PI * r)
}

/// Straight sides cut in pieces by corners on them.
fn cut(c: &[(P2, f64)], rng: &mut R, cap: f64) -> Vec<(P2, f64)> {
    let n = c.len();
    let mut o = vec![];
    for k in 0..n {
        o.push(c[k]);
        let (a, b) = (c[k].0, c[(k + 1) % n].0);
        if c[k].1 == 0.0 && rng.k(3) == 0 {
            let l = hyp(a, b);
            let s = (cap * [0.2, 1.0, 3.0, 11.0][rng.k(4)] / l).min(0.4);
            let ts = match rng.k(3) {
                0 => vec![s],
                1 => vec![0.5, (0.5 + s).min(0.95)],
                _ => vec![0.3, 0.6],
            };
            for t in ts {
                o.push(([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])], 0.0));
            }
        }
    }
    o
}

fn moved(c: &[(P2, f64)], by: P2, turn: f64, scale: f64) -> Vec<(P2, f64)> {
    let (s, k) = turn.sin_cos();
    let one = if c.len() == 1 { scale } else { 1.0 };
    c.iter()
        .map(|&([x, y], t)| (x, y, t * one))
        .map(|(x, y, t)| ([scale * (x * k - y * s) + by[0], scale * (x * s + y * k) + by[1]], t))
        .collect()
}

#[test]
fn review_fuzz() {
    let var = |n: &str, d: f64| std::env::var(n).ok().and_then(|x| x.parse().ok()).unwrap_or(d);
    let seed = var("RV_SEED", 1.0) as u64;
    let many = var("RV_N", 3000.0) as usize;
    let mut tally = std::collections::BTreeMap::<String, [usize; 2]>::new();
    let (mut bad, mut nearest, mut disagree, mut touched) = (0usize, 0.0f64, [0usize; 2], 0usize);
    let mut charged = (0.0f64, String::new());
    let (only, tiny_share) = (var("RV_ONLY", -1.0), var("RV_TINY", 0.4));
    for case in 0..many {
        if only >= 0.0 && only as usize != case {
            continue;
        }
        let mut rng = R(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(seed * 1_000_003 + case as u64 + 1) | 1);
        for _ in 0..5 {
            rng.n();
        }
        let cap = [0.03, 0.01, 1e-3, 1e-6][rng.k(4)];
        let (name, c, sharp) = base(&mut rng, cap);
        let mut c = c;
        if sharp && rng.k(3) == 0 && c.iter().all(|x| x.1 == 0.0) {
            let r = [cap * 0.7, cap * 1.5, cap * 4.0, cap * 12.0, 0.05][rng.k(5)];
            let share = [0.5, 1.0][rng.k(2)];
            let p: Vec<P2> = c.iter().map(|x| x.0).collect();
            c = round(&p, r, &mut rng, share);
        }
        if rng.k(3) == 0 {
            c = cut(&c, &mut rng, cap);
        }
        let whole = rng.r(0.0, 6.0) * (rng.k(3) > 0) as u8 as f64;
        c = moved(&c, [0.0; 2], whole, 1.0);
        // The other: moved a little, or a lot.
        let d = cap * [0.0, 1e-3, 0.1, 0.4, 0.8, 1.0, 2.0, 20.0][rng.k(8)];
        let g = rng.r(0.0, 6.3);
        let by = [d * g.cos(), d * g.sin()];
        let turn = [0.0, 0.0, cap, 0.3 * cap, 0.5, 3.0][rng.k(6)];
        let scale = [1.0, 1.0, 1.0 - cap, 1.0 + cap, 0.5, 1.3][rng.k(6)];
        let mut other = moved(&c, by, turn, scale);
        if rng.k(5) == 0 && name == "drawn" {
            for x in &mut other {
                x.0 = [x.0[0] + rng.r(-cap, cap), x.0[1] + rng.r(-cap, cap)];
            }
        }
        let plate = |c: &[(P2, f64)]| vec![edges(&rect(-1.5, 1.5, -1.5, 1.5)), edges(&rev(c))];
        let (mut a, mut b): (Shape, Shape) = (vec![edges(&other)], plate(&c));
        match rng.k(8) {
            0 => {
                // a tube on the hole's edge: a boss with a hole of its own
                a.push(edges(&rev(&moved(&c, [0.0; 2], 0.0, 0.5))));
                if inside(&vec![edges(&moved(&c, [0.0; 2], 0.0, 0.5))], c[0].0) {
                    a.pop();
                }
            }
            1 => {
                // an island in the hole, that the other covers or not
                let i = rect(-1.3, -1.1, -1.3, 1.3);
                a = plate(&other);
                b = vec![edges(&c)];
                if rng.k(2) == 0 {
                    a[0] = edges(&rect(-1.0, 1.0, -1.0, 1.0));
                    b.push(edges(&i));
                }
            }
            2 => b = vec![edges(&c)],
            _ => {}
        }
        let mut name = name;
        if rng.u() < tiny_share {
            (name, a, b) = tiny(&mut rng, cap);
        }
        if rng.k(2) == 0 {
            core::mem::swap(&mut a, &mut b);
        }
        let w = 4.0;
        let out = [cap * 3.0 / 16.0 / w, cap / 100.0 / w, cap / 1000.0 / w, cap * 0.1][rng.k(4)];
        let (oa, ob) = (drawn::<f64>(&a), drawn::<f64>(&b));
        let got = boxes(&oa, &ob, cap, out);
        let e = tally.entry(name.to_string()).or_default();
        e[0] += 1;
        if case % 8 == 0 {
            let i = Interval::from_f64;
            let wide = said_of(&drawn::<Interval>(&a), &drawn(&b), i(cap), i(out));
            if wide.is_some() != got.is_some() {
                disagree[usize::from(wide.is_some())] += 1;
            }
        }
        let Some((said, all)) = got else { continue };
        if only >= 0.0 {
            println!("a {a:?}\nb {b:?}\ncap {cap} out {out} said {said}");
            for k in &all {
                println!("  box {} {:?} hollow {} deep {} past {:?}", k.at, k.edge.side, k.edge.hollow, k.deep, k.past);
            }
        }
        e[1] += 1;
        let es: Vec<E> = a.iter().chain(b.iter()).flatten().cloned().collect();
        let slack = 1e-13 + out * 1e-9;
        let mut worst = 0.0f64;
        for s in 0..1500 {
            let x = match s % 5 {
                0 => [rng.r(-1.6, 1.6), rng.r(-1.6, 1.6)],
                k => {
                    let e = &es[rng.k(es.len())];
                    let t = match k {
                        1 => rng.u(),
                        2 => 0.0,
                        3 => 1.0,
                        _ => rng.u(),
                    };
                    let (p, n) = at(e, t);
                    let w = [out, cap, 3.0 * cap][rng.k(3)];
                    let (h, j) = (rng.r(-w, w), if k == 2 || k == 3 { rng.r(-w, w) } else { 0.0 });
                    [p[0] + h * n[0] + j * n[1], p[1] + h * n[1] - j * n[0]]
                }
            };
            if inside(&a, x) && inside(&b, x) {
                let r = dist(&a, x).min(dist(&b, x));
                if r < 1e-12 {
                    continue;
                }
                touched += 1;
                worst = worst.max(r);
                if !all.iter().any(|k| in_box(k, x, out, slack)) {
                    bad += 1;
                    println!("NOT IN A BOX case {case} {name} at {x:?} r {r:e} cap {cap:e} out {out:e} said {said:e}");
                    break;
                }
            }
        }
        // Whatever disc of up to the cap is charged for what it has in boxes.
        for _ in 0..if out > 0.03 * cap { 12 } else { 0 } {
            if all.is_empty() {
                break;
            }
            let k = &all[rng.k(all.len())];
            let m = k.edge.side.middle().unwrap();
            let [p, q] = k.edge.side.ends();
            let m = [[m.x, m.y], [p.x, p.y], [q.x, q.y]][rng.k(3)];
            let r = cap * [1.0, 1.0, 0.7, 0.3][rng.k(4)];
            let x = [m[0] + rng.r(-1.5, 1.5) * cap, m[1] + rng.r(-1.5, 1.5) * cap];
            let has = share(&all, x, r, out) / said;
            if has > charged.0 {
                charged = (has, format!("case {case} {name} at {x:?} r {:.2} out {:.3} said {:.3} cap", r / cap, out / cap, said / cap));
            }
        }
        // climb
        nearest = nearest.max(worst / said);
        if worst > said {
            bad += 1;
            println!("DISC case {case} {name} seed {seed} {worst:e} > {said:e} cap {cap:e} out {out:e}");
        }
    }
    println!("most of a disc over its charge {} by {}", charged.0, charged.1);
    println!("cases {many} bad {bad}; nearest disc/said {nearest}; shared points {touched}; f64 only {} interval only {}", disagree[0], disagree[1]);
    for (k, v) in tally {
        println!("  {k}: {} of {} read", v[1], v[0]);
    }
    assert_eq!(bad, 0);
}

/// How often the loops go round `x`, by many chords of each arc.
fn goes_round(s: &Shape, x: P2) -> i32 {
    let mut all = 0.0f64;
    for e in s.iter().flatten() {
        let n = if matches!(e, E::L(..)) { 1 } else { 3000 };
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| at(e, f64::from(k) / f64::from(n)).0);
            let (u, v) = ([a[0] - x[0], a[1] - x[1]], [b[0] - x[0], b[1] - x[1]]);
            all += (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        }
    }
    (all / core::f64::consts::TAU).round() as i32
}

/// Inside or outside, down the tree, at points level with corners, on the
/// lines of sides, by tangent arcs and near the edge.
#[test]
fn review_holds() {
    let var = |n: &str, d: f64| std::env::var(n).ok().and_then(|x| x.parse().ok()).unwrap_or(d);
    let (seed, many) = (var("RV_SEED", 1.0) as u64, var("RV_N", 3000.0) as usize);
    let (mut asked, mut none, mut bad) = (0usize, [0usize; 2], 0usize);
    for case in 0..many {
        let mut rng = R(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(seed * 1_000_003 + case as u64 + 1) | 1);
        for _ in 0..5 {
            rng.n();
        }
        let cap = [0.03, 1e-3, 1e-6][rng.k(3)];
        let shape: Shape = if rng.k(4) == 0 {
            tiny(&mut rng, cap).2
        } else {
            let (_, mut c, sharp) = base(&mut rng, cap);
            if sharp && rng.k(2) == 0 && c.iter().all(|x| x.1 == 0.0) {
                let p: Vec<P2> = c.iter().map(|x| x.0).collect();
                c = round(&p, [cap, 0.05, 0.15][rng.k(3)], &mut rng, 1.0);
            }
            if rng.k(3) == 0 {
                c = moved(&c, [0.0; 2], rng.r(0.0, 6.0), 1.0);
            }
            if rng.k(2) == 0 { vec![edges(&c)] } else { vec![edges(&rect(-1.5, 1.5, -1.5, 1.5)), edges(&rev(&c))] }
        };
        let region = drawn::<f64>(&shape);
        let wide = drawn::<Interval>(&shape);
        let work = Work(Cell::new(usize::MAX));
        let es: Vec<&E> = shape.iter().flatten().collect();
        // Every node's extent too.
        for _ in 0..60 {
            let e = es[rng.k(es.len())];
            let (p, n) = at(e, [0.0, 1.0, 0.25, 0.5, 0.75, rng.u()][rng.k(6)]);
            let d = [1e-9, 1e-5, 1e-3, 0.1, 1.0][rng.k(5)] * if rng.k(2) == 0 { 1.0 } else { -1.0 };
            let x = match rng.k(6) {
                0 => [p[0] + d, p[1]],
                1 => [p[0], p[1] + d],
                2 => [p[0] + d * n[0], p[1] + d * n[1]],
                3 => [p[0] + d * n[1], p[1] - d * n[0]],
                4 => {
                    let node = &region.nodes[rng.k(region.nodes.len())].extent;
                    let pick = |r: (f64, f64), k: usize| if k == 0 { r.0 } else { r.1 };
                    [pick(node[0], rng.k(2)) + d * (rng.k(2) as f64), pick(node[1], rng.k(2)) + d * (rng.k(2) as f64)]
                }
                _ => {
                    let q = at(es[rng.k(es.len())], 0.0).0;
                    [p[0], q[1]]
                }
            };
            if dist(&shape, x) < 1e-11 {
                continue;
            }
            asked += 1;
            // The parity of a place next to it, since a chord can go through it;
            // where an outline goes over itself, how often it goes round.
            let near = [[3e-12, 1.1e-12], [-2.3e-12, 1.7e-12], [1.3e-12, -2.9e-12]];
            let odd = near.map(|d| inside(&shape, [x[0] + d[0], x[1] + d[1]]));
            let truly = odd.iter().filter(|x| **x).count() > 1;
            let i = Interval::from_f64;
            let said = [
                region.holds(Point2::new(x[0], x[1]), &work),
                wide.holds(Point2::new(i(x[0]), i(x[1])), &work),
            ];
            for (k, said) in said.into_iter().enumerate() {
                match said {
                    None => none[k] += 1,
                    Some(said) if said != truly && !(said && dist(&shape, x) > 1e-5 && goes_round(&shape, x) != 0) => {
                        bad += 1;
                        if k == 0 && var("RV_SHOW", 0.0) > 0.0 {
                            println!("{shape:?}");
                            for node in &region.nodes {
                                let place = [(x[0], x[0]), (x[1], x[1])];
                                let clear = clear_of(&node.extent, &place, 0.0);
                                let turn = match (clear, node.of) {
                                    (true, _) => node.ends.map(|[a, b]| angle(a - Point2::new(x[0], x[1]), b - Point2::new(x[0], x[1]))),
                                    (_, Err(k)) => region.edges[k].side.turn(Point2::new(x[0], x[1]), CHORDS),
                                    _ => None,
                                };
                                println!("  {node:?} clear {clear} turn {turn:?}");
                            }
                        }
                        println!("HOLDS case {case} lane {k} at {x:?}: {said}, off the edge by {:e}", dist(&shape, x));
                    }
                    _ => {}
                }
            }
        }
    }
    println!("holds: {asked} asked, not told {none:?}, bad {bad}");
    assert_eq!(bad, 0);
}

/// The weight of an arc held to the longest arcs that a disc of up to the cap
/// takes from the ring of a box, by a scan of where its middle is.
#[test]
fn review_weight() {
    let pi = core::f64::consts::PI;
    let mut worst = [(0.0f64, String::new()), (0.0, String::new())];
    for hollow in [false, true] {
        for i in 0..60 {
            let big = 0.2 + 0.05 * f64::from(i); // the arc's radius over the cap
            for out in [1e-3, 0.05, 0.1875, 0.49] {
                for deep in [out, 0.2, 0.5, 0.9, 0.99, 1.0, 1.0 + 0.5 * out, 1.0 + out] {
                    let at = Edge { side: Side::round(Point2::new(0.0, 0.0), (big, big), [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)]), hollow, whole: 0 };
                    let boxed = Boxed { at: 0, edge: at, deep, past: [out; 2] };
                    if deep > boxed.room(1.0) + out {
                        continue;
                    }
                    let (lo, hi) = if hollow { (big - out, big + deep) } else { (big - deep, big + out) };
                    let lo = lo.max(0.0);
                    let said = boxed.takes(out, 1.0);
                    for r in [1.0, 0.8, 0.5, 0.2] {
                        for k in 0..80 {
                            let c = 0.05 * f64::from(k); // the disc's middle, this far out
                            // Each radius of the ring by the angle it is in the disc.
                            let n = 400;
                            let area: f64 = (0..n)
                                .map(|j| {
                                    let h = (hi - lo) / f64::from(n);
                                    let s = lo + (f64::from(j) + 0.5) * h;
                                    let cos = (s * s + c * c - r * r) / (2.0 * s * c.max(1e-12));
                                    2.0 * cos.clamp(-1.0, 1.0).acos() * s * h
                                })
                                .sum();
                            let has = area / (pi * r) / said;
                            let slot = &mut worst[usize::from(hollow)];
                            if has > slot.0 {
                                *slot = (has, format!("R {big:.2} out {out} deep {deep} rho {r} at {c:.2} said {said:.3}"));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("weight: the most over the charge, convex {:?}, hollow {:?}", worst[0], worst[1]);
    assert!(worst[0].0 <= 1.0 + 1e-6 && worst[1].0 <= 1.0 + 1e-6);
}

/// What a box is, where its arc is short or its own sides turn far.
#[test]
fn review_box_shape() {
    let way = |g: f64| Vec2::new(g.cos(), g.sin());
    let o = Point2::new(0.0, 0.0);
    let edge = |g: f64, r: f64, hollow| Edge { side: Side::round(o, (r, r), [way(-g / 2.0), way(g / 2.0)]), hollow, whole: 0 };
    // A short arc's box: a point at the far side of its circle.
    for g in [0.05, 0.1, 0.2, 0.4] {
        let k = Boxed { at: 0, edge: edge(g, 1.2, false), deep: 0.2, past: [0.15; 2] };
        let x = Point2::new(-1.2, 0.0);
        println!("arc of {g}: holds the far side {}, in the box by its sides {}", k.holds(&Side::Straight([x, x]), (0.1, 0.0125)), in_box(&k, [-1.2, 0.0], 0.1, 0.0));
    }
    // A quarter turn, run on by more and more of its least radius.
    for past in [0.3, 0.45, 0.5, 0.55, 0.7] {
        let r = 1.0;
        let k = Boxed { at: 0, edge: edge(core::f64::consts::FRAC_PI_2, r, true), deep: 0.2, past: [past * 0.9; 2] };
        let low = k.sides(0.1).unwrap()[0];
        println!("run on by {past} of the least radius: the low side's middle is {:?}, its extent {:?}", low.middle(), low.extent());
    }
}

/// A disc inside a disc about the same middle, its pieces' middles on the
/// chords of the wider one's pieces: all of it is in both.
#[test]
fn review_on_chord() {
    use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_8};
    let mut rng = R(0x1234_5678_9ABC_DEF1);
    let cap = 1e-9;
    for halves in [false, true] {
        // A whole circle in four pieces, or two half ones in four each.
        let ratio = if halves { FRAC_PI_8.cos() } else { FRAC_1_SQRT_2 };
        let disc = |o: P2, r: f64| if halves { vec![edges(&[([o[0] - r, o[1]], core::f64::consts::PI), ([o[0] + r, o[1]], core::f64::consts::PI)])] } else { vec![edges(&[(o, r)])] };
        for about in [false, true] {
            let (mut wrong, mut asked, mut proven, mut wide) = (0, 0, 0, 0);
            let mut shown = 0;
            const N: usize = 20_000;
            for k in 0..N {
                let r = if k < 200 { (k + 1) as f64 * 0.01 } else { rng.r(0.1, 3.0) };
                let o = if about { [0.0; 2] } else { [(rng.r(-300.0, 300.0)).round() * 0.01, (rng.r(-300.0, 300.0)).round() * 0.01] };
                let (small, big) = (disc(o, r * ratio), disc(o, r));
                let (a, b) = (drawn::<f64>(&small), drawn::<f64>(&big));
                let work = Work(Cell::new(usize::MAX));
                for e in &a.edges {
                    asked += 1;
                    wrong += usize::from(b.holds(e.side.middle().unwrap(), &work) != Some(true));
                }
                let said = Pair::new(&a, &b, cap).and_then(|p| p.reach(cap / 160.0));
                if let Some(said) = said {
                    proven += 1;
                    if shown < 4 {
                        shown += 1;
                        println!("  a disc of {:?} in one of {r:?} about {o:?}: {said:e}", r * ratio);
                    }
                }
                let (i, j) = (drawn::<Interval>(&small), drawn::<Interval>(&big));
                if k < 2000 {
                    let c = Interval::from_f64;
                    wide += usize::from(Pair::new(&i, &j, c(cap)).and_then(|p| p.reach(c(cap / 160.0))).is_some());
                }
            }
            println!("in halves {halves}, about the origin {about}: middles read out of the disc {wrong} of {asked}; pairs said to be parted {proven} of {N}, on intervals {wide} of 2000");
        }
    }
}

/// A triangle inside a disc, the middle of each of its sides on the chord of
/// a piece of the disc's edge: sought until every middle is read as out.
#[test]
fn review_triangle() {
    let mut rng = R(0x1234_5678_9ABC_DEF1 ^ (std::env::var("RV_SEED").ok().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0) << 20));
    let cap = 1e-9;
    let work = Work(Cell::new(usize::MAX));
    let (mut tried, mut found, mut hist) = (0, 0, [0u32; 4]);
    let begun = std::time::Instant::now();
    while begun.elapsed().as_secs() < 80 && found < 5 {
        tried += 1;
        let (o, r) = ([rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)], rng.r(0.3, 1.0));
        let big = vec![edges(&[(o, r)])];
        let b = drawn::<f64>(&big);
        let out = |x: Point2<f64>| b.holds(x, &work) == Some(false);
        // The corner between the third piece and the last, and both chords from it.
        let ([q, p], [_, w]) = (b.edges[2].side.ends(), b.edges[3].side.ends());
        let on = |from: Point2<f64>, to: Point2<f64>, u: f64| Point2::new(from.x + u * (to.x - from.x), from.y + u * (to.y - from.y));
        let mut seek = |to: Point2<f64>, lo: f64, hi: f64, rng: &mut R| (0..3000).map(|_| on(p, to, rng.r(lo, hi))).find(|x| out(*x));
        // Corners at (u0, -h), (-g, h), (g, h), along the one and the other.
        for _ in 0..40 {
            let (h, g) = (rng.r(0.1, 0.2), rng.r(0.04, 0.08));
            let near = |c: f64| (c - 0.01, c + 0.01);
            let u0 = rng.r(h + 0.05, 0.4);
            let (c1, c2) = (near((u0 - g) / 2.0), near((u0 + g) / 2.0));
            let (Some(m1), Some(m2), Some(m3)) = (seek(q, c1.0, c1.1, &mut rng), seek(q, c2.0, c2.1, &mut rng), seek(w, h - 0.005, h + 0.005, &mut rng)) else { continue };
            let c = [m1 + (m2 - m3), m1 + (m3 - m2), m3 + (m2 - m1)];
            let c = c.map(|x| [x.x, x.y]);
            let small = vec![edges(&poly(&c))];
            let a = drawn::<f64>(&small);
            let read = a.edges.iter().filter(|e| out(e.side.middle().unwrap())).count();
            hist[read] += 1;
            if read < 3 {
                continue;
            }
            found += 1;
            let all_in = c.iter().all(|x| inside(&big, *x));
            println!("a triangle {c:?} in the disc of {r} about {o:?}, all of it in {all_in}, its least height {:.3}", dist(&small, [(c[0][0] + c[1][0] + c[2][0]) / 3.0, (c[0][1] + c[1][1] + c[2][1]) / 3.0]) * 3.0);
            println!("  the triangle first {:?}, the disc first {:?}", Pair::new(&a, &b, cap).map(|p| p.reach(cap / 160.0)), Pair::new(&b, &a, cap).map(|p| p.reach(cap / 160.0)));
            break;
        }
    }
    println!("{tried} discs tried, {found} found, triangles by how many middles are misread {hist:?}");
    assert_eq!(found, 0);
}

/// How often a place on a chord is misread, by where along it.
#[test]
fn review_chord_rate() {
    let mut rng = R(0x1234_5678_9ABC_DEF1);
    let work = Work(Cell::new(usize::MAX));
    for about in [0.0, 0.01, 1.0, 3.0] {
        let mut row = [[0u32; 2]; 8];
        let mut shown = 0;
        for _ in 0..4_000_000 {
            let (o, r) = ([rng.r(-about, about), rng.r(-about, about)], rng.r(0.1, 3.0));
            let b = drawn::<f64>(&vec![edges(&[(o, r)])]);
            let k = rng.k(4);
            let [p, q] = b.edges[k].side.ends();
            let slot = rng.k(8);
            let t = if slot == 0 { 0.5 } else { rng.r(0.05, 0.95) };
            for _ in 0..1 {
                let mut x = Point2::new(p.x + t * (q.x - p.x), p.y + t * (q.y - p.y));
                if slot > 4 {
                    x.y = x.y.next_up();
                }
                row[slot][0] += 1;
                let said = b.holds(x, &work);
                if said != Some(true) {
                    row[slot][1] += 1;
                    if shown < 3 {
                        shown += 1;
                        let (within, chord) = (left(q - p).dot(x - p), angle(p - x, q - x));
                        println!("  about {o:?} of {r:?} at {x:?}, t {t}: {said:?}, within {within:e} chord {chord}");
                    }
                }
            }
        }
        println!("centres to {about}: at the middle {:?}, along it {:?}, next to it {:?}", row[0], &row[1..5], &row[5..]);
    }
}

#[test]
fn review_chord_where() {
    let mut rng = R(0x1234_5678_9ABC_DEF1);
    let work = Work(Cell::new(usize::MAX));
    let mut by = [[[0u32; 2]; 10]; 4];
    for _ in 0..8_000_000 {
        let (o, r) = ([rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)], rng.r(0.3, 1.0));
        let b = drawn::<f64>(&vec![edges(&[(o, r)])]);
        let k = rng.k(4);
        let [p, q] = b.edges[k].side.ends();
        let t = rng.u();
        let x = Point2::new(p.x + t * (q.x - p.x), p.y + t * (q.y - p.y));
        let at = &mut by[k][(t * 10.0) as usize];
        at[0] += 1;
        at[1] += u32::from(b.holds(x, &work) != Some(true));
    }
    for (k, row) in by.iter().enumerate() {
        println!("piece {k}: a thousandth {:?}", row.map(|[n, m]| m * 1000 / n));
    }
}

/// The same of numbers with two places: a disc and the places of the grid
/// that are on the chords of its four pieces, and triangles with corners on
/// the grid that have the middle of every side there.
#[test]
fn review_grid() {
    let mut rng = R(0x1234_5678_9ABC_DEF1);
    let work = Work(Cell::new(usize::MAX));
    let (mut on, mut misread, mut found, mut discs) = (0u64, 0u64, 0, 0);
    let begun = std::time::Instant::now();
    while begun.elapsed().as_secs() < 30 {
        discs += 1;
        let (i, j, n) = (rng.k(400) as i64 - 200, rng.k(400) as i64 - 200, 10 + rng.k(190) as i64);
        let g = |k: i64| k as f64 / 200.0; // halves of a hundredth
        let (o, r) = ([g(2 * i), g(2 * j)], g(2 * n));
        let b = drawn::<f64>(&vec![edges(&[(o, r)])]);
        let mut bad: Vec<(i64, i64)> = vec![];
        for u in -2 * n..=2 * n {
            for v in [2 * n - u.abs(), u.abs() - 2 * n] {
                if u == 0 || v == 0 {
                    continue; // on the circle
                }
                let x = Point2::new(g(2 * i + u), g(2 * j + v));
                on += 1;
                if b.holds(x, &work) != Some(true) {
                    misread += 1;
                    bad.push((2 * i + u, 2 * j + v));
                }
            }
        }
        for (a, p) in bad.iter().enumerate() {
            for (c, q) in bad.iter().enumerate().skip(a + 1) {
                for s in bad.iter().skip(c + 1) {
                    let c = [(p.0 + q.0 - s.0, p.1 + q.1 - s.1), (p.0 + s.0 - q.0, p.1 + s.1 - q.1), (q.0 + s.0 - p.0, q.1 + s.1 - p.1)];
                    let ok = c.iter().all(|x| x.0 % 2 == 0 && x.1 % 2 == 0 && (x.0 - 2 * i).pow(2) + (x.1 - 2 * j).pow(2) < 4 * n * n);
                    let area = (c[1].0 - c[0].0) * (c[2].1 - c[0].1) - (c[1].1 - c[0].1) * (c[2].0 - c[0].0);
                    if !ok || area == 0 {
                        continue;
                    }
                    let c = if area > 0 { c } else { [c[0], c[2], c[1]] };
                    let c = c.map(|x| [g(x.0), g(x.1)]);
                    let a = drawn::<f64>(&vec![edges(&poly(&c))]);
                    let said = Pair::new(&a, &b, 1e-9).and_then(|p| p.reach(1e-9 / 160.0));
                    if said.is_some() {
                        found += 1;
                        if found < 8 {
                            println!("a triangle {c:?} in the disc of {r} about {o:?}: {said:?}");
                        }
                    }
                }
            }
        }
    }
    println!("{discs} discs, {misread} of {on} places on the chords read as out, {found} triangles");
    assert_eq!((misread, found), (0, 0));
}

/// Arcs of small turn and a wide radius, whose centre is far off, as the top
/// of a plate: places near the arc's ends, on its chord, on the chord's line
/// past them, and just off the arc.
#[test]
fn review_wide_arcs() {
    let mut rng = R(0x1234_5678_9ABC_DEF1);
    let work = Work(Cell::new(usize::MAX));
    for radius in [0.8, 1e2, 1e3, 1e4, 1e5, 1e6] {
        let mut tally = [[0u64; 3]; 4];
        let mut shown = 0;
        let mut worst = 0.0f64;
        for _ in 0..200_000 {
            let w = rng.r(0.05, 1.5);
            let turn = 2.0 * (w / (2.0 * radius)).asin() * if rng.k(2) == 0 { 1.0 } else { -1.0 };
            let o = [rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)];
            let g = [0.0, rng.r(0.0, 6.28)][rng.k(2)];
            let c = [([0.0, 0.0], 0.0), ([w, 0.0], 0.0), ([w, 1.0], turn), ([0.0, 1.0], 0.0)];
            let c = moved(&c, o, g, 1.0);
            let region = drawn::<f64>(&vec![edges(&c)]);
            let arc = region.edges[2 + rng.k(4)].side.ends();
            let node = region.nodes[rng.k(region.nodes.len())].ends.unwrap_or(arc);
            let [a, b] = [node, arc][rng.k(2)];
            let t = [rng.r(0.0, 1.0), 0.5, 1.0 + rng.r(0.0, 1e-3), rng.r(-1e-3, 0.0), 0.0, 1.0, rng.r(-0.5, 1.5)][rng.k(7)];
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let l = dx.hypot(dy).max(1e-30);
            let far = [0.0, 1e-15, 1e-13, 1e-11, 1e-9, 1e-7, 1e-4][rng.k(7)] * if rng.k(2) == 0 { 1.0 } else { -1.0 };
            let x = [a.x + t * dx - far * dy / l, a.y + t * dy + far * dx / l];
            // In the plate's own frame.
            let (s, k) = (-g).sin_cos();
            let v = [x[0] - o[0], x[1] - o[1]];
            let p = [v[0] * k - v[1] * s, v[0] * s + v[1] * k];
            let (h, q) = (w / 2.0, p[0] - w / 2.0);
            let root = |u: f64| ((radius - u) * (radius + u)).max(0.0).sqrt();
            // The arc over its chord, without the centre.
            let top = 1.0 + turn.signum() * (h - q) * (h + q) / (root(q) + root(h));
            let truly = q.abs() < h && p[1] > 0.0 && p[1] < top;
            let near = p[0].abs().min((p[0] - w).abs()).min(p[1].abs()).min((p[1] - top).abs());
            let slot = match near {
                n if n < 1e-13 => continue,
                n if n < 1e-9 => 0,
                n if n < 1e-6 => 1,
                n if n < 1e-3 => 2,
                _ => 3,
            };
            tally[slot][0] += 1;
            match region.holds(Point2::new(x[0], x[1]), &work) {
                None => tally[slot][1] += 1,
                Some(said) if said != truly => {
                    tally[slot][2] += 1;
                    worst = worst.max(near);
                    if near > 1e-9 && shown < 3 {
                        shown += 1;
                        println!("  radius {radius:e} w {w} at t {t} far {far:e}: {said}, off the edge by {near:e}");
                    }
                }
                _ => {}
            }
        }
        println!("radius {radius:e}: [asked, not told, wrong] from 1e-13, 1e-9, 1e-6, 1e-3 off the edge {tally:?}; gap at most; the farthest wrong {worst:e}");
    }
}

/// One plate over another along an arc of a wide radius, by so much that a
/// disc of more than the cap is in both: whether they are said to be parted.
#[test]
fn review_wide_overlap() {
    let mut rng = R(0x1234_5678_9ABC_DEF1);
    for cap in [1e-9, 1.37e-12] {
        for radius in [1.0, 1e2, 1e3, 1e4, 1e5, 1e6] {
            let mut row = String::new();
            for over in [0.0, 0.2, 2.4, 3.0, 6.0] {
                let mut said = [0u32; 2];
                for _ in 0..100 {
                    let w = rng.r(0.3, 1.5);
                    let turn = 2.0 * (w / (2.0 * radius)).asin();
                    let (o, g) = ([rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)], [0.0, rng.r(0.0, 6.28)][rng.k(2)]);
                    let low = [([0.0, -1.0], 0.0), ([w, -1.0], 0.0), ([w, 0.0], turn), ([0.0, 0.0], 0.0)];
                    let d = -over * cap;
                    let high = [([0.0, d], -turn), ([w, d], 0.0), ([w, 1.5], 0.0), ([0.0, 1.5], 0.0)];
                    let [low, high] = [low, high].map(|c| drawn::<f64>(&vec![edges(&moved(&c, o, g, 1.0))]));
                    for (k, (a, b)) in [(&low, &high), (&high, &low)].into_iter().enumerate() {
                        said[k] += u32::from(Pair::new(a, b, cap).and_then(|p| p.reach(cap / 64.0)).is_some());
                    }
                }
                row += &format!("; over by {over}: {said:?}");
            }
            println!("cap {cap:e} radius {radius:e}, said to be parted of 100{row}");
        }
    }
}
