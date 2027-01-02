//! The Hoffmann §6.2 stepper — **untrusted** (M5 PR 7 spec §1, C3).
//!
//! # Nothing here is trusted, and that is the design
//!
//! This module is a *candidate generator*. Its product is a polyline of
//! states (plus frames) handed to the PR 4 fitting stack; the **C2
//! certificate is the only gate** ([`super::certify`]). A branch jump
//! is not something a step predicate catches — no local datum can prove
//! the global property "no other branch within reach" — it is a
//! certificate refusal: the uniqueness tube fails to be a graph, or
//! transversality dies, and the refusal is typed. C3 inverts the
//! planning question on purpose.
//!
//! # The stepper (realized)
//!
//! At the current state `x`, with `A` the [`LocalSystem`] Jacobian:
//!
//! 1. `Svd<M, N>` of `A`. The null direction is the unit tangent `d₁`,
//!    oriented against the previous step; `σ_min` is Hoffmann's
//!    transversality signal (p. 217), reported as diagnostic.
//! 2. **`MarchRead::Transversality`**: the *decision* uses the dimensionally
//!    honest form `sin θ · arm` in meters — θ the angle between the two
//!    surface normals, `arm` the shorter of the surfaces' curvature
//!    radius at the state and the extent —
//!    exactly `WedgeRead::Wedge`'s shape (D4 ¶1). `Sign::Zero` is the
//!    **sliver band**: refuse toward C7 (`TangentIntersection`, PR 9).
//!    We never desingularize; Hoffmann §6.5's quadratic-transformation
//!    tracing through singular points is deliberately not adopted.
//! 3. `A·d₂ = b₂` solved **minimum-norm** — which *is* Frenet's γ₂ = 0
//!    (see [`geom_core::linalg::svd`]'s module docs for the one-line
//!    derivation from unit speed).
//! 4. `A·d₃ = b₃` minimum-norm, then `d₃ ← d₃ − κ²·d₁` with
//!    `κ = ‖d₂‖` — Frenet's γ₃ = −κ².
//! 5. **Step size**: the smallest of these rungs binds.
//!    - Hoffmann's small-contribution heuristic (p. 215): the
//!      approximant's quadratic and cubic terms within
//!      [`SSI_STEP_RELATIVE`] of its linear one, read twice, on the
//!      carrier `C = P(x)` in metres ([`LocalSystem::carrier_jet`]),
//!      `H ≤ 2ρ/κ` with `κ = ‖C″⊥‖/‖C′‖²` and the cubic rung on `‖C‴⊥‖`,
//!      and on the state, whose bending on a chart lane holds the wall
//!      pcurve's.
//!    - The between-sample error of the cubic through the samples within
//!      [`SSI_STEP_DEVIATION`]·ε on the carrier (`H ≤ (24δε/κ³)^¼`).
//!    - The domain's diagonal.
//!    - The restart: twice the last step kept.
//! 6. **The residual test.** The predicted state is kept where its
//!    residual is at most ε plus the residual the state it steps from
//!    settled to; a step whose end leaves the wall has its midpoint
//!    inside and kept instead. Otherwise the step halves and predicts
//!    again, every try counting against the step budget
//!    ([`super::SSI_MAX_STEPS`]), down to the band, where
//!    **`MarchRead::StepProgress`** refuses: a stepper that cannot move at this
//!    tolerance says so.
//! 7. Advance by the cubic approximant, then **the settle**
//!    ([`settle`]): minimum-norm Newton keeping its lowest-residual
//!    state, stopping on its own progress ([`SettleStop`]). The state is
//!    kept where that residual is within ε; a state not kept refuses
//!    carrying its residual, undecided up to K·ε and sign-certain past
//!    it ([`Unsettled`]), and a caller that reads a failed settle as a
//!    fact reads only the sign-certain arm so.
//!
//! # The idealized stepper (the differential spec, T4/PERF-PLAN §4.4)
//!
//! [`StepperMode::Idealized`] replaces steps 3–6 with a **tangent-line
//! step of fixed tiny length** [`SSI_IDEALIZED_STEP`] — ten readable
//! lines that *define* the traced locus. Everything else (the
//! transversality band, Newton refinement, the closure pair, the
//! domain's exit) is shared, so the differential suite compares the
//! two steppers and nothing else.
//!
//! **What the differential pin can and cannot be.** PERF-PLAN §4.2's
//! usual pin is byte-equality; it is not available here and pretending
//! otherwise would be the dishonest option. The two steppers place
//! *different numbers of samples at different arc lengths* by
//! construction — that is the entire difference between them — so no
//! output object is common to both. The honest executable pin, which
//! the suite uses, is: identical **branch topology** (count, closure
//! verdict, end kind per branch) and every idealized sample lying
//! within the realized branch's own **certified** residual band of the
//! realized carrier. A divergence in either is a definite bug in the
//! realized stepper, which is what §4.3's correlated-error argument
//! asks the pin to catch.
//!
//! # Closure and loop topology are margined decisions
//!
//! Whether a trace is back at its seed, and whether it came back as it left,
//! are two named Q1 trileans, never raw comparisons (C3). Which step is asked
//! of the seed, and which samples a closed trace keeps
//! (`MarchRead::ClosureSample`), answer neither:
//!
//! - **`MarchRead::ClosureReturn`** — "the trace is back at its start":
//!   asked on every step that comes within its own length of the seed, of
//!   the place where the trace crosses the plane through the seed square
//!   to its own direction there ([`meeting`]). That place is predicted by
//!   the step's approximant, settled onto the locus, and its distance from
//!   the seed is measured **in space**. The margin is what is left of that
//!   distance past what the two states' own residuals leave them apart,
//!   the residuals over `sin θ`, and nil within them: `Zero` is the seed
//!   itself, and `Positive` another strand, which the trace goes on past. In the
//!   band neither is shown, and the trace refuses rather than go round.
//!   Where the approximant is not on the locus at that place, the strand it
//!   leads to is not known either, and the step is taken shorter and asked
//!   again. A place more than a step from the seed on the chart is another
//!   strand and is not measured: a wall whose sides meet, or stop a few ε
//!   short of it, comes back to the seed's point of space at another of its
//!   chart. Armed only after the trace has left a three-step neighborhood
//!   of its seed (a structural latch, not a decision).
//!
//!   The distance is not measured through the chart's scales
//!   ([`LocalSystem::coordinate_scale`]), which read several times the
//!   true one on an oblique chart: against the step's length in metres a
//!   step over the seed can then have both its ends too far off to be read
//!   as a return, and the trace goes round again.
//!
//!   A trace of the locus that comes round passes through the seed itself,
//!   so the step that passes it comes within its own length of it and is
//!   asked, and the answers are the close, another strand or a refusal. No
//!   seed falls between two steps: which of them is asked is read at the
//!   settled state that they share ([`meeting`]). No
//!   length by which a trace should be back is assumed; one that never is
//!   spends the step budget ([`SsiError::StepBudget`]).
//!
//!   What the closure claims beyond that is the certificate's: the carrier
//!   is fitted through the closing piece as through any other, and its one
//!   arc is proved over the whole of it. That piece runs from before the
//!   first of the samples near the seed ([`Arrival`]) and can be several steps
//!   long. The fit measures it as it does every gap, and samples it closer
//!   where the cubic misses the branch there (`super::refine`'s
//!   `sampled_between`).
//! - **`MarchRead::ClosureTangent`** — "this branch closed, it did not merely
//!   arrive somewhere": the margin is `cos φ · arc`, `φ` the angle
//!   between the returning tangent and the seed tangent, `arc` the
//!   branch's own arc length as the lever arm. `Positive` is the
//!   affirmative (the trace came back running the same way it left);
//!   `Zero` means the two directions are perpendicular to within the
//!   band and `Negative` means it came back *reversed* — a cusp or a
//!   retrace, either way not a loop, and both refuse.
//!
//!   The margin is deliberately **not** `sin φ · arc`. A discretely
//!   marched loop closes at a point a step away from its seed, so its
//!   returning tangent differs from the seed tangent by `O(hκ)` —
//!   metering *that* against ε would demand nanoradian agreement from a
//!   stepper the design explicitly does not trust, and every honest
//!   loop would refuse. What this predicate is for is telling a closure
//!   apart from a *crossing*, and that distinction lives at `O(1)` in
//!   the angle, which is exactly where `cos φ` reads it. The angle is
//!   between the two velocities in space, and not between the states'
//!   directions, which a chart much longer one way swings round. The
//!   fine-grained question — "is there really only one arc here?" — is
//!   not a stepper question at all: it is limb 3's, where a genuine
//!   self-crossing makes the uniqueness tube's enclosure straddle.
//!
//! # How a branch ends, by lane
//!
//! The two lanes end an open branch differently, and the type says
//! which: [`march`] takes an [`Exit`], and each lane has its own.
//!
//! - **The chart lanes ([`RectExit`])** decide their domain boundary
//!   before any march (`super::boundary`, `super::pair`): the crossings
//!   of the locus with the knot rectangles are known, certified, and are
//!   the only ends an open branch has. The march leaving the rectangle
//!   is a structure test on the chart coordinates, not a decision: the
//!   trace stops at its first state outside and hands back that step,
//!   and the caller matches it to the crossing it left through.
//! - **The ℝ³ lane** marches in a ball its pair's pose gives, and has an
//!   exit for each thing that ball can be. Where it holds the whole
//!   section ([`HeldExit`]) the section has no boundary to meet: a branch
//!   closes or ends at a node, and no cut end can be written. Where it is
//!   the operation's region ([`BallExit`]) a branch ends where it crosses
//!   the sphere, a structure test as the rectangle's is: the crossing is
//!   found by bisecting the step that leaves, wherever that step lands,
//!   and the carry matches it to a cut end the ruling sweep certified.
//!   Where a cone pair read over a cover has its sweep cut by the cover's
//!   window along the ruled cone's axis too ([`WindowExit`]), a branch
//!   ends the same way at whichever of the window's ends and the sphere
//!   it crosses first.
//!
//! A settled seed outside its lane's domain is no branch
//! ([`super::SsiError::SeedOffDomain`]): on a chart lane it lies on a
//! branch the boundary pass already traced from its crossings, and in
//! space the count's match, or the accounting pass, decides whether that
//! was a miss.

use core::convert::Infallible;

use geom_core::linalg::svd::Svd;
use geom_core::{Band, Margin, NonzeroSign, Point3, Real, Sign, Vec3};

use crate::dihedral::{decide, decide_nonzero, decide_positive};
use crate::pair_section::ruling::Window;
use crate::recourse::{Refused, RefusedArm};

use super::exhaust::UvRect;
use super::section::{BandVerdict, band_verdict};
use super::system::{LocalSystem, SectionSystem};
use super::{SsiError, TraceDecision};

/// The site `SSI_MARCH_MUTANT` names at compile time, which then takes
/// the reading the march's rows hold it against ([`mutant`]).
/// `option_env!` because `scripts/gates/no-ambient-env.sh` forbids a
/// runtime read in `crates/*/src`.
const MUTANT: Option<&str> = option_env!("SSI_MARCH_MUTANT");

/// **The march's settle and its door's re-posing read wrong again, one
/// site at a time**: each site keeps a one-line hook that asks whether
/// it is named, and answers nothing unless it is. The rows each one
/// reds name it in their docs: the unit rows of `ssi::march`,
/// `ssi::pose` and `ssi`'s endings, and the far-pose rows of
/// geom-brep's `tests/m5_pr7_ssi.rs`, `tests/nurbs_nurbs_section.rs` and
/// `tests/implicit_chart_section.rs` and topo's `tests/the_offset_door_reads_a_far_spline_pair_about_its_own_point.rs`.
pub const MUTANT_SITES: [&str; 10] = [
    // The settle reaches its target on its residual alone.
    "settle-targets-its-residual",
    // The settle hands back its last state, not its lowest.
    "settle-keeps-last",
    // The settle ends at a correction that finds no new lowest.
    "settle-ends-at-a-rise",
    // The settle spends 64 corrections and no more.
    "settle-spends-64",
    // A failed settle inside the domain reads its point as outside it.
    "ball-miss-is-outside",
    // A state is kept on a residual within K·ε, not ε.
    "settle-keeps-in-band",
    // A state not kept is read sign-certain below K·ε.
    "settle-certain-in-band",
    // The door reads its operands where they are stored, unposed.
    "world-coordinates",
    // A proof is moved to the world though a number of its support rounds.
    "moved-proof-rounds",
    // The endings that stopped short stand sign-certain, no value read.
    "ending-certain-unread",
];

/// Whether `site` is the one `SSI_MARCH_MUTANT` names ([`MUTANT_SITES`]).
#[doc(hidden)]
#[must_use]
pub fn mutant(site: &str) -> bool {
    debug_assert!(
        MUTANT_SITES.contains(&site),
        "an unlisted mutant site: {site}"
    );
    MUTANT == Some(site)
}

geom_core::decisions! {
    /// What the march reads of its steps, its closure and its ends.
    pub enum MarchRead {
        /// The march's lever has a length.
        TransversalityArm,
        /// The two surfaces cross.
        Transversality,
        /// Which way the locus runs, by the surfaces' own direction.
        LocusHeading,
        /// A step moves.
        StepProgress,
        /// A return runs the way the march left.
        ClosureTangent,
        /// A march is back at its start.
        ClosureReturn,
        /// A sample stands within a step of the march's start.
        ClosureSample,
        /// A branch is longer than a step.
        ShortBranch,
        /// A state's residual off the locus, at the state the settle keeps.
        SettleResidual,
        /// A seed's foot on a chart is stationary.
        SeedFoot,
        /// A piece is wider than the refinement stops at.
        RefineHalving,
    }
}

/// The **candidate generator's** step tolerance, in meters.
///
/// The marcher is deliberately untrusted: it runs in `f64`, and every
/// number it produces is re-derived by the certificate through the
/// run's [`Band`] before anything is claimed. [`SSI_NEWTON_TOL`] and
/// [`SSI_STEP_DEVIATION`] scale this value into the generator's settle
/// target and between-sample deviation budget.
///
/// It is a distinct type, not a bare `f64` beside the `Band`, because
/// the two are the *same quantity* on every door that certifies, and a
/// second `f64` copy of the run tolerance is exactly the shape that
/// lets a caller march at one tolerance and certify at another.
///
/// **The type does not leave this crate**: no public door takes or
/// returns one, and the uncertified trace, the only door that names the
/// generator's tolerance at all, takes a bare `f64`. A tolerance that is
/// not the run band's is mintable only inside `ssi`
/// ([`MarchTol::decoupled`]), and only that one door reaches for it;
/// every certifying door derives its own from the run band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MarchTol {
    /// The tolerance, in metres: a settled state is kept within it.
    meters: f64,
    /// The run's band, on which a state not kept is read.
    band: Band,
}

/// **What ended a settle.** Two settles stop on it:
/// the march's Newton ([`newton_refine`], [`settle_with`]) and the
/// boundary pass's bracketed Newton on a side's root
/// ([`super::section::settle_implicit_root`]), each in its own terms
/// below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettleStop {
    /// It reached its target ([`SSI_NEWTON_TOL`] of the tolerance). For
    /// the march's Newton that is its lowest residual and that state's
    /// place, the length of its next correction in metres; for a
    /// bracketed settle it is the lowest residual alone.
    Target,
    /// A bracketed settle's bracket shrank to adjacent floats. Newton's has
    /// no such end ([`SSI_NEWTON_ITERS`]).
    Stall,
    /// It spent its corrections: [`SSI_NEWTON_ITERS`] of Newton, or the
    /// bracketed settle's fixed count of rounds.
    Cap,
    /// A correction or a residual was not a finite number.
    NotFinite,
    /// The state was handed in and read as it stands, unsettled.
    Given,
}

impl SettleStop {
    /// The stop, in words.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Target => "reached its target",
            Self::Stall => "stalled",
            Self::Cap => "spent its corrections",
            Self::NotFinite => "met a value that is not a number",
            Self::Given => "was not run, the state read as handed in",
        }
    }
}

/// A settle's lowest-residual state ([`newton_refine`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Settle<const N: usize> {
    /// The state.
    pub(crate) state: [f64; N],
    /// Its residual, the largest of the system's, in metres.
    pub(crate) residual: f64,
    /// What ended it.
    pub(crate) stop: SettleStop,
}

/// **A settle that stopped short of the tolerance**
/// (`[tolerance.recourse]` (iv)): read by the residual it stopped at,
/// on the run's band. Within K·ε it is undecided; past it the state
/// certainly lies off one of the surfaces, a sign-certain miss.
#[derive(Clone, Debug)]
pub struct Unsettled {
    /// The lowest residual the settle reached, in metres.
    pub residual: f64,
    /// What ended it.
    pub stop: SettleStop,
    /// The residual read on the run's band (`MarchRead::SettleResidual`),
    /// boxed so an ending that carries it stays small.
    pub verdict: Box<BandVerdict>,
}

impl Unsettled {
    /// Whether the state certainly lies off the locus: a caller that
    /// reads a failed settle as a fact ("outside", "no curve here")
    /// reads only this.
    #[must_use]
    pub fn certain(&self) -> bool {
        matches!(
            *self.verdict,
            BandVerdict::Refused(Refused::Negative { .. })
        )
    }

    /// The refused arm the residual stands on.
    #[must_use]
    pub fn arm(&self) -> RefusedArm<'_> {
        self.verdict.arm()
    }
}

impl core::fmt::Display for Unsettled {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "its settle {} at a residual of {:e} m",
            self.stop.name(),
            self.residual
        )
    }
}

impl MarchTol {
    /// The generator's tolerance derived from the run's band: the run
    /// tolerance ε itself, since a linear [`Band`]'s `zero()` **is** ε,
    /// stored unmodified by `Band::new`.
    ///
    /// A tolerance built any other way cannot cross the certifying
    /// seam (the finishers refuse with [`SsiError::MarchTolMismatch`]),
    /// so the marcher's spacing, the accounting floor and the
    /// certificate's floors are one number by enforcement rather than
    /// by intent.
    pub(crate) fn of(band: Band) -> Self {
        Self {
            meters: band.zero(),
            band,
        }
    }

    /// Whether this is the run band's own tolerance.
    #[must_use]
    pub(crate) fn is_of(self, band: Band) -> bool {
        self.meters == band.zero()
    }

    /// `settle` kept: its residual within the tolerance. Otherwise the
    /// value it stopped at, read on the band.
    ///
    /// # Errors
    ///
    /// The [`Unsettled`] reading of a state not kept.
    pub(crate) fn keep<const N: usize>(self, settle: Settle<N>) -> Result<Settle<N>, Unsettled> {
        let within = if mutant("settle-keeps-in-band") {
            settle.residual <= self.band.escalate()
        } else {
            settle.residual <= self.meters
        };
        if within {
            return Ok(settle);
        }
        Err(self.unsettled(settle.residual, settle.stop))
    }

    /// The residual `residual` a settle stopped at with `stop`, read on
    /// the band as the margin `−residual`, how far the state falls short
    /// of the locus (`MarchRead::SettleResidual`): within ε it is a Zero that
    /// does not pass (a tolerance decoupled below the band's), within K·ε
    /// undecided, past it sign-certain. A residual that is not a number
    /// is undecided, poisoned.
    pub(crate) fn unsettled(self, residual: f64, stop: SettleStop) -> Unsettled {
        let read = if mutant("settle-certain-in-band") && residual > self.band.zero() {
            2.0 * self.band.escalate()
        } else {
            residual
        };
        let Some(verdict) = band_verdict(MarchRead::SettleResidual, Margin::of(-read), self.band)
        else {
            unreachable!(
                "a residual is never below zero, and one that is not a number is undecided, so \
                 its negation never passes positive"
            )
        };
        Unsettled {
            residual,
            stop,
            verdict: Box::new(verdict),
        }
    }

    /// A generator tolerance **deliberately decoupled** from the run
    /// band, for the door that returns no certificate.
    ///
    /// Private to `ssi` on purpose: a `pub` version of this is the
    /// second ε entering under a nicer name, and a maintainer editing a
    /// certifying door is the caller who would reach for it. The only
    /// legitimate use is measuring the marcher against itself: how the
    /// fitted pair's deviation scales as the generator is tightened,
    /// independently of the ambient tolerance the run is banded at.
    ///
    /// A decoupled march is **not** a hole in the certificate. Every
    /// floor and every trilean downstream is stated in the `Band`, so a
    /// generator run at some other tolerance can only produce a *worse
    /// carrier*, which then certifies honestly at the band or refuses
    /// on one of the three limbs. A state it does not keep is read on
    /// `band`.
    ///
    /// # Errors
    ///
    /// [`SsiError::InvalidMarchTol`] when `meters` is not finite and
    /// strictly positive: a typed refusal, never a silent clamp.
    pub(super) fn decoupled(meters: f64, band: Band) -> Result<Self, SsiError> {
        if !(meters.is_finite() && meters > 0.0) {
            return Err(SsiError::InvalidMarchTol { value: meters });
        }
        Ok(Self { meters, band })
    }

    /// The tolerance in meters: the `f64` the untrusted lane consumes.
    #[must_use]
    pub(crate) fn meters(self) -> f64 {
        self.meters
    }
}

