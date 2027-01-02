//! **A spheroid face's area where a tangent is carried.**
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
//! A scalar with no tangent does not read by the rule, which bounds no error
//! of its own: it has the closed form's value, or the certified quadrature's.
//!
//! *Not yet*: a `DualInterval`'s enclosures, of any face's rate and of the
//! area of a face with an edge aslant, hold the rule's rounding and not what
//! the rule itself misses. At the parameters' values that is under a
//! hundredth of the rounding ([`CLEAR`]). Over a box the panels are chosen at
//! its middle, and nothing bounds it
//! (`work/ovoid/a-dual-enclosure-leaves-out-what-the-spheroids-edge-rule-misses.md`).
//! What an edge's strip moves a rate by, where the edge is no section of its
//! spheroid by part of the band or leaves it as a number moves, the enclosure
//! does hold ([`Stretch::slack`]). *Not yet* what corners that part move it
//! by, which the sphere's reading leaves out
//! (`work/nearpoint/a-loop-whose-corners-part-has-a-rate-that-its-enclosure-misses.md`).

use geom::{Curve3, Surface};
use geom_core::scalar_map::Reads as _;
use geom_core::{Band, Decide, Point3, Vec3};

use super::carried::{Carried, Round};
use super::{
    OnSphere, Stretch, about_the_origin, over_the_axis, unbuilt, whole_mean, with_vertices,
};
use crate::props::loop_area::OCTET;
use crate::props::{FaceContribution, LoopEdge, PropsError};

/// **How many of its half lengths a panel is clear of the integrand's
/// nearest branch point by.** On the ellipse about a panel of half length 1
/// that reaches a point 8 off, the rule of eight nodes misses at most
/// `64/15·ρ⁻¹⁶/(1 − ρ⁻²)` of the integrand's most there, with `ρ = 8 + √63`:
/// under `3e-19` of it. The integrand goes as the three-halves power at a
/// branch point and its rate as the root, so both are finite there. Against
/// 40 nodes at 50 digits, over ratios to `1e4` either way, a rate is off by
/// `2e-19` at most, of the largest element times the panel's turn for an edge
/// that moves by the radius, and a value by `2e-21`. Measured, and not proved.
const CLEAR: f64 = 8.0;

/// The longest that half a panel is: a trigonometric form of a few turns is
/// read to its rounding over it.
const LONGEST: f64 = core::f64::consts::FRAC_PI_8;

