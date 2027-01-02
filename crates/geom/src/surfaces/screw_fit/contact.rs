//! **How a screw's wall crosses what it meets**, from its flat section.
//!
//! Turning a point of the net back by its own turn moves no angle, so with
//! `r = ē·e'/|e|` read over one span, a wall's partials at any height are
//!
//! ```text
//! S_u = ( q'·|e|, 0 ),        S_s = ( q·r, ζ )
//! ```
//!
//! and only `u` is left in them. Two walls of one screw that share a strut
//! share `S_s` there, so their crossing is one number. Along a rim it is a
//! function of the section's parameter.
//!
//! Each vector is grown by what a stored pole's distance from the product
//! makes of it, and by what the frame's numbers are off square, and the
//! products are taken in enclosures of the grown vectors.

use geom_core::bracket_mid;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Bounds, Interval, Real, Vec3};

use super::measure::{FirstSpan, at, derived};
use super::{C, DEGREE, ScrewNet, mul, piece_series, point, points, scale, size, sub};

/// Into how many equal parts a span of the section is cut to read a row:
/// as many as keep a crossing's sign, whatever the other readers take.
// work-bound: unspendable — every part is always read; the number is how close the row's bound stands
const ROW_PARTS: u32 = 8;

type V = Vec3<Interval>;

/// How two walls of one screw cross along the strut that they share, over
/// the whole of it ([`ScrewNet::along_strut`]).
#[derive(Clone, Copy, Debug)]
pub struct StrutCrossing {
    /// `(n × n')·S_s`, with `n` and `n'` the two charts' normals: its sign
    /// is the crossing's.
    pub turned: Interval,
    /// The least that the sine between the normals is, in magnitude.
    pub sine_inf: f64,
    /// The most that it is.
    pub sine_sup: f64,
}

/// How a wall crosses a plane along any of its rows, over the whole row
/// ([`ScrewNet::along_row`]), or a cylinder along a column of it
/// ([`ScrewNet::along_column`]).
#[derive(Clone, Copy, Debug)]
pub struct IsoCrossing {
    /// `(n_wall × n)` along the row, `S_u`, or along the column, `S_s`: its
    /// sign is the crossing's.
    pub turned: Interval,
    /// A bound from below of the sine between the normals, in magnitude: over
    /// every point of the edge, and at the point of it where it is greatest.
    pub sine_inf: (f64, f64),
}

/// The least that the sine is, in magnitude, of which `turned` is the
/// product with the lengths of `over`.
fn least_sine(turned: Interval, over: [V; 3]) -> f64 {
    let [a, b, c] = over.map(Vec3::norm);
    certified_lo(turned.abs() / (a * b * c)).max(0.0)
}

/// A section and its derivative at an end.
type End = (C<Interval>, C<Interval>);

fn grown(x: V, by: f64) -> V {
    let pad = Interval::from_bounds(-by, by);
    Vec3::new(x.x + pad, x.y + pad, x.z + pad)
}

impl ScrewNet {
    /// **The wall's partials `(S_u, S_s)`**, each pair of enclosures over a
    /// part of the section and every height; together they cover it.
    pub(super) fn partials(&self) -> Vec<(V, V)> {
        let (p, knots) = (DEGREE, self.knots());
        let held = points(&knots);
        let turn = self.turn();
        let mut out = Vec::new();
        for k in p..knots.len() - p - 1 {
            let mid = point(bracket_mid((knots[k], knots[k + 1])));
            let c = piece_series(&held, k, &self.section[k - p..=k], mid);
            let d = derived(&c);
            let half = held[k + 1] - mid;
            let from = held[k] - mid;
            let part = Interval::integer(ROW_PARTS);
            for i in 0..ROW_PARTS {
                let over = Interval::from_bounds(f64::from(i), f64::from(i + 1)) / part;
                let x = from + (half - from) * over;
                out.push((
                    self.along_section(&turn, at(&d, x)),
                    self.along_screw(&turn, at(&c, x)),
                ));
            }
        }
        out
    }