/// The most Newton corrections one settle takes (D9: never data-dependent).
///
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`):
/// a settle that spends it hands back the lowest-residual state it had, and
/// that state is kept where it is within ε. One that is not kept ends the
/// branch, takes the step shorter or leaves the seed, by who asked.
///
/// **It is the only end of a settle that does not reach its target.** No
/// reading of the residual on the way tells one that converges from one that
/// does not: beside a touch of unlike curvatures the residual rises between
/// one lowest and the next, and where the surfaces come near and do not meet
/// it does too. The corrections go up with the ratio of the two curvatures (in
/// the state's own units), and from about 60 some settles beside a touch spend
/// the count, their residual long within ε. So do many at the least ε for
/// another reason: the target lies near the rounding of the wall's own point,
/// and a lowest state there need not reach it
/// (`work/oneround/a-graze-at-the-least-epsilon-spends-the-settles-count-on-two-in-five.md`).
// work-bound: construction — the state of least residual is the one handed back
pub const SSI_NEWTON_ITERS: usize = 256;

/// Newton's target, as a fraction of ε: a settle stops once its lowest
/// residual and that state's place ([`settle`]) are two orders inside the
/// tolerance. A structure branch on `f64` (C6's lane), not a predicate.
pub const SSI_NEWTON_TOL: f64 = 1.0e-2;

/// Hoffmann's "keep the higher contributions small" (p. 215) as a named
/// constant: the quadratic and cubic terms of the approximant may each
/// reach this fraction of the **linear** term. Dimensionless, because
/// the heuristic is about the local model staying a good model, not
/// about tolerance.
pub const SSI_STEP_RELATIVE: f64 = 0.1;

/// The share of ε the *between-sample* error of the cubic through the
/// samples, which the fit reads the branch from (`super::fit`), may
/// consume — the second, separately-named step cap.
///
/// Hoffmann's relative heuristic alone is not enough here, and saying
/// why matters: it keeps the *approximant* honest, but our samples are
/// then handed to a fitting stack whose product must be within ε
/// of the locus **between** them (C2.2). The rung holds a step of `h`
/// metres to `h⁴·‖C⁗‖/4! ≤ δ·ε`, with `‖C⁗‖ ≈ κ³` for a curve of
/// slowly-varying curvature: `h ≤ (24·δ·ε/κ³)^¼`. That is the remainder
/// of a cubic Taylor step over one spacing, sixteen times the standard
/// interpolation bound `‖C − fit‖ ≲ h⁴·‖C⁗‖/384`, so the step is half
/// what the interpolation bound alone would allow. It is the rung that
/// binds on a small tight loop. Both caps are applied; the step is the
/// smaller.
///
/// Two caveats keep this a *design target* rather than a bound. Where it
/// is missed the samples are halved to it before the fit
/// (`super::refine`'s `sampled_between`), and the certificate — never this
/// constant — is what refuses. First, `‖C⁗‖ ≈ κ³` holds for slowly-varying
/// curvature and understates a curve whose curvature swings. Second,
/// limb 2's control-hull enclosure is conservative over the true
/// deviation by a factor measured at roughly 4–20× on the M5 fixtures.
/// The value is therefore set well below ε rather than at it.
pub const SSI_STEP_DEVIATION: f64 = 0.02;

/// Hoffmann's relative rungs (module docs, step 5) on an approximant
/// whose linear term moves `speed` per unit of `h`, and whose second
/// and third derivatives have norms `second` and `third`: the longest
/// `h` keeping `h²·second/2` and `h³·third/6` within
/// [`SSI_STEP_RELATIVE`] of `h·speed`. Each is unbounded at an exact
/// zero, and the cubic where `cubic` is false; a poisoned norm carries
/// through to the step guard.
fn relative_rungs(speed: f64, second: f64, third: f64, cubic: bool) -> [f64; 2] {
    let quad = if second != 0.0 {
        2.0 * SSI_STEP_RELATIVE * speed / second
    } else {
        f64::INFINITY
    };
    let cub = if third != 0.0 && cubic {
        (6.0 * SSI_STEP_RELATIVE * speed / third).sqrt()
    } else {
        f64::INFINITY
    };
    [quad, cub]
}

/// The idealized stepper's fixed step, as a fraction of the caller's
/// named extent, clipped by the domain's diagonal where that is
/// shorter. Tiny by construction: the tangent-line step's own
/// truncation is `O(h²κ)`, so at a thousandth of the feature extent it
/// is far below ε on anything with sane curvature, and Newton removes
/// what remains.
pub const SSI_IDEALIZED_STEP: f64 = 1.0e-3;

/// Which stepper — the realized third-order approximant or the
/// idealized tangent-line spec (module docs, PERF-PLAN §4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepperMode {
    /// The Hoffmann third-order Frenet approximant with adaptive step.
    Realized,
    /// Tangent-line steps of fixed tiny length — the differential spec.
    Idealized,
}

impl StepperMode {
    /// The mode's display name (for typed refusals).
    pub fn name(self) -> &'static str {
        match self {
            Self::Realized => "realized (third-order Frenet approximant)",
            Self::Idealized => "idealized (tangent-line, fixed tiny step)",
        }
    }
}

/// What is wrong with a step the stepper minted
/// ([`SsiError::StepUnusable`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepFault {
    /// The march speed is not positive and finite, so it converts no
    /// step into metres.
    SpeedUnusable,
    /// The step is not finite in some coordinate of the state.
    NotFinite,
    /// The step is below the resolution of the state's coordinates:
    /// adding it leaves the state unchanged.
    DoesNotMove,
}

/// Which cap held a step short when the curvature did not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepCap {
    /// The domain box's diagonal, in state units: the longest step any
    /// march takes.
    Diagonal,
    /// The idealized stepper's fixed step, [`SSI_IDEALIZED_STEP`] of the
    /// caller's feature extent.
    Idealized,
}

impl StepCap {
    /// Every cap, in the fixed order [`StepBound`] breaks a tie in (D9).
    const ALL: [Self; 2] = [Self::Diagonal, Self::Idealized];

    fn index(self) -> usize {
        match self {
            Self::Diagonal => 0,
            Self::Idealized => 1,
        }
    }
}

/// Which rungs held a march's steps short ([`SsiError::StepBudget`]):
/// the curvature, a cap, or both. A rung holding fewer than
/// [`STEP_BOUND_MINORITY`] of the steps is not named, and the cap named
/// is the one that held the most of the capped steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepBound {
    /// The curvature rungs. The fit's between-sample rung shrinks with
    /// ε, so loosening the tolerance lengthens it exactly. The relative
    /// heuristic's two rungs do not read ε at all; they bind only where
    /// the radius of curvature is within a few hundred tolerances or
    /// the torsion is extreme, and there the tolerance is an
    /// approximate lever. No extent lengthens any of them.
    Curvature,
    /// A cap.
    Cap(StepCap),
    /// The curvature and a cap, each holding at least
    /// [`STEP_BOUND_MINORITY`] of the steps.
    Both(StepCap),
}

/// The share of a march's steps a rung must hold to be named in
/// [`StepBound`]: a quarter.
pub const STEP_BOUND_MINORITY: (usize, usize) = (1, 4);

impl StepBound {
    /// The rungs that held `steps` steps name: `curvature` by the
    /// curvature, `caps[k]` by [`StepCap::ALL`]`[k]`.
    fn of(curvature: usize, caps: [usize; 2], steps: usize) -> Self {
        let (num, den) = STEP_BOUND_MINORITY;
        let named = |n: usize| n * den >= steps * num;
        let mut cap = StepCap::ALL[0];
        for k in StepCap::ALL {
            if caps[k.index()] > caps[cap.index()] {
                cap = k;
            }
        }
        match (named(curvature), named(steps - curvature)) {
            (true, true) => Self::Both(cap),
            (true, false) => Self::Curvature,
            (false, _) => Self::Cap(cap),
        }
    }
}

/// How a certified branch ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BranchEnd {
    /// The trace returned to its seed on a matching tangent — a loop.
    Closed,
    /// Rim ends, on a chart lane: the branch runs between two crossings
    /// of the locus with a knot rectangle's sides, both certified by the
    /// boundary pass before any march.
    Rim {
        /// The crossing it starts at.
        from: BoundaryPoint,
        /// The crossing it ends at.
        to: BoundaryPoint,
    },
    /// Cut ends, on the ℝ³ lane: the trace crossed the sphere of the
    /// operation's region at both ends.
    Cut,
    /// Ends of which at least one is a node, on the 1×2 lane or the ℝ³
    /// lane: the branch runs from `from` to `to`, each a crossing of the
    /// wall's sides, a cut at the operation's region, or a node,
    /// entered at its box (C5's node end).
    Node {
        /// The tip it starts at.
        from: BranchTip,
        /// The tip it ends at.
        to: BranchTip,
    },
}

/// **One tip of a branch with a node end** ([`BranchEnd::Node`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BranchTip {
    /// A crossing of the wall's sides the boundary pass certified.
    Rim(BoundaryPoint),
    /// A node, by its index among the nodes the reading was handed: the
    /// march ended on entering its box.
    Node(usize),
    /// A cut at the sphere of the operation's region.
    Cut,
}

pub use super::boundary::BoundaryPoint;

/// One traced branch: the state polyline plus how its march ended.
#[derive(Clone, Debug)]
pub struct Trace<const N: usize, E> {
    /// The states, in march order, seed first.
    pub states: Vec<[f64; N]>,
    /// How the march ended, in its lane's terms.
    pub end: E,
    /// Steps consumed.
    pub steps: usize,
    /// The longest step the march minted, in metres.
    pub longest_step: f64,
    /// Which rungs held the steps short.
    pub(crate) held: Held,
}

/// How many of a march's steps each rung held short: the curvature, and
/// each cap by [`StepCap::ALL`]'s order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Held {
    /// Steps the curvature held.
    pub(crate) curvature: usize,
    /// Steps each cap held.
    pub(crate) caps: [usize; 2],
}

impl Held {
    /// One more step, held by `bound`.
    fn count(&mut self, bound: StepBound) {
        match bound {
            StepBound::Curvature => self.curvature += 1,
            StepBound::Cap(cap) | StepBound::Both(cap) => self.caps[cap.index()] += 1,
        }
    }

    /// The steps kept, every one held by some rung.
    fn steps(self) -> usize {
        self.curvature + self.caps.iter().sum::<usize>()
    }

    /// Both marches' tallies.
    fn plus(self, other: Self) -> Self {
        Self {
            curvature: self.curvature + other.curvature,
            caps: core::array::from_fn(|k| self.caps[k] + other.caps[k]),
        }
    }
}

/// How a march ends an open branch: one implementation per lane, so a
/// lane reaches only its own ending (module docs).
pub(crate) trait Exit<const M: usize, const N: usize, S: LocalSystem<M, N>> {
    /// The lane's end of a march.
    type End: Copy;
    /// The end of a trace that closed on its seed.
    const CLOSED: Self::End;
    /// Whether the refined seed may be marched. `Err` refuses it.
    ///
    /// # Errors
    ///
    /// The lane's refusal of a seed outside its domain.
    fn seed(
        &self,
        sys: &S,
        x: &[f64; N],
        ctx: &MarchContext<N>,
        mode: StepperMode,
        band: Band,
    ) -> Result<(), SsiError>;
    /// The end of a march whose step from `inside` to `next` (refined)
    /// leaves the domain, or `None` to march on. May push the branch's
    /// last state.
    ///
    /// # Errors
    ///
    /// The lane's escalation of an undecided end.
    fn after_step(
        &self,
        sys: &S,
        states: &mut Vec<[f64; N]>,
        inside: [f64; N],
        next: [f64; N],
        ctx: &MarchContext<N>,
        band: Band,
    ) -> Result<Option<Self::End>, SsiError>;
    /// Whether a state lies in the lane's domain: the wall's rectangle, the
    /// region's ball, or a whole section's own ball, which holds them all.
    fn holds(&self, x: &[f64; N], ctx: &MarchContext<N>) -> bool;
    /// Whether the residual test reads the locus at a state: inside the
    /// wall's rectangle, past which its chart is no surface, and anywhere
    /// in space, where the surfaces run on past the region's sphere.
    fn reads_at(&self, x: &[f64; N], ctx: &MarchContext<N>) -> bool {
        self.holds(x, ctx)
    }
    /// Whether the chord from `a` to `b` passes through a part of the
    /// domain's complement that `b` lies past, a node's box: such a step
    /// is not kept, and halves until it stops short of it or ends in it.
    fn passes(&self, _a: &[f64; N], _b: &[f64; N]) -> bool {
        false
    }
    /// The end of a march whose step from `inside` is predicted to enter a
    /// node's box on its way to `predicted`, or `None` where it meets none.
    /// It is asked before the step is settled: the locus's gradient vanishes
    /// at a node, so a settle beside one is moved any way by its rounding,
    /// and may land on another branch through the node with a chord that
    /// misses the box. May push the branch's last states, as
    /// [`Self::after_step`] does.
    ///
    /// # Errors
    ///
    /// The lane's refusal to settle that end.
    fn enters(
        &self,
        _sys: &S,
        _states: &mut Vec<[f64; N]>,
        _inside: [f64; N],
        _predicted: [f64; N],
        _ctx: &MarchContext<N>,
        _band: Band,
    ) -> Result<Option<Self::End>, SsiError> {
        Ok(None)
    }
    /// The end of a march whose predicted step to `predicted` would not
    /// settle back onto the locus, or `None` when that is the march
    /// losing its branch. May push the branch's last states, as
    /// [`Self::after_step`] does.
    ///
    /// # Errors
    ///
    /// The lane's refusal to settle that end.
    fn unsettled(
        &self,
        sys: &S,
        states: &mut Vec<[f64; N]>,
        inside: [f64; N],
        predicted: [f64; N],
        ctx: &MarchContext<N>,
    ) -> Result<Option<Self::End>, SsiError>;
}

/// A chart lane's exit: the knot rectangles of the state's chart
/// coordinates from `first` on, left by a structure test (module docs).
/// The NURBS × NURBS lane bounds all four ([`RectExit::PAIR`]), the 1×2
/// lane the wall's two that are its whole state ([`RectExit::chart_with`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct RectExit<'a> {
    /// The first bounded coordinate.
    pub(crate) first: usize,
    /// The node boxes, over the bounded coordinates `first` and
    /// `first + 1`: a march ends on entering one ([`RectEnd::Node`]),
    /// and no state inside one is in the domain.
    pub(crate) nodes: &'a [UvRect],
}

/// How a march bounded by knot rectangles ended.
#[derive(Clone, Copy, Debug)]
pub(crate) enum RectEnd<const N: usize> {
    /// It returned to its seed.
    Closed,
    /// Its step from `inside` to `outside` left a rectangle.
    Left {
        /// The last state inside.
        inside: [f64; N],
        /// The state the step reached, refined onto the locus where it
        /// settled, outside the rectangle.
        outside: [f64; N],
    },
    /// Its step from `inside` toward `outside` entered the box of node
    /// `node`.
    Node {
        /// The node's index among the exit's boxes.
        node: usize,
        /// The last state outside every node box.
        inside: [f64; N],
        /// The state the step reached, in the box or past it.
        outside: [f64; N],
    },
}

impl RectExit<'static> {
    /// The NURBS × NURBS lane's: both rectangles.
    pub(crate) const PAIR: Self = Self {
        first: 0,
        nodes: &[],
    };
}

/// The parameter at which the chord from `a` to `b` enters the box
/// whose closed bounds along each named coordinate `bounds` gives, if it
/// meets it: Liang–Barsky, the chord's parameter interval inside the box.
fn chord_entry<const N: usize>(
    a: &[f64; N],
    b: &[f64; N],
    bounds: impl IntoIterator<Item = (usize, (f64, f64))>,
) -> Option<f64> {
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for (k, (b0, b1)) in bounds {
        let d = b[k] - a[k];
        if d == 0.0 {
            if a[k] < b0 || a[k] > b1 {
                return None;
            }
            continue;
        }
        let (t0, t1) = ((b0 - a[k]) / d, (b1 - a[k]) / d);
        lo = lo.max(t0.min(t1));
        hi = hi.min(t0.max(t1));
    }
    (lo <= hi).then_some(lo)
}

/// The chord from `a` to `b`'s point at the parameter `t`.
fn chord_at<const N: usize>(a: &[f64; N], b: &[f64; N], t: f64) -> [f64; N] {
    core::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

impl<'a> RectExit<'a> {
    /// The 1×2 residual × chart lane's exit: the wall's rectangle, the
    /// state's only two coordinates, and the node boxes `nodes`.
    pub(crate) const fn chart_with(nodes: &'a [UvRect]) -> Self {
        Self { first: 0, nodes }
    }

    /// The node whose box holds the state's bounded coordinates
    /// `first` and `first + 1` (closed), if any.
    pub(crate) fn node_at<const N: usize>(self, x: &[f64; N]) -> Option<usize> {
        if self.first + 1 >= N {
            return None;
        }
        let at = (x[self.first], x[self.first + 1]);
        self.nodes.iter().position(|r| r.holds(at))
    }

    /// The first node whose box the chord from `a` to `b` meets, over the
    /// bounded coordinates `first` and `first + 1` (closed), if any: a
    /// step that passes through a node's box enters it, whether or not
    /// either end lies in it.
    pub(crate) fn node_on<const N: usize>(self, a: &[f64; N], b: &[f64; N]) -> Option<usize> {
        self.entry(a, b).map(|(node, _)| node)
    }

    /// The first node whose box the chord from `a` to `b` meets, and the
    /// chord's point where it enters that box ([`Self::node_on`]).
    pub(crate) fn entry<const N: usize>(
        self,
        a: &[f64; N],
        b: &[f64; N],
    ) -> Option<(usize, [f64; N])> {
        if self.first + 1 >= N {
            return None;
        }
        let (i, j) = (self.first, self.first + 1);
        self.nodes.iter().enumerate().find_map(|(n, r)| {
            chord_entry(a, b, [(i, r.u), (j, r.v)]).map(|t| (n, chord_at(a, b, t)))
        })
    }

    /// Whether a state's bounded coordinates lie in their rectangles
    /// and in no node box.
    pub(crate) fn holds_domain<const N: usize>(self, x: &[f64; N], ctx: &MarchContext<N>) -> bool {
        self.inside(x, ctx) && self.node_at(x).is_none()
    }

    /// Whether a state's bounded coordinates lie in their rectangles
    /// (a structure test on the raw coordinates, C6's lane). An exit
    /// that bounds no coordinate of the state is a lane wired to the
    /// wrong system.
    pub(crate) fn inside<const N: usize>(self, x: &[f64; N], ctx: &MarchContext<N>) -> bool {
        debug_assert!(
            self.first < N,
            "a rectangle exit from coordinate {} bounds nothing of an {N}-coordinate state",
            self.first
        );
        (self.first..N).all(|i| x[i] >= ctx.domain[i][0] && x[i] <= ctx.domain[i][1])
    }
}

impl<const M: usize, const N: usize, S: SectionSystem<M, N>> Exit<M, N, S> for RectExit<'_> {
    type End = RectEnd<N>;
    const CLOSED: RectEnd<N> = RectEnd::Closed;

    /// A seed is marched from inside the rectangles only. One that
    /// settles outside is no state to march from, and the branch it
    /// lies on reaches the domain's boundary, where the boundary pass
    /// has already traced it from its crossings.
    fn seed(
        &self,
        sys: &S,
        x: &[f64; N],
        ctx: &MarchContext<N>,
        mode: StepperMode,
        _band: Band,
    ) -> Result<(), SsiError> {
        if self.holds_domain(x, ctx) {
            Ok(())
        } else {
            Err(SsiError::SeedOffDomain {
                mode: mode.name(),
                margin: domain_margin(x, ctx, sys, x),
            })
        }
    }

    fn after_step(
        &self,
        _sys: &S,
        _states: &mut Vec<[f64; N]>,
        inside: [f64; N],
        next: [f64; N],
        ctx: &MarchContext<N>,
        _band: Band,
    ) -> Result<Option<RectEnd<N>>, SsiError> {
        // A step whose chord passes through a node's box enters it,
        // before any side it reaches past the box.
        if let Some(node) = self.node_on(&inside, &next) {
            return Ok(Some(RectEnd::Node {
                node,
                inside,
                outside: next,
            }));
        }
        Ok((!self.inside(&next, ctx)).then_some(RectEnd::Left {
            inside,
            outside: next,
        }))
    }

    fn holds(&self, x: &[f64; N], ctx: &MarchContext<N>) -> bool {
        self.holds_domain(x, ctx)
    }

    /// An accuracy guard, and nothing depends on it: without it the same
    /// step's chord still meets the box in `after_step`, the march ends
    /// there, and [`super::ends::Ends`] settles the chord's entry point.
    /// With it the march halves to the box, so the entry is read off a
    /// short chord rather than a long one.
    fn passes(&self, a: &[f64; N], b: &[f64; N]) -> bool {
        self.node_on(a, b).is_some() && self.node_at(b).is_none()
    }

    fn enters(
        &self,
        _sys: &S,
        _states: &mut Vec<[f64; N]>,
        inside: [f64; N],
        predicted: [f64; N],
        _ctx: &MarchContext<N>,
        _band: Band,
    ) -> Result<Option<RectEnd<N>>, SsiError> {
        Ok(self.node_on(&inside, &predicted).map(|node| RectEnd::Node {
            node,
            inside,
            outside: predicted,
        }))
    }

    fn unsettled(
        &self,
        _sys: &S,
        _states: &mut Vec<[f64; N]>,
        inside: [f64; N],
        predicted: [f64; N],
        ctx: &MarchContext<N>,
    ) -> Result<Option<RectEnd<N>>, SsiError> {
        Ok((!self.inside(&predicted, ctx)).then_some(RectEnd::Left {
            inside,
            outside: predicted,
        }))
    }
}

/// How an ℝ³ march ended. `C` is what a cut end holds, and so whether
/// the exit can write one: nothing where the operation's region cuts the
/// section ([`BallExit`]), [`Infallible`] where the ball holds it whole
/// ([`HeldExit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpaceEnd<C> {
    /// It returned to its seed.
    Closed,
    /// It crossed the region's sphere.
    Cut(C),
    /// It entered the cube of the node of this index among its exit's
    /// ([`NodeExit`]), and was carried on to the node.
    Node(usize),
}

