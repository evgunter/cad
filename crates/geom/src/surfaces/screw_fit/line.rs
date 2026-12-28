//! **Which parts of a screw's wall a line comes near**, from its flat
//! section.
//!
//! A *part* is one span of the section by one span of the turn. In the
//! screw's frame the net is the product `P = (q(u)·e(s), ζ·s)`, with `s`
//! the parameter along the screw in spans and `ζ` the climb over one, and
//! every span of `e` is the first one turned. So a part lies in a ball
//! about its middle, whose radius is the same at every span, and two
//! things about a line are known before any part is looked at:
//!
//! - it passes a run of spans only while it is at their heights, which is
//!   one stretch of it;
//! - it meets a span of the section only where it is as far from the axis
//!   as that is.
//!
//! The spans are halved from the whole of them, and a run is dropped where
//! no part of the section is as far out as the line is while it passes the
//! run. So a line inside the thread or outside it drops all of a long wall
//! at once, and what is read span by span is what the line runs beside.
//! There a part is dropped where the line stands further from its ball's
//! middle than its radius.
//!
//! # What is charged
//!
//! A point `X` of the stored wall within `within` of a point `L` of the
//! line has, in the frame's coordinates, `|X − L|` of at most
//! `within·√(1 + skew)`, and the product's point at the same parameters is
//! within `net_sup` of `X`, since the weights of the net sum to one. So
//! what is dropped is held off the product by both, and is further than
//! `within` from the wall as it is stored. The certificate's other two
//! terms, how far the product is from the screw, are not in it: a question
//! about a wall reads its fit.
//!
//! Everything runs in interval arithmetic, whatever the scalar.

use geom_core::interval::{certified_hi, max_bound, middle_of};
use geom_core::{Bounds, Interval, Point3, Real, Vec3, bracket_mid};

use super::{
    C, DEGREE, ScrewNet, cis, greville, int, mul, point, points, scale, size, sub, unit_knots, up,
    up_mul,
};

/// One span of the section, as a line is read against it at any height.
#[derive(Clone, Debug)]
pub(super) struct Part {
    /// Its place among the section's spans.
    at: usize,
    /// How far from the axis its points are, at least and at most.
    out: (f64, f64),
    /// The middle of its ball, at the middle of the first span of the turn
    /// turned back by that middle's own turn.
    middle: C<Interval>,
    /// The ball's radius.
    radius: f64,
}

/// A line in the frame's coordinates, over the stretch of it that is read.
struct Line {
    /// The point across the axis, and its rate.
    across: (C<Interval>, C<Interval>),
    /// The height, and its rate.
    height: (Interval, Interval),
    /// The stretch.
    over: (f64, f64),
}

/// A lower bound: nothing is known of what is not certified.
fn down(x: Interval) -> f64 {
    x.ends().map_or(f64::NEG_INFINITY, |e| e.lo())
}

/// The control points of a spline's piece on its `first`-th span, from the
/// `DEGREE + 1` poles `row` of that span
/// ([`geom_core::spline::pieces::span_row`], across and across).
fn bezier(knots: &[Interval], first: usize, row: &[C<Interval>]) -> Option<Vec<C<Interval>>> {
    let ends = (*knots.get(first + DEGREE)?, *knots.get(first + DEGREE + 1)?);
    let one = |of: fn(&C<Interval>) -> Interval| {
        let row: Vec<Interval> = row.iter().map(of).collect();
        geom_core::spline::pieces::span_row(&row, knots, first, ends)
    };
    Some(one(|q| q.0)?.into_iter().zip(one(|q| q.1)?).collect())
}

impl Line {
    /// The stretch of the line at the heights `[lo, hi]`, or `None` where
    /// it has none.
    fn while_at(&self, (lo, hi): (f64, f64)) -> Option<(f64, f64)> {
        let (z, rate) = self.height;
        let (from, to) = self.over;
        let rising = rate.ends()?;
        if rising.lo() <= 0.0 && rising.hi() >= 0.0 {
            let all = z + rate * Interval::from_bounds(from, to);
            let clear = down(all) > hi || certified_hi(all) < lo;
            return (!clear).then_some(self.over);
        }
        let t = (Interval::from_bounds(lo, hi) - z) / rate;
        let (a, b) = (down(t).max(from), certified_hi(t).min(to));
        (a <= b).then_some((a, b))
    }

