//! **Gauss–Newton polish** of two carriers' closest pair, each carrier
//! read through its point and first derivative at a parameter (a point's
//! foot on one carrier is [`geom::Curve3::foot`]), and **the lower bound
//! on the gap** the polished pair gives (`pose`'s module docs, "The gap's
//! lower bound"). A polished parameter is a place to read: every pair it
//! yields is read by the reader that polished it as a pair (the walk's
//! stop and its witnesses, `Found::read_pair`; the pose's closest pair,
//! `Found::read_posed`), and what the window around it holds is read off
//! [`bound`], never off whether the polish converged. **One reader takes
//! the place as it is**: a pair with both its points in the ring of a meeting
//! already found (`Seat`) is taken for that meeting, and neither its gap nor
//! its window is read (`Found::read_with`). Two things hold that. A polish
//! that ran from another meeting into that ring would lose the other, so the
//! walk reads first whether the pair can stand for another than its pieces'
//! (`walk`'s `strayed`); the pose's basin is proved, or the pose refuses. And
//! over a box the polish lands at one place and a member's at another, so the
//! ring is asked about every place where a member's can lie
//! ([`Along::members`]).
//!
//! **It runs on the value channel** (`T: Decide<Value = T>`), so no pair
//! leaves it with a tangent that is not true: its callers read it through
//! `super::tangent::closest_pair`, which hands the pair out on that channel
//! too, and `super::tangent` gives a meeting the tangents of what it solves.
//!
//! **At an enclosing scalar the search is `f64` structure**
//! (`geom::projection_policy`'s "f64 structure + T payload"): a step
//! whose value is an enclosure moves the iterate by its bracket midpoint
//! ([`geom::bracket_mid`]), and the iterate enters the scalar again through
//! `Real::from_computed`, a point. A step read from a whole enclosure
//! would be a step from every point of it, which grows the iterate by
//! the box's spread each step rather than closing on the pair. **A step
//! whose value is a point is taken as it is**: at `f64`, and at `Sym`
//! over `f64`, where the iterate keeps its symbols. At `f64` the two are
//! the same bits.
//!
//! **No dual reaches the search** (it is bounded `Decide<Value = T>`), and
//! at `Sym` over an enclosure the polished pair is structure, an unknown of
//! its own over which no identity is proved. At `Sym` over `f64` it is not:
//! `editor-core`'s coincidence door reads the pair's symbols through a
//! vertex's residual (`coincidence_door::two_copies_on_one_axis_glue_their_walls_on_one_axis`
//! names the recourse that residual's form gives). What a consumer reads
//! at the pair (its points, `contact`'s certified parameter) is
//! evaluated at the body's scalar there, and a meeting's own tangent is read
//! after the search, from the equations it solves (`super::tangent`).

use geom_core::UnitVec3;
use geom_core::k_stats::prove;
use geom_core::{Decide, Lever, Margin, Point3, Sign, SizedPass, Vec3};

use super::pose::WindowBound;

geom_core::decisions! {
    /// What a polished meeting's bound stands on.
    pub enum PolishRead {
        /// The step's premise holds.
        Move,
        /// The way from a meeting to where the curves run level leaves the
        /// band.
        LevelDip,
        /// The curves stand apart where they run level.
        LevelGap,
        /// The closest pair beside a pair is one.
        Placed,
        /// A step from a pair closes on it.
        Closed,
    }
}

/// The steps each polish takes.
// work-bound: construction — the pair of parameters reached is the meeting
const STEPS: usize = 4;

/// A parameter run a polish is held to, `None` for none.
pub(super) type Hold<T> = Option<(T, T)>;

