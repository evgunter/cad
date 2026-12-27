//! **A spheroid face's area where a tangent is carried** ([`EdgeRule`]).
//!
//! The area is `M` times the sphere face's less `∫ω` over the edges
//! ([`IsoFace::over_the_poles`](super::IsoFace)). The closed form reads that
//! integral for the iso circle an edge is decided to be: nothing along a
//! meridian, and along a parallel the turn times one number. Those are its
//! values. They are not its rates where a parameter turns the edge's plane
//! or moves it off the centre, since the edge is that circle at the
//! parameter's value and not beside it. A meridian's rate then is its tilt's
//! times `∫G dt`.
//!
//! So a dual reads `∫ω` over the circle that the edge itself is carried back
//! to ([`super::carried`]), by a rule whose nodes move with the edge's ends
//! and whose integrand is formed at the dual. The rule's rate is the rule of
//! the rate. One rule reads every edge, and one aslant the same, whose value
//! it is too.
//!
//! *The rule's error is not in an enclosure's rate* (`Real::left_out`): it
//! is under the reading's rounding ([`CLEAR`]), and a dual certifies nothing
//! (DUAL-DESIGN DL1).

use geom::Surface;
use geom_core::scalar_map::Reads as _;
use geom_core::{Band, Decide, Dual, Interval, Point3, Sym, Vec3};

use super::aslant::reads_by_quadrature;
use super::carried::{Carried, Round};
use super::{OnSphere, Stretch, over_the_axis, whole_mean, with_vertices};
use crate::props::loop_area::OCTET;
use crate::props::{FaceContribution, LoopEdge, PropsError};

mod sealed {
    pub trait Sealed {}
}

/// **Who reads a spheroid's edges by the rule** (the module docs): a scalar
/// that carries a tangent, and no other. One that certifies has the closed
/// form's own value, and the certified quadrature for an edge that has no
/// closed form, so it never calls either closure.
pub trait EdgeRule: Decide + sealed::Sealed {
    /// `closed`, its value bit for bit, with the tangent of the same area
    /// read by the rule.
    #[must_use]
    fn with_the_rate_of(closed: Self, rule: impl FnOnce() -> Self) -> Self;

    /// What `rule` reads, and `None` where the scalar has a certified lane
    /// to be read by.
    fn with_no_lane<R>(rule: impl FnOnce() -> R) -> Option<R>;
}

macro_rules! certifies {
    ($scalar:ty $(, $base:ident)?) => {
        impl $(<$base>)? sealed::Sealed for $scalar {}
        impl $(<$base>)? EdgeRule for $scalar
        where
            Self: geom_core::Certifies,
        {
            fn with_the_rate_of(closed: Self, _rule: impl FnOnce() -> Self) -> Self {
                closed
            }

            fn with_no_lane<R>(_rule: impl FnOnce() -> R) -> Option<R> {
                None
            }
        }
    };
}

certifies!(f64);
certifies!(Interval);
#[cfg(feature = "probe")]
certifies!(geom_core::Probe);
certifies!(Sym<B>, B);

impl<B, D> sealed::Sealed for Dual<B, D> {}

impl<B, D> EdgeRule for Dual<B, D>
where
    Self: Decide,
{
    fn with_the_rate_of(closed: Self, rule: impl FnOnce() -> Self) -> Self {
        // Its number moves as the area that the rule reads: the closed form
        // is that area's at the value alone, and reads an edge that turns
        // off its iso circle as it was.
        Self {
            value: closed.value,
            deriv: rule().deriv,
        }
    }

    fn with_no_lane<R>(rule: impl FnOnce() -> R) -> Option<R> {
        Some(rule())
    }
}

/// **How many of its half lengths a panel is clear of the integrand's
/// nearest branch point by.** On the ellipse about a panel of half length 1
/// that reaches a point 8 off, the rule of eight nodes misses at most
/// `64/15·ρ⁻¹⁶` of the integrand's most there, with `ρ = 8 + √63`: under
/// `3e-19` of it. A rate's branch is two orders steeper, and this leaves it
/// under the rounding still.
const CLEAR: f64 = 8.0;