    /// `S_u` at a point of the section where the spline's derivative is `d`.
    fn along_section(&self, turn: &FirstSpan, d: C<Interval>) -> V {
        let a = scale(d, turn.square_range.sqrt());
        grown(Vec3::new(a.0, a.1, Interval::zero()), self.section_slack(a))
    }

    /// How far the net's `S_u` is from `a`, the product's.
    fn section_slack(&self, a: C<Interval>) -> f64 {
        self.slack.0 + self.skew * size(a)
    }

    /// `S_s` where the section is `q`.
    fn along_screw(&self, turn: &FirstSpan, q: C<Interval>) -> V {
        let a = scale(
            mul(q, turn.turning_range),
            Interval::one() / turn.square_range.sqrt(),
        );
        grown(Vec3::new(a.0, a.1, self.climb()), self.screw_slack(a))
    }

    /// How far the net's `S_s` is from `a` and the climb, the product's.
    fn screw_slack(&self, a: C<Interval>) -> f64 {
        self.slack.1 + self.skew * (size(a) + certified_hi(self.climb().abs()))
    }

    /// Whether `other` is the same screw's, turned by the same spline: the
    /// walls of one sweep hold one screw, stated once. A `false` costs the
    /// closed form.
    fn one_turn_with(&self, other: &Self) -> bool {
        let same = |a: Interval, b: Interval| {
            let ends = |x: Interval| x.ends().map(|e| (e.lo(), e.hi()));
            ends(a).is_some_and(|a| ends(b) == Some(a))
        };
        self.spans == other.spans && self.of.same_motion(&other.of, same)
    }

    /// The section and its derivative at an end `u` of the chart.
    fn at_end(&self, u: f64) -> Option<End> {
        let last = self.section.len() - 1;
        let (a, b, q) = if u == 0.0 {
            (0, 1, 0)
        } else if u == 1.0 {
            (last - 1, last, last)
        } else {
            return None;
        };
        // Over the width of a span, one of as many as the section has.
        let spans = self.section.len() - DEGREE;
        let step = sub(self.section[b], self.section[a]);
        Some((
            self.section[q],
            scale(step, Interval::integer(DEGREE * spans)),
        ))
    }

    /// **The crossing of two walls of one screw along the strut that they
    /// share**, this wall's column `u.0` and `other`'s `u.1`, each an end
    /// of its chart, over the whole column. `None` where the two are not one screw's by one spline, or
    /// a column is inside its chart.
    #[must_use]
    pub fn along_strut(&self, other: &Self, u: (f64, f64)) -> Option<StrutCrossing> {
        if !self.one_turn_with(other) {
            return None;
        }
        let ((q, d), (p, c)) = (self.at_end(u.0)?, other.at_end(u.1)?);
        let turn = self.turn();
        let (s, t) = (self.along_screw(&turn, q), other.along_screw(&turn, p));
        let n = self.along_section(&turn, d).cross(s);
        let m = other.along_section(&turn, c).cross(t);
        let turned = n.cross(m).dot(s);
        Some(StrutCrossing {
            turned,
            sine_inf: least_sine(turned, [n, m, s]),
            sine_sup: self.strut_sine(other, &turn, ((q, d), (p, c)), (n, m, s)),
        })
    }

    /// The most that the sine between two walls' normals is along a strut.
    ///
    /// With one `S_s` for both, and the product's `S_u`, `a` and `b`, the
    /// normals are `a×s` and `b×s`, and `|n × m| = |s|·|s·(a×b)|`. Both `a`
    /// and `b` lie square to the axis and are turned alike, so `s·(a×b)` is
    /// the climb and the two sections' own product, which is nothing where
    /// they run smoothly on: it is taken before anything is ranged over
    /// the span. A sine of a sum is at most the sines' sum, so to that is
    /// added what each true normal leans from its own: `|α×s|/|n|` for `α`
    /// the slack of its `S_u`, and `|b×δ|/|m|` for `δ` how far the other
    /// wall's `S_s` is off this one's.
    fn strut_sine(
        &self,
        other: &Self,
        turn: &FirstSpan,
        ((q, d), (p, c)): (End, End),
        (n, m, s): (V, V, V),
    ) -> f64 {
        let root = turn.square_range.sqrt();
        let (a, b) = (scale(d, root), scale(c, root));
        let up = point;
        let (ga, gb) = (up(self.section_slack(a)), up(other.section_slack(b)));
        let own = (d.0 * c.1 - d.1 * c.0).abs() * turn.square_range * self.climb().abs();
        let along = |q| scale(mul(q, turn.turning_range), Interval::one() / root);
        let apart = up(size(along(sub(p, q))))
            + up(self.screw_slack(along(q)))
            + up(other.screw_slack(along(p)));
        let (n, m, s) = (n.norm(), m.norm(), s.norm());
        let sine = own * s / (n * m) + s * (ga / n + gb / m) + (up(size(b)) + gb) * apart / m;
        certified_hi(sine)
    }

