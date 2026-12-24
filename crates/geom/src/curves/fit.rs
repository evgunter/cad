//! The global curve-fitting stack (The NURBS Book §9.4, M5 PR 4 spec
//! §c): chord-length global **interpolation** (the A9.1 shape, exact
//! collocation solve) and **approximation-with-bound** (the A9.10
//! Type-2 loop shape: fit low degree, knot-remove under PR 3's removal
//! bound, degree-elevate, refit) for 3-D curves and 2-D pcurves — one
//! generic core over the point dimension (the `NurbsCurve` macro
//! precedent).
//!
//! # C6, verbatim and binding
//!
//! Every branch in this module — knot counts, degrees, removal
//! acceptance, convergence — is **f64 STRUCTURE selection**:
//! deterministic per D9 (same inputs ⇒ same knots, degrees, and
//! control bits), never routed through `k_stats` (no topology decision
//! exists here), never consulted by topology (cache shape is invisible
//! to predicates). Raw `f64` comparisons below are all structure
//! selection under that rule. The generic solve's refusals
//! ([`interpolate_columns_in`]) read the value channel at a point
//! scalar and hold for every value of a bracket at an enclosure scalar
//! ([`geom_core::structure_ascends`], [`Real::is_bounded`](geom_core::Real::is_bounded)):
//! a refusal, never a choice among structures.
//!
//! # OUR bound semantics (not Eq. 9.77's)
//!
//! [`FitOutcome::bound`] is a **certified sup-norm steering bound on
//! the deviation from the exact chord interpolant of the data** — the
//! degree-1 polyline through the samples — measured **directly**, not
//! accumulated: the candidate and the interpolant are brought onto one
//! shared knot vector (degree elevation + knot refinement, both exact
//! in ℝ — PR 3's plans), where the deviation is bounded by the
//! partition-of-unity control-difference formula
//! (`NurbsCurve::same_structure_deviation_bound` — the same convexity
//! fact as every hull bound, with the removal-bound machinery's
//! weight-perturbation term). A knot removal is **accepted only if the
//! candidate's direct bound stays within tolerance**; the final
//! least-squares refit is accepted under the same test (otherwise the
//! pipeline curve, whose bound already holds, is returned unchanged).
//! PR 3's per-removal `remove_knot` bound steers nothing here, on
//! measurement: triangle-inequality accumulation across dozens of
//! removals proved an order too conservative to permit ANY compression
//! at realistic tolerances — the direct bound certifies the same
//! deviation tightly, from the same Eq. 9.81-family machinery.
//!
//! Because the interpolant passes through every sample, the bound also
//! bounds every data deviation `|C(ū_k) − Q_k|`. It is *steering*
//! grade — evaluated in `f64` arithmetic over exact-in-ℝ identities —
//! exactly the C1 rung-3 note's division of labor: the Book's bound
//! (Eq. 9.77's sampled data deviation) merely steers the Book's loop;
//! ours certifies against the interpolant, and the C2 certificate
//! against the locus stays the consumer's, via
//! `geom_core::spline::compose` hull bounds.
//!
//! **Worked example** (pinned in `tests/curves/fit_certify.rs`): 65 samples
//! of a radius-2.5 m quarter arc, degree 3, input tolerance `1e-2` ⇒
//! 30 control points (the loop removed over half the structure), the
//! achieved bound ≈ `9.9e-3` ≤ the tolerance (the input tolerance is
//! the acceptance budget; the achieved value is what the accepted
//! state actually measures), and the compose hull bound of the fitted
//! curve's sphere residual is consistent with that order. Denser data
//! (129 samples) lets the refit engage and the achieved bound drop to
//! the data's own chordal scale (≈ `6e-5`).
//!
//! # The budget (never an unbounded iteration)
//!
//! The loop's removal work is capped by the named constant
//! [`FIT_REMOVAL_BUDGET`] (counting `remove_knot` attempts); expiry is
//! the typed [`FitError::BudgetExhausted`] **carrying the achieved
//! bound** — the Book's own "both can fail to converge and this
//! eventuality must be dealt with" honesty, as a type.

use core::num::NonZeroUsize;
use geom_core::linalg::lsq::{self, LsqError};
use geom_core::spline::{Built, KnotAlgebraError, KnotVector, KnotVectorIssue, SplineError, basis};
use geom_core::spline::{KnotSpan, Knots, SpanLocate};
use geom_core::{KERNEL_DEFECT_ENDING, KERNEL_LIMIT_RECOURSE, Point2, Point3, Readable, Share};

use crate::curves::banded::{self, BandedLu};
use crate::curves::{NurbsCurve2, NurbsCurve3};

/// Fixed cap on `remove_knot` attempts across the whole Type-2 loop
/// (D9: a named constant, never data-dependent tuning). Generous for
/// fitting-sized inputs (hundreds of samples); expiry is typed.
pub static FIT_REMOVAL_BUDGET_CAP: geom_core::capscale::Cap = geom_core::capscale::Cap::new("geom/curves/fit::FIT_REMOVAL_BUDGET", (16_384) as u64);
#[allow(non_snake_case, clippy::cast_possible_truncation, missing_docs)]
pub fn FIT_REMOVAL_BUDGET() -> usize { FIT_REMOVAL_BUDGET_CAP.get() as usize }

/// A typed fitting refusal (fail-loud; the kernel never panics).
#[derive(Clone, Debug, PartialEq)]
pub enum FitError {
    /// Fewer data points than the fit shape needs.
    TooFewPoints {
        /// Points supplied.
        have: usize,
        /// Points required.
        need: usize,
    },
    /// A data point has a non-finite coordinate.
    NonFinitePoint {
        /// Index of the offending point.
        index: usize,
    },
    /// The chord between two consecutive data points has no length the
    /// format holds: the points coincide, or the chord's length leaves
    /// the format at either end ([`geom_core::NoDirection`]).
    /// Chord-length parameterization has no valid parameter step there.
    DegenerateChord {
        /// Index of the second point of the chord.
        index: usize,
    },
    /// The tolerance is not a finite positive number.
    InvalidTolerance {
        /// The offending value.
        tolerance: f64,
    },
    /// A linear solve of the system the fit built refused (a degenerate
    /// collocation or normal system).
    Lsq(Built<LsqError>),
    /// The caller asked for a spline structure none has (degree 0).
    Structure(SplineError),
    /// A spline the fit assembled from the knots and control points it
    /// computed refused structure: an approximation limit, or a defect.
    Assembly(Built<SplineError>),
    /// A knot edit the fit asked for refused.
    KnotAlgebra(Built<KnotAlgebraError>),
    /// Explicit parameters were supplied whose count, ordering, or
    /// endpoints do not describe a valid clamped parameterization of
    /// the given points: one parameter per point, strictly ascending,
    /// finite, running exactly `0 → 1` (the averaged-knot construction
    /// pins those ends, Book Eq. 9.8).
    ParamCountMismatch {
        /// Parameters supplied.
        params: usize,
        /// Points supplied.
        points: usize,
    },
    /// A parameter handed to [`Collocation::on`] with a knot vector does
    /// not fit it: it is not finite, does not ascend past the one before
    /// it, or lies outside its own basis function's support, where the
    /// collocation matrix has a zero on its diagonal and no interpolant
    /// on those knots exists (Schoenberg–Whitney).
    ParamOffSupport {
        /// Index of the offending parameter.
        index: usize,
    },
    /// [`interpolate_columns`]'s rows are RAGGED: row `row` is
    /// `found` scalars wide where row 0 set the width at `width`.
    ///
    /// A shaped arm rather than a reused count pair (M5 PR 10 fix
    /// pass, review MIN-4): widths are not parameter or point counts,
    /// and stuffing them into [`FitError::ParamCountMismatch`]'s
    /// fields would print a sentence about parameterization for a
    /// problem that has nothing to do with one.
    RaggedRows {
        /// The offending row.
        row: usize,
        /// The width row 0 established.
        width: usize,
        /// The offending row's width.
        found: usize,
    },
    /// The Type-2 loop spent [`FIT_REMOVAL_BUDGET`] removal attempts
    /// without finishing; carries the bound achieved so far (OUR
    /// semantics — module docs), so a caller can see what the loop
    /// reached before it expired. The constant is the lever, sized for
    /// fitting-sized inputs.
    BudgetExhausted {
        /// The attempt budget that expired.
        budget: usize,
        /// The certified bound accumulated before expiry.
        achieved: f64,
    },
}

impl geom_core::spline::Fact for FitError {
    fn fact(&self) -> impl core::fmt::Display + '_ {
        core::fmt::from_fn(move |f| match self {
            FitError::TooFewPoints { have, need } => write!(
                f,
                "the fit has {have} points and needs at least {need}: a degree-p interpolant \
                 needs p+1 of them and any fit needs 2, so a lower degree lowers this floor \
                 only down to 2"
            ),
            FitError::NonFinitePoint { index } => write!(
                f,
                "fit point {index} has a non-finite coordinate, and the fit never repairs \
                 data it was handed"
            ),
            FitError::DegenerateChord { index } => write!(
                f,
                "the fit's chord ending at point {index} has no length the format holds (the \
                 two points coincide, or lie too near or too far apart for their distance to \
                 be represented), and chord-length parameterization has no parameter step \
                 there"
            ),
            FitError::InvalidTolerance { tolerance } => write!(
                f,
                "the fit's tolerance {} is invalid: it is the loop's acceptance budget and \
                 has to be a number to compare against",
                Readable(*tolerance)
            ),
            FitError::ParamCountMismatch { params, points } if params == points => write!(
                f,
                "the fit's {params} explicit parameters do not ascend strictly from exactly 0 to \
                 exactly 1, and the fitting stack needs that of them"
            ),
            FitError::ParamCountMismatch { params, points } => write!(
                f,
                "the fit was given {params} explicit parameters for {points} points, and the \
                 fitting stack needs one strictly-ascending finite parameter per point running \
                 exactly 0 to 1"
            ),
            FitError::ParamOffSupport { index } => write!(
                f,
                "fit parameter {index} is not finite, does not ascend past the one before it, \
                 or lies outside the support of its own basis function on the knot vector \
                 named for the fit, so no interpolant on those knots exists"
            ),
            FitError::Lsq(e) => write!(f, "the fit's linear system refused: {e}"),
            FitError::Structure(e) => write!(f, "the fit refused: {}", e.fact()),
            FitError::Assembly(e) => write!(
                f,
                "the fit could not assemble a spline from the knots and control points it \
                 computed: {e}"
            ),
            FitError::KnotAlgebra(e) => write!(f, "a knot edit of the fit refused: {e}"),
            FitError::RaggedRows { row, width, found } => write!(
                f,
                "the fit's column row {row} is {found} wide, row 0 is {width}, and every row of \
                 an interpolated column block must describe the same tensor structure"
            ),
            FitError::BudgetExhausted { budget, achieved } => write!(
                f,
                "the fit's removal budget {budget}, sized for a few hundred samples, ran out \
                 at bound {achieved:e}"
            ),
        })
    }
}