/// **Gauss–Newton from `(s, t)` toward the closest pair of the carriers
/// `a` and `b`, held to the parameter runs `hold` names**, one per
/// carrier (`None` holds nothing), a step taken where `keep` accepts the
/// metres it moves the pair (read at the iterate): the pair. A
/// step whose value is a point is taken as it is; one that is an enclosure
/// moves the iterate by its middle, and the search is `f64` structure
/// from there on (module docs). **Where the normal system is singular, or
/// so near it that `keep` refuses its step, the step is the least-norm one
/// along the tangents** ([`least_norm`]), held to the same `keep`: at a
/// joint whose curves run on into each other the tangents' angle is a
/// rounding's or a few, and the step such a system gives is a gap over
/// that angle, metres long. From the start the walk's `keep` cannot refuse
/// the least-norm step: tangents that close to parallel make it about the
/// gap, or a few gaps where a run's end holds one side, and the bound is
/// sixteen times a slack no less than the gap. A kept Gauss–Newton step
/// may leave a wider gap, where the bound is read again. Neither step
/// moves the pair where neither has a finite bracket `keep` accepts, and
/// the search ends where it stands: the next would be the same. A
/// closed-form pose's polish (`Polish::closest`) reaches a singular
/// system only at an enclosing scalar, where `nn` straddles zero at rounding: it starts at
/// a crossing of the other carrier's plane, where a line is never
/// parallel to an in-plane tangent, and two conics' tangents are parallel
/// only where their gap is across them, so the least-norm step (`û·w`) is
/// zero.
///
/// Each iterate is clamped into its run, so a step that would leave it
/// stops exactly at the run's end and the next step starts there. A held
/// end is the run's own parameter, bit for bit, which the walk's and the
/// pose's one-sided windows read (`walk::held`).
pub(super) fn pair_held<T: Decide<Value = T>>(
    a: impl Fn(T) -> (Point3<T>, Vec3<T>),
    b: impl Fn(T) -> (Point3<T>, Vec3<T>),
    (mut s, mut t): (T, T),
    keep: impl Fn(T) -> bool,
    (hold_a, hold_b): (Hold<T>, Hold<T>),
) -> (T, T) {
    let clamp = |x: T, hold: Hold<T>| hold.map_or(x, |run| geom::curves::held_in(x, run));
    let mut structure = false;
    for _ in 0..STEPS {
        let ((pa, da), (pb, db)) = (a(s), b(t));
        let (w, n) = (pb - pa, da.cross(db));
        let nn = n.dot(n);
        let (ds, dt) = (w.cross(db).dot(n) / nn, w.cross(da).dot(n) / nn);
        // A side whose step would leave its run is held at the run's end,
        // and the other side steps alone against it: projected
        // Gauss–Newton, so a pair closing on a held end is not left
        // halving the gap on the free side.
        let held = |(ds, dt): (T, T)| match (outside(s + ds, hold_a), outside(t + dt, hold_b)) {
            (true, false) => {
                let s1 = clamp(s + ds, hold_a);
                (s1 - s, (a(s1).0 - pb).dot(db) / db.dot(db))
            }
            (false, true) => {
                let t1 = clamp(t + dt, hold_b);
                ((b(t1).0 - pa).dot(da) / da.dot(da), t1 - t)
            }
            _ => (ds, dt),
        };
        let finite = |&(ds, dt): &(T, T)| Some((mid(ds)?, mid(dt)?));
        let taken = core::iter::once((ds, dt))
            .chain(core::iter::once_with(|| least_norm(w, da, db)))
            .filter(|step| finite(step).is_some())
            .map(held)
            .find_map(|step| {
                let (ds, dt) = step;
                let middle = finite(&step)?;
                keep(da.norm() * ds.abs() + db.norm() * dt.abs()).then_some((step, middle))
            });
        let Some(((ds, dt), (ms, mt))) = taken else {
            break;
        };
        structure |= !(is_point(ds) && is_point(dt) && is_point(s) && is_point(t));
        if structure {
            let (Some(s0), Some(t0)) = (mid(s), mid(t)) else {
                break;
            };
            (s, t) = (recentred(s0 + ms), recentred(t0 + mt));
        } else {
            (s, t) = (s + ds, t + dt);
        }
        (s, t) = (clamp(s, hold_a), clamp(t, hold_b));
    }
    #[cfg(test)]
    let (s, t) = (wild::drawn(s, hold_a), wild::drawn(t, hold_b));
    (s, t)
}