    /// How far from the axis the line stands over `(a, b)`, at least and at
    /// most.
    fn out(&self, (a, b): (f64, f64)) -> (f64, f64) {
        let (w, rate) = self.across;
        let mid = bracket_mid((a, b));
        let half = point(b) - point(mid);
        let reach = half.max(point(mid) - point(a)) * point(size(rate));
        let at = (w.0 + rate.0 * point(mid), w.1 + rate.1 * point(mid));
        let far = (at.0.powi(2) + at.1.powi(2)).sqrt();
        (down(far - reach), certified_hi(far + reach))
    }
}

impl ScrewNet {
    /// The section's spans ([`Part`]), or `None` where one has no size.
    fn parts(&self) -> Option<&[Part]> {
        self.held(&self.parts, "parts", || self.parts_read())
            .as_deref()
    }

    /// What [`Self::parts`] holds.
    fn parts_read(&self) -> Option<Vec<Part>> {
        // One span of the turn, turned back by half of what it turns.
        let even: Vec<C<Interval>> = (0..=DEGREE)
            .map(|j| {
                scale(
                    cis(self.theta * (greville::<Interval>(j) - point(0.5))),
                    self.centre,
                )
            })
            .collect();
        let turn = bezier(&unit_knots(), 0, &even)?;
        let grown = turn.iter().map(|e| size(*e)).fold(0.0, max_bound);
        // Its hull is no nearer the axis than along the middle's direction.
        let least = turn.iter().map(|e| down(e.0)).fold(f64::INFINITY, f64::min);
        let held = points(&self.knots());
        let half = self.climb().abs() / point(2.0);
        (0..self.section.len() - DEGREE)
            .map(|at| {
                let poles = bezier(&held, at, &self.section[at..=at + DEGREE])?;
                // Any middle will do: the control polygon's is near it.
                let one = |f: fn(C<Interval>) -> Interval| {
                    let (a, b) = (poles[DEGREE / 2], poles[DEGREE / 2 + 1]);
                    let mid = (f(a) + f(b)) / point(2.0);
                    point(middle_of(mid))
                };
                let middle = (one(|z| z.0), one(|z| z.1));
                let across = poles
                    .iter()
                    .flat_map(|q| turn.iter().map(move |e| size(sub(mul(*q, *e), middle))))
                    .fold(0.0, max_bound);
                // The hull's least reach along the middle's direction.
                let long = point(size(middle));
                let near = poles
                    .iter()
                    .map(|q| down((q.0 * middle.0 + q.1 * middle.1) / long))
                    .fold(f64::INFINITY, f64::min);
                let near = if near > 0.0 && least > 0.0 {
                    down(point(near) * point(least))
                } else {
                    0.0
                };
                let far = poles.iter().map(|q| size(*q)).fold(0.0, max_bound);
                let part = Part {
                    at,
                    out: (near, up_mul(far, grown)),
                    middle,
                    radius: certified_hi((point(across).powi(2) + half.powi(2)).sqrt()),
                };
                (part.radius.is_finite() && part.out.1.is_finite()).then_some(part)
            })
            .collect()
    }

