//! **The gap of a torus pair** (module docs of [`super`], the torus
//! poses): whether the two surfaces are tangent, read on their spines by a
//! sweep of the torus's core angle. It serves the pairs whose critical
//! values have no closed form, a cylinder's, a cone's or a torus's
//! partner; a sphere's spine is a point, whose critical values against a
//! core circle are its two meridian distances ([`super::torus`]).
//!
//! It decides whether the pair is tangent, and says nothing of whether a
//! given curve on both surfaces runs along the tangency within ε.
//!
//! # Offset duality
//!
//! A cylinder and a torus are each the points at distance `ρ` from a
//! spine: a line, a core circle. At a common point the normal of each
//! passes through its spine's nearest point, so two such surfaces are
//! tangent exactly where an offset between the spines, from a point `q` of
//! one to a point `p` of the other, stands square to both and is `ρ₁ + ρ₂`
//! or `|ρ₁ − ρ₂|` long, the two **levels**.
//!
//! A cone is its own spine, at distance zero, so its levels are both the
//! torus's `r`. Its feet from a point `p` off its axis are on the two
//! lines of the double cone in `p`'s meridian plane, at signed distances
//! `g± = ρ cos α ∓ h sin α` (`ρ` and `h` the point's distance from the
//! axis and station along it from the apex), each line whole and lying on
//! the double cone, so every foot is on the surface, the apex's included.
//!
//! The torus's core circle is swept by its angle `φ`. At each point `p(φ)`
//! the foot on the partner's spine is the line's, or the circle's nearest
//! and farthest in `p`'s meridian half-plane, so `D(φ) = |p(φ) − q(φ)|`,
//! one function per branch of the foot, is the length of an offset already
//! square to the partner's spine. What is left to ask of it is its length
//! and whether it is square to the core.
//!
//! # What a cell reads
//!
//! **How far must the partner be moved for the two surfaces to be tangent
//! at a core point of the cell?** A move is a shift by `s` and a turn by
//! `θ`, `√(s² + (Rθ)²)` long, the turn levered at the core's radius `R`
//! (D4's `θ·r`). The cell reads a lower bound on it, to first order in the
//! move. A tangency's offset is square to the core, `(p − q)·p′ = 0`, and a
//! level `L` long, so the move has two parts, square to each other:
//!
//! - the **lean** `a = |(p − q)·p′| / pull`, how far the offset leans along
//!   the core, over the most a metre of move changes that product by
//!   ([`Sweep::lean`]). `(p − q)·p′` is `G′/2`, `G = D²`;
//! - the **miss**, what is left of the offset against a level:
//!   `|√(D² − a²) − L|`, or `|D − L|` for a cone, whose offset is its wall's
//!   own normal and does not lean as the partner shifts.
//!
//! The move is a length that changes by about a metre per metre the pose
//! moves, whatever `D` is and however nearly two critical points merge, so
//! it is decided on its value as read. Within a few ε of the partner's axis
//! a move turns the foot by a finite angle, which the first order does not
//! see, so there the lean may be more than the move that undoes it, by at
//! most `π/2`. What is decided of the critical values, below, does not rest
//! on it: it takes only that the lean is nothing at one. The slope `D′ = G′/2D` is not such a
//! length: where the cores nearly cross, a small move turns the offset right
//! round.
//!
//! On a cell of half-width `w` about `m`, `D` moves by at most `R·w`, and
//! off the kinks `G` and `G′` are bounded by Taylor's theorem from `G′(m)`,
//! `G″(m)` and a bound on `|G‴|` ([`Sweep::third`]). Across a kink, where
//! the core crosses the partner's axis, every azimuth is a foot, and the
//! lean is read whatever the azimuth ([`Round::free`]).
//!
//! # What decides
//!
//! At a critical point of `D` the lean is nothing and the move is `|D − L|`,
//! first order or not: a cell that holds one reads no lean and clears on
//! `|D − L|` alone. So a turn whose every cell clears the band has no
//! critical value within it: [`Gap::Transverse`].
//!
//! [`Gap::Tangent`] is a critical value within the zero band of a level,
//! read two ways:
//!
//! - **a turn** ([`Sweep::turn_in`]): `G′` reads proved opposite signs at
//!   two angles, and `D` over the bracket their sign change closes to is
//!   within the band of a level;
//! - **the least distance**, always a critical value and no larger than `D`
//!   anywhere: `D(m)` and the level `|ρ₁ − ρ₂|` both within the band.
//!
//! Beside a fold, where two critical points merge, a pair may stand a move
//! within the band from a tangency that no critical value of its own shows.
//! No cell there clears. It escalates, or, within rounding of the fold,
//! where the slope's own sign is rounding, a turn may read the tangency that
//! stands that near.
//!
//! # The walk
//!
//! The turn is cut into cells whose ends are integer stations ([`Arc`]), so
//! two cells that meet read the one place there, and coarse cells are read
//! before fine ones, so that a tangency is found before the cells beside it
//! are cut. A cell neither clear nor tangent is halved, down to a floor
//! where its half spans a quarter of the zero band of the core or its
//! middle is no place of its own ([`GAP_FINEST`]): there it escalates
//! ([`Sweep::refusal`]), and the escalation is held, since a tangency found
//! anywhere outranks it.
//!
//! The cells one sweep reads are capped ([`GAP_CELLS`]). The cell that
//! spends the cap is asked for its floor first, then ends the walk: on the
//! held escalation where any cell came to the floor, and otherwise on the
//! cap ([`GapRefusal::Spent`]), since then no reading is why it stopped.
//!
//! # What is trusted
//!
//! Each reading is a length read about the partner's own anchor
//! ([`about_the_anchor`]), so its rounding is that of the pose's own size
//! and the world origin is not read, and nothing is charged for it (DESIGN
//! `[simple.conditioned]`). An enclosure scalar holds its own.
//!
//! The verdict log holds the answer alone, one verdict under the pair's
//! `gap` row, `Zero` tangent and `Positive` transverse, so every scalar
//! that answers alike logs alike. A refusal splices the cells' readings
//! back, since they are its cause.

pub(crate) use crate::rows::GapRows;
use geom::Conic as _;
use geom_core::bisect::{Budget, Exhausted, Step, bisect_breadth_within};
use geom_core::decision::{Escalation, Names};
use geom_core::k_stats::{decide, decide_reported, gate_rejection, prove, straddle};
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, SizedPass, Vec3,
};