    /// **The crossing of the wall with a cylinder about its axis along a
    /// column** `u`, over the whole column, where its sine is one all along,
    /// `n` the cylinder's normal, outward. `apart` is above how far the two
    /// axes stand apart over the wall's heights. `None` where a number that
    /// it needs is not finite, or `u` is off the chart.
    #[must_use]
    pub fn along_column(&self, u: f64, apart: f64) -> Option<IsoCrossing> {
        let (q, d) = self.section_at(u)?;
        let turn = self.turn();
        let (s_u, s_s) = (self.along_section(&turn, d), self.along_screw(&turn, q));
        let far = (q.0.powi(2) + q.1.powi(2)).sqrt();
        // The point is `apart` from where the radius is read, and the other
        // axis leans by twice that over the rise at the most.
        let twice = point(apart) * Interval::integer(2);
        let lean = certified_hi(twice / far + twice / self.of.rise.abs() + point(self.skew));
        let n = grown(Vec3::new(q.0 / far, q.1 / far, Interval::zero()), lean);
        let wall = s_u.cross(s_s);
        let turned = wall.cross(n).dot(s_s);
        let sine = least_sine(turned, [wall, n, s_s]);
        turned.ends().map(|_| IsoCrossing {
            turned,
            sine_inf: (sine, sine),
        })
    }

    /// The section and its derivative at `u`.
    pub(super) fn section_at(&self, u: f64) -> Option<End> {
        let (p, knots) = (DEGREE, self.knots());
        let k = (p..knots.len() - p - 1).find(|&k| knots[k] <= u && u <= knots[k + 1])?;
        let mid = point(bracket_mid((knots[k], knots[k + 1])));
        let c = piece_series(&points(&knots), k, &self.section[k - p..=k], mid);
        let x = point(u) - mid;
        Some((at(&c, x), at(&derived(&c), x)))
    }

    /// **The crossing of the wall with a plane of normal `n` along any of
    /// its rows**, over the whole row, the same for every row, and wide
    /// where `n` is not along the axis.
    /// `None` where a number that it needs is not finite.
    #[must_use]
    pub fn along_row(&self, n: Vec3<Interval>) -> Option<IsoCrossing> {
        let frame = &self.of.screw.frame;
        let axial = n.dot(frame.axis());
        // What of `n` lies across the axis turns with the row, so every
        // direction of it is held at once.
        let across = size((n.dot(frame.u_ref()), n.dot(frame.v_ref()))) + self.skew;
        let side = Interval::from_bounds(-across, across);
        let n = Vec3::new(side, side, axial);
        let mut out: Option<[(f64, f64); 2]> = None;
        for (s_u, s_s) in self.partials() {
            let wall = s_u.cross(s_s);
            let turned = wall.cross(n).dot(s_u);
            let sine = least_sine(turned, [wall, n, s_u]);
            let ends = turned.ends()?;
            out = Some(out.map_or(
                [(ends.lo(), ends.hi()), (sine, sine)],
                |[(lo, hi), (least, most)]| {
                    [
                        (lo.min(ends.lo()), hi.max(ends.hi())),
                        (least.min(sine), most.max(sine)),
                    ]
                },
            ));
        }
        out.map(|[(lo, hi), sine_inf]| IsoCrossing {
            turned: Interval::from_bounds(lo, hi),
            sine_inf,
        })
    }
}