impl core::fmt::Display for FitError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use geom_core::spline::Fact as _;
        let fact = self.fact();
        match self {
            // The payload ends itself: its fact, then its own recourse.
            FitError::Structure(e) => write!(f, "the fit refused: {e}"),
            // The system is the fit's own, built from samples the caller's
            // counts already admitted: a degenerate one is the
            // approximation's limit.
            FitError::Lsq(_) => write!(f, "{fact}. {KERNEL_LIMIT_RECOURSE}"),
            FitError::Assembly(_) => write!(f, "{fact}. {KERNEL_LIMIT_RECOURSE}"),
            FitError::KnotAlgebra(_) => write!(f, "{fact}. {KERNEL_DEFECT_ENDING}"),
            FitError::TooFewPoints { .. } => {
                write!(f, "{fact}. Recourse: supply the missing samples")
            }
            FitError::NonFinitePoint { .. } => write!(
                f,
                "{fact}. Recourse: supply a finite point there, or drop the sample"
            ),
            FitError::DegenerateChord { .. } => write!(
                f,
                "{fact}. Recourse: drop the duplicate point, or scale the data into the \
                 session's range"
            ),
            FitError::InvalidTolerance { .. } => write!(
                f,
                "{fact}. Recourse: ask with a finite tolerance strictly above zero"
            ),
            FitError::ParamCountMismatch { .. } => write!(
                f,
                "{fact}. Recourse: supply that, or ask through the door that takes no \
                 parameters and chord-parameterizes the data itself"
            ),
            FitError::ParamOffSupport { .. } => write!(
                f,
                "{fact}. Recourse: supply one ascending parameter inside each basis function's \
                 support, such as the knot vector's Greville abscissae"
            ),
            FitError::RaggedRows { row, width, .. } => write!(
                f,
                "{fact}. Recourse: supply {width} scalars in row {row}, or re-block the data so \
                 every row agrees"
            ),
            FitError::BudgetExhausted { .. } => write!(
                f,
                "{fact}. Recourse: fit the data in pieces, or raise FIT_REMOVAL_BUDGET() for a \
                 genuinely larger fit"
            ),
        }
    }
}

impl core::error::Error for FitError {}

/// Why the final least-squares refit was NOT applied (deterministic
/// structure information — every skip path is a documented branch, and
/// the worked-example test pins which one fires).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefitSkip {
    /// More control points than data samples (an LSQ over the interior
    /// would be underdetermined) or too few of either to build the
    /// pinned-endpoint system.
    StructureRicherThanData,
    /// The refit normal system was degenerate under the fixed
    /// elimination order — a structural statement (some control point's
    /// basis support contains no interior data site; C⁰ corners from
    /// full-multiplicity interior knots do this). The certified
    /// pipeline curve is returned instead.
    DegenerateSystem,
    /// The refit solved, but its direct certified deviation bound
    /// exceeded the tolerance (or poisoned) — the pipeline curve, whose
    /// bound already holds, is returned instead.
    BoundExceeded,
}

/// An approximation result: the fitted curve plus the certified
/// steering bound OUR semantics defines (module docs), and whether the
/// final least-squares refit was accepted within tolerance.
#[derive(Clone, Debug)]
pub struct FitOutcome<C> {
    /// The fitted curve.
    pub curve: C,
    /// The achieved sup-norm bound on deviation from the exact chord
    /// interpolant of the data (≤ the input tolerance on success).
    pub bound: f64,
    /// Whether the final LSQ refit was applied.
    pub refit_applied: bool,
    /// The skip reason when `refit_applied` is `false` (`None` exactly
    /// when it is `true`).
    pub refit_skip: Option<RefitSkip>,
}

/// The rational basis row at `t`: `(first, values)` with
/// `values[j] = N_j(t)·w_{first+j} / Σ_j N_j(t)·w_{first+j}` — the
/// `p + 1` nonzero rational basis functions, denominator accumulated
/// ascending `j` (D9). A NaN `t` has no span, and its row is the
/// evaluator's poison: `p + 1` NaN values, which no solve certifies.
fn rational_row(kv: &KnotVector, weights: &[f64], t: f64) -> (usize, Vec<f64>) {
    let Some(span) = kv.span_at(t) else {
        return (0, vec![f64::NAN; kv.degree() + 1]);
    };
    let n = basis::basis_funs(span, t);
    let first = span.first_control();
    let mut den = 0.0f64;
    for (j, nj) in n.iter().enumerate() {
        den += nj * weights[first + j];
    }
    let vals = n
        .iter()
        .enumerate()
        .map(|(j, nj)| nj * weights[first + j] / den)
        .collect();
    (first, vals)
}

/// The averaged clamped knot vector for interpolation at `degree` from
/// chord parameters (Book Eq. 9.8): `p + 1` zeros, interior
/// `u_{j+p} = (ū_j + … + ū_{j+p−1})/p` (sum ascending), `p + 1` ones.
fn averaged_knots(params: &[f64], degree: usize) -> Result<KnotVector, FitError> {
    let n = params.len();
    let mut knots = vec![0.0f64; degree + 1];
    for j in 1..(n - degree) {
        let mut s = 0.0f64;
        for u in &params[j..j + degree] {
            s += *u;
        }
        #[allow(clippy::cast_precision_loss)]
        knots.push(s / degree as f64);
    }
    knots.extend(core::iter::repeat_n(1.0, degree + 1));
    KnotVector::clamped(knots, degree).map_err(|e| FitError::Assembly(Built::new(e)))
}

/// **The averaged knots (Book Eq. 9.8) of `count` uniform shares**
/// `i / (count − 1)` at `degree`, each knot a [`Share`]: the mean of
/// `degree` consecutive shares is the one quotient
/// `(Σi) / (degree · (count − 1))`, so each interior knot is a point at
/// every scalar and the same bits the `f64` structure reads, a literal
/// at `Sym`.
///
/// For a parameterization that is structure (a station count's
/// fractions, read from no value of the model), whose knots are
/// constants of the construction; [`interpolate_columns_over`] takes
/// them. Parameters read from the model average at `T`
/// ([`interpolate_columns_in`]).
///
/// # Errors
///
/// [`FitError::TooFewPoints`] when `count < degree + 1`;
/// [`FitError::Structure`] for degree zero; and
/// [`FitError::Assembly`] where the shares' averages are not a valid
/// clamped knot vector (a count so large that neighbours round onto one
/// `f64`).
pub fn uniform_averaged_knots<T: SpanLocate>(
    count: usize,
    degree: usize,
) -> Result<Knots<T>, FitError> {
    check_degree(count, degree)?;
    let end = NonZeroUsize::new(degree + 1).unwrap_or(NonZeroUsize::MIN);
    let whole = degree * (count - 1);
    let interior = (1..(count - degree)).map(|j| {
        let sum: usize = (j..j + degree).sum();
        (T::share(Share::of(sum, whole)), NonZeroUsize::MIN)
    });
    let runs = core::iter::once((T::zero(), end))
        .chain(interior)
        .chain(core::iter::once((T::one(), end)))
        .collect();
    Knots::new(runs, degree).map_err(|e| FitError::Assembly(Built::new(e)))
}

/// A refusal of the linear system the fit built.
fn lsq(e: LsqError) -> FitError {
    FitError::Lsq(Built::new(e))
}

/// The fit's degree rule, its one home: a positive degree, and at least
/// `degree + 1` samples (the knot vector's `p + 1` clamped ends need
/// them).
fn check_degree(n: usize, degree: usize) -> Result<(), FitError> {
    if degree == 0 {
        return Err(FitError::Structure(SplineError::KnotVectorInvalid {
            reason: KnotVectorIssue::DegreeZero,
        }));
    }
    if n < degree + 1 {
        return Err(FitError::TooFewPoints {
            have: n,
            need: degree + 1,
        });
    }
    Ok(())
}

/// The fit's parameterization rule, its one home: clamped `0 → 1` and
/// strictly ascending, which is what makes the averaged knot vector
/// valid and the collocation matrix nonsingular (Schoenberg–Whitney).
/// The ends are the points `0` and `1`, and each step ascends for every
/// value it stands for ([`geom_core::structure_ascends`]): at `f64`
/// that is `a < b`, which a NaN parameter fails.
///
/// `count` is how many parameters the caller's data needs (one per point
/// or per section): a mismatch and a misordering are both
/// [`FitError::ParamCountMismatch`], whose counts tell them apart. The
/// one check of a caller's parameterization, read by every door that
/// takes one (the fits here, and `sweep`'s
/// explicit-parameter skin and loft doors).
///
/// # Errors
///
/// [`FitError::ParamCountMismatch`] when `params` is not `count` long or
/// not clamped `0 → 1` and strictly ascending.
pub fn check_parameterization<T: SpanLocate>(params: &[T], count: usize) -> Result<(), FitError> {
    if params.len() != count {
        return Err(FitError::ParamCountMismatch {
            params: params.len(),
            points: count,
        });
    }
    check_ordered(params)
}

/// The order half of [`check_parameterization`].
fn check_ordered<T: SpanLocate>(params: &[T]) -> Result<(), FitError> {
    let ordered = params.first().and_then(|u| u.point_value()) == Some(0.0)
        && params.last().and_then(|u| u.point_value()) == Some(1.0)
        && params
            .windows(2)
            .all(|w| geom_core::structure_ascends(w[0], w[1]));
    if ordered {
        Ok(())
    } else {
        Err(FitError::ParamCountMismatch {
            params: params.len(),
            points: params.len(),
        })
    }
}

