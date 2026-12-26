//! The sketches, each a function of its dimensions, with the solution the
//! author means written in closed form beside the constraints.
use crate::cons::{C, C::*, P};

#[derive(Clone)]
pub struct Sketch {
    pub name: String,
    /// the meant solution, in closed form
    pub x: Vec<f64>,
    pub cs: Vec<C>,
}
#[derive(Default)]
struct B {
    x: Vec<f64>,
    cs: Vec<C>,
}
impl B {
    fn p(&mut self, x: f64, y: f64) -> P {
        self.x.extend([x, y]);
        self.x.len() - 2
    }
    fn s(&mut self, v: f64) -> usize {
        self.x.push(v);
        self.x.len() - 1
    }
    fn add(&mut self, cs: impl IntoIterator<Item = C>) {
        self.cs.extend(cs);
    }
    fn done(self, name: &str) -> Sketch {
        Sketch {
            name: name.into(),
            x: self.x,
            cs: self.cs,
        }
    }
}

/// Width, height, corner radius. Points 0..8 are the edge ends, anticlockwise from
/// the bottom edge's left end; 8..12 are the corner centres.
fn rrect(b: &mut B, w: f64, h: f64, r: f64) -> Vec<P> {
    let q: Vec<P> = [
        (r, 0.0),
        (w - r, 0.0),
        (w, r),
        (w, h - r),
        (w - r, h),
        (r, h),
        (0.0, h - r),
        (0.0, r),
        (w - r, r),
        (w - r, h - r),
        (r, h - r),
        (r, r),
    ]
    .iter()
    .map(|&(x, y)| b.p(x, y))
    .collect();
    b.add([Fix(q[7], 0.0), Fix(q[0] + 1, 0.0)]);
    b.add([
        Hor(q[0], q[1]),
        Ver(q[2], q[3]),
        Hor(q[4], q[5]),
        Ver(q[6], q[7]),
    ]);
    b.add([PLD(q[2], q[7], q[6], -w), PLD(q[4], q[0], q[1], h)]);
    for (c, s, e) in [(8, 1, 2), (9, 3, 4), (10, 5, 6), (11, 7, 0)] {
        let edge = |i: usize| (q[i & !1], q[i | 1]);
        let ((a0, a1), (b0, b1)) = (edge(s), edge(e));
        b.add([Perp(q[c], q[s], a0, a1), Perp(q[c], q[e], b0, b1)]);
        if c == 8 {
            b.add([ArcR(q[c], q[s], q[e], r)]);
        } else {
            b.add([Arc(q[c], q[s], q[e]), EqLen(q[8], q[1], q[c], q[s])]);
        }
    }
    q
}