    /// **The parts of the wall that a line may come within `within` of**,
    /// each its span of the section and its span of the turn, ascending:
    /// the points `origin + t·dir`, for `dir` of about unit length and `t`
    /// in `over`. Every other part of the stored wall is proved further
    /// than that from every one of them (module docs). `None` where a number
    /// that it needs is not finite.
    #[must_use]
    pub fn near_line(
        &self,
        (origin, dir): (Point3<Interval>, Vec3<Interval>),
        over: (f64, f64),
        within: f64,
    ) -> Option<Vec<(usize, usize)>> {
        let frame = &self.of.screw.frame;
        let (x, y, z) = frame.local(origin);
        let rate = [frame.u_ref(), frame.v_ref(), frame.axis()].map(|a| dir.dot(a));
        let line = Line {
            across: ((x, y), (rate[0], rate[1])),
            height: (z, rate[2]),
            over,
        };
        let skewed = (point(1.0) + point(self.skew)).sqrt();
        let off = up(certified_hi(point(within) * skewed), self.net_sup);
        let parts = self.parts()?;
        let known = [x, y, z, rate[0], rate[1], rate[2]]
            .into_iter()
            .all(|x| x.is_certified() && x.is_bounded())
            && over.0.is_finite()
            && over.1.is_finite()
            && over.0 <= over.1
            && off.is_finite();
        if !known {
            return None;
        }
        let climb = self.climb();
        let mut near = Vec::new();
        let mut runs: Vec<(usize, usize, Vec<&Part>)> =
            vec![(0, self.spans, parts.iter().collect())];
        while let Some((from, to, beside)) = runs.pop() {
            let ends = [from, to].map(|j| climb * point(int(j)));
            let heights = (
                down(ends[0].min(ends[1]) - point(off)),
                certified_hi(ends[0].max(ends[1]) + point(off)),
            );
            let Some(stretch) = line.while_at(heights) else {
                continue;
            };
            let out = line.out(stretch);
            let beside: Vec<&Part> = beside
                .into_iter()
                .filter(|p| {
                    let clear = out.0 > up(p.out.1, off) || up(out.1, off) < p.out.0;
                    !clear
                })
                .collect();
            if beside.is_empty() {
                continue;
            }
            if to - from > 1 {
                let mid = from + (to - from) / 2;
                runs.push((mid, to, beside.clone()));
                runs.push((from, mid, beside));
                continue;
            }
            let half = point(int(from)) + point(0.5);
            let turned = cis(self.theta * half);
            near.extend(
                beside
                    .into_iter()
                    .filter(|p| {
                        line.meets_ball((mul(p.middle, turned), climb * half), up(p.radius, off))
                    })
                    .map(|p| (p.at, from)),
            );
        }
        near.sort_unstable();
        Some(near)
    }
}

