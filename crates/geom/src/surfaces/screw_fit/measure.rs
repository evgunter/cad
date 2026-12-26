//! **What a screw's wall measures, from its flat section**: the flux of
//! the position through a rectangle of its chart and the rectangle's area,
//! as enclosures, by one walk of the section and one span of the turn.
//!
//! # The flux
//!
//! In the frame's coordinates the net is the product
//! `S = (q(u)·e(s), z(s))`, with `s` the parameter along the screw in
//! spans, `z = ζ·s`, and `q` and `e` the two splines. About a centre
//! `(o, o_z)`, with `x̄` the conjugate,
//!
//! ```text
//! det(S − c, S_u, S_s) = ζ·Im( conj(q·e − o)·q'·e )
//!                      + (z − o_z)·Im( conj(q'·e)·q·e' )
//! ```
//!
//! and every term is a function of `u` times one of `s`. With
//!
//! ```text
//! M = ∫ q̄·q' du,   Q = ∫ q' du,
//! N = ∫ |e|² ds,   L = ∫ e ds,   K = ∫ (z − o_z)·ē·e' ds
//! ```
//!
//! the flux is `ζ·( N·Im M − Im(ō·Q·L) ) + Im( M̄·K )`. `Im M` is twice the
//! area that the section sweeps about the axis. Each integrand is a
//! polynomial on a span, and is integrated as one. A span's `e` is the
//! first one's turned, so `|e|²` and `ē·e'` are the same on all.
//!
//! # The area
//!
//! `|S_u × S_s|² = ζ²·|q'|²·|e|² + Im( conj(q')·q·ē·e' )²`, whose two
//! functions of `s` keep the same small range on every span. What is left
//! is one integral over the section.
//!
//! # What is off
//!
//! A stored pole is within `net_sup` of the product, so the stored net is
//! too, and its derivatives are within what differences of such poles make.
//! The determinant and the cross product are linear in each of their
//! arguments, so both are charged term by term. The frame's three vectors
//! are square to one another only as far as their numbers are, and both
//! measures are carried back to the world by enclosures of what that
//! makes.

use geom_core::interval::{certified_hi, max_bound};
use geom_core::{Bounds, Interval, Point3, Real};

use super::{
    C, DEGREE, ScrewNet, add, cis, even_knots, greville, int, mul, piece_series, point, points,
    scale, size, sub, unit_knots, zero,
};
use geom_core::bracket_mid;

/// How many equal parts a span of the section is cut to for the area.
const AREA_PARTS: usize = 8;

/// The flux and the area of a rectangle of a screw's wall.
#[derive(Clone, Copy, Debug)]
pub struct WallMeasure {
    /// `∫∫ (S − c)·(S_u × S_v)`: signed by the chart's normal.
    pub flux: Interval,
    /// `∫∫ |S_u × S_v|`.
    pub area: Interval,
    /// A bound on `|S − c|` over the rectangle.
    pub reach: f64,
}

fn conj(z: C<Interval>) -> C<Interval> {
    (z.0, Interval::zero() - z.1)
}

fn times(a: &[C<Interval>], b: &[C<Interval>]) -> Vec<C<Interval>> {
    let mut out = vec![zero(); (a.len() + b.len()).saturating_sub(1)];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = add(out[i + j], mul(*x, *y));
        }
    }
    out
}

fn conjugate(a: &[C<Interval>]) -> Vec<C<Interval>> {
    a.iter().map(|z| conj(*z)).collect()
}

pub(super) fn derived(a: &[C<Interval>]) -> Vec<C<Interval>> {
    a.iter()
        .enumerate()
        .skip(1)
        .map(|(k, c)| scale(*c, Interval::integer(k)))
        .collect()
}