/// An iterate re-centred on its step's middle, read at and stepped from.
fn recentred<T: Decide<Value = T>>(x: f64) -> T {
    // from_computed: found — polish::recentred: a Gauss-Newton iterate at an enclosure scalar
    T::from_computed(x)
}

/// **Every held polish answering a place drawn at random**, on a test
/// thread that asks for it: what a reader concludes at a wild place
/// (`super::joint_rows`). `cfg(test)` compiles it out of every other build.
#[cfg(test)]
pub(super) mod wild {
    use core::cell::RefCell;

    use geom_core::Decide;
    use test_utils::fuzz::Rng;

    use super::Hold;

    std::thread_local! {
        static DRAWS: RefCell<Option<Draws>> = const { RefCell::new(None) };
    }

    /// The draws, how many polishes in a hundred are wild, and whether the one
    /// whose first parameter was asked for last is.
    struct Draws {
        rng: Rng,
        percent: usize,
        second: Option<bool>,
    }

    /// `f`, every held polish on this thread wild, drawn from `seed`.
    pub(in super::super) fn during<R>(seed: u64, f: impl FnOnce() -> R) -> R {
        among(seed, 100, f)
    }

    /// `f`, `percent` in a hundred of its held polishes on this thread wild, drawn
    /// from `seed`: the others read what they find, so that some readings answer.
    pub(in super::super) fn among<R>(seed: u64, percent: usize, f: impl FnOnce() -> R) -> R {
        DRAWS.set(Some(Draws {
            rng: Rng::from_seed(seed),
            percent,
            second: None,
        }));
        let out = f();
        DRAWS.set(None);
        out
    }

    /// `x`, or where the thread draws and `hold` holds it a place on that
    /// run: either end once in four, else anywhere along it.
    pub(super) fn drawn<T: Decide>(x: T, hold: Hold<T>) -> T {
        DRAWS.with_borrow_mut(|draws| {
            let (Some(draws), Some((lo, hi))) = (draws, hold) else {
                return x;
            };
            let wild = match draws.second.take() {
                Some(wild) => wild,
                None => {
                    let wild = draws.percent == 100 || draws.rng.below(100) < draws.percent;
                    draws.second = Some(wild);
                    wild
                }
            };
            if !wild {
                return x;
            }
            match draws.rng.below(8) {
                0 => lo,
                1 => hi,
                _ => lo + (hi - lo) * T::from_f64(draws.rng.range(0.0, 1.0)),
            }
        })
    }
}

/// Whether `x` reaches past the run `hold` holds it to, read on
/// brackets; `false` where nothing holds it or a value does not certify.
fn outside<T: Decide>(x: T, hold: Hold<T>) -> bool {
    let Some((lo, hi)) = hold else {
        return false;
    };
    match (
        x.structure_ends().map(geom_core::Ends::pair),
        lo.min(hi).structure_ends().map(geom_core::Ends::pair),
        lo.max(hi).structure_ends().map(geom_core::Ends::pair),
    ) {
        (Some((x_lo, x_hi)), Some((lo, _)), Some((_, hi))) => x_lo < lo || x_hi > hi,
        _ => false,
    }
}

/// **The least-norm step along parallel tangents**, or nearly parallel
/// ones: the step
/// `(ds, dt)` of least length with `da·ds − db·dt = û(û·w)`, `û` along
/// `da`, which is Gauss–Newton's where its normal system is singular.
/// It closes the gap's part along `da`, reading `db` by its part along
/// `da`: `(da·û, −db·û)·(û·w)/((da·û)² + (db·û)²)`. Where the tangents are
/// parallel that is along both. A place to read, like every step.
fn least_norm<T: Decide>(w: Vec3<T>, da: Vec3<T>, db: Vec3<T>) -> (T, T) {
    let u = da.normalize();
    let (ka, kb) = (da.dot(u), db.dot(u));
    let k = w.dot(u) / (ka.powi(2) + kb.powi(2));
    (ka * k, -kb * k)
}

