//! **An edge aslant on a spheroid, in the face's area**: the integral over
//! a circle's arc of the form that a spheroid's area adds to its sphere's.
//!
//! On the unit sphere, with `s` the sine of the latitude and `κ = c/a`, the
//! spheroid's area element is `w(s) = √(κ² + (1 − κ²)s²)` times the
//! sphere's `dφ∧ds`. With `W(s) = ∫₀ˢ w` and `M = W(1)`, the form
//! `ω = (W(s) − M·s) dφ` is smooth on the whole sphere, `W(s) − M·s` being
//! zero at both poles, and the area over `a²` is `M` times the sphere
//! face's less the sum over its edges of `∫ω`. Along a circle
//! `ω = G(s)·q dt`, where `q = x·y′ − y·x′` is a trigonometric line in `t`
//! as `s` is, and `G(s) = (W(s) − M·s)/(1 − s²)` is odd and
//!
//! ```text
//! G(s) = (M − m(s))/(1 + s)
//! ```
//!
//! with `m(s)` the mean of `w` over `[s, 1]`. That is read by roots and
//! rational steps ([`mean_to_the_pole`]), and nothing is divided by
//! `1 − s²`.
//!
//! The rule is [`super::series`]'s: Taylor jets of seventeen coefficients at
//! a panel's middle, the last taken over the whole panel, and a panel
//! halved until that remainder is of the integrand's rounding.

use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;

use crate::props::bracket::{mid, pt};
use crate::props::taylor::{Jet, moments, on_a_piece};
use crate::props::trig::{rotate, spread_cos, spread_sin, trig_at};

/// The Taylor coefficients carried, the remainder's last.
// work-bound: unspendable — no loop: the coefficients of a jet
const CARRIED: usize = 17;

type Jets = Jet<CARRIED>;

/// `at + cos·(cos t) + sin·(sin t)`.
#[derive(Clone, Copy, Debug)]
pub(in crate::props) struct Wave {
    pub(in crate::props) at: Interval,
    pub(in crate::props) cos: Interval,
    pub(in crate::props) sin: Interval,
}

impl Wave {
    /// Its jet where the circle's `(cos t, sin t)` is this.
    fn jet(&self, (c, s): (Interval, Interval)) -> Jets {
        let (mut value, mut slope) = (self.cos * c + self.sin * s, self.sin * c - self.cos * s);
        let mut over = Interval::one();
        Jet(core::array::from_fn(|k| {
            if k > 0 {
                #[allow(clippy::cast_precision_loss)]
                let by = pt(k as f64);
                over = over / by;
                (value, slope) = (slope, -value);
            }
            let term = value * over;
            if k == 0 { self.at + term } else { term }
        }))
    }
}

/// The sine up to which `G` is read by dividing by `1 − s²`, and past which
/// by the mean ([`beside_pole`]), at some three times the cost.
const CLEAR_OF_THE_POLES: f64 = 0.875;

/// The powers of `x` that `B`'s series keeps beside a pole ([`beside_pole`]):
/// what is left out is under `1e-16` there.
// work-bound: unspendable — every term is summed
const TERMS: u16 = 13;

/// `w²` at the sine `s`.
fn stretch_sq(ratio: Interval, s: Jets) -> Jets {
    let bend = (pt(1.0) - ratio) * (pt(1.0) + ratio);
    Jet::cst(ratio.sqr()).add(s.sqr().scale(bend))
}

/// `m(s)` at one place, by `curved::spheroid::mean_stretch`.
fn mean_to_the_pole(ratio: Interval, s: Interval) -> Interval {
    let one = pt(1.0);
    let cos = (one - s.sqr()).sqrt();
    crate::props::curved::spheroid_mean_stretch(ratio, (s, cos), (one, pt(0.0)))
}