impl<C> SpaceEnd<C> {
    /// The tip this end of a march is, or `None` where it closed.
    fn tip(self) -> Option<BranchTip> {
        match self {
            Self::Closed => None,
            Self::Cut(_) => Some(BranchTip::Cut),
            Self::Node(k) => Some(BranchTip::Node(k)),
        }
    }
}

/// **The ℝ³ lane's exit where the pair's own ball holds its section**:
/// none. A state settled onto both surfaces lies on the bounded one, and
/// so in its ball, so no step leaves and no branch has a cut end.
pub(crate) struct HeldExit;

impl<S: LocalSystem<2, 3>> Exit<2, 3, S> for HeldExit {
    type End = SpaceEnd<Infallible>;
    const CLOSED: Self::End = SpaceEnd::Closed;

    fn seed(
        &self,
        _sys: &S,
        _x: &[f64; 3],
        _ctx: &MarchContext<3>,
        _mode: StepperMode,
        _band: Band,
    ) -> Result<(), SsiError> {
        Ok(())
    }

    fn after_step(
        &self,
        _sys: &S,
        _states: &mut Vec<[f64; 3]>,
        _inside: [f64; 3],
        _next: [f64; 3],
        _ctx: &MarchContext<3>,
        _band: Band,
    ) -> Result<Option<Self::End>, SsiError> {
        Ok(None)
    }

    fn holds(&self, _x: &[f64; 3], _ctx: &MarchContext<3>) -> bool {
        true
    }

    fn unsettled(
        &self,
        _sys: &S,
        _states: &mut Vec<[f64; 3]>,
        _inside: [f64; 3],
        _predicted: [f64; 3],
        _ctx: &MarchContext<3>,
    ) -> Result<Option<Self::End>, SsiError> {
        Ok(None)
    }
}

/// **The ℝ³ lane's exit at the ball of the operation's region**, which
/// cuts the section. The march leaves by a structure test on the settled
/// state, never a decision: where a step lands is the stepper's choice,
/// so the band has nothing there to escalate, and the branch's end is the
/// crossing [`push_boundary`] finds on the step that leaves.
pub(crate) struct BallExit(pub(crate) crate::SectionDomain<f64>);

impl BallExit {
    /// How far inside the ball `x` stands, in metres.
    fn margin(&self, x: &[f64; 3]) -> f64 {
        self.0.radius() - (Point3::from_array(*x) - self.0.center()).norm()
    }

    fn inside(&self, x: &[f64; 3]) -> bool {
        self.margin(x) >= 0.0
    }
}

impl<S: LocalSystem<2, 3>> Exit<2, 3, S> for BallExit {
    type End = SpaceEnd<()>;
    const CLOSED: Self::End = SpaceEnd::Closed;

    fn seed(
        &self,
        _sys: &S,
        x: &[f64; 3],
        _ctx: &MarchContext<3>,
        mode: StepperMode,
        _band: Band,
    ) -> Result<(), SsiError> {
        if self.inside(x) {
            Ok(())
        } else {
            Err(SsiError::SeedOffDomain {
                mode: mode.name(),
                margin: self.margin(x),
            })
        }
    }

    fn after_step(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 3]>,
        inside: [f64; 3],
        next: [f64; 3],
        ctx: &MarchContext<3>,
        _band: Band,
    ) -> Result<Option<Self::End>, SsiError> {
        if self.inside(&next) {
            return Ok(None);
        }
        push_boundary(sys, states, inside, next, ctx, |x| self.inside(x))?;
        Ok(Some(SpaceEnd::Cut(())))
    }

    fn holds(&self, x: &[f64; 3], _ctx: &MarchContext<3>) -> bool {
        self.inside(x)
    }

    /// A step is as long as the locus lets it be, wherever the sphere
    /// falls along it: one held to the part inside would shrink into the
    /// band where a state lands just short of the sphere.
    fn reads_at(&self, _x: &[f64; 3], _ctx: &MarchContext<3>) -> bool {
        true
    }

    fn unsettled(
        &self,
        _sys: &S,
        _states: &mut Vec<[f64; 3]>,
        _inside: [f64; 3],
        _predicted: [f64; 3],
        _ctx: &MarchContext<3>,
    ) -> Result<Option<Self::End>, SsiError> {
        Ok(None)
    }
}

/// **The ℝ³ lane's exit at a window along an axis**
/// (`pair_section::ruling::Window`), with the ball of the operation's
/// region where that cuts the section too: a cone pair read over a cover,
/// whose sweep the cover's window along the ruled cone's axis cuts with the
/// ball ([`BallExit`]'s), or with none where a sphere partner's own ball
/// holds every meeting ([`HeldExit`]'s). The march leaves whichever it
/// reaches first, by [`BallExit`]'s structure test on the settled state,
/// never a decision, and the branch's end is the crossing
/// [`push_boundary`] finds on the step that leaves.
pub(crate) struct WindowExit {
    /// The ball that cuts the section with the window, where one does.
    pub(crate) ball: Option<crate::SectionDomain<f64>>,
    /// The window.
    pub(crate) window: Window<f64>,
}

impl WindowExit {
    /// How far inside the window, and the ball where there is one, `x`
    /// stands, in metres: the lesser of the two.
    fn margin(&self, x: &[f64; 3]) -> f64 {
        let p = Point3::from_array(*x);
        let window = -self.window.past_point(p);
        self.ball
            .map_or(window, |b| window.min(b.radius() - (p - b.center()).norm()))
    }

    fn inside(&self, x: &[f64; 3]) -> bool {
        self.margin(x) >= 0.0
    }
}

impl<S: LocalSystem<2, 3>> Exit<2, 3, S> for WindowExit {
    type End = SpaceEnd<()>;
    const CLOSED: Self::End = SpaceEnd::Closed;

    fn seed(
        &self,
        _sys: &S,
        x: &[f64; 3],
        _ctx: &MarchContext<3>,
        mode: StepperMode,
        _band: Band,
    ) -> Result<(), SsiError> {
        if self.inside(x) {
            Ok(())
        } else {
            Err(SsiError::SeedOffDomain {
                mode: mode.name(),
                margin: self.margin(x),
            })
        }
    }

    fn after_step(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 3]>,
        inside: [f64; 3],
        next: [f64; 3],
        ctx: &MarchContext<3>,
        _band: Band,
    ) -> Result<Option<Self::End>, SsiError> {
        if self.inside(&next) {
            return Ok(None);
        }
        push_boundary(sys, states, inside, next, ctx, |x| self.inside(x))?;
        Ok(Some(SpaceEnd::Cut(())))
    }

    fn holds(&self, x: &[f64; 3], _ctx: &MarchContext<3>) -> bool {
        self.inside(x)
    }

    /// As [`BallExit`]'s: the surfaces run on past the window's ends and
    /// the ball's sphere, so a step is as long as the locus lets it be.
    fn reads_at(&self, _x: &[f64; 3], _ctx: &MarchContext<3>) -> bool {
        true
    }

    fn unsettled(
        &self,
        _sys: &S,
        _states: &mut Vec<[f64; 3]>,
        _inside: [f64; 3],
        _predicted: [f64; 3],
        _ctx: &MarchContext<3>,
    ) -> Result<Option<Self::End>, SsiError> {
        Ok(None)
    }
}

/// How many `√(ε·extent)` a node's cube reaches from the node,
/// half-width (D9; [`node_cube_half`]): a step's chord stands off its
/// arc by about `√(ε/κ)` where the fit's rung binds it, so the arc
/// passing through the node passes through a cube this many times
/// wider, and the march does not step over the node onto the arc's far
/// side.
pub const NODE_CUBE_REACH: f64 = 16.0;

/// **The half-width of a node's cube at the scale `scale`** in metres,
/// over a domain `extent` across (C2's node end, D9):
/// [`NODE_CUBE_REACH`]` · √(scale·extent)`. The march ends at the cube of
/// its own tolerance ([`NodeExit`]); the certificate's widest cube is the
/// one at the band's escalation (`super::certify`'s `cube_ends`), which
/// holds the march's, and in which no seed of the march settles
/// ([`NodeCube::guard`]). The certificate halves it while the node's claim
/// fails, so the cube it claims may be narrower than the march's: the
/// states the march settled toward the node outside it lie on the
/// carrier, in the chain's boxes beside the cube.
pub(crate) fn node_cube_half(scale: f64, extent: f64) -> f64 {
    NODE_CUBE_REACH * (scale * extent).sqrt()
}

/// How many times the march's tolerance, in metres, a sample's distance
/// from the node stays above for [`NodeExit`] to settle the next one
/// nearer (D9): the chart lane's [`NODE_SETTLE_FLOOR`] is the section's
/// reach across a sample, `|∇φ|` times that distance, and this the
/// distance itself, at the same count. It is the current means, not a
/// principle: the carrier is graded down to the last sample
/// (`Fitted::graded`), so the arc's last span ends this near the node, and
/// a span that short is the one the cube absorbs.
///
/// [`NODE_SETTLE_FLOOR`]: super::ends::NODE_SETTLE_FLOOR
pub(crate) const NODE_SETTLE_FLOOR_R3: f64 = 64.0;

/// How many of its own lengths a step leaves to a node that the section does
/// not list, at the least (D9), outside the node's cube and in it: what
/// [`NodeCube::outruns`] says such a step is graded for. It is the current
/// means, not a principle: at two, one pose refuses beside the apex or not as
/// it is turned.
const CUT_GRADE: f64 = 4.0;

/// The most samples settled in the cube of a node that the section does not
/// list (D9): [`CUT_GRADE`]'s lie closer than the halvings that
/// [`super::ends::NODE_SETTLES`] counts, and as many more reach as near.
// work-bound: construction — the carrier is fitted to the samples reached
const CUT_SETTLES: usize = 4 * super::ends::NODE_SETTLES;

/// **A node of the section an ℝ³ march ends at** (C2's node end): its
/// point, the half-width of the cube about it, along each axis, in
/// metres, and the half-width of the cube about it no seed may settle
/// in. The march ends on entering the cube ([`NodeExit`]), at the node or,
/// where the section does not list it, at the region's sphere short of it;
/// no state inside the cube is in the domain.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NodeCube {
    /// The node.
    pub(crate) point: Point3<f64>,
    /// The cube's half-width.
    pub(crate) half: f64,
    /// The half-width of the widest cube the certificate may claim for
    /// the node ([`node_cube_half`] at the band's escalation), padded by
    /// the escalation a carried tube's box is read at, and never narrower
    /// than `half`: every arc ending at the node carries the cube it
    /// claims as its end box, so a witness there would lie on each of
    /// them, and a seed settled in it is refused ([`NodeExit::seed`]).
    pub(crate) guard: f64,
    /// Whether the section lists the node. One that its region is decided
    /// clear of ends no branch: each that runs toward it meets the region's
    /// sphere first.
    pub(crate) listed: bool,
}

impl NodeCube {
    /// The cube of half-width `half` about `point`, its seeds guarded at
    /// the band's widest cube over a domain `extent` across.
    pub(crate) fn at(point: Point3<f64>, half: f64, band: Band, extent: f64) -> Self {
        let widest = node_cube_half(band.escalate(), extent) + band.escalate();
        Self {
            point,
            half,
            guard: widest.max(half),
            listed: true,
        }
    }

    /// The cube of half-width `half` about `point`, its seeds guarded at
    /// the cube itself: a cone's apex, whose certificate's widest cube the
    /// march does not yet guard, `listed` where the section lists it.
    pub(crate) fn bare(point: Point3<f64>, half: f64, listed: bool) -> Self {
        Self {
            point,
            half,
            guard: half,
            listed,
        }
    }

    /// Whether `x` lies in the cube (closed).
    fn holds(&self, x: &[f64; 3]) -> bool {
        Self::reach(self.point, x) <= self.half
    }

    /// The max-norm distance from `p` to `x`.
    fn reach(p: Point3<f64>, x: &[f64; 3]) -> f64 {
        let p = p.to_array();
        (0..3).map(|i| (x[i] - p[i]).abs()).fold(0.0, f64::max)
    }

    /// Whether the step from `a` to `b` leaves less than [`CUT_GRADE`] of its
    /// lengths to the node. The certificate encloses a surface's normal over
    /// boxes as long as the spans fitted to the steps, and about an apex it
    /// encloses none over a box that reaches it. A branch that ends at a node has its spans
    /// graded toward it (`super::ends::node_grades`); one cut beside a node
    /// has only its steps to be graded by.
    fn outruns(&self, a: &[f64; 3], b: &[f64; 3]) -> bool {
        let b = Point3::from_array(*b);
        CUT_GRADE * (b - Point3::from_array(*a)).norm() > (b - self.point).norm()
    }

    /// How far inside the seed's guard `x` stands, along the axis that
    /// comes nearest a face, in metres: negative outside.
    fn depth(&self, x: &[f64; 3]) -> f64 {
        self.guard - Self::reach(self.point, x)
    }

    /// The share of the chord from `a` to `b` at which it enters the cube
    /// (closed), if it meets it ([`chord_entry`], as [`RectExit::entry`]).
    fn entry(&self, a: &[f64; 3], b: &[f64; 3]) -> Option<f64> {
        let p = self.point.to_array();
        let bounds = (0..3).map(|k| (k, (p[k] - self.half, p[k] + self.half)));
        chord_entry(a, b, bounds)
    }
}

/// **The ℝ³ lane's exit at the nodes of its section** (C2's node end):
/// `inner`'s domain less each node's cube, a march ending on entering
/// one ([`SpaceEnd::Node`]). Its last states are the entry, settled onto
/// the section, then samples settled toward the node, each about half
/// the last one's distance from it ([`CUT_GRADE`]'s share of it where the
/// section does not list the node), until that distance falls to
/// [`NODE_SETTLE_FLOOR_R3`] times the
/// march's tolerance, then the node itself: the arc is carried on to it.
///
/// **A branch ends at the first thing that it meets**, the sphere of
/// `inner`'s region or a cube. A chord that enters a cube past the sphere is
/// cut there. So is an arc whose sphere passes between the cube's face and a
/// node that the section does not list ([`NodeCube::listed`]), at the first
/// of the samples that lies past it ([`Self::meets`]).
pub(crate) struct NodeExit<'a, E> {
    /// The exit past the nodes.
    pub(crate) inner: &'a E,
    /// The nodes, by the index their ends name.
    pub(crate) nodes: &'a [NodeCube],
}

impl<E> NodeExit<'_, E> {
    /// The node whose cube the chord from `a` to `b` meets first along it,
    /// and where it enters it.
    fn entry(&self, a: &[f64; 3], b: &[f64; 3]) -> Option<(usize, [f64; 3])> {
        self.nodes
            .iter()
            .enumerate()
            .filter_map(|(k, n)| n.entry(a, b).map(|t| (k, t)))
            .min_by(|(_, s), (_, t)| s.total_cmp(t))
            .map(|(k, t)| (k, chord_at(a, b, t)))
    }

    fn in_node(&self, x: &[f64; 3]) -> bool {
        self.nodes.iter().any(|n| n.holds(x))
    }

    /// The march's last states into the cube of `node`, entered at `at`
    /// ([`NodeExit`]): a copy of the chart lane's `super::ends::Ends::enter`,
    /// kept apart because that one settles toward a node read off the
    /// chart's state and stops on `|∇φ|·d`, this one toward the node's
    /// point in space (the apex, or a crossing tangency's zero) and on
    /// the distance itself ([`NODE_SETTLE_FLOOR_R3`]).
    ///
    /// Short of a node that the section does not list, a sample past
    /// `inner`'s domain is where the branch left it, and ends it as a step
    /// would.
    fn enter<S, C>(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 3]>,
        k: usize,
        (inside, at): ([f64; 3], [f64; 3]),
        (ctx, band): (&MarchContext<3>, Band),
    ) -> Result<SpaceEnd<C>, SsiError>
    where
        S: LocalSystem<2, 3>,
        C: Copy,
        E: Exit<2, 3, S, End = SpaceEnd<C>>,
    {
        let node = self.nodes[k];
        let x = newton_refine(sys, at, ctx.tol)
            .map_err(|unsettled| SsiError::StepRefinementFailed {
                mode: StepperMode::Realized.name(),
                step_meters: distance_meters(sys, &inside, &at),
                unsettled,
            })?
            .state;
        if let Some(cut) = self.inner.after_step(sys, states, inside, x, ctx, band)? {
            return Ok(cut);
        }
        super::ends::close_at(sys, states, x);
        let centre = node.point.to_array();
        let floor = NODE_SETTLE_FLOOR_R3 * ctx.tol.meters();
        // The share of the way left that each sample leaves.
        let (left, most) = if node.listed {
            (0.5, super::ends::NODE_SETTLES)
        } else {
            (CUT_GRADE / (1.0 + CUT_GRADE), CUT_SETTLES)
        };
        let mut prev = x;
        for _ in 0..most {
            let d = distance_meters(sys, &prev, &centre);
            if d.partial_cmp(&floor) != Some(core::cmp::Ordering::Greater) {
                break;
            }
            let aim: [f64; 3] = core::array::from_fn(|k| centre[k] + left * (prev[k] - centre[k]));
            let Ok(Settle { state: y, .. }) = newton_refine(sys, aim, ctx.tol) else {
                break;
            };
            // A sample Newton carries half its way off its aim, to the node
            // or back out, is no settle of this arc's: the settling stops.
            let dy = distance_meters(sys, &y, &centre);
            let near = (dy - left * d).abs() < 0.5 * (1.0 - left) * d;
            if !near {
                break;
            }
            // question-mark: not-a-search — each sample's read is the next one's premise.
            if !node.listed
                && let Some(cut) = self.inner.after_step(sys, states, prev, y, ctx, band)?
            {
                return Ok(cut);
            }
            states.push(y);
            prev = y;
        }
        if !node.listed
            && let Some(cut) = self
                .inner
                .after_step(sys, states, prev, centre, ctx, band)?
        {
            return Ok(cut);
        }
        states.push(centre);
        Ok(SpaceEnd::Node(k))
    }

    /// Where the step from `inside` to `to` ends the branch, if its chord
    /// meets a cube: at the sphere of `inner`'s region where the chord crosses
    /// that first, and else in the cube ([`Self::enter`]). The chord is cut at
    /// the cube's face before it is read, so the part past the cube, which can
    /// lie on another arc through the node, enters nothing.
    fn meets<S, C>(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 3]>,
        (inside, to): ([f64; 3], [f64; 3]),
        ctx: &MarchContext<3>,
        band: Band,
    ) -> Result<Option<SpaceEnd<C>>, SsiError>
    where
        S: LocalSystem<2, 3>,
        C: Copy,
        E: Exit<2, 3, S, End = SpaceEnd<C>>,
    {
        let Some((k, at)) = self.entry(&inside, &to) else {
            return Ok(None);
        };
        if let Some(cut) = self.inner.after_step(sys, states, inside, at, ctx, band)? {
            return Ok(Some(cut));
        }
        self.enter(sys, states, k, (inside, at), (ctx, band))
            .map(Some)
    }
}

impl<S, C, E> Exit<2, 3, S> for NodeExit<'_, E>
where
    S: LocalSystem<2, 3>,
    C: Copy,
    E: Exit<2, 3, S, End = SpaceEnd<C>>,
{
    type End = SpaceEnd<C>;
    const CLOSED: Self::End = SpaceEnd::Closed;

    /// The inner exit's seed, outside every node's guard
    /// ([`NodeCube::guard`]): a seed settled in one is refused
    /// ([`SsiError::SeedInNode`]), which no march skips, since the
    /// count's component it witnesses would be left without its branch,
    /// or lie on every branch ending at the node.
    fn seed(
        &self,
        sys: &S,
        x: &[f64; 3],
        ctx: &MarchContext<3>,
        mode: StepperMode,
        band: Band,
    ) -> Result<(), SsiError> {
        self.inner.seed(sys, x, ctx, mode, band)?;
        match self.nodes.iter().position(|n| n.depth(x) >= 0.0) {
            Some(node) => Err(SsiError::SeedInNode {
                mode: mode.name(),
                node,
                depth: self.nodes[node].depth(x),
            }),
            None => Ok(()),
        }
    }

    /// A step whose chord passes through a node's cube enters it, before
    /// anything it reaches past the cube.
    fn after_step(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 3]>,
        inside: [f64; 3],
        next: [f64; 3],
        ctx: &MarchContext<3>,
        band: Band,
    ) -> Result<Option<Self::End>, SsiError> {
        if let Some(end) = self.meets(sys, states, (inside, next), ctx, band)? {
            return Ok(Some(end));
        }
        self.inner.after_step(sys, states, inside, next, ctx, band)
    }

    fn holds(&self, x: &[f64; 3], ctx: &MarchContext<3>) -> bool {
        self.inner.holds(x, ctx) && !self.in_node(x)
    }

    fn reads_at(&self, x: &[f64; 3], ctx: &MarchContext<3>) -> bool {
        self.inner.reads_at(x, ctx) && !self.in_node(x)
    }

    /// An accuracy guard, as [`RectExit`]'s is, and nothing depends on
    /// it, so no row can tell it is there: without it the same step's
    /// chord still meets the cube in [`Self::after_step`], and the march
    /// ends there. With it the march halves to the cube, so the entry is
    /// read off a short chord rather than a long one.
    ///
    /// A step by a node that the section does not list is held to a share of
    /// what it leaves to the node ([`NodeCube::outruns`]).
    fn passes(&self, a: &[f64; 3], b: &[f64; 3]) -> bool {
        self.inner.passes(a, b)
            || (self.entry(a, b).is_some() && !self.in_node(b))
            || self.nodes.iter().any(|n| !n.listed && n.outruns(a, b))
    }

    /// A predicted step whose chord meets a node's cube enters the cube as
    /// [`Self::after_step`]'s does: near the apex, where the cone's gradient
    /// vanishes, Newton may fail or leave the cube where the march ends
    /// anyway.
    fn enters(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 3]>,
        inside: [f64; 3],
        predicted: [f64; 3],
        ctx: &MarchContext<3>,
        band: Band,
    ) -> Result<Option<Self::End>, SsiError> {
        if let Some(end) = self.meets(sys, states, (inside, predicted), ctx, band)? {
            return Ok(Some(end));
        }
        self.inner.enters(sys, states, inside, predicted, ctx, band)
    }

    fn unsettled(
        &self,
        sys: &S,
        states: &mut Vec<[f64; 3]>,
        inside: [f64; 3],
        predicted: [f64; 3],
        ctx: &MarchContext<3>,
    ) -> Result<Option<Self::End>, SsiError> {
        self.inner.unsettled(sys, states, inside, predicted, ctx)
    }
}

