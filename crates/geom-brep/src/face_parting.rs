//! **How far two faces part off a shared edge**: the one meter an edge's
//! class is read by, a crease or a tangency (`crates/topo/README.md`,
//! the material wedge-angle predicate).
//!
//! At a station the faces leave the edge at the angle `θ` between their
//! tangent planes, taken off the nearest of `0`, `π` and `2π`, and bend
//! toward or from each other by their relative normal curvature across
//! the edge, `κ_rel`. The greatest parting the first two orders give
//! over the shorter face's run `R` is
//!
//! `m = max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²)`,
//!
//! which is `sin θ·R − ½|κ_rel|R²` where the run ends first
//! (`q = |κ_rel|·R / sin θ ≤ 1`) and `sin²θ / 2|κ_rel|` where the bend
//! turns the faces back first: `sin θ · R·g(q)`,
//! `g(q) = (1 − ½·min(q, 1)) / max(q, 1)`. The curvature is read
//! unsigned, so whichever way the bend goes it takes parting off.
//!
//! # The run
//!
//! **A face's run, as read, is how far the face gets from the edge's line
//! anywhere, or straight across the edge at the station, whichever is
//! more** ([`crate::ReadRun`]), and `R` is the lesser of the two faces'.
//! Straight distances, no longer than the face's section to the point.
//! From above it is bounded by the face's cover.
//!
//! *What it does not see.* A face that is a strip beside the edge and wide
//! elsewhere answers with its wide part, so a crease that a move within
//! the band slides off the strip passes. That is short of the principle
//! the reading serves, that no such move takes the edge off either face
//! (`crates/topo/README.md`, tier 3;
//! `work/restfront/a-crease-beside-a-strip-passes-when-its-face-is-wide-past-the-edges-end.md`).
//!
//! A crease is read from below, the run from below and the curvature
//! from above, and a tangency from above, the other way round; a parting
//! that is neither is in band. `m` grows with `sin θ` and `R` and
//! shrinks with `|κ_rel|`, so the two readings hold the parting between
//! them.
//!
//! # The relative curvature's two bounds
//!
//! The plane across the edge holds both faces' normals, so each face's
//! section by it is a normal section, of the curvature `kᵢ` the face has
//! along its own direction square to the edge, `n̂ᵢ × τ̂`, read against its
//! own normal. Take `k₂` with the sign of `n̂₁·n̂₂`, so the two are read
//! against normals on one side. In the frame of the first face's tangent
//! plane the first section is `½k₁s²` and the second the line at `θ` with
//! its own bend, whose second-order coefficient, along the second face's
//! direction, is `k₂·cos θ − k₁·cos²θ` twice over: that is
//! `cos θ·[(k₂ − k₁) + k₁(1 − cos θ)]`. As `θ ∈ [0, π/2]`,
//! `1 − cos θ ≤ sin²θ`, and the frame may be either face's, so
//!
//! `|κ_rel| ≤ min(|k₁ − k₂| + sin²θ·K, |k₁| + |k₂|)` and
//! `|κ_rel| ≥ (1 − sin²θ)·(|k₁ − k₂| − sin²θ·K)`, `K = max(|k₁|, |k₂|)`,
//!
//! the lower one's factor for `cos θ ≥ 1 − sin²θ`. `|k₁ − k₂|` alone is
//! no bound from above: two faces of one large curvature at a shallow
//! angle read zero by it, and are off by `sin²θ·K`.
//!
//! **`θ` past `π/2` does not arise.** Two tangent planes meet at an angle
//! and its supplement; the parting is off the nearest coincidence of the
//! planes, so `θ` is the acute one, and `sin θ` is one value for both.
//! A wedge near `0` or `2π`, whose outward normals are opposed, is read
//! the same way: `n̂₁·n̂₂ < 0` there, and turning the second normal over
//! turns `k₂`'s sign with it, so the difference is still the two
//! sections' own.

use crate::extent::{bent_run_lever, past_twice};
use geom_core::k_stats::{decide_reported, detached, splice, splice_superseded};
use geom_core::{
    Band, Decide, Decided, Escalation, Lever, Margin, Point3, Real, Sign, Vec3, structure_ascends,
};

use crate::dihedral::{DIHEDRAL_WEDGE_ROWS, FaceJet, Station, WedgeRead};
use crate::reach::ReachBounds;

/// **What is known of the edge at the point a class is read at**.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Aim<T: Real> {
    /// The point alone.
    Point,
    /// The edge's direction there.
    Along(Vec3<T>),
    /// The station of the edge itself.
    At(Station<T>),
}

