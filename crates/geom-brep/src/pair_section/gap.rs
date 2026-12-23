//! **The critical gap of a torus pair** (module docs of
//! [`super`], the torus poses): whether the two surfaces are tangent,
//! read on their spines by a certified sweep of the torus's core angle.
//! It serves the pairs whose critical values have no closed form, a
//! cylinder's, a cone's or a torus's partner; a sphere's spine is a
//! point, whose critical values against a core circle are its two
//! meridian distances ([`super::torus`]).
//!
//! It decides whether the pair is tangent and where, and says nothing of
//! whether a given curve on both surfaces runs along the tangency within
//! ε.
//!
//! # Offset duality
//!
//! A cylinder and a torus are each the points at distance `ρ` from a
//! spine: a line, a core circle. Two such surfaces are tangent exactly
//! where a critical value of the distance between a point of one spine
//! and a point of the other equals `ρ₁ + ρ₂` or `|ρ₁ − ρ₂|`: at a common
//! point the normal of each passes through its spine's nearest point, so
//! the two feet and the point are collinear, which is the critical-point
//! condition of the spine distance. The gap is how far the critical
//! values stand from those two levels.
//!
//! A cone is its own spine, at distance zero, so its levels are both the
//! torus's `r`. Its distance from a point `p` off its axis is critical at
//! the feet on the two lines of the double cone in `p`'s meridian plane
//! through the axis, at signed distances `g± = ρ cos α ∓ h sin α` (`ρ`
//! and `h` the point's distance from the axis and station along it from
//! the apex), each line whole and lying on the double cone, so every
//! foot is on the surface, the apex's included; `|g±|` is the spine
//! distance of each branch. Where the core crosses the cone's axis every
//! generator is a foot, and `D` has a kink, as for a circle's axis.
//!
//! The first spine is the torus's core circle, swept by its angle `φ`.
//! At each point `p(φ)` the spine distance is critical along the second
//! spine at its foot (the line's foot, or the circle's nearest and
//! farthest points in `p`'s meridian half-plane), so its critical values
//! are those of the one-variable functions `D(φ) = |p(φ) − q(φ)|`, one
//! per branch of the foot, at their critical points. The circle's feet
//! are unique off its axis; where the core crosses that axis every point
//! of the circle is a foot, `D` has a kink, and a critical value can sit
//! on the kink itself.
//!
//! # The sweep
//!
//! The turn is cut into cells. On a cell of half-width `w` about `m`,
//! `D` moves by at most `R·w` (the spine distance is 1-Lipschitz in
//! space and `p` moves at the core's speed `R`, kinks included). The
//! squared distance `G = D²` is smooth off the kinks (a line's is a
//! trigonometric polynomial, a circle's `|w|² ∓ 2R₂ρ + R₂²` with `ρ` the
//! distance from its axis, a cone's `(ρ cos α ∓ h sin α)²`), so its slope over the cell is bounded by
//! Taylor's theorem: `G′(m)` and `G″(m)` read at the point, and a bound
//! on `|G‴|` over the cell from `|p′| = |p″| = |p‴| = R` (and, for the
//! circle and the cone, `ρ` bounded below over the cell, the kink's distance). A cell
//! clears when every branch either
//!
//! - stands past the band from both levels over the whole cell
//!   (`|D(m) − L| − R·w` definitely positive, or, where `G` is smooth,
//!   the range of `D` its Taylor bound gives clear of both levels), or
//! - is smooth on it and monotone, so it holds no critical point:
//!   `G′ = 2D·D′` vanishes at every critical point of the spine
//!   distance, its zeros included.
//!
//! Every cell clearing is a certified [`Gap::Transverse`]: a critical
//! point of the spine distance lies in some cell, where neither test can
//! pass unless its value stands past the band.
//!
//! # The scale of each margin
//!
//! Every margin is a length, and carries the rounding of the reading it
//! is made of ([`Reading`]):
//!
//! - a value test reads `D` against a level, metres of spine distance,
//!   less `D`'s rounding;
//! - a slope test first certifies the sign of `G′`: `|G′|`, or the
//!   monotone test's Taylor lower bound over the cell, `|G′(m)| −
//!   |G″(m)|·w − |G‴|·w²/2`, is shrunk toward zero by the rounding of
//!   `G′` and `G″`. A `G′` within its own rounding of zero reads no sign
//!   at all, however small `D` is, so no rounding is ever divided by
//!   `D`. What is left is a certified lower bound on `|G′| = 2D·|D′|`,
//!   and over `2D_hi`, `D_hi` the most `D` reaches, a certified lower
//!   bound on `|D′| = R·sin θ`, `θ` the angle between the core's tangent
//!   and the offset `p − q` (`G′ = 2(p − q)·p′`, the foot's own
//!   variation dropping out, the envelope theorem). That sine levered by
//!   the core radius is the band's reading (D4's `θ·r`): how far turning
//!   the core by the angle moves it.
//!
//! [`Gap::Tangent`] is decided two ways, each a critical value within
//! the zero band of a level:
//!
//! - **a turn**: on a smooth window `D′` reads definitely negative at one
//!   end and definitely positive at the other (or the reverse), so a
//!   critical point lies inside, and the window's bound on `|D − L|`,
//!   `G`'s Taylor bound about the turn read back through `√`, is decided
//!   `Zero`. The window is centred where `G′` changes sign, found by
//!   bisection across the open cell padded by half its width each side
//!   (a turn on a cut lies inside both neighbours' reach), and shrunk by
//!   halves until its bound fits the band;
//! - **the least distance**: the spine distance's global minimum is
//!   always a critical value, and no larger than `D` anywhere, so `D(m)`
//!   and the level `|ρ₁ − ρ₂|` both within the zero band decide it. This
//!   is the tube-circle tangency (equal minor radii, cores touching),
//!   where `D′` reads no sign.
//!
//! The margin a `Zero` reports is the bound on the gap that was decided:
//! the window's `|D − L|` bound, or `max(D(m), |ρ₁ − ρ₂|)`, which bounds
//! `|D_min − |ρ₁ − ρ₂||` from above since `0 ≤ D_min ≤ D(m)`. The gap
//! itself is not known closer than that.
//!
//! A critical value on a kink is never read by a turn (no window about
//! it is smooth), and reads `Zero` only where it is the least distance
//! and the level is `|ρ₁ − ρ₂|`: any other tangency on a kink escalates.
//!
//! Any other cell is split, down to a floor where it stands within a
//! quarter band of the core, or until the cell budget is spent: there it
//! escalates on its reading of the gap ([`Sweep::floor_refusal`]). Below
//! the budget a Zero found anywhere outranks an escalation found
//! elsewhere, since a floor cell's escalation is held while the walk
//! goes on; the cell that spends the budget escalates at once, on the
//! held escalation if there is one, without reading the cells left.

