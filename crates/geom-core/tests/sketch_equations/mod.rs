//! The relations of a sketch as equations, and sketches made of them, each
//! with the solution that is meant worked out in closed form beside it.
//! Every dimension is a value of its own.

use geom_core::homotopy::{Expr, Scope, Structure, System, Witness};

/// A point is the index of its `x`, its `y` being the next.
type P = usize;

/// A relation, over points and lengths of the sketch.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Relation {
    Fixed(usize, f64),
    Same(usize, usize),
    Distance(P, P, f64),
    /// Both ends as far from the centre.
    Arc(P, P, P),
    /// Two equations: both ends at the radius.
    Radius(P, P, P, f64),
    EqualLength(P, P, P, P),
    Perpendicular(P, P, P, P),
    /// From the first line round to the second.
    Angle(P, P, P, P, f64),
    /// The point's distance from the line, positive on its left.
    FromLine(P, P, P, f64),
    /// The line is tangent to the circle on its left, by centre and radius.
    Tangent(P, P, P, usize),
}
use Relation::{
    Angle, Arc, Distance, EqualLength, Fixed, FromLine, Perpendicular, Radius, Same, Tangent,
};

impl Relation {
    fn value(self) -> Option<f64> {
        match self {
            Fixed(_, v)
            | Distance(_, _, v)
            | Radius(_, _, _, v)
            | Angle(_, _, _, _, v)
            | FromLine(_, _, _, v) => Some(v),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Sketch {
    /// The solution that is meant.
    pub(crate) x: Vec<f64>,
    pub(crate) relations: Vec<Relation>,
}

type Vector<'g> = (Expr<'g>, Expr<'g>);

fn length(v: Vector<'_>) -> Expr<'_> {
    (v.0.square() + v.1.square()).sqrt()
}
fn cross<'g>(u: Vector<'g>, v: Vector<'g>) -> Expr<'g> {
    u.0 * v.1 - u.1 * v.0
}
fn dot<'g>(u: Vector<'g>, v: Vector<'g>) -> Expr<'g> {
    u.0 * v.0 + u.1 * v.1
}

fn equations<'g>(relation: Relation, v: Option<Expr<'g>>, s: &Scope<'g>) -> Vec<Expr<'g>> {
    let x = s.unknowns();
    let zero = s.constant(0.0);
    let v = v.unwrap_or(zero);
    let d = |a: P, b: P| (x[b] - x[a], x[b + 1] - x[a + 1]);
    let mean = |u, v| (length(u) + length(v)) * s.constant(0.5);
    match relation {
        Fixed(a, _) => vec![x[a] - v],
        Same(a, b) => vec![x[a] - x[b]],
        Distance(a, b, _) => vec![length(d(a, b)) - v],
        Arc(c, s, e) => vec![length(d(c, s)) - length(d(c, e))],
        Radius(c, s, e, _) => vec![length(d(c, s)) - v, length(d(c, e)) - v],
        EqualLength(a, b, c, e) => vec![length(d(a, b)) - length(d(c, e))],
        Perpendicular(a, b, c, e) => {
            let (u, w) = (d(a, b), d(c, e));
            vec![dot(u, w) / mean(u, w)]
        }
        Angle(a, b, c, e, _) => {
            // The second line, turned back by the angle.
            let (u, w) = (d(a, b), d(c, e));
            let back = (v.cos() * w.0 + v.sin() * w.1, v.cos() * w.1 - v.sin() * w.0);
            vec![cross(u, back) / mean(u, w)]
        }
        FromLine(q, a, b, _) => vec![cross(d(a, b), d(a, q)) / length(d(a, b)) - v],
        Tangent(a, b, c, r) => vec![cross(d(a, b), d(a, c)) / length(d(a, b)) - x[r]],
    }
}

impl Sketch {
    fn point(&mut self, x: f64, y: f64) -> P {
        self.x.extend([x, y]);
        self.x.len() - 2
    }
    fn number(&mut self, v: f64) -> usize {
        self.x.push(v);
        self.x.len() - 1
    }
    fn say(&mut self, relations: impl IntoIterator<Item = Relation>) {
        self.relations.extend(relations);
    }

    pub(crate) fn values(&self) -> Vec<f64> {
        self.relations.iter().filter_map(|r| r.value()).collect()
    }

    pub(crate) fn system(&self) -> Result<System, Structure> {
        System::new(self.x.len(), self.values().len(), |s| {
            let mut values = s.values().iter().copied();
            self.relations
                .iter()
                .flat_map(|r| equations(*r, r.value().and_then(|_| values.next()), s))
                .collect()
        })
    }

    /// The largest coordinate.
    pub(crate) fn extent(&self) -> f64 {
        self.x.iter().fold(0.0, |m, x| m.max(x.abs()))
    }
}

/// `sketch` as the witness, at its own values.
pub(crate) fn witness<'a>(sketch: &'a Sketch, values: &'a [f64]) -> Witness<'a> {
    Witness {
        unknowns: &sketch.x,
        values,
    }
}

const fn horizontal(a: P, b: P) -> Relation {
    Same(a + 1, b + 1)
}
const fn vertical(a: P, b: P) -> Relation {
    Same(a, b)
}

/// Points 0 to 7 are the edges' ends, anticlockwise from the bottom edge's
/// left one, and 8 to 11 the corners' centres.
fn rounded(b: &mut Sketch, [w, h, r]: [f64; 3]) -> Vec<P> {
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
    .into_iter()
    .map(|(x, y)| b.point(x, y))
    .collect();
    b.say([Fixed(q[7], 0.0), Fixed(q[0] + 1, 0.0)]);
    b.say([
        horizontal(q[0], q[1]),
        vertical(q[2], q[3]),
        horizontal(q[4], q[5]),
        vertical(q[6], q[7]),
        FromLine(q[2], q[7], q[6], -w),
        FromLine(q[4], q[0], q[1], h),
    ]);
    for (c, s, e) in [(8, 1, 2), (9, 3, 4), (10, 5, 6), (11, 7, 0)] {
        let edge = |i: usize| (q[i & !1], q[i | 1]);
        let ((a0, a1), (b0, b1)) = (edge(s), edge(e));
        b.say([
            Perpendicular(q[c], q[s], a0, a1),
            Perpendicular(q[c], q[e], b0, b1),
        ]);
        if c == 8 {
            b.say([Radius(q[c], q[s], q[e], r)]);
        } else {
            b.say([Arc(q[c], q[s], q[e]), EqualLength(q[8], q[1], q[c], q[s])]);
        }
    }
    q
}

/// A rectangle with its corners rounded: width, height, radius.
pub(crate) fn rounded_rectangle(d: [f64; 3]) -> Sketch {
    let mut b = Sketch::default();
    rounded(&mut b, d);
    b
}

/// A slot: the distance between its centres, and its radius.
pub(crate) fn slot([l, r]: [f64; 2]) -> Sketch {
    let mut b = Sketch::default();
    let (c1, c2) = (b.point(0.0, 0.0), b.point(l, 0.0));
    let (tl, tr) = (b.point(0.0, r), b.point(l, r));
    let (bl, br) = (b.point(0.0, -r), b.point(l, -r));
    b.say([
        Fixed(c1, 0.0),
        Fixed(c1 + 1, 0.0),
        horizontal(c1, c2),
        Distance(c1, c2, l),
        Radius(c1, tl, bl, r),
        Arc(c2, br, tr),
        EqualLength(c1, tl, c2, tr),
        Perpendicular(c1, tl, tl, tr),
        Perpendicular(c2, tr, tl, tr),
        Perpendicular(c1, bl, bl, br),
        Perpendicular(c2, br, bl, br),
    ]);
    b
}

/// An L with a fillet inside it and a hole in each leg: width, height,
/// thickness, fillet.
pub(crate) fn bracket([w, h, t, r]: [f64; 4]) -> Sketch {
    let mut b = Sketch::default();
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
    .into_iter()
    .map(|(x, y)| b.point(x, y))
    .collect();
    let (h1, h2) = (b.point(w - 15.0, t / 2.0), b.point(t / 2.0, h - 10.0));
    let (r1, r2) = (b.number(3.0), b.number(3.0));
    b.say([
        Fixed(q[0], 0.0),
        Fixed(q[0] + 1, 0.0),
        horizontal(q[0], q[1]),
        horizontal(q[2], q[3]),
        horizontal(q[5], q[6]),
        vertical(q[1], q[2]),
        vertical(q[4], q[5]),
        vertical(q[6], q[0]),
        Distance(q[0], q[1], w),
        Distance(q[0], q[6], h),
        Distance(q[1], q[2], t),
        Distance(q[5], q[6], t),
        Radius(q[7], q[4], q[3], r),
        Perpendicular(q[7], q[3], q[2], q[3]),
        Perpendicular(q[7], q[4], q[4], q[5]),
        Fixed(r1, 3.0),
        Same(r1, r2),
        FromLine(h1, q[1], q[2], 15.0),
        FromLine(h1, q[0], q[1], t / 2.0),
        FromLine(h2, q[5], q[6], 10.0),
        FromLine(h2, q[6], q[0], t / 2.0),
    ]);
    b
}

/// Line, arc through an angle, line, arc back through half of it, line:
/// the first line, the radius, the angle, the second line.
pub(crate) fn chain([l, r, a, l2]: [f64; 4]) -> Sketch {
    let mut b = Sketch::default();
    let (co, si) = (a.cos(), a.sin());
    let (ch, sh) = ((a / 2.0).cos(), (a / 2.0).sin());
    let (p0, p1) = (b.point(0.0, 0.0), b.point(l, 0.0));
    let p2 = b.point(l + r * si, r - r * co);
    let c1 = b.point(l, r);
    let q3 = (l + r * si + l2 * co, r - r * co + l2 * si);
    let p3 = b.point(q3.0, q3.1);
    let c2 = b.point(q3.0 + r * si, q3.1 - r * co);
    let q4 = (q3.0 + r * si - r * sh, q3.1 - r * co + r * ch);
    let p4 = b.point(q4.0, q4.1);
    let p5 = b.point(q4.0 + 0.5 * l * ch, q4.1 + 0.5 * l * sh);
    b.say([
        Fixed(p0, 0.0),
        Fixed(p0 + 1, 0.0),
        horizontal(p0, p1),
        Distance(p0, p1, l),
        Angle(p0, p1, p2, p3, a),
        Distance(p2, p3, l2),
        Angle(p0, p1, p4, p5, a / 2.0),
        Distance(p4, p5, 0.5 * l),
        Radius(c1, p1, p2, r),
        Perpendicular(c1, p1, p0, p1),
        Perpendicular(c1, p2, p2, p3),
        Radius(c2, p4, p3, r),
        Perpendicular(c2, p3, p2, p3),
        Perpendicular(c2, p4, p4, p5),
    ]);
    b
}

/// A triangle on a level base: the base, the side at its right end, the
/// side at its left.
pub(crate) fn triangle([c, a, s]: [f64; 3]) -> Sketch {
    let mut b = Sketch::default();
    let x = (c * c + s * s - a * a) / (2.0 * c);
    let y = (s * s - x * x).max(0.0).sqrt();
    let (pa, pb, pc) = (b.point(0.0, 0.0), b.point(c, 0.0), b.point(x, y));
    b.say([
        Fixed(pa, 0.0),
        Fixed(pa + 1, 0.0),
        horizontal(pa, pb),
        Distance(pa, pb, c),
        Distance(pb, pc, a),
        Distance(pa, pc, s),
    ]);
    b
}

/// [`triangle`], and the circle inside it.
pub(crate) fn incircle([c, a, s]: [f64; 3]) -> Sketch {
    let mut b = triangle([c, a, s]);
    let (x, y) = (b.x[4], b.x[5]);
    let round = a + s + c;
    let r = c * y / round;
    let i = b.point((s * c + c * x) / round, r);
    let radius = b.number(r);
    b.say([
        Tangent(0, 2, i, radius),
        Tangent(2, 4, i, radius),
        Tangent(4, 0, i, radius),
    ]);
    b
}

/// [`rounded_rectangle`] with a grid of 25 equal holes: the last dimension
/// is their pitch.
pub(crate) fn plate([w, h, r, p]: [f64; 4]) -> Sketch {
    let mut b = Sketch::default();
    let q = rounded(&mut b, [w, h, r]);
    let (mut holes, mut radii) = (Vec::new(), Vec::new());
    for j in 0..5 {
        for i in 0..5 {
            holes.push(b.point(20.0 + p * f64::from(i), 15.0 + 0.8 * p * f64::from(j)));
            radii.push(b.number(4.0));
        }
    }
    b.say([
        FromLine(holes[0], q[7], q[6], -20.0),
        FromLine(holes[0], q[0], q[1], 15.0),
        Fixed(radii[0], 4.0),
        Distance(holes[0], holes[1], p),
        Distance(holes[0], holes[5], 0.8 * p),
    ]);
    b.say((1..25).map(|k| Same(radii[0], radii[k])));
    for k in 1..5 {
        b.say([
            horizontal(holes[0], holes[k]),
            vertical(holes[0], holes[5 * k]),
        ]);
        if k > 1 {
            b.say([
                EqualLength(holes[0], holes[1], holes[k - 1], holes[k]),
                EqualLength(holes[0], holes[5], holes[5 * k - 5], holes[5 * k]),
            ]);
        }
        for j in 1..5 {
            b.say([
                horizontal(holes[5 * j], holes[5 * j + k]),
                vertical(holes[k], holes[5 * j + k]),
            ]);
        }
    }
    b
}

/// Four bars, the first level, and the angle that the last stands at: the
/// far corner is the one outside.
pub(crate) fn four_bars([l0, l1, l2, l3, t]: [f64; 5]) -> Sketch {
    let mut b = Sketch::default();
    let q = (l3 * t.cos(), l3 * t.sin());
    let (ex, ey) = (q.0 - l0, q.1);
    let r2 = ex * ex + ey * ey;
    let u = (r2 + l1 * l1 - l2 * l2) / (2.0 * r2);
    let v = (l1 * l1 / r2 - u * u).sqrt();
    let (p0, p1) = (b.point(0.0, 0.0), b.point(l0, 0.0));
    let p2 = b.point(l0 + u * ex + v * ey, u * ey - v * ex);
    let p3 = b.point(q.0, q.1);
    b.say([
        Fixed(p0, 0.0),
        Fixed(p0 + 1, 0.0),
        horizontal(p0, p1),
        Distance(p0, p1, l0),
        Distance(p1, p2, l1),
        Distance(p2, p3, l2),
        Distance(p0, p3, l3),
        Angle(p0, p1, p0, p3, t),
    ]);
    b
}
