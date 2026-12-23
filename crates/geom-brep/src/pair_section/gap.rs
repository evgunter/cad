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
//! Every margin is a length, read off an enclosure at `Interval`
//! ([`Posed`]), which holds the reading's rounding:
//!
//! - a value test reads `D` against a level, metres of spine distance;
//! - a slope test reads `G′`, or the monotone test's Taylor lower bound
//!   on it over the cell, `|G′(m)| − |G″(m)|·w − |G‴|·w²/2`, over
//!   `2D·R`, `D` the point's own or the most it reaches over the cell.
//!   `G′ = 2D·D′` and `|D′| = R·sin θ`, `θ` the angle between the
//!   core's tangent and the offset `p − q` (`G′ = 2(p − q)·p′`, the
//!   foot's own variation dropping out, the envelope theorem), so what
//!   is left bounds that sine. Levered by the core radius it is the
//!   band's reading (D4's `θ·r`): how far turning the core by the angle
//!   moves it. An enclosure of `G′` or `D` that holds zero reads no
//!   sign at all.
//!
//! What `G′`'s enclosure costs is small beside its value even where the
//! pair is a pipe along the core's tangent: there the core runs almost
//! along the axis and `|Πp′|` is a small part of `R`, and the offset is
//! levered by `Πp′` and not by the core's whole speed.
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
use geom_core::k_stats::{decide, decide_reported, gate_rejection, straddle};
use geom_core::scalar_map::Reads as _;
use geom_core::{
    Band, Decide, Decided, Indeterminate, Interval, Margin, Point3, Real, Sign, SizedPass, Vec3,
};

use crate::piece::{Side, Taylor, sign_change};
use geom_core::ladder::{Answering, Climb, Rung, climb};

/// The cells the first cut makes of the turn.
const GAP_START: usize = 32;
/// The most cells one sweep reads before it escalates.
const GAP_CELLS: usize = 1 << 14;
/// The window sizes a turn is tried at, each half the last.
const GAP_WINDOWS: u32 = 32;
/// `D′`'s sign at a halving towards a turn, proved.
const GAP_TURN_SLOPE: &str = "pair_gap_turn_slope";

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

    /// The core point at a place the sweep chose.
    fn at_place(self, phi: f64) -> Point3<T> {
        self.point(T::from_place(phi))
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
        /// The half-angle `α`.
        half_angle: T,
    },
}