/// The longest that half a panel is: a trigonometric form of a few turns is
/// read to its rounding over it.
const LONGEST: f64 = core::f64::consts::FRAC_PI_8;

/// The times that an edge's span is halved at most. A branch point is
/// `min(κ, 1/κ)` off the real line, so this many are short of it only past
/// `1e14` to one, where a panel is read as it is.
// work-bound: construction — a panel this short is read as it is
const HALVINGS: u32 = 48;

/// The number that a place on an edge is chosen by.
fn place<T: Decide>(x: T) -> f64 {
    x.middle().unwrap_or(f64::NAN)
}

/// **Where `w` branches along a circle**: `w² = κ² + (1 − κ²)·s²` is zero at
/// `s = ±κ/√(κ² − 1)`, past the poles on a prolate spheroid and off the real
/// line on an oblate one. The sine along the circle is `at + reach·cos(t −
/// top)`, so in `t` they are where a cosine is a number `z`: `±x ± iy` from
/// `top`, with `cosh y` and `cos x` half the sum and half the difference of
/// `z`'s distances from `−1` and `1`.
struct Branches {
    /// The real part, and how far off the real line.
    at: [(f64, f64); 4],
}

impl Branches {
    fn of(ratio: f64, (at, cos, sin): (f64, f64, f64)) -> Self {
        let bend = (ratio - 1.0) * (ratio + 1.0);
        let pole = ratio / bend.abs().sqrt();
        // atan2: chart — the turn at which a circle's sine is greatest, at
        // the f64 that a panel's length is chosen by
        let (reach, top) = (libm::hypot(cos, sin), geom_core::Real::atan2(sin, cos));
        let of = |sign: f64| {
            let (re, im) = if bend > 0.0 {
                ((sign * pole - at) / reach, 0.0)
            } else {
                (-at / reach, pole / reach)
            };
            let (far, near) = (libm::hypot(re + 1.0, im), libm::hypot(re - 1.0, im));
            let (sum, less) = (0.5 * (far + near), 0.5 * (far - near));
            (
                geom_core::Real::acos(less.clamp(-1.0, 1.0)),
                libm::acosh(sum.max(1.0)),
            )
        };
        let ((x0, y0), (x1, y1)) = (of(1.0), of(-1.0));
        Self {
            at: [
                (top + x0, y0),
                (top - x0, y0),
                (top + x1, y1),
                (top - x1, y1),
            ],
        }
    }

    /// Whether a panel about `x` of half length `h` is short enough to be
    /// read. A round spheroid and a parallel have no branch, whose place is
    /// no number.
    fn clear(&self, x: f64, h: f64) -> bool {
        // period: angle — an angle by construction at f64, where a panel's
        // length is chosen and no value is read
        let turn = core::f64::consts::TAU;
        h <= LONGEST
            && !self.at.iter().any(|&(re, im)| {
                let off = (x - re) - turn * ((x - re) / turn).round();
                libm::hypot(off, im) < CLEAR * h
            })
    }
}