impl<T: Real> Aim<T> {
    /// The edge's direction, where it is known.
    pub(crate) fn tangent(&self) -> Option<Vec3<T>> {
        match self {
            Self::Point => None,
            Self::Along(tangent) => Some(*tangent),
            Self::At(station) => Some(station.tangent()),
        }
    }

    /// What the parting there is read over.
    pub(crate) fn over(&self) -> Over<'_, T> {
        match self {
            Self::At(station) => Over::Runs(station),
            Self::Point | Self::Along(_) => Over::Reach,
        }
    }
}

/// **What a parting is read over**: two different questions, which a
/// reader states.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Over<'s, T: Real> {
    /// An edge's class, at a station of it: over the shorter run of the
    /// edge's two faces (module docs, "The run").
    Runs(&'s Station<T>),
    /// Whether two surfaces are tangent at a point no edge's station is in
    /// hand for (a vertex, where a face's run off one edge is its extent
    /// off no other): over the faces' reach, the farther one's extent.
    Reach,
}

impl<'s, T: Decide> Over<'s, T> {
    /// `reach` as this question reads it.
    fn of<'r>(self, reach: ReachBounds<'r, T>) -> ReachBounds<'r, T> {
        match self {
            Self::Runs(_) => reach,
            Self::Reach => reach.alone(),
        }
    }

    /// The run from below with what the faces reach straight across the
    /// station, where one is read.
    fn run_at(self, reach: ReachBounds<'_, T>) -> Option<Lever<T>> {
        match self {
            Self::Runs(station) => reach.run_at(station),
            Self::Reach => None,
        }
    }
}

/// **Two faces' relative curvature across an edge at a station**, held
/// between two bounds, unsigned (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct AcrossBend<T> {
    below: T,
    above: T,
}

impl<T: Decide> AcrossBend<T> {
    /// The bounds at `p` off the faces' own curvatures along the
    /// directions square to `tangent`, their normals at the sine `sin`.
    pub(crate) fn along(
        [f1, f2]: [FaceJet<'_, T>; 2],
        p: Point3<T>,
        tangent: Vec3<T>,
        sin: T,
    ) -> Self {
        let tau = tangent.normalize();
        let own = |f: FaceJet<'_, T>| {
            let (n, length) = f.normal(p).direction_and_length();
            (f.bend(p, n.cross(tau).normalize(), length), n)
        };
        let ((k1, n1), (k2, n2)) = (own(f1), own(f2));
        // copysign-mint: asked — the second face's curvature is read against the normal on the first's side
        let read = Self::of(k1, k2 * n1.dot(n2).unit_sign(), sin);
        // An enclosure too wide to read a face's bend from its gradient:
        // the greatest it bends any way, off its stored sizes, is less.
        // A bend held as one number asks for no second reading.
        if !past_twice(read.above, Some(0.0)) {
            return read;
        }
        let any = Self::any_way([f1, f2], p);
        match any.above.structure_ends() {
            Some(most) if past_twice(read.above, Some(most.hi())) => any,
            _ => read,
        }
    }

    /// The bounds of two sections' curvatures `k1` and `k2`, read against
    /// normals on one side.
    fn of(k1: T, k2: T, sin: T) -> Self {
        let turn = sin.powi(2) * k1.abs().max(k2.abs());
        let apart = (k1 - k2).abs();
        Self {
            below: ((T::one() - sin.powi(2)) * (apart - turn)).max(T::zero()),
            above: (apart + turn).min(k1.abs() + k2.abs()),
        }
    }