/// Everything the stepper needs that is not the system: the named
/// domain, the lever arms, and the budgets.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MarchContext<const N: usize> {
    /// The domain box in state coordinates, `[lo, hi]` per coordinate.
    pub domain: [[f64; 2]; N],
    /// The caller's named feature extent, in meters — the lever arm of
    /// last resort and the scale of the idealized step.
    pub extent: f64,
    /// The candidate generator's step tolerance. Derived from the run
    /// band on every certifying door — see [`MarchTol`].
    pub tol: MarchTol,
    /// Step budget.
    pub max_steps: usize,
    /// The steps an earlier march of the same branch spent, and the
    /// rungs that held them ([`Self::rest`]); none on a branch's first.
    pub(crate) spent: (usize, Held),
}

impl<const N: usize> MarchContext<N> {
    /// This context for the second half of a branch marched both ways
    /// from its seed: the steps `half` spent come off the budget, so the
    /// budget is the branch's ([`super::SSI_MAX_STEPS`]), and a refusal
    /// names the rungs that held both halves.
    pub(crate) fn rest<E>(&self, half: &Trace<N, E>) -> Self {
        Self {
            max_steps: self.max_steps.saturating_sub(half.steps),
            spent: (self.spent.0 + half.steps, self.spent.1.plus(half.held)),
            ..*self
        }
    }

    /// The domain box's diagonal, in state units: the longest step the
    /// stepper takes. The trace ends at its first exit, so a longer step
    /// buys nothing, and it costs the trace twice. Landed far outside the
    /// domain, the step may not settle back onto the locus at all
    /// (Newton fails, and the march loses its branch), or it puts the
    /// crossing past what the boundary search's fixed bisections
    /// resolve, so the trace ends at the state it left.
    fn diagonal(&self) -> f64 {
        self.domain
            .iter()
            .map(|[lo, hi]| (hi - lo) * (hi - lo))
            .sum::<f64>()
            .sqrt()
    }
}

/// A normal of the locus's first surface at a state, and of the second, of
/// any length: the pair whose angle is the transversality margin, read by
/// [`crossing_sine`].
pub(crate) type NormalPair = (Vec3<f64>, Vec3<f64>);

/// A system that can also report the two surface normals and the
/// surfaces' curvature at a state — everything the *decisions* need,
/// separated from the algebra the stepper needs so the trilean's
/// margin stays dimensionally honest (meters) at both trace shapes.
pub(crate) trait TransversalityData<const N: usize> {
    /// Normals of the two operands at the state, as long as the operand's
    /// form or chart makes them.
    fn normals(&self, x: &[f64; N]) -> NormalPair;
    /// The larger principal curvature of either operand at the state,
    /// in reciprocal meters, read from each surface's shape operator:
    /// zero where both are flat there. A poisoned operand makes it
    /// poison, so the arm guard escalates rather than levering against
    /// the sibling's.
    fn max_curvature(&self, x: &[f64; N]) -> f64;
}

/// `sin θ` of the angle the two surfaces cross at, at the state `x`.
fn crossing_sine<const N: usize>(sys: &impl TransversalityData<N>, x: &[f64; N]) -> f64 {
    let (n1, n2) = sys.normals(x);
    n1.cross(n2).norm() / (n1.norm() * n2.norm())
}

/// The feature's extent as an arm.
fn feature_lever(extent: f64) -> geom_core::Lever<f64> {
    // Unsourced lever: `SsiDomain::extent`, a feature extent the caller names as a plain number, not read from geometry.
    geom_core::Lever::unsourced(extent)
}

/// **`MarchRead::LocusHeading`** at the state `x`: whether `along`, a unit
/// vector along the locus there, runs with the cross product of the two
/// surfaces' normals or against it.
///
/// The product is a sine, levered by the feature's extent alone. What is
/// asked is whether the surfaces part over the feature, so that the
/// product has a sign to read. How near the next branch is, which the
/// curvature arm of [`decide_transversality`] asks, is no part of it: the
/// sign turns over between the two however near they are.
///
/// # Errors
///
/// [`SsiError::Escalated`] where the band decides neither, at or near a
/// touch of the surfaces, and where a normal or `along` is poison.
pub(crate) fn locus_heading<const N: usize>(
    sys: &impl TransversalityData<N>,
    x: &[f64; N],
    along: Vec3<f64>,
    extent: f64,
    band: Band,
) -> Result<NonzeroSign, SsiError> {
    let (n1, n2) = sys.normals(x);
    let sine = along.dot(n1.cross(n2)) / (n1.norm() * n2.norm());
    let heading = Margin::levered(sine, feature_lever(extent));
    decide_nonzero(MarchRead::LocusHeading, heading, band)
        .map_err(|cause| TraceDecision::LocusHeading.escalated(cause.erased()))
}

/// **`MarchRead::Transversality`** at the state `x`: the surfaces cross at a
/// clear angle there, `sin θ · arm` in metres with the arm
/// [`super::point_arm`]'s, `sigma` the state's σ_min reported beside it.
///
/// # Errors
///
/// [`SsiError::TransversalityBand`] in the sliver band, and
/// [`SsiError::Escalated`] where the arm or the transversality is
/// undecided.
pub(crate) fn decide_transversality<const N: usize>(
    sys: &impl TransversalityData<N>,
    x: &[f64; N],
    sigma: f64,
    extent: f64,
    band: Band,
) -> Result<(), SsiError> {
    let sin_theta = crossing_sine(sys, x);
    let (lever, reach) = super::point_arm(sys.max_curvature(x), feature_lever(extent));
    let arm = lever.length();
    decide_positive(MarchRead::TransversalityArm, Margin::of(arm), band)
        .map_err(|cause| TraceDecision::TransversalityArm.escalated(cause.erased()))?;
    let transversality = Margin::levered(sin_theta, lever);
    // Zero is the sliver band: a tangential (or in-band tangential)
    // contact along the candidate locus, C7's regime. `sin θ · arm` is a
    // magnitude, so a definite negative cannot arise.
    match band_verdict(MarchRead::Transversality, transversality, band) {
        None => Ok(()),
        Some(BandVerdict::Refused(verdict)) => Err(SsiError::TransversalityBand {
            sin_theta,
            arm,
            lever: super::PointLever::of(reach),
            sigma_min: sigma,
            verdict,
        }),
        Some(BandVerdict::Undecided(diag)) => Err(TraceDecision::Transversality.escalated(diag)),
    }
}

/// March one branch from `seed` (module docs).
///
/// It is marched from where the seed settles, and from the seed itself where
/// that is outside the domain and the seed is inside it and on the locus. A
/// crossing of the boundary pass stands on a side, so another settle can move
/// it over that side by a part of ε, and it was as good a state before.
/// Nothing new is decided: a state is on the locus where its residual is
/// within ε, as every state that the march keeps is ([`MarchTol::keep`]).
///
/// # Errors
///
/// [`SsiError::TransversalityBand`] in the σ₂ sliver band (toward C7),
/// [`SsiError::StepCollapsed`], [`SsiError::StepBudget`],
/// [`SsiError::LocusNearItself`], [`SsiError::Escalated`] for any
/// other in-band trilean, [`SsiError::StepUnusable`] when the step
/// minted from the march speed cannot be taken,
/// [`SsiError::SeedRefinementFailed`] when the seed will not settle
/// onto the locus, [`SsiError::SeedOffDomain`] when it settles outside
/// the domain and is not on the locus itself, and [`SsiError::StepRefinementFailed`] when a step
/// from the locus will not settle back onto it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn march<const M: usize, const N: usize, S, E>(
    sys: &S,
    exit: &E,
    seed: [f64; N],
    ctx: MarchContext<N>,
    mode: StepperMode,
    direction: f64,
    band: Band,
) -> Result<Trace<N, E::End>, SsiError>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
    E: Exit<M, N, S>,
{
    let seeded =
        newton_refine(sys, seed, ctx.tol).map_err(|unsettled| SsiError::SeedRefinementFailed {
            mode: mode.name(),
            unsettled,
        })?;
    let (mut x, mut x_residual) = (seeded.state, seeded.residual);
    if !exit.holds(&x, &ctx) && exit.holds(&seed, &ctx) {
        let residual = worst(&sys.residual(&seed));
        if residual <= ctx.tol.meters() {
            (x, x_residual) = (seed, residual);
        }
    }
    let seed_residual = x_residual;
    exit.seed(sys, &x, &ctx, mode, band)?;
    let seed_state = x;
    let mut states = vec![x];
    let mut last_heading: Option<Vec3<f64>> = None;
    let mut seed_heading: Option<Vec3<f64>> = None;
    let mut left_start = false;
    let mut arrived: Option<Arrival> = None;
    let mut steps = 0usize;
    let mut held = Held::default();
    let mut longest_step = 0.0f64;
    let mut last_kept: Option<f64> = None;

    while steps < ctx.max_steps {
        // ---- 1. the local decomposition ----
        let a = sys.jacobian(&x);
        let svd = Svd::<M, N>::new(a);

        // ---- 2. ssi_transversality (the σ₂ sliver band ⇒ C7) ----
        // question-mark: not-a-search — each step's transversality is the premise of the next step.
        decide_transversality(sys, &x, svd.sigma_min(), ctx.extent, band)?;

        // ---- 3. the tangent, oriented along the march ----
        let (d1, heading) = match last_heading {
            Some(last) => onward(sys, &x, svd.null_direction(), last),
            None => {
                let d = svd.null_direction();
                let d = if direction < 0.0 { neg(&d) } else { d };
                (d, velocity(sys, &x, &d))
            }
        };
        last_heading = Some(heading);
        let seed_heading = *seed_heading.get_or_insert(heading);

        // Meters per unit of the march parameter (the state-space
        // tangent is a unit vector; the 3-D speed converts it).
        let speed = sys.tangent_speed(&x, &d1);
        let unusable = |fault| SsiError::StepUnusable {
            mode: mode.name(),
            speed,
            fault,
        };
        if !speed.is_finite() || speed <= 0.0 {
            // At zero the state moves and the point does not; at `±∞`
            // or poison the step divides to `0` and the meters it
            // claims are indeterminate, which `MarchRead::StepProgress` would
            // escalate in the speed's place.
            return Err(unusable(StepFault::SpeedUnusable));
        }

        // ---- 4.–6. the step ----
        let mut halved = 0usize;
        let mut out_of_budget = false;
        let (dx, jet, h_meters, bound) = match mode {
            StepperMode::Idealized => {
                // The spec: a tangent line of fixed tiny length.
                let idealized = (SSI_IDEALIZED_STEP * ctx.extent) / speed;
                let (h, held) = if ctx.diagonal() < idealized {
                    (ctx.diagonal(), StepCap::Diagonal)
                } else {
                    (idealized, StepCap::Idealized)
                };
                (
                    scale(&d1, h),
                    [[0.0; N]; 2],
                    h * speed,
                    StepBound::Cap(held),
                )
            }
            StepperMode::Realized => {
                let b2 = sys.rhs2(&x, &d1);
                let d2 = svd.solve_min_norm(&b2);
                let kappa = norm(&d2);
                let b3 = sys.rhs3(&x, &d1, &d2);
                let mut d3 = svd.solve_min_norm(&b3);
                // Frenet: γ₃ = −κ².
                let kappa_sq = kappa * kappa;
                for (i, v) in d3.iter_mut().enumerate() {
                    *v -= kappa_sq * d1[i];
                }
                // Every rung bounds the carrier in metres, not the state
                // curve: on the ℝ⁴ lane the state curve's bending holds
                // the wall pcurve's, which moves no 3-D point.
                let [c1, c2, c3] = sys.carrier_jet(&x, &d1, &d2, &d3);
                let bend = across(c1, c2, speed);
                let n3 = across(c1, c3, speed);
                // (a) Hoffmann's relative heuristic on the carrier
                //     ([`relative_rungs`]), on the parts of `C″` and `C‴`
                //     across the tangent: the part along it re-times the
                //     step along the line the linear term already
                //     carries, and on the ℝ⁴ lane it holds the state's
                //     Frenet `−κ²·d₁`, the wall pcurve's bending. An
                //     overflowed κ² is not poison but makes `C‴` NaN
                //     through ∞·0 in the correction above; the quadratic
                //     rung already binds there, so the cubic stands aside.
                let cubic = kappa_sq != f64::INFINITY;
                let [h_quad, h_cub] = relative_rungs(speed, bend, n3, cubic);
                // (b) the fit's between-sample budget (module docs), at
                // the carrier's curvature `‖C″⊥‖/speed²`. `> 0.0`, not
                // `!= 0.0`: the quotient is NaN at an underflowing speed
                // (0/0) or an overflowing one (∞/∞), which is the speed's
                // fault, not a poisoned bend — and a poisoned bend
                // already reaches `h` through `h_quad`.
                let kappa3d = bend / (speed * speed);
                let h_fit = if kappa3d > 0.0 {
                    // ¼ power as TWO square roots, not `powf(0.25)`:
                    // `f64::sqrt` is IEEE-correctly-rounded and so is
                    // its composition, while `powf` is a libm routine
                    // with no such guarantee and no libm-only contract
                    // behind it. Same value to within an ulp, but the
                    // D9 promise ("libm-only, bit-replayable") is only
                    // true of the sqrt route.
                    ((24.0 * SSI_STEP_DEVIATION * ctx.tol.meters()) / (kappa3d * kappa3d * kappa3d))
                        .sqrt()
                        .sqrt()
                        / speed
                } else {
                    f64::INFINITY
                };
                // (c) the same heuristic on the approximant the step
                //     advances, the state's, in state units. On the ℝ⁴
                //     lane the state holds the wall chart's bending, which
                //     the carrier rungs do not read.
                let [s_quad, s_cub] = relative_rungs(1.0, kappa, norm(&d3), cubic);
                let h_curve = [h_cub, h_fit, s_quad, s_cub]
                    .into_iter()
                    .fold(h_quad, Real::min);
                let h_cap = ctx.diagonal();
                // (d) the restart: no more than twice the last step kept.
                let mut h = [h_cap, last_kept.map_or(f64::INFINITY, |l| 2.0 * l)]
                    .into_iter()
                    .fold(h_curve, Real::min);
                // (e) the residual test: the predicted state on the locus
                //     to ε plus the residual the state it steps from
                //     settled to; a step whose end leaves the wall has
                //     its midpoint and its last predicted state inside on
                //     the locus instead. Otherwise halve, down to the
                //     band, where the step guard below speaks.
                let reach = ctx.tol.meters() + x_residual;
                let predict = |h: f64| -> [f64; N] {
                    core::array::from_fn(|i| {
                        h * d1[i] + 0.5 * h * h * d2[i] + (h * h * h / 6.0) * d3[i]
                    })
                };
                let on_locus = |at: &[f64; N]| {
                    exit.reads_at(at, &ctx) && sys.residual(at).iter().all(|r| r.abs() <= reach)
                };
                let kept = |h: f64| {
                    let end = add(&x, &predict(h));
                    if exit.passes(&x, &end) {
                        return false;
                    }
                    if exit.reads_at(&end, &ctx) {
                        return on_locus(&end);
                    }
                    // A step that leaves the wall: its midpoint, and the last of
                    // its predicted states inside, by a fixed bisection.
                    if !on_locus(&add(&x, &predict(0.5 * h))) {
                        return false;
                    }
                    let (mut lo, mut hi) = (0.5 * h, h);
                    for _ in 0..SSI_LEAVING_BISECTIONS {
                        let m = geom::mid_param(lo, hi);
                        if exit.reads_at(&add(&x, &predict(m)), &ctx) {
                            lo = m;
                        } else {
                            hi = m;
                        }
                    }
                    on_locus(&add(&x, &predict(lo)))
                };
                // An infinite `h` is no try: its step is not finite, which
                // the step's own guard below refuses. Every try counts
                // against the budget, the kept one included.
                while h.is_finite() && h * speed > band.escalate() && !kept(h) {
                    if steps + halved + 1 >= ctx.max_steps {
                        out_of_budget = true;
                        break;
                    }
                    h *= 0.5;
                    halved += 1;
                }
                last_kept = Some(h);
                // Bookkeeping for the budget's refusal only: a poisoned
                // `h` reaches the step guard below whichever rung is named.
                let bound = if h < h_cap {
                    StepBound::Curvature
                } else {
                    StepBound::Cap(StepCap::Diagonal)
                };
                (predict(h), [d2, d3], h * speed, bound)
            }
        };

        if out_of_budget {
            break;
        }
        longest_step = Real::max(longest_step, h_meters);
        // The stepper must be able to move at this tolerance.
        match decide(MarchRead::StepProgress, Margin::of(h_meters), band) {
            Ok(Sign::Positive) => {}
            Ok(Sign::Zero | Sign::Negative) => {
                return Err(SsiError::StepCollapsed {
                    mode: mode.name(),
                    step_meters: h_meters,
                    speed,
                });
            }
            Err(diag) => return Err(TraceDecision::StepProgress.escalated(diag.erased())),
        }

        // The step itself, where it is minted: a positive finite speed
        // still overflows `h` (or `h²` in the realized approximant) when
        // it is small enough, and a large one shrinks the step below
        // the state's resolution. Either way no ε would help, so the
        // refusal names the speed. Asked after `MarchRead::StepProgress`, so
        // a poisoned κ still escalates there.
        let mut next = x;
        for (i, v) in next.iter_mut().enumerate() {
            *v += dx[i];
        }
        if !dx.iter().all(|d| d.is_finite()) {
            return Err(unusable(StepFault::NotFinite));
        }
        if next == x {
            return Err(unusable(StepFault::DoesNotMove));
        }

        // ---- the node a step enters, before it is settled ----
        // question-mark: not-a-search — each step's read is the next one's premise.
        if let Some(end) = exit.enters(sys, &mut states, x, next, &ctx, band)? {
            held.count(bound);
            return Ok(Trace {
                states,
                end,
                steps: steps + 1 + halved,
                longest_step,
                held,
            });
        }

        // ---- 7. Newton refinement to the surface pair ----
        let settled = newton_refine(sys, next, ctx.tol);

        // ---- the closure ----
        if left_start {
            let ahead = Ahead {
                from: x,
                to: settled.as_ref().map_or(next, |settled| settled.state),
                jet: [d1, jet[0], jet[1]],
                h_meters,
                reach: match mode {
                    StepperMode::Realized => Some(ctx.tol.meters() + x_residual),
                    StepperMode::Idealized => None,
                },
            };
            // question-mark: not-a-search — the return is read once per step, and a pass by the
            // seed that neither closes nor goes on refuses the trace.
            match meeting(sys, &ahead, (&seed_state, seed_residual), ctx.tol, band)? {
                Meeting::Away | Meeting::Past => {}
                // The other stepper has no shorter step to take.
                Meeting::Unread if last_kept.is_none() => {}
                Meeting::Unread => {
                    steps += 1 + halved;
                    last_kept = last_kept.map(|h| 0.25 * h);
                    continue;
                }
                Meeting::Seed => {
                    let cos_phi = (heading.dot(seed_heading) / (speed * seed_heading.norm()))
                        .clamp(-1.0, 1.0);
                    let arc = arc_length(sys, &states);
                    // Unsourced lever: the marched polyline's length, a measure of the march's
                    // own output rather than a reach of consumed geometry from a pivot.
                    match decide(
                        MarchRead::ClosureTangent,
                        Margin::levered(cos_phi, geom_core::Lever::unsourced(arc)),
                        band,
                    ) {
                        Ok(Sign::Positive) => {}
                        Ok(Sign::Zero | Sign::Negative) => {
                            return Err(SsiError::LocusNearItself {
                                cos_phi,
                                arc_length: arc,
                            });
                        }
                        Err(diag) => {
                            return Err(TraceDecision::ClosureTangent.escalated(diag.erased()));
                        }
                    }
                    steps += 1 + halved;
                    held.count(bound);
                    let closed = arrived.unwrap_or(Arrival {
                        samples: states.len(),
                        steps,
                        longest_step,
                        held,
                    });
                    states.truncate(closed.samples);
                    // Close exactly onto the seed. If the last
                    // marched state is already essentially the
                    // seed, replace it rather than append: a
                    // zero-length chord is what the fitting
                    // stack refuses, and a loop that closed
                    // well is not an error.
                    if let Some(last) = states.last().copied() {
                        let mut d = 0.0f64;
                        for (i, v) in last.iter().enumerate() {
                            let g = v - seed_state[i];
                            d += g * g;
                        }
                        if d.sqrt() <= 1.0e-12 * h_meters.max(1.0) {
                            states.pop();
                        }
                    }
                    states.push(seed_state);
                    return Ok(Trace {
                        states,
                        end: E::CLOSED,
                        steps: closed.steps,
                        longest_step: closed.longest_step,
                        held: closed.held,
                    });
                }
            }
        }

        let refined = match settled {
            Ok(refined) => refined,
            Err(unsettled) => {
                // A step that will not settle is a step into nothing:
                // refuse rather than record a bad sample, unless it left
                // the lane's domain, which is where the branch ends.
                if let Some(end) = exit.unsettled(sys, &mut states, x, next, &ctx)? {
                    return Ok(Trace {
                        states,
                        end,
                        steps: steps + 1 + halved,
                        longest_step,
                        held,
                    });
                }
                return Err(SsiError::StepRefinementFailed {
                    mode: mode.name(),
                    step_meters: h_meters,
                    unsettled,
                });
            }
        };
        next = refined.state;
        let next_residual = refined.residual;
        steps += 1 + halved;
        held.count(bound);

        // ---- the lane's exit ----
        // question-mark: not-a-search — each step's read is the next one's premise.
        if let Some(end) = exit.after_step(sys, &mut states, x, next, &ctx, band)? {
            return Ok(Trace {
                states,
                end,
                steps,
                longest_step,
                held,
            });
        }

        // ---- how far off the seed is, for the closure ----
        let back = distance_meters(sys, &next, &seed_state);
        if !left_start && back > 3.0 * h_meters {
            left_start = true;
        }
        // The first of the samples that lead to the seed with each of them
        // within its own step of it: the loop closes from the one before, and
        // what is left of it from there is worth no sample. Where the steps
        // have grown too short to reach the seed, the trace has more to show
        // than a step's chord would, and all of it is kept.
        // question-mark: not-a-search — read once per step, and only a poisoned margin refuses it.
        let near = left_start && nearby(h_meters - back, band)?;
        arrived = near.then(|| {
            arrived.unwrap_or(Arrival {
                samples: states.len(),
                steps,
                longest_step,
                held,
            })
        });

        states.push(next);
        x = next;
        x_residual = next_residual;
    }
    let (spent, before) = ctx.spent;
    let held = held.plus(before);
    Err(SsiError::StepBudget {
        mode: mode.name(),
        budget: ctx.max_steps + spent,
        bound: StepBound::of(held.curvature, held.caps, held.steps()),
    })
}