/// Global B-spline interpolation of many scalar COLUMNS through one
/// shared parameterization (the §10.3 skinning solve).
///
/// `rows[k]` is the data at `params[k]` — a row of `width` scalars,
/// every column interpolated independently but through the SAME
/// collocation matrix `N_{k,j} = N_j(params[k])`, which is what makes
/// the result a tensor-product surface rather than a bundle of
/// unrelated curves. Returns the averaged knot vector and the control
/// rows (`rows.len()` of them, same width).
///
/// The solve is the exact square collocation solve ([`Collocation`],
/// a fixed-order banded LU, D9) with
/// **all columns as simultaneous right-hand sides** — one
/// factorization, so the columns cannot drift relative to each other
/// even in float. Structure selection is deterministic bit-for-bit.
///
/// The caller owns the meaning of a column: PR 10 passes homogeneous
/// `(w·x, w·y, w·z, w)` quadruples, so the interpolation happens in
/// ℝ⁴ — the Book's rational treatment — and the projective divide
/// happens once, afterwards.
///
/// # Errors
///
/// [`FitError::TooFewPoints`], [`FitError::ParamCountMismatch`] for a
/// row count that does not match the parameter count or a
/// parameterization that is not clamped `0 → 1` and ascending,
/// [`FitError::RaggedRows`] for rows of differing width,
/// [`FitError::NonFinitePoint`] naming the offending row,
/// [`FitError::Lsq`] for a degenerate collocation system,
/// [`FitError::Structure`] for degree zero, and [`FitError::Assembly`].
pub fn interpolate_columns(
    params: &[f64],
    degree: usize,
    rows: &[Vec<f64>],
) -> Result<(KnotVector, Vec<Vec<f64>>), FitError> {
    let n = params.len();
    if rows.len() != n {
        return Err(FitError::ParamCountMismatch {
            params: n,
            points: rows.len(),
        });
    }
    let width = rows.first().map_or(0, Vec::len);
    for (index, row) in rows.iter().enumerate() {
        if row.len() != width {
            return Err(FitError::RaggedRows {
                row: index,
                width,
                found: row.len(),
            });
        }
        if row.iter().any(|v| !v.is_finite()) {
            return Err(FitError::NonFinitePoint { index });
        }
    }
    let collocation = Collocation::new(params, degree)?;
    let control = collocation.solve(rows)?;
    Ok((collocation.knots, control))
}

/// [`interpolate_columns`] in the scalar `T`: the parameters, the
/// averaged knots (Book Eq. 9.8), the collocation rows and the banded
/// solve are all formed in `T`, so a parameter or a datum that is a
/// function of the variables gives knots and control rows that are
/// functions of them too. The refusals are [`interpolate_columns`]',
/// decided for every value a datum or parameter stands for: a datum
/// that is not finite ([`Real::is_bounded`](geom_core::Real::is_bounded)), a step that
/// does not ascend ([`geom_core::structure_ascends`]), and in the
/// banded solve a pivot that is not certainly nonzero
/// (`curves/banded.rs`). So at an enclosure scalar a datum or an
/// interior parameter may be wider than a point, and so may an averaged
/// knot (C6 S5c). A wide row encloses every member's (`unit_row_in`).
/// Where a parameter overlaps more than one span of the held knots, its
/// row is wider than `p + 1`, and every row is widened to the widest
/// with exact zeros (`banded_rows`). That overlap is either members
/// disagreeing on the span (at degree 3, a middle parameter beside an
/// average it enters) or the intervals' loss of the parameter's
/// correlation with the averages it enters (at degrees 1 and 2 every
/// member's parameter lies in one fixed span); the row encloses either
/// way. How far the solve over such rows reaches is
/// `work/inlane/the-fits-enclosure-solve-reaches-only-narrow-parameters.md`.
/// The knots are returned held; a carrier's door decides what it
/// admits of them. The arithmetic is [`interpolate_columns`]'s
/// operation for operation (a unit weight's product `n · 1` is `n`,
/// bit for bit), so at `f64` the two answer the same bits.
///
/// Interior averages that round onto one value merge into one run, as
/// [`interpolate_columns`]' vector holds them (`averaged_knots_in`).
///
/// # Errors
///
/// [`interpolate_columns`]'.
pub fn interpolate_columns_in<T: SpanLocate>(
    params: &[T],
    degree: usize,
    rows: &[Vec<T>],
) -> Result<(Knots<T>, Vec<Vec<T>>), FitError> {
    interpolate_columns_held(params, degree, rows, None)
}

/// [`interpolate_columns_in`] over knots the caller states in place of
/// the averages formed in `T`: for a parameterization that is structure
/// (a count's fractions, read from no value of the model), whose
/// averaged knots ([`uniform_averaged_knots`]) are constants of the
/// construction, points at every scalar.
///
/// # Errors
///
/// [`interpolate_columns_in`]'s, and [`FitError::ParamCountMismatch`]
/// for knots that are not `degree`'s over as many control rows as there
/// are parameters.
pub fn interpolate_columns_over<T: SpanLocate>(
    params: &[T],
    knots: Knots<T>,
    rows: &[Vec<T>],
) -> Result<(Knots<T>, Vec<Vec<T>>), FitError> {
    let degree = knots.degree();
    interpolate_columns_held(params, degree, rows, Some(knots))
}

fn interpolate_columns_held<T: SpanLocate>(
    params: &[T],
    degree: usize,
    rows: &[Vec<T>],
    stated: Option<Knots<T>>,
) -> Result<(Knots<T>, Vec<Vec<T>>), FitError> {
    let n = params.len();
    if rows.len() != n {
        return Err(FitError::ParamCountMismatch {
            params: n,
            points: rows.len(),
        });
    }
    let width = rows.first().map_or(0, Vec::len);
    for (index, row) in rows.iter().enumerate() {
        if row.len() != width {
            return Err(FitError::RaggedRows {
                row: index,
                width,
                found: row.len(),
            });
        }
        if row.iter().any(|v| !v.is_bounded()) {
            return Err(FitError::NonFinitePoint { index });
        }
    }
    check_ordered(params)?;
    check_degree(n, degree)?;
    let knots = match stated {
        Some(knots) => {
            if knots.degree() != degree || knots.values().len() != n + degree + 1 {
                return Err(FitError::ParamCountMismatch {
                    params: n,
                    points: knots.values().len().saturating_sub(degree + 1),
                });
            }
            knots
        }
        None => averaged_knots_in(params, degree)?,
    };
    let (first, basis) = banded_rows(params.iter().map(|u| unit_row_in(&knots, *u)), n);
    let lu = banded::factor(&first, &basis).map_err(lsq)?;
    let control = lu.solve(rows).map_err(lsq)?;
    Ok((knots, control))
}

/// [`averaged_knots`] in `T`: the same sums, ascending, divided by the
/// degree, with the clamped ends the constants `0` and `1`.
///
/// Averages that round onto one value on the value channel are one
/// breakpoint repeated, as [`averaged_knots`]' vector holds them: one
/// run, whose multiplicity is their count and whose held value is the
/// first of them. The others' values are dropped there, a held-value
/// equality decided on the value channel
/// (`work/inlane/held-value-equalities-decided-on-the-value-channel.md`).
fn averaged_knots_in<T: SpanLocate>(params: &[T], degree: usize) -> Result<Knots<T>, FitError> {
    let n = params.len();
    let end = NonZeroUsize::new(degree + 1).unwrap_or(NonZeroUsize::MIN);
    let mut runs = vec![(T::zero(), end)];
    let p = T::integer(degree);
    for j in 1..(n - degree) {
        let mut s = T::zero();
        for u in &params[j..j + degree] {
            s = s + *u;
        }
        let knot = s / p;
        match runs.last_mut() {
            Some((held, m)) if held.value_channel() == knot.value_channel() => {
                *m = m.saturating_add(1);
            }
            _ => runs.push((knot, NonZeroUsize::MIN)),
        }
    }
    match runs.last_mut() {
        Some((held, m)) if held.value_channel() == 1.0 => *m = m.saturating_add(degree + 1),
        _ => runs.push((T::one(), end)),
    }
    Knots::new(runs, degree).map_err(|e| FitError::Assembly(Built::new(e)))
}

/// [`rational_row`] at unit weights, in `T`: the basis values alive at
/// `t` over the held knots, and the column the first of them stands in.
///
/// At a point `t` over point knots, as at every point scalar, it is the
/// `f64` row's arithmetic: one span, each value divided by their sum.
///
/// Otherwise the row is an enclosure (C6 S5c). Each member's row is one
/// overlapped span's, in that span's columns and exactly zero outside
/// them, and on its own span a member's parameter lies between the
/// span's knots and its basis values lie in `[0, 1]` and sum to one. So
/// each overlapped span gives its piece at `t` clipped to the span's
/// knots, clamped to `[0, 1]`, and not divided by its sum, which is one
/// exactly in ℝ and only widens an enclosure (`enclosure_piece`). The row hulls those pieces column by column
/// ([`SpanLocate::enclosure_hull`]) with the zero a span that leaves the
/// column out gives there, from the first span's first column to the
/// last span's last: wider than `p + 1` where `t` overlaps more than one
/// span. (In the fit that zero is in the hull already: a wide average
/// never merges with another, so an interior knot a wide `t` straddles
/// has multiplicity one, and a basis function whose support ends there
/// is continuous to zero. It stays explicit so the hull is sound by
/// construction.)
fn unit_row_in<T: SpanLocate>(knots: &Knots<T>, t: T) -> (usize, Vec<T>) {
    let Some((first, last)) = knots.locate(t) else {
        return (0, vec![T::from_f64(f64::NAN); knots.degree() + 1]);
    };
    if knots.is_point() && t.point_value().is_some() {
        let n = basis::basis_funs_in(first, t);
        let mut den = T::zero();
        for nj in &n {
            den = den + *nj;
        }
        return (
            first.span().first_control(),
            n.iter().map(|nj| *nj / den).collect(),
        );
    }
    let pieces: Vec<(usize, Vec<T>)> = core::iter::once(first)
        .chain(((first.span().index() + 1)..=last.span().index()).filter_map(|s| knots.span(s)))
        .map(|span| enclosure_piece(span, t))
        .collect();
    let lo = pieces.first().map_or(0, |(f, _)| *f);
    let hi = pieces.last().map_or(0, |(f, r)| f + r.len());
    let hulled = (lo..hi)
        .map(|c| {
            pieces
                .iter()
                .map(|(f, r)| {
                    c.checked_sub(*f)
                        .and_then(|k| r.get(k).copied())
                        .unwrap_or_else(T::zero)
                })
                .reduce(SpanLocate::enclosure_hull)
                .unwrap_or_else(T::zero)
        })
        .collect();
    (lo, hulled)
}

/// One span's piece of an enclosure row (`unit_row_in`): its basis
/// values, and its first column. A member whose row this span gives has
/// its parameter between the span's knots, so the piece is formed at
/// `t` narrowed to the span's knots' brackets
/// ([`SpanLocate::clip_to`]: at `Interval` the intersection, at a dual
/// the value narrowed and `t`'s own tangent kept), and each value is
/// clamped to the `[0, 1]` every such member's is in. Inside the
/// domain, which the fit's parameters are (its ends are the points `0`
/// and `1`): the locator gives a parameter past a domain end the end
/// span's polynomial extension, which no clip encloses.
fn enclosure_piece<T: SpanLocate>(span: KnotSpan<'_, T>, t: T) -> (usize, Vec<T>) {
    let s = span.span();
    // `index + 1` is inside the vector: a span's own range invariant.
    let ends = (
        span.values()[s.index()]
            .structure_ends()
            .map(geom_core::Ends::pair),
        span.values()[s.index() + 1]
            .structure_ends()
            .map(geom_core::Ends::pair),
    );
    let clipped = match ends {
        (Some((lo, _)), Some((_, hi))) => t.clip_to(lo, hi),
        _ => t,
    };
    (
        s.first_control(),
        basis::basis_funs_in(span, clipped)
            .into_iter()
            .map(|nj| nj.max(T::zero()).min(T::one()))
            .collect(),
    )
}