/// `∫ Σ a_k·x^k dx` over `[lo, hi]`.
fn integral(a: &[C<Interval>], (lo, hi): (Interval, Interval)) -> C<Interval> {
    let (mut l, mut h) = (lo, hi);
    let mut sum = zero();
    for (k, c) in a.iter().enumerate() {
        sum = add(sum, scale(*c, (h - l) / Interval::integer(k + 1)));
        (l, h) = (l * lo, h * hi);
    }
    sum
}

/// `Σ a_k·x^k`.
pub(super) fn at(a: &[C<Interval>], x: Interval) -> C<Interval> {
    a.iter().rev().fold(zero(), |sum, c| add(scale(sum, x), *c))
}

/// The most that two neighbours of `poles` differ by, over the least
/// length `least` of a span: a bound on the spline's derivative.
fn steepest(poles: &[C<Interval>], least: Interval) -> f64 {
    let step = poles
        .windows(2)
        .map(|w| size(sub(w[1], w[0])))
        .fold(0.0, max_bound);
    certified_hi(point(step) * Interval::integer(DEGREE) / least)
}

/// `∫ √(A + B²) du` over a span of the section, for `A` and `B`
/// polynomials about its middle: the midpoint rule on equal parts, with its
/// second-derivative remainder, or the range of the root where the
/// remainder's own is not bounded.
fn length(a: &[C<Interval>], b: &[C<Interval>], (lo, hi): (Interval, Interval)) -> Interval {
    let real = |z: C<Interval>| z.0;
    let (a1, b1) = (derived(a), derived(b));
    let (a2, b2) = (derived(&a1), derived(&b1));
    let two = point(2.0);
    let step = (hi - lo) / Interval::integer(AREA_PARTS);
    (0..AREA_PARTS).fold(Interval::zero(), |sum, part| {
        let from = lo + step * Interval::integer(part);
        let over = from + step * Interval::from_bounds(0.0, 1.0);
        let mid = from + step / two;
        let g = |x: Interval| {
            (real(at(a, x)) + real(at(b, x)).powi(2))
                .max(Interval::zero())
                .sqrt()
        };
        let whole = g(over);
        let coarse = step * whole;
        // `g·g' = A'/2 + B·B'`, and `g·g'' + g'² = A''/2 + B'² + B·B''`.
        let (bv, bd) = (real(at(b, over)), real(at(&b1, over)));
        let slope = (real(at(&a1, over)) / two + bv * bd) / whole;
        let bend = (real(at(&a2, over)) / two + bd.powi(2) + bv * real(at(&b2, over))
            - slope.powi(2))
            / whole;
        let fine = step * g(mid) + step.powi(3) / point(24.0) * bend;
        sum + if fine.is_certified()
            && fine.is_bounded()
            && whole.ends().is_some_and(|e| e.lo() > 0.0)
        {
            fine
        } else {
            coarse
        }
    })
}

/// The turn's spline on its first span, about the middle: what every other
/// span's is, turned.
pub(super) struct FirstSpan {
    /// Its poles on even knots.
    even: Vec<C<Interval>>,
    /// `e`.
    e: Vec<C<Interval>>,
    /// `|e|²`.
    square: Vec<C<Interval>>,
    /// `ē·e'`.
    turning: Vec<C<Interval>>,
    /// `|e|²` over the whole span.
    pub(super) square_range: Interval,
    /// `ē·e'` over the whole span.
    pub(super) turning_range: C<Interval>,
    /// `ē·e''` over the whole span.
    pub(super) bending_range: C<Interval>,
}

impl ScrewNet {
    /// The turn's spline on its first span.
    pub(super) fn turn(&self) -> FirstSpan {
        let even: Vec<C<Interval>> = (0..=DEGREE)
            .map(|j| scale(cis(self.theta * greville(j)), self.centre))
            .collect();
        let e = piece_series(&unit_knots(), DEGREE, &even, point(0.5));
        let square = times(&conjugate(&e), &e);
        let turning = times(&conjugate(&e), &derived(&e));
        let whole = Interval::from_bounds(-0.5, 0.5);
        FirstSpan {
            square_range: at(&square, whole).0,
            turning_range: at(&turning, whole),
            bending_range: at(&times(&conjugate(&e), &derived(&derived(&e))), whole),
            even,
            e,
            square,
            turning,
        }
    }