pub(crate) use crate::rows::GapRows;
use geom::Conic as _;
use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::decision::Escalation;
use geom_core::k_stats::{decide, decide_reported, gate_rejection, straddle};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Point3, Real, Rounded, Sign, SizedPass, Vec3,
    rounding_charge,
};

use crate::piece::{Side, Taylor, sign_change};
use geom_core::ladder::{Answering, Climb, Rung, climb};

geom_core::decisions! {
    /// What the critical gap's sweep reads of its derivative.
    pub enum GapSweepRead {
        /// The derivative's slope keeps one sign.
        TurnSlope,
    }
}

/// The cells the first cut makes of the turn.
const GAP_START: usize = 32;
/// The most cells one sweep reads before it escalates.
const GAP_CELLS: usize = 1 << 14;
/// The window sizes a turn is tried at, each half the last.
const GAP_WINDOWS: u32 = 32;

/// **A torus's core circle**, swept by its angle, on the torus's own
/// frame, whose basis is unit and square.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Core<T: Real> {
    pub(crate) circle: geom::Circle<T>,
}

impl<T: Real> Core<T> {
    /// The core of radius `R` of the torus placed at `frame`, on that
    /// frame: its axes are unit and square already. `R` is a size (a
    /// ring's, [`geom::RingTorus::major`]).
    pub(crate) fn of(frame: &geom::Frame<T>, radius: geom_core::Size<T>) -> Self {
        Self {
            circle: geom::Circle::new(*frame, radius),
        }
    }

    pub(crate) fn point(self, phi: T) -> Point3<T> {
        self.circle.point_at(phi)
    }

    fn velocity(self, phi: T) -> Vec3<T> {
        self.circle.derivative_at(phi)
    }
}

/// **The partner's spine**: the set the partner stands at a constant
/// distance from. Axes are unit.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Spine<T: Real> {
    /// A cylinder's axis.
    Line(geom::Line<T>),
    /// A torus's core circle.
    Circle {
        /// The circle's axis line, through its centre.
        axis: geom::Line<T>,
        radius: T,
    },
    /// A double cone, its own spine: the axis line through the apex, and
    /// the half-angle's cosine and sine.
    Cone {
        /// The axis line, through the apex.
        axis: geom::Line<T>,
        /// `cos α`.
        cos: T,
        /// `sin α`.
        sin: T,
    },
}

