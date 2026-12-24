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

use geom_core::interval::certified_hi;
use geom_core::{Bounds, Interval, Real, Vec3};

use super::measure::{FirstSpan, at, derived};
use super::{C, DEGREE, ScrewNet, int, mul, piece_series, scale, size, sub};

/// Into how many equal parts a span of the section is cut to read a row.
const PARTS: u32 = 8;

type V = Vec3<Interval>;

fn grown(x: V, by: f64) -> V {
    let pad = Interval::from_bounds(-by, by);
    Vec3::new(x.x + pad, x.y + pad, x.z + pad)
}

impl ScrewNet {
    /// **The wall's partials `(S_u, S_s)`**, each pair of enclosures over a
    /// part of the section and every height; together they cover it.
    pub(super) fn partials(&self) -> Vec<(V, V)> {
        let p = DEGREE;
        let turn = self.turn();
        let mut out = Vec::new();
        for k in p..self.knots.len() - p - 1 {
            let (a, b) = (self.knots[k], self.knots[k + 1]);
            if a >= b {
                continue;
            }
            let mid = a + (b - a) / 2.0;
            let c = piece_series(&self.knots, k, &self.section[k - p..=k], mid);
            let d = derived(&c);
            let half = Interval::from_f64(b) - Interval::from_f64(mid);
            let from = Interval::from_f64(a) - Interval::from_f64(mid);
            let part = Interval::from_f64(1.0 / f64::from(PARTS));
            for i in 0..PARTS {
                let over = Interval::from_bounds(f64::from(i), f64::from(i + 1)) * part;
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
        let by = self.slack().0 + self.skew() * size(a);
        grown(Vec3::new(a.0, a.1, Interval::zero()), by)
    }

    /// `S_s` where the section is `q`.
    fn along_screw(&self, turn: &FirstSpan, q: C<Interval>) -> V {
        let a = scale(
            mul(q, turn.turning_range),
            Interval::one() / turn.square_range.sqrt(),
        );
        let climb = self.climb();
        let by = self.slack().1 + self.skew() * (size(a) + certified_hi(climb.abs()));
        grown(Vec3::new(a.0, a.1, climb), by)
    }

    /// Whether `other` is the same screw's, turned by the same spline.
    fn one_turn_with(&self, other: &Self) -> bool {
        let same = |a: Interval, b: Interval| a.repr_bits() == b.repr_bits();
        self.of.same_motion(&other.of, same)
            && self.spans == other.spans
            && same(self.theta, other.theta)
            && self.centre.to_bits() == other.centre.to_bits()
    }

    /// The section and its derivative at an end `u` of the chart.
    fn at_end(&self, u: f64) -> Option<(C<Interval>, C<Interval>)> {
        let last = self.section.len() - 1;
        let (a, b, q, knots) = if u == 0.0 {
            (0, 1, 0, (DEGREE, DEGREE + 1))
        } else if u == 1.0 {
            (last - 1, last, last, (last, last + 1))
        } else {
            return None;
        };
        let width =
            Interval::from_f64(self.knots[knots.1]) - Interval::from_f64(self.knots[knots.0]);
        let step = sub(self.section[b], self.section[a]);
        Some((
            self.section[q],
            scale(step, Interval::from_f64(int(DEGREE)) / width),
        ))
    }

    /// **The crossing of two walls of one screw along the strut that they
    /// share**, this wall's column `u.0` and `other`'s `u.1`, each an end
    /// of its chart: an enclosure of `(n × n')·S_s`, with `n` and `n'` the
    /// two charts' normals, over the whole column. Its sign is the walls'
    /// crossing. `None` where the two are not one screw's by one spline, or
    /// a column is inside its chart.
    #[must_use]
    pub fn along_strut(&self, other: &Self, u: (f64, f64)) -> Option<Interval> {
        if !self.one_turn_with(other) {
            return None;
        }
        let ((q, d), (p, c)) = (self.at_end(u.0)?, other.at_end(u.1)?);
        let turn = self.turn();
        let (s, t) = (self.along_screw(&turn, q), other.along_screw(&turn, p));
        let n = self.along_section(&turn, d).cross(s);
        let m = other.along_section(&turn, c).cross(t);
        Some(n.cross(m).dot(s))
    }

    /// **The crossing of the wall with a plane of normal `n` along any of
    /// its rows**: an enclosure of `(n_wall × n)·S_u` over the whole row,
    /// the same for every row, and wide where `n` is not along the axis.
    /// `None` where a number that it needs is not finite.
    #[must_use]
    pub fn along_row(&self, n: Vec3<Interval>) -> Option<Interval> {
        let frame = &self.of.screw.frame;
        let axial = n.dot(frame.axis());
        // What of `n` lies across the axis turns with the row, so every
        // direction of it is held at once.
        let across = size((n.dot(frame.u_ref()), n.dot(frame.v_ref()))) + self.skew();
        let side = Interval::from_bounds(-across, across);
        let n = Vec3::new(side, side, axial);
        let mut out: Option<(f64, f64)> = None;
        for (s_u, s_s) in self.partials() {
            let turned = s_u.cross(s_s).cross(n).dot(s_u).ends()?;
            out = Some(out.map_or((turned.lo(), turned.hi()), |(lo, hi)| {
                (lo.min(turned.lo()), hi.max(turned.hi()))
            }));
        }
        out.map(|(lo, hi)| Interval::from_bounds(lo, hi))
    }
}