/// **`m(s)` beside the pole**, as a jet, and how far from it the terms left
/// out leave it over the panel.
///
/// `mean_stretch`'s form at the pole, where `w` is 1: with `r = 1 − s` and
/// `x = (1 − κ²)·r²/(1 + w)²`,
///
/// ```text
/// m = ( w² + 1 + w + s + κ²·r + 2κ²·x·B(x) ) / 2(1 + w),   B(x) = Σ xⁿ/(2n + 3)
/// ```
///
/// There `|x| ≤ r/(1 + s)`, so `1/15` where `s ≥ 7/8`: an oblate one's is at
/// most `r²`, and a prolate one's `(κ² − 1)·r²/w²`, where `w²` is at least
/// `(κ² − 1)·r·(1 + s)`. So `B` is summed as it stands. A panel over which `x` is not known
/// to lie within a half has no answer, and is halved.
fn beside_pole(ratio: Interval, s: Jets) -> (Jets, Interval) {
    let one = Jets::cst(pt(1.0));
    let square = ratio.sqr();
    let rise = one.sub(s);
    let w_sq = stretch_sq(ratio, s);
    let w = w_sq.sqrt();
    let inv = one.add(w).recip();
    let bend = (pt(1.0) - ratio) * (pt(1.0) + ratio);
    let x = rise.mul(inv).sqr().scale(bend);
    let b = (0..TERMS).rev().fold(Jets::cst(pt(0.0)), |sum, n| {
        sum.mul(x)
            .add(Jets::cst(pt(1.0) / pt(f64::from(2 * n + 3))))
    });
    let m = w_sq
        .add(one)
        .add(w)
        .add(s)
        .add(rise.scale(square))
        .add(x.mul(b).scale(pt(2.0) * square))
        .mul(inv)
        .scale(pt(0.5));
    let size = x.0[0].mag();
    if !(x.0[0].is_certified() && size <= 0.5) {
        return (Jets::cst(Interval::refused()), Interval::refused());
    }
    let size = pt(size);
    let left = size.powi(i32::from(TERMS) + 1) / (pt(f64::from(2 * TERMS + 3)) * (pt(1.0) - size))
        * square
        * inv.0[0];
    (m, left)
}

/// `G` (module docs) as a jet, and how far from it the terms left out leave
/// it over the panel. It is odd: read on the northern side, where every
/// sum of the mean's is of positive terms.
fn kernel(ratio: Interval, whole: Interval, s: Jets) -> (Jets, Interval) {
    let less = pt(-1.0);
    if mid(s.0[0]) < 0.0 {
        let (g, left) = north(ratio, whole, s.scale(less));
        (g.scale(less), left)
    } else {
        north(ratio, whole, s)
    }
}

/// `G` where the panel's middle is north of the equator.
fn north(ratio: Interval, whole: Interval, s: Jets) -> (Jets, Interval) {
    let one = Jets::cst(pt(1.0));
    if s.0[0].mag() > CLEAR_OF_THE_POLES {
        let (mean, left) = beside_pole(ratio, s);
        let by = one.add(s).recip();
        return (Jets::cst(whole).sub(mean).mul(by), left * by.0[0]);
    }
    // `W` is `M` less its rise to the pole at the panel, and its derivative
    // is `w·s′`.
    let rate = stretch_sq(ratio, s).sqrt();
    let mut area = Jets::cst(whole - (pt(1.0) - s.0[0]) * mean_to_the_pole(ratio, s.0[0]));
    for k in 1..CARRIED {
        // `(w·s′)` at `k − 1`, over `k`.
        let sum = (1..=k).fold(Interval::zero(), |sum, i| {
            #[allow(clippy::cast_precision_loss)]
            let by = pt(i as f64);
            sum + rate.0[k - i] * (s.0[i] * by)
        });
        #[allow(clippy::cast_precision_loss)]
        let by = pt(k as f64);
        area.0[k] = sum / by;
    }
    let g = area.sub(s.scale(whole)).mul(one.sub(s.sqr()).recip());
    (g, pt(0.0))
}