/// The collocation rows as the banded factor takes them, all one width
/// (`curves/banded.rs`): each row's values in columns `first ..`, widened
/// to the widest row with exact zeros. A row keeps its first column
/// where the widened window fits in the `columns`, and otherwise starts
/// as far right as it does; either way its window holds its values, and
/// the first columns still never decrease where the rows' own do not.
/// Where every row is `p + 1` wide, as at every point scalar, the rows
/// are as they came.
fn banded_rows<T: SpanLocate>(
    rows: impl Iterator<Item = (usize, Vec<T>)>,
    columns: usize,
) -> (Vec<usize>, Vec<Vec<T>>) {
    let rows: Vec<(usize, Vec<T>)> = rows.collect();
    let width = rows.iter().map(|(_, r)| r.len()).max().unwrap_or(0);
    rows.into_iter()
        .map(|(f, r)| {
            if r.len() == width {
                return (f, r);
            }
            let start = f.min(columns.saturating_sub(width));
            let mut wide = vec![T::zero(); f - start];
            wide.extend(r);
            wide.resize(width, T::zero());
            (start, wide)
        })
        .unzip()
}

/// The factored collocation system of one parameterization at one
/// degree: the averaged knot vector (Book Eq. 9.8) and the banded LU of
/// the matrix `N_{k,j} = N_j(ū_k)` (`curves/banded.rs` says why the
/// band, why no pivoting, and why the bits are the dense
/// `geom_core::linalg::lsq::solve_square`'s).
///
/// **Factor once, interpolate many**: every curve fitted on the same
/// parameters solves against the one factorisation —
/// `NurbsCurve3::interpolate_on` and `NurbsCurve2::interpolate_on` —
/// and each gets the bits [`NurbsCurve3::interpolate_with_params`]
/// gives it, which is that same factor-and-solve.
#[derive(Clone, Debug)]
pub struct Collocation {
    params: Vec<f64>,
    knots: KnotVector,
    lu: BandedLu,
}

impl Collocation {
    /// Factor the collocation matrix of the clamped `0 → 1` strictly
    /// ascending `params` at `degree`.
    ///
    /// # Errors
    ///
    /// [`FitError::ParamCountMismatch`] for parameters that are not a
    /// clamped ascending parameterization, [`FitError::TooFewPoints`]
    /// below `degree + 1` parameters, [`FitError::Structure`]
    /// for degree zero, [`FitError::Assembly`] for a knot vector that
    /// does not validate, and
    /// [`FitError::Lsq`] for a degenerate collocation system.
    pub fn new(params: &[f64], degree: usize) -> Result<Self, FitError> {
        check_ordered(params)?;
        check_degree(params.len(), degree)?;
        Self::on_knots(params, averaged_knots(params, degree)?)
    }

    /// Factor the collocation matrix of `params` on a knot vector the
    /// caller names: one parameter per control point, ascending on the
    /// vector's own domain, each inside its basis function's support
    /// (the vector's Greville abscissae are). A curve fitted on it has
    /// those knots exactly.
    ///
    /// # Errors
    ///
    /// [`FitError::ParamCountMismatch`] where the parameters are not one
    /// per control point; [`FitError::ParamOffSupport`], naming the
    /// first parameter that is not finite, does not ascend strictly past
    /// the one before it, or lies outside its basis function's support
    /// (the domain's two ends are inside the first and last functions');
    /// and [`FitError::Lsq`] for a degenerate collocation system.
    pub fn on(params: &[f64], knots: KnotVector) -> Result<Self, FitError> {
        if params.len() != knots.control_count() {
            return Err(FitError::ParamCountMismatch {
                params: params.len(),
                points: knots.control_count(),
            });
        }
        let (list, degree, last) = (knots.knots(), knots.degree(), params.len() - 1);
        let (lo, hi) = (list[0], list[list.len() - 1]);
        let fits = |j: usize, u: f64| {
            // Basis function `j` lives on `(list[j], list[j + degree + 1])`,
            // and a clamped vector's first and last reach their domain end.
            (list[j] < u && u < list[j + degree + 1])
                || (j == 0 && u == lo)
                || (j == last && u == hi)
        };
        let ascends = |j: usize| j == 0 || params[j - 1] < params[j];
        if let Some(index) = (0..params.len()).find(|&j| !(ascends(j) && fits(j, params[j]))) {
            return Err(FitError::ParamOffSupport { index });
        }
        Self::on_knots(params, knots)
    }

    /// Factor the collocation matrix of `params` on `knots`. A clamped
    /// averaged knot vector over `n` parameters has exactly `n` control
    /// points, so the matrix is square; each row is the `degree + 1`
    /// basis values alive at its parameter, from its span's first
    /// control index.
    fn on_knots(params: &[f64], knots: KnotVector) -> Result<Self, FitError> {
        let unit = vec![1.0f64; params.len()];
        let (first, rows): (Vec<usize>, Vec<Vec<f64>>) = params
            .iter()
            .map(|u| rational_row(&knots, &unit, *u))
            .unzip();
        let lu = banded::factor(&first, &rows).map_err(lsq)?;
        Ok(Self {
            params: params.to_vec(),
            knots,
            lu,
        })
    }

    /// The parameters the system was built on.
    pub fn params(&self) -> &[f64] {
        &self.params
    }

    /// The averaged knot vector every curve fitted on this system has.
    pub fn knots(&self) -> &KnotVector {
        &self.knots
    }

    /// The degree the system was built at.
    pub fn degree(&self) -> usize {
        self.knots.degree()
    }

