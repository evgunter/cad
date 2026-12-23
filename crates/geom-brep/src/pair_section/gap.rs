//! **The critical gap of a torus pair** (module docs of
//! [`super`], the torus poses): whether the two surfaces are tangent,
//! read on their spines by a sweep of the torus's core angle.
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
//! # What a cell reads
//!
//! The turn is cut into cells, and a cell clears on **how far the partner
//! must be moved, by a shift or by a turn levered at the core radius `R`,
//! for the two surfaces to be tangent at a core point in it**, to first
//! order in the move and bounded below over the cell. A core
//! point's offset `D(φ) = |p − q|` is a tangency's where it is square to
//! the core (`G′ = 2(p − q)·p′ = 0`, `G = D²`, the foot's own variation
//! dropping out) and as long as a level `L`. Undoing its lean `a` along
//! the core and bringing the rest of it to the level is a move of
//! `√(a² + (√(D² − a²) − L)²)`, with
//!
//! - `a = |(p − q)·p′| / pull`, `pull` how much a metre of move changes
//!   `(p − q)·p′`: a shift turns it by the core's velocity in the plane
//!   the offset moves in, and by the foot's swing about a circle's axis;
//!   a turn tilts the offset against the core, by `D`;
//! - for a cone, whose offset is its wall's own normal and does not lean
//!   as the partner shifts, `√(a² + (D − L)²)`, `a` the wall's slope `|g′|`
//!   over the foot's swing.
//!
//! Every margin of the sweep is therefore a length that moves by about a
//! metre per metre the pose moves, whatever `D` is and however nearly two
//! critical points merge, so it is decided on its value as read: nothing
//! here holds a bound on rounding. The slope `D′ = G′/2D` is not such a
//! length, since where the cores nearly cross a move of `D` turns the
//! offset right round.
//!
//! At a critical point the lean is nothing and the move is `|D − L|`
//! itself, first order or not, so a turn whose every cell clears past the
//! band has a critical gap past it: [`Gap::Transverse`]. The converse fails beside a fold, where two
//! critical points merge: a pair may stand near a tangency that none of
//! its own critical values shows, and it escalates.
//!
//! Over a cell of half-width `w`, `D` moves by at most `R·w` (it is
//! 1-Lipschitz in space and `p` moves at the core's speed `R`), and off
//! the kinks `G` is bounded by Taylor's theorem from `G′(m)`, `G″(m)` and
//! a bound on `|G‴|` ([`Sweep::third`]). Across a kink every azimuth is a
//! foot, and the lean is read whatever the azimuth ([`Reading::free`]).
//!
//! # What decides a tangency
//!
//! [`Gap::Tangent`] is a critical value within the zero band of a level,
//! read two ways:
//!
//! - **a turn** ([`Sweep::turn_in`]): `G′` reads opposite signs at a
//!   cell's ends, and `D` over the bracket the sign change bisects to is
//!   within the band of a level;
//! - **the least distance**: the spine distance's global minimum is
//!   always a critical value, and no larger than `D` anywhere, so `D(m)`
//!   and the level `|ρ₁ − ρ₂|` both within the zero band decide it. This
//!   is the tube-circle tangency (equal minor radii, cores touching).
//!
//! The margin a `Zero` reports is the bound that was decided: the
//! bracket's `|D − L|`, or `max(D(m), |ρ₁ − ρ₂|)`.
//!
//! # The walk
//!
//! Coarse cells are read before fine ones, so a touch is found before the
//! cells beside it are cut. An open cell is split, down to a floor where
//! it stands within a quarter band of the core, or until the cell budget
//! is spent: there it escalates on its reading of the gap
//! ([`Sweep::floor_refusal`]). A floor cell's escalation is held while the
//! walk goes on, and a Zero found anywhere outranks it; the cell that
//! spends the budget escalates at once, on the held escalation if there is
//! one.

pub(crate) use crate::rows::GapRows;
use geom::Conic as _;
use geom_core::k_stats::{decide, decide_reported, gate_rejection, straddle};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Point3, Real, Sign, SizedPass, Vec3,
};