impl<T: Real> Spine<T> {
    /// The spine's anchor and the most its points stand from it in a
    /// reading: what the reading's coordinates are made of.
    fn anchor(self) -> (Point3<T>, T) {
        match self {
            Self::Line(line) | Self::Cone { axis: line, .. } => (line.origin, T::zero()),
            Self::Circle { axis, radius } => (axis.origin, radius),
        }
    }
}

/// **What the gap decided.**
#[derive(Clone, Copy, Debug)]
pub enum Gap<T: Real> {
    /// Every critical value stands past the band from both levels.
    Transverse,
    /// A critical value stands within the zero band of a level: the
    /// surfaces are tangent.
    Tangent {
        /// The verdict's margin: the bound on the gap that was decided
        /// `Zero` (module docs).
        margin: geom_core::MarginDiag,
        /// The core point the critical value was read at.
        at: Point3<T>,
    },
}

/// One branch of the spine distance read at one angle: `D`, and the
/// squared distance `G = D²`'s first two derivatives there, in metres
/// squared per radian, each with a first-order estimate of its rounding
/// in the `f64` lane's sense ([`rounding_charge`]): how far it stands,
/// as evaluated, from its value in real arithmetic at the same angle.
///
/// A reading is made of coordinates of size `s`, the core's centre and
/// radius and the spine's anchor and radius, so the offset `w = p − o`
/// carries a charge of `s` (the sine and cosine, the core point, the
/// difference). `D = |Πw|` carries that and its own root. `G′ = 2Πw·Πp′`
/// carries it levered by `|p′| = R`, and its own product of size
/// `2R·|w|`; `G″ = 2(|Πp′|² + Πw·Πp″)` the same with `|p″| = R`. A
/// circle's branch adds `2R₂` times the rounding of `ρ′` and `ρ″`, whose
/// quotients by `ρ` grow as the core nears the circle's axis: at a kink
/// no slope reads at all. A cone's branch reads `g = ρ cos α ∓ h sin α`,
/// charged `cos α` times `ρ`'s and `sin α` times `h`'s, and carries `g`'s
/// rounding into `G = g²` by the product rule.
#[derive(Clone, Copy)]
struct Reading<T: Real> {
    d: Rounded<T>,
    g1: Rounded<T>,
    g2: Rounded<T>,
    /// `|p − c|` for the circle, `D` for the line and the cone: what `G‴`'s bound
    /// reads.
    reach: T,
    /// The core point's distance from the partner circle's or cone's
    /// axis, less its rounding.
    kink: Option<T>,
}

impl<T: Real> Reading<T> {
    /// `G = D²` over the window of half-width `w` about the reading, its
    /// third derivative at most `third` there.
    fn swing(&self, third: T, w: T) -> Taylor<T> {
        Taylor::over([self.d.square(), self.g1, self.g2], third, w)
    }

    /// Lower and upper bounds on `|D − L|` over a cell `reach` metres of
    /// core about the reading, `L` the level nearer `D`.
    fn apart(&self, levels: [T; 2], reach: T) -> (T, T) {
        let near = nearest(self.d, levels);
        (near.room() - reach, near.magnitude() + reach)
    }

    /// `G′` moved toward zero by its bound, so a sign read on it is the
    /// exact `G′`'s, and the most `D` can be: what a turn reads.
    fn turning(&self) -> (T, T) {
        (self.g1.toward_zero(), self.d.magnitude())
    }

    /// Bounds on `D` over that window, `G`'s read back through `√`.
    fn spread(&self, third: T, w: T) -> (T, T) {
        let g = self.swing(third, w);
        (g.least.max(T::zero()).sqrt(), g.most.sqrt())
    }
}

/// `⟨Πw, Πw⟩`'s first two derivatives along the core, `w = p − o` and
/// `Π` the projection square to `axis` (none for the whole space):
/// `(S, S′, S″)`.
fn squared<T: Real>(w: Vec3<T>, dp: Vec3<T>, ddp: Vec3<T>, axis: Option<Vec3<T>>) -> [T; 3] {
    let flat = |v: Vec3<T>| match axis {
        Some(a) => a.cross(v.cross(a)),
        None => v,
    };
    let (w, dp, ddp) = (flat(w), flat(dp), flat(ddp));
    let two = T::from_f64(2.0);
    [w.dot(w), two * w.dot(dp), two * (dp.dot(dp) + w.dot(ddp))]
}