/// A trace as it stood before the first of the samples that lead to its
/// seed, each within its own step of it: how many states it had, and its
/// counts.
#[derive(Clone, Copy)]
struct Arrival {
    samples: usize,
    steps: usize,
    longest_step: f64,
    held: Held,
}

/// Whether a sample stands within a step of the seed, on the margin
/// `h − ‖x − x₀‖` through the chart's scales. It chooses which samples a
/// closed trace keeps and says nothing of the closure, so a margin the band
/// cannot sign counts as near.
///
/// # Errors
///
/// [`SsiError::Escalated`] on a poisoned margin.
fn nearby(margin: f64, band: Band) -> Result<bool, SsiError> {
    match decide(MarchRead::ClosureSample, Margin::of(margin), band) {
        Ok(Sign::Positive | Sign::Zero) => Ok(true),
        Ok(Sign::Negative) => Ok(false),
        Err(diag) if !diag.source().margin.is_invalid() => Ok(true),
        Err(diag) => Err(TraceDecision::ClosureReturn.escalated(diag.erased())),
    }
}

/// The step a march is about to take.
struct Ahead<const N: usize> {
    /// The settled state it steps from.
    from: [f64; N],
    /// The settled state it steps to, which is where the next step starts;
    /// the approximant's end where that does not settle.
    to: [f64; N],
    /// The approximant's derivatives there, the first the unit tangent.
    jet: [[f64; N]; 3],
    /// The step's length in metres.
    h_meters: f64,
    /// The residual, in metres, within which a state of the approximant is
    /// on the locus; `None` for the stepper that asks no such thing of its
    /// step.
    reach: Option<f64>,
}

/// The trace's velocity in space at the state `x`, along the state's unit
/// tangent `d`.
fn velocity<const M: usize, const N: usize>(
    sys: &impl LocalSystem<M, N>,
    x: &[f64; N],
    d: &[f64; N],
) -> Vec3<f64> {
    let [velocity, ..] = sys.carrier_jet(x, d, &[0.0; N], &[0.0; N]);
    velocity
}

/// Of the locus's two directions `±d` at the state `x`, the one a march
/// takes that came there by the velocity `before`, and its own velocity.
///
/// Which it is is read in space, where a step turns by a fifth at most
/// ([`SSI_STEP_RELATIVE`]). The states' own directions say nothing of it: on
/// a chart much longer one way than the other they swing right round within
/// a step, where the locus runs along the long way.
fn onward<const M: usize, const N: usize>(
    sys: &impl LocalSystem<M, N>,
    x: &[f64; N],
    d: [f64; N],
    before: Vec3<f64>,
) -> ([f64; N], Vec3<f64>) {
    let v = velocity(sys, x, &d);
    if v.dot(before) < 0.0 {
        (neg(&d), -v)
    } else {
        (d, v)
    }
}

/// What a step meets of the march's seed ([`meeting`]).
enum Meeting {
    /// The step does not come as far as the seed.
    Away,
    /// The seed itself.
    Seed,
    /// Another strand passes the seed there, or the seed lies behind.
    Past,
    /// The step's approximant does not show which strand it meets.
    Unread,
}

/// How many times the crossing of the seed's plane is corrected, on the
/// approximant and again on the locus (D9): each correction squares what is
/// left of a distance that is less than a step. A place they do not bring
/// onto the plane is not read.
// work-bound: unspendable — every correction is made, and where the crossing stands turns on how many
const SEED_SLIDES: usize = 4;

/// **Whether the step `ahead` comes to the `seed` again**
/// (`MarchRead::ClosureReturn`, module docs), read where the trace crosses
/// the plane through the seed square to its own direction there.
///
/// **A crossing of the plane belongs to exactly one of the two steps that
/// share a state**: a step is asked where the plane lies ahead of the state
/// it starts from and not ahead of the state it ends at. Both are read by
/// one function, at the settled state and along the tangent the march takes
/// there, so where one step ends short of the seed the next one starts
/// short of it. The end is not read off the approximant: the settle moves
/// it along the locus as well as onto it, on a chart much longer one way
/// than the other by many ε, and a seed in between would be ahead of one
/// step's end and behind the next one's start.
///
/// **And a step crosses it once at most, where its derivatives show how the
/// trace bends**, so its two ends say all of it. What is read at a place `p`
/// of the trace is `(s − p)·v`, `v` the trace's direction there. Along the
/// trace that falls wherever the seed `s` is nearer than the radius the trace
/// bends by. A step turns by a fifth at most, twice [`SSI_STEP_RELATIVE`],
/// and is asked of a seed within twice its length, which is two fifths of
/// that radius. For the same reason no end runs along the plane where it
/// meets the seed.
///
/// *Not yet*: a bend that the derivatives do not show. The step is taken
/// shorter only where the approximant is off the locus at the crossing, and
/// under a spike that leans over it need not be: the seed on the spike is
/// passed, and the trace goes round again, or spends its budget. Row:
/// `work/sectarms/a-seed-on-a-leaning-spike-narrower-than-a-step-is-passed.md`.
///
/// What is compared here without a band says which step is asked, and of
/// which state, and never that a place is the seed: how near a step has to
/// come to be asked, whether the plane lies between its two states, and
/// which of a chart's places the crossing is.
///
/// # Errors
///
/// [`SsiError::Escalated`] where that place stands neither within the
/// march's own error of the seed nor clear of it.
fn meeting<const M: usize, const N: usize, S>(
    sys: &S,
    ahead: &Ahead<N>,
    (seed, seed_residual): (&[f64; N], f64),
    tol: MarchTol,
    band: Band,
) -> Result<Meeting, SsiError>
where
    S: LocalSystem<M, N> + TransversalityData<N>,
{
    let start = sys.point(seed);
    let [d1, d2, d3] = &ahead.jet;
    // How far on from `at`, in units of `along`, the plane is.
    let left = |at: &[f64; N], along: &[f64; N]| {
        let velocity = velocity(sys, at, along);
        (start - sys.point(at)).dot(velocity) / velocity.dot(velocity)
    };
    let heading = velocity(sys, &ahead.from, d1);
    // The tangent the march takes at a state this step comes to.
    let tangent = |at: &[f64; N]| {
        let d = Svd::<M, N>::new(sys.jacobian(at)).null_direction();
        onward(sys, at, d, heading).0
    };
    // A step comes to nothing farther off than its own arc, and its terms
    // past the linear one hold that well within twice its length, as they
    // do its chord where the settle has moved its end.
    let from = sys.point(&ahead.from);
    let chord = (sys.point(&ahead.to) - from).norm();
    if (start - from).norm() > 2.0 * Real::max(ahead.h_meters, chord) {
        return Ok(Meeting::Away);
    }
    let mut t = left(&ahead.from, d1);
    if t <= 0.0 {
        return Ok(Meeting::Past);
    }
    if left(&ahead.to, &tangent(&ahead.to)) > 0.0 {
        return Ok(Meeting::Away);
    }
    let on = |t: f64| -> [f64; N] {
        core::array::from_fn(|i| {
            ahead.from[i] + t * d1[i] + 0.5 * t * t * d2[i] + (t * t * t / 6.0) * d3[i]
        })
    };
    for _ in 0..SEED_SLIDES {
        let along = core::array::from_fn(|i| d1[i] + t * d2[i] + 0.5 * t * t * d3[i]);
        t += left(&on(t), &along);
    }
    let mut at = on(t);
    // Whether the approximant shows the locus there: not off it, nor at a
    // value that is not a number.
    let shows = at.iter().all(|x| x.is_finite())
        && (ahead.reach).is_none_or(|reach| worst(&sys.residual(&at)) <= reach);
    if !shows {
        return Ok(Meeting::Unread);
    }
    let mut residual = f64::NAN;
    for slide in 1..=SEED_SLIDES {
        let Ok(settled) = newton_refine(sys, at, tol) else {
            return Ok(Meeting::Unread);
        };
        (at, residual) = (settled.state, settled.residual);
        if slide < SEED_SLIDES {
            let along = tangent(&at);
            let on = left(&at, &along);
            at = core::array::from_fn(|i| at[i] + on * along[i]);
        }
    }
    // A place that is not on the plane is not the crossing. On a chart much
    // longer one way the settle runs along the locus many times as far as
    // the state stood off it, and the slides back need not have caught up.
    let along = tangent(&at);
    let on = left(&at, &along) * velocity(sys, &at, &along).norm();
    if on.abs() > band.zero() {
        return Ok(Meeting::Unread);
    }
    // One point of space may be two of a chart, where the wall comes back to
    // itself or nearly does. A place more than a step from the seed on the
    // chart is no return to it, however near the two stand in space. No turn
    // of the chart is taken off first, and a wall that does close loses no
    // loop by it: a march on a chart ends at the chart's sides and is never
    // carried over one, so a loop across a seam is not closed here. It ends
    // on the seam's two sides, and the section joins the ends there
    // (`pair_section::SectionJoint`). A trace with no chart, a point of
    // space for its state, reads one distance both times.
    if distance_meters(sys, &at, seed) > distance_meters(sys, &ahead.from, &ahead.to) {
        return Ok(Meeting::Past);
    }
    let sin_theta = crossing_sine(sys, &at);
    // Two states within these residuals of both surfaces, on one plane
    // across them, stand no farther apart.
    let apart = 2.0 * (residual + seed_residual) / sin_theta;
    let off = (start - sys.point(&at)).norm();
    // Within them there is no distance left to read.
    let past = if off <= apart { 0.0 } else { off - apart };
    match decide(MarchRead::ClosureReturn, Margin::of(past), band) {
        Ok(Sign::Positive) => Ok(Meeting::Past),
        Ok(Sign::Zero | Sign::Negative) => Ok(Meeting::Seed),
        Err(diag) => Err(TraceDecision::ClosureReturn.escalated(diag.erased())),
    }
}

/// The largest magnitude of `f`'s components, or NaN where one is not
/// a number.
pub(crate) fn worst<const M: usize>(f: &[f64; M]) -> f64 {
    let mut worst = 0.0f64;
    for v in f {
        let a = v.abs();
        if a.is_nan() {
            return f64::NAN;
        }
        worst = worst.max(a);
    }
    worst
}

/// **The settle**: minimum-norm Newton onto `F = 0` from `x`, keeping
/// its lowest-residual state. It stops ([`SettleStop`]) at its target, at its
/// cap of [`SSI_NEWTON_ITERS`] corrections, or on a value that is not a
/// number. The settle decides nothing: [`MarchTol::keep`] reads the state it hands back. A start whose
/// residual is not a number is handed back with a NaN residual.
///
/// **The target is asked of the residual and of the state's place**, each
/// within [`SSI_NEWTON_TOL`] of the tolerance. The residual is how far the
/// state stands off the surfaces. Its place is how far it stands from the
/// locus along them, which is the residual over the sine of the surfaces'
/// angle, and at a shallow crossing many times it. The readers of a branch
/// read its place: a branch's end has to be its vertex. The place is read
/// as the length of the correction that the settle would take next, in
/// metres through the system's coordinate scales. That is a first-order
/// reading: beside a touch the distance left is a multiple of the next
/// correction, twice it where the two curvatures are alike and more where
/// they are not. Where the surfaces come near and do not meet there is no
/// place to reach, and the settle ends on [`SettleStop::Cap`], kept or not
/// by its residual as any other is.
///
/// A side's root is placed apart from its settle, by
/// [`super::section::place_implicit_root`].
pub(crate) fn settle<const M: usize, const N: usize, S>(
    sys: &S,
    x: [f64; N],
    tol: MarchTol,
) -> Settle<N>
where
    S: LocalSystem<M, N>,
{
    settle_with(
        |x| sys.residual(x),
        |x, f| Svd::<M, N>::new(sys.jacobian(x)).solve_min_norm(&f.map(|v| -v)),
        |x| sys.coordinate_scale(x),
        x,
        tol,
    )
}

/// [`settle`] over a residual and a correction of its own: `correct(x,
/// f)` is the Newton step at `x` where the residual reads `f`, and
/// `scale(x)` the metres per unit of each coordinate there. One stop
/// rule for every lowest-residual settle, whatever system it solves.
pub(crate) fn settle_with<const M: usize, const N: usize>(
    residual: impl Fn(&[f64; N]) -> [f64; M],
    correct: impl Fn(&[f64; N], &[f64; M]) -> [f64; N],
    scale: impl Fn(&[f64; N]) -> [f64; N],
    mut x: [f64; N],
    tol: MarchTol,
) -> Settle<N> {
    let target = SSI_NEWTON_TOL * tol.meters();
    let mut best = Settle {
        state: x,
        residual: worst(&residual(&x)),
        stop: SettleStop::NotFinite,
    };
    if best.residual.is_nan() {
        return best;
    }
    let mut lowest = true;
    let mut corrections = 0usize;
    let stop = loop {
        if !lowest && mutant("settle-ends-at-a-rise") {
            break SettleStop::Stall;
        }
        // The place is asked of the lowest state, where `x` is that state.
        let near = lowest && best.residual <= target;
        if near && mutant("settle-targets-its-residual") {
            break SettleStop::Target;
        }
        let spent =
            corrections == SSI_NEWTON_ITERS || corrections == 64 && mutant("settle-spends-64");
        if spent && !near {
            break SettleStop::Cap;
        }
        let f = residual(&x);
        let dx = correct(&x, &f);
        if near && length_meters(&scale(&x), &dx) <= target {
            break SettleStop::Target;
        }
        if spent {
            break SettleStop::Cap;
        }
        corrections += 1;
        for (v, d) in x.iter_mut().zip(dx) {
            *v += d;
        }
        if !x.iter().all(|v| v.is_finite()) {
            break SettleStop::NotFinite;
        }
        let r = worst(&residual(&x));
        if r.is_nan() {
            break SettleStop::NotFinite;
        }
        lowest = r < best.residual || mutant("settle-keeps-last");
        if lowest {
            best.state = x;
            best.residual = r;
        }
    };
    best.stop = stop;
    best
}

/// [`settle`] read by [`MarchTol::keep`]: the state kept, or the value
/// the settle stopped at.
///
/// # Errors
///
/// The [`Unsettled`] reading of a state not kept.
pub(crate) fn newton_refine<const M: usize, const N: usize, S>(
    sys: &S,
    x: [f64; N],
    tol: MarchTol,
) -> Result<Settle<N>, Unsettled>
where
    S: LocalSystem<M, N>,
{
    tol.keep(settle(sys, x, tol))
}

fn dot<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    let mut acc = 0.0;
    for (x, y) in a.iter().zip(b.iter()) {
        acc += x * y;
    }
    acc
}

fn norm<const N: usize>(a: &[f64; N]) -> f64 {
    dot(a, a).sqrt()
}

/// `‖v⊥‖`: the length of the part of `v` across the velocity `c1`, whose
/// length is `speed`. Read as `‖v‖·√(1 − cos²)`, so a `v` already square
/// to the tangent keeps its own norm's bits.
fn across(c1: Vec3<f64>, v: Vec3<f64>, speed: f64) -> f64 {
    let len = v.norm();
    if !(len.is_finite() && len > 0.0) {
        return len;
    }
    let cos = (c1 / speed).dot(v) / len;
    len * Real::max(1.0 - cos * cos, 0.0).sqrt()
}

fn neg<const N: usize>(a: &[f64; N]) -> [f64; N] {
    let mut o = *a;
    for v in o.iter_mut() {
        *v = -*v;
    }
    o
}

fn add<const N: usize>(a: &[f64; N], b: &[f64; N]) -> [f64; N] {
    core::array::from_fn(|i| a[i] + b[i])
}

fn scale<const N: usize>(a: &[f64; N], k: f64) -> [f64; N] {
    let mut o = *a;
    for v in o.iter_mut() {
        *v *= k;
    }
    o
}

/// Distance between two states, in meters, through the coordinate
/// scales.
fn distance_meters<const M: usize, const N: usize, S>(sys: &S, a: &[f64; N], b: &[f64; N]) -> f64
where
    S: LocalSystem<M, N>,
{
    length_meters(
        &sys.coordinate_scale(a),
        &core::array::from_fn(|i| a[i] - b[i]),
    )
}

/// The length in metres of the state-space displacement `d`, each of its
/// coordinates measured by its own scale, in metres per unit.
fn length_meters<const N: usize>(scales: &[f64; N], d: &[f64; N]) -> f64 {
    let mut acc = 0.0f64;
    for (d, s) in d.iter().zip(scales) {
        let m = d * s;
        acc += m * m;
    }
    acc.sqrt()
}

/// The polyline's 3-D arc length so far, in meters — the closure
/// trilean's lever arm.
fn arc_length<const M: usize, const N: usize, S>(sys: &S, states: &[[f64; N]]) -> f64
where
    S: LocalSystem<M, N>,
{
    let mut acc = 0.0f64;
    for w in states.windows(2) {
        acc += (sys.point(&w[1]) - sys.point(&w[0])).norm();
    }
    acc
}

/// The signed distance from the state to the domain box, in meters
/// (positive inside), through the coordinate scales.
pub(crate) fn domain_margin<const M: usize, const N: usize, S>(
    x: &[f64; N],
    ctx: &MarchContext<N>,
    sys: &S,
    at: &[f64; N],
) -> f64
where
    S: LocalSystem<M, N>,
{
    let scales = sys.coordinate_scale(at);
    let mut worst = f64::INFINITY;
    for (i, s) in scales.iter().enumerate() {
        let lo = (x[i] - ctx.domain[i][0]) * s;
        let hi = (ctx.domain[i][1] - x[i]) * s;
        worst = [lo, hi].into_iter().fold(worst, Real::min);
    }
    worst
}

/// Fixed bisection count for the search of a step's crossing of the
/// region's sphere (D9).
// work-bound: unspendable — every halving is made, and where the crossing stands turns on how many
pub const SSI_CROSSING_BISECTIONS: usize = 32;

/// Fixed bisection count for the last predicted state inside the wall
/// of a step that leaves it, or short of a node's box (D9), from half the
/// step to the whole. The state found is a selection, not a decision: it is the
/// one whose residual the step's residual test reads, so the count sets
/// only how near the boundary that reading is, within `h/2³³` of it.
// work-bound: unspendable — every halving is made, and which state's residual is read turns on how many
pub(crate) const SSI_LEAVING_BISECTIONS: usize = 32;

/// Whether a state is inside the named domain box (a structure test on
/// the raw coordinates — C6's lane, not a predicate).
pub(crate) fn within<const N: usize>(x: &[f64; N], domain: &[[f64; 2]; N]) -> bool {
    x.iter()
        .enumerate()
        .all(|(i, v)| *v >= domain[i][0] && *v <= domain[i][1])
}

