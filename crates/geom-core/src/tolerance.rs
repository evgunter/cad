//! The single global [`Tolerance`] value (D4 ¶1 in `docs/DESIGN.md`, as
//! revised 2026-07-16).
//!
//! One tolerance ε per run, shared by all bodies, never loosened mid-run —
//! per-model tolerances are deliberately rejected (any two bodies must be
//! boolean-combinable). D4 leaves "compile-time constant vs.
//! once-initialized" open as an implementation detail; this module chooses
//! **once-initialized** (a [`std::sync::OnceLock`]), which is what lets the
//! test suite run at several ε values (the multi-ε CI matrix) with zero
//! test-code cooperation.
//!
//! The value lives in that lock and never leaves it. What travels is
//! [`Tol`], a zero-sized witness that the lock is committed — see its
//! docs for why the parameter carries evidence rather than the number,
//! and `scripts/gates/witness-not-ambient.sh` for the half of that
//! discipline the type system cannot enforce.
//!
//! # One number, not two
//!
//! There is exactly one global tolerance: the linear ε. There is
//! deliberately **no** second global angular tolerance εₐ (D4 ¶1 as
//! revised 2026-07-16). An angle only acquires meaning through the
//! displacement d = r·θ it induces at some lever arm r, so a fixed εₐ
//! would silently privilege the hidden length scale ε/εₐ. Angular
//! thresholds are therefore never global — each predicate derives its own
//! as θ = ε/r, with the lever arm r named at the call site (see
//! `Band::angular_at` in `crate::predicate`). This module owns only ε.
//!
//! # Initialization protocol
//!
//! **A tolerance the kernel refuses stops the run, and is never replaced
//! by another.** Every door below admits only a run (ε, K) whose headroom
//! `(K − 1)·ε` covers the [`ADMISSION_FLOOR`] the
//! [session box](SESSION_BOX_EXTENT) sets ([`admissible`]); it refuses any
//! other typed, and commits nothing when it refuses. A value stated
//! outright (`init`, or a document's ε) comes before the environment's:
//! where one is committed first the variable it stands for is not read,
//! so whatever that variable holds is neither checked nor refused. `init`
//! states both numbers. A document states ε alone, so [`ENV_K`] is still
//! read, and can refuse it.
//!
//! - [`Tolerance::init`] installs an explicit value, exactly once, with
//!   typed errors ([`ToleranceError`]) for invalid values or double
//!   initialization. There is no API to change the value afterwards —
//!   "never loosened mid-run" is structural.
//! - [`Tol::try_witness`] is a program's door. On first use without a
//!   prior `init` it commits the environment's tolerance ([`ENV_EPS`],
//!   [`ENV_K`]): a variable that is set and admissible gives the value,
//!   an unset one means the compiled default, and one that holds anything
//!   else is a [`ToleranceEnvError`] naming it, which ends the program.
//! - `Tol::witness` is a test's door, compiled for tests alone (the
//!   `test-support` feature). It is the same call, and stops the test
//!   with the error's text where the environment is refused.
//! - [`Tolerance::init_document_eps`] commits a LOADED DOCUMENT's
//!   recorded ε, at the environment's K. It outranks [`ENV_EPS`] by being
//!   the first toucher of the lock — the env channel is process *bootstrap*, a
//!   document *states* its ε — and a disagreement with an
//!   already-committed value is the persistence layer's
//!   `ToleranceConflict` refusal, which commits nothing.
//!
//! # ε provenance (ruled 2026-08-19)
//!
//! ε is a **declared run parameter**, not an implementation detail: the
//! model is a pure function of (parameter vector, ε). The `OnceLock` is
//! what makes "one ε per process" structural rather than documentary,
//! and it is kept for that reason. (That ruling's other half, *"do not
//! thread ε"*, was reversed on 2026-08-21 once the parameter could be a
//! witness rather than a value; the lock it defended is untouched by
//! that reversal.)
//!
//! What the lock lacked was a way to say *where the committed value
//! came from*, which is why a stale `CAD_TOLERANCE_EPS` in a shell could
//! change what "coincident" means with no output line saying so
//! (issues #415, #497).
//!
//! [`EpsilonSource`] closes that: every commitment path records its
//! channel, [`Tolerance::eps_source`] reads it back, and
//! [`Tolerance::report`] / [`Tolerance::committed_report`] render the
//! committed value and its provenance as one line for a run to
//! print. **This is a channel, not a decision**: no ranking, no refusal,
//! and no predicate branches on it, and nothing in the kernel reads
//! `eps_source` at all.

use core::fmt;
use std::sync::OnceLock;

use crate::running::UNIT_ROUNDOFF;

/// Environment variable consulted for ε when a run commits its
/// environment's tolerance
/// (name fixed by CI's multi-ε matrix; M0 L3).
pub const ENV_EPS: &str = "CAD_TOLERANCE_EPS";

/// Compiled default for ε: 1e-9 m (ratified, D4 ¶1) — micron-to-kilometer
/// coverage with ~4 orders of f64 headroom at km scale.
pub const DEFAULT_EPS: f64 = 1e-9;

/// **The session box** (D4 ¶4), in metres: no coordinate of a model is
/// larger in magnitude than this.
pub const SESSION_BOX_EXTENT: f64 = 1e3;

/// **The farthest the session box stands from a point `distance` from
/// the world's origin, from above**: the cube's far corner stands
/// `√3·E` from the origin, and the point no farther than `distance`
/// from it. The box read as a region about a point, for a reader with
/// no geometry nearer in hand.
///
/// A stated `f64` bound, rounded up. [`crate::Lever::session_box_from`] is
/// the same length as an arm, from a point held in `T`: it is computed in
/// `T`, whose enclosure carries its rounding, and is no `f64` bound.
#[must_use]
pub fn session_box_reach_from(distance: f64) -> f64 {
    // Each step rounded up: `3f64.sqrt()` is below `√3`, and a rounded
    // product or sum may fall below the real one.
    let corner = (3f64.sqrt().next_up() * SESSION_BOX_EXTENT).next_up();
    (corner + distance).next_up()
}

/// **The session box's diagonal**, `2√3` times the
/// [box](SESSION_BOX_EXTENT) (≈ 3,464 m): the farthest apart two in-box
/// points stand, and so the longest length a reading between them
/// carries.
pub const SESSION_BOX_DIAGONAL: f64 = 2.0 * 1.732_050_807_568_877_2 * SESSION_BOX_EXTENT;

/// **A posed reading's rounding budget, in unit roundoffs of its longest
/// length**. A posed reading (a straight run of sums, differences,
/// products and square roots of lengths and of pure numbers no larger
/// than one, dividing by nothing that can vanish) is held to stand
/// within this many unit roundoffs of its longest length of its exact
/// value. Today's means: 32, a chosen budget with room over what the
/// families' interval tests read (`tests/admission_families.rs`), not a
/// derived count.
pub const ROUNDING_BUDGET_UNITS: f64 = 32.0;

/// **The admission floor**: the [rounding budget](ROUNDING_BUDGET_UNITS)
/// at the session box's [diagonal](SESSION_BOX_DIAGONAL), today
/// `32 · u · D` (≈ 1.23e-11 m). A run is admitted only where its
/// headroom `(K − 1)·ε`, the room between "the same point" (within ε)
/// and "definitely apart" (beyond Kε), covers it ([`admissible`]), so no
/// posed reading between in-box points is decided on the wrong side of
/// the band. That comparison is the one statement about f64 rounding
/// (DESIGN `[simple.conditioned]`): no site charges it.
pub const ADMISSION_FLOOR: f64 = ROUNDING_BUDGET_UNITS * UNIT_ROUNDOFF * SESSION_BOX_DIAGONAL;

/// **A coordinate's spacing at the box's edge**: one unit roundoff of
/// the [session box](SESSION_BOX_EXTENT) (≈ 1.1e-13 m), the least
/// [`eps_min`] takes, whatever K: a distance below it is not one any
/// in-box coordinate can state.
pub const COORDINATE_FLOOR: f64 = UNIT_ROUNDOFF * SESSION_BOX_EXTENT;

/// **ε_min, the least ε a run at multiplier `k` admits**: the larger of
/// the [`ADMISSION_FLOOR`] over the headroom factor `k − 1` and a
/// coordinate's spacing at the box edge ([`COORDINATE_FLOOR`]). A smaller
/// K costs a larger least ε; past K ≈ 112 the coordinate spacing binds
/// and ε_min stops shrinking.
#[must_use]
pub fn eps_min(k: f64) -> f64 {
    (ADMISSION_FLOOR / (k - 1.0)).max(COORDINATE_FLOOR)
}

