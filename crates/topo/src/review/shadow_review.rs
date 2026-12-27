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

fn drawn<T: ScalarLanes>(s: &Shape) -> Outline<T> {
    let c = T::from_f64;
    let p = |x: P2| Point2::new(c(x[0]), c(x[1]));
    Outline::new(
        s.iter()
            .map(|l| {
                l.iter()
                    .map(|e| match *e {
                        E::L(a, b) => Drawn { pieces: vec![Side::Straight([p(a), p(b)])], hollow: false },
                        E::A(o, r, from, turn, ..) => {
                            let w = |k: u32| {
                                let g = from + turn * f64::from(k) / 5.0;
                                Vec2::new(c(g).cos(), c(g).sin())
                            };
                            Drawn {
                                pieces: (0..5)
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

/// `covered`, with the boxes it ends with.
fn boxes(a: &Outline<f64>, b: &Outline<f64>, cap: f64, out: f64) -> Option<(f64, Vec<Boxed<f64>>)> {
    let said = covered(a, b, (cap, out))?;
    let mut read = Reading { a, b: b.boxed(out), cap, out, clear: out * 0.125, left: usize::MAX };
    for at in &a.sides {
        read.box_in(&at.side, &b.all(), HALVINGS)?;
    }
    Some((said, read.b.sides))
}

/// Whether x is in the box, own reading; `slack` wider.
fn in_box(b: &Boxed<f64>, x: P2, out: f64, slack: f64) -> bool {
    match b.side {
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
            let (lo, hi) = if b.hollow { (radii.0 - out, radii.1 + b.deep) } else { (radii.0 - b.deep, radii.1 + out) };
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
    c.iter()
        .map(|&([x, y], t)| ([scale * (x * k - y * s) + by[0], scale * (x * s + y * k) + by[1]], t))
        .collect()
}

#[test]
fn review_fuzz() {
    let var = |n: &str, d: f64| std::env::var(n).ok().and_then(|x| x.parse().ok()).unwrap_or(d);
    let seed = var("RV_SEED", 1.0) as u64;
    let many = var("RV_N", 3000.0) as usize;
    let mut tally = std::collections::BTreeMap::<String, [usize; 2]>::new();
    let (mut bad, mut nearest, mut disagree, mut touched) = (0usize, 0.0f64, [0usize; 2], 0usize);
    for case in 0..many {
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
        if rng.k(2) == 0 {
            core::mem::swap(&mut a, &mut b);
        }
        let w = drawn::<f64>(&b).weight();
        let out = [cap * 3.0 / 16.0 / w, cap / 100.0 / w, cap / 1000.0 / w, cap * 0.1][rng.k(4)];
        let (oa, ob) = (drawn::<f64>(&a), drawn::<f64>(&b));
        let got = boxes(&oa, &ob, cap, out);
        let e = tally.entry(name.to_string()).or_default();
        e[0] += 1;
        if case % 8 == 0 {
            let i = Interval::from_f64;
            let wide = covered(&drawn::<Interval>(&a), &drawn(&b), (i(cap), i(out)));
            if wide.is_some() != got.is_some() {
                disagree[usize::from(wide.is_some())] += 1;
            }
        }
        let Some((said, all)) = got else { continue };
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
        // climb
        nearest = nearest.max(worst / said);
        if worst > said {
            bad += 1;
            println!("DISC case {case} {name} {worst:e} > {said:e} cap {cap:e} out {out:e}");
        }
    }
    println!("cases {many} bad {bad}; nearest disc/said {nearest}; shared points {touched}; f64 only {} interval only {}", disagree[0], disagree[1]);
    for (k, v) in tally {
        println!("  {k}: {} of {} read", v[1], v[0]);
    }
    assert_eq!(bad, 0);
}

/// How many pieces one reading takes, per side, at each width tried.
#[test]
fn review_cost() {
    let mut rng = R(77);
    let l = [[-0.6, -0.6], [0.6, -0.6], [0.6, 0.0], [0.0, 0.0], [0.0, 0.6], [-0.6, 0.6]];
    let cap = 1e-9;
    let gear = |n: usize| {
        let c: Vec<P2> = (0..n)
            .map(|k| {
                let g = core::f64::consts::TAU * (k as f64 + 0.13) / n as f64;
                let r = if k % 4 < 2 { 0.7 } else { 0.55 };
                [r * g.cos(), r * g.sin()]
            })
            .collect();
        poly(&c)
    };
    for (name, c) in [("L", poly(&l)), ("round L", round(&l, 0.1, &mut rng, 1.0)), ("gear 48", gear(48)), ("gear 200", gear(200))] {
        for d in [0.0, 0.05, 0.3, 0.9, 3.0] {
            let a = vec![edges(&moved(&c, [d * cap * 0.8, d * cap * 0.6], 0.0, 1.0))];
            let b = vec![edges(&rect(-1.5, 1.5, -1.5, 1.5)), edges(&rev(&c))];
            for (how, a, b) in [("boss", &a, &b), ("plate", &b, &a)] {
                let (a, b) = (drawn::<f64>(a), drawn::<f64>(b));
                let enough = cap / (16.0 * 10.0);
                let least = enough / (b.weight() * 4.0);
                for out in [least, 16.0 * least, 256.0 * least, cap * 3.0 / 16.0 / b.weight()] {
                    let t = std::time::Instant::now();
                    let all = READ * (a.sides.len() + b.sides.len());
                    let mut read = Reading { a: &a, b: b.boxed(out), cap, out, clear: out * 0.125, left: all };
                    let mut go = || {
                        if !(a.closes(read.clear) && b.closes(read.clear)) {
                            return Err("does not close");
                        }
                        for at in &a.sides {
                            read.box_in(&at.side, &b.all(), HALVINGS).ok_or("box_in")?;
                        }
                        for k in b.all() {
                            for side in read.b.sides[k].sides(out).ok_or("sides")? {
                                read.keep_out((k, &side), (&a.all(), &b.all()), HALVINGS).ok_or("keep_out")?;
                            }
                        }
                        Ok(read.reach() / cap)
                    };
                    let got = go();
                    let n = a.sides.len() + b.sides.len();
                    println!("{name} off {d} by the {how}, out {:.1e} eps: {got:?}, {:.0} pieces a side of {n}, reach so far {:.2} eps, {:.3} s", out / cap, (all - read.left) as f64 / n as f64, read.reach() / cap, t.elapsed().as_secs_f64());
                }
            }
        }
    }
}

/// How often the shapes of the PR's own rows that have arcs are read when they
/// are moved by as much as those rows move them, and how far off they are read.
#[test]
fn review_arcs_off() {
    let mut rng = R(1234);
    let q = core::f64::consts::FRAC_PI_2;
    let l = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.0, 1.0], [1.0, 2.0], [0.0, 2.0]];
    let ring = |n: usize, r: f64, t: f64| -> Vec<(P2, f64)> {
        (0..n).map(|k| { let g = core::f64::consts::TAU * k as f64 / n as f64; ([r * g.cos(), r * g.sin()], t) }).collect()
    };
    let bays = vec![([-0.6, -1.0], 0.0), ([0.6, -1.0], -q), ([1.0, -0.6], 0.0), ([1.0, 0.6], -q), ([0.6, 1.0], 0.0), ([-0.6, 1.0], -q), ([-1.0, 0.6], 0.0), ([-1.0, -0.6], -q)];
    let (cap, out) = (0.1, 1e-4);
    for (name, c) in [("an L", poly(&l)), ("a rounded L", round(&l, 0.3, &mut rng, 1.0)), ("bays", bays), ("a star", ring(4, 1.5, -1.0)), ("a clover", ring(4, 1.0, 2.5))] {
        let mut row = String::new();
        for (lo, hi) in [(0.01, 0.09), (1e-3, 1e-3), (1e-4, 1e-4), (3e-5, 3e-5)] {
            let mut read = 0;
            for _ in 0..50 {
                let (d, g) = (rng.r(lo, hi), rng.r(0.0, 6.28));
                let a = vec![edges(&moved(&c, [d * g.cos(), d * g.sin()], 0.0, 1.0))];
                let b = vec![edges(&rect(-4.0, 4.0, -4.0, 4.0)), edges(&rev(&c))];
                read += usize::from(covered(&drawn::<f64>(&a), &drawn(&b), (cap, out)).is_some());
                read += usize::from(covered(&drawn::<f64>(&b), &drawn(&a), (cap, out)).is_some());
            }
            row += &format!("; off by {lo} to {hi}: {read} of 100");
        }
        println!("{name}{row}");
    }
}