    /// The climb over one span.
    pub(super) fn climb(&self) -> Interval {
        self.of.rise / Interval::integer(self.spans)
    }

    /// The knots of the section.
    pub(super) fn knots(&self) -> Vec<f64> {
        let spans = self.section.len() - DEGREE;
        even_knots(spans, spans)
    }

    /// The least length of a span of the section.
    fn narrowest(&self) -> f64 {
        self.knots()
            .windows(2)
            .map(|w| w[1] - w[0])
            .filter(|w| *w > 0.0)
            .fold(f64::INFINITY, geom_core::interval::min_bound)
    }

    /// The most that the stored net's partials in `u` and in `s` are off
    /// the product's: two poles' differences, over a span.
    pub(super) fn slack(&self) -> (f64, f64) {
        let by = point(self.net_sup) * Interval::integer(2 * DEGREE);
        (certified_hi(by / point(self.narrowest())), certified_hi(by))
    }

    /// The most that the stored net's first partials, and its second, are
    /// off the product's, in either parameter: a pole's difference for each.
    pub(super) fn second_slack(&self) -> (f64, f64) {
        let width = point(self.narrowest()).min(Interval::one());
        let each = Interval::integer(2 * DEGREE) / width;
        let by = point(self.net_sup);
        (certified_hi(by * each), certified_hi(by * each.powi(2)))
    }

    /// How far the frame's three vectors are from unit and square: a bound
    /// on `|RᵀR − 1|`, which bounds by how much of a length the coordinates
    /// in it err.
    pub(super) fn skew(&self) -> f64 {
        let frame = &self.of.screw.frame;
        let axes = [frame.u_ref(), frame.v_ref(), frame.axis()];
        let mut skew = Interval::zero();
        for (i, a) in axes.iter().enumerate() {
            for (j, b) in axes.iter().enumerate() {
                let one = if i == j {
                    Interval::one()
                } else {
                    Interval::zero()
                };
                skew = skew + (a.dot(*b) - one).abs();
            }
        }
        certified_hi(skew)
    }