use crate::piece::{Side, Taylor, sign_change};
use geom_core::ladder::{Answering, Climb, Rung, climb};

/// The cells the first cut makes of the turn.
const GAP_START: usize = 32;
/// The most cells one sweep reads before it escalates.
const GAP_CELLS: usize = 1 << 14;
/// `G′`'s sign at a cell's end and at a halving towards a turn, proved.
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

    /// The core point from the core's centre, `R` long.
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn radial(self, phi: T) -> Vec3<T> {
        self.circle.frame().radial(phi) * self.circle.radius()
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

/// **One branch of the spine distance read at one angle**: `D`, the
/// squared distance `G = D²`'s first two derivatives there, in metres
/// squared per radian, and what a slope is read against ([`Self::pull`]).
///
/// Every term is made of the offset of the core's centre from the
/// spine's anchor, one difference of stored places, so a reading does not
/// see where the pair stands in the world. Each value moves with the
/// pose at a bounded rate: `D` a metre per metre, `G′` at `2·pull`.
#[derive(Clone, Copy)]
struct Reading<T: Real> {
    d: T,
    g1: T,
    g2: T,
    /// `|p − c|` for the circle, `D` for the line and the cone: what
    /// `G‴`'s bound reads.
    reach: T,
    /// The core point's distance from the partner circle's or cone's
    /// axis.
    kink: Option<T>,
    /// The core's velocity where a shift of the partner reads it: `|Πp′|`
    /// for the line, its part in the meridian plane through the foot for
    /// the circle. `None` for the cone, whose offset is its wall's normal
    /// and does not lean as the partner shifts.
    along: Option<T>,
    /// The core's velocity across that meridian plane, and the foot's
    /// swing about the axis by it: `ρ ∓ R₂` for the circle, `cos α·D` for
    /// the cone, over `ρ`.
    swing: Option<(T, T)>,
    /// How far the partner moves, at the least, before any foot about the
    /// axis has its offset square to the core: what reads across a kink,
    /// where every azimuth is a foot. Zero for the line, which has none.
    /// It moves by at most `2R` a radian.
    free: T,
}

impl<T: Real> Reading<T> {
    /// `G = D²` over the window of half-width `w` about the reading, its
    /// third derivative at most `third` there.
    fn taylor(&self, third: T, w: T) -> Taylor<T> {
        Taylor::of_values([self.d.powi(2), self.g1, self.g2], third, w)
    }

    /// Lower and upper bounds on `|D − L|` over a cell `reach` metres of
    /// core about the reading, `L` the level nearer `D`.
    fn apart(&self, [a, b]: [T; 2], reach: T) -> (T, T) {
        let near = (self.d - a).abs().min((self.d - b).abs());
        (near - reach, near + reach)
    }

    /// Bounds on `D` over that window, `G`'s read back through `√`.
    fn spread(&self, third: T, w: T) -> (T, T) {
        let g = self.taylor(third, w);
        (g.least.max(T::zero()).sqrt(), g.most.sqrt())
    }
}

/// The part of `v` square to the unit `axis`.
fn flat<T: Real>(v: Vec3<T>, axis: Vec3<T>) -> Vec3<T> {
    axis.cross(v.cross(axis))
}

#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn read<T: Real>(core: Core<T>, spine: Spine<T>, far: bool, phi: T) -> Reading<T> {
    let two = T::from_f64(2.0);
    let big = core.circle.radius();
    let (Spine::Line(axis) | Spine::Circle { axis, .. } | Spine::Cone { axis, .. }) = spine;
    let dp = core.velocity(phi);
    // From the centre: `p″ = c − p`.
    let out = core.radial(phi);
    let w = (core.circle.frame().origin() - axis.origin) + out;
    let axis = axis.dir.get();
    let (h, h1, h2) = (w.dot(axis), dp.dot(axis), -out.dot(axis));
    let (q, dq, ddq) = (flat(w, axis), flat(dp, axis), -flat(out, axis));
    let rho = q.norm();
    if let Spine::Line(_) = spine {
        return Reading {
            d: rho,
            g1: two * q.dot(dq),
            g2: two * (dq.norm_squared() + q.dot(ddq)),
            reach: rho,
            kink: None,
            along: Some(dq.norm()),
            swing: None,
            free: T::zero(),
        };
    }
    // `ρ′ = e·Πp′` and `ρ″ = (|Πp′|² − ρ′²)/ρ + e·Πp″`, `e` the way out.
    let e = q / rho;
    let r1 = e.dot(dq);
    let across = (dq - e * r1).norm();
    let r2 = across.powi(2) / rho + e.dot(ddq);
    match spine {
        Spine::Line(_) => unreachable!("read above"),
        Spine::Circle { radius, .. } => {
            let off = if far { rho + radius } else { rho - radius };
            Reading {
                d: (off.powi(2) + h.powi(2)).sqrt(),
                g1: two * (off * r1 + h * h1),
                g2: two * (r1.powi(2) + off * r2 + h1.powi(2) + h * h2),
                reach: (rho.powi(2) + h.powi(2)).sqrt(),
                kink: Some(rho),
                along: Some((r1.powi(2) + h1.powi(2)).sqrt()),
                swing: Some((across, off.abs())),
                // `offset·p′ = w·p′ − R₂ e·Πp′` for a foot along `e`.
                free: {
                    let spread = (rho.powi(2) + h.powi(2)).sqrt() + radius;
                    let least = w.dot(dp).abs() - radius * dq.norm();
                    least / (big.powi(2) + spread.powi(2)).sqrt()
                },
            }
        }
        Spine::Cone { cos, sin, .. } => {
            let tilt = if far { -sin } else { sin };
            let g = rho * cos - h * tilt;
            let g1 = r1 * cos - h1 * tilt;
            let g2 = r2 * cos - h2 * tilt;
            Reading {
                d: g.abs(),
                g1: two * g * g1,
                g2: two * (g1.powi(2) + g * g2),
                reach: g.abs(),
                kink: Some(rho),
                along: None,
                swing: Some((across, cos * g.abs())),
                // `g′ = cos α e·Πp′ ∓ sin α h′` for a foot along `e`.
                free: sin * h1.abs() - cos * dq.norm(),
            }
        }
    }
}