/// **ε_min at the default K** ([`eps_min`] of [`DEFAULT_K`],
/// ≈ 1.37e-12 m): the least ε a run at K = 10 admits. A run at another K
/// reads [`eps_min`] of its own.
pub const EPS_MIN: f64 = ADMISSION_FLOOR / (DEFAULT_K - 1.0);

/// **K's floor, itself not admitted** ([`k_clears_floor`]; DESIGN
/// `[verdicts]`). At a larger K, two pieces decided at least `K·ε` apart
/// cannot both lie within ε of one point, so a reading that names the
/// piece a point lies on has one answer. At this K they still tie.
pub const K_FLOOR: f64 = 2.0;

/// **Whether `k` may be a run's ambiguity multiplier** at some ε:
/// finite, and strictly above [`K_FLOOR`].
#[must_use]
pub fn k_clears_floor(k: f64) -> bool {
    k.is_finite() && k > K_FLOOR
}

/// **Whether `(eps, k)` may be a run's tolerance**: ε finite, K
/// [admissible](k_clears_floor), and `eps ≥ eps_min(k)` ([`eps_min`]), so
/// ε is positive and its headroom `(k − 1)·eps` covers the
/// [`ADMISSION_FLOOR`]. The one admission rule, asked by every door that
/// commits or records a tolerance, at the K in force.
#[must_use]
pub fn admissible(eps: f64, k: f64) -> bool {
    eps.is_finite() && k_clears_floor(k) && eps >= eps_min(k)
}

/// **The rounding reach of a run at `(eps, k)`**: the
/// [admission rule](admissible) read as a length,
/// `SESSION_BOX_DIAGONAL · (k − 1)·eps / ADMISSION_FLOOR`. It is the
/// longest length whose posed readings' rounding (the
/// [rounding budget](ROUNDING_BUDGET_UNITS) of it) still fits the run's
/// headroom `(k − 1)·eps`: a carrier's stored extent past the box whose
/// diagonal it is ([`stored_extent_bound`]) is refused where the session
/// box is asked of its piece, and a quotient whose lever on its
/// inputs passes it is not determined at ε even where its divisor is
/// definite (DESIGN `[placement.values]`; the geom-core README, "Float
/// rounding"). Where the headroom covers the floor the reach is at least
/// the diagonal: `eps ≥ ADMISSION_FLOOR/(k − 1)` is
/// `reach ≥ SESSION_BOX_DIAGONAL`, up to the rounding of the two
/// spellings at the boundary itself. The formula; a decision reads it
/// through [`Tolerance::rounding_reach`] (a run's, [`Tol::rounding_reach`];
/// a band's, [`crate::Band::rounding_reach`]), and no site states its own.
#[must_use]
pub fn rounding_reach(eps: f64, k: f64) -> f64 {
    SESSION_BOX_DIAGONAL * ((k - 1.0) * eps / ADMISSION_FLOOR)
}

/// **A tolerance's rounding reach, as a length** ([`rounding_reach`]): a
/// setting of the run, moved by no value of the document, so it enters a
/// scalar as a constant by its own type's door ([`Self::at`]; the crate
/// README, DL5.2) and is no bound. Built only from a [`Tolerance`]
/// or a [`crate::Band`].
///
/// ```compile_fail,E0423
/// let _ = geom_core::RoundingReach(1e6);
/// ```
///
/// ```
/// use geom_core::Tol;
/// let reach = Tol::try_witness()?.rounding_reach();
/// assert_eq!(reach.at::<f64>(), reach.get());
/// # Ok::<(), geom_core::ToleranceEnvError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct RoundingReach(f64);

impl RoundingReach {
    /// The reach at a band's `(ε, K)` ([`crate::Band::rounding_reach`]).
    pub(crate) fn of_band(band: crate::Band) -> Self {
        Self(rounding_reach(band.zero(), band.k()))
    }

    /// The reach in metres, for what decides or reports at `f64`.
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }

    /// The reach at the scalar `T`.
    #[must_use]
    pub fn at<T: crate::Real>(self) -> T {
        // from_f64: door — the rounding reach's one step: a RoundingReach, built only from a
        //   Tolerance or a Band
        T::from_f64(self.0)
    }
}

/// **The half-extent of the box a carrier's stored extent is asked
/// against** (the geom-core README, "Stored lengths"): the session box
/// scaled by the run's [`rounding_reach`] over its diagonal,
/// `SESSION_BOX_EXTENT · R / SESSION_BOX_DIAGONAL`, so its diagonal is
/// the reach and any two points in it, with radii inside it, stand
/// within the reach. At the least admitted ε it is the session box
/// itself, up to the rounding of the two spellings. The formula; a door
/// reads it at the `(ε, K)` of its band, and no site states its own.
#[must_use]
pub fn stored_extent_bound(eps: f64, k: f64) -> f64 {
    SESSION_BOX_EXTENT * ((k - 1.0) * eps / ADMISSION_FLOOR)
}

/// **The least tolerance whose [`stored_extent_bound`] holds `extent`**:
/// its inverse at `k`, `extent · ADMISSION_FLOOR / ((k − 1) ·
/// SESSION_BOX_EXTENT)`, and never below the run's own floor
/// [`eps_min`]. A refusal of a carrier's stored extent past the bound
/// names it, as a last resort: it is text, and decides nothing.
#[must_use]
pub fn eps_admitting_extent(extent: f64, k: f64) -> f64 {
    (extent * ADMISSION_FLOOR / ((k - 1.0) * SESSION_BOX_EXTENT)).max(eps_min(k))
}

/// **The K a document's `eps` runs at**: the committed run's K where
/// one is committed; else the environment's ([`ENV_K`]), or
/// [`DEFAULT_K`] where that is unset. Reads, never commits.
///
/// # Errors
///
/// The [`ToleranceEnvError`] of [`ENV_K`], where nothing is committed and
/// the variable holds what is no K, or a K that refuses an `eps` the
/// default K admits ([`ToleranceEnvErrorKind::NoHeadroom`]).
fn document_k(eps: f64) -> Result<f64, ToleranceEnvError> {
    match GLOBAL.get() {
        Some(g) => Ok(g.tolerance.k),
        None => env_k_for(&env_lookup, eps),
    }
}

/// **Whether `eps` may be the run's ε, at the K it runs at**
/// ([`admissible`]): for a door that records an ε, which so asks what
/// every commitment path asks.
#[must_use]
pub fn eps_admissible(eps: f64, tol: Tol) -> bool {
    admissible(eps, tol.get().k)
}

/// **What an admissible ε is, and why** — the one sentence every refusal
/// of an ε renders after its own head ("… is not admissible: {EpsFloor}"):
/// a finite length of at least [`eps_min`] of the K it was asked at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EpsFloor {
    /// The K the refused ε was asked at.
    pub k: f64,
}

impl fmt::Display for EpsFloor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a tolerance is a finite length of at least {:.2e} m at K = {}: the larger of the \
             rounding budget at the {SESSION_BOX_DIAGONAL:.0} m diagonal of the session box over \
             the headroom (K - 1) and a coordinate's spacing at its edge (D4 ¶4)",
            eps_min(self.k),
            self.k
        )
    }
}

/// Environment variable consulted for the ambiguity multiplier K,
/// as [`ENV_EPS`] is for ε.
pub const ENV_K: &str = "CAD_AMBIGUITY_K";