    /// The bounds where the edge's direction is not in hand: nothing from
    /// below, and from above the two faces' greatest curvatures.
    pub(crate) fn any_way(faces: [FaceJet<'_, T>; 2], p: Point3<T>) -> Self {
        let [a, b] = faces.map(|f| f.sharpest_bend(p));
        Self {
            below: T::zero(),
            above: a + b,
        }
    }
}

/// The lever the sine is metered over at the run `run`: `R·g(q)`
/// (module docs), `q = x / sin θ`, `x = |κ_rel|·R`.
///
/// `sin θ·R·g(q)` is zero wherever the sine is, and is to be proved so
/// where the sine is zero as an expression, whatever number it rounds to
/// ([`at_run`]). So the sine is divided by only where it is the greater:
///
/// - no bend, `g = 1`: the parting is `sin θ·R`;
/// - a bend past the sine turns the faces back first, `g = sin θ / 2x`:
///   the parting is `sin²θ / 2|κ_rel|`;
/// - else the run ends first, `g = 1 − x / 2 sin θ`. It meets the last at
///   `x = sin θ`, each a half there.
///
/// Where the sine may be zero, or the two are not told apart, `g` is
/// `(sin θ − ½·min(x, sin θ)) / max(x, sin θ)`, the same value with the
/// sine read twice, held to the `[0, 1]` it lies in.
///
/// `None` where it is not read: where the bend may be nothing there too,
/// and it is `0/0`; or where `x` is no number, an unbounded bend over no
/// run or no bend over an unbounded run, which a least or a greatest
/// would drop and read a size from.
fn lever_over<T: Decide>(sin: T, bend: T, run: Lever<T>) -> Option<Lever<T>> {
    let (one, two) = (T::one(), T::integer(2));
    let turn = bend * run.length();
    if turn.is_poison() {
        return None;
    }
    let certain = sin.structure_positive();
    if certain && turn.point_value() == Some(0.0) {
        return Some(run);
    }
    let kept = if structure_ascends(sin, turn) {
        sin / (two * turn)
    } else if certain {
        let q = turn / sin;
        (one - q.min(one) / two) / q.max(one)
    } else {
        let most = turn.max(sin);
        if !most.structure_positive() {
            return None;
        }
        ((sin - turn.min(sin) / two) / most).max(T::zero()).min(one)
    };
    Some(bent_run_lever(run, kept))
}

/// **Whether the first order, `sin θ·R`, reads zero by its numbers**. The
/// faces part by no more, so where it does it stands for the parting.
///
/// A choice between two readings that each bound the parting, and no
/// verdict: the one chosen is decided.
fn first_order_is_nothing<T: Decide>(sin: T, run: Lever<T>, band: Band) -> bool {
    #[expect(
        clippy::disallowed_methods,
        reason = "domain: a choice between two sound readings, right at any ends"
    )]
    let ends = (sin * run.length()).unasked_ends();
    ends.is_some_and(|(_, hi)| hi <= band.zero())
}

/// **The sine of the angle between two faces' normals**, unsigned: from
/// their cross product, which keeps its digits where the faces are nearly
/// parallel. An enclosure of it past any sine's size (normals read over a
/// box wide beside their length) is met with the cosine's.
pub(crate) fn sine<T: Decide>(n1: Vec3<T>, n2: Vec3<T>) -> T {
    let magnitudes = n1.norm() * n2.norm();
    let sin = n1.cross(n2).norm() / magnitudes;
    // No sine is past one.
    if !past_twice(sin, Some(1.0)) {
        return sin;
    }
    let one = T::one();
    let cos = n1.dot(n2) / magnitudes;
    sin.min(one).max((one - cos.powi(2)).max(T::zero()).sqrt())
}

/// The parting at `run`, decided, with its lever.
///
/// **Where the first order over the run reads zero it is the reading**,
/// before any bend is asked: the parting is no more, and `sin θ·R` is a
/// product of the sine, proved zero wherever the sine is. A bend divides
/// by the sine or by itself, and where both are zero as expressions, two
/// faces of one curvature meeting smooth, their rounded numbers would
/// choose a form that is `0/0`, which nothing proves zero
/// (`crates/topo/src/one_record.rs` rests a kept plane on this margin).
///
/// Where the sine and the bend may both be zero no parting is proven.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the first order where the bend's turning point is 0/0: spliced where it reads zero, superseded where the least parting stands for it"
)]
fn at_run<T: Decide>(
    sin: T,
    bend: T,
    run: Lever<T>,
    band: Band,
) -> Result<(Decided, Lever<T>), Escalation<WedgeRead>> {
    let name = DIHEDRAL_WEDGE_ROWS.name;
    let read = |lever| {
        Ok((
            decide_reported(name, Margin::levered(sin, lever), band)?,
            lever,
        ))
    };
    let turn = bend * run.length();
    if !turn.is_poison() && first_order_is_nothing(sin, run, band) {
        return read(run);
    }
    if let Some(lever) = lever_over(sin, bend, run) {
        return read(lever);
    }
    // Unread, not zero: refused as poison.
    if sin.is_poison() || turn.is_poison() {
        return read(bent_run_lever(run, turn));
    }
    let (first, log) = detached(|| read(run));
    if matches!(&first, Ok((d, _)) if d.sign == Sign::Zero) {
        splice(log);
        return first;
    }
    splice_superseded(log);
    read(bent_run_lever(run, T::zero()))
}

/// The levers of the parting from below and from above, undecided: what
/// a refusal weighs where the parting is not asked.
pub(crate) fn levers<T: Decide>(
    sin: T,
    bend: AcrossBend<T>,
    reach: ReachBounds<'_, T>,
    over: Over<'_, T>,
) -> [Lever<T>; 2] {
    let reach = over.of(reach);
    let run = over.run_at(reach).unwrap_or_else(|| reach.run());
    let above = reach.run_above();
    [
        lever_over(sin, bend.above, run).unwrap_or_else(|| bent_run_lever(run, T::zero())),
        lever_over(sin, bend.below, above).unwrap_or(above),
    ]
}