use crate::piece::{Ends, Side, Taylor, sign_change};
use geom_core::ladder::{Answering, Climb, Rung, climb};

/// The halvings of the turn the first cut makes: 32 cells.
// work-bound: unspendable — every cell is read, and where the halving starts from turns on how many
const GAP_START: u32 = 5;
/// The halvings of the turn past which the sweep cuts no cell: its middle is
/// then a few ulps of the angle from its ends. A core so large that this
/// many halvings leave its cells wider than the band comes here first.
// work-bound: construction — of two tori the other order is swept in its place, and its margin is the one told; everywhere else it refuses
const GAP_FINEST: u32 = 50;
/// The most cells one sweep reads before it refuses an open cell it could
/// still halve. Of two tori the other order is swept where one stops, at
/// this or at its floor (`torus_gap`), so a tangency that both
/// orders can read is told at the margin of the first that does.
// work-bound: construction — of two tori the other order is swept in its place, and its margin is the one told; everywhere else it refuses
const GAP_CELLS: Cap = Cap::new(
    &Counted {
        name: "gap_cells",
        unit: "cells of the torus's turn",
    },
    1 << 14,
);

geom_core::decisions! {
    /// What the critical gap's sweep reads of its derivative.
    pub enum GapSweepRead {
        /// `G′`'s sign beside a cell and at a halving towards a turn,
        /// proved.
        TurnSlope,
    }
}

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
pub enum Gap {
    /// Every critical value stands past the band from both levels.
    Transverse,
    /// A critical value stands within the zero band of a level: the
    /// surfaces are tangent.
    Tangent {
        /// The verdict's margin: the bound on the gap that was decided
        /// `Zero` (module docs).
        margin: MarginDiag,
    },
}

/// **The pose moved so that the partner's anchor is the origin**: the
/// core's centre at its offset from the anchor, which for a line is first
/// slid along it to the foot of the centre. The offset is one difference of
/// stored coordinates, and no later reading is.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn about_the_anchor<T: Real>(core: Core<T>, spine: Spine<T>) -> (Core<T>, Spine<T>) {
    let centre = core.circle.frame().origin();
    let at_origin = |axis: geom::Line<T>| geom::Line {
        origin: Point3::origin(),
        dir: axis.dir,
    };
    let (offset, spine) = match spine {
        Spine::Line(line) => {
            let (offset, along) = (centre - line.origin, line.dir.get());
            (
                offset - along * offset.dot(along),
                Spine::Line(at_origin(line)),
            )
        }
        Spine::Circle { axis, radius } => (
            centre - axis.origin,
            Spine::Circle {
                axis: at_origin(axis),
                radius,
            },
        ),
        Spine::Cone { axis, cos, sin } => (
            centre - axis.origin,
            Spine::Cone {
                axis: at_origin(axis),
                cos,
                sin,
            },
        ),
    };
    let circle = core
        .circle
        .placed(|frame| frame.with_origin(Point3::origin() + offset));
    (Core { circle }, spine)
}

/// **A cell of the turn**: the arc from station `k` to `k + 1` of the
/// `2^depth` that cut the whole turn.
#[derive(Clone, Copy, Debug)]
struct Arc {
    k: u64,
    depth: u32,
}

impl Arc {
    /// The first cut.
    fn first() -> impl Iterator<Item = Self> {
        (0..1 << GAP_START).map(|k| Self {
            k,
            depth: GAP_START,
        })
    }

    fn halves(self) -> [Self; 2] {
        let depth = self.depth + 1;
        [2 * self.k, 2 * self.k + 1].map(|k| Self { k, depth })
    }

    /// The angle of station `k` of `2^depth`: one number for one place, at
    /// whatever depth it is named.
    fn angle<T: Real>(k: u64, depth: u32) -> T {
        T::tau() * (T::integer(k) / T::integer(1_u64 << depth))
    }

    /// The cell's ends moved out by half its width, so that a turn on the
    /// cut between two cells is inside both.
    fn padded<T: Real>(self) -> (T, T) {
        let depth = self.depth + 1;
        let round = |k: u64| Self::angle::<T>(k, depth);
        // The first cell's reaches back past the turn's start.
        let from = match self.k {
            0 => -round(1),
            k => round(2 * k - 1),
        };
        (from, round(2 * self.k + 3))
    }

    fn middle<T: Real>(self) -> T {
        Self::angle(2 * self.k + 1, self.depth + 1)
    }

    fn half_width<T: Real>(self) -> T {
        Self::angle(1, self.depth + 1)
    }
}

/// **One branch of the offset read at one angle**: its length `D`, and
/// `G = D²`'s first two derivatives there, in metres squared per radian.
#[derive(Clone, Copy, Debug)]
struct Reading<T: Real> {
    d: T,
    g1: T,
    g2: T,
    /// `|p − c|` for the circle, `D` for the line and the cone: what
    /// `G‴`'s bound reads.
    reach: T,
    /// The core's velocity where a shift of the partner reads it: `|Πp′|`
    /// for the line, its part in the foot's meridian plane for the circle.
    /// `None` for the cone (module docs).
    along: Option<T>,
    /// What a partner about an axis adds.
    round: Option<Round<T>>,
}

/// **A foot that turns about the partner's axis** as the core point moves.
#[derive(Clone, Copy, Debug)]
struct Round<T: Real> {
    /// The core point's distance `ρ` from the axis: zero at a kink.
    rho: T,
    /// The core's speed across the foot's meridian plane, and the arm the
    /// foot swings by it: a shift across the plane turns the foot by its
    /// own length over `ρ`, and `(p − q)·p′` by that turn times the two.
    /// `|ρ ∓ R₂|` for the circle, `D cos α` for the cone.
    across: T,
    arm: T,
    /// A lower bound on the lean whatever the foot's azimuth, negative
    /// where it bounds nothing. It moves by at most `2R` a radian.
    ///
    /// For the circle, `(p − q)·p′ = w·p′ − R₂ ê·Πp′`, `ê` the way to the
    /// foot, so it is at least `|w·p′| − R₂|Πp′|`, and a move changes it by
    /// at most `√(R² + s²)` a metre, `s = |w| + R₂` as long as any offset.
    /// `w·p′` moves by at most `R(|w| + R)` a radian and `R₂|Πp′|` by `R₂R`.
    /// For the cone, `g′ = cos α ê·Πp′ ∓ h′ sin α`, which a unit turn at the
    /// lever `R` moves by one.
    free: T,
}