#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn read<T: Real>(core: Core<T>, spine: Spine<T>, far: bool, phi: T) -> Reading<T> {
    let (p, dp) = (core.point(phi), core.velocity(phi));
    let ddp = core.circle.frame().origin() - p;
    let big = core.circle.radius();
    let (two, four) = (T::from_f64(2.0), T::from_f64(4.0));
    let (anchor, spread) = spine.anchor();
    let size = (core.circle.frame().origin() - Point3::origin()).norm()
        + big
        + (anchor - Point3::origin()).norm()
        + spread;
    // The charges of the offset's own products (module docs, `Rounding`).
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let e_w = rounding_charge(size);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let e1 = rounding_charge(four * big * size);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let e2 = rounding_charge(two * big * (big + two * size));
    match spine {
        Spine::Line(line) => {
            let [g, g1, g2] = squared(p - line.origin, dp, ddp, Some(line.dir.get()));
            let d = g.sqrt();
            Reading {
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                d: Rounded {
                    value: d,
                    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                    error: e_w + rounding_charge(d),
                },
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                g1: Rounded {
                    value: g1,
                    error: e1,
                },
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                g2: Rounded {
                    value: g2,
                    error: e2,
                },
                reach: d,
                kink: None,
            }
        }
        Spine::Circle {
            axis:
                geom::Line {
                    origin: center,
                    dir: axis,
                },
            radius,
        } => {
            // `G = |w|² ∓ 2R₂ρ + R₂²`.
            let w = p - center;
            let [n, n1, n2] = squared(w, dp, ddp, None);
            let Radial {
                rho,
                r1,
                r2,
                e_rho,
                e_r1,
                e_r2,
            } = radial(w, (dp, ddp), axis.get(), (big, e_w, e1, e2));
            let sigma = if far { T::one() } else { -T::one() };
            let h = w.dot(axis.get());
            let across = rho + sigma * radius;
            let d = (across.powi(2) + h.powi(2)).sqrt();
            Reading {
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                d: Rounded {
                    value: d,
                    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                    error: e_rho + e_w + rounding_charge(d),
                },
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                g1: Rounded {
                    value: n1 + two * sigma * radius * r1,
                    error: e1 + two * radius * e_r1,
                },
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                g2: Rounded {
                    value: n2 + two * sigma * radius * r2,
                    error: e2 + two * radius * e_r2,
                },
                reach: n.sqrt(),
                kink: Some(rho - e_rho),
            }
        }
        Spine::Cone {
            axis:
                geom::Line {
                    origin: apex,
                    dir: axis,
                },
            cos,
            sin,
        } => {
            // `g = ρ cos α ∓ h sin α`, the near branch `−`, and
            // `G = g²`: `G′ = 2g·g′`, `G″ = 2(g′² + g·g″)`.
            let w = p - apex;
            let Radial {
                rho,
                r1,
                r2,
                e_rho,
                e_r1,
                e_r2,
            } = radial(w, (dp, ddp), axis.get(), (big, e_w, e1, e2));
            let tilt = if far { -sin } else { sin };
            let g = rho * cos - tilt * w.dot(axis.get());
            let g1 = r1 * cos - tilt * dp.dot(axis.get());
            let g2 = r2 * cos - tilt * ddp.dot(axis.get());
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            let e_g = cos * e_rho + sin * e_w + rounding_charge(g.abs());
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            let e_g1 = cos * e_r1 + sin * rounding_charge(big) + rounding_charge(g1.abs());
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            let e_g2 = cos * e_r2 + sin * rounding_charge(big) + rounding_charge(g2.abs());
            Reading {
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                d: Rounded {
                    value: g.abs(),
                    error: e_g,
                },
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                g1: Rounded {
                    value: two * g * g1,
                    error: two * (g.abs() * e_g1 + g1.abs() * e_g),
                },
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                g2: Rounded {
                    value: two * (g1.powi(2) + g * g2),
                    error: two * (two * g1.abs() * e_g1 + g.abs() * e_g2 + g2.abs() * e_g),
                },
                reach: g.abs(),
                kink: Some(rho - e_rho),
            }
        }
    }
}

/// A core point's distance `ρ` from an axis and its first two
/// derivatives along the core, with their rounding.
struct Radial<T> {
    rho: T,
    r1: T,
    r2: T,
    e_rho: T,
    e_r1: T,
    e_r2: T,
}