/// **The parting at a station, decided** (module docs): Positive a
/// crease, Zero a tangency, with the levers the sine was metered over from
/// below and from above, the crease's below in both. It is read over what
/// `over` asks. What the faces reach straight across the station is read
/// only where their boundaries' farthest does not settle a crease
/// ([`crate::ReadRun::run_at`]).
///
/// # Errors
///
/// The parting in band from below, or from above where it is Zero from
/// below; the straddle, where the two read apart.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the run off the boundaries' farthest, then with what the faces reach across the station where that settles no crease, then the parting from above; the rung that answers is spliced and the ones it stands over superseded"
)]
pub(crate) fn decide_parting<T: Decide>(
    sin: T,
    bend: AcrossBend<T>,
    reach: ReachBounds<'_, T>,
    over: Over<'_, T>,
    band: Band,
) -> Result<(Decided, [Lever<T>; 2]), Escalation<WedgeRead>> {
    let reach = over.of(reach);
    let (mut lower, mut log) = detached(|| at_run(sin, bend.above, reach.run(), band));
    let settled = matches!(&lower, Ok((d, _)) if d.sign != Sign::Zero);
    if !settled && let Some(run) = over.run_at(reach) {
        splice_superseded(log);
        (lower, log) = detached(|| at_run(sin, bend.above, run, band));
    }
    splice(log);
    let (lower, lever) = lower?;
    if lower.sign != Sign::Zero {
        return Ok((lower, [lever, lever]));
    }
    let name = DIHEDRAL_WEDGE_ROWS.name;
    let above = reach.run_above();
    let bent = lever_over(sin, bend.below, above);
    let tangency = |lower| Ok((lower, [lever, bent.unwrap_or(above)]));
    // The first order, which the parting is never past.
    let (first, log) = detached(|| decide_reported(name, Margin::levered(sin, above), band));
    if matches!(&first, Ok(d) if d.sign == Sign::Zero) {
        splice(log);
        return tangency(lower);
    }
    // Where the bend from below may be nothing it bounds nothing, and the
    // first order's reading stands.
    let second = match bent {
        Some(lever) => {
            splice_superseded(log);
            decide_reported(name, Margin::levered(sin, lever), band)?
        }
        None => {
            splice(log);
            first?
        }
    };
    if second.sign == Sign::Zero {
        return tangency(lower);
    }
    Err(geom_core::k_stats::straddle(
        DIHEDRAL_WEDGE_ROWS.straddle,
        lower,
        second,
        band,
    ))
}

