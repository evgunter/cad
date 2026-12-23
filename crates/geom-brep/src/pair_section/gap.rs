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
//! # The question
//!
//! **How far would the partner have to be moved for the two surfaces to be
//! tangent?** A move is a shift by `s` and a turn by `θ`, and its size is
//! `√(s² + (Rθ)²)`, the turn levered at the core's radius `R` (D4's `θ·r`).
//! Within the zero band the pair is tangent, past the band it is not. It is
//! one length, and it moves by no more than the pose does, so rounding the
//! pose moves it by no more than rounding.
//!
//! At one offset the move has two parts:
//!
//! - **off**, along the offset: how far `D` stands from a level;
//! - **skew**, along the core: how far the offset leans along the core's
//!   tangent, `|G′|/2` over its **pull**, where `G = D²`, so that
//!   `G′/2 = (p − q)·p′`, and the pull is the most a unit move changes that
//!   product by ([`Sweep::pull`]).
//!
//! `D′ = G′/2D` is not read: beside a crossing of the spines `D` is near
//! zero, and a quotient by it turns with the last bit of the pose.
//!
//! # The sweep
//!
//! The turn is cut into cells, whose ends are integer stations
//! ([`Arc`]), so two cells that meet read the one place there. On a cell of
//! half-width `w` about `m`, `D` moves by at most `R·w`. `G` is smooth off
//! the kinks where the core crosses the partner's axis, and Taylor's
//! theorem bounds `D` and `|G′|` over the cell from `G′(m)`, `G″(m)` and a
//! bound on `|G‴|` ([`Sweep::third`]). A cell is clear where every branch's
//! least move over it, `√(off² + skew²)` of the two parts' lower bounds,
//! stands past the band. Near an axis, where the foot turns fast, the skew
//! is also bounded whatever the foot's azimuth ([`Round::askew`]).
//!
//! A cell answers [`Gap::Tangent`] where an offset in it needs a move
//! within the zero band: at the cell's middle, at the turn of `D` the cell
//! holds, found by false position on `G′`, on a kink, where every point of
//! the circle is a foot, or where `D` and the level `|ρ₁ − ρ₂|` are both
//! within the band, since the least distance is always critical and is no
//! larger. A cell neither clear nor tangent is halved, down to a floor
//! where it spans a quarter band of the core, or until the cell budget is
//! spent: there it escalates ([`Sweep::floor_refusal`]). A tangency found
//! anywhere outranks an escalation held from a floor cell; the cell that
//! spends the budget escalates at once.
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
use geom_core::k_stats::{decide, decide_reported, gate_rejection, prove, straddle};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, SizedPass, Vec3,
};

use crate::piece::Taylor;
use geom_core::ladder::{Answering, Climb, Rung, climb};