/// The kinds, with their dimensions as this returns them by default.
pub const KINDS: [(&str, &[f64], usize); 7] = [
    // name, dimensions, which one is changed
    ("rrect", &[100.0, 60.0, 10.0], 0),
    ("slot", &[60.0, 12.0], 0),
    ("bracket", &[80.0, 60.0, 15.0, 8.0], 0),
    ("chain", &[40.0, 12.0, 1.0, 30.0], 2),
    ("triangle", &[50.0, 40.0, 35.0], 2),
    ("incircle", &[50.0, 40.0, 35.0], 2),
    ("plate", &[160.0, 120.0, 10.0, 25.0], 3),
];
/// Four sketches chosen against path following: the dimensions for which each has a
/// solution do not form a convex set, so a straight move can leave it and come back.
pub const HARD: [(&str, &[f64]); 4] = [
    // two links from a fixed point to a tip dimensioned by its x and y
    ("arm", &[50.0, 30.0, 55.0, 20.0]),
    // a triangle by an angle, a side on it, and the side opposite
    ("ssa", &[0.7, 50.0, 42.0]),
    // a quadrilateral by four sides and one angle
    ("quad", &[60.0, 40.0, 50.0, 35.0, 1.4]),
    // two level runs joined by a riser with a tangent arc at each end: run, rise, radius
    ("jog", &[60.0, 40.0, 8.0]),
];
pub fn default(kind: &str) -> Vec<f64> {
    if let Some(k) = HARD.iter().find(|k| k.0 == kind) {
        return k.1.to_vec();
    }
    KINDS.iter().find(|k| k.0 == kind).unwrap().1.to_vec()
}
pub fn build(kind: &str, d: &[f64]) -> Sketch {
    let mut b = B::default();
    match kind {
        "rrect" => {
            rrect(&mut b, d[0], d[1], d[2]);
        }
        "slot" => {
            let (l, r) = (d[0], d[1]);
            let c1 = b.p(0.0, 0.0);
            let c2 = b.p(l, 0.0);
            let (tl, tr, bl, br) = (b.p(0.0, r), b.p(l, r), b.p(0.0, -r), b.p(l, -r));
            b.add([Fix(c1, 0.0), Fix(c1 + 1, 0.0), Hor(c1, c2), Dist(c1, c2, l)]);
            b.add([ArcR(c1, tl, bl, r), Arc(c2, br, tr), EqLen(c1, tl, c2, tr)]);
            b.add([
                Perp(c1, tl, tl, tr),
                Perp(c2, tr, tl, tr),
                Perp(c1, bl, bl, br),
                Perp(c2, br, bl, br),
            ]);
        }
        "bracket" => {
            let (w, h, t, r) = (d[0], d[1], d[2], d[3]);
            let q: Vec<P> = [
                (0.0, 0.0),
                (w, 0.0),
                (w, t),
                (t + r, t),
                (t, t + r),
                (t, h),
                (0.0, h),
                (t + r, t + r),
            ]
            .iter()
            .map(|&(x, y)| b.p(x, y))
            .collect();
            let (h1, h2) = (b.p(w - 15.0, t / 2.0), b.p(t / 2.0, h - 10.0));
            let (r1, r2) = (b.s(3.0), b.s(3.0));
            b.add([Fix(q[0], 0.0), Fix(q[0] + 1, 0.0)]);
            b.add([
                Hor(q[0], q[1]),
                Hor(q[2], q[3]),
                Hor(q[5], q[6]),
                Ver(q[1], q[2]),
                Ver(q[4], q[5]),
                Ver(q[6], q[0]),
            ]);
            b.add([
                Dist(q[0], q[1], w),
                Dist(q[0], q[6], h),
                Dist(q[1], q[2], t),
                Dist(q[5], q[6], t),
            ]);
            b.add([
                ArcR(q[7], q[4], q[3], r),
                Perp(q[7], q[3], q[2], q[3]),
                Perp(q[7], q[4], q[4], q[5]),
            ]);
            b.add([Fix(r1, 3.0), EqS(r1, r2)]);
            b.add([PLD(h1, q[1], q[2], 15.0), PLD(h1, q[0], q[1], t / 2.0)]);
            b.add([PLD(h2, q[5], q[6], 10.0), PLD(h2, q[6], q[0], t / 2.0)]);
        }
        // line, arc through angle a, line, arc back through a/2, line
        "chain" | "chain-tan" => {
            let (l, r, a, l2) = (d[0], d[1], d[2], d[3]);
            let (co, si) = (libm::cos(a), libm::sin(a));
            let p0 = b.p(0.0, 0.0);
            let p1 = b.p(l, 0.0);
            let p2 = b.p(l + r * si, r - r * co);
            let c1 = b.p(l, r);
            let q3 = (l + r * si + l2 * co, r - r * co + l2 * si);
            let p3 = b.p(q3.0, q3.1);
            let c2 = b.p(q3.0 + r * si, q3.1 - r * co);
            let (ch, sh) = (libm::cos(a / 2.0), libm::sin(a / 2.0));
            let q4 = (q3.0 + r * si - r * sh, q3.1 - r * co + r * ch);
            let p4 = b.p(q4.0, q4.1);
            let p5 = b.p(q4.0 + 0.5 * l * ch, q4.1 + 0.5 * l * sh);
            b.add([Fix(p0, 0.0), Fix(p0 + 1, 0.0), Hor(p0, p1), Dist(p0, p1, l)]);
            b.add([
                Ang(p0, p1, p2, p3, a),
                Dist(p2, p3, l2),
                Ang(p0, p1, p4, p5, a / 2.0),
                Dist(p4, p5, 0.5 * l),
            ]);
            if kind == "chain" {
                b.add([
                    ArcR(c1, p1, p2, r),
                    Perp(c1, p1, p0, p1),
                    Perp(c1, p2, p2, p3),
                ]);
                b.add([
                    ArcR(c2, p4, p3, r),
                    Perp(c2, p3, p2, p3),
                    Perp(c2, p4, p4, p5),
                ]);
            } else {
                // The same tangencies said as "line tangent to circle", the end on the circle.
                let (r1, r2) = (b.s(r), b.s(r));
                b.add([Fix(r1, r), Fix(r2, r)]);
                b.add([
                    DistV(c1, p1, r1),
                    DistV(c1, p2, r1),
                    TanL(p0, p1, c1, r1),
                    TanL(p2, p3, c1, r1),
                ]);
                b.add([
                    DistV(c2, p3, r2),
                    DistV(c2, p4, r2),
                    TanL(p3, p2, c2, r2),
                    TanL(p5, p4, c2, r2),
                ]);
            }
        }
        "triangle" | "incircle" => {
            let (c, a, s) = (d[0], d[1], d[2]);
            let x = (c * c + s * s - a * a) / (2.0 * c);
            let y = (s * s - x * x).max(0.0).sqrt();
            let (pa, pb, pc) = (b.p(0.0, 0.0), b.p(c, 0.0), b.p(x, y));
            b.add([Fix(pa, 0.0), Fix(pa + 1, 0.0), Hor(pa, pb)]);
            b.add([Dist(pa, pb, c), Dist(pb, pc, a), Dist(pa, pc, s)]);
            if kind == "incircle" {
                let r = c * y / (a + s + c);
                let i = b.p((a * 0.0 + s * c + c * x) / (a + s + c), r);
                let rv = b.s(r);
                b.add([
                    TanL(pa, pb, i, rv),
                    TanL(pb, pc, i, rv),
                    TanL(pc, pa, i, rv),
                ]);
            }
        }
        "arm" => {
            let (a, c, x, y) = (d[0], d[1], d[2], d[3]);
            let r2 = x * x + y * y;
            // the elbow is on the left of base → tip
            let u = (r2 + a * a - c * c) / (2.0 * r2);
            let v = (a * a / r2 - u * u).sqrt();
            let (o, e, t) = (b.p(0.0, 0.0), b.p(u * x - v * y, u * y + v * x), b.p(x, y));
            b.add([
                Fix(o, 0.0),
                Fix(o + 1, 0.0),
                Dist(o, e, a),
                Dist(e, t, c),
                HDist(o, t, x),
                VDist(o, t, y),
            ]);
        }
        "ssa" => {
            let (t, side, opp) = (d[0], d[1], d[2]);
            // the longer of the two bases
            let c = side * t.cos() + (opp * opp - (side * t.sin()).powi(2)).sqrt();
            let (o, q, p) = (
                b.p(0.0, 0.0),
                b.p(c, 0.0),
                b.p(side * t.cos(), side * t.sin()),
            );
            b.add([Fix(o, 0.0), Fix(o + 1, 0.0), Hor(o, q)]);
            b.add([Ang(o, q, o, p, t), Dist(o, p, side), Dist(p, q, opp)]);
        }
        "quad" => {
            let (l0, l1, l2, l3, t) = (d[0], d[1], d[2], d[3], d[4]);
            // the angle is at the origin, between sides l0 (level) and l3; the far corner is outside
            let q = (l3 * t.cos(), l3 * t.sin());
            let (ex, ey) = (q.0 - l0, q.1);
            let r2 = ex * ex + ey * ey;
            let u = (r2 + l1 * l1 - l2 * l2) / (2.0 * r2);
            let v = (l1 * l1 / r2 - u * u).sqrt();
            let (p0, p1) = (b.p(0.0, 0.0), b.p(l0, 0.0));
            let p2 = b.p(l0 + u * ex + v * ey, u * ey - v * ex);
            let p3 = b.p(q.0, q.1);
            b.add([
                Fix(p0, 0.0),
                Fix(p0 + 1, 0.0),
                Hor(p0, p1),
                Dist(p0, p1, l0),
                Dist(p1, p2, l1),
                Dist(p2, p3, l2),
            ]);
            b.add([Dist(p0, p3, l3), Ang(p0, p1, p0, p3, t)]);
        }
        "jog" => {
            let (l, j, r) = (d[0], d[1], d[2]);
            let g = j.signum();
            let (p0, p1) = (b.p(0.0, 0.0), b.p(l - r, 0.0));
            let (c1, p2) = (b.p(l - r, g * r), b.p(l, g * r));
            let (p3, c2) = (b.p(l, j - g * r), b.p(l + r, j - g * r));
            let (p4, p5) = (b.p(l + r, j), b.p(2.0 * l, j));
            b.add([
                Fix(p0, 0.0),
                Fix(p0 + 1, 0.0),
                Hor(p0, p1),
                Ver(p2, p3),
                Hor(p4, p5),
                HDist(p0, p2, l),
                HDist(p0, p5, 2.0 * l),
            ]);
            b.add([
                VDist(p0, p5, j),
                ArcR(c1, p1, p2, r),
                Perp(c1, p1, p0, p1),
                Perp(c1, p2, p2, p3),
            ]);
            b.add([
                ArcR(c2, p3, p4, r),
                Perp(c2, p3, p2, p3),
                Perp(c2, p4, p4, p5),
            ]);
        }
        // the rounded rectangle and a 5×5 grid of equal holes: 99 variables
        "plate" => {
            let q = rrect(&mut b, d[0], d[1], d[2]);
            let (mut hs, mut rs) = (Vec::new(), Vec::new());
            for j in 0..5 {
                for i in 0..5 {
                    hs.push(b.p(20.0 + d[3] * i as f64, 15.0 + 0.8 * d[3] * j as f64));
                    rs.push(b.s(4.0));
                }
            }
            b.add([
                PLD(hs[0], q[7], q[6], -20.0),
                PLD(hs[0], q[0], q[1], 15.0),
                Fix(rs[0], 4.0),
            ]);
            b.add((1..25).map(|k| EqS(rs[0], rs[k])));
            b.add([Dist(hs[0], hs[1], d[3]), Dist(hs[0], hs[5], 0.8 * d[3])]);
            for k in 1..5 {
                b.add([Hor(hs[0], hs[k]), Ver(hs[0], hs[5 * k])]);
                if k > 1 {
                    b.add([EqLen(hs[0], hs[1], hs[k - 1], hs[k])]);
                    b.add([EqLen(hs[0], hs[5], hs[5 * k - 5], hs[5 * k])]);
                }
                for j in 1..5 {
                    b.add([Hor(hs[5 * j], hs[5 * j + k]), Ver(hs[k], hs[5 * j + k])]);
                }
            }
        }
        _ => panic!("{kind}"),
    }
    b.done(kind)
}