/// **`ρ = √S` read along the core**, `S = |Πw|²` and `Π` the projection
/// square to `axis`: `ρ′ = S′/2ρ`, `ρ″ = S″/2ρ − S′²/4ρ³`, with `ρ`'s
/// rounding and its quotients' through `|S′| ≤ 2ρR` (`big` the core
/// radius, `e_w`, `e1`, `e2` the offset's charges).
fn radial<T: Real>(
    w: Vec3<T>,
    (dp, ddp): (Vec3<T>, Vec3<T>),
    axis: Vec3<T>,
    (big, e_w, e1, e2): (T, T, T, T),
) -> Radial<T> {
    let (two, four) = (T::from_f64(2.0), T::from_f64(4.0));
    let [s0, s1, s2] = squared(w, dp, ddp, Some(axis));
    let rho = s0.sqrt();
    let r1 = s1 / (two * rho);
    let r2 = s2 / (two * rho) - s1.powi(2) / (four * rho.powi(3));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let e_rho = e_w + rounding_charge(rho);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let e_r1 = (e1 / two + big * e_rho) / rho + rounding_charge(r1.abs());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let e_r2 = e2 / (two * rho)
        + s2.abs() * e_rho / (two * rho.powi(2))
        + (big * e1 + T::from_f64(3.0) * big.powi(2) * e_rho) / rho.powi(2)
        + rounding_charge(r2.abs());
    Radial {
        rho,
        r1,
        r2,
        e_rho,
        e_r1,
        e_r2,
    }
}

/// `D − L` for the level `L` nearer `D` as read. A level is read exact:
/// `ρ₁ + ρ₂` and `|ρ₁ − ρ₂|` are two-term sums of stored radii, a short
/// division-free chain the run's admission rule covers.
fn nearest<T: Real>(d: Rounded<T>, levels: [T; 2]) -> Rounded<T> {
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let [a, b] = levels.map(|level| d - Rounded::exact(level));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    Rounded::select_le_zero(a.value.abs() - b.value.abs(), a, b)
}

/// One sweep's frame: what it reads and at which band.
struct Sweep<'a, N, T: Real> {
    core: Core<T>,
    /// The core circle's lever, its cover's ball read once.
    core_lever: geom_core::Lever<T>,
    spine: Spine<T>,
    levels: [T; 2],
    rows: &'a GapRows<N>,
    band: Band,
}

/// What one cell's branch reads.
enum Cell<T: Real> {
    Clear,
    Tangent(Gap<T>),
    Open(Reading<T>),
}