/// Whether `x` is one point.
pub(super) fn is_point<T: Decide>(x: T) -> bool {
    x.point_value().is_some()
}

/// The middle of `x`'s bracket ([`geom_core::SpanLocate::middle`]), or `None` where
/// it has no finite one: poison, an end at infinity, or a width that
/// overflows.
fn mid<T: Decide>(x: T) -> Option<f64> {
    x.middle()
}

/// **What a window reads of its polished pair along and across the
/// carriers** (`pose`'s module docs, "The gap's lower bound" and "The
/// one-sided window"): the sine `g` the along term reads, `|uα − vβ| ≥
/// g·m`; the slack, the part of the gap a move along the carriers could
/// still take up; and the height across, `|w·n̂|`, where a direction
/// across both tangents is read.
#[derive(Clone, Copy, Debug)]
pub(super) struct Along<T> {
    g: T,
    slack: T,
    across: Option<T>,
}

/// **How two carriers' tangents turn together over the arcs about a pair of their
/// points** (`pose`'s module docs, "Where the closest pair is").
#[derive(Clone, Copy, Debug)]
pub(super) struct Turns<T> {
    /// The most their curvatures sum to.
    pub(super) curvature: T,
    /// The most their tangents turn at once, as lengths of the differences.
    pub(super) jump: T,
    /// The most metres that the points on two sides of one place lie apart.
    pub(super) apart: T,
}

impl<T: Decide> Turns<T> {
    /// A turn by the curvature alone.
    pub(super) fn smooth(curvature: T) -> Self {
        let (jump, apart) = (T::zero(), T::zero());
        Self {
            curvature,
            jump,
            apart,
        }
    }

    /// The two together.
    pub(super) fn and(self, other: Self) -> Self {
        Self {
            curvature: self.curvature + other.curvature,
            jump: self.jump + other.jump,
            apart: self.apart + other.apart,
        }
    }
}

impl<T: Decide> Turns<T> {
    /// These, read from a tangent that stands `off` more from those about the pair.
    pub(super) fn from_a_tangent_off(self, off: T) -> Self {
        let jump = self.jump + off;
        Self { jump, ..self }
    }
}

impl<T: Decide> Along<T> {
    /// **Whichever of the two leaves the window more sine** ([`bound`]), each with
    /// how the tangents turn from it.
    pub(super) fn or(one: (Self, Turns<T>), other: (Self, Turns<T>)) -> (Self, Turns<T>) {
        let left = |(along, turns): (Self, Turns<T>)| along.g - T::from_f64(2.0) * turns.jump;
        let less = left(other) - left(one);
        let pick = |x: T, y: T| less.select_le_zero(x, y);
        let ((a, s), (b, t)) = (one, other);
        (
            Self {
                g: pick(a.g, b.g),
                slack: pick(a.slack, b.slack),
                across: a.across.zip(b.across).map(|(x, y)| pick(x, y)),
            },
            Turns {
                curvature: pick(s.curvature, t.curvature),
                jump: pick(s.jump, t.jump),
                apart: pick(s.apart, t.apart),
            },
        )
    }

    /// The sine the along term reads.
    pub(super) fn sine(&self) -> T {
        self.g
    }

    /// The slack and the escalation `e` together: the most the along term
    /// may read at a pair in the band.
    pub(super) fn excess(&self, e: T) -> T {
        self.slack + e
    }