/// Push an ℝ³ branch's endpoint on the region's sphere ([`BallExit`]).
///
/// **Clipping, not clamping**: moving the overshooting state back onto
/// the sphere would move it off the locus, and the fabricated point would
/// go into the fit and fail the certificate at the branch's own end.
///
/// So the step is bisected (fixed count, D9) for the largest fraction
/// whose **Newton-refined** state is still inside. The test follows the
/// refinement because Newton moves the point along the locus, and could
/// move it out. The endpoint is on the locus **and** inside the region,
/// within one bisection of its boundary, and joins the trace by the rule
/// a rectangle's crossing does (`super::ends::close_at`): a last state
/// nearer it than half its step gives way to it.
///
/// A bisection point that settles outside the region is read as outside, and
/// so is one that lies outside it and whose settle certainly lands off the
/// locus. A settle that failed inside the region says nothing about where the
/// region ends, and one that stopped short within K·ε is no fact either way:
/// each refuses on its value ([`SsiError::StepRefinementFailed`]). A crossing
/// that lands on top of the previous state is dropped: the branch ends at
/// that state.
///
/// # Errors
///
/// [`SsiError::StepRefinementFailed`] on a settle left undecided, or not kept
/// at a point inside the region.
fn push_boundary<S>(
    sys: &S,
    states: &mut Vec<[f64; 3]>,
    inside: [f64; 3],
    outside: [f64; 3],
    ctx: &MarchContext<3>,
    holds: impl Fn(&[f64; 3]) -> bool,
) -> Result<(), SsiError>
where
    S: LocalSystem<2, 3>,
{
    let mut lo = 0.0f64;
    let mut hi = 1.0f64;
    let mut best: Option<[f64; 3]> = None;
    for _ in 0..SSI_CROSSING_BISECTIONS {
        let m = geom::mid_param(lo, hi);
        let mut t = inside;
        for (i, v) in t.iter_mut().enumerate() {
            *v = inside[i] + (outside[i] - inside[i]) * m;
        }
        match newton_refine(sys, t, ctx.tol) {
            Ok(Settle { state: r, .. }) if holds(&r) => {
                lo = m;
                best = Some(r);
            }
            Ok(_) => hi = m,
            Err(unsettled)
                if unsettled.certain() && (!holds(&t) || mutant("ball-miss-is-outside")) =>
            {
                hi = m;
            }
            Err(unsettled) => {
                return Err(SsiError::StepRefinementFailed {
                    mode: StepperMode::Realized.name(),
                    step_meters: distance_meters(sys, &inside, &t),
                    unsettled,
                });
            }
        }
    }
    let Some(end) = best else {
        return Ok(());
    };
    // A duplicate of the previous state is a zero-length chord.
    if end != inside {
        super::ends::close_at(sys, states, end);
    }
    Ok(())
}

/// The 3-D points of a trace — the fitting stack's input.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn trace_points<const M: usize, const N: usize, S, E>(
    sys: &S,
    trace: &Trace<N, E>,
) -> Vec<Point3<f64>>
where
    S: LocalSystem<M, N>,
{
    trace.states.iter().map(|s| sys.point(s)).collect()
}

/// **The ℝ³ lane's march from a seed**: both ways, spliced, unless the
/// forward march already closed the loop.
///
/// A seed lands in the middle of whatever branch it is on. Marching one
/// direction covers half of an open branch, which is not a branch — it
/// is half a lie, and it would arrive at the fitting stack looking like
/// a complete carrier. So an open forward march is followed by a
/// backward one from the same seed, and the two are spliced with the
/// seed as the join. A closed forward march needs no second pass: it
/// already covered the component. A branch with a node end runs from its
/// backward half's end to its forward half's ([`BranchEnd::Node`]).
///
/// The steps are the curvature's against ε, no longer than the
/// domain's diagonal. A trace with fewer samples than the fit
/// needs is given them where it is fitted, by halving
/// ([`super::refine::fit_minimum`]). Written for the ℝ³ state alone:
/// the plane × NURBS lane knows its branches' ends before it marches and
/// never reaches this.
///
/// # Errors
///
/// As [`march`]; a refusal in either direction is the operation's.
pub(crate) fn march_both<S, C, E>(
    sys: &S,
    exit: &E,
    seed: [f64; 3],
    ctx: MarchContext<3>,
    mode: StepperMode,
    band: Band,
) -> Result<Trace<3, BranchEnd>, SsiError>
where
    S: LocalSystem<2, 3> + TransversalityData<3>,
    C: Copy,
    E: Exit<2, 3, S, End = SpaceEnd<C>>,
{
    let fwd = march(sys, exit, seed, ctx, mode, 1.0, band)?;
    let looped = |t: Trace<3, SpaceEnd<C>>| Trace {
        states: t.states,
        end: BranchEnd::Closed,
        steps: t.steps,
        longest_step: t.longest_step,
        held: t.held,
    };
    let Some(to) = fwd.end.tip() else {
        return Ok(looped(fwd));
    };
    let bwd = march(sys, exit, seed, ctx.rest(&fwd), mode, -1.0, band)?;
    let Some(from) = bwd.end.tip() else {
        return Ok(looped(bwd));
    };
    let mut states = bwd.states;
    states.reverse();
    // `states` now runs backward-end → seed; append the forward half
    // without repeating the seed.
    states.extend_from_slice(&fwd.states[1..]);
    let longest_step = Real::max(fwd.longest_step, bwd.longest_step);
    let end = match (from, to) {
        (BranchTip::Cut, BranchTip::Cut) => BranchEnd::Cut,
        (from, to) => BranchEnd::Node { from, to },
    };
    Ok(Trace {
        states,
        end,
        steps: fwd.steps + bwd.steps,
        longest_step,
        held: fwd.held.plus(bwd.held),
    })
}

#[cfg(test)]
mod closure_rows;
#[cfg(test)]
mod node_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod tests {
    use super::{
        BallExit, LocalSystem, MarchContext, MarchTol, NormalPair, SSI_CROSSING_BISECTIONS,
        SSI_NEWTON_ITERS, Settle, SettleStop, SsiError, StepFault, StepperMode, TraceDecision,
        TransversalityData, march, newton_refine, push_boundary, settle_with,
    };
    use crate::ssi::BandVerdict;
    use geom_core::linalg::svd::Svd;
    use geom_core::{Band, Point3, Vec3};

    /// A two-plane system in ℝ³ whose locus is the `x` axis, with the
    /// chart speed, the order-2 and order-3 right-hand sides and the
    /// curvature dictated by the row. The
    /// residual is exact at the seed, the Jacobian is constant, and the
    /// two normals meet at a right angle — so the only thing a march
    /// over this system can refuse on is the one value the row spoils,
    /// and the refusal it produces names that value's guard.
    pub(crate) struct FixedSpeedR3 {
        /// Meters per unit of the march parameter.
        speed: f64,
        /// Both components of the order-2 right-hand side.
        rhs2: f64,
        /// Both components of the order-3 right-hand side.
        rhs3: f64,
        /// The curvature the system reports.
        kappa: f64,
    }

    impl FixedSpeedR3 {
        pub(crate) fn at_speed(speed: f64) -> Self {
            Self {
                speed,
                rhs2: 0.0,
                rhs3: 0.0,
                kappa: 0.0,
            }
        }
    }

    impl LocalSystem<2, 3> for FixedSpeedR3 {
        fn residual(&self, x: &[f64; 3]) -> [f64; 2] {
            [x[1], x[2]]
        }

        fn jacobian(&self, _x: &[f64; 3]) -> [[f64; 3]; 2] {
            [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        }

        fn rhs2(&self, _x: &[f64; 3], _d1: &[f64; 3]) -> [f64; 2] {
            [self.rhs2, self.rhs2]
        }

        fn rhs3(&self, _x: &[f64; 3], _d1: &[f64; 3], _d2: &[f64; 3]) -> [f64; 2] {
            [self.rhs3, self.rhs3]
        }

        fn point(&self, x: &[f64; 3]) -> Point3<f64> {
            Point3::from_array(*x)
        }

        fn coordinate_scale(&self, _x: &[f64; 3]) -> [f64; 3] {
            [1.0; 3]
        }

        fn tangent_speed(&self, _x: &[f64; 3], _d: &[f64; 3]) -> f64 {
            self.speed
        }

        fn carrier_jet(
            &self,
            _x: &[f64; 3],
            d1: &[f64; 3],
            d2: &[f64; 3],
            d3: &[f64; 3],
        ) -> [Vec3<f64>; 3] {
            [*d1, *d2, *d3].map(|d| Vec3::from_array(d) * self.speed)
        }
    }

    impl TransversalityData<3> for FixedSpeedR3 {
        fn normals(&self, _x: &[f64; 3]) -> NormalPair {
            (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0))
        }

        fn max_curvature(&self, _x: &[f64; 3]) -> f64 {
            self.kappa
        }
    }

    /// The locus `y = ψ(x)`, `z = 0` in ℝ³, the state in metres: the
    /// system the stepper's step rule is tested over. `ψ` returns
    /// `[ψ, ψ′, ψ″]` and is at most quadratic piecewise.
    pub(crate) struct GraphR3(pub(crate) fn(f64) -> [f64; 3]);

    impl LocalSystem<2, 3> for GraphR3 {
        fn residual(&self, x: &[f64; 3]) -> [f64; 2] {
            [x[1] - (self.0)(x[0])[0], x[2]]
        }

        fn jacobian(&self, x: &[f64; 3]) -> [[f64; 3]; 2] {
            [[-(self.0)(x[0])[1], 1.0, 0.0], [0.0, 0.0, 1.0]]
        }

        fn rhs2(&self, x: &[f64; 3], d1: &[f64; 3]) -> [f64; 2] {
            [(self.0)(x[0])[2] * d1[0] * d1[0], 0.0]
        }

        fn rhs3(&self, x: &[f64; 3], d1: &[f64; 3], d2: &[f64; 3]) -> [f64; 2] {
            [3.0 * (self.0)(x[0])[2] * d1[0] * d2[0], 0.0]
        }

        fn point(&self, x: &[f64; 3]) -> Point3<f64> {
            Point3::from_array(*x)
        }

        fn coordinate_scale(&self, _x: &[f64; 3]) -> [f64; 3] {
            [1.0; 3]
        }

        fn tangent_speed(&self, _x: &[f64; 3], d: &[f64; 3]) -> f64 {
            Vec3::from_array(*d).norm()
        }

        fn carrier_jet(
            &self,
            _x: &[f64; 3],
            d1: &[f64; 3],
            d2: &[f64; 3],
            d3: &[f64; 3],
        ) -> [Vec3<f64>; 3] {
            [*d1, *d2, *d3].map(Vec3::from_array)
        }
    }

    impl TransversalityData<3> for GraphR3 {
        fn normals(&self, x: &[f64; 3]) -> NormalPair {
            (
                Vec3::new(-(self.0)(x[0])[1], 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            )
        }

        fn max_curvature(&self, _x: &[f64; 3]) -> f64 {
            1.0
        }
    }

    /// Straight for `x ≤ 0`, then bending by `−8x²`.
    pub(crate) fn straight_then_bend(x: f64) -> [f64; 3] {
        if x <= 0.0 {
            [0.0; 3]
        } else {
            [-8.0 * x * x, -16.0 * x, -16.0]
        }
    }

    /// **A step the jet overreaches is halved, restarts near the last
    /// kept, and every try counts against the wall.** The locus
    /// `y = ψ(x)` is straight for `x ≤ 0` and bends by `−8x²` after, so
    /// at a state on the straight part every rung but the diagonal is
    /// unbounded, and a step of the diagonal lands far off the bend. The
    /// residual test halves it until its predicted end lies on the locus
    /// to ε: the march samples the bend (at least ten states past
    /// `x = 0`, where an unhalved diagonal step leaves the unit box from
    /// the straight part). The tries it halved are steps on the wall: the
    /// trace is charged more steps than it kept, and a budget of the kept
    /// steps refuses. Each step's first try is at most twice the last
    /// kept: the branch keeps about 400 steps and halves 288 times,
    /// where restarting every step from its rungs halves 465.
    #[test]
    fn a_step_the_jet_overreaches_is_halved_and_every_try_counts() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = GraphR3(straight_then_bend);
        let ctx = |max_steps| MarchContext {
            max_steps,
            ..unit_ctx(band)
        };
        let trace = super::march_both(
            &sys,
            &unit_ball(),
            [-0.9, 0.0, 0.0],
            ctx(4096),
            StepperMode::Realized,
            band,
        )
        .unwrap_or_else(|e| panic!("the bend marched: {e}"));
        let bent = trace.states.iter().filter(|s| s[0] > 0.0).count();
        assert!(bent >= 10, "the bend sampled: {bent} states past x = 0");
        let kept = trace.held.steps();
        let halved = trace.steps - kept;
        assert!(
            halved > 0,
            "the halved tries charged: {} steps, {kept} kept",
            trace.steps
        );
        assert!(halved <= 350, "the restart: {halved} halvings");
        match super::march_both(
            &sys,
            &unit_ball(),
            [-0.9, 0.0, 0.0],
            ctx(kept),
            StepperMode::Realized,
            band,
        ) {
            Err(SsiError::StepBudget { budget, .. }) => assert_eq!(budget, kept),
            other => panic!("a budget of the kept steps: expected the step budget, got {other:?}"),
        }
    }