/// The ill-posed variants of the four small sketches. `x` is the meant solution
/// where there is one, and otherwise that of the sketch it was made from.
pub fn variants() -> Vec<(&'static str, &'static str, Sketch)> {
    let mut out = Vec::new();
    let dist = |x: &[f64], a: P, b: P| (x[b] - x[a]).hypot(x[b + 1] - x[a + 1]);
    for kind in ["triangle", "slot", "rrect", "chain"] {
        let s = build(kind, &default(kind));
        // under: leave out one dimension
        let mut u = s.clone();
        let k = match kind {
            "triangle" => u.cs.iter().position(|c| matches!(c, Dist(2, 4, _))),
            "slot" => u.cs.iter().position(|c| matches!(c, Dist(..))),
            "rrect" => u.cs.iter().position(|c| matches!(c, PLD(..))),
            _ => u.cs.iter().position(|c| matches!(c, Ang(..))),
        };
        u.cs.remove(k.unwrap());
        out.push((kind, "under", u));
        // over: one more dimension, which agrees, or is 5% off
        for (v, f) in [("over-ok", 1.0), ("contra", 1.05)] {
            let mut o = s.clone();
            o.cs.push(match kind {
                "triangle" => Ang(0, 2, 0, 4, libm::atan2(s.x[5], s.x[4]) * f),
                "slot" => Dist(4, 6, 60.0 * f),
                "rrect" => HDist(22, 16, 80.0 * f),
                _ => Dist(0, 8, dist(&s.x, 0, 8) * f),
            });
            out.push((kind, v, o));
        }
    }
    // degenerate at the solution, or at the witness
    out.push((
        "triangle",
        "degen: c = a+b",
        build("triangle", &[75.0, 40.0, 35.0]),
    ));
    out.push(("slot", "degen: length 0", build("slot", &[0.0, 12.0])));
    out.push((
        "rrect",
        "degen: r = h/2",
        build("rrect", &[100.0, 60.0, 30.0]),
    ));
    out.push((
        "chain",
        "degen: angle 0",
        build("chain", &[40.0, 12.0, 0.0, 30.0]),
    ));
    out.push((
        "chain",
        "tangent as line-circle",
        build("chain-tan", &default("chain")),
    ));
    out
}