/// Compiled default for the ambiguity multiplier K = 10 (the ratified
/// M0 starting value; the M2 K report found no empirical pressure to
/// move it — `docs/K-REPORT.md`).
///
/// **The measurement behind that sentence is re-run on every build, and
/// gates** (issue #667's Q6 classification — a scheduled register, not
/// an excuse): `ci.yml`'s `k-lint (gate)` job runs
/// `scripts/k_probe_sweep.sh` over the Band-4 corpus and the demo tour
/// at ε ∈ {1e-6, 1e-9, the least ε}, then lints the fresh margin distribution
/// against the thresholds and baseline pinned in `tools/k-lint`
/// (provenance: `tools/k-lint/src/lib.rs`). A margin that starts
/// crowding a decision boundary the committed baseline says is empty
/// FAILS the run. So "no empirical pressure to move K" is not a dated
/// observation this constant inherited — it is a claim something
/// re-measures per merge, and the honest reading of a fired lint is
/// evidence about the distribution, never a cue to nudge geometry until
/// it goes quiet (`tools/k-lint`'s own failure text says so).
///
/// **How much of that lint actually moves when K moves** — settled here
/// because it is not obvious from the tree, and a register credited
/// wider than it reads is the defect #667 was hunting. `escalate` is
/// K·`zero`, so:
///
/// * rule (1) (in-band outcomes) tracks K at **all three** ε rows — the
///   band `(ε, Kε)` is the kernel's own, so moving K directly moves
///   which samples come back `indeterminate`;
/// * rule (2)-above is `min(10²·Kε, BASELINE_FLOOR_MARGIN)`, so it
///   tracks K only while the cap is inert. At ε = 1e-9 and 1e-12 it is
///   (the cap would need K ≥ 400 / K ≥ 4e5); **at ε = 1e-6 the cap
///   already binds at the ratified K = 10** and keeps binding for any
///   K ≥ 0.4, so that row says nothing about K at all;
/// * rules (3) and (4) key off `zero` = ε and `BASELINE_FLOOR_MARGIN`,
///   and do not read K; nor does rule (2)'s zero arm, which keys off
///   `zero` and is a tally that gates nothing.
///
/// So the register is real and gating, and it is narrower than "the
/// distribution K was chosen against": it is K-sensitive at three ε
/// rows through rule (1) and at two of them through rule (2).
pub const DEFAULT_K: f64 = 10.0;

/// The kernel's global tolerance (D4 ¶1, as revised 2026-07-16): one ε per
/// run, shared by all bodies, never loosened mid-run.
///
/// A `struct` with a single field rather than a bare newtype: the extra
/// wrapping is deliberate room to grow — future run-global tolerance
/// configuration (should the M0 experiments call for any) extends this
/// struct without changing every call site. Angular thresholds are **not**
/// a candidate field: they are derived per predicate from ε and a named
/// lever arm (θ = ε/r), never carried globally (see the [module
/// docs](self)).
///
/// `eps` is `f64` regardless of the scalar type `T` in use — it bounds
/// *residuals and margins*, which are plain numbers even when the geometry
/// is evaluated at intervals or dual numbers. Units are the kernel's fixed
/// internal units (D4 ¶4): meters.
///
/// A `Tolerance` value is valid when it is [`admissible`]: its headroom
/// `(k − 1)·eps` covers the [`ADMISSION_FLOOR`]. [`Tolerance::init`]
/// and the env path enforce this.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerance {
    /// Linear tolerance ε, in meters.
    pub eps: f64,
    /// The ambiguity multiplier K (dimensionless, above [`K_FLOOR`]): a
    /// band's `escalate` threshold is K times its `zero` threshold (K·ε for
    /// linear bands, K·(ε/r) for angular ones). One value per run,
    /// never changed after commitment — exactly ε's invariant (D4 ¶1).
    /// Configured like ε: [`Tolerance::init`] or the [`ENV_K`] env
    /// var, defaulting where that is unset to [`DEFAULT_K`] = 10 (Ev-directed
    /// at M2 PR 7; previously the hard `AMBIGUITY_K` const). Any
    /// [admissible K](k_clears_floor) is accepted whose headroom
    /// `(K − 1)·ε` covers the [`ADMISSION_FLOOR`] ([`admissible`]), so a
    /// smaller K costs a larger least ε ([`eps_min`]). Like ε, K
    /// is expected to become per-model persisted configuration with a
    /// recorded change operation in the document layer (the banked
    /// SetTolerance/change-ε principle extends to K) — future work,
    /// noted here only.
    pub k: f64,
}

/// Typed error from [`Tolerance::init`] and
/// [`Tolerance::init_document_eps`].
#[derive(Debug, Clone, PartialEq)]
pub enum ToleranceError {
    /// The attempted `Tolerance`'s `eps` is not finite and strictly
    /// positive.
    InvalidValue {
        /// The rejected value.
        value: f64,
        /// The K it was asked at.
        k: f64,
    },
    /// The attempted `Tolerance`'s `eps` is finite and positive but
    /// below [`eps_min`] of its `k`.
    BelowFloor {
        /// The rejected value.
        value: f64,
        /// The K it was asked at.
        k: f64,
    },
    /// The attempted `Tolerance`'s `k` is not [`k_clears_floor`]: not
    /// finite, or at or below [`K_FLOOR`].
    InvalidK {
        /// The rejected value.
        value: f64,
    },
    /// The global tolerance was already initialized (by an earlier `init`
    /// or by [`Tol::try_witness`]) and cannot change mid-run.
    AlreadyInitialized {
        /// The tolerance the run is already committed to.
        current: Tolerance,
        /// The value this rejected `init` call attempted to install.
        attempted: Tolerance,
    },
    /// A document's ε has no K to run at: the environment's is refused.
    Env(ToleranceEnvError),
}

impl fmt::Display for ToleranceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidValue { value, k } => write!(
                f,
                "invalid tolerance: eps = {value:e} is not admissible: {}",
                EpsFloor { k: *k }
            ),
            Self::BelowFloor { value, k } => write!(
                f,
                "invalid tolerance: eps = {value:e} m is not admissible: {}",
                EpsFloor { k: *k }
            ),
            Self::InvalidK { value } => write!(
                f,
                "invalid tolerance: k = {value:e} (must be finite and > {K_FLOOR})"
            ),
            Self::AlreadyInitialized { current, attempted } => write!(
                f,
                "tolerance already initialized to eps = {:e}, k = {}; attempted \
                 eps = {:e}, k = {} — one value per run (D4)",
                current.eps, current.k, attempted.eps, attempted.k
            ),
            Self::Env(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for ToleranceError {}

/// Why a tolerance environment variable was rejected.
#[derive(Debug, Clone, PartialEq)]
pub enum ToleranceEnvErrorKind {
    /// The value did not parse as an `f64` at all.
    Unparsable,
    /// The value parsed but is not finite and strictly positive.
    Invalid {
        /// The parsed (rejected) value.
        value: f64,
    },
    /// The value is an ε that parsed, finite and positive, but below
    /// [`eps_min`] of the run's K.
    BelowFloor {
        /// The parsed (rejected) value.
        value: f64,
    },
    /// The value is an [admissible K](k_clears_floor) whose headroom
    /// `(K − 1)·ε` does not cover the [`ADMISSION_FLOOR`] at the run's
    /// `eps`.
    NoHeadroom {
        /// The parsed (rejected) K.
        value: f64,
        /// The ε it left no headroom at.
        eps: f64,
    },
}

/// A tolerance environment variable the kernel refuses. The run it was
/// set for commits nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct ToleranceEnvError {
    /// The environment variable that was refused.
    pub var: &'static str,
    /// Its raw string value (non-Unicode values appear lossily).
    pub raw: String,
    /// Why it was refused.
    pub kind: ToleranceEnvErrorKind,
    /// What ε is admitted at the K in force, or `None` where the variable
    /// is [`ENV_K`] and holds no K.
    pub floor: Option<EpsFloor>,
}

impl fmt::Display for ToleranceEnvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "tolerance env var {} = {}",
            self.var,
            crate::prose::Quoted(&self.raw)
        )?;
        match &self.kind {
            ToleranceEnvErrorKind::Unparsable => {
                write!(f, " does not parse as a number: ")?;
            }
            ToleranceEnvErrorKind::Invalid { value }
            | ToleranceEnvErrorKind::BelowFloor { value } => {
                let unit = if self.var == ENV_EPS { " m" } else { "" };
                write!(f, " (= {value:e}{unit}) is not admissible: ")?;
            }
            ToleranceEnvErrorKind::NoHeadroom { eps, .. } => {
                write!(f, " leaves eps = {eps:e} m below its least: ")?;
            }
        }
        match self.floor {
            Some(floor) => floor.fmt(f),
            None => write!(f, "K is a finite number above {K_FLOOR}"),
        }
    }
}

impl std::error::Error for ToleranceEnvError {}