    fn solve(&self, rows: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, FitError> {
        self.lu.solve(rows).map_err(lsq)
    }
}

macro_rules! nurbs_fit {
    ($Curve:ident, $Point:ident, $($c:ident),+) => {
        impl $Curve<f64> {
            /// Chord-length parameters (Book Eqs. 9.4–9.5): `ū₀ = 0`,
            /// `ū_k = ū_{k−1} + |Q_k − Q_{k−1}|/total`, last pinned to
            /// exactly 1. Ascending accumulation (D9).
            fn chord_params(points: &[$Point<f64>]) -> Result<Vec<f64>, FitError> {
                for (index, q) in points.iter().enumerate() {
                    if $(!q.$c.is_finite())||+ {
                        return Err(FitError::NonFinitePoint { index });
                    }
                }
                let mut chords = Vec::with_capacity(points.len() - 1);
                let mut total = 0.0f64;
                for (k, pair) in points.windows(2).enumerate() {
                    let Ok(d) = (pair[1] - pair[0]).checked_nonzero_length() else {
                        return Err(FitError::DegenerateChord { index: k + 1 });
                    };
                    chords.push(d);
                    total += d;
                }
                let mut params = Vec::with_capacity(points.len());
                params.push(0.0);
                let mut acc = 0.0f64;
                for d in &chords {
                    acc += d / total;
                    params.push(acc);
                }
                // Pin the end exactly (accumulation rounds).
                params[points.len() - 1] = 1.0;
                Ok(params)
            }

            /// The chord-length parameters this stack would choose for
            /// `points` (Book Eqs. 9.4–9.5) — **exposed so a consumer
            /// can fit several curves on ONE shared parameterization**.
            ///
            /// That is the M5 PR 7 / OQ4 need: the ℝ⁴ SSI trace yields
            /// a 3-D curve and two pcurves that must share a parameter
            /// by *construction*, because PR 6's cache contract is
            /// `|S(P(t)) − C(t)| ≤ ε` **at the same `t`**. Fitting each
            /// with its own chord lengths would break that identity
            /// silently; taking the carrier's parameters and handing
            /// them to the pcurve fits keeps it.
            ///
            /// # Errors
            ///
            /// [`FitError::NonFinitePoint`], [`FitError::DegenerateChord`].
            pub fn chord_parameters(points: &[$Point<f64>]) -> Result<Vec<f64>, FitError> {
                if points.len() < 2 {
                    return Err(FitError::TooFewPoints {
                        have: points.len(),
                        need: 2,
                    });
                }
                Self::chord_params(points)
            }

            /// Validate explicit fitting parameters (module docs on
            /// [`Self::chord_parameters`]).
            fn check_params(points: &[$Point<f64>], params: &[f64]) -> Result<(), FitError> {
                if params.len() != points.len() {
                    return Err(FitError::ParamCountMismatch {
                        params: params.len(),
                        points: points.len(),
                    });
                }
                for (index, q) in points.iter().enumerate() {
                    if $(!q.$c.is_finite())||+ {
                        return Err(FitError::NonFinitePoint { index });
                    }
                }
                check_ordered(params)
            }

            /// [`Self::interpolate`] on **explicit** parameters — the
            /// shared-parameterization entry (see
            /// [`Self::chord_parameters`] for why it exists).
            ///
            /// # Errors
            ///
            /// [`FitError::ParamCountMismatch`] for parameters that do
            /// not describe a clamped `0 → 1` parameterization, plus
            /// every refusal [`Self::interpolate`] has.
            pub fn interpolate_with_params(
                points: &[$Point<f64>],
                degree: usize,
                params: &[f64],
            ) -> Result<Self, FitError> {
                Self::check_params(points, params)?;
                Self::solve_on(points, &Collocation::new(params, degree)?)
            }

            /// Global chord-length interpolation (the A9.1 shape): the
            /// curve of `degree` through every point, on the averaged
            /// knot vector, via the exact square collocation solve
            /// ([`Collocation`], a fixed-order banded LU).
            /// All weights are exactly 1 (fitting produces integral
            /// B-splines; rational data is not a fitting output).
            ///
            /// Structure selection is deterministic bit-for-bit (D9):
            /// same points and degree ⇒ same knots, same control bits.
            ///
            /// # Errors
            ///
            /// [`FitError`]: too few points (`degree + 1` minimum),
            /// non-finite input, a chord with no length the format holds
            /// (zero, or too short or too long to represent), a degenerate
            /// collocation system, or structure refusals.
            pub fn interpolate(points: &[$Point<f64>], degree: usize) -> Result<Self, FitError> {
                check_degree(points.len(), degree)?;
                let params = Self::chord_params(points)?;
                Self::interpolate_core(points, degree, &params)
            }

            /// Interpolation on chord parameters, whose degree the
            /// caller has checked. They are not re-checked for strict
            /// ascent: a chord too short for its share to register
            /// leaves two parameters equal, and that system goes to the
            /// solve, which refuses it if it is singular.
            fn interpolate_core(
                points: &[$Point<f64>],
                degree: usize,
                params: &[f64],
            ) -> Result<Self, FitError> {
                let knots = averaged_knots(params, degree)?;
                Self::solve_on(points, &Collocation::on_knots(params, knots)?)
            }

            /// [`Self::interpolate_with_params`] against a collocation
            /// system already factored on the same parameters — the
            /// door for fitting several curves on one parameterization
            /// with one factorisation. Same bits as
            /// [`Self::interpolate_with_params`] on
            /// `collocation.params()` at `collocation.degree()`.
            ///
            /// # Errors
            ///
            /// [`FitError::ParamCountMismatch`] when `points` and the
            /// system's parameters differ in count,
            /// [`FitError::NonFinitePoint`] at the first point with a
            /// non-finite coordinate.
            pub fn interpolate_on(
                points: &[$Point<f64>],
                collocation: &Collocation,
            ) -> Result<Self, FitError> {
                Self::check_params(points, collocation.params())?;
                Self::solve_on(points, collocation)
            }

            fn solve_on(points: &[$Point<f64>], collocation: &Collocation) -> Result<Self, FitError> {
                let rhs: Vec<Vec<f64>> = points.iter().map(|q| vec![$(q.$c),+]).collect();
                let sol = collocation.solve(&rhs)?;
                let weights = vec![1.0f64; points.len()];
                let kv = collocation.knots.clone();
                let control: Vec<$Point<f64>> = sol
                    .iter()
                    .map(|row| {
                        let mut it = row.iter().copied();
                        $(let $c = it.next().unwrap_or(f64::NAN);)+
                        $Point::new($($c),+)
                    })
                    .collect();
                Self::new(kv, control, weights).map_err(|e| FitError::Assembly(Built::new(e)))
            }

            /// Approximation with a certified steering bound — the
            /// A9.10 Type-2 loop shape under OUR bound semantics
            /// (module docs): degree-1 interpolation, then per degree
            /// `1..=degree` repeated knot-removal sweeps accepting a
            /// removal only while the accumulated bound stays within
            /// `tolerance`, degree elevation between rungs (exact in
            /// ℝ), and a final least-squares refit on the selected
            /// structure accepted under the same budget.
            ///
            /// Deterministic bit-for-bit (D9); removal work capped by
            /// [`FIT_REMOVAL_BUDGET`].
            ///
            /// # Errors
            ///
            /// [`FitError`]: the interpolation refusals,
            /// [`FitError::BudgetExhausted`] with the achieved bound,
            /// or propagated structure/solve refusals.
            pub fn approximate(
                points: &[$Point<f64>],
                degree: usize,
                tolerance: f64,
            ) -> Result<FitOutcome<Self>, FitError> {
                Self::approximate_budgeted(points, degree, tolerance, FIT_REMOVAL_BUDGET())
            }

            /// [`Self::approximate`] on **explicit** parameters — the
            /// shared-parameterization entry (see
            /// [`Self::chord_parameters`]).
            ///
            /// # Errors
            ///
            /// [`FitError::ParamCountMismatch`] plus every refusal
            /// [`Self::approximate`] has.
            pub fn approximate_with_params(
                points: &[$Point<f64>],
                degree: usize,
                tolerance: f64,
                params: &[f64],
            ) -> Result<FitOutcome<Self>, FitError> {
                Self::check_params(points, params)?;
                Self::approximate_core(points, degree, tolerance, FIT_REMOVAL_BUDGET(), Some(params))
            }

            /// [`Self::approximate`] with an explicit attempt budget —
            /// crate-internal so the public entry keeps the ONE named
            /// constant (D9) while the refusal path stays testable.
            pub(crate) fn approximate_budgeted(
                points: &[$Point<f64>],
                degree: usize,
                tolerance: f64,
                budget: usize,
            ) -> Result<FitOutcome<Self>, FitError> {
                Self::approximate_core(points, degree, tolerance, budget, None)
            }

            /// The shared body: `None` parameters means "chord-length,
            /// as always", which reproduces the previous code path bit
            /// for bit (same values, same order).
            fn approximate_core(
                points: &[$Point<f64>],
                degree: usize,
                tolerance: f64,
                budget: usize,
                given: Option<&[f64]>,
            ) -> Result<FitOutcome<Self>, FitError> {
                // `!(tolerance > 0)` is NaN-catching (NaN refuses;
                // `<= 0` would pass NaN) — the fail-loud direction.
                #[allow(clippy::neg_cmp_op_on_partial_ord)]
                if !(tolerance > 0.0) || !tolerance.is_finite() {
                    return Err(FitError::InvalidTolerance { tolerance });
                }
                if degree == 0 {
                    return Err(FitError::Structure(SplineError::KnotVectorInvalid {
                        reason: KnotVectorIssue::DegreeZero,
                    }));
                }
                let params = match given {
                    Some(p) => p.to_vec(),
                    None => Self::chord_params(points)?,
                };
                check_degree(points.len(), 1)?;
                let interp = Self::interpolate_core(points, 1, &params)?;
                let mut cur = interp.clone();
                // The reference at the current rung's degree: the
                // exact-in-ℝ elevation of the chord interpolant.
                let mut reference = interp;
                let mut bound = 0.0f64;
                let mut attempts = 0usize;
                for d in 1..=degree {
                    // Removal sweeps: retry until a full sweep accepts
                    // nothing (each removed copy shrinks the knot list,
                    // so this terminates; the budget caps it anyway).
                    loop {
                        let mut removed_any = false;
                        // Collected: the body replaces `cur`, so the
                        // candidate list must outlive the borrow.
                        let candidates: Vec<f64> =
                            cur.knots_f64_interim().interior_knots().map(|(u, _)| u).collect();
                        for u in candidates {
                            if attempts >= budget {
                                return Err(FitError::BudgetExhausted {
                                    budget,
                                    achieved: bound,
                                });
                            }
                            attempts += 1;
                            match cur.remove_knot(u, 1) {
                                Ok((cand, _)) => {
                                    // Direct certified deviation vs
                                    // the interpolant (module docs:
                                    // OUR bound semantics).
                                    let b = cand.deviation_from(&reference)?;
                                    if b <= tolerance {
                                        cur = cand;
                                        bound = b;
                                        removed_any = true;
                                    }
                                }
                                // A weight collapsing out of the
                                // positive regime refuses THAT removal;
                                // the curve stands and the sweep goes on.
                                Err(KnotAlgebraError::WeightCollapse { .. }) => {}
                                Err(e) => return Err(FitError::KnotAlgebra(Built::new(e))),
                            }
                        }
                        if !removed_any {
                            break;
                        }
                    }
                    if d < degree {
                        cur = cur.elevate_degree(1).map_err(|e| FitError::KnotAlgebra(Built::new(e)))?;
                        reference = reference.elevate_degree(1).map_err(|e| FitError::KnotAlgebra(Built::new(e)))?;
                    }
                }
                let (curve, bound, refit_skip) =
                    Self::refit_within(cur, &reference, points, &params, bound, tolerance)?;
                Ok(FitOutcome {
                    curve,
                    bound,
                    refit_applied: refit_skip.is_none(),
                    refit_skip,
                })
            }

            /// The direct certified deviation bound vs `reference`
            /// (same degree): both onto the union knot vector
            /// ([`Self::refine_to_union`] — exact in ℝ; the interior
            /// values are exact `f64` structure shared by construction,
            /// both descending from the same chord params), then the
            /// partition-of-unity control-difference bound. `f64`
            /// structure arithmetic throughout (steering grade — module
            /// docs).
            fn deviation_from(&self, reference: &Self) -> Result<f64, FitError> {
                let mut shared = Self::refine_to_union([self, reference])
                    .map_err(|e| FitError::KnotAlgebra(Built::new(e)))?
                    .into_iter();
                let (Some(a), Some(b)) = (shared.next(), shared.next()) else {
                    unreachable!(
                        "refine_to_union returns one curve per input and two went in"
                    );
                };
                Ok(a.same_structure_deviation_bound(&b))
            }

            /// The final LSQ refit (Eqs. 9.63–9.67 shape: endpoints
            /// pinned to the end samples, interior control points by
            /// least squares on the pipeline structure), accepted only
            /// if ITS direct certified deviation from the interpolant
            /// stays within tolerance (module docs). A skip returns
            /// the pipeline curve and names its path as a
            /// [`RefitSkip`] (pinned by the worked-example test).
            fn refit_within(
                cur: Self,
                reference: &Self,
                points: &[$Point<f64>],
                params: &[f64],
                bound: f64,
                tolerance: f64,
            ) -> Result<(Self, f64, Option<RefitSkip>), FitError> {
                let n_ctrl = cur.knots_f64_interim().control_count();
                let n_data = points.len();
                if n_ctrl > n_data || n_ctrl < 3 || n_data < 3 {
                    return Ok((cur, bound, Some(RefitSkip::StructureRicherThanData)));
                }
                // Borrowed, not cloned: `rational_row` locates a span
                // in this vector and evaluates the basis through it, so
                // the vector the span names should be the curve's own
                // rather than a copy of it.
                let kv = cur.knots_f64_interim();
                let weights = cur.weights().to_vec();
                let q0 = points[0];
                let qm = points[n_data - 1];
                let mut matrix = Vec::with_capacity(n_data - 2);
                let mut rhs = Vec::with_capacity(n_data - 2);
                for (u, q) in params[1..n_data - 1].iter().zip(points[1..].iter()) {
                    let (first, vals) = rational_row(&kv, &weights, *u);
                    let mut row = vec![0.0f64; n_ctrl - 2];
                    $(let mut $c = q.$c;)+
                    for (j, v) in vals.iter().enumerate() {
                        let i = first + j;
                        if i == 0 {
                            $($c -= v * q0.$c;)+
                        } else if i == n_ctrl - 1 {
                            $($c -= v * qm.$c;)+
                        } else {
                            row[i - 1] = *v;
                        }
                    }
                    matrix.push(row);
                    rhs.push(vec![$($c),+]);
                }
                // A DEGENERATE normal system skips the refit rather
                // than failing the fit: it is a structural statement
                // (some control point's basis support contains no
                // interior data site — C⁰ corners from full-mult
                // interior knots do this), the pipeline curve is
                // already certified, and the skip is deterministic
                // structure selection. Other solve refusals propagate.
                let sol = match lsq::solve_normal(&matrix, &rhs) {
                    Ok(sol) => sol,
                    Err(LsqError::LsqDegenerate { .. }) => {
                        return Ok((cur, bound, Some(RefitSkip::DegenerateSystem)));
                    }
                    Err(e) => return Err(lsq(e)),
                };
                let mut control = cur.control().to_vec();
                for (i, row) in sol.iter().enumerate() {
                    let mut it = row.iter().copied();
                    $(let $c = it.next().unwrap_or(f64::NAN);)+
                    control[i + 1] = $Point::new($($c),+);
                }
                // Endpoints re-pinned to the exact end samples.
                control[0] = q0;
                control[n_ctrl - 1] = qm;
                let refit =
                    Self::new(kv.clone(), control, weights)
                        .map_err(|e| FitError::Assembly(Built::new(e)))?;
                let refit_bound = refit.deviation_from(reference)?;
                // `!(≤)` is NaN-catching: a poisoned refit bound keeps
                // the certified pipeline curve.
                #[allow(clippy::neg_cmp_op_on_partial_ord)]
                if !(refit_bound <= tolerance) {
                    return Ok((cur, bound, Some(RefitSkip::BoundExceeded)));
                }
                Ok((refit, refit_bound, None))
            }
        }
    };
}

nurbs_fit!(NurbsCurve2, Point2, x, y);
nurbs_fit!(NurbsCurve3, Point3, x, y, z);

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// The reference the band reproduces: the same rows as a dense
    /// matrix, through the dense LU.
    fn dense_fit(params: &[f64], degree: usize, rhs: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let kv = averaged_knots(params, degree).unwrap();
        let n = params.len();
        let unit = vec![1.0f64; n];
        let mut matrix = vec![vec![0.0f64; n]; n];
        for (k, u) in params.iter().enumerate() {
            let (first, vals) = rational_row(&kv, &unit, *u);
            matrix[k][first..first + vals.len()].copy_from_slice(&vals);
        }
        lsq::solve_square(&matrix, rhs).unwrap()
    }