    /// **How far in metres, along the two carriers together, the closest
    /// pair beside this one can lie from it** (`pose`'s module docs, "Where
    /// the closest pair is"): `√(α² + β²) ≤ (σ + G·J/μ)/(μ − K·ρ/√2 − J − G·K/μ)`,
    /// `μ = g/√2`, for every closest pair within `span = ρ` of it along both
    /// carriers and no further apart than its own gap `gap = G`, `K` and `J`
    /// the carriers' summed curvature there and their tangents' jumps
    /// ([`Turns`]), `σ` the slack and what the two lie apart at a jump. `None`
    /// where the divisor is not positive (`PolishRead::Placed`), as on a touch's
    /// arc, or the curvature has no bound.
    ///
    /// The divisor is decided times `2μ`, as `g² − K·ρ·g − √2·J·g − 2·G·K`, which
    /// divides by nothing: a touch's `g` is zero or beside it.
    ///
    /// # Errors
    ///
    /// The divisor's sign undecided, which a narrower enclosure may settle.
    pub(super) fn beside(
        &self,
        gap: T,
        turns: Turns<T>,
        span: T,
    ) -> Result<Option<T>, geom_core::decision::Escalation<PolishRead>> {
        if !geom_core::is_finite_length(turns.curvature) {
            return Ok(None);
        }
        let left = self.left(gap, turns, span);
        let sign = prove(PolishRead::Placed, Margin::of(left))?;
        Ok((sign == Sign::Positive).then(|| self.bounded_by(gap, turns, left)))
    }

    /// [`Self::beside`] as a length, asked of the search and not of the pair, so
    /// nothing of it is on the record: `+∞` where it bounds none, or where that
    /// is not decided.
    pub(super) fn members(&self, gap: T, turns: Turns<T>, span: T) -> T {
        let unbounded = T::from_f64(f64::INFINITY);
        if !geom_core::is_finite_length(turns.curvature) {
            return unbounded;
        }
        let left = self.left(gap, turns, span);
        let why = "the ring of a found meeting is open";
        let placed = geom_core::k_stats::prove_one_sided(PolishRead::Placed, Margin::of(left), why);
        if placed.prunes(SizedPass::Positive).is_some() {
            self.bounded_by(gap, turns, left)
        } else {
            unbounded
        }
    }

    /// The divisor of [`Self::beside`], times `2μ`.
    fn left(&self, gap: T, turns: Turns<T>, span: T) -> T {
        let (two, curvature) = (T::from_f64(2.0), turns.curvature);
        let jump = two.sqrt() * turns.jump * self.g;
        self.g.powi(2) - curvature * span * self.g - jump - two * gap * curvature
    }

    /// The bound of [`Self::beside`], its divisor `left` positive.
    fn bounded_by(&self, gap: T, turns: Turns<T>, left: T) -> T {
        let two = T::from_f64(2.0);
        ((self.slack + turns.apart) * two.sqrt() * self.g + two * gap * turns.jump) / left
    }

    /// **The two-sided reading** at `p` with tangent `da` and `q` with
    /// `db`: `g = sin φ` between the tangents, `n̂ = da×db/|da×db|`, the
    /// slack `σ_w = |w − n̂(n̂·w)|` and the height `|w·n̂|`.
    pub(super) fn two_sided((p, da): (Point3<T>, Vec3<T>), (q, db): (Point3<T>, Vec3<T>)) -> Self {
        let n = UnitVec3::along(da.cross(db));
        let (along, slack) = geom::Line { origin: p, dir: n }.height_and_distance(q);
        Self {
            g: da.normalize().cross(db.normalize()).norm(),
            slack,
            across: Some(along.abs()),
        }
    }

    /// **The one-sided reading** at a pair held at an end of each span:
    /// `u` at `p` and `v` at `q` are the half-tangents pointing into the
    /// spans, every pair of the window at arc `α, β ≥ 0` along them.
    /// `g = √(1 − max(u·v, 0)²)`: `sin φ` while they part by less than a
    /// right angle, `1` past it. The slack is the whole gap `|q − p|`, and
    /// no direction across is read, so the window has no floor.
    pub(super) fn one_sided((p, u): (Point3<T>, Vec3<T>), (q, v): (Point3<T>, Vec3<T>)) -> Self {
        let cos = u.normalize().dot(v.normalize()).max(T::zero());
        Self {
            g: (T::one() - cos.powi(2)).max(T::zero()).sqrt(),
            slack: (q - p).norm(),
            across: None,
        }
    }