/// Which channel supplied the run's committed ε (S22, ruled
/// 2026-08-19).
///
/// Purely a record: the commitment ORDER and the refusals are exactly
/// as they were before this type existed (a document's ε outranks the
/// env bootstrap by committing first; a disagreement refuses at the
/// persistence layer). Nothing in the kernel branches on this value —
/// it exists so a run can *state* the ε it is deciding at.
///
/// K's provenance is deliberately NOT tracked: K is resolved from
/// [`ENV_K`] on every commitment path including the document one, so
/// there is only ever one answer for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EpsilonSource {
    /// [`DEFAULT_EPS`], the compiled default — nothing supplied a
    /// value.
    Default,
    /// The process environment's [`ENV_EPS`], parsed and accepted.
    ///
    /// The env channel is process **bootstrap**. This variant means
    /// nothing more authoritative overrode it — in particular, no
    /// document stated an ε before the lock was touched.
    Env,
    /// An explicit [`Tolerance::init`] — the embedding program stated
    /// ε in code. This path never consults the environment.
    Init,
    /// A loaded document's recorded ε, via
    /// [`Tolerance::init_document_eps`] — the document was the first
    /// toucher of the lock, so its value is what the run decides at,
    /// whether or not [`ENV_EPS`] was also set (it was never read).
    ///
    /// A document that *agrees* with an already-committed value is a
    /// benign reload and does NOT change the provenance: the earlier
    /// channel is still the one that supplied the number.
    Document,
}

impl fmt::Display for EpsilonSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Default => write!(f, "the compiled default"),
            Self::Env => write!(f, "the environment ({ENV_EPS})"),
            Self::Init => write!(f, "an explicit Tolerance::init"),
            Self::Document => write!(f, "a loaded document"),
        }
    }
}

/// One line stating what the run committed to and where it came from:
/// ε, its [`EpsilonSource`] and K.
///
/// Built by [`Tolerance::report`] (which commits the environment's
/// tolerance if nothing has, exactly as [`Tol::try_witness`] does) or by
/// [`Tolerance::committed_report`] (which never commits, so a program
/// may report at any point without *deciding* ε by asking).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToleranceReport {
    /// The tolerance the run is committed to.
    pub tolerance: Tolerance,
    /// Which channel supplied `tolerance.eps`.
    pub eps_source: EpsilonSource,
}

impl fmt::Display for ToleranceReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "tolerance: eps = {:e} m from {}, K = {}",
            self.tolerance.eps, self.eps_source, self.tolerance.k
        )
    }
}

/// The once-per-run global state: the committed tolerance.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Global {
    tolerance: Tolerance,
    /// Which channel supplied `tolerance.eps` — written by whichever
    /// path won the `get_or_init` race, read by nothing in the kernel.
    eps_source: EpsilonSource,
}

// kept-result: free — the run's tolerance
static GLOBAL: OnceLock<Global> = OnceLock::new();

/// The process-environment lookup. Non-Unicode values are read lossily,
/// so they are refused as unparsable rather than read as unset.
fn env_lookup(key: &str) -> Option<String> {
    std::env::var_os(key).map(|v| v.to_string_lossy().into_owned())
}

/// The committed state, committing the environment's tolerance if nothing
/// has been. The environment is read only then, and a refusal commits
/// nothing.
fn commit_env() -> Result<&'static Global, ToleranceEnvError> {
    if let Some(g) = GLOBAL.get() {
        return Ok(g);
    }
    let resolved = resolve_from_env(env_lookup)?;
    Ok(GLOBAL.get_or_init(|| resolved))
}

/// The committed state, read through a [`Tol`].
fn committed(_: Tol) -> &'static Global {
    let Some(g) = GLOBAL.get() else {
        unreachable!("a Tol is made only once the run's tolerance is committed")
    };
    g
}

/// One tolerance variable: `None` where it is unset, its value where
/// that is admissible, else its refusal. The raw string is parsed as-is
/// (no trimming): a value that needs cleanup is a config anomaly worth
/// surfacing. `floor` is what the refusal says of ε
/// ([`ToleranceEnvError::floor`]), given the parsed value.
fn read_var(
    lookup: &impl Fn(&str) -> Option<String>,
    var: &'static str,
    refuse: impl Fn(f64) -> Option<ToleranceEnvErrorKind>,
    floor: impl Fn(&ToleranceEnvErrorKind) -> Option<EpsFloor>,
) -> Result<Option<f64>, ToleranceEnvError> {
    let Some(raw) = lookup(var) else {
        return Ok(None);
    };
    let kind = match raw.parse::<f64>() {
        Ok(value) => match refuse(value) {
            None => return Ok(Some(value)),
            Some(kind) => kind,
        },
        Err(_) => ToleranceEnvErrorKind::Unparsable,
    };
    Err(ToleranceEnvError {
        var,
        raw,
        floor: floor(&kind),
        kind,
    })
}

/// Pure resolution of the environment's tolerance from an injectable
/// lookup — the whole env policy lives here, unit-testable without
/// touching the process environment or the global `OnceLock`.
///
/// K ([`ENV_K`], [`k_clears_floor`]) and then ε ([`ENV_EPS`],
/// [`admissible`] at that K) are read, and the first refused is the
/// error: a refused K leaves no K to ask the ε at, so the ε goes unread.
/// The pair is [`admissible`]: [`DEFAULT_EPS`] has the headroom at
/// every admissible K.
fn resolve_from_env(lookup: impl Fn(&str) -> Option<String>) -> Result<Global, ToleranceEnvError> {
    let k = read_var(&lookup, ENV_K, refuse_env_k, |_| None)?.unwrap_or(DEFAULT_K);
    let at_k = |_: &ToleranceEnvErrorKind| Some(EpsFloor { k });
    let (eps, eps_source) = match read_var(&lookup, ENV_EPS, |v| refuse_env_eps(v, k), at_k)? {
        Some(eps) => (eps, EpsilonSource::Env),
        None => (DEFAULT_EPS, EpsilonSource::Default),
    };
    Ok(Global {
        tolerance: Tolerance { eps, k },
        eps_source,
    })
}

/// The K the environment gives a run whose ε is `eps`, stated by
/// something other than the environment: [`ENV_K`]'s, or [`DEFAULT_K`]
/// where that is unset. A K that refuses an ε the default K admits is
/// itself the refusal ([`ToleranceEnvErrorKind::NoHeadroom`]); an ε that
/// neither admits is the ε's.
fn env_k_for(lookup: &impl Fn(&str) -> Option<String>, eps: f64) -> Result<f64, ToleranceEnvError> {
    let refuse = |k| {
        refuse_env_k(k).or_else(|| {
            (admissible(eps, DEFAULT_K) && !admissible(eps, k))
                .then_some(ToleranceEnvErrorKind::NoHeadroom { value: k, eps })
        })
    };
    let floor = |kind: &ToleranceEnvErrorKind| match *kind {
        ToleranceEnvErrorKind::NoHeadroom { value: k, .. } => Some(EpsFloor { k }),
        _ => None,
    };
    let k = read_var(lookup, ENV_K, refuse, floor)?;
    Ok(k.unwrap_or(DEFAULT_K))
}

/// Why [`ENV_EPS`]'s parsed `value` is refused at the run's `k`, or
/// `None` where it is admissible.
fn refuse_env_eps(value: f64, k: f64) -> Option<ToleranceEnvErrorKind> {
    match (Tolerance { eps: value, k }).validate() {
        Ok(()) => None,
        Err(ToleranceError::BelowFloor { value, .. }) => {
            Some(ToleranceEnvErrorKind::BelowFloor { value })
        }
        Err(_) => Some(ToleranceEnvErrorKind::Invalid { value }),
    }
}

/// Why [`ENV_K`]'s parsed `value` is refused, or `None` where it is
/// admissible.
fn refuse_env_k(value: f64) -> Option<ToleranceEnvErrorKind> {
    (!k_clears_floor(value)).then_some(ToleranceEnvErrorKind::Invalid { value })
}

impl Tolerance {
    /// A tolerance with the given ε and the default K
    /// ([`DEFAULT_K`]) — the pre-PR 7 construction shape, kept as the
    /// ergonomic constructor for callers who only care about ε.
    pub fn with_eps(eps: f64) -> Self {
        Self { eps, k: DEFAULT_K }
    }

    /// **This tolerance's [rounding reach](rounding_reach)**, at its ε
    /// and K: the longest lever a quotient decided at this tolerance may
    /// carry ([`crate::RigidMotion::least_turn`]'s conditioning). No
    /// site states its own.
    #[must_use]
    pub fn rounding_reach(self) -> RoundingReach {
        RoundingReach(rounding_reach(self.eps, self.k))
    }

    /// Validates the run's admission rule ([`admissible`]): `k`
    /// [`k_clears_floor`], else [`ToleranceError::InvalidK`]; and at that
    /// `k`, `eps` finite and strictly positive, else
    /// [`ToleranceError::InvalidValue`], and at least [`eps_min`], else
    /// [`ToleranceError::BelowFloor`].
    fn validate(self) -> Result<(), ToleranceError> {
        let Self { eps: value, k } = self;
        if !k_clears_floor(k) {
            return Err(ToleranceError::InvalidK { value: k });
        }
        if !(value.is_finite() && value > 0.0) {
            return Err(ToleranceError::InvalidValue { value, k });
        }
        if !admissible(value, k) {
            return Err(ToleranceError::BelowFloor { value, k });
        }
        Ok(())
    }