impl<N: geom_core::decision::Names, T: Decide> Sweep<'_, N, T> {
    fn positive_as(&self, name: N, m: Margin<T>) -> bool {
        matches!(decide(name, m, self.band), Ok(Sign::Positive))
    }

    /// **A slope of `G` as the crossing it bounds** (module docs, the
    /// scale of each margin): `slope`, a bound on `|G′|` already shrunk
    /// by its rounding, over `2·D_hi·R`, `D_hi` a bound on `D` from above,
    /// is a lower bound on the sine between the core's tangent and the
    /// offset, `D′/R`; levered by the core radius it is the point
    /// deviation that turning the core by that angle moves.
    fn slope(&self, slope: T, d_hi: T) -> Margin<T> {
        let big = self.core.circle.radius();
        Margin::levered(slope / (T::from_f64(2.0) * d_hi * big), self.core_lever)
    }

    /// **`G‴`'s bound over a window `reach` metres of core about a
    /// reading**, where `G` is smooth there: `None` where the window may
    /// hold a kink. With `|p′| = |p″| = |p‴| = R` and `p′·p″ = 0`,
    /// `⟨Πw, Πw⟩‴ = 2(3⟨Πp′, Πp″⟩ + ⟨Πw, Πp‴⟩)` is at most
    /// `2R(3R + |Πw|)`, and for the circle `ρ‴`, from `ρ = √S`, at most
    /// `(3R² + ρR)/ρ + 3R(R² + ρR)/ρ² + 3R³/ρ²` over `ρ ≥ ρ_lo`. For the
    /// cone, `G‴ = 2(3g′g″ + g·g‴)` with `|g′| ≤ R`, `|g″| ≤ cos α·(2R²/ρ
    /// + R) + sin α·R` and `|g‴| ≤ cos α·ρ‴ + sin α·R`.
    fn third(&self, r: Reading<T>, reach: T) -> Option<T> {
        let big = self.core.circle.radius();
        let (two, three) = (T::from_f64(2.0), T::from_f64(3.0));
        let far = r.reach + reach;
        let smooth_lo = |rho: T| {
            self.positive_as(self.rows.smooth(), Margin::of(rho - reach))
                .then_some(rho - reach)
        };
        let rho3 = |lo: T| {
            (three * big.powi(2) + lo * big) / lo
                + three * big * (big.powi(2) + lo * big) / lo.powi(2)
                + three * big.powi(3) / lo.powi(2)
        };
        match (self.spine, r.kink) {
            (Spine::Circle { radius, .. }, Some(rho)) => {
                let lo = smooth_lo(rho)?;
                // `|w|²‴ = 2w·p‴`, the other terms vanishing on a circle.
                Some(two * far * big + two * radius * rho3(lo))
            }
            (Spine::Cone { cos, sin, .. }, Some(rho)) => {
                // `G‴ = 2(3g′g″ + g·g‴)`, `|g′| ≤ R` (`g` is 1-Lipschitz),
                // `|ρ″| ≤ 2R²/ρ + R` from `S`'s bounds and `|h^(k)| ≤ R`.
                let lo = smooth_lo(rho)?;
                let g2 = cos * (two * big.powi(2) / lo + big) + sin * big;
                let g3 = cos * rho3(lo) + sin * big;
                Some(two * (three * big * g2 + far * g3))
            }
            _ => Some(two * big * (three * big + far)),
        }
    }

    /// The sign `D′` reads definitely at `phi`, if it reads one: `G′`'s,
    /// shrunk by its rounding first (a `G′` within its rounding of zero
    /// reads no sign, whatever `D` is), then read as the crossing it
    /// bounds.
    fn turn(&self, far: bool, phi: T) -> Option<Sign> {
        let (slope, d_hi) = read(self.core, self.spine, far, phi).turning();
        match decide(self.rows.turn(), self.slope(slope, d_hi), self.band) {
            Ok(s @ (Sign::Positive | Sign::Negative)) => Some(s),
            Ok(Sign::Zero) | Err(_) => None,
        }
    }

    fn cell(&self, far: bool, (lo, m, hi): (T, T, T), w: T) -> Cell<T> {
        let big = self.core.circle.radius();
        let reach = big * w;
        let r = read(self.core, self.spine, far, m);
        if self.positive_as(self.rows.clear(), Margin::of(r.apart(self.levels, reach).0)) {
            return Cell::Clear;
        }
        if let Ok(Decided {
            sign: Sign::Zero,
            margin,
        }) = decide_reported(
            self.rows.gap(),
            Margin::of(r.d.magnitude().max(self.levels[1])),
            self.band,
        ) {
            return Cell::Tangent(Gap::Tangent {
                margin,
                at: self.core.point(m),
            });
        }
        let Some(third) = self.third(r, reach) else {
            return Cell::Open(r);
        };
        // `D` over the cell from `G`'s Taylor bound, which stays tight
        // where `D` is small and `R·w` is not.
        let (d_lo, d_hi) = r.spread(third, w);
        let apart = |level: T| (level - d_hi).max(d_lo - level);
        if self.positive_as(
            self.rows.clear(),
            Margin::of(apart(self.levels[0]).min(apart(self.levels[1]))),
        ) {
            return Cell::Clear;
        }
        // The least `|G′|` over the cell, less its rounding, as the least
        // crossing it bounds against `D`'s most over the cell.
        let least = r.swing(third, w).least_slope;
        if self.positive_as(
            self.rows.monotone(),
            self.slope(least, r.d.magnitude() + reach),
        ) {
            return Cell::Clear;
        }
        // Read across the cell padded by half its width each side, so a
        // turn on a cut between two cells is inside the window of each.
        let (lo, hi) = (lo - w, hi + w);
        match (self.turn(far, lo), self.turn(far, hi)) {
            (Some(a), Some(b)) if a != b => self
                .turn_window(far, (lo, hi), w)
                .map_or(Cell::Open(r), Cell::Tangent),
            _ => Cell::Open(r),
        }
    }

    /// **A turn of `D` inside `[lo, hi]`**, whose ends read `D′` of
    /// opposite signs: the sign change bisected, and windows about it, of
    /// half-width `w` and each half the last, read until one decides the
    /// gap `Zero` with its own ends turning. `G` over a window is its
    /// Taylor bound about the turn, its value read back through `√`.
    fn turn_window(&self, far: bool, (lo, hi): (T, T), w: T) -> Option<Gap<T>> {
        let big = self.core.circle.radius();
        let two = T::from_f64(2.0);
        let slope = |phi: T| read(self.core, self.spine, far, phi).g1.value;
        let side = |phi: T| {
            geom_core::k_stats::prove(GapSweepRead::TurnSlope, Margin::sign_of(slope(phi)))
        };
        let (a, b) = match side(lo) {
            Ok(start @ (Sign::Positive | Sign::Negative)) => sign_change(
                &|phi| Side::of(side(phi).map_err(Escalation::erased), start),
                (lo, hi),
            ),
            // The turn is located inside `[lo, hi]` and bounds nothing:
            // an end whose slope is not proved leaves the whole of it.
            _ => (lo, hi),
        };
        let mid = (a + b) / two;
        let r = read(self.core, self.spine, far, mid);
        let mut h = w;
        for _ in 0..GAP_WINDOWS {
            if let Some(third) = self.third(r, big * h) {
                let (left, right) = (self.turn(far, mid - h), self.turn(far, mid + h));
                if matches!((left, right), (Some(x), Some(y)) if x != y) {
                    let (d_lo, d_hi) = r.spread(third, h);
                    for level in self.levels {
                        let bound = (d_lo - level).abs().max((d_hi - level).abs());
                        if let Ok(Decided {
                            sign: Sign::Zero,
                            margin,
                        }) = decide_reported(self.rows.gap(), Margin::of(bound), self.band)
                        {
                            return Some(Gap::Tangent {
                                margin,
                                at: self.core.point(mid),
                            });
                        }
                    }
                }
            }
            h = h / two;
        }
        None
    }

    /// **The escalation of a cell no test settled**: the gap read over the
    /// cell, `|D(m) − L| ∓ (R·w + its rounding)` for the nearer level.
    /// Bounds that straddle the band escalate as one straddle; bounds both
    /// decided `Zero` stand for a critical value no reading certified, a
    /// `Zero` the gap cannot pass.
    fn floor_refusal(&self, r: Reading<T>, reach: T) -> Indeterminate {
        let (lower, upper) = r.apart(self.levels, reach);
        let bound = |m: T| decide_reported(self.rows.gap(), Margin::of(m), self.band);
        match (bound(lower), bound(upper)) {
            (Err(e), _) | (_, Err(e)) => N::erase(e),
            (Ok(lower), Ok(upper)) if lower.sign < upper.sign => {
                N::erase(straddle(self.rows.straddle(), lower, upper, self.band))
            }
            (Ok(_), Ok(upper)) => N::erase(gate_rejection(
                self.rows.gap(),
                upper,
                self.band,
                SizedPass::Positive,
            )),
        }
    }
}