/// One sweep's frame: what it reads and at which band.
struct Sweep<'a, T: Real> {
    core: Core<T>,
    spine: Spine<T>,
    levels: [T; 2],
    rows: &'a GapRows,
    band: Band,
}

/// What one cell's branch reads.
enum Cell<T: Real> {
    Clear,
    Tangent(Gap<T>),
    Open(Reading<T>),
}

impl<T: Decide> Sweep<'_, T> {
    fn positive_as(&self, name: &'static str, m: Margin<T>) -> bool {
        matches!(decide(name, m, self.band), Ok(Sign::Positive))
    }

    /// **A slope of `G` as how far the partner moves to undo it** (module
    /// docs, what a cell reads): `slope`, a bound on `|G′|`, over
    /// twice the most `offset·p′` changes per metre the partner is moved,
    /// anywhere within `w` of the reading.
    fn askew(&self, r: &Reading<T>, slope: T, w: T) -> T {
        let big = self.core.circle.radius();
        let reach = big * w;
        // A turn at the lever `R` tilts the offset against the core: `D`.
        let turned = r.d + reach;
        let (along, foot) = match (r.swing, r.kink) {
            (Some((across, arm)), Some(rho)) => {
                // Over the cell `ρ` and the arm move by `reach` at most,
                // and the meridian plane turns, swapping the velocity's
                // two parts, by `reach/ρ`.
                let near = rho - reach;
                let turn = reach / near * big + reach;
                let foot = (across + turn).min(big) * (arm + reach) / near;
                (r.along.map(|along| along + turn), foot)
            }
            _ => (r.along.map(|along| along + reach), T::zero()),
        };
        let along = along.map_or(T::zero(), |along| along.min(big));
        let pull = (along.powi(2) + foot.powi(2) + turned.powi(2)).sqrt();
        slope / (T::from_f64(2.0) * pull)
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

    /// One branch over the cell of half-width `w` about `m`, `padded` its
    /// ends moved out by half its width each.
    fn cell(&self, far: bool, m: T, w: T, padded: (T, T)) -> Cell<T> {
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
            Margin::of(r.d.max(self.levels[1])),
            self.band,
        ) {
            return Cell::Tangent(Gap::Tangent {
                margin,
                at: self.core.point(m),
            });
        }
        // The offset at every point of the cell is at least `askew` long
        // along the core, so a move to tangency undoes that and brings the
        // rest of it, `√(D² − askew²)`, to a level (a cone's does not lean:
        // all of `D`). `D`'s Taylor bound stays tight where `D` is small
        // and `R·w` is not.
        let free = r.free - T::from_f64(2.0) * reach;
        let (askew, (d_lo, d_hi)) = match self.third(r, reach) {
            Some(third) => {
                let slope = r.taylor(third, w).least_slope;
                (self.askew(&r, slope, w).max(free), r.spread(third, w))
            }
            None => (free, ((r.d - reach).max(T::zero()), r.d + reach)),
        };
        let askew = askew.max(T::zero());
        let square = |d: T| {
            r.along
                .map_or(d, |_| (d.powi(2) - askew.powi(2)).max(T::zero()).sqrt())
        };
        let (d_lo, d_hi) = (square(d_lo), square(d_hi));
        let apart = |level: T| (level - d_hi).max(d_lo - level).max(T::zero());
        let off = apart(self.levels[0]).min(apart(self.levels[1]));
        if self.positive_as(
            self.rows.clear(),
            Margin::of((off.powi(2) + askew.powi(2)).sqrt()),
        ) {
            return Cell::Clear;
        }
        // A turn on a cut between two cells is inside the padding of each.
        self.turn_in(far, padded)
            .map_or(Cell::Open(r), Cell::Tangent)
    }

    /// **A turn of `D` inside `[lo, hi]`**, where `G′` reads proved
    /// opposite signs at the ends: a critical point lies in the bracket the
    /// sign change bisects to, and the gap is decided on `D`'s bound over
    /// it.
    fn turn_in(&self, far: bool, (lo, hi): (T, T)) -> Option<Gap<T>> {
        let two = T::from_f64(2.0);
        let side = |phi: T| {
            let slope = read(self.core, self.spine, far, phi).g1;
            geom_core::k_stats::prove(GAP_TURN_SLOPE, Margin::sign_of(slope))
        };
        let (start, end) = (side(lo).ok()?, side(hi).ok()?);
        if start == end || start == Sign::Zero || end == Sign::Zero {
            return None;
        }
        let (a, b) = sign_change(&|phi| Side::of(side(phi), start), (lo, hi));
        let (mid, h) = ((a + b) / two, (b - a) / two);
        let r = read(self.core, self.spine, far, mid);
        let reach = self.core.circle.radius() * h;
        let (d_lo, d_hi) = self
            .third(r, reach)
            .map_or((r.d - reach, r.d + reach), |third| r.spread(third, h));
        self.levels.into_iter().find_map(|level| {
            let bound = (d_lo - level).abs().max((d_hi - level).abs());
            match decide_reported(self.rows.gap(), Margin::of(bound), self.band) {
                Ok(Decided {
                    sign: Sign::Zero,
                    margin,
                }) => Some(Gap::Tangent {
                    margin,
                    at: self.core.point(mid),
                }),
                _ => None,
            }
        })
    }

    /// **The escalation of a cell no test settled**: the gap read over the
    /// cell, `|D(m) − L| ∓ R·w` for the nearer level.
    /// Bounds that straddle the band escalate as one straddle; bounds both
    /// decided `Zero` stand for a critical value no reading certified, a
    /// `Zero` the gap cannot pass.
    fn floor_refusal(&self, r: Reading<T>, reach: T) -> Indeterminate {
        let (lower, upper) = r.apart(self.levels, reach);
        let bound = |m: T| decide_reported(self.rows.gap(), Margin::of(m), self.band);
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

/// **The critical gap of the core `core` against `spine`**, at the
/// levels `ρ₁ + ρ₂` and `|ρ₁ − ρ₂|` of the two offsets `radii` (module
/// docs).
///
/// # Errors
///
/// The [`Indeterminate`] of the first cell the sweep could not settle
/// at its floor or its budget, where no cell decided a tangency.
pub(crate) fn critical_gap<T: Decide>(
    core: Core<T>,
    spine: Spine<T>,
    [ra, rb]: [T; 2],
    rows: &GapRows,
    band: Band,
) -> Result<Gap<T>, Indeterminate> {
    let sweep = Sweep {
        core,
        spine,
        levels: [ra + rb, (ra - rb).abs()],
        rows,
        band,
    };
    let branches: &[bool] = match spine {
        Spine::Circle { .. } | Spine::Cone { .. } => &[false, true],
        Spine::Line(_) => &[false],
    };
    // A cell is a dyadic part of the turn, its middle and half its width as
    // exact fractions, so a corner is read once however fine the cell.
    let at = |x: f64| T::tau() * T::from_f64(x);
    let half = 0.5 / GAP_START as f64;
    let cells = (0..GAP_START).map(|k| ((2 * k + 1) as f64 * half, half));
    let mut spent = 0;
    let mut held: Option<Indeterminate> = None;
    // Coarse cells first: a touch is read at the first cell that reaches
    // it, before the cells beside it are cut to the floor.
    let mut open: std::collections::VecDeque<(f64, f64)> = cells.collect();
    while let Some((x, half)) = open.pop_front() {
        spent += 1;
        let (w, m) = (at(half), at(x));
        let padded = (at(x - 2.0 * half), at(x + 2.0 * half));
        // The cell's branches, a ladder ([`climb`]) whose answer is the
        // first tangent branch, which names the gap (`Answering::First`);
        // a branch the cell leaves open is kept, and bisects the cell
        // where none is tangent.
        let r = match climb(Answering::First, branches, |&far| {
            match sweep.cell(far, m, w, padded) {
                Cell::Clear => Rung::Passes,
                Cell::Tangent(gap) => Rung::Answers(gap),
                Cell::Open(r) => Rung::InBand(r),
            }
        }) {
            Climb::Answered { answer, .. } => return Ok(answer),
            Climb::Passed => continue,
            Climb::Undecided(r) => r,
        };
        let reach = core.circle.radius() * w;
        if spent >= GAP_CELLS {
            return Err(held.unwrap_or_else(|| sweep.floor_refusal(r, reach)));
        }
        let floored = matches!(
            decide(rows.floor(), Margin::of(reach * T::from_f64(4.0)), band),
            Ok(Sign::Zero)
        );
        if floored {
            held.get_or_insert_with(|| sweep.floor_refusal(r, reach));
        } else {
            let half = 0.5 * half;
            open.extend([(x - half, half), (x + half, half)]);
        }
    }
    held.map_or(Ok(Gap::Transverse), Err)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A core of radius 2 about the origin, square to z, and an axis
    /// through `(x, y, z)` along `dir`.
    fn core() -> Core<f64> {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let ring = geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness());
        Core::of(&frame, ring.major())
    }

    fn axis(origin: Point3<f64>, dir: Vec3<f64>) -> geom::Line<f64> {
        let frame = geom::Frame::new(origin, dir, dir.orthonormal_basis().0);
        geom::Line {
            origin,
            dir: frame.axis_unit(),
        }
    }

    fn sweep(spine: Spine<f64>, levels: [f64; 2]) -> Sweep<'static, f64> {
        Sweep {
            core: core(),
            spine,
            levels,
            rows: &crate::rows::TT_GAP,
            band: Band::new(1e-9, 1e-8).unwrap(),
        }
    }

    fn spines() -> [Spine<f64>; 3] {
        let axis = axis(
            Point3::new(0.7, -0.4, 0.3),
            Vec3::new(0.3, 0.5, 0.8).normalize(),
        );
        let (sin, cos) = 0.6f64.sin_cos();
        [
            Spine::Line(axis),
            Spine::Circle { axis, radius: 1.3 },
            Spine::Cone { axis, cos, sin },
        ]
    }

    /// **`G′` and `G″` are the derivatives of `D²`**, on each branch of
    /// each spine.
    #[test]
    fn the_slopes_are_the_squared_distances() {
        for spine in spines() {
            for far in [false, true] {
                for k in 0..17 {
                    let phi = 0.37 * f64::from(k);
                    let at = |phi: f64| read(core(), spine, far, phi);
                    let h = 1e-4;
                    let (a, r, b) = (at(phi - h), at(phi), at(phi + h));
                    let square = |r: Reading<f64>| r.d * r.d;
                    let slope = (square(b) - square(a)) / (2.0 * h);
                    let bend = (b.g1 - a.g1) / (2.0 * h);
                    assert!((slope - r.g1).abs() < 1e-5, "{spine:?} {phi}: {slope}");
                    assert!((bend - r.g2).abs() < 1e-4, "{spine:?} {phi}: {bend}");
                }
            }
        }
    }

    /// **The lean moves by no more than the partner does**: each spine
    /// shifted, or turned about the core point at the lever `R`, by
    /// `1e-6` moves the length the slope reads by at most twice that.
    /// The spine crossing the core within `1e-7` is among them, where
    /// `D′` moves by metres.
    #[test]
    fn a_lean_moves_as_far_as_its_partner() {
        let step = 1e-6;
        let near = Spine::Line(axis(
            Point3::new(2.0, 1e-7, 0.0),
            Vec3::new(0.2, 0.9, 0.4).normalize(),
        ));
        for spine in spines().into_iter().chain([near]) {
            for k in 0..60 {
                let phi = 0.11 * f64::from(k % 10);
                let p = core().point(phi);
                let way = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()][k as usize % 3];
                let moved = |line: geom::Line<f64>| {
                    if k % 2 == 0 {
                        axis(line.origin + way * step, line.dir.get())
                    } else {
                        let angle = step / 2.0;
                        let turn = |v: Vec3<f64>| {
                            v * angle.cos()
                                + way.cross(v) * angle.sin()
                                + way * (way.dot(v) * (1.0 - angle.cos()))
                        };
                        axis(p + turn(line.origin - p), turn(line.dir.get()))
                    }
                };
                let to = match spine {
                    Spine::Line(line) => Spine::Line(moved(line)),
                    Spine::Circle { axis, radius } => Spine::Circle {
                        axis: moved(axis),
                        radius,
                    },
                    Spine::Cone { axis, cos, sin } => Spine::Cone {
                        axis: moved(axis),
                        cos,
                        sin,
                    },
                };
                let lean = |spine| {
                    let r = read(core(), spine, false, phi);
                    sweep(spine, [1.0, 1.0]).askew(&r, r.g1, 0.0)
                };
                let by = (lean(to) - lean(spine)).abs();
                assert!(by < 2.0 * step, "{spine:?} at {phi}, way {k}: moved {by:e}");
            }
        }
    }

    /// **A lean read whatever the azimuth is no more than any foot's.**
    #[test]
    fn a_free_lean_is_under_every_branchs() {
        for spine in spines() {
            for far in [false, true] {
                for k in 0..200 {
                    let r = read(core(), spine, far, 0.0314 * f64::from(k));
                    let own = sweep(spine, [1.0, 1.0]).askew(&r, r.g1.abs(), 0.0);
                    assert!(r.free <= own + 1e-12, "{spine:?} {k}: {} {own}", r.free);
                }
            }
        }
    }
}