/// The times that an edge's span is halved at most. A branch point is
/// `min(κ, 1/κ)` off the real line, which [`Branches`] tells from none to
/// some `4e7` to one. Past that a panel is halved this often toward a place
/// on the line, and read as it is.
// work-bound: construction — a panel this short is read as it is
const DEPTH: u32 = 48;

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
    let search = geom_core::work::Search::open();
    while let Some((i, depth)) = panels.pop() {
        search.round();
        let n = 1_u64 << depth;
        #[allow(clippy::cast_precision_loss)]
        let step = (to - from) / n as f64;
        #[allow(clippy::cast_precision_loss)]
        let middle = from + step * (i as f64 + 0.5);
        if depth < DEPTH && !branches.clear(middle, 0.5 * step.abs()) {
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

impl<T: Decide> Stretch<T> {
    /// **Every edge as the plane section that it is**, whatever iso circle it
    /// is decided to be: the circle that its rates are read on.
    pub(super) fn sections(
        self,
        loops: &[&[LoopEdge<T>]],
    ) -> Result<Vec<Vec<Carried<T>>>, PropsError> {
        let section = |e: &LoopEdge<T>| {
            let image = self.image(e.carrier.conic().ok_or_else(unbuilt)?);
            // A parallel's own radius rounds once. Its image's is read off
            // semi-diameters that hold the lean its plane rounds to, whose
            // rate the ratio's square multiplies.
            let radius = match &e.carrier {
                Curve3::Circle(circle) => circle.radius() / self.radius.get(),
                _ => image.radius(),
            };
            let round = Round::of(&image, self.center, radius);
            self.read_as(e, &image, &round, T::zero())
        };
        let each = |lp: &&[LoopEdge<T>]| with_vertices(lp).iter().map(section).collect();
        loops.iter().map(each).collect()
    }
}

impl<T: Decide> OnSphere<T> {
    /// **The face's flux about its anchor and its area by the rule**, which
    /// reads `∫ω` over each edge's own circle.
    pub(super) fn by_the_rule(
        &self,
        region: &super::super::SphereRegion<T>,
        sense: crate::FaceSense,
    ) -> [T; 2] {
        let by = self.by;
        let ratio = by.ratio();
        let whole = whole_mean(ratio);
        let edges = self.loops.iter().flatten().zip(&self.rounds);
        let sum = edges.fold(self.joins(region).sum, |sum, (e, round)| {
            let read = along((ratio, whole), by.axis.get(), round, (e.t0, e.t1));
            if e.forward { sum + read } else { sum - read }
        });
        let slack = self.slack();
        let area = self.area_less(region, (whole, sum), &slack, sense);
        [ratio * region.shape_term + slack.flux, area]
    }
}

/// **The flux about the world origin and the area of a face with an edge
/// aslant, by the rule.**
///
/// Whether each edge is on the spheroid is decided on the values, as the
/// certified quadrature decides it.
pub(super) fn face<T: Decide>(
    by: Stretch<T>,
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    held: &[Point3<T>],
    sense: crate::FaceSense,
    band: Band,
) -> Result<FaceContribution<T>, PropsError> {
    let unread = || PropsError::QuadratureUnsupported {
        what: "a spheroid face with a number that has no bracket",
    };
    let Some(Surface::Spheroid { frame, radii }) = surface.structure_brackets() else {
        return Err(unread());
    };
    let held_on = Stretch::of(frame, radii);
    for lp in loops {
        by.closed(lp, band)?;
        for e in *lp {
            held_on.section(&e.structure_brackets().ok_or_else(unread)?, band)?;
        }
    }
    let on = by.on_sphere(by.sections(loops)?, held);
    let region = on.region(sense, band)?;
    on.held_apart(&region, None, band)?;
    let [bulk, area] = on.by_the_rule(&region, sense);
    Ok(FaceContribution {
        flux: about_the_origin(loops)? + bulk,
        area,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use geom::Frame;
    use geom_core::{Dual64, Real};

    /// **The rule's own error is under the rounding, in a value and in every
    /// rate**: arcs whose panels are as long as [`Branches::clear`] lets them
    /// be, against the same arcs in 64 pieces, on circles that pass the
    /// equator or a pole by the ratio's own share.
    ///
    /// Mutant: [`CLEAR`] at 2. At 4 the error is under an `f64`'s rounding
    /// too, so no row here tells it from 8.
    #[test]
    fn a_panel_misses_less_than_its_rounding() {
        let read = |ratio: f64, (lean, height): (f64, f64), (t0, t1): (f64, f64), by: usize| {
            let of = |i: usize, x: f64| {
                if i == by {
                    Dual64::variable(x)
                } else {
                    Dual64::constant(x)
                }
            };
            let (ratio, lean, height) = (of(0, ratio), of(1, lean), of(2, height));
            let (t0, t1) = (of(3, t0), of(4, t1));
            let (zero, (sin, cos)) = (Dual64::zero(), lean.sin_cos());
            #[allow(clippy::disallowed_methods)]
            let frame = Frame::new(
                Point3::origin(),
                Vec3::new(sin, zero, cos),
                Vec3::new(cos, zero, -sin),
            );
            let radius = (Dual64::one() - height.powi(2)).sqrt();
            let round = Round {
                height,
                radius,
                ..Round::great_about(frame)
            };
            let whole = (ratio, whole_mean(ratio));
            let along = |span| along(whole, Vec3::unit_z(), &round, span);
            let pieces = (0..64_u32).fold(zero, |sum, i| {
                let at = |i| Dual64::station(t0, t1, i, 64_u32);
                sum + along((at(i), at(i + 1)))
            });
            (along((t0, t1)), pieces)
        };
        for (ratio, near) in [(0.02, 0.02), (50.0, 0.02)] {
            for lean in [near, 1.2] {
                for height in [0.0, 0.5] {
                    for (t0, t1) in [(0.0, 0.7), (1.3, 1.9)] {
                        for by in [1, 2, 3] {
                            let (got, want) = read(ratio, (lean, height), (t0, t1), by);
                            let size = f64::max(ratio, 1.0) * (t1 - t0);
                            let off = (got.value - want.value, got.deriv - want.deriv);
                            assert!(
                                off.0.abs().max(off.1.abs()) <= 1e-14 * size,
                                "{ratio} {lean} {height} {t0}, number {by}: {off:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}