impl<T: Real> Round<T> {
    /// The least `ρ` can be within `reach` metres of core.
    fn least_rho(&self, reach: T) -> T {
        self.rho - reach
    }
}

/// The core point `w` from the partner's anchor, its velocity and its
/// acceleration by the angle.
struct Motion<T: Real> {
    w: Vec3<T>,
    dp: Vec3<T>,
    ddp: Vec3<T>,
}

impl<T: Real> Motion<T> {
    /// The motion flat on the plane square to `axis`.
    fn flat(&self, axis: Vec3<T>) -> Self {
        let flat = |v: Vec3<T>| axis.cross(v.cross(axis));
        Self {
            w: flat(self.w),
            dp: flat(self.dp),
            ddp: flat(self.ddp),
        }
    }
}

/// **The distance `ρ` of the core point from an axis** and how it moves.
struct Radial<T: Real> {
    /// `ρ` and its first two derivatives by the angle.
    rho: [T; 3],
    /// The core's speed across the meridian plane.
    across: T,
    /// The core's speed flat on the axis's plane, `|Πp′|`: read whole and
    /// not from `ρ′` and `across`, which have no value at a kink.
    speed: T,
}

/// `ρ′ = ê·q′` and `ρ″ = |q′ − ê ρ′|²/ρ + ê·q″`, `q` the point flat on the
/// axis's plane and `ê` its direction. No term is a difference of squares,
/// so each keeps its digits as `ρ` falls.
fn radial<T: Real>(m: &Motion<T>, axis: Vec3<T>) -> Radial<T> {
    let q = m.flat(axis);
    let (out, rho) = q.w.direction_and_length();
    let r1 = out.dot(q.dp);
    let across = (q.dp - out * r1).norm();
    Radial {
        rho: [rho, r1, across.powi(2) / rho + out.dot(q.ddp)],
        across,
        speed: q.dp.norm(),
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn read<T: Real>(core: Core<T>, spine: Spine<T>, far: bool, phi: T) -> Reading<T> {
    let p = core.circle.point_at(phi);
    let m = Motion {
        w: p - Point3::origin(),
        dp: core.circle.derivative_at(phi),
        ddp: core.circle.frame().origin() - p,
    };
    let big = core.circle.radius();
    let two = T::from_f64(2.0);
    match spine {
        Spine::Line(line) => {
            let Motion { w, dp, ddp } = m.flat(line.dir.get());
            let d = w.norm();
            Reading {
                d,
                g1: two * w.dot(dp),
                g2: two * (dp.norm_squared() + w.dot(ddp)),
                reach: d,
                along: Some(dp.norm()),
                round: None,
            }
        }
        Spine::Circle { axis, radius } => {
            let axis = axis.dir.get();
            let Radial {
                rho: [rho, r1, r2],
                across,
                speed,
            } = radial(&m, axis);
            let [h, h1, h2] = [m.w, m.dp, m.ddp].map(|v| v.dot(axis));
            let out = if far { rho + radius } else { rho - radius };
            let reach = m.w.norm();
            let spread = reach + radius;
            Reading {
                d: (out.powi(2) + h.powi(2)).sqrt(),
                g1: two * (out * r1 + h * h1),
                g2: two * (r1.powi(2) + out * r2 + h1.powi(2) + h * h2),
                reach,
                along: Some((r1.powi(2) + h1.powi(2)).sqrt()),
                round: Some(Round {
                    rho,
                    across,
                    arm: out.abs(),
                    free: (m.w.dot(m.dp).abs() - radius * speed)
                        / (big.powi(2) + spread.powi(2)).sqrt(),
                }),
            }
        }
        Spine::Cone { axis, cos, sin } => {
            // `g = ρ cos α ∓ h sin α`, the near branch `−`, and `G = g²`.
            let axis = axis.dir.get();
            let Radial {
                rho: [rho, r1, r2],
                across,
                speed,
            } = radial(&m, axis);
            let tilt = if far { -sin } else { sin };
            let [h, h1, h2] = [m.w, m.dp, m.ddp].map(|v| v.dot(axis));
            let g = rho * cos - tilt * h;
            let g1 = r1 * cos - tilt * h1;
            let g2 = r2 * cos - tilt * h2;
            Reading {
                d: g.abs(),
                g1: two * g * g1,
                g2: two * (g1.powi(2) + g * g2),
                reach: g.abs(),
                along: None,
                round: Some(Round {
                    rho,
                    across,
                    arm: cos * g.abs(),
                    free: sin * h1.abs() - cos * speed,
                }),
            }
        }
    }
}

/// The sweep's fixed data.
struct Sweep<'a, N, T: Real> {
    core: Core<T>,
    spine: Spine<T>,
    levels: [T; 2],
    rows: &'a GapRows<N>,
    band: Band,
}

/// **Bounds on the gap over a cell**: the least it can be, which clears the
/// cell where it reads past the band, and the most.
#[derive(Clone, Copy, Debug)]
struct Apart<T: Real> {
    least: T,
    most: T,
}

/// What one cell's branch reads. An open one carries the bounds that did
/// not clear it, so a refusal reads the very number the test read
/// ([`Sweep::refusal`]).
enum Cell<T: Real> {
    Clear,
    Tangent(Gap),
    Open(Apart<T>),
}

/// **Why a sweep decided no gap.** Where it met both, the floor is said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GapRefusal {
    /// The first cell no test settled at the sweep's floor.
    Undecided(Indeterminate),
    /// The cells it may read are spent ([`GAP_CELLS`]), one still open that
    /// it could halve, and none at the floor.
    Spent(RanOut),
}