/// `∫ω` over `[t0, t1]` and the panels it read.
pub(in crate::props) fn integral(
    ratio: Interval,
    height: &Wave,
    sweep: &Wave,
    (t0, t1): (f64, f64),
    settle: f64,
    most: usize,
) -> Option<(Interval, usize)> {
    let whole = mean_to_the_pole(ratio, pt(0.0));
    let base = (Interval::one(), Interval::zero());
    let at = |trig| {
        let (g, left) = kernel(ratio, whole, height.jet(trig));
        let q = sweep.jet(trig);
        (g.mul(q), (left * q.0[0]).mag())
    };
    let mut open = vec![(t0, t1)];
    let (mut total, mut read) = (Interval::zero(), 0);
    while let Some((p, q)) = open.pop() {
        if read == most {
            return None;
        }
        read += 1;
        let x = geom::bracket_mid((p, q));
        let (ri, le) = (pt(q) - pt(x), pt(p) - pt(x));
        let h = ri.mag().max(le.mag());
        let node = trig_at(base, x);
        let over = rotate(node.0, node.1, spread_cos(h), spread_sin(h));
        let ((node, _), (over, left)) = (at(node), at(over));
        let (value, rest) = on_a_piece(&node, &over, &moments::<CARRIED>(ri, le));
        let rest = rest + pt(left) * (ri - le) * Interval::from_bounds(-1.0, 1.0);
        if rest.is_certified() && value.is_certified() && rest.width() <= settle * (q - p) {
            total = total + value + rest;
        } else {
            open.extend([(p, x), (x, q)]);
        }
    }
    total.is_certified().then_some((total, read))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;

    /// The unit sphere's circle at `d` from its centre, its axis turned by
    /// `tilt` from the polar one: its height and its sweep.
    fn circle(tilt: f64, d: f64) -> (Wave, Wave) {
        let (ct, st) = trig_at((pt(1.0), pt(0.0)), tilt);
        let r_sq = pt(1.0) - pt(d).sqr();
        let r = r_sq.sqrt();
        let wave = |at, cos| Wave {
            at,
            cos,
            sin: pt(0.0),
        };
        (wave(pt(d) * ct, -(r * st)), wave(r_sq * ct, pt(d) * r * st))
    }

    /// **The integral over a whole circle aslant, against an independent
    /// one**: `W` by its arcsine and its area hyperbolic sine, and the
    /// integral by mpmath's quadrature at 20 digits, to 100:1 both ways.
    #[test]
    fn a_circle_aslant_reads_its_integral() {
        for (tilt, d, ratio, want) in [
            (0.7, 0.3, 1.5, 0.10749756465322367),
            (0.7, 0.3, 10.0, 1.680713222584476),
            (0.7, 0.3, 100.0, 17.216277982765803),
            (0.7, 0.3, 0.1, -0.1607556446474694),
            (0.7, 0.3, 0.01, -0.16420545221229654),
            (0.3, 0.95, 1.5, 0.08460378841999971),
            (0.3, 0.95, 10.0, 1.37862481195557),
            (0.3, 0.95, 100.0, 14.200058502284799),
            (0.3, 0.95, 0.1, -0.13104735420995683),
            (0.3, 0.95, 0.01, -0.13546403158610967),
            (1.2, 0.2, 1.5, -0.05828688676377688),
            (1.2, 0.2, 10.0, -0.8136846361497364),
            (1.2, 0.2, 100.0, -8.227043985959364),
            (1.2, 0.2, 0.1, 0.10827915762054738),
            (1.2, 0.2, 0.01, 0.11297976809524284),
            (0.8, 0.717, 1.5, 0.07899592100831247),
            (0.8, 0.717, 10.0, 1.1348210066140771),
            (0.8, 0.717, 100.0, 11.557329420851186),
            (0.8, 0.717, 0.1, -0.16367499735953847),
            (0.8, 0.717, 0.01, -0.17420517719751902),
        ] {
            let (height, sweep) = circle(tilt, d);
            let size = f64::max(ratio, 1.0);
            let (got, _) = integral(
                pt(ratio),
                &height,
                &sweep,
                (0.0, core::f64::consts::TAU),
                1e-14 * size,
                400,
            )
            .unwrap();
            let miss = (got.lo() - want).max(want - got.hi());
            assert!(miss <= 4e-15 * size, "{tilt} {d} {ratio}: {got:?}, {want}");
            assert!(got.width() <= 4e-13 * size, "{tilt} {d} {ratio}: {got:?}");
        }
    }
}