    /// **A floor across the free side, at an end the other is held at**
    /// (`pose`'s module docs, "A held end's floor"): `w = q − p`, `u` the
    /// free side's tangent, `v` the held side's half-tangent pointing
    /// into its span, so every pair of the window has the held side at
    /// arc `β ≥ 0` along `v`. With `P` the projection square to `u`,
    /// `|−w + uα − vβ| ≥ |P(w + vβ)|`, least over `β ≥ 0` at `β = 0`
    /// where `Pw·Pv ≥ 0`, and otherwise at the foot on the half-line,
    /// `√(|Pw|² − (Pw·Pv)²/|Pv|²)`. The window's floor is the greater of
    /// that and what it read across already.
    pub(super) fn held_across(self, w: Vec3<T>, u: Vec3<T>, v: Vec3<T>) -> Self {
        let u = u.normalize();
        let square = |x: Vec3<T>| x - u * x.dot(u);
        let (pw, pv) = (square(w), square(v));
        let c = pw.dot(pv);
        let off = (pw.dot(pw) - c.powi(2) / pv.dot(pv)).max(T::zero()).sqrt();
        let h = (-c).select_le_zero(pw.norm(), off);
        Self {
            across: Some(self.across.map_or(h, |a| a.max(h))),
            ..self
        }
    }
}

/// **The basin, and the window's bound** of a polished pair read
/// `along` ([`Along::two_sided`] or [`Along::one_sided`]; `pose`'s module
/// docs, "The gap's lower bound"): every pair of the window lies within
/// `span` metres of the pair along the carriers, `turns` bounds how their
/// tangents turn there, and `e` is the band's escalation.
/// The one spelling of the basin, the move, the reach and the bend: the
/// sine `g` less the turn over `span`, and less the jump twice, is `s`, and
/// the basin is `s − curvature · span > 0`, proved on `row` (levered by
/// `lever` where the caller has one), which puts the window below the
/// move's larger root. `None` where the basin is not proved. Otherwise
/// the floor `|w·n̂| − bend` (`−∞` where no direction across is read),
/// the reach `m₋` and the bend; all three undecided (`−∞`, `+∞`, `+∞`)
/// where the move's quadratic has no real root (`PolishRead::Move`
/// not proved positive).
pub(super) fn bound<N: geom_core::Names, T: Decide>(
    (row, lever): (N, Option<Lever<T>>),
    along: Along<T>,
    turns: Turns<T>,
    (e, span): (T, T),
) -> Option<WindowBound<T>> {
    let (curvature, two) = (turns.curvature, T::from_f64(2.0));
    let sine = along.g - curvature * span - two * turns.jump;
    let basin = sine - curvature * span;
    let basin = lever.map_or_else(|| Margin::of(basin), |lever| Margin::levered(basin, lever));
    if !matches!(prove(row, basin), Ok(Sign::Positive)) {
        return None;
    }
    let excess = along.excess(e) + turns.apart;
    let disc = sine.powi(2) - two * curvature * excess;
    if prove(PolishRead::Move, Margin::of(disc)) != Ok(Sign::Positive) {
        return Some(undecided());
    }
    // `m₋ = (sin − √disc)/K`, written without the division by `K` so
    // that a pair of lines (`K = 0`) reads `excess/sin`.
    let reach = two * excess / (sine + disc.sqrt());
    let bend = curvature * reach.powi(2) / two + turns.jump * reach + turns.apart;
    Some(WindowBound {
        floor: along
            .across
            .map_or_else(|| T::from_f64(f64::NEG_INFINITY), |h| h - bend),
        reach,
        bend,
        members: T::from_f64(f64::INFINITY),
        spans: super::pose::WindowSpans::MayPass,
    })
}