impl<N: Names, T: Decide> Sweep<'_, N, T> {
    fn read(&self, far: bool, phi: T) -> Reading<T> {
        read(self.core, self.spine, far, phi)
    }

    /// The core's length over an angle `w`, which `D` moves by no more than.
    fn reach(&self, w: T) -> T {
        self.core.circle.radius() * w
    }

    /// Whether `length` reads `sign` on the band; an undecided one does not.
    fn reads(&self, name: N, length: T, sign: Sign) -> bool {
        matches!(decide(name, Margin::of(length), self.band), Ok(read) if read == sign)
    }

    /// The tangency a bound on the gap of `bound` metres reads, where that
    /// is within the zero band.
    fn within(&self, bound: T) -> Option<Gap> {
        match decide_reported(self.rows.gap(), Margin::of(bound), self.band) {
            Ok(Decided {
                sign: Sign::Zero,
                margin,
                ..
            }) => Some(Gap::Tangent { margin }),
            _ => None,
        }
    }

    /// **`G‴`'s bound over a window `reach` metres of core about a
    /// reading**, where `G` is smooth there: `None` where the window may
    /// hold a kink. With `|p′| = |p″| = |p‴| = R` and `p′·p″ = 0`,
    /// `⟨Πw, Πw⟩‴ = 2(3⟨Πp′, Πp″⟩ + ⟨Πw, Πp‴⟩)` is at most
    /// `2R(3R + |Πw|)`, and for the circle `ρ‴`, from `ρ = √S`, at most
    /// `(3R² + ρR)/ρ + 3R(R² + ρR)/ρ² + 3R³/ρ²` over `ρ ≥ ρ_lo`. For the
    /// cone, `G‴ = 2(3g′g″ + g·g‴)` with `|g′| ≤ R`, `|g″| ≤ cos α·(2R²/ρ
    /// + R) + sin α·R` and `|g‴| ≤ cos α·ρ‴ + sin α·R`.
    fn third(&self, r: &Reading<T>, reach: T) -> Option<T> {
        let big = self.core.circle.radius();
        let (two, three) = (T::from_f64(2.0), T::from_f64(3.0));
        let far = r.reach + reach;
        // Proved, not decided on the band: `ρ_lo` is a divisor and no
        // reading of the pose, so any positive one holds the bound.
        let smooth_lo = |round: Round<T>| {
            let lo = round.least_rho(reach);
            matches!(
                prove(self.rows.smooth(), Margin::sign_of(lo)),
                Ok(Sign::Positive)
            )
            .then_some(lo)
        };
        let rho3 = |lo: T| {
            (three * big.powi(2) + lo * big) / lo
                + three * big * (big.powi(2) + lo * big) / lo.powi(2)
                + three * big.powi(3) / lo.powi(2)
        };
        match (self.spine, r.round) {
            (Spine::Circle { radius, .. }, Some(round)) => {
                let lo = smooth_lo(round)?;
                // `|w|²‴ = 2w·p‴`, the other terms vanishing on a circle.
                Some(two * far * big + two * radius * rho3(lo))
            }
            (Spine::Cone { cos, sin, .. }, Some(round)) => {
                let lo = smooth_lo(round)?;
                let g2 = cos * (two * big.powi(2) / lo + big) + sin * big;
                let g3 = cos * rho3(lo) + sin * big;
                Some(two * (three * big * g2 + far * g3))
            }
            _ => Some(two * big * (three * big + far)),
        }
    }

    /// **A slope of `G` as the lean it is**: `slope`, a bound on `|G′|`
    /// over the cell of half-width `w` about `r`, over twice the most a
    /// metre of move changes `(p − q)·p′` by anywhere in the cell. Three
    /// effects square to each other make it: a shift in the foot's meridian
    /// plane, a shift across it, which swings the foot about the axis, and a
    /// turn, which swings the offset. Off a kink alone: `ρ` stands past
    /// `R·w`.
    fn lean(&self, r: &Reading<T>, slope: T, w: T) -> T {
        let big = self.core.circle.radius();
        let reach = self.reach(w);
        let turned = r.d + reach;
        // How far the core's velocity moves over the cell: it bends by
        // `reach`, and the meridian plane it is read in turns by `reach/ρ`.
        let (bent, swung) = match r.round {
            Some(round) => {
                let near = round.least_rho(reach);
                let bent = reach / near * big + reach;
                let swung = (round.across + bent).min(big) * (round.arm + reach) / near;
                (bent, swung)
            }
            None => (reach, T::zero()),
        };
        let along = r.along.map_or(T::zero(), |along| (along + bent).min(big));
        let pull = (along.powi(2) + swung.powi(2) + turned.powi(2)).sqrt();
        slope / (T::from_f64(2.0) * pull)
    }

    /// **The move that makes the pair tangent** (module docs) at an offset
    /// `[lo, hi]` long that leans at least `lean`: the lean undone, and what
    /// is left of the offset brought to the nearer level.
    fn least_move(&self, r: &Reading<T>, (lo, hi): (T, T), lean: T) -> T {
        let left = |d: T| match r.along {
            Some(_) => (d.max(T::zero()).powi(2) - lean.powi(2))
                .max(T::zero())
                .sqrt(),
            None => d,
        };
        let (lo, hi) = (left(lo), left(hi));
        let from = |level: T| (level - hi).max(lo - level);
        let miss = from(self.levels[0])
            .min(from(self.levels[1]))
            .max(T::zero());
        (miss.powi(2) + lean.powi(2)).sqrt()
    }

    /// **The gap over a cell, whatever the lean**: `D` moves by at most the
    /// `reach` over it.
    fn apart(&self, r: &Reading<T>, reach: T) -> Apart<T> {
        let [sum, difference] = self.levels.map(|level| (r.d - level).abs());
        Apart {
            least: self.least_move(r, (r.d - reach, r.d + reach), T::zero()),
            most: sum.min(difference) + reach,
        }
    }

    /// One branch over a cell.
    fn cell(&self, far: bool, arc: Arc) -> Cell<T> {
        let w: T = arc.half_width();
        let reach = self.reach(w);
        let r = self.read(far, arc.middle());
        let clears = |least| self.reads(self.rows.clear(), least, Sign::Positive);
        let apart = self.apart(&r, reach);
        if clears(apart.least) {
            return Cell::Clear;
        }
        if let Some(gap) = self.within(r.d.max(self.levels[1])) {
            return Cell::Tangent(gap);
        }
        let free = r
            .round
            .map_or(T::zero(), |round| round.free - T::from_f64(2.0) * reach);
        let (lean, spread) = match self.third(&r, reach) {
            Some(third) => {
                let over = Self::taylor(&r, third, w);
                let lean = self.lean(&r, over.least_slope, w).max(free);
                (lean, Self::spread(&over))
            }
            None => (free, (r.d - reach, r.d + reach)),
        };
        if clears(self.least_move(&r, spread, lean.max(T::zero()))) {
            return Cell::Clear;
        }
        self.turn_in(far, arc.padded())
            .map_or(Cell::Open(apart), Cell::Tangent)
    }

    /// `G`'s bounds over the window of half-width `w` about a reading.
    fn taylor(r: &Reading<T>, third: T, w: T) -> Taylor<T> {
        Taylor::of_values([r.d.powi(2), r.g1, r.g2], third, w)
    }

    /// Bounds on `D` from those on `G`.
    fn spread(over: &Taylor<T>) -> (T, T) {
        (over.least.max(T::zero()).sqrt(), over.most.sqrt())
    }

    /// **A turn of `D` between two angles**, where `G′` reads proved
    /// opposite signs: a critical point lies in the bracket the sign change
    /// closes to, a kink's own among them, and the gap is decided on `D`'s
    /// bounds over it.
    fn turn_in(&self, far: bool, within: (T, T)) -> Option<Gap> {
        let (lo, hi) = self.turn_between(far, within)?;
        let half = (hi - lo) * T::from_f64(0.5);
        let r = self.read(far, geom_core::mid_param(lo, hi));
        let reach = self.reach(half);
        let (lo, hi) = self
            .third(&r, reach)
            .map_or((r.d - reach, r.d + reach), |third| {
                Self::spread(&Self::taylor(&r, third, half))
            });
        self.levels
            .into_iter()
            .find_map(|level| self.within((lo - level).abs().max((hi - level).abs())))
    }

    /// The bracket of a turn between two angles, closed ([`Ends::Closed`]): the
    /// gap's bounds are over all of it, so they are as tight as it is.
    fn turn_between(&self, far: bool, (from, to): (T, T)) -> Option<(T, T)> {
        let slope = |phi: T| {
            prove(
                GapSweepRead::TurnSlope,
                Margin::sign_of(self.read(far, phi).g1),
            )
            .map_err(Escalation::erased)
        };
        let (start, end) = (slope(from).ok()?, slope(to).ok()?);
        if start == end || start == Sign::Zero || end == Sign::Zero {
            return None;
        }
        Some(sign_change(
            &|phi| Side::of(slope(phi), start),
            (from, to),
            Ends::Closed,
        ))
    }

    /// **The escalation of a cell no test settled**, on the bounds that did
    /// not clear it, where the sweep's floor stopped it. Bounds that straddle
    /// the band escalate as one straddle. Otherwise the least gap is `Zero`,
    /// a tangency no reading reached, and a `Zero` the gap cannot pass: it
    /// is never `Positive`, being the number the cell was tested on.
    fn refusal(&self, apart: &Apart<T>) -> Indeterminate {
        let (gap, across) = (self.rows.gap(), self.rows.straddle());
        let bound = |m: T| decide_reported(gap, Margin::of(m), self.band);
        match (bound(apart.least), bound(apart.most)) {
            (Err(e), _) | (_, Err(e)) => N::erase(e),
            (Ok(lower), Ok(upper)) if lower.sign < upper.sign => {
                N::erase(straddle(across, lower, upper, self.band))
            }
            (Ok(lower), Ok(_)) => {
                N::erase(gate_rejection(gap, lower, self.band, SizedPass::Positive))
            }
        }
    }

    /// The sweep itself (module docs), over the cells `allowed`.
    fn run(&self, allowed: Allowed) -> Result<Gap, GapRefusal> {
        let branches: &[bool] = match self.spine {
            Spine::Circle { .. } | Spine::Cone { .. } => &[false, true],
            Spine::Line(_) => &[false],
        };
        let mut cells = Counter::new(allowed);
        let mut held: Option<Indeterminate> = None;
        // The cap is counted in the visit rather than being the walk's
        // `Budget`, so that the cell that spends it is asked for its floor.
        // The walk halves only while it has cells left, so the reads that
        // implies never bind first.
        let mut reads = Budget::implied_by_halvings(1 << GAP_START, allowed.limit());
        let walked = bisect_breadth_within(Arc::first(), &mut reads, |arc| {
            cells.spend(1);
            // The cell's branches, a ladder ([`climb`]) whose answer is the
            // first tangent branch (`Answering::First`); a branch the cell
            // leaves open is kept, and halves the cell where none is
            // tangent.
            let apart = match climb(Answering::First, branches, |&far| {
                match self.cell(far, arc) {
                    Cell::Clear => Rung::Passes,
                    Cell::Tangent(gap) => Rung::Answers(gap),
                    Cell::Open(apart) => Rung::InBand(apart),
                }
            }) {
                Climb::Answered { answer, .. } => return Step::Stop(Ok(answer)),
                Climb::Passed => return Step::Settled,
                Climb::Undecided(apart) => apart,
            };
            let floored = arc.depth >= GAP_FINEST
                || self.reads(
                    self.rows.floor(),
                    self.reach(arc.half_width()) * T::from_f64(4.0),
                    Sign::Zero,
                );
            if floored {
                held.get_or_insert_with(|| self.refusal(&apart));
            }
            if !cells.admits(1) {
                // A gap that is no number, as of a torus placed at none, is
                // read no better in more cells: it keeps its margin.
                let held = held.or_else(|| {
                    let unread = self.refusal(&apart);
                    unread.margin.is_invalid().then_some(unread)
                });
                return Step::Stop(Err(
                    held.map_or(GapRefusal::Spent(cells.ran_out()), GapRefusal::Undecided)
                ));
            }
            if floored {
                return Step::Settled;
            }
            Step::Halve(arc.halves())
        });
        match walked {
            Ok(Some(answer)) => return answer,
            Ok(None) => {}
            Err(Exhausted) => unreachable!("a gap's walk spends its cells before its reads"),
        }
        held.map_or(Ok(Gap::Transverse), |diag| Err(GapRefusal::Undecided(diag)))
    }
}