    /// Installs `tolerance` as the run's global tolerance, exactly once.
    ///
    /// # Errors
    ///
    /// - [`ToleranceError::InvalidValue`] if `eps` is not finite and
    ///   strictly positive, [`ToleranceError::InvalidK`] if `k` is not
    ///   [`k_clears_floor`], and [`ToleranceError::BelowFloor`] if the pair is
    ///   not [`admissible`] (all checked before touching the global state, so
    ///   a rejected call leaves initialization for later).
    /// - [`ToleranceError::AlreadyInitialized`] if the global tolerance was
    ///   already committed — by an earlier `init` or by
    ///   [`Tol::try_witness`] — carrying both the current and the
    ///   attempted value. There is no way to change the tolerance after
    ///   commitment (D4 ¶1: never loosened mid-run).
    ///
    /// When `init` is used it should be called during single-threaded
    /// startup, before any [`Tol::try_witness`]; racing the two is safe
    /// (a single commit wins, the loser gets a typed error), but which
    /// value wins is scheduling-dependent.
    pub fn init(tolerance: Tolerance) -> Result<(), ToleranceError> {
        tolerance.validate()?;
        let mut installed = false;
        let global = GLOBAL.get_or_init(|| {
            installed = true;
            Global {
                tolerance,
                eps_source: EpsilonSource::Init,
            }
        });
        if installed {
            Ok(())
        } else {
            Err(ToleranceError::AlreadyInitialized {
                current: global.tolerance,
                attempted: tolerance,
            })
        }
    }

    /// Commits a loaded DOCUMENT's recorded ε as the run's global
    /// tolerance (M4 PR 6 spec D4): ε comes from the document (the
    /// recorded value wins over an unread [`ENV_EPS`] — the ambient
    /// env mechanism is process BOOTSTRAP, and a document that states
    /// its ε outranks it), while K still resolves from the
    /// environment ([`ENV_K`]).
    ///
    /// # Errors
    ///
    /// - [`ToleranceError::InvalidValue`] if `eps` is not finite and
    ///   strictly positive, or [`ToleranceError::BelowFloor`] if it is
    ///   not [`admissible`] at the K in force (the
    ///   committed run's K where one is committed, so a reload into it is
    ///   asked what the snapshot check asked; checked before touching the
    ///   global).
    /// - [`ToleranceError::Env`] if nothing is committed and the
    ///   environment's K is refused, or is what refuses `eps`
    ///   ([`ToleranceEnvErrorKind::NoHeadroom`]).
    /// - [`ToleranceError::AlreadyInitialized`] if the run's
    ///   tolerance was already committed. The CALLER decides whether
    ///   the committed ε matches the document (bit compare) — a match
    ///   is a benign reload, a mismatch is the one-process-one-ε
    ///   refusal (the persistence layer's `ToleranceConflict`).
    pub fn init_document_eps(eps: f64) -> Result<(), ToleranceError> {
        let k = document_k(eps).map_err(ToleranceError::Env)?;
        let tolerance = Tolerance { eps, k };
        tolerance.validate()?;
        let mut installed = false;
        let global = GLOBAL.get_or_init(|| {
            installed = true;
            Global {
                tolerance,
                eps_source: EpsilonSource::Document,
            }
        });
        if installed {
            Ok(())
        } else {
            Err(ToleranceError::AlreadyInitialized {
                current: global.tolerance,
                attempted: tolerance,
            })
        }
    }

    /// Which channel supplied the run's committed ε (S22, ruled
    /// 2026-08-19): the environment, an explicit [`Tolerance::init`],
    /// a loaded document, or the compiled default.
    ///
    /// Commits the environment's tolerance if nothing has been (as
    /// [`Tol::try_witness`] does), so the answer is definitive — use
    /// [`Tolerance::committed_report`] to ask without committing.
    ///
    /// Reporting only. No ranking, no refusal, and no predicate reads
    /// this.
    ///
    /// # Errors
    ///
    /// [`Tol::try_witness`]'s.
    pub fn eps_source() -> Result<EpsilonSource, ToleranceEnvError> {
        Ok(commit_env()?.eps_source)
    }

    /// The run's tolerance and the provenance of its ε, as one
    /// printable line.
    ///
    /// Commits exactly as [`Tol::try_witness`] does — so a program that
    /// may later load a document should report through
    /// [`Tolerance::committed_report`] instead, which never decides ε
    /// by asking about it.
    ///
    /// # Errors
    ///
    /// [`Tol::try_witness`]'s.
    pub fn report() -> Result<ToleranceReport, ToleranceEnvError> {
        Ok(commit_env()?.report())
    }

    /// The same report, or `None` when the run has not committed an ε
    /// yet.
    ///
    /// The **non-committing** door: unlike every other accessor here it
    /// does not `get_or_init`, so printing it at the top of a program
    /// cannot pre-empt a document that is about to state its own ε (an
    /// ambient bootstrap committed by the act of reporting would turn
    /// every subsequent load into a `ToleranceConflict`). Report at a
    /// point where the answer is interesting, and `None` truthfully
    /// means "nothing has decided yet".
    pub fn committed_report() -> Option<ToleranceReport> {
        GLOBAL.get().map(Global::report)
    }
}

impl Global {
    fn report(&self) -> ToleranceReport {
        ToleranceReport {
            tolerance: self.tolerance,
            eps_source: self.eps_source,
        }
    }
}

/// Evidence that the run's tolerance is committed, and the kernel's only
/// door to reading it (D4 ¶1, "the witness, not the value" — ratified
/// 2026-08-21).
///
/// # What it is for
///
/// ε has to be four things at once, and before this type the fourth
/// fought the other three: **runtime-configurable**, **immutable**, **one
/// source of truth**, and **named in the signature of everything that
/// depends on it**. The [`OnceLock`] gives the first three and forfeits
/// the fourth. Threading a [`Tolerance`] gives the fourth and erodes the
/// third — [`Tolerance`]'s fields are public, so `tol: Tolerance` says
/// "decides against *a* tolerance", which is exactly true and exactly the
/// problem (S22 row 1's 2026-08-19 ruling rejected threading on that
/// ground, and `profile`'s 256 call sites all passing the same global are
/// the evidence it rested on).
///
/// `Tol` resolves it by carrying **evidence instead of the value**. It is
/// zero-sized with a private field, and [`Tol::try_witness`] — which
/// commits the run's tolerance if nothing has — is its only constructor
/// (a test's `witness` calls it). So the type has exactly **one inhabitant**: two
/// `Tol` values are the same `Tol`, and a second ε is not a discipline
/// problem but something the type cannot express. The value never leaves
/// the `OnceLock`; passing a `Tol` passes the right to read it.
///
/// A `tol: Tol` parameter therefore says something a value parameter
/// cannot: not "takes a tolerance" but *"decides against the run's ε,
/// which the caller has already committed"*. The ε-**free** functions —
/// the exact predicates, the combinatorial layer — are identifiable by
/// the absence of the parameter, which is the half of the signal that
/// carries information.
///
/// # Cost
///
/// None. A zero-sized argument compiles away, and [`Tol::get`] is the
/// same acquire-load on an initialized [`OnceLock`] that every ambient
/// read was.
///
/// # Obtaining one
///
/// [`Tol::try_witness`] is confined by CI gate to the `pncad` door, binaries
/// and tests: kernel `src` receives a `Tol` from its caller and never
/// mints one, which is what keeps an ambient read from quietly returning.
/// Because witnessing **commits** ε, a program that may later load a
/// document should not witness before the load — see
/// [`Tolerance::committed_report`], the non-committing door, for the same
/// hazard in its reporting form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tol(());

impl Tol {
    /// **A program's door to the run's tolerance**: commits it if nothing
    /// has yet, and returns the witness.
    ///
    /// With no prior [`Tolerance::init`] the tolerance is the
    /// environment's ([`ENV_EPS`], [`ENV_K`]), an unset variable meaning
    /// its compiled default ([`DEFAULT_EPS`], [`DEFAULT_K`]). Once a
    /// tolerance is committed the environment is not read.
    ///
    /// Call it at a program's entry point — **not** inside kernel `src`,
    /// where the parameter is the point (see the [type docs](Tol)).
    ///
    /// # Errors
    ///
    /// The [`ToleranceEnvError`] of a variable that holds a value the
    /// kernel refuses. Nothing is committed then.
    pub fn try_witness() -> Result<Self, ToleranceEnvError> {
        commit_env()?;
        Ok(Self(()))
    }