/// **The two-sided reading, or the one-sided where it bounds no reach**:
/// a two-sided reading whose reach is finite stands; otherwise the
/// one-sided reading (`one`, `None` where the pair is not held at an end
/// of each span) where its reach is finite; otherwise the two-sided
/// result as it is, a basin proved but its move not, or none. The walk's
/// window (`walk::window`) and the pose's (`pose`, `Polish::closest`)
/// read it; how each spells its two readings differs (their sites).
pub(super) fn two_or_one_sided<T: Decide>(
    two: Option<WindowBound<T>>,
    one: impl FnOnce() -> Option<WindowBound<T>>,
) -> Option<WindowBound<T>> {
    let finite = |b: &WindowBound<T>| geom_core::is_finite_length(b.reach);
    two.filter(finite).or_else(|| one().filter(finite).or(two))
}

/// A held side's tangent `d` at its end turned to point into its span:
/// `d` where the span lies above the end's parameter, `−d` below.
pub(super) fn into_span<T: Decide>(d: Vec3<T>, side: geom::ParamSide) -> Vec3<T> {
    if side == geom::ParamSide::Above {
        d
    } else {
        -d
    }
}

/// The bound of a window nothing bounds: no floor, and no reach or bend
/// short of the whole carriers.
pub(super) fn undecided<T: Decide>() -> WindowBound<T> {
    WindowBound {
        floor: T::from_f64(f64::NEG_INFINITY),
        reach: T::from_f64(f64::INFINITY),
        bend: T::from_f64(f64::INFINITY),
        members: T::from_f64(f64::INFINITY),
        spans: super::pose::WindowSpans::MayPass,
    }
}

#[cfg(test)]
mod tests {
    use geom_core::{Point3, Vec3};

    use super::{least_norm, pair_held};
    use geom::curves::held_in;

    /// **A parameter held at a run's end is the end itself, at every
    /// scalar** (`held_in`): an iterate whose bracket reaches the end's
    /// own bracket, or past it, comes back as that end, bit for bit, so
    /// `walk::held` reads it held at both lanes. Red where the clamp is
    /// `x.max(lo).min(hi)`: at `Interval` an iterate a point just below
    /// the enclosure of `2π` comes back a point, not the end.
    #[test]
    fn a_parameter_held_at_its_runs_end_is_the_end_itself() {
        use geom_core::Real;
        use geom_core::interval::Interval;
        use geom_core::test_support::RawEnds as _;
        let bits = |x: Interval| (x.lo(), x.hi());
        let (lo, hi) = (Interval::zero(), Interval::tau());
        assert!(hi.hi() > hi.lo(), "the end is an enclosure");
        for x in [Interval::from_f64(hi.lo()), Interval::from_f64(7.0)] {
            assert_eq!(
                bits(held_in(x, (lo, hi))),
                bits(hi),
                "onto or past the end, at {x:?}"
            );
            assert_eq!(
                bits(held_in(x, (hi, lo))),
                bits(hi),
                "ends either way about, at {x:?}"
            );
        }
        assert_eq!(
            bits(held_in(Interval::from_f64(-1.0), (lo, hi))),
            bits(lo),
            "below the run"
        );
        let inside = Interval::from_f64(3.0);
        assert_eq!(
            bits(held_in(inside, (lo, hi))),
            bits(inside),
            "inside the run"
        );
        for x in [-1.0, 0.0, 3.0, std::f64::consts::TAU, 7.0] {
            assert_eq!(
                held_in(x, (0.0, std::f64::consts::TAU)).to_bits(),
                x.clamp(0.0, std::f64::consts::TAU).to_bits(),
                "at f64 the hold is the clamp, at {x}"
            );
        }
    }