impl Line {
    /// Whether the line may come within `radius` of `middle`: neither its
    /// whole line stands further off, nor do the stretch's ends stop short
    /// of it by more.
    fn meets_ball(&self, (at, z): (C<Interval>, Interval), radius: f64) -> bool {
        let ((w, a), (h, c)) = (self.across, self.height);
        let v = Vec3::new(at.0 - w.0, at.1 - w.1, z - h);
        let d = Vec3::new(a.0, a.1, c);
        let long = d.norm_squared();
        let reach = point(radius);
        if down(v.cross(d).norm_squared() - long * reach.powi(2)) > 0.0 {
            return false;
        }
        // Along it, in the line's own parameter.
        let along = v.dot(d);
        let pad = reach * long.sqrt();
        down(point(self.over.0) * long - along - pad) <= 0.0
            && down(along - point(self.over.1) * long - pad) <= 0.0
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod rows {
    use super::super::tests::cases;
    use super::super::{fit_section, frame_skew, turn_spans, wall};
    use super::*;
    use geom_core::Tol;

    /// A line square to the axis that passes a wall's first or last edge a
    /// hair nearer than what was asked, from beyond it, is told so, by each
    /// thing that is charged: what was asked, how far the net is off the
    /// product, and the skew of the frame's axes. *Red where* any of the
    /// three is not in the reach, or a run's heights stop short by a part in
    /// ten thousand.
    #[test]
    fn a_line_a_hair_within_reach_of_a_walls_end_is_near_it() {
        let tol = Tol::witness();
        let within = 1.0e-5;
        for (name, mut s) in cases() {
            // About the world's origin, so that a frame's axes made longer
            // move no point of it but by that.
            let place = s.screw.frame.origin() - Point3::origin();
            let back = |x: Point3<f64>| x - place;
            s.screw.frame = crate::Frame::new(
                Point3::origin(),
                s.screw.frame.axis(),
                s.screw.frame.u_ref(),
            );
            s.curve = match s.curve {
                crate::Curve3::Line(l) => crate::Curve3::Line(crate::Line {
                    origin: back(l.origin),
                    ..l
                }),
                _ => continue,
            };
            let section = fit_section(&s, tol).expect("the section fits");
            let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).expect("the turn fits");
            let fit = wall(&s, &section, spans).expect("the net stands").fit;
            let read = ScrewNet::read(&s, &fit).expect("a screw's net");
            let slack = 1.0e-5;
            let (mut plain, mut off, mut skewed) = (read.clone(), read.clone(), read);
            plain.net_sup = plain.net_sup.min(1.0e-9 * within);
            off.net_sup = slack;
            let longer = 1.1;
            let frame = &mut skewed.of.screw.frame;
            *frame = frame.fixture_at(|x| x * Interval::from_f64(longer));
            skewed.skew = frame_skew(frame);
            assert!(skewed.skew > 0.2, "{name}: {:e}", skewed.skew);
            let (u, ends) = (fit.knot_values_u(), fit.knot_values_v().domain());
            let along = u.structure().control_count() - DEGREE;
            let mid = 0.5 * (u.domain().0 + u.domain().1) / int(along);
            let up = s.screw.frame.axis() * s.screw.climb.signum();
            for (what, net, reach, scale) in [
                ("asked", &plain, within, 1.0),
                ("the net", &off, within + slack, 1.0),
                ("the skew", &skewed, within, longer),
            ] {
                for (v, past, span) in [(ends.0, -1.0, 0), (ends.1, 1.0, net.spans - 1)] {
                    // The wall that this net's frame makes of the product: a
                    // point's coordinates are its products with the axes.
                    let edge = Point3::origin() + (fit.eval(mid, v) - Point3::origin()) / scale;
                    let origin = edge + up * (past * reach * (1.0 - 1.0e-4));
                    let dir = up.cross(edge - Point3::origin()).normalize();
                    let near = net
                        .near_line((origin.map(point), dir.map(point)), (-1.0, 1.0), within)
                        .expect("finite");
                    assert!(
                        near.contains(&(0, span)),
                        "{name}, {what}: {near:?} for (0, {span})"
                    );
                }
            }
        }
    }

    /// **A part's nearest reach is that of the turn as it is fitted**, which
    /// dips inside its circle. A line along the axis inside the inner edge
    /// of a blade straight out from it, a hair nearer than what is asked to
    /// the edge where it dips deepest, is told so. *Red where* the wall is taken to stand no nearer
    /// the axis than its section does.
    #[test]
    fn a_line_beside_the_dip_of_a_turn_is_near_it() {
        let tol = Tol::witness();
        let mut deep = 0;
        for (name, mut s) in cases() {
            let frame = s.screw.frame;
            let far = 5.0 * s.screw.climb.abs();
            let long = 0.4 * s.screw.climb.abs();
            s.curve = crate::Curve3::Line(crate::Line {
                origin: frame.at_local((far, 0.0, 0.0)),
                dir: geom_core::UnitVec3::along(frame.u_ref()),
            });
            s.span = (0.0, long);
            let section = fit_section(&s, tol).expect("the section fits");
            let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).expect("the turn fits");
            let fit = wall(&s, &section, spans).expect("the net stands").fit;
            let net = ScrewNet::read(&s, &fit).expect("a screw's net");
            let (u, v) = (fit.knot_values_u().domain(), fit.knot_values_v().domain());
            let one = (v.1 - v.0) / int(net.spans);
            let (out, at) = (0..=512)
                .map(|k| fit.eval(u.0, v.0 + one * int(k) / 512.0))
                .map(|p| {
                    let (x, y, _) = frame.local(p);
                    (x.hypot(y), p)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .expect("points");
            let within = far - out;
            // Nearer than that is the net's own rounding.
            if within < 1.0e2 * net.net_sup {
                continue;
            }
            deep += 1;
            let (x, y, z) = frame.local(at);
            let scale = 1.0 - within * (1.0 - 1.0e-2) / out;
            let origin = frame.at_local((x * scale, y * scale, z));
            let near = net
                .near_line(
                    (origin.map(point), frame.axis().map(point)),
                    (-0.1, 0.1),
                    within,
                )
                .expect("finite");
            assert!(
                near.contains(&(0, 0)),
                "{name}: {near:?} at a dip of {within:e}"
            );
        }
        assert!(deep > 0, "no turn dips");
    }
}