/// **The critical gap of the core `core` against `spine`**, at the
/// levels `ρ₁ + ρ₂` and `|ρ₁ − ρ₂|` of the two offsets `radii` (module
/// docs).
///
/// # Errors
///
/// The [`Indeterminate`] of the first cell the sweep could not settle
/// at its floor or its budget, where no cell decided a tangency.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub(crate) fn critical_gap<N: geom_core::decision::Names, T: Decide>(
    core: Core<T>,
    spine: Spine<T>,
    [ra, rb]: [T; 2],
    rows: &GapRows<N>,
    band: Band,
) -> Result<Gap<T>, Indeterminate> {
    let sweep = Sweep {
        core,
        core_lever: crate::ExtentBall::of_covered(
            geom::cover::Cover::circle(geom::cover::Core {
                axis: geom::Line {
                    origin: core.circle.frame().origin(),
                    dir: core.circle.axis_unit(),
                },
                radius: core.circle.radius(),
            })
            .as_ref(),
        )
        .lever(),
        spine,
        levels: [ra + rb, (ra - rb).abs()],
        rows,
        band,
    };
    let branches: &[bool] = match spine {
        Spine::Circle { .. } | Spine::Cone { .. } => &[false, true],
        Spine::Line(_) => &[false],
    };
    let two = T::from_f64(2.0);
    let piece = T::tau() / T::from_f64(GAP_START as f64);
    let cells = (0..GAP_START).map(|k| {
        let lo = piece * T::integer(k);
        (lo, lo + piece)
    });
    let mut spent = 0;
    let mut held: Option<Indeterminate> = None;
    // `GAP_CELLS` is a wall in cells read, but it stays in the visit
    // (`spent`) rather than being the walk's `Budget`: its refusal carries
    // the cell's own reading (`floor_refusal(r, ..)`), which an
    // `Exhausted` cannot. The walk halves only while it has cells left, so
    // the reads that implies never bind first.
    let mut reads = Budget::implied_by_halvings(GAP_START, GAP_CELLS);
    let walked = bisect_within(cells, &mut reads, |(lo, hi)| {
        spent += 1;
        let w = (hi - lo) / two;
        let m = lo + w;
        // The cell's branches, a ladder ([`climb`]) whose answer is the
        // first tangent branch, which names the gap (`Answering::First`);
        // a branch the cell leaves open is kept, and bisects the cell
        // where none is tangent.
        let r = match climb(Answering::First, branches, |&far| {
            match sweep.cell(far, (lo, m, hi), w) {
                Cell::Clear => Rung::Passes,
                Cell::Tangent(gap) => Rung::Answers(gap),
                Cell::Open(r) => Rung::InBand(r),
            }
        }) {
            Climb::Answered { answer, .. } => return Step::Stop(Ok(answer)),
            Climb::Passed => return Step::Settled,
            Climb::Undecided(r) => r,
        };
        let reach = core.circle.radius() * w;
        let floored = matches!(
            decide(rows.floor(), Margin::of(reach * T::from_f64(4.0)), band),
            Ok(Sign::Zero)
        );
        if spent >= GAP_CELLS {
            return Step::Stop(Err(held.unwrap_or_else(|| sweep.floor_refusal(r, reach))));
        }
        if floored {
            held.get_or_insert_with(|| sweep.floor_refusal(r, reach));
            return Step::Settled;
        }
        Step::Halve([(lo, m), (m, hi)])
    });
    match walked {
        Ok(Some(answer)) => return answer,
        Ok(None) => {}
        Err(Exhausted) => unreachable!("a gap's walk spends its cells before its reads"),
    }
    held.map_or(Ok(Gap::Transverse), Err)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A reading of `D = 1 ± 0.1` whose `G′ = −0.3` lies within its
    /// bound of `0.5`, and no kink.
    fn reading() -> Reading<f64> {
        let at = |value: f64, error: f64| Rounded { value, error };
        Reading {
            d: at(1.0, 0.1),
            g1: at(-0.3, 0.5),
            g2: at(0.0, 0.0),
            reach: 1.0,
            kink: None,
        }
    }

    /// **A reading's gap from its nearer level is bounded past its own
    /// rounding, both ways.** `D = 1 ± 0.1` against the levels `2` and
    /// `0.95`: the nearer is `0.95`, `0.05` off, inside `D`'s bound, so
    /// over a cell of reach `0.01` the gap is at least `−0.01` (no room
    /// past zero) and at most `0.16`. Read on the value, or past its
    /// bound the wrong way, the cell would clear a level it may touch.
    #[test]
    fn a_readings_gap_is_bounded_past_its_rounding() {
        let (lower, upper) = reading().apart([2.0, 0.95], 0.01);
        assert!(
            (lower + 0.01).abs() < 1e-15,
            "the least gap is the reach below zero: {lower}"
        );
        assert!((upper - 0.16).abs() < 1e-12, "the most gap: {upper}");
    }

    /// **A floor cell whose gap lies within its rounding of a level
    /// escalates as the straddle it is.** `D = 1 + 6·10⁻⁹` within
    /// `9·10⁻⁹`, by the level `1`, over a cell of reach `10⁻¹²`, at
    /// ε = 10⁻⁹: the gap's least is zero (a magnitude is never negative)
    /// and its most, `1.5·10⁻⁸`, is past the band, so the floor refuses on
    /// the straddle row. Read unclamped, the least is `−3·10⁻⁹`, in the
    /// band's gap, and the floor refuses on the gap row as if a negative
    /// distance were undecided.
    #[test]
    fn a_floor_gap_within_its_rounding_escalates_as_a_straddle() {
        let core = Core::of(
            &geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::new(2.0).unwrap(),
        );
        let sweep = Sweep {
            core,
            core_lever: crate::ExtentBall::of_covered(
                geom::cover::Cover::circle(geom::cover::Core {
                    axis: geom::Line {
                        origin: core.circle.frame().origin(),
                        dir: core.circle.axis_unit(),
                    },
                    radius: core.circle.radius(),
                })
                .as_ref(),
            )
            .lever(),
            spine: Spine::Line(geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom_core::UnitVec3::exact_z(),
            }),
            levels: [3.0, 1.0],
            rows: &crate::rows::CT_GAP,
            band: Band::new(1e-9, 1e-8).unwrap(),
        };
        let at = |value: f64, error: f64| Rounded { value, error };
        let mut r = reading();
        r.d = at(1.0 + 6e-9, 9e-9);
        let got = sweep.floor_refusal(r, 1e-12);
        assert_eq!(
            got.predicate,
            Some(crate::TorusPairRead::CylinderGapStraddle.key()),
            "{got:?}: a gap within its rounding of a level refused off the straddle"
        );
    }

    /// **A turn reads no sign on a slope within its bound.** `G′ = −0.3`
    /// within `0.5` reads zero, not negative, and `D` is read at its
    /// most, `1.1`.
    #[test]
    fn a_turn_reads_no_sign_on_a_slope_within_its_bound() {
        let (slope, d_hi) = reading().turning();
        assert_eq!(slope, 0.0, "a slope within its bound has no sign");
        assert!((d_hi - 1.1).abs() < 1e-15, "D at its most: {d_hi}");
    }
}