    /// **A polish at a collinear joint takes the least-norm step.** Two
    /// segments of the `x` axis meet end to end at the origin, the first
    /// over `s ∈ [0, 1]` and the second over `t ∈ [0, 1]`, and the polish
    /// starts at `(0.9, 0.1)`. The tangents are parallel, so Gauss–Newton's
    /// normal system is singular and its step has no value. The
    /// least-norm step closes the gap along the common tangent, half on
    /// each side, and held to the spans the pair stops at the joint:
    /// `s` clamped exactly to `1`, `t` within rounding of `0` (the walk
    /// then reads it as the end, `walk::at_end`). Red where a singular
    /// system ends the polish where it stands.
    #[test]
    fn a_polish_at_a_collinear_joint_reaches_the_joint() {
        let a = |s: f64| (Point3::new(s - 1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let b = |t: f64| (Point3::new(t, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let (s, t) = pair_held(
            a,
            b,
            (0.9, 0.1),
            |_| true,
            (Some((0.0, 1.0)), Some((0.0, 1.0))),
        );
        assert!(
            s == 1.0 && t.abs() <= 1e-15,
            "the joint, to rounding: ({s}, {t})"
        );
    }

    /// **The least-norm step closes the gap along the common tangent, half
    /// on each side.** At a collinear joint with the gap `w = (0.2, 0, 0)`
    /// from the first point to the second and both tangents `(1, 0, 0)`,
    /// the step is `(0.1, −0.1)`: the first parameter forward and the
    /// second back, which meet. Red where its sign or its split is lost
    /// (the held polish's projected steps can mask either, so the step is
    /// read here alone).
    #[test]
    fn the_least_norm_step_closes_the_gap_half_on_each_side() {
        let (ds, dt) = least_norm(
            Vec3::new(0.2, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        assert!(
            (ds - 0.1).abs() <= 1e-15 && (dt + 0.1).abs() <= 1e-15,
            "({ds}, {dt}) against (0.1, −0.1)"
        );
    }

    /// **A polish whose both sides would leave their runs stops at both
    /// ends.** The segment along `x` ending at the origin (`s ∈ [0, 1]`) and
    /// a segment along `y` lifted `0.1` in `z` and starting at `(1, 1, 0.1)`
    /// (`t ∈ [0, 1]`): the two lines' closest pair is at `s = 2`, `t = −1`,
    /// past both runs. With both sides outside no projected step applies,
    /// and the clamp holds the pair at `(1, 0)`, each run's end. Red where
    /// the iterate is not clamped (it would leave both spans).
    #[test]
    fn a_polish_whose_both_sides_would_leave_stops_at_both_ends() {
        let a = |s: f64| (Point3::new(s - 1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let b = |t: f64| (Point3::new(1.0, t + 1.0, 0.1), Vec3::new(0.0, 1.0, 0.0));
        let (s, t) = pair_held(
            a,
            b,
            (0.5, 0.5),
            |_| true,
            (Some((0.0, 1.0)), Some((0.0, 1.0))),
        );
        assert!(s == 1.0 && t == 0.0, "held at both ends: ({s}, {t})");
    }

    /// **A polish whose first side clamps steps the other alone.** The
    /// first segment runs along the `x` axis to the origin (`s ∈ [0, 1]`);
    /// the second is a line tilted `45°` in `xy` and lifted `0.1` in `z`,
    /// whose closest approach to the first's line lies past the first's
    /// end, at `s = 1.5`. Held, the first side stops at its end, and the
    /// pair's closest second point is the foot of the origin on the
    /// second line, `t = 0.5 − √2/4`, not the unconstrained `t = 0.5` the
    /// two lines' own closest pair has. Red where the clamp alone is
    /// taken, which leaves `t` at `0.5`.
    #[test]
    fn a_polish_whose_first_side_clamps_steps_the_second_alone() {
        let h = 0.5f64.sqrt();
        let a = |s: f64| (Point3::new(s - 1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let b = |t: f64| {
            let d = Vec3::new(h, h, 0.0);
            (Point3::new(0.5, 0.0, 0.1) + d * (t - 0.5), d)
        };
        let (s, t) = pair_held(
            a,
            b,
            (0.5, 0.9),
            |_| true,
            (Some((0.0, 1.0)), Some((0.0, 1.0))),
        );
        let foot = 0.5 - 2f64.sqrt() / 4.0;
        assert!(
            s == 1.0 && (t - foot).abs() <= 1e-12,
            "held at the first's end, the second at its foot: ({s}, {t}) against (1, {foot})"
        );
    }
}