/// **`∫ω` along an arc of `round`** over `[t0, t1]`, `axis` the spheroid's.
///
/// At a point `p` of the circle over `a`, with `p′` its rate, `ω = G(s)·(p ×
/// p′)·k`, `s` the point's height ([`over_the_axis`]). Its squared cosine is
/// read off `p × k` and not off `1 − s²`, so it keeps its digits by a pole.
fn along<T: Decide>(
    (ratio, whole): (T, T),
    axis: Vec3<T>,
    round: &Round<T>,
    (t0, t1): (T, T),
) -> T {
    let (up, x, y) = (
        round.frame.axis() * round.height,
        round.frame.u_ref() * round.radius,
        round.frame.v_ref() * round.radius,
    );
    let half = T::lit(geom_core::lit!(0.5));
    let form = |t: T| {
        let (sin, cos) = t.sin_cos();
        let p = up + x * cos + y * sin;
        let rate = y * cos - x * sin;
        over_the_axis(ratio, whole, p.dot(axis), p.cross(axis).norm_squared())
            * p.cross(rate).dot(axis)
    };
    let heights = (up.dot(axis), x.dot(axis), y.dot(axis));
    let branches = Branches::of(
        place(ratio),
        (place(heights.0), place(heights.1), place(heights.2)),
    );
    let (from, to) = (place(t0), place(t1));
    let mut sum = T::zero();
    let mut panels = vec![(0_u64, 0_u32)];
    while let Some((i, depth)) = panels.pop() {
        let n = 1_u64 << depth;
        #[allow(clippy::cast_precision_loss)]
        let step = (to - from) / n as f64;
        #[allow(clippy::cast_precision_loss)]
        let middle = from + step * (i as f64 + 0.5);
        if depth < HALVINGS && !branches.clear(middle, 0.5 * step.abs()) {
            panels.extend([(2 * i + 1, depth + 1), (2 * i, depth + 1)]);
            continue;
        }
        let (p, q) = (T::station(t0, t1, i, n), T::station(t0, t1, i + 1, n));
        let (mid, long) = ((p + q) * half, (q - p) * half);
        let read = OCTET
            .nodes::<T>()
            .fold(T::zero(), |sum, (x, by)| sum + form(mid + long * x) * by);
        sum = sum + read * long;
    }
    sum
}

impl<T: Decide> OnSphere<T> {
    /// **The face's area by the rule**: `M` times the sphere face's less
    /// `∫ω` over each edge's own circle and over the joins.
    pub(super) fn by_the_rule(
        &self,
        region: &super::super::SphereRegion<T>,
        sense: crate::FaceSense,
    ) -> T {
        let by = self.by;
        let ratio = by.ratio();
        let whole = whole_mean(ratio);
        let edges = self.loops.iter().flatten().zip(&self.rounds);
        let sum = edges.fold(self.joins(region).sum, |sum, (e, round)| {
            let read = along((ratio, whole), by.axis.get(), round, (e.t0, e.t1));
            if e.forward { sum + read } else { sum - read }
        });
        whole * region.area - by.radius.get().powi(2) * sense.signed(sum)
    }
}

/// **The flux about the world origin and the area of a spheroid face with an
/// edge aslant, by the rule**; `None` where the closed form reads it.
///
/// Whether each edge is on the spheroid is decided on the values, as the
/// certified quadrature decides it.
pub(in crate::props) fn face<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    sense: crate::FaceSense,
    band: Band,
) -> Option<Result<FaceContribution<T>, PropsError>> {
    let Surface::Spheroid { frame, radii } = *surface else {
        return None;
    };
    if !reads_by_quadrature(surface, loops.iter().copied().flatten(), band) {
        return None;
    }
    let by = Stretch::of(frame, radii);
    let unread = || PropsError::QuadratureUnsupported {
        what: "a spheroid face with a number that has no bracket",
    };
    let read = || {
        let on = surface.structure_brackets().ok_or_else(unread)?;
        let Surface::Spheroid { frame, radii } = on else {
            return Err(unread());
        };
        let on = Stretch::of(frame, radii);
        let mut carried = Vec::with_capacity(loops.len());
        for lp in loops {
            by.closed(lp, band)?;
            let edges = with_vertices(lp);
            let images: Result<Vec<Carried<T>>, _> = edges
                .iter()
                .map(|e| {
                    on.section(&e.structure_brackets().ok_or_else(unread)?, band)?;
                    let conic = e.carrier.conic().ok_or_else(super::unbuilt)?;
                    let image = by.image(conic);
                    let round = Round::of(&image, by.center, image.radius());
                    by.read_as(e, &round, T::zero())
                })
                .collect();
            carried.push(images?);
        }
        let on = by.on_sphere(carried, held);
        let region = on.region(sense, band)?;
        on.measured(&region, loops, None, band, || {
            on.by_the_rule(&region, sense)
        })
    };
    Some(read())
}
