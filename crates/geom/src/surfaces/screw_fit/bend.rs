//! **How sharply a screw's wall bends**, over every span of it.
//!
//! Turned back about the axis, the wall is `e·q(u) + c·s·k` with `q` the
//! flat section, `e` the turn's spline and `c` the climb over a span. Its
//! chart is sheared: along the section the flat curve runs round the axis
//! as the screw does, so `S_u` and `S_s` are nearly along one line where the
//! thread is fine. A curvature read on that pair loses almost all it has.
//! So each part of the section is read on `S_u - a·S_s` and `S_s`, `a` the
//! number that stands the two square at the part's middle: a chart's shear,
//! which moves no curvature.

use geom_core::interval::{certified_hi, certified_lo, max_bound};
use geom_core::{Interval, Real, SpanLocate, Vec3, bracket_mid};

use super::measure::{at, derived};
use super::{C, DEGREE, ScrewNet, add, mul, piece_series, point, points, scale, size};

/// Into how many equal parts a span of the section is cut.
// work-bound: unspendable — every part is read, and how tight the bend is turns on how many
const PARTS: u32 = 8;

type V = Vec3<Interval>;

/// A row of a part's reading: the plane part of a combination of `q`'s
/// derivatives, as a series, and what is along the axis.
fn on_part(series: &[C<Interval>], along: Interval, (mid, half): (Interval, Interval)) -> V {
    let sway = Interval::from_bounds(-1.0, 1.0) * half;
    let here = at(series, mid);
    let slope = at(&derived(series), mid + sway);
    let (x, y) = add(here, scale(slope, sway));
    Vec3::new(x, y, along)
}

fn grown(x: V, by: f64) -> V {
    let pad = Interval::from_bounds(-by, by);
    Vec3::new(x.x + pad, x.y + pad, x.z + pad)
}

impl ScrewNet {
    /// **A bound on the wall's principal curvatures**, in one over metres,
    /// at every point of it. `None` where none is read: the wall's chart is
    /// singular somewhere, or a number that it needs is not finite.
    #[must_use]
    pub fn bend(&self) -> Option<f64> {
        *self.held(&self.bend, "bend", || self.read_bend())
    }

    /// [`Self::bend`]'s answer, read off the section.
    fn read_bend(&self) -> Option<f64> {
        let (p, knots) = (DEGREE, self.knots());
        let held = points(&knots);
        let (turn, climb) = (self.turn(), self.climb());
        let across = turn.square_range.sqrt();
        // The turn's first two derivatives, turned back.
        let first = scale(turn.turning_range, Interval::one() / across);
        let second = scale(turn.bending_range, Interval::one() / across);
        let off = self.second_slack();
        let mut most = 0.0;
        for k in p..knots.len() - p - 1 {
            let mid = point(bracket_mid((knots[k], knots[k + 1])));
            let q = piece_series(&held, k, &self.section[k - p..=k], mid);
            let (q1, q2) = (derived(&q), derived(&derived(&q)));
            // `x·q + y·q' + z·q''`, term by term.
            let sum = |x: C<Interval>, y: C<Interval>, z: C<Interval>| -> Vec<C<Interval>> {
                let term = |row: &[C<Interval>], i: usize, by| {
                    row.get(i)
                        .map_or((Interval::zero(), Interval::zero()), |c| mul(*c, by))
                };
                (0..q.len())
                    .map(|i| add(add(term(&q, i, x), term(&q1, i, y)), term(&q2, i, z)))
                    .collect()
            };
            let none = (Interval::zero(), Interval::zero());
            let real = |x: Interval| (x, Interval::zero());
            let (from, to) = (held[k] - mid, held[k + 1] - mid);
            let half = (to - from) / Interval::integer(2 * PARTS);
            for i in 0..PARTS {
                let part = (from + half * Interval::integer(2 * i + 1), half);
                let along_u = on_part(&sum(none, real(across), none), Interval::zero(), part);
                let along_s = on_part(&sum(first, none, none), climb, part);
                let a = point((along_u.dot(along_s) / along_s.dot(along_s)).middle()?);
                let less = |z: C<Interval>, by: Interval| scale(z, Interval::zero() - by);
                let one = on_part(&sum(less(first, a), real(across), none), -(a * climb), part);
                let two = along_s;
                let twice = a * Interval::integer(2);
                let forms = [
                    on_part(
                        &sum(scale(second, a.powi(2)), less(first, twice), real(across)),
                        Interval::zero(),
                        part,
                    ),
                    on_part(&sum(less(second, a), first, none), Interval::zero(), part),
                    on_part(&sum(second, none, none), Interval::zero(), part),
                ];
                // What the stored net's partials are off these: the poles'
                // slack, sheared, and the frame's skew.
                let shear = Interval::one() + a.abs();
                let slack = |v: V, by: Interval| {
                    grown(
                        v,
                        certified_hi(
                            by + point(self.skew)
                                * point(size((v.x, v.y)) + certified_hi(v.z.abs())),
                        ),
                    )
                };
                let (firsts, seconds) = (point(off.0) * shear, point(off.1) * shear.powi(2));
                let (one, two) = (slack(one, firsts), slack(two, firsts));
                let forms = forms.map(|v| slack(v, seconds));
                most = max_bound(most, bend_of((one, two), forms)?);
            }
        }
        most.is_finite().then_some(most)
    }
}

/// A bound on the principal curvatures of a patch, off enclosures of its
/// first partials and its second: the shape operator's rows, each partial
/// read in its own length.
fn bend_of((one, two): (V, V), second: [V; 3]) -> Option<f64> {
    let long = |v: V| Some(point(v.norm().middle()?));
    let (p, q) = (long(one)?, long(two)?);
    let (one, two) = (one / p, two / q);
    let normal = one.cross(two);
    let area = normal.norm();
    if certified_lo(area).partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
        return None;
    }
    let read = |v: V, by: Interval| normal.dot(v / by) / area;
    let (l, m, n) = (
        read(second[0], p.powi(2)),
        read(second[1], p * q),
        read(second[2], q.powi(2)),
    );
    let (e, f, g, a) = (one.dot(one), one.dot(two), two.dot(two), area.powi(2));
    let row = |x: Interval, y: Interval| certified_hi((x / a).abs() + (y / a).abs());
    let most = max_bound(
        row(g * l - f * m, g * m - f * n),
        row(e * m - f * l, e * n - f * m),
    );
    most.is_finite().then_some(most)
}