/// The halvings of the turn the first cut makes: 32 cells.
const GAP_START: u32 = 5;
/// The halvings of the turn past which a cell's middle is not a place of
/// its own at `f64`.
const GAP_FINEST: u32 = 50;
/// The most cells one sweep reads before it escalates.
const GAP_CELLS: usize = 1 << 14;
/// The steps of false position towards a turn. Each halves the held end's
/// slope, so a turn closes in fewer.
const GAP_TURN_STEPS: usize = 12;
/// `G′`'s sign at a cell's end or a step towards a turn, proved.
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
    /// No move within the band makes the surfaces tangent.
    Transverse,
    /// A move within the zero band makes the surfaces tangent.
    Tangent {
        /// The verdict's margin: the bound on the move that was decided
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

    fn ends<T: Real>(self) -> [T; 2] {
        [self.k, self.k + 1].map(|k| Self::angle(k, self.depth))
    }

    /// Where the ends are read: the turn's last station is its first.
    fn end_places<T: Real>(self) -> [T; 2] {
        [self.k, (self.k + 1) % (1 << self.depth)].map(|k| Self::angle(k, self.depth))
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
    /// How fast the core moves square to the partner's tangent at the
    /// foot, `|Πp′|`; for a cone, whose foot runs along its generator, the
    /// `1` a unit turn levered at `R` moves `g′` by.
    held: T,
    /// What a partner about an axis adds.
    round: Option<Round<T>>,
}

/// **A foot that turns about the partner's axis** as the core point moves.
#[derive(Clone, Copy, Debug)]
struct Round<T: Real> {
    /// The core point's distance `ρ` from the axis: zero at a kink.
    rho: T,
    /// A lower bound on the skew whatever the foot's azimuth (negative
    /// where it bounds nothing), and how fast it moves with the angle.
    askew: (T, T),
    /// `D` where the core is moved to cross the axis here.
    crossing: T,
    /// A shift by `s` across the meridian plane turns the foot by `s/ρ`,
    /// and moves `(p − q)·p′` by `s·(own + arm/ρ)·across`: `across` is the
    /// core's speed across that plane.
    own: T,
    arm: T,
    across: T,
}

/// The core point `w` from the partner's anchor, its velocity and its
/// acceleration by the angle.
struct Motion<T: Real> {
    w: Vec3<T>,
    dp: Vec3<T>,
    ddp: Vec3<T>,
}

/// **The distance `ρ` of the core point from an axis**, its first two
/// derivatives by the angle, and the core's speed across the meridian
/// plane: `ρ′ = ê·q′` and `ρ″ = |q′ − ê ρ′|²/ρ + ê·q″`, `q` the point flat
/// on the axis's plane and `ê` its direction. No term is a difference of
/// squares, so each keeps its digits as `ρ` falls.
fn radial<T: Real>(m: &Motion<T>, axis: Vec3<T>) -> [T; 4] {
    let flat = |v: Vec3<T>| axis.cross(v.cross(axis));
    let (q, dq, ddq) = (flat(m.w), flat(m.dp), flat(m.ddp));
    let rho = q.norm();
    let out = q / rho;
    let r1 = out.dot(dq);
    let across = (dq - out * r1).norm();
    [rho, r1, across.powi(2) / rho + out.dot(ddq), across]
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
            let axis = line.dir.get();
            let flat = |v: Vec3<T>| axis.cross(v.cross(axis));
            let (w, dp, ddp) = (flat(m.w), flat(m.dp), flat(m.ddp));
            let d = w.norm();
            Reading {
                d,
                g1: two * w.dot(dp),
                g2: two * (dp.norm_squared() + w.dot(ddp)),
                reach: d,
                held: dp.norm(),
                round: None,
            }
        }
        Spine::Circle { axis, radius } => {
            let axis = axis.dir.get();
            let [rho, r1, r2, across] = radial(&m, axis);
            let [h, h1, h2] = [m.w, m.dp, m.ddp].map(|v| v.dot(axis));
            let arm = if far { radius } else { -radius };
            let out = rho + arm;
            let reach = m.w.norm();
            let flat = axis.cross(m.dp.cross(axis)).norm();
            Reading {
                d: (out.powi(2) + h.powi(2)).sqrt(),
                g1: two * (out * r1 + h * h1),
                g2: two * (r1.powi(2) + out * r2 + h1.powi(2) + h * h2),
                reach,
                held: (r1.powi(2) + h1.powi(2)).sqrt(),
                round: Some(Round {
                    rho,
                    askew: (
                        (m.w.dot(m.dp).abs() - radius * flat) / big,
                        big + reach + radius,
                    ),
                    crossing: (radius.powi(2) + h.powi(2)).sqrt(),
                    own: T::one(),
                    arm,
                    across,
                }),
            }
        }
        Spine::Cone { axis, cos, sin } => {
            // `g = ρ cos α ∓ h sin α`, the near branch `−`, and `G = g²`.
            let axis = axis.dir.get();
            let [rho, r1, r2, across] = radial(&m, axis);
            let tilt = if far { -sin } else { sin };
            let [h, h1, h2] = [m.w, m.dp, m.ddp].map(|v| v.dot(axis));
            let g = rho * cos - tilt * h;
            let g1 = r1 * cos - tilt * h1;
            let g2 = r2 * cos - tilt * h2;
            let flat = axis.cross(m.dp.cross(axis)).norm();
            Reading {
                d: g.abs(),
                g1: two * g * g1,
                g2: two * (g1.powi(2) + g * g2),
                reach: g.abs(),
                held: T::one(),
                round: Some(Round {
                    rho,
                    askew: (sin * h1.abs() - cos * flat, big),
                    crossing: (tilt * h).abs(),
                    own: T::zero(),
                    arm: cos,
                    across,
                }),
            }
        }
    }
}

/// `x`, or `10⁻¹⁰⁰` where it is not above it: a divisor whose square and
/// whose reciprocal's square an `f64` holds.
fn above_zero<T: Real>(x: T) -> T {
    x.max(T::from_f64(1e-100))
}

/// The sweep's fixed data.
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
    Tangent(Gap),
    Open(Reading<T>),
}