    /// **A test's door to the run's tolerance**: [`Tol::try_witness`],
    /// stopping the test where the environment is refused. A program has
    /// no such door: an input never panics (DESIGN `[failure]`).
    ///
    /// # Panics
    ///
    /// With the [`ToleranceEnvError`]'s text.
    #[cfg(any(test, feature = "test-support"))]
    #[allow(clippy::panic)]
    #[track_caller]
    pub fn witness() -> Self {
        match Self::try_witness() {
            Ok(tol) => tol,
            Err(e) => panic!("{e}"),
        }
    }

    /// The run's committed tolerance — ε and K.
    pub fn get(self) -> Tolerance {
        committed(self).tolerance
    }

    /// The run's committed linear tolerance ε, in meters.
    pub fn eps(self) -> f64 {
        self.get().eps
    }

    /// The run's committed ambiguity multiplier K.
    pub fn k(self) -> f64 {
        self.get().k
    }

    /// The run's committed [rounding reach](rounding_reach), through
    /// [`Tolerance::rounding_reach`].
    #[must_use]
    pub fn rounding_reach(self) -> RoundingReach {
        self.get().rounding_reach()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {

    /// **The least ε an extent names is the one whose bound holds it**:
    /// past the floor's own bound, [`eps_admitting_extent`]'s ε has a
    /// [`stored_extent_bound`] within a few roundings of the extent, and
    /// the next ε down, by a part in a million, falls short of it; under
    /// that bound it names [`eps_min`]. *Breaks if* the named ε is off by
    /// any factor (one read against the reach rather than the scaled box
    /// is off by the box's `2√3`).
    #[test]
    fn the_eps_an_extent_names_is_the_one_whose_bound_holds_it() {
        for k in [2.0, DEFAULT_K, 40.0] {
            for extent in [1e4, 1e5, 2.5e6, 6.371e6, 1e9] {
                let eps = eps_admitting_extent(extent, k);
                let bound = stored_extent_bound(eps, k);
                assert!(
                    (bound - extent).abs() <= 8.0 * f64::EPSILON * extent,
                    "k={k} extent={extent:e}: eps {eps:e} bounds {bound:e}"
                );
                assert!(
                    stored_extent_bound(eps * (1.0 - 1e-6), k) < extent,
                    "k={k} extent={extent:e}: a finer eps holds it too"
                );
            }
            assert_eq!(
                eps_admitting_extent(1.0, k).to_bits(),
                eps_min(k).to_bits(),
                "k={k}: an extent the floor reads names the least ε"
            );
        }
    }

    /// **The stored-extent bound is the session box at the least ε**, and
    /// its diagonal is the reach at every ε.
    #[test]
    fn the_stored_extent_bound_is_the_box_at_the_least_eps_and_its_diagonal_the_reach() {
        for k in [2.0, DEFAULT_K, 40.0] {
            let floor = eps_min(k);
            if floor == ADMISSION_FLOOR / (k - 1.0) {
                let b = stored_extent_bound(floor, k);
                assert!(
                    (b - SESSION_BOX_EXTENT).abs() <= 4.0 * f64::EPSILON * SESSION_BOX_EXTENT,
                    "k={k}: the least ε bounds {b:e}"
                );
            }
            for eps in [1e-9, 1e-6] {
                let ratio = SESSION_BOX_DIAGONAL * stored_extent_bound(eps, k)
                    / (SESSION_BOX_EXTENT * rounding_reach(eps, k));
                assert!((ratio - 1.0).abs() <= 1e-15, "k={k} eps={eps:e}: {ratio}");
            }
        }
    }

    /// **The rounding reach is the admission rule read as a length**:
    /// at least the session box's diagonal wherever the headroom covers the floor,
    /// short of it wherever it does not, at Ks either side of the
    /// coordinate floor's crossover, and scaled by `(k − 1)·eps`.
    #[test]
    fn the_rounding_reach_is_the_diagonal_exactly_where_the_headroom_covers_the_floor() {
        for k in [2.5, DEFAULT_K, 16.0, 40.0] {
            let floor = ADMISSION_FLOOR / (k - 1.0);
            for scale in [1.0 + 1e-9, 2.0, 1e3, 1e6] {
                assert!(
                    rounding_reach(floor * scale, k) >= SESSION_BOX_DIAGONAL,
                    "k={k} eps={:e}: covered, so the reach is the diagonal or more",
                    floor * scale
                );
                assert!(
                    rounding_reach(floor / scale, k) < SESSION_BOX_DIAGONAL,
                    "k={k} eps={:e}: not covered, so the reach falls short",
                    floor / scale
                );
            }
        }
        let t = Tolerance::with_eps(DEFAULT_EPS);
        assert_eq!(
            t.rounding_reach().get().to_bits(),
            rounding_reach(DEFAULT_EPS, DEFAULT_K).to_bits(),
            "the door is the formula"
        );
        assert_eq!(
            rounding_reach(2.0 * DEFAULT_EPS, DEFAULT_K),
            2.0 * rounding_reach(DEFAULT_EPS, DEFAULT_K),
            "linear in eps"
        );
    }

    use super::*;

    /// **The session box's reach from a point holds the corner opposite
    /// it**: a point 10 m out along `(1, 1, 1)/√3` stands `√3·E + 10`
    /// from the corner `(−E, −E, −E)`, and the reach is that. Red against
    /// the half-width read as the cube's (`√3·E/2`), against the point's
    /// own distance left out, and against the corner read with `√3`
    /// rounded down, whose square falls short of `3·E²`.
    #[test]
    fn the_session_boxs_reach_from_a_point_holds_the_far_corner() {
        let e = SESSION_BOX_EXTENT;
        let along = 10.0 / 3f64.sqrt();
        let corner = ((e + along).powi(2) * 3.0).sqrt();
        let reach = session_box_reach_from(10.0);
        assert!(
            (reach - corner).abs() <= 1e-9,
            "{reach} against the corner's {corner}"
        );
        assert!(
            session_box_reach_from(0.0).powi(2) >= 3.0 * e * e,
            "the far corner's reach is read from above"
        );
    }
    use crate::tolerance::Tol;

    // Process-global state discipline: tests share one process, so
    // everything here goes through the *pure* `resolve_from_env` /
    // `validate` paths — except the single test at the bottom, which is the
    // only test in this binary allowed to touch the global `OnceLock`
    // (`witness` / a necessarily-failing late `init`). The
    // successful-`init` path lives in its own integration-test binary
    // (`tests/tolerance_init.rs`), i.e. its own process.

    /// An injectable lookup over a fixed table (no process env involved).
    fn table<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            pairs
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_string())
        }
    }

    /// What the environment `pairs` commits.
    fn admitted(pairs: &[(&str, &str)]) -> Tolerance {
        resolve_from_env(table(pairs))
            .unwrap_or_else(|e| panic!("{pairs:?} is admitted: {e}"))
            .tolerance
    }

    /// The refusal of the environment `pairs`.
    fn refused(pairs: &[(&str, &str)]) -> ToleranceEnvError {
        resolve_from_env(table(pairs)).expect_err("the environment is refused")
    }

    #[test]
    fn an_unset_environment_is_the_default() {
        assert_eq!(admitted(&[]), Tolerance::with_eps(DEFAULT_EPS));
    }

    #[test]
    fn env_well_formed_value_wins() {
        assert_eq!(admitted(&[(ENV_EPS, "1e-6")]), Tolerance::with_eps(1e-6));
        assert_eq!(
            admitted(&[(ENV_EPS, "2.5e-8")]),
            Tolerance::with_eps(2.5e-8)
        );
    }

    /// **An ε that is no number is refused, naming the variable, its text
    /// and the least ε.** The empty string and stray whitespace are among
    /// them (parsed as-is, no trimming).
    #[test]
    fn a_malformed_env_eps_is_refused() {
        for raw in ["bogus", "", " 1e-6", "1e-6 "] {
            let e = refused(&[(ENV_EPS, raw)]);
            assert_eq!(
                e,
                ToleranceEnvError {
                    var: ENV_EPS,
                    raw: raw.to_string(),
                    kind: ToleranceEnvErrorKind::Unparsable,
                    floor: Some(EpsFloor { k: DEFAULT_K }),
                }
            );
            let said = e.to_string();
            assert!(
                said.contains(ENV_EPS)
                    && said.contains(raw)
                    && said.contains(&format!("{EPS_MIN:.2e} m")),
                "{said}"
            );
        }
    }

    #[test]
    fn a_non_finite_or_non_positive_env_eps_is_refused() {
        for raw in ["inf", "-inf", "NaN", "-1e-9", "0", "-0.0"] {
            let e = refused(&[(ENV_EPS, raw)]);
            assert_eq!((e.var, e.raw.as_str()), (ENV_EPS, raw));
            assert!(
                matches!(e.kind, ToleranceEnvErrorKind::Invalid { .. }),
                "{raw:?}: {e:?}"
            );
            assert!(e.to_string().contains(&format!("{EPS_MIN:.2e} m")), "{e}");
        }
    }

    /// **The admission floor is the rounding budget, 32 unit roundoffs,
    /// of the session box's diagonal, and ε_min is it over the headroom
    /// factor `K − 1`** (D4 ¶4). Red if either constant moves (16·u·box
    /// back among them), or if the rule stops trading K against the
    /// least ε.
    #[test]
    fn the_floor_is_the_rounding_budget_at_the_session_boxs_diagonal() {
        assert_eq!(SESSION_BOX_EXTENT, 1e3, "D4 ¶4's session box is 1 km");
        assert_eq!(
            SESSION_BOX_DIAGONAL,
            2.0 * 3f64.sqrt() * SESSION_BOX_EXTENT,
            "D = 2√3 · box"
        );
        assert_eq!(
            ADMISSION_FLOOR,
            32.0 * 2f64.powi(-53) * SESSION_BOX_DIAGONAL,
            "32u · D"
        );
        assert_eq!(
            EPS_MIN,
            eps_min(DEFAULT_K),
            "ε_min is the floor over K − 1 at K = 10"
        );
        assert!(
            (1.36e-12..1.38e-12).contains(&EPS_MIN),
            "ε_min ≈ 1.37e-12 m: {EPS_MIN:e}"
        );
        assert_eq!(
            test_utils::offer::FLOOR_EPS,
            EPS_MIN,
            "the offer harness descends to the floor and no further"
        );
        let least = test_utils::least_eps();
        assert!(
            admissible(least, DEFAULT_K) && least <= 1.002 * EPS_MIN,
            "the rows' least ε {least:e} is admitted and within 0.2% of ε_min"
        );
        assert!(admissible(EPS_MIN, DEFAULT_K) && admissible(DEFAULT_EPS, DEFAULT_K));
        assert!(!admissible(EPS_MIN.next_down(), DEFAULT_K) && !admissible(f64::NAN, DEFAULT_K));
        // A smaller K is admitted at the price of a larger least ε.
        let (k, eps) = (2.5, 1e-11);
        assert!(
            admissible(eps, k) && admissible(eps_min(k), k),
            "K = 2.5 at 1e-11"
        );
        assert!(!admissible(1e-12, k), "K = 2.5 leaves 1e-12 no headroom");
        assert!(eps_min(k) > EPS_MIN, "a smaller K costs a larger least ε");
        assert!(!admissible(DEFAULT_EPS, f64::NAN));
    }

    /// **K is admitted strictly above 2** (DESIGN `[verdicts]`), at every
    /// ε, and the first K above it at the default ε, which is the ε of a
    /// run that sets K alone.
    #[test]
    fn k_is_admitted_strictly_above_two() {
        for eps in [1e-6, DEFAULT_EPS, 2e-11, 1.0] {
            for k in [2.0, 2.0f64.next_down(), 1.5, 1.0] {
                assert!(!admissible(eps, k), "K = {k} at {eps:e}");
            }
            assert!(admissible(eps, 2.0f64.next_up()), "just above 2 at {eps:e}");
        }
        assert!(
            !admissible(1e-11, 2.0f64.next_up()),
            "just above 2 leaves 1e-11 no headroom"
        );
    }

    /// **No ε is finer than a coordinate at the box's edge holds, whatever
    /// K**: a large K buys no ε below [`COORDINATE_FLOOR`], `u` of the box.
    #[test]
    fn no_eps_is_finer_than_a_coordinate_at_the_box_edge() {
        assert_eq!(COORDINATE_FLOOR, 2f64.powi(-53) * 1e3, "u · box");
        assert_eq!(
            eps_min(1e6),
            COORDINATE_FLOOR,
            "K = 1e6 leaves the coordinate floor"
        );
        assert!(
            !admissible(1e-17, 1e6) && !admissible(1e-310, 1e300),
            "a vast K buys nothing"
        );
        assert!(
            admissible(COORDINATE_FLOOR, 1e6) && !admissible(COORDINATE_FLOOR.next_down(), 1e6)
        );
        const {
            assert!(
                EPS_MIN > COORDINATE_FLOOR,
                "at the default K the headroom binds first"
            );
        }
    }

    /// **At the default K, ε_min is the admission floor over its headroom,
    /// unchanged by the coordinate spacing**: `eps_min(10)` is
    /// [`EPS_MIN`], `ADMISSION_FLOOR / 9` ≈ 1.37e-12 m, admitted, and the
    /// next ε below it refused.
    #[test]
    fn the_default_ks_least_eps_is_the_floor_over_its_headroom() {
        assert_eq!(eps_min(DEFAULT_K), EPS_MIN);
        assert_eq!(EPS_MIN, ADMISSION_FLOOR / (DEFAULT_K - 1.0));
        assert!(admissible(EPS_MIN, DEFAULT_K) && !admissible(EPS_MIN.next_down(), DEFAULT_K));
    }

    /// **A refusal names the K it was asked at, and that K's least ε**: at
    /// K = 2.5 the sentence quotes `eps_min(2.5)`, not the default K's.
    #[test]
    fn a_refusal_names_its_k_and_its_least_eps() {
        let said = ToleranceError::BelowFloor {
            value: 1e-12,
            k: 2.5,
        }
        .to_string();
        assert!(
            said.contains("K = 2.5") && said.contains(&format!("{:.2e} m", eps_min(2.5))),
            "{said}"
        );
        assert!(!said.contains(&format!("{EPS_MIN:.2e}")), "{said}");
    }

    /// **An env K that a stated ε lacks the headroom for is refused**, and
    /// names itself and its least ε ([`env_k_for`]); an ε that no usual K
    /// admits is left for the ε's own refusal, and an env ε, asked at the
    /// env K, is itself the one refused.
    #[test]
    fn an_env_k_without_headroom_is_refused() {
        let env = table(&[(ENV_K, "2.5")]);
        assert_eq!(env_k_for(&env, 1e-11), Ok(2.5));
        assert_eq!(env_k_for(&env, 1e-14), Ok(2.5), "the ε is at fault");
        let eps = test_utils::least_eps();
        let e = env_k_for(&env, eps).expect_err("no headroom at K = 2.5");
        assert_eq!((e.var, e.raw.as_str()), (ENV_K, "2.5"));
        assert_eq!(
            e.kind,
            ToleranceEnvErrorKind::NoHeadroom { value: 2.5, eps }
        );
        let said = e.to_string();
        assert!(
            said.contains(ENV_K) && said.contains(&format!("{:.2e} m at K = 2.5", eps_min(2.5))),
            "{said}"
        );
        assert_eq!(env_k_for(&table(&[]), eps), Ok(DEFAULT_K));
        assert_eq!(
            env_k_for(&table(&[(ENV_K, "ten")]), eps)
                .expect_err("no K")
                .kind,
            ToleranceEnvErrorKind::Unparsable
        );

        assert_eq!(
            admitted(&[(ENV_K, "2.5"), (ENV_EPS, "1e-11")]),
            Tolerance { eps: 1e-11, k: 2.5 }
        );
        let e = refused(&[(ENV_K, "2.5"), (ENV_EPS, &format!("{eps:e}"))]);
        assert_eq!(e.var, ENV_EPS);
        assert_eq!(e.kind, ToleranceEnvErrorKind::BelowFloor { value: eps });
        assert_eq!(e.floor, Some(EpsFloor { k: 2.5 }));
    }

    /// **A refused env ε is told the least ε at the env's K, whatever was
    /// wrong with it**, and a run at that ε and K is admitted. A refused K
    /// is reported alone, since the ε has no K to be asked at.
    #[test]
    fn a_refused_env_eps_is_told_the_least_at_the_env_k() {
        let k = 2.1;
        let least = format!("{:.2e}", eps_min(k));
        for raw in ["bogus", "0", "NaN", "1.37e-12"] {
            let said = refused(&[(ENV_K, "2.1"), (ENV_EPS, raw)]).to_string();
            assert!(
                said.contains(&format!("at least {least} m at K = {k}"))
                    && !said.contains(&format!("at least {EPS_MIN:.2e} m")),
                "{raw:?}: {said}"
            );
        }
        admitted(&[(ENV_K, "2.1"), (ENV_EPS, &least)]);
        let e = refused(&[(ENV_K, "2"), (ENV_EPS, "bogus")]);
        assert_eq!((e.var, e.floor), (ENV_K, None));
        assert!(e.to_string().contains("above 2"), "{e}");
    }

    /// **`init` tells an ε that is no length the least at its own K**, and
    /// refuses the K first where both are wrong.
    #[test]
    fn init_tells_an_eps_that_is_no_length_the_least_at_its_k() {
        let k = 2.5;
        for eps in [0.0, -1.0, f64::INFINITY] {
            let e = Tolerance::init(Tolerance { eps, k }).expect_err("no length");
            assert_eq!(e, ToleranceError::InvalidValue { value: eps, k });
            let said = e.to_string();
            assert!(
                said.contains(&format!("at least {:.2e} m at K = {k}", eps_min(k)))
                    && !said.contains(&format!("at least {EPS_MIN:.2e} m")),
                "{said}"
            );
        }
        assert_eq!(
            Tolerance::init(Tolerance { eps: 0.0, k: 1.5 }),
            Err(ToleranceError::InvalidK { value: 1.5 })
        );
    }

    /// **A run's ε below ε_min is refused at every door**, typed, with a
    /// message naming ε_min and why: `init`, a document's ε, and the
    /// environment's. ε_min itself is
    /// admitted.
    #[test]
    fn an_eps_below_the_floor_is_refused_at_every_door() {
        let below = EPS_MIN.next_down();
        for eps in [below, 1e-14, f64::MIN_POSITIVE, 5e-324] {
            let want = Err(ToleranceError::BelowFloor {
                value: eps,
                k: DEFAULT_K,
            });
            assert_eq!(
                Tolerance::init(Tolerance::with_eps(eps)),
                want,
                "init at {eps:e}"
            );
            assert_eq!(
                Tolerance::init_document_eps(eps),
                want,
                "document at {eps:e}"
            );
            assert_eq!(
                refused(&[(ENV_EPS, &format!("{eps:e}"))]).kind,
                ToleranceEnvErrorKind::BelowFloor { value: eps }
            );
        }
        let said = ToleranceError::BelowFloor {
            value: 1e-14,
            k: DEFAULT_K,
        }
        .to_string();
        let floor = format!("{EPS_MIN:.2e} m");
        assert!(
            said.contains("1e-14") && said.contains(&floor) && said.contains("session box"),
            "{said}"
        );
        let said = refused(&[(ENV_EPS, "1e-14")]).to_string();
        assert!(said.contains(&floor), "{said}");
        assert_eq!(
            admitted(&[(ENV_EPS, &format!("{EPS_MIN:e}"))]).eps,
            EPS_MIN,
            "ε_min itself is admitted"
        );
    }

    // `init` with an *invalid* value is rejected before the global
    // `OnceLock` is touched, so these are safe outside the funnel test.
    #[test]
    fn init_rejects_invalid_values_without_initializing() {
        let cases = [
            (Tolerance::with_eps(-1e-9), -1e-9),
            (Tolerance::with_eps(f64::INFINITY), f64::INFINITY),
            (Tolerance::with_eps(0.0), 0.0),
        ];
        for (t, value) in cases {
            assert_eq!(
                Tolerance::init(t),
                Err(ToleranceError::InvalidValue {
                    value,
                    k: DEFAULT_K
                })
            );
        }
        // NaN separately (NaN != NaN defeats assert_eq on the error).
        let err =
            Tolerance::init(Tolerance::with_eps(f64::NAN)).expect_err("NaN eps must be rejected");
        assert!(matches!(
            err,
            ToleranceError::InvalidValue { value, .. } if value.is_nan()
        ));
    }

    /// THE single test in this binary that touches the global `OnceLock` —
    /// witness/env consistency, init-after-witness, and stability all funnel
    /// through here so the outcome is deterministic under any test
    /// interleaving.
    #[test]
    fn global_witness_reads_the_env_and_commits_once() {
        let t = Tol::witness().get();

        // Consistency: the global value is exactly what the pure resolver
        // computes from the real environment.
        assert_eq!(Ok(t), resolve_from_env(env_lookup).map(|g| g.tolerance));

        // init after get: typed AlreadyInitialized carrying current and
        // attempted (D4: the tolerance cannot change mid-run).
        let attempted = Tolerance::with_eps(123.0);
        assert_eq!(
            Tolerance::init(attempted),
            Err(ToleranceError::AlreadyInitialized {
                current: t,
                attempted
            })
        );

        // get is stable: same value on every subsequent call.
        assert_eq!(Tol::witness().get(), t);
    }
    #[test]
    fn env_k_well_formed_value_wins() {
        assert_eq!(
            admitted(&[(ENV_K, "30")]),
            Tolerance {
                eps: DEFAULT_EPS,
                k: 30.0
            }
        );
        assert_eq!(
            admitted(&[(ENV_EPS, "1e-6"), (ENV_K, "3.5")]),
            Tolerance { eps: 1e-6, k: 3.5 }
        );
    }

    /// **A K at or below [`K_FLOOR`], or that is no number, is refused**,
    /// and before the ε beside it, which is asked at it.
    #[test]
    fn an_invalid_or_malformed_env_k_is_refused() {
        for raw in ["2", "1.5", "1.0", "-3", "NaN", "ten"] {
            for pairs in [
                &[(ENV_K, raw)][..],
                &[(ENV_K, raw), (ENV_EPS, "1e-6")],
                &[(ENV_K, raw), (ENV_EPS, "bogus")],
            ] {
                let e = refused(pairs);
                assert_eq!((e.var, e.raw.as_str()), (ENV_K, raw));
                let said = e.to_string();
                assert!(said.contains("above 2"), "{said}");
            }
        }
    }

    // ---- ε provenance (S22, 2026-08-19) ----
    //
    // The PURE half: `resolve_from_env` reads an injectable lookup, so
    // the whole env side of the channel is decidable without touching the
    // process env or the
    // global `OnceLock`. The `Init` / `Document` variants need a fresh
    // process each and live in `tests/eps_provenance.rs`.

    #[test]
    fn eps_source_is_env_exactly_where_env_supplies_the_eps() {
        for (pairs, want) in [
            (&[][..], EpsilonSource::Default),
            (&[(ENV_K, "20")], EpsilonSource::Default),
            (&[(ENV_EPS, "1e-6")], EpsilonSource::Env),
        ] {
            let g = resolve_from_env(table(pairs)).expect("admitted");
            assert_eq!(g.eps_source, want, "{pairs:?}");
        }
    }

    #[test]
    fn the_report_line_names_the_value_and_the_channel() {
        // Reporting is the whole point of the channel (S22 / the
        // no-ambient-env rule's clause 3), so the rendered line is
        // pinned: it must carry the number and the source.
        let report = ToleranceReport {
            tolerance: Tolerance { eps: 1e-6, k: 10.0 },
            eps_source: EpsilonSource::Env,
        };
        let line = report.to_string();
        assert!(line.contains("1e-6"), "{line}");
        assert!(line.contains(ENV_EPS), "{line}");
        assert!(line.contains("K = 10"), "{line}");

        for (source, needle) in [
            (EpsilonSource::Default, "compiled default"),
            (EpsilonSource::Init, "Tolerance::init"),
            (EpsilonSource::Document, "loaded document"),
        ] {
            let line = ToleranceReport {
                tolerance: Tolerance::with_eps(DEFAULT_EPS),
                eps_source: source,
            }
            .to_string();
            assert!(line.contains(needle), "{source:?}: {line}");
        }
    }

    #[test]
    fn invalid_k_is_rejected_by_validate() {
        for k in [2.0, 1.5, 1.0, 0.0, -2.0, f64::NAN, f64::INFINITY] {
            let attempted = Tolerance {
                eps: DEFAULT_EPS,
                k,
            };
            match attempted.validate() {
                Err(ToleranceError::InvalidK { value }) => {
                    assert!(value.is_nan() || value == k);
                }
                other => panic!("k = {k}: expected InvalidK, got {other:?}"),
            }
        }
    }
}