/// **A station that is no tangency's**, as the refusal it reads: the
/// parting Zero from above and the sine at the faces' arm, from below,
/// off zero, a joint drawn just off tangent. In band the sine's own
/// refusal, past it the straddle of the two readings.
pub(crate) fn sliver_at<T: Decide>(
    faces: [FaceJet<'_, T>; 2],
    station: &Station<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<(), Escalation<WedgeRead>> {
    let p = station.point();
    let [n1, n2] = faces.map(|f| f.normal(p));
    let sin = sine(n1, n2);
    let bend = AcrossBend::along(faces, p, station.tangent(), sin);
    let reach = faces
        .into_iter()
        .fold(reach, |reach, f| reach.folded(f.arm(p)));
    let Ok((parting, _)) = decide_parting(sin, bend, reach, Over::Runs(station), band) else {
        return Ok(());
    };
    if parting.sign != Sign::Zero {
        return Ok(());
    }
    let arm = reach.below();
    let angle = decide_reported(DIHEDRAL_WEDGE_ROWS.name, Margin::levered(sin, arm), band)?;
    if angle.sign == Sign::Positive {
        return Err(geom_core::k_stats::straddle(
            DIHEDRAL_WEDGE_ROWS.straddle,
            parting,
            angle,
            band,
        ));
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::*;
    use geom::Surface;
    use geom_core::test_support::{RawEnds as _, fixture_lever};
    use geom_core::{Interval, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// `m` at a run and a bend, both exact.
    fn parting(sin: f64, bend: f64, run: f64) -> f64 {
        sin * lever_over(sin, bend, fixture_lever(run)).unwrap().length()
    }

    /// The lever's closed form is the greatest of `sin·s − ½·bend·s²`
    /// over the run, sampled as far as the bend leaves any.
    #[test]
    fn the_lever_is_the_greatest_parting_over_the_run() {
        for (sin, bend, run) in [
            (1e-4, 1e3, 1.0),
            (1e-4, 1e3, 1e-7),
            (0.3, 0.0, 2.0),
            (1.0, 1e3, 1.0),
            (2e-3, 2.0, 1e-3),
        ] {
            let far = run.min(2.0 * sin / bend);
            let greatest = (0..=100_000)
                .map(|i| far * f64::from(i) / 1e5)
                .map(|s| sin * s - bend * s * s / 2.0)
                .fold(0.0, f64::max);
            let read = parting(sin, bend, run);
            assert!(
                read >= greatest * (1.0 - 1e-12) && read <= greatest * (1.0 + 1e-3) + 1e-18,
                "sin {sin}, bend {bend}, run {run}: {read:e} against {greatest:e}"
            );
        }
        // No bend reads nothing at no angle, and an unbounded one closes.
        assert_eq!(parting(0.0, 1.0, 1.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            parting(1.0, f64::INFINITY, 1.0).to_bits(),
            0.0_f64.to_bits()
        );
    }

    /// **The reading is the closed form's to rounding, on both sides of
    /// where it changes over**, and so is its verdict: against
    /// `R·(1 − ½·min(q, 1)) / max(q, 1)`, the sine divided by throughout,
    /// over drawn sines, runs and bends, the bend about the sine as often
    /// as far from it. The two forms meet at `x = sin θ`.
    #[test]
    fn the_reading_is_the_closed_form_on_both_sides_of_its_changeover() {
        let mut rng = test_utils::fuzz::start("the parting's closed form");
        let band = band();
        let (mut past, mut short, mut verdicts) = (0, 0, [0; 3]);
        for i in 0..test_utils::fuzz::scaled(20_000) {
            let sin = rng.log_uniform(1e-12, 1.0);
            let run = rng.log_uniform(1e-6, 1e3);
            let turn = sin
                * match i % 4 {
                    0 => 1.0,
                    1 => rng.range(0.999, 1.001),
                    _ => rng.log_uniform(1e-6, 1e6),
                };
            let bend = if i % 40 == 2 { 0.0 } else { turn / run };
            let q = bend * run / sin;
            if q > 1.0 {
                past += 1;
            } else {
                short += 1;
            }
            let closed = sin * run * (1.0 - q.min(1.0) / 2.0) / q.max(1.0);
            let read = parting(sin, bend, run);
            assert!(
                (read - closed).abs() <= 8.0 * f64::EPSILON * closed,
                "sin {sin:e}, bend {bend:e}, run {run:e}: {read:e} against {closed:e}"
            );
            // A reading within rounding of a band's edge may fall to either side.
            let near = |edge: f64| (closed / edge - 1.0).abs() < 1e-12;
            if near(band.zero()) || near(band.escalate()) {
                continue;
            }
            let read = decide_parting(
                sin,
                AcrossBend {
                    below: bend,
                    above: bend,
                },
                ReachBounds::exact(fixture_lever(run)),
                Over::Reach,
                band,
            );
            let owed = if closed <= band.zero() {
                0
            } else if closed < band.escalate() {
                1
            } else {
                2
            };
            verdicts[owed] += 1;
            assert_eq!(
                match &read {
                    Ok((d, _)) if d.sign == Sign::Zero => 0,
                    Ok(_) => 2,
                    Err(_) => 1,
                },
                owed,
                "sin {sin:e}, bend {bend:e}, run {run:e}, parting {closed:e}: {read:?}"
            );
        }
        assert!(
            past > 1000 && short > 1000 && verdicts.iter().all(|&n| n > 100),
            "{past} past the changeover, {short} short, verdicts {verdicts:?}"
        );
    }

    /// **A sine that is zero as an expression proves the parting zero,
    /// whatever number it rounds to.** The sine of a half turn, `1.2e-16`
    /// as a number, and a zero written as one: over flat faces, over
    /// faces that bend apart, and over faces of one curvature, whose bend
    /// is zero as an expression too and rounds to less than the sine. The
    /// sine of an angle that may move proves nothing.
    ///
    /// Red where the sine is divided by there: the margin is then `0/0`,
    /// a tangency by its number that no proof reaches, and the plane two
    /// faces are merged onto by it rests on it.
    #[test]
    fn a_sine_that_is_zero_proves_the_parting_zero_whatever_it_rounds_to() {
        use geom_core::sym::deferred::{discharge_or_why, with_deferred_session};
        use geom_core::{ParamSymbol, Sym, SymBudget, SymRetry, SymRules};
        type S = Sym<f64>;
        let budget = SymBudget {
            max_terms: 512,
            max_degree: 128,
        };
        let ((), _) = with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
            let lit = S::from_f64;
            let p = |name: &str, v| S::param(ParamSymbol::new(test_utils::symbol_id(name)), v);
            let (x, y, z) = (p("x", 0.1), p("y", 0.2), p("z", 0.3));
            let one_curvature = (((x + y) + z) - (x + (y + z))).abs();
            let half_turn = S::pi().sin();
            let run = p("run", 0.5);
            assert!(
                structure_ascends(lit(0.0), half_turn),
                "it rounds past zero"
            );
            assert!(
                structure_ascends(lit(0.0), one_curvature)
                    && structure_ascends(one_curvature, half_turn),
                "and the bend to less"
            );
            let proven = |sin: S, bend: S| {
                let (read, _) = decide_parting(
                    sin,
                    AcrossBend {
                        below: bend,
                        above: bend,
                    },
                    ReachBounds::exact(fixture_lever(run)),
                    Over::Reach,
                    band(),
                )
                .expect("a tangency");
                assert_eq!(read.sign, Sign::Zero);
                discharge_or_why(read.margin).is_ok()
            };
            for (what, bend) in [
                ("flat", lit(0.0)),
                ("bent", lit(2.0)),
                ("of one curvature", one_curvature),
            ] {
                assert!(proven(half_turn, bend), "{what}, at a half turn");
                assert!(proven(lit(0.0), bend), "{what}, at zero");
                let moving = p("t", core::f64::consts::PI).sin();
                assert!(!proven(moving, bend), "{what}, at an angle that may move");
            }
        });
    }

    /// **The lesser of `sin θ·R` and `sin²θ/2κ` is not the parting**: at
    /// `R = sin θ/2κ` it reads 4/3 of it. Here it is past the escalation
    /// band, `1.2·Kε`, where the faces part by `0.9·Kε`.
    #[test]
    fn the_exact_form_is_in_band_where_the_lesser_of_the_two_is_past_it() {
        let bend = 1.0_f64;
        let sin = (2.4 * band().escalate() * bend).sqrt();
        let run = sin / (2.0 * bend);
        let lesser = (sin * run).min(sin * sin / (2.0 * bend));
        assert!(lesser > band().escalate(), "{lesser:e}");
        assert!((lesser / parting(sin, bend, run) - 4.0 / 3.0).abs() < 1e-9);
        let read = decide_parting(
            sin,
            AcrossBend {
                below: bend,
                above: bend,
            },
            ReachBounds::exact(fixture_lever(run)),
            Over::Reach,
            band(),
        );
        assert!(read.is_err(), "{read:?}");
    }

    /// **The bend's bounds hold the sections' own second order.** Two
    /// sections, a circle of curvature `k₁` along the first face's
    /// tangent and one of `k₂` at `θ` from it, both through the station:
    /// the second difference of their gap off the first tangent, at a
    /// step of the second section, against the bounds. Among them two of
    /// one curvature, whose `|k₁ − k₂|` is zero and whose gap is not.
    #[test]
    fn the_bends_bounds_hold_the_sections_second_order() {
        // The point of a section of curvature `k` at arc length `s`.
        let on = |k: f64, s: f64| {
            if k == 0.0 {
                (s, 0.0)
            } else {
                ((k * s).sin() / k, (1.0 - (k * s).cos()) / k)
            }
        };
        let mut short = 0;
        for theta in [1e-3_f64, 0.05, 0.4, 1.0, 1.5] {
            for (k1, k2) in [
                (1.0, 1.0),
                (1.0, 0.98),
                (1.0, -0.4),
                (0.0, 0.7),
                (-0.6, -0.6),
                (0.3, 1.0),
            ] {
                let (sin, cos) = theta.sin_cos();
                // The second section's height off the first's, both read
                // off the first tangent, at the same place along it.
                let gap = |s: f64| {
                    let (x, y) = on(k2, s);
                    let (x, y) = (x * cos - y * sin, x * sin + y * cos);
                    let first = if k1 == 0.0 {
                        0.0
                    } else {
                        (1.0 - (1.0 - (k1 * x).powi(2)).sqrt()) / k1
                    };
                    y - first
                };
                let h = 1e-3;
                let second = ((gap(h) + gap(-h) - 2.0 * gap(0.0)) / (h * h)).abs();
                let AcrossBend { below, above } = AcrossBend::of(k1, k2, sin);
                assert!(
                    below - 1e-5 <= second && second <= above + 1e-5,
                    "θ {theta}, k {k1} and {k2}: {second} outside {below}..{above}"
                );
                if (k1 - k2).abs() + 1e-4 < second {
                    short += 1;
                }
            }
        }
        assert!(short > 5, "|k₁ − k₂| alone is short at {short}");
    }

    /// The shorter run of two faces as a pose states it, one number from
    /// below and one from above.
    struct Stated {
        below: f64,
        above: f64,
    }

    impl crate::ReadRun<f64> for Stated {
        fn run(&self) -> Lever<f64> {
            fixture_lever(self.below)
        }
        fn run_at(&self, _: &Station<f64>) -> Lever<f64> {
            fixture_lever(self.below)
        }
        fn above(&self) -> Option<Lever<f64>> {
            Some(fixture_lever(self.above))
        }
    }

    /// Whether the parting straddles over the runs and the bends stated.
    fn straddles(sin: f64, runs: &Stated, bend: AcrossBend<f64>) -> bool {
        let line = geom::Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_y());
        let station = Station::on(&line, 0.0);
        let reach = ReachBounds::exact(fixture_lever(1.0)).with_run(runs);
        let read = decide_parting(sin, bend, reach, Over::Runs(&station), band());
        matches!(
            read,
            Err(e) if e.source().predicate == Some(DIHEDRAL_WEDGE_ROWS.straddle.erased())
        )
    }

    /// **A tangency is read from above, run and bend alike.** Faces that
    /// may run a metre and are known to run nothing, or that may bend a
    /// little and are not known to bend less than `1e12`, part by nothing
    /// that is proved and by more than the band for all that is known:
    /// neither a crease nor a tangency. Red where a tangency is accepted
    /// off the reading from below, off the run from below, or off the bend
    /// from above.
    #[test]
    fn faces_not_shown_to_part_are_not_shown_to_be_tangent() {
        let flat = AcrossBend {
            below: 0.0,
            above: 0.0,
        };
        let short = Stated {
            below: 0.0,
            above: 1.0,
        };
        assert!(straddles(0.1, &short, flat), "the run");
        let metre = Stated {
            below: 1.0,
            above: 1.0,
        };
        let bent = AcrossBend {
            below: 1.0,
            above: 1e12,
        };
        assert!(straddles(0.1, &metre, bent), "the bend");
    }

    /// **A lever that is no number is no class**: an unbounded run at no
    /// bend, and an unbounded bend over no run, are `∞·0`, and each is
    /// refused as poison.
    #[test]
    fn a_bend_and_a_run_with_no_product_refuse() {
        for (bend, run) in [(0.0, f64::INFINITY), (f64::INFINITY, 0.0)] {
            for sin in [0.0, 1e-3, 1.0] {
                assert!(lever_over(sin, bend, fixture_lever(run)).is_none());
                let read = at_run(sin, bend, fixture_lever(run), band());
                assert!(
                    matches!(&read, Err(e) if e.source().margin.is_invalid()),
                    "sin {sin}, bend {bend}, run {run}: {read:?}"
                );
            }
        }
    }

    /// **Two sections part no faster than the two bend**: the bound from
    /// above is never past `|k₁| + |k₂|`, where the turn between them
    /// would carry it.
    #[test]
    fn the_bend_from_above_is_no_more_than_the_two_faces() {
        for (k1, k2) in [(1.0, -1.0), (1.0, 1.0), (0.0, -0.7), (2.0, -0.1)] {
            for sin in [0.0, 0.3, 1.0] {
                let AcrossBend { above, .. } = AcrossBend::of(k1, k2, sin);
                assert!(
                    above <= f64::abs(k1) + f64::abs(k2),
                    "{k1}, {k2}, {sin}: {above}"
                );
            }
        }
    }

    /// **The sine at `Interval` is read off the cosine too**: of a normal
    /// and one all but square to it, whose length is known to a factor of
    /// ten, the cross product over the lengths says no more than a tenth.
    #[test]
    fn two_normals_all_but_square_read_a_sine_near_one_however_wide() {
        let read = sine(
            Vec3::new(Interval::one(), Interval::zero(), Interval::zero()),
            Vec3::new(
                Interval::from_bounds(-0.1, 0.1),
                Interval::from_bounds(0.3, 3.0),
                Interval::zero(),
            ),
        );
        assert!(read.lo() > 0.9 && read.hi() <= 1.0, "{read:?}");
    }

    /// **A bend read over a wide box is no more than twice the faces' own
    /// greatest**: a plane on a unit cylinder, at a point known to a third
    /// of its radius, where the gradient's quotient alone reads far past
    /// the cylinder's `1`.
    #[test]
    fn a_bend_over_a_wide_box_is_the_faces_greatest() {
        let at = Interval::from_f64;
        let around = |x: f64| Interval::from_bounds(x - 0.33, x + 0.33);
        let origin = Point3::<Interval>::origin();
        let (x, z) = (
            Vec3::new(at(1.0), at(0.0), at(0.0)),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
        );
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(origin, x, z),
            radius: geom::Radius::fixture(at(1.0), Tol::witness()),
        };
        let plane = Surface::Plane {
            frame: geom::Frame::new(origin + z, z, x),
        };
        let faces = [FaceJet::Implicit(&cylinder), FaceJet::Implicit(&plane)];
        let p = Point3::new(at(0.0), around(0.0), around(1.0));
        let read = AcrossBend::along(faces, p, x, Interval::zero());
        assert!(read.above.hi() <= 2.0, "{read:?}");
    }

    /// **A cusp's curvatures are read on one side**: a cylinder resting on
    /// a plane, and one resting in a cylinder of a larger radius, read the
    /// same bend whichever way the second face's normal points, `1/r` and
    /// `1/r − 1/R`; from outside each other `1/r + 1/R`.
    #[test]
    fn the_bend_is_read_on_one_side_whatever_way_the_normals_point() {
        let at = Point3::new(0.0, 0.0, 0.0);
        let cylinder = |radius: f64, up: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, up * radius),
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        };
        let plane = |up: f64| Surface::Plane {
            frame: geom::Frame::new(at, Vec3::new(0.0, 0.0, up), Vec3::unit_x()),
        };
        let bend = |a: &Surface<f64>, b: &Surface<f64>| {
            let read = AcrossBend::along(
                [FaceJet::Implicit(a), FaceJet::Implicit(b)],
                at,
                Vec3::unit_x(),
                0.0,
            );
            assert!((read.below - read.above).abs() < 1e-12, "{read:?}");
            read.above
        };
        let small = cylinder(0.5, 1.0);
        for up in [1.0, -1.0] {
            assert!((bend(&small, &plane(up)) - 2.0).abs() < 1e-12);
        }
        assert!((bend(&small, &cylinder(2.0, 1.0)) - 1.5).abs() < 1e-12);
        assert!((bend(&small, &cylinder(2.0, -1.0)) - 2.5).abs() < 1e-12);
        // With no direction in hand, no less than either pairing's: the
        // two bends' sum, and not the greater.
        let any = AcrossBend::any_way(
            [
                FaceJet::Implicit(&small),
                FaceJet::Implicit(&cylinder(2.0, -1.0)),
            ],
            at,
        );
        assert!(any.above >= 2.5 - 1e-12 && any.below == 0.0, "{any:?}");
    }

    /// **Two faces at a zero angle over a box read a tangency**: two
    /// planes, where the bend's turning point is `0/0`, and two that bend
    /// apart, where dividing by the sine reads nothing.
    #[test]
    fn two_faces_at_no_angle_over_a_box_are_tangent() {
        let sin = Interval::from_bounds(0.0, 1e-16);
        for (below, above) in [(0.0, 0.0), (0.0, 1e-16), (2.0, 2.1)] {
            let read = decide_parting(
                sin,
                AcrossBend {
                    below: Interval::from_f64(below),
                    above: Interval::from_f64(above),
                },
                ReachBounds::exact(fixture_lever(Interval::from_f64(1.9))),
                Over::Reach,
                band(),
            );
            assert!(
                matches!(read, Ok((d, _)) if d.sign == Sign::Zero),
                "bend {below:e} to {above:e}: {read:?}"
            );
        }
    }

    /// **A wall tangent to a floor at `Interval` reads a tangency**, its
    /// normals parallel to rounding, over a reach read whole or from below
    /// alone.
    #[test]
    fn a_wall_tangent_to_a_floor_over_a_box_is_a_tangency() {
        let v = |x: f64, y: f64, z: f64| {
            geom_core::Vec3::new(
                Interval::from_f64(x),
                Interval::from_f64(y),
                Interval::from_f64(z),
            )
        };
        let origin = Point3::origin();
        let third = Interval::one() / Interval::from_f64(3.0);
        let floor = Surface::Plane {
            frame: geom::Frame::new(origin, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
        };
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                origin + v(0.0, 0.0, 1.0) * third,
                v(0.0, 1.0, 0.0),
                v(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(third, Tol::witness()),
        };
        let line = geom::Curve3::line(origin, geom_core::UnitVec3::exact_y());
        let one = fixture_lever(Interval::one());
        for reach in [ReachBounds::exact(one), ReachBounds::below_only(one)] {
            let read = crate::dihedral::must_carry_over_edge(
                &floor,
                &wall,
                &line,
                Interval::from_f64(0.0),
                Interval::one(),
                reach,
                band(),
            );
            assert_eq!(read, crate::MustCarryVerdict::JetDeterminate);
        }
    }
}