impl<T: Real> Spine<T> {
    /// The spine's value channel's brackets.
    fn value_brackets(&self) -> Spine<Interval> {
        match self {
            Self::Line(line) => Spine::Line(line.value_brackets()),
            Self::Circle { axis, radius } => Spine::Circle {
                axis: axis.value_brackets(),
                radius: radius.value_bracket(),
            },
            Self::Cone { axis, half_angle } => Spine::Cone {
                axis: axis.value_brackets(),
                half_angle: half_angle.value_bracket(),
            },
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

/// **The pair at `Interval`**: the core circle about the partner's
/// anchor, split along and square to the partner's axis.
///
/// The pose's stored numbers are exact points, and its frame and its
/// partner's direction the rotation and the unit vector nearest their
/// stored entries, each enclosed (`Reads::value_brackets`). The core's
/// centre is taken from the anchor first, so nothing is read from the
/// world origin. Everything after is evaluated at `Interval`, whose
/// enclosure holds the rounding.
#[derive(Clone, Copy)]
struct Posed {
    /// The core radius `R`.
    big: Interval,
    /// `w × a` along the core, `w` the core point from the anchor and `a`
    /// the axis: `Πw` turned a quarter about `a`, so every product of two
    /// such is `Π`'s own.
    square: Harmonic<Vec3<Interval>>,
    /// `h = w · a`, the station along the axis.
    along: Harmonic<Interval>,
    partner: Partner,
}

/// The partner's spine about its axis.
#[derive(Clone, Copy)]
enum Partner {
    Line,
    Circle { radius: Interval },
    Cone { cos: Interval, sin: Interval },
}

/// `mid + cos φ · u + sin φ · v`.
#[derive(Clone, Copy)]
struct Harmonic<V> {
    mid: V,
    u: V,
    v: V,
}

impl<V> Harmonic<V>
where
    V: Copy
        + core::ops::Add<Output = V>
        + core::ops::Sub<Output = V>
        + core::ops::Neg<Output = V>
        + core::ops::Mul<Interval, Output = V>,
{
    /// The value and its first two derivatives by `φ`.
    fn jet(self, (sin, cos): (Interval, Interval)) -> [V; 3] {
        let swing = self.u * cos + self.v * sin;
        [self.mid + swing, self.v * cos - self.u * sin, -swing]
    }
}

impl Posed {
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn new(core: &geom::Circle<Interval>, spine: Spine<Interval>) -> Self {
        let (line, partner) = match spine {
            Spine::Line(line) => (line, Partner::Line),
            Spine::Circle { axis, radius } => (axis, Partner::Circle { radius }),
            Spine::Cone { axis, half_angle } => {
                let (sin, cos) = half_angle.sin_cos();
                (axis, Partner::Cone { cos, sin })
            }
        };
        let axis = line.dir.get();
        let frame = core.frame();
        let (u, v) = (frame.u_ref(), frame.v_ref());
        let big = core.radius();
        let offset = frame.origin() - line.origin;
        Self {
            big,
            square: Harmonic {
                mid: offset.cross(axis),
                u: u.cross(axis) * big,
                v: v.cross(axis) * big,
            },
            along: Harmonic {
                mid: offset.dot(axis),
                u: u.dot(axis) * big,
                v: v.dot(axis) * big,
            },
            partner,
        }
    }

    /// One branch of the spine distance read at one angle.
    ///
    /// With `S = |Πw|²`, `ρ = √S` has `ρ′ = Πw·Πp′/ρ` and
    /// `ρ″ = (|Πp′|² + Πw·Πp″ − ρ′²)/ρ`: at a kink both are unbounded and
    /// no slope reads at all.
    fn read(&self, far: bool, phi: f64) -> Reading {
        let two = Interval::from_f64(2.0);
        let turn = Interval::from_place(phi).sin_cos();
        let [w, dw, ddw] = self.square.jet(turn);
        let s = norm_sq(w);
        let (s1, s2) = (w.dot(dw), norm_sq(dw) + w.dot(ddw));
        let rho = s.sqrt();
        let (r1, r2) = {
            let r1 = s1 / rho;
            (r1, (s2 - r1.powi(2)) / rho)
        };
        match self.partner {
            Partner::Line => Reading {
                d: rho,
                g: [s, two * s1, two * s2],
                reach: rho,
                kink: None,
            },
            Partner::Circle { radius } => {
                // `G = (ρ ∓ R₂)² + h²`, each factor small where `D` is.
                let [h, h1, h2] = self.along.jet(turn);
                let across = if far { rho + radius } else { rho - radius };
                let g = across.powi(2) + h.powi(2);
                Reading {
                    d: g.sqrt(),
                    g: [
                        g,
                        two * (across * r1 + h * h1),
                        two * (r1.powi(2) + across * r2 + h1.powi(2) + h * h2),
                    ],
                    reach: (s + h.powi(2)).sqrt(),
                    kink: Some(rho),
                }
            }
            Partner::Cone { cos, sin } => {
                // `g = ρ cos α ∓ h sin α`, the near branch `−`, `G = g²`.
                let [h, h1, h2] = self.along.jet(turn);
                let tilt = if far { -sin } else { sin };
                let g = rho * cos - tilt * h;
                let g1 = r1 * cos - tilt * h1;
                let g2 = r2 * cos - tilt * h2;
                Reading {
                    d: g.abs(),
                    g: [g.powi(2), two * g * g1, two * (g1.powi(2) + g * g2)],
                    reach: g.abs(),
                    kink: Some(rho),
                }
            }
        }
    }
}

fn norm_sq(v: Vec3<Interval>) -> Interval {
    v.x.powi(2) + v.y.powi(2) + v.z.powi(2)
}

/// One branch of the spine distance read at one angle: `D`, and the
/// squared distance `G = D²` with its first two derivatives there, in
/// metres squared per radian, each the enclosure of its value at that
/// angle.
#[derive(Clone, Copy)]
struct Reading {
    d: Interval,
    g: [Interval; 3],
    /// `|p − c|` for the circle, `D` for the line and the cone: what `G‴`'s bound
    /// reads.
    reach: Interval,
    /// The core point's distance from the partner circle's or cone's axis.
    kink: Option<Interval>,
}

impl Reading {
    /// `G = D²` over the window of half-width `w` about the reading, its
    /// third derivative at most `third` there.
    fn swing(&self, third: Interval, w: Interval) -> Taylor<Interval> {
        Taylor::of_values(self.g, third, w)
    }

    /// Lower and upper bounds on `|D − L|` over a cell `reach` metres of
    /// core about the reading, `L` the level nearer `D`.
    fn apart(&self, levels: [Interval; 2], reach: Interval) -> (Interval, Interval) {
        let [a, b] = levels.map(|level| (self.d - level).abs());
        let near = a.min(b);
        (near - reach, near + reach)
    }

    /// Bounds on `D` over that window, `G`'s read back through `√`.
    fn spread(&self, third: Interval, w: Interval) -> (Interval, Interval) {
        let g = self.swing(third, w);
        (g.least.max(Interval::zero()).sqrt(), g.most.sqrt())
    }
}

/// One sweep's frame: what it reads and at which band.
struct Sweep<'a> {
    posed: Posed,
    /// The core circle's lever, its cover's ball read once.
    core_lever: geom_core::Lever<Interval>,
    levels: [Interval; 2],
    rows: &'a GapRows,
    band: Band,
}

/// What one cell's branch reads.
enum Cell {
    Clear,
    Tangent(Touch),
    Open(Reading),
}

/// A critical value in the zero band of a level: the bound on the gap
/// that was decided, and the angle it was read at.
struct Touch {
    margin: geom_core::MarginDiag,
    phi: f64,
}

impl Sweep<'_> {
    fn positive_as(&self, name: &'static str, m: Margin<Interval>) -> bool {
        matches!(decide(name, m, self.band), Ok(Sign::Positive))
    }

    /// **A slope of `G` as the crossing it bounds** (module docs, the
    /// scale of each margin): `slope`, a bound on `|G′|`, over `2·D·R` is
    /// the sine between the core's tangent and the offset, `D′/R`; levered
    /// by the core radius it is the point deviation that turning the core
    /// by that angle moves. A `D` whose enclosure holds zero reads none.
    fn slope(&self, slope: Interval, d: Interval) -> Margin<Interval> {
        let two = Interval::from_f64(2.0);
        Margin::levered(slope / (two * d * self.posed.big), self.core_lever)
    }

    /// **`G‴`'s bound over a window `reach` metres of core about a
    /// reading**, where `G` is smooth there: `None` where the window may
    /// hold a kink. With `|p′| = |p″| = |p‴| = R` and `p′·p″ = 0`,
    /// `⟨Πw, Πw⟩‴ = 2(3⟨Πp′, Πp″⟩ + ⟨Πw, Πp‴⟩)` is at most
    /// `2R(3R + |Πw|)`, and for the circle `ρ‴`, from `ρ = √S`, at most
    /// `(3R² + ρR)/ρ + 3R(R² + ρR)/ρ² + 3R³/ρ²` over `ρ ≥ ρ_lo`. For the
    /// cone, `G‴ = 2(3g′g″ + g·g‴)` with `|g′| ≤ R`, `|g″| ≤ cos α·(2R²/ρ
    /// + R) + sin α·R` and `|g‴| ≤ cos α·ρ‴ + sin α·R`.
    fn third(&self, r: Reading, reach: Interval) -> Option<Interval> {
        let big = self.posed.big;
        let (two, three) = (Interval::from_f64(2.0), Interval::from_f64(3.0));
        let far = r.reach + reach;
        let smooth_lo = |rho: Interval| {
            self.positive_as(self.rows.smooth(), Margin::of(rho - reach))
                .then_some(rho - reach)
        };
        let rho3 = |lo: Interval| {
            (three * big.powi(2) + lo * big) / lo
                + three * big * (big.powi(2) + lo * big) / lo.powi(2)
                + three * big.powi(3) / lo.powi(2)
        };
        match (self.posed.partner, r.kink) {
            (Partner::Circle { radius }, Some(rho)) => {
                let lo = smooth_lo(rho)?;
                // `|w|²‴ = 2w·p‴`, the other terms vanishing on a circle.
                Some(two * far * big + two * radius * rho3(lo))
            }
            (Partner::Cone { cos, sin }, Some(rho)) => {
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
    /// read as the crossing it bounds.
    fn turn(&self, far: bool, phi: f64) -> Option<Sign> {
        let r = self.posed.read(far, phi);
        match decide(self.rows.turn(), self.slope(r.g[1], r.d), self.band) {
            Ok(s @ (Sign::Positive | Sign::Negative)) => Some(s),
            Ok(Sign::Zero) | Err(_) => None,
        }
    }

    fn cell(&self, far: bool, (lo, m, hi): (f64, f64, f64), w: Interval) -> Cell {
        let reach = self.posed.big * w;
        let r = self.posed.read(far, m);
        if self.positive_as(self.rows.clear(), Margin::of(r.apart(self.levels, reach).0)) {
            return Cell::Clear;
        }
        if let Ok(Decided {
            sign: Sign::Zero,
            margin,
        }) = decide_reported(
            self.rows.gap(),
            Margin::of(r.d.max(self.levels[1])),
            self.band,
        ) {
            return Cell::Tangent(Touch { margin, phi: m });
        }
        let Some(third) = self.third(r, reach) else {
            return Cell::Open(r);
        };
        // `D` over the cell from `G`'s Taylor bound, which stays tight
        // where `D` is small and `R·w` is not.
        let (d_lo, d_hi) = r.spread(third, w);
        let apart = |level: Interval| (level - d_hi).max(d_lo - level);
        if self.positive_as(
            self.rows.clear(),
            Margin::of(apart(self.levels[0]).min(apart(self.levels[1]))),
        ) {
            return Cell::Clear;
        }
        // The least `|G′|` over the cell, as the least crossing it bounds
        // against `D`'s most over the cell.
        let least = r.swing(third, w).least_slope;
        if self.positive_as(self.rows.monotone(), self.slope(least, r.d + reach)) {
            return Cell::Clear;
        }
        // Read across the cell padded by half its width each side, so a
        // turn on a cut between two cells is inside the window of each.
        let (lo, hi) = (lo - (m - lo), hi + (hi - m));
        match (self.turn(far, lo), self.turn(far, hi)) {
            (Some(a), Some(b)) if a != b => self
                .turn_window(far, (lo, hi))
                .map_or(Cell::Open(r), Cell::Tangent),
            _ => Cell::Open(r),
        }
    }

    /// **A turn of `D` inside `[lo, hi]`**, whose ends read `D′` of
    /// opposite signs: the sign change bisected, and windows about it, the
    /// first a quarter of `[lo, hi]` to each side and each half the last,
    /// read until one decides the gap `Zero` with its own ends turning.
    /// `G` over a window is its Taylor bound about the turn, its value read
    /// back through `√`.
    fn turn_window(&self, far: bool, (lo, hi): (f64, f64)) -> Option<Touch> {
        let slope = |phi: f64| self.posed.read(far, phi).g[1];
        let side =
            |phi: f64| geom_core::k_stats::prove(GAP_TURN_SLOPE, Margin::sign_of(slope(phi)));
        let (a, b) = match side(lo) {
            Ok(start @ (Sign::Positive | Sign::Negative)) => {
                sign_change(&|phi| Side::of(side(phi), start), (lo, hi))
            }
            // The turn is located inside `[lo, hi]` and bounds nothing:
            // an end whose slope is not proved leaves the whole of it.
            _ => (lo, hi),
        };
        let mid = geom_core::mid_param(a, b);
        let r = self.posed.read(far, mid);
        let mut h = (hi - lo) / 4.0;
        for _ in 0..GAP_WINDOWS {
            let ends = (mid - h, mid + h);
            let w = half_width(ends.0, mid, ends.1);
            if let Some(third) = self.third(r, self.posed.big * w) {
                let (left, right) = (self.turn(far, ends.0), self.turn(far, ends.1));
                if matches!((left, right), (Some(x), Some(y)) if x != y) {
                    let (d_lo, d_hi) = r.spread(third, w);
                    for level in self.levels {
                        let bound = (d_lo - level).abs().max((d_hi - level).abs());
                        if let Ok(Decided {
                            sign: Sign::Zero,
                            margin,
                        }) = decide_reported(self.rows.gap(), Margin::of(bound), self.band)
                        {
                            return Some(Touch { margin, phi: mid });
                        }
                    }
                }
            }
            h /= 2.0;
        }
        None
    }

    /// **The escalation of a cell no test settled**: the gap read over the
    /// cell, `|D(m) − L| ∓ R·w` for the nearer level.
    /// Bounds that straddle the band escalate as one straddle; bounds both
    /// decided `Zero` stand for a critical value no reading certified, a
    /// `Zero` the gap cannot pass.
    fn floor_refusal(&self, r: Reading, reach: Interval) -> Indeterminate {
        let (lower, upper) = r.apart(self.levels, reach);
        let bound = |m: Interval| decide_reported(self.rows.gap(), Margin::of(m), self.band);
        match (bound(lower), bound(upper)) {
            (Err(e), _) | (_, Err(e)) => e,
            (Ok(lower), Ok(upper)) if lower.sign < upper.sign => {
                straddle(self.rows.straddle(), lower, upper, self.band)
            }
            (Ok(_), Ok(upper)) => {
                gate_rejection(self.rows.gap(), upper, self.band, SizedPass::Positive)
            }
        }
    }
}

/// The most either end of a cell stands from `m`.
fn half_width(lo: f64, m: f64, hi: f64) -> Interval {
    let m = Interval::from_place(m);
    (m - Interval::from_place(lo)).max(Interval::from_place(hi) - m)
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
pub(crate) fn critical_gap<T: Decide>(
    core: Core<T>,
    spine: Spine<T>,
    [ra, rb]: [T; 2],
    rows: &GapRows,
    band: Band,
) -> Result<Gap<T>, Indeterminate> {
    // The verdict is a selection, so it is read on the value channel and
    // decided at `Interval` (geom-core's README, DL5.3); the core point is
    // the pair's own, at the angle found.
    let circle = core.circle.value_brackets();
    let levels = [ra, rb].map(Real::value_bracket);
    let sweep = Sweep {
        posed: Posed::new(&circle, spine.value_brackets()),
        core_lever: crate::ExtentBall::of_covered(
            geom::cover::Cover::circle(geom::cover::Core {
                axis: geom::Line {
                    origin: circle.frame().origin(),
                    dir: circle.axis_unit(),
                },
                radius: circle.radius(),
            })
            .as_ref(),
        )
        .lever(),
        levels: [levels[0] + levels[1], (levels[0] - levels[1]).abs()],
        rows,
        band,
    };
    let branches: &[bool] = match spine {
        Spine::Circle { .. } | Spine::Cone { .. } => &[false, true],
        Spine::Line(_) => &[false],
    };
    // The turn is cut at places. The last is past the whole turn, which no
    // `f64` is.
    let cut = |k: usize| {
        if k == GAP_START {
            f64::tau().next_up()
        } else {
            f64::tau() * k as f64 / GAP_START as f64
        }
    };
    let cells = (0..GAP_START).map(|k| (cut(k), cut(k + 1)));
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
        let m = geom_core::mid_param(lo, hi);
        let w = half_width(lo, m, hi);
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
        let reach = sweep.posed.big * w;
        let floored = matches!(
            decide(
                rows.floor(),
                Margin::of(reach * Interval::from_f64(4.0)),
                band
            ),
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
        Ok(Some(Ok(Touch { margin, phi }))) => {
            return Ok(Gap::Tangent {
                margin,
                at: core.at_place(phi),
            });
        }
        Ok(Some(Err(refused))) => return Err(refused),
        Ok(None) => {}
        Err(Exhausted) => unreachable!("a gap's walk spends its cells before its reads"),
    }
    held.map_or(Ok(Gap::Transverse), Err)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom_core::Bounds as _;

    /// A reading of `D` in `[0.9, 1.1]` whose `G′` in `[−0.8, 0.2]`
    /// holds zero, and no kink.
    fn reading() -> Reading {
        let of = Interval::from_bounds;
        Reading {
            d: of(0.9, 1.1),
            g: [of(0.81, 1.21), of(-0.8, 0.2), Interval::zero()],
            reach: Interval::one(),
            kink: None,
        }
    }

    /// The sweep of a core of radius 2 about `z` against its own axis, at
    /// the levels 3 and 1.
    fn sweep() -> Sweep<'static> {
        let core = Core::of(
            &geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::new(2.0).unwrap(),
        )
        .circle
        .value_brackets();
        Sweep {
            posed: Posed::new(
                &core,
                Spine::Line(geom::Line {
                    origin: Point3::new(0.0, 0.0, 0.0),
                    dir: geom_core::UnitVec3::exact_z(),
                })
                .value_brackets(),
            ),
            core_lever: crate::ExtentBall::of_covered(
                geom::cover::Cover::circle(geom::cover::Core {
                    axis: geom::Line {
                        origin: core.frame().origin(),
                        dir: core.axis_unit(),
                    },
                    radius: core.radius(),
                })
                .as_ref(),
            )
            .lever(),
            levels: [3.0, 1.0].map(Interval::from_f64),
            rows: &crate::rows::CT_GAP,
            band: Band::new(1e-9, 1e-8).unwrap(),
        }
    }

    /// **Where a pose stands from the world origin is not read.** A pose
    /// moved by dyadic lengths its coordinates hold exactly reads each
    /// enclosure bit for bit as it did. Mutant: the offset formed as a
    /// difference of two readings from the origin.
    #[test]
    fn a_moved_pose_reads_the_same_enclosures() {
        let posed = |by: [f64; 3]| {
            let at = |x: f64, y: f64, z: f64| Point3::new(x + by[0], y + by[1], z + by[2]);
            let core = Core::of(
                &geom::Frame::new(
                    at(0.5, -0.25, 1.75),
                    Vec3::new(0.0, 0.6, 0.8),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::new(2.0).unwrap(),
            );
            let line = geom::Frame::new(
                at(1.25, 0.375, -0.5),
                Vec3::new(0.36, 0.48, 0.8),
                Vec3::new(0.8, -0.6, 0.0),
            )
            .axis_line();
            let posed = Posed::new(
                &core.circle.value_brackets(),
                Spine::Line(line).value_brackets(),
            );
            [0.0, 1.0, 2.5].map(|phi| {
                let r = posed.read(false, phi);
                [r.d, r.g[0], r.g[1], r.g[2]].map(|x| (x.lo().to_bits(), x.hi().to_bits()))
            })
        };
        assert_eq!(posed([0.0; 3]), posed([512.0, -384.0, 640.0]));
    }

    /// **A reading's gap from its nearer level is bounded over the whole
    /// of its enclosure, both ways.** `D` in `[0.9, 1.1]` against the
    /// levels `2` and `0.95`: the nearer is `0.95`, which `D` may touch,
    /// so over a cell of reach `0.01` the gap is at least `−0.01` (no
    /// room past zero) and at most `0.16`.
    #[test]
    fn a_readings_gap_is_bounded_over_its_enclosure() {
        let levels = [2.0, 0.95].map(Interval::from_f64);
        let (lower, upper) = reading().apart(levels, Interval::from_f64(0.01));
        assert!(
            (lower.lo() + 0.01).abs() < 1e-15,
            "the least gap: {lower:?}"
        );
        assert!((upper.hi() - 0.16).abs() < 1e-12, "the most gap: {upper:?}");
    }

    /// **A floor cell whose gap may be zero or past the band is refused**,
    /// never decided: `D` within `9·10⁻⁹` of `1 + 6·10⁻⁹`, by the level
    /// `1`, over a cell of reach `10⁻¹²`, at ε = 10⁻⁹.
    #[test]
    fn a_floor_gap_that_may_touch_its_level_is_undecided() {
        let mut r = reading();
        r.d = Interval::from_bounds(1.0 - 3e-9, 1.0 + 1.5e-8);
        let got = sweep().floor_refusal(r, Interval::from_f64(1e-12));
        assert_eq!(got.predicate, Some("ct_critical_gap"), "{got:?}");
    }

    /// **A slope whose enclosure holds zero reads no sign**, whichever
    /// way its middle leans, and one clear of zero reads its own.
    #[test]
    fn a_slope_whose_enclosure_holds_zero_reads_no_sign() {
        let (sweep, r) = (sweep(), reading());
        let read = |g1: Interval| decide(sweep.rows.turn(), sweep.slope(g1, r.d), sweep.band).ok();
        assert_eq!(read(r.g[1]), None);
        assert_eq!(
            read(Interval::from_bounds(-0.8, -0.2)),
            Some(Sign::Negative)
        );
    }
}