    /// **The measures of the rectangle `[u.0, u.1] × [v.0, v.1]`** of the
    /// chart, the flux about `centre` (the world's origin where `None`).
    /// `None` for a rectangle that is not one of the chart, or where a
    /// number that it needs is not finite.
    #[must_use]
    pub fn measure(
        &self,
        u: (f64, f64),
        v: (f64, f64),
        centre: Option<Point3<Interval>>,
    ) -> Option<WallMeasure> {
        let (_, step) = self.spans();
        let end = int(self.spans) * step;
        if !(0.0 <= u.0 && u.0 < u.1 && u.1 <= 1.0 && 0.0 <= v.0 && v.0 < v.1 && v.1 <= end) {
            return None;
        }
        let frame = &self.of.screw.frame;
        let (ox, oy, oz) = frame.local(centre.unwrap_or_else(Point3::origin));
        let o = (ox, oy);
        let climb = self.climb();
        let half = point(0.5);

        // The section.
        let (mut m, mut q_run, mut line) = (zero(), zero(), Interval::zero());
        let FirstSpan {
            even,
            e,
            square,
            turning,
            square_range,
            turning_range,
            bending_range: _,
        } = self.turn();

        let (p, knots) = (DEGREE, self.knots());
        let held = points(&knots);
        for k in p..knots.len() - p - 1 {
            let (a, b) = (knots[k], knots[k + 1]);
            let (lo, hi) = (a.max(u.0), b.min(u.1));
            if lo >= hi {
                continue;
            }
            let mid = point(bracket_mid((a, b)));
            let c = piece_series(&held, k, &self.section[k - p..=k], mid);
            let d = derived(&c);
            let share = |x: f64| point(x) - mid;
            let over = (share(lo), share(hi));
            m = add(m, integral(&times(&conjugate(&c), &d), over));
            q_run = add(q_run, integral(&d, over));
            // The two squares under the area's root, at any `s`.
            let run = climb.powi(2) * square_range;
            let first: Vec<C<Interval>> = times(&conjugate(&d), &d)
                .into_iter()
                .map(|z| scale(z, run))
                .collect();
            let second: Vec<C<Interval>> = times(&conjugate(&d), &c)
                .into_iter()
                .map(|z| (mul(z, turning_range).1, Interval::zero()))
                .collect();
            line = line + length(&first, &second, over);
        }

        // The turn.
        let (from, to) = (v.0 / step, v.1 / step);
        let (mut n, mut l, mut k_sum) = (zero(), zero(), zero());
        let whole_span = (Interval::zero() - half, half);
        let read = |over: (Interval, Interval)| {
            let mut lever = vec![zero()];
            lever.extend(turning.iter().copied());
            (
                integral(&square, over),
                integral(&e, over),
                integral(&turning, over),
                integral(&lever, over),
            )
        };
        let full = read(whole_span);
        for span in 0..self.spans {
            let at = int(span);
            let (lo, hi) = (from.max(at), to.min(at + 1.0));
            if lo >= hi {
                continue;
            }
            // `at` and the middle are whole and half numbers far below
            // 2^52, so both shares are exact.
            let (s, el, t0, t1) = if lo == at && hi == at + 1.0 {
                full
            } else {
                let share = |x: f64| point(x) - point(at + 0.5);
                read((share(lo), share(hi)))
            };
            n = add(n, s);
            l = add(l, mul(el, cis(self.theta * point(at))));
            let height = climb * point(at + 0.5) - oz;
            k_sum = add(k_sum, add(scale(t0, height), scale(t1, climb)));
        }
        let flux = climb * (n.0 * m.1 - mul(conj(o), mul(q_run, l)).1) + mul(conj(m), k_sum).1;
        let along = point(to) - point(from);
        let area = line * along;

        // What the stored net is off the product by.
        let least = point(self.narrowest());
        let far = self.section.iter().map(|q| size(*q)).fold(0.0, max_bound);
        let big = |x: Interval| point(certified_hi(x));
        let off = point(self.net_sup);
        let e_far = even.iter().map(|z| size(*z)).fold(0.0, max_bound);
        let flat = point(far) * point(e_far) + off;
        let heights = [v.0, v.1].map(|v| (climb * (point(v) / point(step)) - oz).abs());
        let reach = flat + point(size(o)) + heights[0].max(heights[1]) + off;
        let (slack_u, slack_s) = self.slack();
        let (slack_u, slack_s) = (point(slack_u), point(slack_s));
        let run_u = point(steepest(&self.section, least)) * point(e_far) + slack_u;
        let run_s = point(far) * point(steepest(&even, Interval::one())) + climb.abs() + slack_s;
        let chart = (point(u.1) - point(u.0)) * along;
        let normal_off = slack_u * run_s + run_u * slack_s;
        let area_off = certified_hi(big(chart) * big(normal_off));
        let flux_off = certified_hi(big(chart) * big(off * run_u * run_s + reach * normal_off));

        // Back to the world.
        let turned = frame.u_ref().cross(frame.v_ref()).dot(frame.axis());
        let skew = self.skew();
        let stretch = point(1.0) + Interval::from_bounds(-skew, skew);
        let pad = |x: Interval, by: f64| x + Interval::from_bounds(-by, by);
        let out = WallMeasure {
            flux: pad(flux, flux_off) / turned,
            area: pad(area, area_off) / stretch,
            reach: certified_hi(reach / stretch),
        };
        let sound = |x: Interval| x.is_certified() && x.is_bounded();
        (sound(out.flux) && sound(out.area) && out.reach.is_finite()).then_some(out)
    }
}