    /// **No march holds more tries than its budget.** A system whose
    /// order-2 right-hand side bends its predicted step off the `x` axis,
    /// marched from a micron inside the unit ball: its first step halves
    /// until the bend is within ε, and that one step leaves the ball. From
    /// the tries it takes the march traces; under fewer it refuses naming
    /// the budget, rather than overrunning it inside one step's halvings.
    #[test]
    fn no_march_holds_more_tries_than_its_budget() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3 {
            rhs2: 1.0,
            ..FixedSpeedR3::at_speed(1.0)
        };
        let run = |max_steps| {
            let ctx = MarchContext {
                max_steps,
                ..unit_ctx(band)
            };
            march(
                &sys,
                &unit_ball(),
                [1.0 - 1.0e-6, 0.0, 0.0],
                ctx,
                StepperMode::Realized,
                1.0,
                band,
            )
        };
        let whole = run(64).unwrap();
        assert_eq!(whole.states.len(), 2, "one kept step, to the sphere");
        let tries = whole.steps;
        assert!(tries > 3, "a step that halves: {tries} tries");
        for budget in [1, 2, tries - 1] {
            match run(budget) {
                Err(SsiError::StepBudget { budget: named, .. }) => assert_eq!(named, budget),
                other => panic!("under {budget} of {tries}: {other:?}"),
            }
        }
        assert_eq!(run(tries).unwrap().steps, tries);
    }

    /// **A branch marched both ways from its seed spends one step
    /// budget.** The idealized stepper crosses the unit context's domain
    /// from its centre in about a thousand steps each way. Under a budget
    /// that holds each half but not the two together, the second half
    /// spends what the first left and refuses, naming the branch's budget.
    #[test]
    fn a_branch_marched_both_ways_spends_one_step_budget() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let run = |max_steps| {
            super::march_both(
                &sys,
                &unit_ball(),
                [0.0, 0.0, 0.0],
                MarchContext {
                    max_steps,
                    ..unit_ctx(band)
                },
                StepperMode::Idealized,
                band,
            )
        };
        let steps = run(4096).unwrap().states.len() - 1;
        assert!(
            (1800..2200).contains(&steps),
            "about a thousand steps each way: {steps}"
        );
        let budget = steps * 3 / 4;
        match run(budget) {
            Err(SsiError::StepBudget { budget: named, .. }) => {
                assert_eq!(named, budget, "the branch's budget, named");
            }
            other => panic!("expected the step budget at {budget} steps, got {other:?}"),
        }
    }

    /// **A second half's refusal names the rungs that held both halves.**
    /// A first half of 1000 steps the curvature held, then an idealized
    /// second half the wall stops at 100 steps: the curvature held 1000
    /// of the branch's 1100 steps and the idealized cap under a quarter,
    /// so the bound is the curvature's, where the second half alone
    /// would name the cap.
    #[test]
    fn a_second_halfs_refusal_names_the_rungs_that_held_both_halves() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let ctx = MarchContext {
            max_steps: 1100,
            ..unit_ctx(band)
        };
        let first = super::Trace {
            states: Vec::new(),
            end: super::SpaceEnd::Cut(()),
            steps: 1000,
            longest_step: 0.0,
            held: super::Held {
                curvature: 1000,
                caps: [0; 2],
            },
        };
        let r = march(
            &sys,
            &unit_ball(),
            [0.0, 0.0, 0.0],
            ctx.rest(&first),
            StepperMode::Idealized,
            -1.0,
            band,
        );
        match r {
            Err(SsiError::StepBudget { budget, bound, .. }) => {
                assert_eq!(budget, 1100, "the branch's budget, named");
                assert_eq!(bound, super::StepBound::Curvature, "both halves' rungs");
            }
            other => panic!("expected the step budget, got {other:?}"),
        }
    }

    /// **The stepper's speed guard**: only a POSITIVE FINITE speed
    /// converts a state step into meters, and every value that is not
    /// one is refused by the speed's own name.
    ///
    /// `+∞` is the case a `is_nan() || <= 0.0` test admits, and what
    /// follows it is not a silent wrong answer but a wrong DIAGNOSIS:
    /// the idealized step `h = (step · extent)/∞` is exactly `0`, the
    /// meters it claims are `0 · ∞ = NaN`, and `MarchRead::StepProgress`
    /// escalates on an indeterminate margin — telling the caller the
    /// stepper cannot progress at this ε when the truth is that this
    /// system has no usable speed and no ε would have helped.
    ///
    /// All five non-positive-finite values are pinned together because
    /// the guard's obligation is the class, not the one member of it a
    /// predicate happened to miss.
    #[test]
    fn a_non_finite_march_speed_refuses_by_the_speeds_own_name() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        for speed in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 0.0, -1.0] {
            let sys = FixedSpeedR3::at_speed(speed);
            let r = march(
                &sys,
                &unit_ball(),
                [0.0; 3],
                unit_ctx(band),
                StepperMode::Idealized,
                1.0,
                band,
            );
            match r {
                Err(SsiError::StepUnusable {
                    mode,
                    speed: named,
                    fault: StepFault::SpeedUnusable,
                }) => {
                    assert_eq!(mode, StepperMode::Idealized.name());
                    assert_eq!(named.to_bits(), speed.to_bits(), "the speed it names");
                    let ending = SsiError::StepUnusable {
                        mode,
                        speed,
                        fault: StepFault::SpeedUnusable,
                    }
                    .ending(crate::recourse::Reading::Build);
                    assert_eq!(ending, geom_core::KERNEL_DEFECT_ENDING);
                }
                Err(SsiError::Escalated { decision, .. }) => panic!(
                    "WRONG DIAGNOSIS: a march speed of {speed:e} escalated on \
                     {decision:?} instead of being refused as the speed it is"
                ),
                other => panic!("expected the speed guard for {speed:e}, got {other:?}"),
            }
        }
    }

    /// **The step is guarded where it is minted**, for the positive
    /// finite speeds the class guard admits. Each row reached a wrong
    /// diagnosis or none before the guard, measured at this unit's base:
    ///
    /// - a tiny speed in a unit box: the idealized step `1e-3/speed`
    ///   overshot the box by up to `1e297` widths, the boundary search's
    ///   32 bisections found no crossing, and the march answered `Ok`
    ///   with a one-state trace (at `1e-300`), or the step overflowed
    ///   and Newton answered `SeedRefinementFailed` (at `1e-320` and
    ///   `5e-324`). The step is capped at the box's diagonal, so what
    ///   the speed leaves is a step of `~3.5·speed` metres, which
    ///   collapses into the band, naming the speed.
    /// - a tiny speed in a box too wide for that cap: the realized
    ///   step is `0.031` m, but its `h²` overflows in state units and
    ///   `∞·0` made the step NaN, which Newton answered
    ///   `SeedRefinementFailed`.
    /// - a huge speed away from the origin: the step `1e-303` does not
    ///   move a state at `0.5`, and the march spun to `StepBudget`.
    #[test]
    fn an_unusable_step_refuses_naming_the_speed() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let wide = MarchContext::<3> {
            domain: [[-1.0e200, 1.0e200]; 3],
            ..unit_ctx(band)
        };
        let rows = [
            (1.0e-300, StepperMode::Idealized, unit_ctx(band), 0.0, None),
            (1.0e-320, StepperMode::Idealized, unit_ctx(band), 0.0, None),
            (
                f64::from_bits(1),
                StepperMode::Realized,
                unit_ctx(band),
                0.0,
                None,
            ),
            (
                1.0e-180,
                StepperMode::Realized,
                wide,
                0.0,
                Some(StepFault::NotFinite),
            ),
            (
                1.0e300,
                StepperMode::Idealized,
                unit_ctx(band),
                0.5,
                Some(StepFault::DoesNotMove),
            ),
        ];
        for (speed, mode, ctx, x0, fault) in rows {
            let sys = FixedSpeedR3::at_speed(speed);
            let r = march(&sys, &unit_ball(), [x0, 0.0, 0.0], ctx, mode, 1.0, band);
            let named = match (fault, &r) {
                (None, Err(SsiError::StepCollapsed { speed, .. })) => *speed,
                (Some(want), Err(SsiError::StepUnusable { speed, fault, .. }))
                    if *fault == want =>
                {
                    *speed
                }
                _ => panic!("speed {speed:e} ({mode:?}): expected {fault:?}, got {r:?}"),
            };
            assert_eq!(named.to_bits(), speed.to_bits(), "the speed it names");
            let ending = r.unwrap_err().ending(crate::recourse::Reading::Build);
            assert!(
                ending.starts_with("Recourse: bring the operands"),
                "speed {speed:e}: {ending:?}"
            );
        }
    }

    /// The run's linear band, at the ε the run is set to.
    fn run_band() -> Band {
        Band::linear(geom_core::Tol::witness()).expect("the run's linear band")
    }

    /// The unit ball about the origin, the region every row below cuts
    /// its locus by.
    pub(crate) fn unit_ball() -> BallExit {
        BallExit(crate::ExtentBall::fixture(Point3::origin(), 1.0).into())
    }

    /// The context every row below marches in.
    pub(crate) fn unit_ctx(band: Band) -> MarchContext<3> {
        MarchContext::<3> {
            domain: [[-1.0, 1.0]; 3],
            extent: 1.0,
            tol: MarchTol::of(band),
            max_steps: 64,
            spent: Default::default(),
        }
    }

    /// **A poisoned value reaches the guard that decides it**, rather
    /// than being folded away by a `min` that keeps the other operand.
    /// Each row poisons one input of one guarded fold and pins the
    /// escalation by that guard's name: the surfaces' curvature through
    /// the point arm to `MarchRead::TransversalityArm`; the order-3 right-hand
    /// side (with a finite, zero κ) through the cubic rung of the step
    /// fold to `MarchRead::StepProgress`; the order-2 right-hand side (κ
    /// itself) to the same guard, through both `h_quad` and the κ²
    /// correction in `‖d₃‖`, so this row goes red only when both paths
    /// drop it.
    #[test]
    fn a_poisoned_fold_operand_escalates_at_its_own_guard() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let rows = [
            (
                FixedSpeedR3 {
                    kappa: f64::NAN,
                    ..FixedSpeedR3::at_speed(1.0)
                },
                StepperMode::Idealized,
                TraceDecision::TransversalityArm,
            ),
            (
                FixedSpeedR3 {
                    rhs3: f64::NAN,
                    ..FixedSpeedR3::at_speed(1.0)
                },
                StepperMode::Realized,
                TraceDecision::StepProgress,
            ),
            (
                FixedSpeedR3 {
                    rhs2: f64::NAN,
                    ..FixedSpeedR3::at_speed(1.0)
                },
                StepperMode::Realized,
                TraceDecision::StepProgress,
            ),
        ];
        for (sys, mode, guard) in rows {
            match march(
                &sys,
                &unit_ball(),
                [0.0, 0.0, 0.0],
                unit_ctx(band),
                mode,
                1.0,
                band,
            ) {
                Err(ref e @ SsiError::Escalated { decision, .. }) => {
                    assert_eq!(decision, guard, "the poisoned operand's guard");
                    // A poisoned margin names no lever of the decision's:
                    // the arm gate ends as transversality's unreadable
                    // margin, the rest as the kernel's defect.
                    let ending = e.ending(crate::recourse::Reading::Build);
                    if guard == TraceDecision::TransversalityArm {
                        assert!(
                            ending.ends_with(geom_core::UNREADABLE_MARGIN_NOTE),
                            "{guard:?}: {ending}"
                        );
                    } else {
                        assert_eq!(ending, geom_core::KERNEL_DEFECT_ENDING, "{guard:?}");
                    }
                }
                other => panic!("expected {guard:?} to escalate, got {other:?}"),
            }
        }
    }

    /// **A NaN the arithmetic manufactures from finite inputs is not a
    /// poisoned answer**, and must not escalate the step guard. A flat
    /// locus at an underflowing speed makes the fit rung's `κ/speed²`
    /// a `0/0`; a curvature whose square overflows makes the Frenet
    /// correction's `κ²·0` an `∞·0`. Neither is the system's fault at
    /// the step, so neither may surface as `MarchRead::StepProgress`.
    #[test]
    fn a_nan_manufactured_from_finite_inputs_is_not_a_step_escalation() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let mut rows: Vec<FixedSpeedR3> = [1.0e-170, 1.0e-200, 1.0e-300]
            .into_iter()
            .map(FixedSpeedR3::at_speed)
            .collect();
        rows.push(FixedSpeedR3 {
            rhs2: 1.0e200,
            ..FixedSpeedR3::at_speed(1.0)
        });
        for sys in rows {
            let r = march(
                &sys,
                &unit_ball(),
                [0.0; 3],
                unit_ctx(band),
                StepperMode::Realized,
                1.0,
                band,
            );
            assert!(
                !matches!(
                    &r,
                    Err(SsiError::Escalated {
                        decision: TraceDecision::StepProgress,
                        ..
                    })
                ),
                "speed {:e}, rhs2 {:e}: {r:?}",
                sys.speed,
                sys.rhs2
            );
        }
    }

    /// The bridge, stated as a row: a marcher tolerance derived from a
    /// band **is** that band's coincidence threshold. Nothing scales it,
    /// pads it, or rounds it — the marcher's step rule and the
    /// certificate's floors are the same number, so a run cannot march
    /// at one tolerance and certify at another.
    #[test]
    fn a_derived_march_tolerance_is_the_bands_own_zero() {
        for zero in [1.0e-3_f64, 1.0e-6, 1.0e-9, 1.0e-12] {
            // The escalate edge is arbitrary here: `MarchTol::of`
            // reads `band.zero()` and nothing else, which is the claim
            // this row makes. Any value above `zero` satisfies
            // `Band::new`'s `zero < escalate`; it is deliberately NOT
            // the run's K·zero, which would read as a quantity the
            // bridge consults.
            let band = Band::new(zero, 2.0 * zero).unwrap();
            let tol = MarchTol::of(band);
            assert_eq!(tol.meters(), band.zero());
            assert!(tol.is_of(band));
        }
    }

    /// The decoupled constructor is the only other door, and it refuses
    /// typed rather than clamping: a generator tolerance that is not a
    /// length is a caller error, not a value to repair silently.
    #[test]
    fn a_decoupled_march_tolerance_refuses_typed_on_a_non_length() {
        for bad in [0.0_f64, -1.0e-9, f64::NAN, f64::INFINITY] {
            match MarchTol::decoupled(bad, Band::new(1.0e-9, 1.0e-8).unwrap()) {
                Err(SsiError::InvalidMarchTol { value }) => {
                    assert!(value.is_nan() || value == bad, "{value:e} vs {bad:e}");
                    let msg =
                        SsiError::InvalidMarchTol { value }.render(crate::recourse::Reading::Build);
                    assert!(
                        msg.contains("not a usable length")
                            && msg.ends_with(
                                "Recourse: name a march tolerance that is a positive finite \
                                 length"
                            )
                            && !msg.contains("MarchTol"),
                        "the caller's knob: {msg}"
                    );
                }
                other => panic!("expected a typed refusal for {bad:e}, got {other:?}"),
            }
        }
        assert_eq!(
            MarchTol::decoupled(1.0e-9, Band::new(1.0e-9, 1.0e-8).unwrap())
                .unwrap()
                .meters(),
            1.0e-9
        );
    }

    /// **A scripted settle**: the locus is the `x` axis, the residual
    /// is `(y, z)`, and each correction moves `y` to the next value of
    /// `ys` (the last two in turn past its end), by a Jacobian that says so. A settle
    /// over it is told what its iterates do, and nothing else.
    struct Scripted {
        ys: Vec<f64>,
        at: core::cell::Cell<usize>,
    }

    impl Scripted {
        fn new(ys: &[f64]) -> Self {
            Self {
                ys: ys.to_vec(),
                at: core::cell::Cell::new(0),
            }
        }

        fn start(&self) -> [f64; 3] {
            [0.0, self.ys[0], 0.0]
        }
    }

    impl LocalSystem<2, 3> for Scripted {
        fn residual(&self, x: &[f64; 3]) -> [f64; 2] {
            [x[1], x[2]]
        }
        fn jacobian(&self, x: &[f64; 3]) -> [[f64; 3]; 2] {
            let k = self.at.get() + 1;
            self.at.set(k);
            let last = self.ys.len() - 1;
            let next = self.ys[if k <= last { k } else { last - (k - last) % 2 }];
            [[0.0, x[1] / (x[1] - next), 0.0], [0.0, 0.0, 1.0]]
        }
        fn rhs2(&self, _x: &[f64; 3], _d1: &[f64; 3]) -> [f64; 2] {
            [0.0; 2]
        }
        fn rhs3(&self, _x: &[f64; 3], _d1: &[f64; 3], _d2: &[f64; 3]) -> [f64; 2] {
            [0.0; 2]
        }
        fn point(&self, x: &[f64; 3]) -> Point3<f64> {
            Point3::from_array(*x)
        }
        fn coordinate_scale(&self, _x: &[f64; 3]) -> [f64; 3] {
            [1.0; 3]
        }
        fn tangent_speed(&self, _x: &[f64; 3], _d: &[f64; 3]) -> f64 {
            1.0
        }
        fn carrier_jet(
            &self,
            _x: &[f64; 3],
            d1: &[f64; 3],
            _d2: &[f64; 3],
            _d3: &[f64; 3],
        ) -> [Vec3<f64>; 3] {
            [Vec3::from_array(*d1), Vec3::zero(), Vec3::zero()]
        }
    }

    /// The scripted iterates land within rounding of their script: the
    /// step `y·(y − next)/y` is not exact.
    fn near(got: f64, want: f64) -> bool {
        (got - want).abs() <= 1e-9 * want.abs()
    }

    /// **The settle keeps its lowest state.** Its iterates read 3ε, ½ε, and
    /// from there 2ε and 3ε in turn: the lowest, ½ε, is within ε and kept,
    /// though the last is not. Red under `SSI_MARCH_MUTANT=settle-keeps-last`.
    #[test]
    fn the_settle_keeps_its_lowest_state() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let e = band.zero();
        let sys = Scripted::new(&[3.0 * e, -0.5 * e, 2.0 * e, -3.0 * e]);
        let kept = newton_refine(&sys, sys.start(), MarchTol::of(band))
            .expect("the lowest iterate, half of eps, is kept");
        assert!(
            near(kept.residual, 0.5 * e),
            "the lowest residual: {kept:?}"
        );
        assert!(near(kept.state[1], -0.5 * e), "the lowest state: {kept:?}");
        assert_eq!(kept.stop, SettleStop::Cap, "{kept:?}");
    }

    /// **A settle stops at its target, and at its cap.** Iterates falling
    /// to a hundredth of ε, the next a hundredth away, stop there; iterates
    /// that fall by a little each round run the whole count.
    #[test]
    fn the_settle_stops_at_its_target_and_at_its_cap() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let e = band.zero();
        let sys = Scripted::new(&[3.0 * e, 0.5 * e, 0.01 * e, 0.001 * e]);
        let kept = newton_refine(&sys, sys.start(), MarchTol::of(band)).unwrap();
        assert_eq!(kept.stop, SettleStop::Target, "{kept:?}");
        assert!(near(kept.residual, 0.01 * e), "{kept:?}");
        let falling: Vec<f64> = (0..400).map(|k| (5.0 - 0.01 * f64::from(k)) * e).collect();
        let sys = Scripted::new(&falling);
        let stopped = newton_refine(&sys, sys.start(), MarchTol::of(band)).unwrap_err();
        assert_eq!(stopped.stop, SettleStop::Cap, "{stopped:?}");
        assert_eq!(sys.at.get(), SSI_NEWTON_ITERS);
        assert!(
            near(stopped.residual, falling[SSI_NEWTON_ITERS]),
            "{stopped:?}"
        );
    }

    /// **A settle at a slope.** The residual `(y² − h²)/2 + c`, which with
    /// `c = 0` crosses at `y = h` at the slope `h`: settled from `y = 1`.
    fn settle_at_slope(h: f64, c: f64, band: Band) -> Settle<1> {
        settle_from(1.0, h, c, band)
    }

    /// [`settle_at_slope`]'s settle from `y = start`.
    fn settle_from(start: f64, h: f64, c: f64, band: Band) -> Settle<1> {
        settle_with(
            |x: &[f64; 1]| [0.5 * (x[0] - h) * (x[0] + h) + c],
            |x, f: &[f64; 1]| [-f[0] / x[0]],
            |_| [1.0],
            [start],
            MarchTol::of(band),
        )
    }

    /// **A settle reaches its target in its place, not in its residual
    /// alone.** Two surfaces that cross at a slope of 3e-4: a residual of a
    /// hundredth of ε stands up to 33 ε from the crossing. The settle stops
    /// at its target within a hundredth of ε of the crossing itself. Red
    /// under `settle-targets-its-residual` (it stops ε and more away).
    #[test]
    fn a_settle_is_placed_at_a_shallow_crossing() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let h = 3.0e-4;
        let kept = settle_at_slope(h, 0.0, band);
        assert_eq!(kept.stop, SettleStop::Target, "{kept:?}");
        let off = (kept.state[0] - h).abs();
        assert!(off <= 0.011 * band.zero(), "{off:e} m from the crossing");
    }

    /// **The place is asked in metres**, whatever a chart's unit: the
    /// crossing at a slope of 1e-4, in a chart of `m` metres a unit. Red with
    /// the place read in the chart's unit, and under
    /// `settle-targets-its-residual`.
    #[test]
    fn a_settles_place_is_in_metres() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let h = 1.0e-4;
        for m in [1.0, 1.0e3, 1.0e-3] {
            let kept = settle_with(
                |x: &[f64; 1]| [0.5 * (m * x[0] - h) * (m * x[0] + h)],
                |x, f: &[f64; 1]| [-f[0] / (m * m * x[0])],
                |_| [m],
                [0.3 / m],
                MarchTol::of(band),
            );
            let off = (m * kept.state[0] - h).abs();
            assert!(off <= 0.011 * band.zero(), "{m} m a unit: {off:e} m off");
        }
    }

    /// **A near miss has no place to reach.** Two surfaces that come within a
    /// thousandth of ε of each other and do not meet: the residual falls
    /// inside the target, no correction is short, and the settle spends its
    /// corrections, kept. Red under
    /// `settle-targets-its-residual` (it stops at its target).
    #[test]
    fn a_settle_at_a_near_miss_spends_its_corrections() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let settle = settle_at_slope(0.0, 1.0e-3 * band.zero(), band);
        assert_eq!(settle.stop, SettleStop::Cap, "{settle:?}");
        assert!(settle.residual <= 0.01 * band.zero(), "{settle:?}");
        assert!(
            MarchTol::of(band).keep(settle).is_ok(),
            "kept by its residual"
        );
    }

    /// **A settle at a touch**, `(a·x² + b·y²)/2`, from the angle `at` on the
    /// unit circle.
    fn settle_at_touch((a, b): (f64, f64), at: f64) -> Settle<2> {
        settle_with(
            |s: &[f64; 2]| [0.5 * (a * s[0] * s[0] + b * s[1] * s[1])],
            |s, f: &[f64; 1]| Svd::<1, 2>::new([[a * s[0], b * s[1]]]).solve_min_norm(&[-f[0]]),
            |_| [1.0; 2],
            [at.cos(), at.sin()],
            MarchTol::of(Band::new(1.0e-9, 1.0e-8).unwrap()),
        )
    }

    /// **A settle that zigzags beside a touch reaches it.** One relative
    /// curvature is forty times the other, and the residual rises for some
    /// corrections on the way. Red under `settle-ends-at-a-rise` and
    /// `settle-spends-64`.
    #[test]
    fn a_settle_that_zigzags_beside_a_touch_reaches_it() {
        for k in 0..90 {
            let at = core::f64::consts::TAU * (f64::from(k) + 0.3) / 90.0;
            let settle = settle_at_touch((40.0, 1.0), at);
            assert_eq!(settle.stop, SettleStop::Target, "from {at}: {settle:?}");
        }
    }

    /// **A settle that starts between two branches reaches one.** They cross
    /// at `±h`, and the start is a twentieth of the way to one: the first
    /// correction overshoots it tenfold, and those after it fall back to it.
    /// Red under `settle-ends-at-a-rise`.
    #[test]
    fn a_settle_from_between_two_branches_reaches_one() {
        let band = Band::new(1.0e-6, 1.0e-5).unwrap();
        let h = 1.0e-4;
        let kept = settle_from(0.05 * h, h, 0.0, band);
        assert_eq!(kept.stop, SettleStop::Target, "{kept:?}");
        let off = (kept.state[0].abs() - h).abs();
        assert!(off <= 0.011 * band.zero(), "{off:e} m from the crossing");
    }

    /// **A state not kept is read on the band by the value it stopped
    /// at.** At 3ε it is not kept, and undecided; at 20ε,
    /// past K·ε, it is a sign-certain miss carrying its margin. Red under
    /// `settle-keeps-in-band` (3ε kept) and `settle-certain-in-band` (3ε
    /// read sign-certain).
    #[test]
    fn a_state_not_kept_stands_on_its_residuals_arm() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let e = band.zero();
        let sys = Scripted::new(&[3.0 * e, 4.0 * e, 5.0 * e]);
        let in_band = newton_refine(&sys, sys.start(), MarchTol::of(band))
            .expect_err("a state at 3 eps is not kept");
        assert_eq!(in_band.stop, SettleStop::Cap, "{in_band:?}");
        assert!(near(in_band.residual, 3.0 * e), "{in_band:?}");
        assert!(
            matches!(*in_band.verdict, BandVerdict::Undecided(_)) && !in_band.certain(),
            "within K eps: undecided, {in_band:?}"
        );
        let sys = Scripted::new(&[20.0 * e, 30.0 * e, 40.0 * e]);
        let past = newton_refine(&sys, sys.start(), MarchTol::of(band)).unwrap_err();
        assert!(past.certain(), "past K eps: sign-certain, {past:?}");
        let message = SsiError::StepRefinementFailed {
            mode: StepperMode::Realized.name(),
            step_meters: 1.0,
            unsettled: in_band,
        }
        .to_string();
        assert!(
            message.contains("its settle spent its corrections at a residual of 3"),
            "the refusal names its stop and value: {message}"
        );
    }

    /// **A residual is read on the band as how far it falls short.** At
    /// a tolerance decoupled below the band's, a residual of 0.5ε is not
    /// kept and reads Zero; 3ε, within K·ε, reads undecided; 20ε, past
    /// it, reads sign-certain with the margin −20ε; a residual that is
    /// not a number reads undecided, poisoned. Red under
    /// `settle-certain-in-band` (3ε read sign-certain).
    #[test]
    fn a_residual_reads_on_the_band_as_its_shortfall() {
        use crate::recourse::Refused;
        use geom_core::MarginDiag;
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let e = band.zero();
        let tol = MarchTol::decoupled(0.1 * e, band).unwrap();
        let read = |r: f64| *tol.unsettled(r, SettleStop::Cap).verdict;
        assert!(
            matches!(read(0.5 * e), BandVerdict::Refused(Refused::Zero(_))),
            "within eps: Zero, {:?}",
            read(0.5 * e)
        );
        assert!(
            matches!(read(3.0 * e), BandVerdict::Undecided(_)),
            "within K eps: undecided, {:?}",
            read(3.0 * e)
        );
        match read(20.0 * e) {
            BandVerdict::Refused(Refused::Negative { margin }) => {
                assert_eq!(
                    margin,
                    MarginDiag::value(-20.0 * e),
                    "the margin is −20 eps"
                );
            }
            other => panic!("past K eps: sign-certain, {other:?}"),
        }
        match read(f64::NAN) {
            BandVerdict::Undecided(cause) => {
                assert!(cause.margin.is_invalid(), "poisoned: {cause:?}");
            }
            other => panic!("not a number: undecided, {other:?}"),
        }
    }

    /// **The keep stands at ε, not past it.** Iterates read 3ε, 1.05ε,
    /// 2ε, 3ε: the lowest, 1.05ε, is past ε and not kept, and reads
    /// undecided (within K·ε); the same script through 0.95ε is kept.
    /// Red under a keep at any multiple of ε above 1.05 (the reviews'
    /// `keep-2eps`, `r-keep-1.5`, `keep-1.1eps`). At the run's band.
    #[test]
    fn a_state_just_past_eps_is_not_kept() {
        let band = run_band();
        let e = band.zero();
        let sys = Scripted::new(&[3.0 * e, -1.05 * e, 2.0 * e, -3.0 * e]);
        let stopped = newton_refine(&sys, sys.start(), MarchTol::of(band))
            .expect_err("1.05 eps is past the tolerance");
        assert!(near(stopped.residual, 1.05 * e), "{stopped:?}");
        assert!(!stopped.certain(), "within K eps: {stopped:?}");
        let sys = Scripted::new(&[3.0 * e, -0.95 * e, 2.0 * e, -3.0 * e]);
        assert!(
            newton_refine(&sys, sys.start(), MarchTol::of(band)).is_ok(),
            "0.95 eps is within it"
        );
    }

    /// **The arm turns at K·ε.** Stopped at 0.95·K·ε a state is
    /// undecided; at 1.05·K·ε it is sign-certain, K the run's. Red under
    /// an arm that turns anywhere short of 0.95·K·ε (the reviews'
    /// `certain-past-5eps`, `r-arm-1.9`). At the run's band.
    #[test]
    fn the_refusals_arm_turns_at_k_eps() {
        let band = run_band();
        let e = band.zero();
        let k = band.escalate() / e;
        for (r, certain) in [(0.95 * k, false), (1.05 * k, true)] {
            let sys = Scripted::new(&[r, r + 1.0, r + 2.0].map(|v| v * e));
            let stopped = newton_refine(&sys, sys.start(), MarchTol::of(band)).unwrap_err();
            assert_eq!(stopped.certain(), certain, "{r} eps: {stopped:?}");
        }
    }

    /// **A cliff**: the locus is the part of the plane `z = 0` with
    /// `x ≤ at`. The residual is `(g(x), z)`
    /// with `g` zero up to `at` and `past` beyond it; a correction moves
    /// `y` and `z` and never `x`, so a state up to `at` settles at once
    /// and one past it stops at `past`.
    struct Cliff {
        at: f64,
        past: f64,
    }

    impl LocalSystem<2, 3> for Cliff {
        fn residual(&self, x: &[f64; 3]) -> [f64; 2] {
            [if x[0] <= self.at { 0.0 } else { self.past }, x[2]]
        }
        fn jacobian(&self, _x: &[f64; 3]) -> [[f64; 3]; 2] {
            [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        }
        fn rhs2(&self, _x: &[f64; 3], _d1: &[f64; 3]) -> [f64; 2] {
            [0.0; 2]
        }
        fn rhs3(&self, _x: &[f64; 3], _d1: &[f64; 3], _d2: &[f64; 3]) -> [f64; 2] {
            [0.0; 2]
        }
        fn point(&self, x: &[f64; 3]) -> Point3<f64> {
            Point3::from_array(*x)
        }
        fn coordinate_scale(&self, _x: &[f64; 3]) -> [f64; 3] {
            [1.0; 3]
        }
        fn tangent_speed(&self, _x: &[f64; 3], _d: &[f64; 3]) -> f64 {
            1.0
        }
        fn carrier_jet(
            &self,
            _x: &[f64; 3],
            d1: &[f64; 3],
            _d2: &[f64; 3],
            _d3: &[f64; 3],
        ) -> [Vec3<f64>; 3] {
            [Vec3::from_array(*d1), Vec3::zero(), Vec3::zero()]
        }
    }

    /// **The crossing's bisection reads a failed settle as outside only where the
    /// point it settled from is outside, and the failure is sign-certain.**
    /// Bisecting from `x = 0` (settles) to `x = 1` over a cliff at `x = 0.3`,
    /// off every midpoint, in a region that ends there: the first midpoint, ½,
    /// lies past the cliff, and a settle there that stops at 2K·ε (past K·ε)
    /// is read as outside, so the bracket's high end comes down and narrows
    /// onto the cliff, and the end pushed lies within a bisection below it. A
    /// settle that stops halfway from ε to K·ε is no fact either way, and the
    /// bisection refuses on it, pushing nothing. In a region that goes on past
    /// the cliff the 2K·ε is no fact about where the region ends, and refuses
    /// too. At the run's band. Red where any failed settle is read as
    /// outside, where an undecided one is, where a certain one past the region
    /// refuses or is read as inside, and under `ball-miss-is-outside`.
    #[test]
    fn the_crossings_bisection_reads_a_failed_settle_as_outside_only_past_the_region() {
        const CLIFF: f64 = 0.3;
        let band = run_band();
        let e = band.zero();
        let k = band.escalate() / e;
        let ctx = unit_ctx(band);
        let bisect = |past: f64, ends: f64| {
            let mut states = vec![[0.0, 0.0, 0.0]];
            let sys = Cliff { at: CLIFF, past };
            let r = push_boundary(
                &sys,
                &mut states,
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                &ctx,
                |x| x[0] <= ends,
            );
            (r, states)
        };
        let (r, states) = bisect(2.0 * k * e, CLIFF);
        assert!(r.is_ok(), "a sign-certain miss is outside: {r:?}");
        assert_eq!(states.len(), 2, "the end is pushed: {states:?}");
        let x = states[1][0];
        let step = 0.5_f64.powi(i32::try_from(SSI_CROSSING_BISECTIONS).unwrap());
        assert!(
            x <= CLIFF && CLIFF - x <= step,
            "the bracket narrows onto the cliff: {x:e}"
        );
        let (r, states) = bisect(0.5 * (1.0 + k) * e, CLIFF);
        assert!(
            matches!(
                r,
                Err(SsiError::StepRefinementFailed { ref unsettled, .. }) if !unsettled.certain()
            ),
            "an undecided settle refuses: {r:?}"
        );
        assert_eq!(states.len(), 1, "and pushes no state: {states:?}");
        // The bracket's far end lies past the domain, and the point that
        // failed, at a half, does not.
        let (r, states) = bisect(2.0 * k * e, 0.6);
        assert!(
            matches!(
                r,
                Err(SsiError::StepRefinementFailed { ref unsettled, .. }) if unsettled.certain()
            ),
            "a miss inside the domain refuses: {r:?}"
        );
        assert_eq!(states.len(), 1, "and pushes no state: {states:?}");
    }

    /// **A seed is read inside the region where it settles, before it is
    /// marched.** The locus is the `x` axis, and the seed `(0, ½, 0)`
    /// settles to the origin, whose margin inside the ball is placed on
    /// each side of the band's edges. A margin below zero is no branch,
    /// naming it, and any other is marched: no margin escalates.
    #[test]
    fn a_seed_that_settles_outside_the_region_is_no_branch() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        let run = |margin: f64| {
            let ball = crate::ExtentBall::fixture(Point3::new(0.0, 0.25, 0.0), 0.25 + margin);
            march(
                &sys,
                &BallExit(ball.into()),
                [0.0, 0.5, 0.0],
                unit_ctx(band),
                StepperMode::Realized,
                1.0,
                band,
            )
        };
        for outside in [-0.1, -5.0e-9, -5.0e-10] {
            match run(outside) {
                Err(SsiError::SeedOffDomain { margin, .. }) => assert!(
                    (margin - outside).abs() < 1.0e-15,
                    "{outside:e}: the margin it names, {margin:e}"
                ),
                other => panic!("{outside:e}: expected no branch, got {other:?}"),
            }
        }
        for inside in [5.0e-10, 5.0e-9, 0.1] {
            let t = run(inside).unwrap_or_else(|e| panic!("{inside:e}: marched: {e}"));
            assert_eq!(t.states[0], [0.0; 3], "{inside:e}: the settled seed");
        }
    }

    /// **A branch ends at the region's sphere wherever a step lands.** The
    /// idealized stepper walks the `x` axis a thousandth at a time, and
    /// the ball's radius is placed so the tenth state lands definitely
    /// inside or outside it, or either side of it in the band's zero or
    /// its escalation zone, which the next step crosses. Every march ends with a cut on the sphere, to
    /// the bisection's reach of it, and a state beside the crossing gives
    /// way to it.
    #[test]
    fn a_branch_ends_at_the_regions_sphere_wherever_a_step_lands() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        for off in [-3.0e-4, -5.0e-9, -5.0e-10, 0.0, 5.0e-10, 5.0e-9, 3.0e-4] {
            let r = 0.01 + off;
            let t = march(
                &sys,
                &BallExit(crate::ExtentBall::fixture(Point3::origin(), r).into()),
                [0.0; 3],
                unit_ctx(band),
                StepperMode::Idealized,
                1.0,
                band,
            )
            .unwrap_or_else(|e| panic!("the sphere {off:e} past the tenth state: {e}"));
            assert_eq!(t.end, super::SpaceEnd::Cut(()), "{off:e}");
            let [.., before, last] = t.states.as_slice() else {
                panic!("{off:e}: {:?}", t.states)
            };
            assert!((last[0] - r).abs() < 1.0e-12, "{off:e}: ends at {last:?}");
            assert!(last[0] - before[0] > 4.0e-4, "{off:e}: a short last chord");
        }
    }

    /// **A state just short of the sphere steps over it.** The locus is
    /// the `x` axis, marched outward from each side of the band's edges
    /// inside the unit ball. The step is the straight locus's own, not
    /// what is left inside, which the band would refuse.
    #[test]
    fn a_state_just_short_of_the_sphere_steps_over_it() {
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let sys = FixedSpeedR3::at_speed(1.0);
        for short in [5.0e-10, 5.0e-9, 5.0e-8] {
            let t = march(
                &sys,
                &unit_ball(),
                [1.0 - short, 0.0, 0.0],
                unit_ctx(band),
                StepperMode::Realized,
                1.0,
                band,
            )
            .unwrap_or_else(|e| panic!("{short:e} short: {e}"));
            assert_eq!(t.end, super::SpaceEnd::Cut(()), "{short:e}");
        }
    }

    /// **A seed on the locus that settles over a side is marched from where
    /// it stands.** The wall is the unit square of its own chart, and the
    /// locus passes a seed on its side, or at its corner, by half an ε on the
    /// far side of it, slanting: settled, the seed is outside. Where the locus
    /// passes on the near side, the seed is marched from where it settles, and
    /// where it passes by two ε, there is no branch. A locus that passes a
    /// corner outside both of its sides has less than two ε of the square
    /// beside it: that is refused as no step, either way.
    ///
    /// Red against: the settled state read alone (no branch), the seed taken
    /// wherever it is on the locus, and the seed taken off it.
    #[test]
    fn a_seed_on_the_locus_that_settles_over_a_side_is_marched_where_it_stands() {
        use super::{RectExit, TraceDecision};
        use crate::ssi::system::ImplicitChartR2;
        use geom::{NurbsSurface, Surface};
        use geom_core::spline::KnotVector;

        let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
        let control = control.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let wall = NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap();
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        // The march's first state from `seed`, the locus `off` from it along
        // `way`.
        let start = |seed: [f64; 2], way: [f64; 2], off: f64, ahead: f64| {
            let normal = Vec3::new(way[0], way[1], 0.0).normalize();
            let at = Point3::new(seed[0], seed[1], 0.0) + normal * off;
            let along = Vec3::unit_z();
            let level = Surface::Plane {
                frame: geom::Frame::new(at, normal, along),
            };
            let sys = ImplicitChartR2::new(&level, &wall);
            let ctx = MarchContext::<2> {
                domain: [[0.0, 1.0]; 2],
                extent: 1.0,
                tol: MarchTol::of(band),
                max_steps: 4096,
                spent: Default::default(),
            };
            let mode = StepperMode::Realized;
            let exit = RectExit::chart_with(&[]);
            march(&sys, &exit, seed, ctx, mode, ahead, band).map(|t| t.states[0])
        };
        let no_step = |read: Result<[f64; 2], SsiError>| {
            assert!(
                matches!(
                    read,
                    Err(SsiError::Escalated {
                        decision: TraceDecision::StepProgress,
                        ..
                    })
                ),
                "no step out of the square: {read:?}"
            );
        };
        for (seed, out, inward) in [
            ([0.0, 0.5], [-1.0, 0.7], 1.0),
            ([1.0, 0.5], [1.0, 0.7], 1.0),
            ([0.5, 0.0], [0.7, -1.0], 1.0),
            ([0.5, 1.0], [0.7, 1.0], -1.0),
        ] {
            assert_eq!(start(seed, out, 5.0e-10, inward).unwrap(), seed);
            no_step(start(seed, out, 5.0e-10, -inward));
            let kept = start(seed, out, -5.0e-10, inward).unwrap();
            assert!(
                kept != seed && kept.iter().all(|x| (0.0..=1.0).contains(x)),
                "settled at {kept:?}"
            );
            let off = start(seed, out, 2.0e-9, inward);
            assert!(
                matches!(off, Err(SsiError::SeedOffDomain { .. })),
                "two ε off: {off:?}"
            );
        }
        // At a corner, past the one side or the other, and past both.
        let corner = [0.0; 2];
        for off in [5.0e-10, -5.0e-10] {
            assert_eq!(start(corner, [0.3, -1.0], off, 1.0).unwrap(), corner);
        }
        for ahead in [1.0, -1.0] {
            no_step(start(corner, [-1.0, -0.7], 5.0e-10, ahead));
        }
    }

    /// **A rung is named from a quarter of the steps**, on either side
    /// of the line, for each rung; the cap named is the one that held
    /// the most of the capped steps, a tie going to the earlier in
    /// [`super::StepCap::ALL`].
    #[test]
    fn a_rung_is_named_from_a_quarter_of_the_steps() {
        use super::{StepBound, StepCap};
        let idealized = |n: usize| [0, n];
        for (curvature, want) in [
            (0, StepBound::Cap(StepCap::Idealized)),
            (4, StepBound::Cap(StepCap::Idealized)),
            (5, StepBound::Both(StepCap::Idealized)),
            (15, StepBound::Both(StepCap::Idealized)),
            (16, StepBound::Curvature),
            (20, StepBound::Curvature),
        ] {
            assert_eq!(
                StepBound::of(curvature, idealized(20 - curvature), 20),
                want,
                "{curvature} of 20"
            );
        }
        for (caps, want) in [
            ([5, 3], StepCap::Diagonal),
            ([3, 5], StepCap::Idealized),
            ([4, 4], StepCap::Diagonal),
        ] {
            assert_eq!(StepBound::of(0, caps, 8), StepBound::Cap(want), "{caps:?}");
        }
    }

    /// **The step rungs read the carrier's curvature, not the state
    /// curve's.** The plane `y = −1/8` cuts the dome
    /// `y = −4·s(1−s)·t(1−t)`, a quadratic 3×3 net whose chart stretches
    /// threefold across `s` (`x = (s + s²)/2`, `z = t`), in a loop traced
    /// on the 1×2 system with the plane as its partner, whose state curve
    /// is the wall's pcurve, bending in its chart unlike the carrier. At
    /// ε = 1e-9 the fit rung `(24·δ·ε/κ³)^¼` at the carrier's own
    /// curvature κ, read here off the circle through three consecutive
    /// marched points rather than off the stepper, bounds every chord
    /// (none past it by 5%; the last, which closes the loop onto its
    /// seed, is the closure's) and holds at least nine in ten within 5%
    /// (measured 993 of 1051: the rest are halved by the residual test
    /// near the seed). The loop takes about 1112 steps. A rung read on
    /// the state curve moves the chords off it: 405 chords past it, 155
    /// within 5%, measured.
    #[test]
    fn the_fit_rung_reads_the_carriers_curvature_on_a_curved_wall() {
        use super::{RectEnd, RectExit, SSI_STEP_DEVIATION};
        use crate::ssi::system::ImplicitChartR2;
        use geom::{NurbsSurface, Surface};
        use geom_core::spline::KnotVector;

        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, f64::from(n % 3));
                let y = if n == 4 { -1.0 } else { 0.0 };
                // `x = (s + s²)/2`: the chart stretches threefold across
                // `s`, so the wall's pcurve bends unlike the carrier.
                Point3::new([0.0, 0.25, 1.0][i as usize], y, j / 2.0)
            })
            .collect();
        let wall = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap();
        let level = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.5, -0.125, 0.5),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let sys = ImplicitChartR2::new(&level, &wall);
        let eps = 1.0e-9;
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let ctx = MarchContext::<2> {
            domain: [[0.0, 1.0], [0.0, 1.0]],
            extent: 1.0,
            tol: MarchTol::of(band),
            max_steps: 4096,
            spent: Default::default(),
        };
        // On the loop at t = ½: s(1 − s) = ⅛.
        let s = 0.5 * (1.0 - std::f64::consts::FRAC_1_SQRT_2);
        let seed = [s, 0.5];
        let trace = march(
            &sys,
            &RectExit::chart_with(&[]),
            seed,
            ctx,
            StepperMode::Realized,
            1.0,
            band,
        )
        .unwrap();
        assert!(
            matches!(trace.end, RectEnd::Closed),
            "the level cut is a loop"
        );
        let p: Vec<Vec3<f64>> = trace
            .states
            .iter()
            .map(|x| sys.point(x) - Point3::origin())
            .collect();
        let target = 24.0 * SSI_STEP_DEVIATION * eps;
        // The last chord closes the loop onto the seed, a step the
        // closure ends, not one the rung sized.
        let mut held = 0usize;
        let chords = 1..p.len() - 2;
        let count = chords.len();
        for i in chords {
            let (a, b) = (p[i] - p[i - 1], p[i + 1] - p[i - 1]);
            let kappa = 2.0 * a.cross(b).norm() / (a.norm() * b.norm() * (b - a).norm());
            let chord = (p[i + 1] - p[i]).norm();
            let rung = (target / (kappa * kappa * kappa)).sqrt().sqrt();
            assert!(
                chord / rung < 1.05,
                "step {i}: chord {chord:e} m past the fit rung {rung:e} m at κ = {kappa:.3}/m"
            );
            if (chord / rung - 1.0).abs() < 0.05 {
                held += 1;
            }
        }
        assert!(
            10 * held >= 9 * count,
            "the fit rung holds {held} of {count} chords"
        );
        assert!(
            (1080..1140).contains(&trace.steps),
            "the loop takes {} steps",
            trace.steps
        );
    }

    /// The `x` axis, the locus `y = 0`, `z = 0` ([`GraphR3`]).
    fn straight(_x: f64) -> [f64; 3] {
        [0.0; 3]
    }

    /// The cube the node rows march into: about `(½, 0, 0)` on the `x`
    /// axis, `0.05` across each way.
    fn node() -> super::NodeCube {
        super::NodeCube {
            point: Point3::new(0.5, 0.0, 0.0),
            half: 0.05,
            guard: 0.05,
            listed: true,
        }
    }

    /// **A seed settled inside a node's cube is refused, naming the
    /// node and how deep in it the seed stands**, and one outside every
    /// cube is the inner exit's: the march takes no step in a cube, so
    /// a seed there is a component it cannot follow, which no caller
    /// may read as no branch ([`SsiError::SeedInNode`]). A seed past
    /// the cube but in its guard is refused too: red under the seed read
    /// against the march's cube alone.
    #[test]
    fn a_seed_in_a_nodes_cube_is_refused_naming_the_node() {
        use super::{Exit, NodeExit};
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let ctx = unit_ctx(band);
        let sys = GraphR3(straight);
        let nodes = [node()];
        let exit = NodeExit {
            inner: &unit_ball(),
            nodes: &nodes,
        };
        let mode = StepperMode::Realized;
        match exit.seed(&sys, &[0.52, 0.0, 0.0], &ctx, mode, band) {
            Err(SsiError::SeedInNode { node: 0, depth, .. }) => {
                assert!(
                    (depth - 0.03).abs() < 1e-15,
                    "the seed stands {depth:e} m in"
                );
            }
            other => panic!("a seed in the cube: {other:?}"),
        }
        assert!(exit.seed(&sys, &[0.0; 3], &ctx, mode, band).is_ok());
        // The guard wider than the march's cube: a seed outside the cube
        // and inside the guard, which the certificate's cube may hold, is
        // refused all the same, its depth read against the guard.
        let narrow = [super::NodeCube {
            half: 0.01,
            ..node()
        }];
        let exit = NodeExit {
            inner: &unit_ball(),
            nodes: &narrow,
        };
        match exit.seed(&sys, &[0.52, 0.0, 0.0], &ctx, mode, band) {
            Err(SsiError::SeedInNode { node: 0, depth, .. }) => {
                assert!(
                    (depth - 0.03).abs() < 1e-15,
                    "the seed stands {depth:e} m in"
                );
            }
            other => panic!("a seed past the cube in its guard: {other:?}"),
        }
    }

    /// **A march into a node's cube ends at the node, on the cube's
    /// face, then settles toward the node, each sample about half the
    /// last one's distance from it, then the node itself**
    /// ([`super::NodeExit`]): the arc is carried on to the node, so the
    /// fit's last span is short.
    #[test]
    fn a_march_into_a_nodes_cube_ends_at_the_node_settling_toward_it() {
        use super::{NodeExit, SpaceEnd};
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let ctx = unit_ctx(band);
        let sys = GraphR3(straight);
        // A cube on each side of the start, whichever way it leaves.
        let back = super::NodeCube {
            point: Point3::new(-0.5, 0.0, 0.0),
            ..node()
        };
        let nodes = [node(), back];
        let exit = NodeExit {
            inner: &unit_ball(),
            nodes: &nodes,
        };
        let trace = march(&sys, &exit, [0.0; 3], ctx, StepperMode::Realized, 1.0, band).unwrap();
        let SpaceEnd::Node(k) = trace.end else {
            panic!("the march ends at {:?}", trace.end);
        };
        let (centre, half) = (nodes[k].point.to_array(), nodes[k].half);
        let from = |x: &[f64; 3]| (0..3).map(|k| (x[k] - centre[k]).abs()).fold(0.0, f64::max);
        let entry = trace
            .states
            .iter()
            .position(|x| from(x) <= half * (1.0 + 1e-9))
            .unwrap();
        assert!(
            (from(&trace.states[entry]) - half).abs() < 1e-9,
            "the march enters at the cube's face: {:?}",
            trace.states[entry]
        );
        let settled = &trace.states[entry..];
        assert_eq!(settled.last(), Some(&centre), "the trace ends at the node");
        let samples = &settled[..settled.len() - 1];
        assert!(
            samples.len() > 8,
            "{} samples settle toward the node",
            samples.len()
        );
        for w in samples.windows(2) {
            let (d0, d1) = (from(&w[0]), from(&w[1]));
            assert!(
                d1 > 0.25 * d0 && d1 < 0.75 * d0,
                "a settle from {d0:e} to {d1:e}"
            );
        }
        let floor = super::NODE_SETTLE_FLOOR_R3 * ctx.tol.meters();
        assert!(from(samples.last().unwrap()) <= floor);
    }

    /// **A predicted step whose chord meets a node's cube ends at the
    /// node**, before it is settled: near a cone's apex the cone's gradient
    /// vanishes, and Newton may fail, or leave the cube, where the march
    /// ends anyway. A step whose chord meets no cube is marched on.
    #[test]
    fn a_step_predicted_into_a_nodes_cube_ends_at_the_node() {
        use super::{Exit, NodeExit, SpaceEnd};
        let band = Band::new(1.0e-9, 1.0e-8).unwrap();
        let ctx = unit_ctx(band);
        let sys = GraphR3(straight);
        let nodes = [node()];
        let exit = NodeExit {
            inner: &unit_ball(),
            nodes: &nodes,
        };
        let inside = [0.4, 0.0, 0.0];
        let mut states = vec![inside];
        let end = exit.enters(&sys, &mut states, inside, [0.6, 0.01, 0.0], &ctx, band);
        assert_eq!(end.unwrap(), Some(SpaceEnd::Node(0)));
        assert_eq!(states.last(), Some(&node().point.to_array()));
        let mut states = vec![inside];
        let end = exit.enters(&sys, &mut states, inside, [0.4, 0.5, 0.0], &ctx, band);
        assert_eq!(end.unwrap(), None);
        assert_eq!(states, vec![inside]);
    }

    /// A sample whose margin is `Zero` or in the band is within a step of
    /// the seed, one farther off is not, and a poisoned margin escalates.
    #[test]
    fn a_sample_in_the_band_is_within_a_step() {
        let band = Band::new(1.0e-6, 1.0e-5).unwrap();
        for (margin, back) in [
            (1.0e-3, true),
            (0.0, true),
            (5.0e-6, true),
            (-4.5e-6, true),
            (-1.0e-3, false),
        ] {
            assert_eq!(
                super::nearby(margin, band).unwrap(),
                back,
                "a margin of {margin:e}"
            );
        }
        assert!(
            matches!(
                super::nearby(f64::NAN, band),
                Err(SsiError::Escalated {
                    decision: TraceDecision::ClosureReturn,
                    ..
                })
            ),
            "a poisoned margin escalates"
        );
    }
}