    /// A loop in the `z = 0` plane, its zeros of both signs, its
    /// samples unevenly spaced.
    fn planar_loop(n: usize) -> Vec<Point3<f64>> {
        (0..n)
            .map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let s = k as f64 / (n - 1) as f64;
                let a = 5.0 * (s + 0.05 * (6.0 * s).sin() / 6.0);
                let z = if k % 3 == 0 { -0.0 } else { 0.0 };
                Point3::new(
                    0.45 * a.cos(),
                    0.25 * a.sin() - 0.25 * (k % 4 == 1) as u8 as f64,
                    z,
                )
            })
            .collect()
    }

    fn bits(a: &[Vec<f64>]) -> Vec<u64> {
        a.iter().flatten().map(|v| v.to_bits()).collect()
    }

    /// The banded fit reproduces the dense solve bit for bit: on the
    /// curve doors (chord parameters, cubic and quintic, with signed
    /// zeros in the data), on the factor-once door, and on the column
    /// door with homogeneous `(w·x, w·y, w·z, w)` rows, which is how a
    /// rational fit reaches it.
    #[test]
    fn the_banded_fit_reproduces_the_dense_solve_bit_for_bit() {
        for n in [4usize, 9, 64, 257] {
            let pts = planar_loop(n);
            let params = NurbsCurve3::<f64>::chord_parameters(&pts).unwrap();
            let rhs: Vec<Vec<f64>> = pts.iter().map(|q| vec![q.x, q.y, q.z]).collect();
            for degree in [3usize, 5] {
                if n <= degree {
                    continue;
                }
                let dense = dense_fit(&params, degree, &rhs);
                let curve = NurbsCurve3::interpolate_with_params(&pts, degree, &params).unwrap();
                let got: Vec<Vec<f64>> = curve
                    .control()
                    .iter()
                    .map(|q| vec![q.x, q.y, q.z])
                    .collect();
                assert_eq!(
                    bits(&got),
                    bits(&dense),
                    "curve door, n = {n}, p = {degree}"
                );
                let chord = NurbsCurve3::interpolate(&pts, degree).unwrap();
                let chord_bits: Vec<Vec<f64>> = chord
                    .control()
                    .iter()
                    .map(|q| vec![q.x, q.y, q.z])
                    .collect();
                assert_eq!(bits(&chord_bits), bits(&dense), "chord door, n = {n}");

                let collocation = Collocation::new(&params, degree).unwrap();
                let on = NurbsCurve3::interpolate_on(&pts, &collocation).unwrap();
                assert_eq!(
                    on.knots_f64_interim(),
                    curve.knots_f64_interim(),
                    "factor-once knots, n = {n}"
                );
                let on_bits: Vec<Vec<f64>> =
                    on.control().iter().map(|q| vec![q.x, q.y, q.z]).collect();
                assert_eq!(bits(&on_bits), bits(&dense), "factor-once door, n = {n}");
                let uv: Vec<Point2<f64>> = pts.iter().map(|q| Point2::new(q.y, q.z)).collect();
                let pc = NurbsCurve2::interpolate_on(&uv, &collocation).unwrap();
                let pc_dense = dense_fit(
                    &params,
                    degree,
                    &uv.iter().map(|q| vec![q.x, q.y]).collect::<Vec<_>>(),
                );
                let pc_bits: Vec<Vec<f64>> = pc.control().iter().map(|q| vec![q.x, q.y]).collect();
                assert_eq!(
                    bits(&pc_bits),
                    bits(&pc_dense),
                    "2-D factor-once door, n = {n}"
                );

                let homogeneous: Vec<Vec<f64>> = pts
                    .iter()
                    .enumerate()
                    .map(|(k, q)| {
                        #[allow(clippy::cast_precision_loss)]
                        let w = 1.0 + 0.5 * (k as f64).sin().abs();
                        vec![w * q.x, w * q.y, w * q.z, w]
                    })
                    .collect();
                let (_, columns) = interpolate_columns(&params, degree, &homogeneous).unwrap();
                assert_eq!(
                    bits(&columns),
                    bits(&dense_fit(&params, degree, &homogeneous)),
                    "column door, homogeneous rows, n = {n}"
                );
            }
        }
    }

    /// Identity at the scale the march fits: a 4000-sample planar loop
    /// with signed zeros, carrier and pcurve-shaped columns, against the
    /// dense Doolittle (`banded::dense_reference`, pinned to
    /// `solve_square`; the plain `solve_square` is O(n³) with strided
    /// reads, too slow at this n in a debug build). Slow set.
    #[test]
    fn the_banded_fit_reproduces_the_dense_solve_at_four_thousand_samples() {
        let n = 4000;
        let pts = planar_loop(n);
        let params = NurbsCurve3::<f64>::chord_parameters(&pts).unwrap();
        let kv = averaged_knots(&params, 3).unwrap();
        let unit = vec![1.0f64; n];
        let (first, rows): (Vec<usize>, Vec<Vec<f64>>) =
            params.iter().map(|u| rational_row(&kv, &unit, *u)).unzip();
        let rhs: Vec<Vec<f64>> = pts.iter().map(|q| vec![q.x, q.y, q.z, q.y * q.x]).collect();
        let dense = crate::curves::banded::dense_reference(&first, &rows, &rhs).unwrap();
        let (_, banded) = interpolate_columns(&params, 3, &rhs).unwrap();
        assert_eq!(
            bits(&banded),
            bits(&dense),
            "n = {n}: the banded fit lost identity"
        );
    }

    /// **`Collocation::on` fits on the knots it is handed, and checks
    /// what it is handed.** On a cubic with an interior knot of full
    /// multiplicity, the Greville abscissae are one per control point,
    /// ascending, each inside its basis function's support: the fit
    /// through a curve's points there has those knots, bit for bit, and
    /// is that curve. A parameter moved out of its function's support,
    /// two out of order, and a non-finite one are each refused by index,
    /// where the bare solve would factor a singular or a meaningless
    /// system.
    #[test]
    fn collocation_on_named_knots_checks_its_parameters() {
        let knots = || {
            KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 0.6, 0.6, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap()
        };
        let list = knots().knots().to_vec();
        let greville: Vec<f64> = (0..8)
            .map(|j| {
                if list[j + 1] == list[j + 3] {
                    list[j + 1]
                } else {
                    (list[j + 1] + list[j + 2] + list[j + 3]) / 3.0
                }
            })
            .collect();
        let shape = |t: f64| Point3::new(t, (3.0 * t).sin(), (t - 0.6).abs());
        let points: Vec<Point3<f64>> = greville.iter().map(|t| shape(*t)).collect();
        let collocation = Collocation::on(&greville, knots()).unwrap();
        let fitted = NurbsCurve3::interpolate_on(&points, &collocation).unwrap();
        assert_eq!(
            fitted
                .knot_values()
                .runs()
                .flat_map(|(k, m)| core::iter::repeat_n(k, m))
                .collect::<Vec<f64>>(),
            knots().knots(),
            "the fit is on the knots it was handed"
        );
        for (t, q) in greville.iter().zip(&points) {
            assert!(
                (fitted.eval(*t) - *q).norm() <= 1e-14,
                "the fit passes through its point at {t}"
            );
        }
        // The break's parameter moved past the break: its basis function
        // ends there.
        let mut off = greville.clone();
        off[3] = 0.61;
        assert_eq!(
            Collocation::on(&off, knots()).unwrap_err(),
            FitError::ParamOffSupport { index: 3 },
            "a parameter outside its basis function's support"
        );
        let mut swapped = greville.clone();
        swapped.swap(1, 2);
        assert_eq!(
            Collocation::on(&swapped, knots()).unwrap_err(),
            FitError::ParamOffSupport { index: 2 },
            "parameters out of order"
        );
        let mut poisoned = greville.clone();
        poisoned[5] = f64::NAN;
        assert_eq!(
            Collocation::on(&poisoned, knots()).unwrap_err(),
            FitError::ParamOffSupport { index: 5 },
            "a parameter that is not a number"
        );
        assert_eq!(
            Collocation::on(&greville[..7], knots()).unwrap_err(),
            FitError::ParamCountMismatch {
                params: 7,
                points: 8
            },
            "one parameter per control point"
        );
    }

    #[test]
    fn interpolate_on_refuses_points_the_system_was_not_built_for() {
        let pts = planar_loop(12);
        let params = NurbsCurve3::<f64>::chord_parameters(&pts).unwrap();
        let collocation = Collocation::new(&params, 3).unwrap();
        assert_eq!(
            NurbsCurve3::interpolate_on(&pts[..11], &collocation).unwrap_err(),
            FitError::ParamCountMismatch {
                params: 12,
                points: 11
            }
        );
        assert_eq!(
            Collocation::new(&params[..3], 3).unwrap_err(),
            FitError::ParamCountMismatch {
                params: 3,
                points: 3
            },
            "a parameterization that does not end at 1"
        );
        let mut short = params[..3].to_vec();
        short[2] = 1.0;
        assert_eq!(
            Collocation::new(&short, 3).unwrap_err(),
            FitError::TooFewPoints { have: 3, need: 4 }
        );
    }

    /// The explicit-parameter doors refuse a non-finite point as the
    /// chord door does, naming its row, rather than solving it into
    /// NaN control points.
    #[test]
    fn the_explicit_parameter_doors_refuse_a_non_finite_point() {
        let pts = planar_loop(12);
        let params = NurbsCurve3::<f64>::chord_parameters(&pts).unwrap();
        let collocation = Collocation::new(&params, 3).unwrap();
        for bad in [f64::NAN, f64::INFINITY] {
            let mut moved = pts.clone();
            moved[5] = Point3::new(moved[5].x, bad, moved[5].z);
            assert_eq!(
                NurbsCurve3::interpolate_with_params(&moved, 3, &params).unwrap_err(),
                FitError::NonFinitePoint { index: 5 },
                "interpolate_with_params on a {bad} coordinate"
            );
            assert_eq!(
                NurbsCurve3::interpolate_on(&moved, &collocation).unwrap_err(),
                FitError::NonFinitePoint { index: 5 },
                "interpolate_on on a {bad} coordinate"
            );
        }
    }

    fn quarter_arc_samples(n: usize) -> Vec<Point3<f64>> {
        (0..n)
            .map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let theta = core::f64::consts::FRAC_PI_2 * (k as f64) / ((n - 1) as f64);
                let (s, c) = theta.sin_cos();
                Point3::new(2.5 * c, 2.5 * s, 0.0)
            })
            .collect()
    }

    /// The typed budget refusal, exercised through the crate-internal
    /// budgeted entry (the public entry keeps the named constant):
    /// a one-attempt budget on removal-rich data must expire, carrying
    /// the achieved bound (zero — nothing was accepted yet).
    #[test]
    fn budget_exhaustion_is_typed_and_carries_the_achieved_bound() {
        let pts = quarter_arc_samples(16);
        match NurbsCurve3::approximate_budgeted(&pts, 3, 1e-3, 1) {
            Err(FitError::BudgetExhausted {
                budget: 1,
                achieved,
            }) => {
                assert_eq!(achieved, 0.0);
            }
            other => panic!("expected BudgetExhausted, got {other:?}"),
        }
    }

    #[test]
    fn typed_input_refusals() {
        let pts = quarter_arc_samples(3);
        assert!(matches!(
            NurbsCurve3::interpolate(&pts, 3),
            Err(FitError::TooFewPoints { have: 3, need: 4 })
        ));
        assert!(matches!(
            NurbsCurve3::interpolate(&pts, 0),
            Err(FitError::Structure(SplineError::KnotVectorInvalid { .. }))
        ));
        let mut dup = quarter_arc_samples(5);
        dup[2] = dup[1];
        assert!(matches!(
            NurbsCurve3::interpolate(&dup, 2),
            Err(FitError::DegenerateChord { index: 2 })
        ));
        // A chord whose length overflows the format: finite points
        // 2e200 apart. Its length is not a parameter step either.
        let far = [0.0, 1.0, 2.0, 2e200, 2e200 + 1e185].map(|x| Point3::new(x, 0.0, 0.0));
        assert!(matches!(
            NurbsCurve3::interpolate(&far, 2),
            Err(FitError::DegenerateChord { index: 3 })
        ));
        // And one whose length underflows: two points 1e-170 apart.
        let tiny = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1e-170, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(3.0, 0.0, 0.0),
        ];
        assert!(matches!(
            NurbsCurve3::interpolate(&tiny, 2),
            Err(FitError::DegenerateChord { index: 2 })
        ));
        let mut bad = quarter_arc_samples(5);
        bad[3] = Point3::new(f64::NAN, 0.0, 0.0);
        assert!(matches!(
            NurbsCurve3::interpolate(&bad, 2),
            Err(FitError::NonFinitePoint { index: 3 })
        ));
        assert!(matches!(
            NurbsCurve3::approximate(&quarter_arc_samples(8), 3, f64::NAN),
            Err(FitError::InvalidTolerance { .. })
        ));
        assert!(matches!(
            NurbsCurve3::approximate(&quarter_arc_samples(8), 3, -1.0),
            Err(FitError::InvalidTolerance { .. })
        ));
    }

    /// Every `FitError` rendering names a repair — with the
    /// delegations read as the parent class reads them.
    ///
    /// `Structure` is asserted TRANSITIVELY: `SplineError` carries
    /// `every_spline_error_arm_names_a_recourse` (and, below it,
    /// `every_knot_vector_issue_arm_names_a_recourse`), which is what
    /// makes one payload here a statement about all of them — this row
    /// adds that the carrier is rendered whole and that its clause
    /// survives into the message a caller reads.
    ///
    /// `Lsq` and `KnotAlgebra` are asserted TRANSITIVELY too, as of
    /// their carriers' own enforcement rows
    /// (`geom_core::linalg::lsq`'s `every_lsq_error_arm_names_a_recourse`
    /// and `geom_core::spline::algebra`'s
    /// `every_knot_algebra_error_arm_names_a_recourse`): each arm of
    /// each carrier names one labelled repair, so a payload this test
    /// builds stands for all of them. This row adds that the carrier is
    /// rendered whole and that its repair survives into the message a
    /// caller of the public fit door reads — the five characters
    /// `"fit: "` add no second one.
    #[test]
    fn every_fit_error_arm_names_a_recourse() {
        // A vocabulary, not a part-of-speech test: an arm that names
        // the lever the caller turns satisfies the claim the same way
        // an imperative does.
        const RECOURSE_WORDS: &[&str] = &["supply", "drop", "ask", "lever", "raise", "describe"];
        let lsq = LsqError::LsqDegenerate {
            pivot_index: 2,
            pivot: 0.0,
        };
        let knot_algebra = KnotAlgebraError::Structure(SplineError::ControlCountMismatch {
            control: 3,
            expected: 4,
        });
        let structure = SplineError::KnotVectorInvalid {
            reason: KnotVectorIssue::DegreeZero,
        };
        let assembly = Built::new(SplineError::ControlCountMismatch {
            control: 3,
            expected: 4,
        });
        let arms = [
            FitError::TooFewPoints { have: 3, need: 4 },
            FitError::NonFinitePoint { index: 2 },
            FitError::DegenerateChord { index: 2 },
            FitError::InvalidTolerance {
                tolerance: f64::NAN,
            },
            FitError::Lsq(Built::new(lsq.clone())),
            FitError::Structure(structure.clone()),
            FitError::Assembly(assembly.clone()),
            FitError::KnotAlgebra(Built::new(knot_algebra.clone())),
            FitError::ParamCountMismatch {
                params: 3,
                points: 4,
            },
            FitError::ParamCountMismatch {
                params: 4,
                points: 4,
            },
            FitError::RaggedRows {
                row: 1,
                width: 3,
                found: 2,
            },
            FitError::BudgetExhausted {
                budget: FIT_REMOVAL_BUDGET(),
                achieved: 2e-3,
            },
        ];
        assert_eq!(arms.len(), 12, "an arm was added without a row here");
        assert!(
            FitError::ParamCountMismatch {
                params: 4,
                points: 4
            }
            .to_string()
            .contains("do not ascend strictly"),
            "counts that agree name the order, not a count"
        );
        for arm in &arms {
            let msg = arm.to_string();
            let fact = geom_core::spline::Fact::fact(arm).to_string();
            assert!(
                !fact.contains("Recourse") && msg.starts_with(&fact),
                "the fact is the text's prefix: {fact} | {msg}"
            );
            // A refusal of what the fit built ends at this door, on the
            // fact alone: the payload's caller-facing recourse is not
            // the user's.
            let built = match arm {
                FitError::Lsq(e) => Some((e.to_string(), KERNEL_LIMIT_RECOURSE)),
                FitError::Assembly(e) => Some((e.to_string(), KERNEL_LIMIT_RECOURSE)),
                FitError::KnotAlgebra(e) => Some((e.to_string(), KERNEL_DEFECT_ENDING)),
                _ => None,
            };
            if let Some((fact, ending)) = built {
                assert!(
                    msg.contains(&fact) && msg.ends_with(ending),
                    "the fact, then the door's ending: {msg}"
                );
                assert_eq!(
                    test_utils::refusal::recourse_markers(&msg),
                    1,
                    "not exactly one labelled repair: {msg}"
                );
                continue;
            }
            if let FitError::Structure(e) = arm {
                assert!(
                    msg.contains(&e.to_string()),
                    "carrier not rendered whole: {msg}"
                );
            }
            // One labelled repair: the arm's own, or on `Structure`
            // the carrier's, which this arm adds none to.
            assert_eq!(
                test_utils::refusal::recourse_markers(&msg),
                1,
                "not exactly one labelled repair: {msg}"
            );
            let lower = msg.to_lowercase();
            assert!(
                RECOURSE_WORDS.iter().any(|w| lower.contains(w)),
                "no recourse in: {msg}"
            );
        }
    }

    /// **Over a wide parameter the fit encloses every member's (C6
    /// S5c).** Five parameters whose middle one is `[0.495, 0.505]`, at
    /// degree 1 (the middle parameter is the interior knot) and degree 3
    /// (the one interior knot is `(0.3 + ū₂ + 0.7)/3`, beside which the
    /// members' middle parameters fall on either side). Either way the
    /// held parameter overlaps two spans of the held knots: at degree 3
    /// because the members disagree, at degree 1 because the intervals
    /// lose the parameter's correlation with the knot it is (every
    /// member's matrix is the identity there). At members across the
    /// bracket, the held knots enclose the member's averaged knots, every
    /// solved entry encloses the member's own `f64` solve (to the solve's
    /// rounding), and the middle parameter's row encloses the member's
    /// own row column by column. The widest solved entry is registered
    /// (`work/inlane/the-fits-enclosure-solve-reaches-only-narrow-parameters.md`
    /// owes a tighter solve; a looser one is red here). Red where a row
    /// over two spans reads one span alone, where a row's pieces are not
    /// clamped to the `[0, 1]` every member's values lie in, or where the
    /// enclosure loosens (a piece formed at the whole of the parameter
    /// rather than narrowed to its span's knots among them, or narrowed by
    /// the `max`/`min` envelope rather than intersected).
    #[test]
    fn over_a_wide_parameter_the_fit_encloses_every_members() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Real};
        let i = Interval::from_f64;
        let mid = Interval::from_bounds(0.495, 0.505);
        let params = [i(0.0), i(0.3), mid, i(0.7), i(1.0)];
        let data: Vec<Vec<f64>> = (0..5)
            .map(|k| {
                let k = k as f64;
                vec![k * k - 2.0 * k, (k * 0.9).cos(), 1.0 / (2.0 + k)]
            })
            .collect();
        let rows: Vec<Vec<Interval>> = data
            .iter()
            .map(|r| r.iter().map(|x| i(*x)).collect())
            .collect();
        // A row's pieces are clamped to the `[0, 1]` every member's basis
        // values lie in: unclamped, a piece past its span reaches below
        // zero over the wider `[0.45, 0.5]`.
        let wide = Interval::from_bounds(0.45, 0.5);
        let wider = [i(0.0), i(0.3), wide, i(0.7), i(1.0)];
        for degree in [1, 3] {
            let knots = averaged_knots_in(&wider, degree).unwrap();
            let (_, row) = unit_row_in(&knots, wide);
            assert!(
                row.iter().all(|v| 0.0 <= v.lo() && v.hi() <= 1.0),
                "degree {degree}: the row lies in [0, 1]: {row:?}"
            );
        }
        // Three wide parameters at degree 3: each span's piece at the
        // parameter intersected with the span's knots' brackets
        // (`SpanLocate::clip_to`), registered at S5c (0.952; 2.44 where
        // the narrowing is the `max`/`min` envelope, which reaches past
        // the parameter to a knot's far end).
        let h = 0.0005;
        let w = |c: f64| Interval::from_bounds(c - h, c + h);
        let three = [i(0.0), w(0.2), i(0.35), w(0.5), i(0.65), w(0.8), i(1.0)];
        let seven: Vec<Vec<Interval>> = (0..7).map(|k| vec![i(k as f64), i(1.0)]).collect();
        let (_, solved) = interpolate_columns_in(&three, 3, &seven).unwrap();
        let widest = solved
            .iter()
            .flatten()
            .map(|v| v.hi() - v.lo())
            .fold(0.0, f64::max);
        assert!(
            widest <= 1.05,
            "three wide parameters: the widest entry {widest}"
        );
        for degree in [1, 3] {
            let (held, solved) = interpolate_columns_in(&params, degree, &rows).unwrap();
            assert!(!held.is_point(), "degree {degree}: a wide knot is held");
            let widest = solved
                .iter()
                .flatten()
                .map(|v| v.hi() - v.lo())
                .fold(0.0, f64::max);
            // Registered at S5c, with a tenth's headroom: 0.218 at degree
            // 1, 1.95 at degree 3 (2.53 with each span's piece at the
            // whole of the parameter, 2.34 narrowed from below only).
            let register = if degree == 1 { 0.24 } else { 2.15 };
            assert!(
                widest <= register,
                "degree {degree}: the widest entry {widest} past its register {register}"
            );
            let (first, last) = held.locate(mid).unwrap();
            assert!(
                first.span().index() < last.span().index(),
                "degree {degree}: the middle parameter overlaps two spans"
            );
            for member in [0.495, 0.498, 0.5, 0.502, 0.505] {
                let at = [0.0, 0.3, member, 0.7, 1.0];
                let (kv, plain) = interpolate_columns(&at, degree, &data).unwrap();
                // The middle parameter's row, column by column, against
                // the member's own: every column it reaches, and zero in
                // the others.
                let (f, own) = unit_row_in(&Knots::from(kv.clone()), member);
                let (g, hulled) = unit_row_in(&held, mid);
                for c in 0_usize..5 {
                    let x = c
                        .checked_sub(f)
                        .and_then(|k| own.get(k).copied())
                        .unwrap_or(0.0);
                    let h = c.checked_sub(g).and_then(|k| hulled.get(k).copied());
                    // The member's `f64` row is divided by its sum, rounded.
                    assert!(
                        h.is_some_and(|h| h.lo() - 1e-15 <= x && x <= h.hi() + 1e-15)
                            || (h.is_none() && x == 0.0),
                        "degree {degree} at {member}: row column {c}: {x} outside {h:?}"
                    );
                }
                for (h, k) in held.values().iter().zip(kv.knots()) {
                    assert!(
                        h.lo() <= *k && *k <= h.hi(),
                        "degree {degree} at {member}: knot {k} in {h:?}"
                    );
                }
                for (r, (hr, pr)) in solved.iter().zip(&plain).enumerate() {
                    for (c, (h, x)) in hr.iter().zip(pr).enumerate() {
                        // The member's `f64` solve carries its own rounding.
                        let slack = 1e-12 * (1.0 + x.abs());
                        assert!(
                            h.lo() - slack <= *x && *x <= h.hi() + slack,
                            "degree {degree} at {member}: entry ({r}, {c}) {x} outside {h:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A row over three spans encloses every member's.** A quadratic
    /// over the held breakpoints `0.4` and `[0.495, 0.505]`, and the
    /// parameter `[0.35, 0.6]`, which overlaps the spans either side of
    /// both: at members across both brackets the row encloses the
    /// member's own, column by column. Red where the row hulls the first
    /// and last spans and drops the one between.
    #[test]
    fn a_row_over_three_spans_encloses_every_members() {
        use core::num::NonZeroUsize;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Real};
        let i = Interval::from_f64;
        let one = NonZeroUsize::MIN;
        let three = NonZeroUsize::new(3).unwrap();
        let held = Knots::new(
            vec![
                (i(0.0), three),
                (i(0.4), one),
                (Interval::from_bounds(0.495, 0.505), one),
                (i(1.0), three),
            ],
            2,
        )
        .unwrap();
        let t = Interval::from_bounds(0.35, 0.6);
        let (first, last) = held.locate(t).unwrap();
        assert_eq!(last.span().index() - first.span().index(), 2, "three spans");
        let (g, row) = unit_row_in(&held, t);
        for knot in [0.495, 0.5, 0.505] {
            let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, knot, 1.0, 1.0, 1.0], 2).unwrap();
            for member in [0.35, 0.38, 0.4, 0.45, 0.49, 0.5, 0.51, 0.55, 0.6] {
                let (f, own) = unit_row_in(&Knots::from(kv.clone()), member);
                for c in 0_usize..5 {
                    let x = c
                        .checked_sub(f)
                        .and_then(|k| own.get(k).copied())
                        .unwrap_or(0.0);
                    let h = c.checked_sub(g).and_then(|k| row.get(k).copied());
                    // The member's `f64` row is divided by its sum, rounded.
                    assert!(
                        h.is_some_and(|h| h.lo() - 1e-15 <= x && x <= h.hi() + 1e-15)
                            || (h.is_none() && x == 0.0),
                        "knot {knot}, member {member}: column {c}: {x} outside {h:?}"
                    );
                }
            }
        }
    }

    /// **A wide parameter over point knots takes the enclosure row.**
    /// Four parameters at degree 3 (`n = p + 1`: no interior knot, so the
    /// knots are points) whose middle two are `0.3 ± 0.05` and
    /// `0.7 ± 0.05`: the rows are clamped to `[0, 1]` and not divided by
    /// their sum, so the solve decides, and every solved entry encloses
    /// each corner member's own `f64` solve. Red where a point vector
    /// sends a wide parameter down the `f64` row's division (the
    /// division widens the rows until a pivot is undecided).
    #[test]
    fn a_wide_parameter_over_point_knots_takes_the_enclosure_row() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Real};
        let i = Interval::from_f64;
        let h = 0.05;
        let params = [
            i(0.0),
            Interval::from_bounds(0.3 - h, 0.3 + h),
            Interval::from_bounds(0.7 - h, 0.7 + h),
            i(1.0),
        ];
        let data: Vec<Vec<f64>> = (0..4).map(|k| vec![k as f64, 1.0]).collect();
        let rows: Vec<Vec<Interval>> = data
            .iter()
            .map(|r| r.iter().map(|x| i(*x)).collect())
            .collect();
        let (held, solved) = interpolate_columns_in(&params, 3, &rows).unwrap();
        assert!(held.is_point(), "no interior knot");
        for a in [0.3 - h, 0.3, 0.3 + h] {
            for b in [0.7 - h, 0.7, 0.7 + h] {
                let (_, plain) = interpolate_columns(&[0.0, a, b, 1.0], 3, &data).unwrap();
                for (hr, pr) in solved.iter().zip(&plain) {
                    for (h, x) in hr.iter().zip(pr) {
                        let slack = 1e-12 * (1.0 + x.abs());
                        assert!(
                            h.lo() - slack <= *x && *x <= h.hi() + slack,
                            "members {a}, {b}: {x} outside {h:?}"
                        );
                    }
                }
            }
        }
    }

    /// The columns' solve in `T` is [`interpolate_columns`] at `f64`,
    /// bit for bit: knots, and every control entry with its sign, on
    /// uneven parameters, at degrees 1 to 3, over data holding zeros of
    /// both signs.
    #[test]
    fn the_columns_solve_in_t_is_the_f64_solve_at_f64() {
        let params = [0.0, 0.13, 0.31, 0.5, 0.77, 0.9, 1.0];
        let rows: Vec<Vec<f64>> = params
            .iter()
            .enumerate()
            .map(|(k, u)| {
                let k = k as f64;
                vec![u * 3.0 - 1.0, (k * 0.7).sin(), -0.0, 0.0, 1.0 / (1.0 + k)]
            })
            .collect();
        let bits = |rows: &[Vec<f64>]| -> Vec<u64> {
            rows.iter().flatten().map(|x| x.to_bits()).collect()
        };
        for degree in 1..=3 {
            let (kv, plain) = interpolate_columns(&params, degree, &rows).unwrap();
            let (held, in_t) = interpolate_columns_in(&params, degree, &rows).unwrap();
            assert_eq!(
                held.structure_f64_interim().knots(),
                kv.knots(),
                "degree {degree}"
            );
            assert_eq!(bits(&in_t), bits(&plain), "degree {degree}");
        }
        // Averages that round onto one value: one run, repeated, as the
        // f64 vector holds them.
        let d = f64::EPSILON / 2.0;
        let params = [0.0, 0.5 + d, 0.5 + 2.0 * d, 0.5 + 3.0 * d, 1.0];
        let rows: Vec<Vec<f64>> = params.iter().map(|u| vec![*u, 1.0 - u]).collect();
        let (kv, plain) = interpolate_columns(&params, 2, &rows).unwrap();
        let (held, in_t) = interpolate_columns_in(&params, 2, &rows).unwrap();
        assert_eq!(
            held.structure_f64_interim().knots(),
            kv.knots(),
            "a repeated average"
        );
        assert_eq!(bits(&in_t), bits(&plain), "a repeated average");
    }
}