/// **The gap of the core `core` against `spine`**, at the levels `ρ₁ + ρ₂`
/// and `|ρ₁ − ρ₂|` of the two offsets `radii` (module docs).
///
/// # Errors
///
/// [`GapRefusal`], where no cell decided a tangency.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: the cells' recording is spliced whole where the sweep refuses; an answer is recorded once (k_stats::answered)"
)]
pub(crate) fn critical_gap<N: Names, T: Decide>(
    core: Core<T>,
    spine: Spine<T>,
    [ra, rb]: [T; 2],
    rows: &GapRows<N>,
    band: Band,
) -> Result<Gap, GapRefusal> {
    let (core, spine) = about_the_anchor(core, spine);
    let sweep = Sweep {
        core,
        spine,
        levels: [ra + rb, (ra - rb).abs()],
        rows,
        band,
    };
    let answer = geom_core::k_stats::sealed(|| sweep.run(Allowed::fixed(GAP_CELLS)));
    if answer.look().is_err() {
        return answer.splice();
    }
    let answer = answer.dropped_under("F85");
    if let Ok(gap) = &answer {
        geom_core::k_stats::answered(
            rows.gap(),
            match gap {
                Gap::Tangent { .. } => Sign::Zero,
                Gap::Transverse => Sign::Positive,
            },
        );
    }
    answer
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    /// A core of radius 2 about `(0.7, -0.4, 0.3)`, square to z, read from
    /// an anchor at the origin.
    fn core() -> Core<f64> {
        let centre = Point3::new(0.7, -0.4, 0.3);
        let frame = geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_x());
        let ring = geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness());
        Core::of(&frame, ring.major())
    }

    fn axis(dir: Vec3<f64>) -> geom::Line<f64> {
        let frame = geom::Frame::new(Point3::origin(), dir, dir.orthonormal_basis().0);
        geom::Line {
            origin: Point3::origin(),
            dir: frame.axis_unit(),
        }
    }

    /// Each kind of spine about two axes, the second passing `1e-3` from the
    /// core's own point at angle 0.
    fn spines() -> Vec<Spine<f64>> {
        let (sin, cos) = 0.6f64.sin_cos();
        [Vec3::new(0.3, 0.5, 0.8), Vec3::new(2.7, -0.4 + 1e-3, 0.3)]
            .into_iter()
            .flat_map(|dir| {
                let axis = axis(dir);
                [
                    Spine::Line(axis),
                    Spine::Circle { axis, radius: 1.3 },
                    Spine::Cone { axis, cos, sin },
                ]
            })
            .collect()
    }

    fn sweep(spine: Spine<f64>) -> Sweep<'static, crate::TorusPairRead, f64> {
        Sweep {
            core: core(),
            spine,
            levels: [1.0, 1.0],
            rows: &crate::rows::TT_GAP,
            band: Band::new(1e-9, 1e-8).unwrap(),
        }
    }

    /// The lean at one angle.
    fn lean_at(sweep: &Sweep<'_, crate::TorusPairRead, f64>, r: &Reading<f64>) -> f64 {
        sweep.lean(r, r.g1.abs(), 0.0)
    }

    /// **`G′` and `G″` are the derivatives of `D²`**, on each branch of each
    /// spine.
    #[test]
    fn the_slopes_are_the_squared_distances() {
        for spine in spines() {
            for far in [false, true] {
                for k in 0..17 {
                    let phi = 0.2 + 0.35 * f64::from(k);
                    let at = |phi: f64| read(core(), spine, far, phi);
                    let h = 1e-4;
                    let (a, r, b) = (at(phi - h), at(phi), at(phi + h));
                    let slope = (b.d * b.d - a.d * a.d) / (2.0 * h);
                    let bend = (b.g1 - a.g1) / (2.0 * h);
                    assert!(
                        (slope - r.g1).abs() < 1e-5,
                        "{spine:?} {phi}: {slope} {r:?}"
                    );
                    assert!((bend - r.g2).abs() < 1e-4, "{spine:?} {phi}: {bend} {r:?}");
                }
            }
        }
    }

    /// **A cell's bounds hold at every angle in it**: the lean it reads, and
    /// the lean whatever the azimuth, are no more than the lean at any angle
    /// of the cell, and `D` there is within the spread it reads. Cells of
    /// `1/32` of a turn down to `10⁻⁵` of one, about each spine, one core
    /// passing `1e-3` from its axis. Mutant: the core's velocity taken as
    /// its middle's over the whole cell (`bent` dropped).
    #[test]
    fn a_cells_bounds_hold_at_every_angle_in_it() {
        let mut read_smooth = 0;
        for spine in spines() {
            let sweep = sweep(spine);
            for (far, k) in [false, true]
                .into_iter()
                .flat_map(|far| (0..400).map(move |k| (far, k)))
            {
                let w = core::f64::consts::TAU / 64.0 * 0.5f64.powi(k % 11);
                // Half the cells about the core's nearest approach.
                let m = if k % 2 == 0 {
                    0.0157 * f64::from(k)
                } else {
                    5e-4 + w * 0.3 * f64::from(k - 200)
                };
                let r = sweep.read(far, m);
                let reach = 2.0 * w;
                let free = r.round.map_or(0.0, |round| round.free - 2.0 * reach);
                let smooth = sweep.third(&r, reach).map(|third| {
                    let over = Sweep::<crate::TorusPairRead, f64>::taylor(&r, third, w);
                    let lean = sweep.lean(&r, over.least_slope, w);
                    (lean, Sweep::<crate::TorusPairRead, f64>::spread(&over))
                });
                read_smooth += usize::from(smooth.is_some_and(|(lean, _)| lean > 0.0));
                for i in -20..=20 {
                    let phi = m + w * f64::from(i) / 20.0;
                    let here = sweep.read(far, phi);
                    let lean = lean_at(&sweep, &here);
                    let said = || format!("{spine:?} far {far}, {phi} in {m} ± {w}: {here:?}");
                    // The same slope leans least by the cell's pull.
                    if smooth.is_some() {
                        let (over, at) = (sweep.lean(&r, 1.0, w), sweep.lean(&here, 1.0, 0.0));
                        assert!(over <= at * (1.0 + 1e-12), "{over} past {at}: {}", said());
                    }
                    assert!(free <= lean + 1e-12, "free {free} past {lean}: {}", said());
                    if let Some((least, (lo, hi))) = smooth {
                        assert!(least <= lean + 1e-12, "{least} past {lean}: {}", said());
                        assert!(
                            lo <= here.d + 1e-12 && here.d <= hi + 1e-12,
                            "{lo} to {hi}: {}",
                            said()
                        );
                    }
                }
            }
        }
        assert!(read_smooth > 500, "few cells read a lean: {read_smooth}");
    }

    /// **A turn's bracket is closed over a box too**: a core known to `1e-6`,
    /// whose slope has no side over a stretch of angles about its turn. Each
    /// end is proved on its side, and a place `1e-12` inward of it on none, where an
    /// end a sixty-fourth short stands some `1e-8` off.
    #[test]
    fn a_turn_over_a_box_is_closed_on_the_stretch_that_has_no_side() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let k = Interval::from_f64;
        let centre = Point3::new(
            Interval::from_bounds(0.7 - 1e-6, 0.7 + 1e-6),
            k(-0.4),
            k(0.3),
        );
        let frame = geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_x());
        let ring = geom::RingTorus::fixture(k(2.0), k(1.0), geom_core::Tol::witness());
        let dir = Vec3::new(k(0.3), k(0.5), k(0.8));
        let spine = geom::Frame::new(Point3::origin(), dir, dir.orthonormal_basis().0);
        let sweep = Sweep::<crate::TorusPairRead, Interval> {
            core: Core::of(&frame, ring.major()),
            spine: Spine::Line(geom::Line {
                origin: Point3::origin(),
                dir: spine.axis_unit(),
            }),
            levels: [k(1.0); 2],
            rows: &crate::rows::TT_GAP,
            band: Band::new(1e-9, 1e-8).unwrap(),
        };
        let slope = |phi: f64| sweep.read(false, k(phi)).g1;
        let mut turns = 0;
        for i in 0..32 {
            let [from, to] = [i, i + 1].map(|i| 0.1 + 0.2 * f64::from(i));
            let Some((lo, hi)) = sweep.turn_between(false, (k(from), k(to))) else {
                continue;
            };
            turns += 1;
            let (lo, hi) = (lo.hi(), hi.lo());
            assert!(hi - lo > 1e-9, "({lo}, {hi}) is a stretch");
            for (end, inward) in [(lo, lo + 1e-12), (hi, hi - 1e-12)] {
                let (at, past) = (slope(end), slope(inward));
                assert!(at.lo() > 0.0 || at.hi() < 0.0, "{end}: {at:?}");
                assert!(past.lo() <= 0.0 && past.hi() >= 0.0, "{inward}: {past:?}");
            }
        }
        assert!(turns >= 2, "{turns} turns read");
    }

    /// **The move undoes the lean and brings the rest to a level**: an offset
    /// 10 long that leans 8 is 6 long once squared up, which is a level, so
    /// the move is the lean. A cone's does not shorten: 4 off the level and
    /// a lean of 8, `√80`.
    #[test]
    fn a_move_is_the_lean_and_what_is_left_of_the_offset() {
        for spine in spines() {
            let sweep = Sweep {
                levels: [100.0, 6.0],
                ..sweep(spine)
            };
            let r = sweep.read(false, 0.4);
            let want = match spine {
                Spine::Cone { .. } => 80f64.sqrt(),
                _ => 8.0,
            };
            let got = sweep.least_move(&r, (10.0, 10.0), 8.0);
            assert!((got - want).abs() < 1e-12, "{spine:?}: {got}");
        }
    }

    /// **A cell that does not clear refuses with a type, on the band's outer
    /// edge as anywhere**: a floor's cell at each of 60 places where the core
    /// crosses the partner's axis, the level walked an `f64` at a time across
    /// the place where the least gap leaves the band, from above it and from
    /// below. Each cell clears or refuses, and each walk has both. There no
    /// lean and no slope is read, so the least gap alone clears. Mutant: the
    /// refusal's least gap spelled `|D − L| − reach`, which reads `Positive`
    /// where the test did not, and panics at the gate.
    #[test]
    fn a_cell_on_the_bands_outer_edge_clears_or_refuses() {
        let ulp = |x: f64, k: i64| f64::from_bits(x.to_bits().strict_add_signed(k));
        let (sin, cos) = 0.6f64.sin_cos();
        for k in 0..60 {
            // How `D` rounds against the reach is the cell size's own.
            let depth = 35 + k % 6;
            let arc = Arc {
                k: u64::from(k) << (depth - 6),
                depth,
            };
            let axis = axis(core().circle.point_at(arc.middle()) - Point3::origin());
            for (spine, far) in [
                Spine::Circle { axis, radius: 1.3 },
                Spine::Cone { axis, cos, sin },
            ]
            .into_iter()
            .flat_map(|spine| [(spine, false), (spine, true)])
            {
                let base = sweep(spine);
                let d = base.read(far, arc.middle()).d;
                let off = base.reach(arc.half_width()) + base.band.escalate();
                for edge in [d - off, d + off] {
                    let mut read = [0; 2];
                    for step in -40..=40 {
                        let sweep = Sweep {
                            levels: [ulp(edge, step); 2],
                            ..sweep(spine)
                        };
                        match sweep.cell(far, arc) {
                            Cell::Clear => read[0] += 1,
                            Cell::Open(apart) => {
                                let refused = sweep.refusal(&apart);
                                let rows = [sweep.rows.gap(), sweep.rows.straddle()];
                                assert!(
                                    rows.iter().any(|r| r.predicate() == refused.predicate),
                                    "{refused:?}"
                                );
                                read[1] += 1;
                            }
                            Cell::Tangent(gap) => panic!("{spine:?}: {gap:?}"),
                        }
                    }
                    assert!(
                        read.iter().all(|&n| n > 0),
                        "{spine:?} far {far}, {arc:?}: {read:?}"
                    );
                }
            }
        }
    }

    /// **A sweep that met its floor says so, whatever its cells; one that
    /// spent them first says the cap.** Every cell of this gap stands in the
    /// band's gap. The first cut's 32 cells are wider than the floor and
    /// each of their halves is at it, so the cap falls before the floor at 32
    /// cells and on the cell that comes to it at 33. Mutant: the cap asked
    /// first (the third row says the cap).
    #[test]
    fn a_sweep_that_met_its_floor_and_its_cap_says_the_floor() {
        const fn cells(size: usize) -> Allowed {
            Allowed::fixed(Cap::new(
                &Counted {
                    name: "a_rows_cells",
                    unit: "cells",
                },
                size,
            ))
        }
        let sweep = Sweep {
            levels: [6.0; 2],
            band: Band::new(0.5, 10.0).unwrap(),
            ..sweep(spines()[0])
        };
        let at_the_floor = |got: Result<Gap, GapRefusal>, what: &str| {
            let Err(GapRefusal::Undecided(diag)) = got else {
                panic!("{what}: {got:?}")
            };
            assert_eq!(diag.predicate, sweep.rows.gap().erased(), "{what}");
        };
        at_the_floor(sweep.run(Allowed::fixed(GAP_CELLS)), "the floor alone");
        match sweep.run(cells(32)) {
            Err(GapRefusal::Spent(cap)) => assert_eq!((cap.allowed(), cap.spent()), (32, 32)),
            got => panic!("the cap alone: {got:?}"),
        }
        at_the_floor(sweep.run(cells(33)), "both, on one cell");
        at_the_floor(sweep.run(cells(40)), "both, the floor some cells before");
    }

    /// **A pose within rounding of a fold reads tangent or escalates**: a
    /// pipe whose `D` has two critical points about to be born, `|G′|` no
    /// less than `3·10⁻¹⁶` there and `D` within `10⁻¹⁴` of the level. Its own
    /// critical values stand half a metre and more from the level, so a
    /// reading of them alone would call it transverse, but a move of
    /// rounding's size makes it tangent.
    #[test]
    fn a_pose_within_rounding_of_a_fold_is_not_transverse() {
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(
            Point3::new(32.17227596878287, -38.238880636044925, -1.6530779445582182),
            Vec3::new(
                0.9801023573069992,
                0.1973219890284944,
                -0.021526770475436354,
            ),
            Vec3::new(0.1871918297965392, -0.8827784690900381, 0.43088443156892087),
        );
        let ring = geom::RingTorus::fixture(4.667727742880326, 1.0, tol);
        let dir = Vec3::new(
            0.09245339368947808,
            -0.9574490008540634,
            -0.2733930883523836,
        );
        let pipe = geom::Line {
            origin: Point3::new(34.745121155572335, -38.60211135644838, 1.9546419451175188),
            dir: axis(dir).dir,
        };
        let got = critical_gap(
            Core::of(&frame, ring.major()),
            Spine::Line(pipe),
            [0.7714100976573428, 1.7999568945338],
            &crate::rows::CT_GAP,
            Band::linear_at(tol, 1e-12).unwrap(),
        );
        assert!(!matches!(got, Ok(Gap::Transverse)), "{got:?}");
    }

    /// The core and the spine once the partner is shifted by `step` along
    /// `way`, or turned by `step` metres at the lever `R` about the core's
    /// point at `phi`. The anchor is brought back to the origin by the
    /// core's own shift.
    fn moved(
        spine: Spine<f64>,
        phi: f64,
        way: Vec3<f64>,
        turned: bool,
        step: f64,
    ) -> (Core<f64>, Spine<f64>) {
        let p = core().circle.point_at(phi);
        let angle = step / 2.0;
        let turn = |v: Vec3<f64>| {
            v * angle.cos() + way.cross(v) * angle.sin() + way * (way.dot(v) * (1.0 - angle.cos()))
        };
        let (Spine::Line(line) | Spine::Circle { axis: line, .. } | Spine::Cone { axis: line, .. }) =
            spine;
        let (dir, anchor) = if turned {
            (turn(line.dir.get()), p + turn(Point3::origin() - p))
        } else {
            (line.dir.get(), Point3::origin() + way * step)
        };
        let about = axis(dir);
        let to = match spine {
            Spine::Line(_) => Spine::Line(about),
            Spine::Circle { radius, .. } => Spine::Circle {
                axis: about,
                radius,
            },
            Spine::Cone { cos, sin, .. } => Spine::Cone {
                axis: about,
                cos,
                sin,
            },
        };
        let mut there = core();
        there.circle = there
            .circle
            .placed(|frame| frame.with_origin(frame.origin() - (anchor - Point3::origin())));
        (there, to)
    }

    /// **`pull` is the most a metre of move changes `(p − q)·p′` by**: its
    /// gradient over the three shifts and the three turns, by central
    /// differences, is no longer than the pull the lean divides by, and
    /// comes within a hundredth of it somewhere about each spine. A cone's
    /// is `D` times the gradient of `D′` (module docs). Mutants: the turn's
    /// term dropped, the swing's dropped.
    #[test]
    fn no_move_changes_the_slope_by_more_than_the_pull() {
        let step = 1e-5;
        // The first three stand clear of the core.
        for spine in spines().into_iter().take(3) {
            let sweep = sweep(spine);
            for far in [false, true] {
                let mut nearest = 0.0_f64;
                for k in 0..40 {
                    let phi = 0.157 * f64::from(k);
                    let r = read(core(), spine, far, phi);
                    let slope = |way, turned, step| {
                        let (there, to) = moved(spine, phi, way, turned, step);
                        let r_there = read(there, to, far, phi);
                        match spine {
                            Spine::Cone { .. } => r_there.g1 / (2.0 * r_there.d) * r.d,
                            _ => r_there.g1 / 2.0,
                        }
                    };
                    let gradient = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
                        .into_iter()
                        .flat_map(|way| [(way, false), (way, true)])
                        .map(|(way, turned)| {
                            (slope(way, turned, step) - slope(way, turned, -step)) / (2.0 * step)
                        })
                        .map(|by: f64| by * by)
                        .sum::<f64>()
                        .sqrt();
                    let pull = 1.0 / (2.0 * sweep.lean(&r, 1.0, 0.0));
                    assert!(
                        gradient <= pull * (1.0 + 1e-8),
                        "{spine:?} far {far} at {phi}: {gradient} past {pull}"
                    );
                    nearest = nearest.max(gradient / pull);
                }
                assert!(nearest > 0.99, "{spine:?} far {far}: {nearest}");
            }
        }
    }

    /// **The lean moves by no more than about what the partner does**: each
    /// spine shifted, or turned about the core point at the lever `R`, by
    /// `1e-6` moves it by at most twice that. The line that crosses the core
    /// within `1e-7` is among them, where `D′` moves by metres. The spines
    /// about an axis are read away from it, where the foot turns by little.
    #[test]
    fn a_lean_moves_as_far_as_its_partner() {
        let step = 1e-6;
        let near = Spine::Line(axis(Vec3::new(2.7, -0.4 + 1e-7, 0.3)));
        // The first three stand clear of the core.
        for spine in spines().into_iter().take(3).chain([near]) {
            for k in 0..60 {
                let phi = 0.11 * f64::from(k % 10);
                let way = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()][k as usize % 3];
                let (there, to) = moved(spine, phi, way, k % 2 != 0, step);
                let sweep = sweep(spine);
                let from = lean_at(&sweep, &read(core(), spine, false, phi));
                let by = (lean_at(&sweep, &read(there, to, false, phi)) - from).abs();
                assert!(by < 2.0 * step, "{spine:?} at {phi}, way {k}: moved {by:e}");
            }
        }
    }
}