impl<T: Decide> Sweep<'_, T> {
    fn read(&self, far: bool, phi: T) -> Reading<T> {
        read(self.core, self.spine, far, phi)
    }

    fn positive_as(&self, name: &'static str, m: Margin<T>) -> bool {
        matches!(decide(name, m, self.band), Ok(Sign::Positive))
    }

    /// Whether the partner is a cone: its offset runs along the generator's
    /// normal, whose length a skew does not share in.
    fn cone(&self) -> bool {
        matches!(self.spine, Spine::Cone { .. })
    }

    /// Whether a move of at least `off` along the offset and `skew` along
    /// the core, square to each other, is past the band.
    fn clears(&self, off: T, skew: T) -> bool {
        let part = |x: T| x.max(T::zero()).powi(2);
        self.positive_as(
            self.rows.clear(),
            Margin::of((part(off) + part(skew)).sqrt()),
        )
    }

    /// The tangency a move of at most `bound` metres reaches, where that is
    /// within the zero band.
    fn within(&self, bound: T) -> Option<Gap> {
        match decide_reported(self.rows.gap(), Margin::of(bound), self.band) {
            Ok(Decided {
                sign: Sign::Zero,
                margin,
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
        let smooth_lo = |rho: T| {
            let lo = rho - reach;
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
            (Spine::Circle { radius, .. }, Some(Round { rho, .. })) => {
                let lo = smooth_lo(rho)?;
                // `|w|²‴ = 2w·p‴`, the other terms vanishing on a circle.
                Some(two * far * big + two * radius * rho3(lo))
            }
            (Spine::Cone { cos, sin, .. }, Some(Round { rho, .. })) => {
                let lo = smooth_lo(rho)?;
                let g2 = cos * (two * big.powi(2) / lo + big) + sin * big;
                let g3 = cos * rho3(lo) + sin * big;
                Some(two * (three * big * g2 + far * g3))
            }
            _ => Some(two * big * (three * big + far)),
        }
    }

    /// **The most a unit move of the partner changes `G′/2 = (p − q)·p′`
    /// by**, over the cell of half-width `w` about `r`: three effects
    /// square to each other, a shift in the foot's meridian plane, a shift
    /// across it, which turns the foot about the axis, and a turn, which
    /// swings the offset. For a cone, `G′/2 = g·g′`, and it is `D` times
    /// the most a unit move changes `g′` by.
    fn pull(&self, r: &Reading<T>, w: T) -> T {
        let big = self.core.circle.radius();
        let reach = big * w;
        let length = r.d + reach;
        let Some(Round {
            rho,
            own,
            arm,
            across,
            ..
        }) = r.round
        else {
            return ((r.held + reach).min(big).powi(2) + length.powi(2)).sqrt();
        };
        let near = above_zero(rho - reach);
        // How fast the core's parts in the meridian plane and across it
        // change: the core bends at `R` and the plane turns at `R/ρ`.
        let rate = big + big.powi(2) / near;
        let turned = (own + arm / near)
            .abs()
            .max((own + arm / (rho + reach)).abs());
        let across = (turned * (across + rate * w).min(big)).powi(2);
        if self.cone() {
            length * (r.held.powi(2) + across).sqrt()
        } else {
            let held = (r.held + rate * w).min(big);
            (held.powi(2) + across + length.powi(2)).sqrt()
        }
    }

    /// How long an offset `d` long is once the part `skew` of it along the
    /// core is taken away.
    fn squared_up(&self, d: T, skew: T) -> T {
        if self.cone() {
            d
        } else {
            (d.max(T::zero()).powi(2) - skew.powi(2))
                .max(T::zero())
                .sqrt()
        }
    }

    /// **The move that makes the pair tangent at the offset `r`**: the skew
    /// taken away and what is left brought to the nearer level. The foot's
    /// own turn about the axis adds the skew's square over `ρ`.
    fn tangent_move(&self, r: &Reading<T>) -> T {
        let pull = above_zero(self.pull(r, T::zero()));
        let skew = r.g1.abs() / (T::from_f64(2.0) * pull);
        let skew = r.round.map_or(skew, |round| skew.max(round.askew.0));
        let square = self.squared_up(r.d, skew);
        let [near, far] = self
            .levels
            .map(|level| (skew.powi(2) + (square - level).powi(2)).sqrt());
        let turned = r
            .round
            .map_or(T::zero(), |round| skew.powi(2) / above_zero(round.rho));
        near.min(far) + turned
    }

    /// `G′`'s sign, where it proves one.
    fn slope_sign(r: &Reading<T>) -> Option<Sign> {
        prove(GAP_TURN_SLOPE, Margin::sign_of(r.g1)).ok()
    }

    /// **The turn of `D` between two ends whose slopes differ in sign**,
    /// walked to by false position, the held end's slope halved each step,
    /// until an offset on the way needs a move within the zero band.
    fn at_the_turn(&self, far: bool, ends: [T; 2], [a, b]: [Reading<T>; 2]) -> Option<Gap> {
        let half = T::from_f64(0.5);
        let [mut lo, mut hi] = ends;
        let (mut at_lo, mut at_hi) = (a.g1, b.g1);
        let start = Self::slope_sign(&a);
        for _ in 0..GAP_TURN_STEPS {
            let place = (hi - at_hi * (hi - lo) / (at_hi - at_lo)).max(lo).min(hi);
            let r = self.read(far, place);
            if let Some(gap) = self.within(self.tangent_move(&r)) {
                return Some(gap);
            }
            if Self::slope_sign(&r) == start {
                (lo, at_lo) = (place, r.g1);
                at_hi = at_hi * half;
            } else {
                (hi, at_hi) = (place, r.g1);
                at_lo = at_lo * half;
            }
        }
        None
    }

    fn cell(&self, far: bool, arc: Arc) -> Cell<T> {
        let big = self.core.circle.radius();
        let two = T::from_f64(2.0);
        let w: T = arc.half_width();
        let reach = big * w;
        let r = self.read(far, arc.middle());
        let [sum, difference] = self.levels;
        let off = |lo: T, hi: T| {
            let from = |level: T| (level - hi).max(lo - level);
            from(sum).min(from(difference))
        };
        let (mut lo, mut hi) = (r.d - reach, r.d + reach);
        if self.clears(off(lo, hi), T::zero()) {
            return Cell::Clear;
        }
        // The least distance is critical, and no more than this one.
        if let Some(gap) = self.within(r.d.max(difference)) {
            return Cell::Tangent(gap);
        }
        // `|p − c|` is part of a circle's rate, and grows by `reach`.
        let mut skew = r.round.map_or(T::zero(), |Round { askew, .. }| {
            askew.0 - (askew.1 + reach) * w
        });
        // The slope is read a quarter past each end, so a turn on a cut is
        // inside both of its cells.
        let wide = w * T::from_f64(1.25);
        if let Some(third) = self.third(&r, big * wide) {
            let jet = [r.d.powi(2), r.g1, r.g2];
            let over = Taylor::of_values(jet, third, w);
            lo = lo.max(over.least.max(T::zero()).sqrt());
            hi = hi.min(over.most.sqrt());
            let least = Taylor::of_values(jet, third, wide).least_slope;
            skew = skew.max(least / (two * above_zero(self.pull(&r, wide))));
        }
        let skew = skew.max(T::zero());
        if self.clears(
            off(self.squared_up(lo, skew), self.squared_up(hi, skew)),
            skew,
        ) {
            return Cell::Clear;
        }
        let ends = arc.end_places().map(|phi| self.read(far, phi));
        let signs = ends.map(|end| Self::slope_sign(&end));
        if signs[0] != signs[1]
            && let Some(gap) = self.at_the_turn(far, arc.ends(), ends)
        {
            return Cell::Tangent(gap);
        }
        let turns = matches!(signs, [Some(a), Some(b)] if a != b);
        for level in self.levels {
            let most = (lo - level).abs().max((hi - level).abs());
            if let Some(gap) = self.within(most)
                && (turns || self.within(self.tangent_move(&r)).is_some())
            {
                return Cell::Tangent(gap);
            }
        }
        // On a kink every point of the circle, or every generator, is a
        // foot: the core moved `ρ` onto the axis has an offset square to it
        // unless the skew is more whatever the azimuth.
        if let Some(Round {
            rho,
            askew,
            crossing,
            ..
        }) = r.round
        {
            let miss = (crossing - sum).abs().min((crossing - difference).abs());
            if let Some(gap) = self.within((rho + miss).max(askew.0)) {
                return Cell::Tangent(gap);
            }
        }
        Cell::Open(r)
    }

    /// **The escalation of a cell no test settled**: the gap read over the
    /// cell, `|D(m) − L| ∓ R·w` for the nearer level. Bounds that straddle
    /// the band escalate as one straddle; bounds both decided `Zero` stand
    /// for a tangency no reading reached, a `Zero` the gap cannot pass.
    fn floor_refusal(&self, r: &Reading<T>, reach: T) -> Indeterminate {
        let [sum, difference] = self.levels.map(|level| (r.d - level).abs());
        let miss = sum.min(difference);
        let bound = |m: T| decide_reported(self.rows.gap(), Margin::of(m), self.band);
        match (bound(miss - reach), bound(miss + reach)) {
            (Err(e), _) | (_, Err(e)) => e,
            (Ok(lower), Ok(upper)) if lower.sign < upper.sign => {
                straddle(self.rows.straddle(), lower, upper, self.band)
            }
            (Ok(_), Ok(upper)) => {
                gate_rejection(self.rows.gap(), upper, self.band, SizedPass::Positive)
            }
        }
    }

    /// The sweep itself (module docs).
    fn run(&self) -> Result<Gap, Indeterminate> {
        let branches: &[bool] = match self.spine {
            Spine::Circle { .. } | Spine::Cone { .. } => &[false, true],
            Spine::Line(_) => &[false],
        };
        let mut spent = 0;
        let mut held: Option<Indeterminate> = None;
        // `GAP_CELLS` is a wall in cells read, but it stays in the visit
        // (`spent`) rather than being the walk's `Budget`: its refusal
        // carries the cell's own reading (`floor_refusal(r, ..)`), which an
        // `Exhausted` cannot. The walk halves only while it has cells left,
        // so the reads that implies never bind first.
        let mut reads = Budget::implied_by_halvings(1 << GAP_START, GAP_CELLS);
        let walked = bisect_breadth_within(Arc::first(), &mut reads, |arc| {
            spent += 1;
            // The cell's branches, a ladder ([`climb`]) whose answer is the
            // first tangent branch (`Answering::First`); a branch the cell
            // leaves open is kept, and halves the cell where none is
            // tangent.
            let r = match climb(Answering::First, branches, |&far| {
                match self.cell(far, arc) {
                    Cell::Clear => Rung::Passes,
                    Cell::Tangent(gap) => Rung::Answers(gap),
                    Cell::Open(r) => Rung::InBand(r),
                }
            }) {
                Climb::Answered { answer, .. } => return Step::Stop(Ok(answer)),
                Climb::Passed => return Step::Settled,
                Climb::Undecided(r) => r,
            };
            let reach = self.core.circle.radius() * arc.half_width();
            if spent >= GAP_CELLS {
                return Step::Stop(Err(held.unwrap_or_else(|| self.floor_refusal(&r, reach))));
            }
            let floored = arc.depth >= GAP_FINEST
                || matches!(
                    decide(
                        self.rows.floor(),
                        Margin::of(reach * T::from_f64(4.0)),
                        self.band
                    ),
                    Ok(Sign::Zero)
                );
            if floored {
                held.get_or_insert_with(|| self.floor_refusal(&r, reach));
                return Step::Settled;
            }
            Step::Halve(arc.halves())
        });
        match walked {
            Ok(Some(answer)) => return answer,
            Ok(None) => {}
            Err(Exhausted) => unreachable!("a gap's walk spends its cells before its reads"),
        }
        held.map_or(Ok(Gap::Transverse), Err)
    }
}

/// **The gap of the core `core` against `spine`**, at the levels `ρ₁ + ρ₂`
/// and `|ρ₁ − ρ₂|` of the two offsets `radii` (module docs).
///
/// # Errors
///
/// The [`Indeterminate`] of the first cell the sweep could not settle
/// at its floor or its budget, where no cell decided a tangency.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: the cells' recording is spliced whole where the sweep refuses; an answer is recorded once (k_stats::answered)"
)]
pub(crate) fn critical_gap<T: Decide>(
    core: Core<T>,
    spine: Spine<T>,
    [ra, rb]: [T; 2],
    rows: &GapRows,
    band: Band,
) -> Result<Gap, Indeterminate> {
    let (core, spine) = about_the_anchor(core, spine);
    let sweep = Sweep {
        core,
        spine,
        levels: [ra + rb, (ra - rb).abs()],
        rows,
        band,
    };
    let (answer, recorded) = geom_core::k_stats::detached(|| sweep.run());
    match answer {
        Ok(gap) => geom_core::k_stats::answered(
            rows.gap(),
            match gap {
                Gap::Tangent { .. } => Sign::Zero,
                Gap::Transverse => Sign::Positive,
            },
        ),
        Err(_) => geom_core::k_stats::splice(recorded),
    }
    answer
}
