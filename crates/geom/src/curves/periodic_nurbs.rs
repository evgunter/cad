//! **The periodic spline**: a closed B-spline of odd degree with no start.
//!
//! # The data
//!
//! An odd degree `p`, `n ≥ p` knots `u₀ < … < uₙ₋₁` of one turn, a
//! period `T > uₙ₋₁ − u₀`, and `n` control points `d₀ … dₙ₋₁`, all read
//! cyclically: the knot sequence continues `u_{i+kn} = u_i + k·T` and the
//! control points repeat. `d_i` is the de Boor point over the `p` knots
//! centred on `u_i`, the blossom at `(u_{i−1}, u_i, u_{i+1})` for a cubic.
//! Every knot is simple, so the curve is `C^{p−1}` at every parameter by
//! its knot structure, and no knot is a start: the data is the same under
//! a cyclic shift.
//!
//! # Reading it
//!
//! The substrate is clamped ([`geom_core::spline`]), so a reader that
//! wants a net asks for **the clamped view over a span**
//! ([`PeriodicNurbs3::clamped_view`]): the curve's restriction to
//! `[a, b]` as a clamped spline, by knot insertion at the two ends. The
//! ends are the caller's, held in the scalar, and the cut is made at them
//! there. Its interior knots are the curve's own inside the span, each
//! simple. The knots, control points and weights of the periodic form
//! itself have no accessor: a clamped reader handed them would misread
//! them.
//!
//! Two views are held. **The base opening** is the view over
//! `[u₀, u₀ + T]`: its knots are the stored ones with no arithmetic on
//! them, and its control points come from the cyclic ones by the knot
//! gaps alone, so its first and last control points are one value. A
//! certificate of the whole loop is taken on it. **The two-turn
//! opening** is the view over `[u₀, u₀ + 2T]`, whose second turn's knots
//! are `u_i + T` as the scalar rounds them; every span of at most one
//! turn that starts in the base turn lies in it, and
//! [`PeriodicNurbs3::clamped_view`] cuts each such view out of it.
//! Evaluation reads it too, at the parameter less whole periods.
//!
//! **A view is the loop to rounding, not its exact restriction, wherever
//! it leaves the base turn.** The second turn's knots are `u_i + T` as
//! the scalar rounds them, most of them inexact, and a view whole turns
//! away is cut from the opening moved on by those turns, its knots
//! rounded once more. So a view over
//! `[1 + x, …]` and the base opening over `[x, …]` are two nets whose
//! points differ by the rounding of those knots (about `1e-15` of the
//! loop's size; their `Interval` enclosures can be disjoint), and
//! [`PeriodicNurbs3::eval`] at a parameter and a view's value there are
//! likewise two readings.
//!
//! At an enclosure scalar nothing rests on their agreeing: a certificate
//! of the whole loop is taken on the base opening, and an edge past the
//! base turn is certified on its own view. At `f64`, whose every
//! certificate is a reading to rounding, one thing does: a certificate of
//! the whole loop is read for an edge whose view leaves the base turn
//! (`geom_brep::LocusCertificate`), so it stands for a view that far
//! from the net it was taken on.
//!
//! # A view that ends beside a knot
//!
//! A knot at an end's place stays outside the view (`nurbs/cut.rs`, "An
//! end at a knot"). At `Interval` a knot moved whole turns is a box a
//! rounding wide, and an end inside it is at its place.
//! A view whose end lies a few ulps from a knot that falls *inside* the
//! view holds that knot as its first or last interior one, a span that
//! narrow. The insertion is exact, but that span's control points differ
//! by less than their own rounding, so a derivative hull over it reads
//! nothing. A first span of one to three ulps has been measured to refuse the
//! certificate's tube limb on some loops, and one of four or more never
//! (`work/sectarms/a-clamped-view-ending-within-three-ulps-of-a-knot-holds-a-span-no-hull-reads.md`).
//! Nothing here moves the end onto the knot: that would charge
//! rounding, or decide a nearness, and neither is this type's to do.

use geom_core::lift::{HeldBrackets, HoldsBrackets};
use geom_core::period::Period;
use geom_core::spline::{Built, KnotVector, SpanLocate, SplineError};
use geom_core::{Interval, Point3, Real, Vec3};
use std::sync::{Arc, OnceLock};

use crate::memo::by_digest;
use geom_core::work::{Content, Held};

use super::fit::FitError;
use super::nurbs::NurbsCurve3;
use super::nurbs::cut::{End, one_quantity, touches};

/// The most turns [`PeriodicNurbs3::length_upper_bound`] sums over; a
/// stretch that meets more reads poison. It bounds the sum's cost and
/// refuses nothing a reader asks for: an edge spans at most one period,
/// so its stretch meets two turns, or three with a bracket astride an
/// end.
// work-bound: cap — the length reads as poison, which no decision admits
const MOST_TURNS: i64 = 32;

/// Why periodic data is not a periodic spline.
#[derive(Clone, Debug, PartialEq)]
pub enum PeriodicError {
    /// The degree is not odd: the cyclic data's convention centres each
    /// control point on a knot (module docs).
    Degree {
        /// The degree given.
        degree: usize,
    },
    /// The knots and the control points differ in number, or are fewer
    /// than the degree: fewer, and a clamped view's end formulas would
    /// read one control point twice.
    Count {
        /// The degree given, the fewest of each a turn holds.
        degree: usize,
        /// Knots given.
        knots: usize,
        /// Control points given.
        control: usize,
    },
    /// A knot, the period or a control coordinate is not finite.
    NonFinite,
    /// The knots do not ascend strictly, or the period does not exceed
    /// their extent.
    Order {
        /// The first knot not above its predecessor; the knot count
        /// where the period is the fault.
        index: usize,
    },
    /// An opening's clamped net refused structure.
    Opening(Built<SplineError>),
}

impl core::fmt::Display for PeriodicError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Degree { degree } => {
                write!(f, "a periodic spline's degree is odd (got {degree})")
            }
            Self::Count {
                degree,
                knots,
                control,
            } => write!(
                f,
                "a periodic spline of degree {degree} needs one control point per knot and at \
                 least {degree} of each (got {knots} knots, {control} control points)"
            ),
            Self::NonFinite => write!(f, "a periodic spline's data is not finite"),
            Self::Order { index } => write!(
                f,
                "a periodic spline's knots ascend strictly within one period (knot {index})"
            ),
            Self::Opening(e) => write!(f, "a periodic spline's opening refused: {e}"),
        }
    }
}

impl std::error::Error for PeriodicError {}

/// Why a span of a periodic spline has no clamped view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PeriodicViewError {
    /// The span is not forward, an end is not a number, or it does not
    /// lie in the two turns from the base knot.
    Span {
        /// The span asked for, in the carrier's parameter.
        asked: (f64, f64),
        /// The two turns a view is cut from, in the same parameter.
        window: (f64, f64),
    },
    /// The knot insertion at an end refused.
    Insertion {
        /// The span asked for, in the carrier's parameter.
        asked: (f64, f64),
        /// The end whose insertion refused, in the stored data's
        /// parameter; the first where the view as a whole did.
        at: f64,
    },
}

impl core::fmt::Display for PeriodicViewError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Span { asked, window } => write!(
                f,
                "a periodic spline has no clamped view over [{}, {}]: a view is a forward span \
                 inside [{}, {}]",
                asked.0, asked.1, window.0, window.1
            ),
            Self::Insertion { asked, at } => write!(
                f,
                "a periodic spline has no clamped view over [{}, {}]: the knot insertion at {at} \
                 refused",
                asked.0, asked.1
            ),
        }
    }
}

impl std::error::Error for PeriodicViewError {}

/// A periodic spline (module docs).
#[derive(Clone)]
pub struct PeriodicNurbs3<T: Real> {
    knots: Vec<T>,
    control: Vec<Point3<T>>,
    period: T,
    /// The view over `[u₀, u₀ + T]`.
    base: NurbsCurve3<T>,
    /// The view over `[u₀, u₀ + 2T]`.
    two_turns: NurbsCurve3<T>,
    /// Whether the carrier's parameter is the data's negated: the same
    /// loop run back.
    flipped: bool,
    /// The two openings the other way round. They are the data's, whichever
    /// way the loop runs, so shared by its clones and by the loop run back.
    turned: Arc<Turned<T>>,
    /// Shared by the loop's clones, and empty in every other loop.
    memo: Arc<Memo<T>>,
}

/// **A loop's openings run back** ([`NurbsCurve3::reversed`]), each made on
/// its first read outside a symbolic session
/// ([`crate::memo::session_memo`]), so what one remembers of itself lasts
/// as long as the data.
struct Turned<T: Real> {
    base: OnceLock<Held<NurbsCurve3<T>>>,
    two_turns: OnceLock<Held<NurbsCurve3<T>>>,
}

impl<T: Real> Default for Turned<T> {
    fn default() -> Self {
        Self {
            base: OnceLock::new(),
            two_turns: OnceLock::new(),
        }
    }
}

/// **What a loop remembers of itself**, each a function of the fields
/// above, which nothing mutates, and filled on its first read outside a
/// symbolic session ([`crate::memo::session_memo`]). Its speed and
/// acceleration bounds are its base opening's.
struct Memo<T: Real> {
    /// [`PeriodicNurbs3::held_scale`].
    scale: OnceLock<Held<f64>>,
    /// [`PeriodicNurbs3::held_projection`].
    projection: OnceLock<Held<Arc<PeriodicNurbs3<T::Value>>>>,
    /// [`HoldsBrackets::held_brackets`].
    brackets: OnceLock<Held<HeldBrackets<PeriodicNurbs3<Interval>>>>,
}

impl<T: Real> Default for Memo<T> {
    fn default() -> Self {
        Self {
            scale: OnceLock::new(),
            projection: OnceLock::new(),
            brackets: OnceLock::new(),
        }
    }
}

impl<T: Real> core::fmt::Debug for PeriodicNurbs3<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            knots,
            control,
            period,
            base: _,
            two_turns: _,
            flipped,
            turned: _,
            memo: _,
        } = self;
        f.debug_struct("PeriodicNurbs3")
            .field("knots", knots)
            .field("control", control)
            .field("period", period)
            .field("flipped", flipped)
            .finish_non_exhaustive()
    }
}

/// **The count of periods `shift` is**, `shift` a whole number of them to
/// rounding: structure, so the shift itself is formed in the scalar from
/// the count and the period held there ([`Period::times`]). `None` where
/// no `i32` holds the count.
fn whole_turns(shift: f64, period: f64) -> Option<i32> {
    let period = Period::new(period);
    period.turn_from(shift, -period.half())
}

/// **The control rows about the base knot, and those a clamped opening
/// has at it**, from the cyclic data by inserting the base knot `u₀` until
/// it stands `p` times (Boehm). Row `m` holds, for `s` from `0`, the
/// blossom at `s` knots before `u₀`, `u₀` itself `1 + m` times, and the
/// `p − 1 − m − s` knots after it: row `0` is the cyclic control points
/// that read `u₀`, an opening starts with the first of each row, the last
/// row's down to row `0`'s, and ends with the last of each row, row `0`'s
/// up to the last row's. Each is a convex combination of two of the row
/// before, by the knot gaps alone.
fn base_insertions<P: AsRef<[f64]>>(
    degree: usize,
    knots: &[f64],
    period: f64,
    control: &[P],
) -> Vec<Vec<Vec<f64>>> {
    let n = knots.len();
    let gap = |i: usize| {
        if i + 1 < n {
            knots[i + 1] - knots[i]
        } else {
            (knots[0] + period) - knots[n - 1]
        }
    };
    // How far the `k`th knot after the base stands from it, and before it.
    let after = |k: usize| (0..k).fold(0.0, |sum, i| sum + gap(i));
    let before = |k: usize| (n - k..n).fold(0.0, |sum, i| sum + gap(i));
    let mix = |p: &[f64], q: &[f64], wp: f64, wq: f64| -> Vec<f64> {
        let s = wp + wq;
        p.iter()
            .zip(q)
            .map(|(p, q)| (p * wp + q * wq) / s)
            .collect()
    };
    let half = (degree - 1) / 2;
    let mut rows = vec![
        (0..degree)
            .map(|s| control[(half + n - s) % n].as_ref().to_vec())
            .collect::<Vec<_>>(),
    ];
    for m in 1..degree {
        let last = &rows[m - 1];
        let row = (0..degree - m)
            .map(|s| mix(&last[s + 1], &last[s], after(degree - m - s), before(s + 1)))
            .collect();
        rows.push(row);
    }
    rows
}

/// The cyclic control rows of the periodic spline on `knots` whose value
/// at each of `sites`, one per knot and within its control point's
/// support, is that of `rows`, every column at once. No row of the system
/// reads a control row farther than `reach` from its own.
fn cyclic_control<P: AsRef<[f64]>>(
    degree: usize,
    knots: &[f64],
    period: f64,
    sites: &[f64],
    rows: &[P],
    reach: usize,
) -> Result<Vec<Vec<f64>>, FitError> {
    let n = knots.len();
    // The turn's knots with enough of the turns beside it that the
    // clamped ends are read by no site.
    let half = (degree - 1) / 2;
    let margin = degree + half + 1;
    let whole = |j: usize| (j % n, (j / n) as f64);
    #[allow(clippy::cast_precision_loss)]
    let back = margin.div_ceil(n) * n;
    let list: Vec<f64> = (back - margin..=back + n + margin)
        .map(|j| {
            let (i, turn) = whole(j);
            knots[i] + period * (turn - (back / n) as f64)
        })
        .collect();
    let ends = |k: f64| core::iter::repeat_n(k, degree);
    let kv: Vec<f64> = ends(list[0])
        .chain(list.iter().copied())
        .chain(ends(list[list.len() - 1]))
        .collect();
    let kv = KnotVector::clamped(kv, degree).map_err(|e| FitError::Assembly(Built::new(e)))?;
    let unit = vec![1.0; kv.control_count()];
    // Control `c` of the clamped list is the cyclic one whose support
    // starts `half + 1` knots before its own.
    let own = |c: usize| c + half + 1 + back - margin - degree;
    let matrix: Vec<Vec<f64>> = sites
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let (first, values) = super::fit::rational_row(&kv, &unit, s);
            let mut row = vec![0.0; 2 * reach + 1];
            for (k, v) in values.into_iter().enumerate() {
                if let Some(to) = (own(first + k) + reach)
                    .checked_sub(back + i)
                    .and_then(|j| row.get_mut(j))
                {
                    *to = v;
                }
            }
            row
        })
        .collect();
    cyclic_solve(reach, &matrix, rows).map_err(super::fit::lsq)
}

/// **The C² periodic cubic through `rows`, opened at its first
/// parameter**: [`super::fit::interpolate_columns`] for data that
/// closes, every column simultaneous. `params` runs from 0 to 1, one
/// parameter for each row and the turn's end after them; the knots are
/// the parameters. The first and last control rows are the first row
/// itself, the same bits, so the opening closes exactly.
///
/// # Errors
///
/// [`FitError::TooFewPoints`] under three rows,
/// [`FitError::ParamCountMismatch`] for parameters that are not one more
/// than the rows or do not ascend strictly from 0 to 1,
/// [`FitError::RaggedRows`], [`FitError::NonFinitePoint`],
/// [`FitError::Lsq`] and [`FitError::Assembly`].
pub fn interpolate_periodic_columns(
    params: &[f64],
    rows: &[Vec<f64>],
) -> Result<(KnotVector, Vec<Vec<f64>>), FitError> {
    // work-bound: unspendable — no loop: a degree
    const CUBIC: usize = 3;
    let n = rows.len();
    if n < CUBIC {
        return Err(FitError::TooFewPoints {
            have: n,
            need: CUBIC,
        });
    }
    let ascends = params.windows(2).all(|w| w[0] < w[1]);
    if params.len() != n + 1 || params[0] != 0.0 || params[n] != 1.0 || !ascends {
        return Err(FitError::ParamCountMismatch {
            params: params.len(),
            points: n + 1,
        });
    }
    let width = rows[0].len();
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
    let knots = &params[..n];
    let control = cyclic_control(CUBIC, knots, 1.0, knots, rows, 1)?;
    // The base knot put in once: what stands after it and before it.
    let once = &base_insertions(CUBIC, knots, 1.0, &control)[1];
    let (after, before) = (once[0].clone(), once[1].clone());
    let mut kv = vec![0.0; CUBIC + 1];
    kv.extend_from_slice(&params[1..n]);
    kv.extend([1.0; CUBIC + 1]);
    let kv = KnotVector::clamped(kv, CUBIC).map_err(|e| FitError::Assembly(Built::new(e)))?;
    let mut net = vec![rows[0].clone(), after];
    net.extend(control.into_iter().skip(1));
    net.extend([before, rows[0].clone()]);
    Ok((kv, net))
}

impl PeriodicNurbs3<f64> {
    /// The periodic spline of the odd `degree` on `knots` (one turn's,
    /// ascending), `period` and `control` (module docs for the
    /// convention).
    ///
    /// # Errors
    ///
    /// [`PeriodicError`], naming the clause.
    pub fn new(
        degree: usize,
        knots: Vec<f64>,
        control: Vec<Point3<f64>>,
        period: f64,
    ) -> Result<Self, PeriodicError> {
        let n = knots.len();
        if degree.is_multiple_of(2) {
            return Err(PeriodicError::Degree { degree });
        }
        if n != control.len() || n < degree {
            return Err(PeriodicError::Count {
                degree,
                knots: n,
                control: control.len(),
            });
        }
        let finite = knots.iter().all(|k| k.is_finite())
            && period.is_finite()
            && control
                .iter()
                .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
        if !finite {
            return Err(PeriodicError::NonFinite);
        }
        if let Some(i) = (1..n).find(|&i| knots[i] <= knots[i - 1]) {
            return Err(PeriodicError::Order { index: i });
        }
        if knots[0] + period <= knots[n - 1] {
            return Err(PeriodicError::Order { index: n });
        }
        let held: Vec<[f64; 3]> = control.iter().map(|p| p.to_array()).collect();
        let rows: Vec<Vec<Point3<f64>>> = base_insertions(degree, &knots, period, &held)
            .iter()
            .map(|row| row.iter().map(|c| Point3::new(c[0], c[1], c[2])).collect())
            .collect();
        let half = (degree - 1) / 2;
        let opening = |turns: usize| -> Result<NurbsCurve3<f64>, PeriodicError> {
            let end = knots[0] + period * turns as f64;
            let mut kv = vec![knots[0]; degree + 1];
            for turn in 0..turns {
                let shift = period * turn as f64;
                for (i, &knot) in knots.iter().enumerate() {
                    if turn + i > 0 {
                        // The base turn's knots enter as stored.
                        kv.push(if turn == 0 { knot } else { knot + shift });
                    }
                }
            }
            kv.extend(core::iter::repeat_n(end, degree + 1));
            // The points about the start, the cyclic ones no copy of the
            // base knot is read by at either end, and those about the end.
            let net: Vec<Point3<f64>> = rows
                .iter()
                .rev()
                .filter_map(|row| row.first())
                .chain((half + 1..turns * n - half).map(|j| &control[j % n]))
                .chain(rows.iter().filter_map(|row| row.last()))
                .copied()
                .collect();
            let weights = vec![1.0; net.len()];
            let kv = KnotVector::clamped(kv, degree)
                .map_err(|e| PeriodicError::Opening(Built::new(e)))?;
            NurbsCurve3::new(kv, net, weights).map_err(|e| PeriodicError::Opening(Built::new(e)))
        };
        Ok(Self {
            base: opening(1)?,
            two_turns: opening(2)?,
            knots,
            control,
            period,
            flipped: false,
            turned: Arc::default(),
            memo: Arc::default(),
        })
    }

    /// **The periodic spline of the odd `degree` on `knots` that passes
    /// through `at`'s points at its Greville abscissae** (`cyclic_greville`),
    /// one per knot: a knot's is the mean of the `degree` knots centred on
    /// it, and `at` is asked it in `[0, period)` past the first knot. The
    /// interpolant is stable whatever the knots' spacing: neighbouring
    /// spans can differ by any ratio and a datum's error grows by a small
    /// factor alone.
    ///
    /// # Errors
    ///
    /// [`FitError::NonFinitePoint`] at the first abscissa `at` answers no
    /// finite point; [`FitError::Lsq`] for a degenerate system;
    /// [`FitError::Assembly`] where the data's openings refuse structure;
    /// and, for data no periodic spline stands on ([`PeriodicError`]),
    /// [`FitError::TooFewPoints`] and [`FitError::DegenerateChord`].
    pub fn interpolate_on(
        degree: usize,
        knots: Vec<f64>,
        period: f64,
        at: impl FnMut(f64) -> Point3<f64>,
    ) -> Result<Self, FitError> {
        let sites = cyclic_greville(degree, &knots, period);
        let half = degree / 2;
        let first = knots.first().copied().unwrap_or(0.0);
        let points: Vec<Point3<f64>> = sites
            .iter()
            .map(|&s| {
                if s < first {
                    s + period
                } else if s - first >= period {
                    s - period
                } else {
                    s
                }
            })
            .map(at)
            .collect();
        Self::through(degree, knots, period, &sites, &points, 2 * half)
    }

    /// The periodic spline on `knots` whose value at each of `sites`, one
    /// per knot and within its control point's support, is that of
    /// `points`. No row reads a control point farther than `reach` from
    /// its own.
    fn through(
        degree: usize,
        knots: Vec<f64>,
        period: f64,
        sites: &[f64],
        points: &[Point3<f64>],
        reach: usize,
    ) -> Result<Self, FitError> {
        let n = knots.len();
        if n < degree || points.len() != n {
            return Err(FitError::TooFewPoints {
                have: n.min(points.len()),
                need: degree,
            });
        }
        if let Some(index) = points
            .iter()
            .position(|p| !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()))
        {
            return Err(FitError::NonFinitePoint { index });
        }
        let rows: Vec<[f64; 3]> = points.iter().map(|p| p.to_array()).collect();
        let control = cyclic_control(degree, &knots, period, sites, &rows, reach)?
            .iter()
            .map(|c| Point3::new(c[0], c[1], c[2]))
            .collect();
        Self::new(degree, knots, control, period).map_err(|e| match e {
            PeriodicError::Opening(e) => FitError::Assembly(e),
            PeriodicError::NonFinite => FitError::NonFinitePoint { index: 0 },
            PeriodicError::Count { knots, .. } => FitError::TooFewPoints {
                have: knots,
                need: degree,
            },
            PeriodicError::Degree { degree } => FitError::TooFewPoints {
                have: n,
                need: degree + 1,
            },
            PeriodicError::Order { index } => FitError::DegenerateChord { index },
        })
    }

    /// **The periodic cubic through `points`**, a closed loop's samples
    /// in order with the first not repeated: knots at the chord-length
    /// parameters, the closing chord from the last point to the first
    /// included, normalized to the period 1
    /// ([`NurbsCurve3::chord_parameters`] of the loop with its first
    /// point appended). The interpolant is the C² periodic cubic spline
    /// on those knots.
    ///
    /// # Errors
    ///
    /// [`FitError::TooFewPoints`] under three points;
    /// [`FitError::NonFinitePoint`] and [`FitError::DegenerateChord`] as
    /// the chord parameters refuse; [`FitError::Assembly`] where the
    /// fitted data's openings refuse structure.
    pub fn interpolate(points: &[Point3<f64>]) -> Result<Self, FitError> {
        let n = points.len();
        if n < 3 {
            return Err(FitError::TooFewPoints { have: n, need: 3 });
        }
        let mut closed = points.to_vec();
        closed.push(points[0]);
        Self::interpolate_with_params(points, &NurbsCurve3::<f64>::chord_parameters(&closed)?)
    }

    /// [`Self::interpolate`] at the parameters `params` in place of the
    /// chords': one for each point, and last the turn's end.
    ///
    /// # Errors
    ///
    /// As [`Self::interpolate`], and [`FitError::ParamCountMismatch`] for
    /// any other number of parameters.
    pub fn interpolate_with_params(
        points: &[Point3<f64>],
        params: &[f64],
    ) -> Result<Self, FitError> {
        let Some((end, knots)) = params.split_last().filter(|(_, k)| k.len() == points.len())
        else {
            return Err(FitError::ParamCountMismatch {
                params: params.len(),
                points: points.len(),
            });
        };
        Self::through(3, knots.to_vec(), *end - knots[0], knots, points, 1)
    }
}

/// The Greville abscissae of a turn's `knots`: for each knot the mean of
/// the `degree` knots centred on it, those of the turns beside it among
/// them.
fn cyclic_greville(degree: usize, knots: &[f64], period: f64) -> Vec<f64> {
    let n = knots.len();
    let half = degree / 2;
    (0..n)
        .map(|i| {
            // Each knot's offset from the centre, so the mean keeps the
            // centre's own value where the knots about it are even.
            let sum: f64 = (1..=half)
                .map(|k| {
                    let turns = |j: usize| (j / n) as f64 * period;
                    let on = knots[(i + k) % n] + turns(i + k) - knots[i];
                    let below = k.div_ceil(n) * n;
                    let back =
                        knots[(i + below - k) % n] + turns(i + below - k) - turns(below) - knots[i];
                    on + back
                })
                .sum();
            #[allow(clippy::cast_precision_loss)]
            let mean = sum / degree as f64;
            knots[i] + mean
        })
        .collect()
}

/// The solution of the cyclic banded system whose row `i` has
/// `rows[i][k]` in the column `i + k − reach`, columns counted round the
/// `n` unknowns, for every right-hand side at once.
///
/// The last `reach` unknowns border the rest: without them no row wraps,
/// so the leading block is an ordinary banded one and is eliminated
/// without pivoting, as `curves/banded.rs` eliminates an open fit's (the
/// leading block of a collocation at sites within their control points'
/// supports is one itself), and the border is solved dense.
fn cyclic_solve<P: AsRef<[f64]>>(
    reach: usize,
    rows: &[Vec<f64>],
    rhs: &[P],
) -> Result<Vec<Vec<f64>>, geom_core::linalg::lsq::LsqError> {
    use geom_core::linalg::lsq::{LsqError, solve_square};
    let n = rows.len();
    let m = n.saturating_sub(reach);
    let width = rhs.first().map_or(0, |r| r.as_ref().len());
    // Row `i < m` in its band, its border and its right-hand sides; the
    // border's own rows whole.
    let mut band = vec![vec![0.0; 2 * reach + 1]; m];
    let mut side = vec![vec![0.0; reach + width]; m];
    let mut last = vec![vec![0.0; n + width]; n - m];
    for (i, row) in rows.iter().enumerate() {
        for (k, &v) in row.iter().enumerate() {
            let j = (i + k + n * reach - reach) % n;
            if i >= m {
                last[i - m][j] += v;
            } else if j >= m {
                side[i][j - m] += v;
            } else {
                band[i][j + reach - i] += v;
            }
        }
        let to = if i < m {
            &mut side[i][reach..]
        } else {
            &mut last[i - m][n..]
        };
        to.copy_from_slice(rhs[i].as_ref());
    }
    for k in 0..m {
        let pivot = band[k][reach];
        if !(pivot.is_finite() && pivot != 0.0) {
            return Err(LsqError::LsqDegenerate {
                pivot_index: k,
                pivot,
            });
        }
        let (own, own_side) = (band[k].clone(), side[k].clone());
        for i in k + 1..(k + reach + 1).min(m) {
            let l = band[i][k + reach - i] / pivot;
            for j in k + 1..=k + reach {
                band[i][j + reach - i] -= l * own[j + reach - k];
            }
            for (x, y) in side[i].iter_mut().zip(&own_side) {
                *x -= l * y;
            }
        }
        for row in &mut last {
            let l = row[k] / pivot;
            for j in k + 1..(k + reach + 1).min(m) {
                row[j] -= l * own[j + reach - k];
            }
            for (x, y) in row[m..].iter_mut().zip(&own_side) {
                *x -= l * y;
            }
        }
    }
    let square: Vec<Vec<f64>> = last.iter().map(|r| r[m..n].to_vec()).collect();
    let right: Vec<Vec<f64>> = last.iter().map(|r| r[n..].to_vec()).collect();
    let border = solve_square(&square, &right)?;
    let mut x = vec![vec![0.0; width]; n];
    for (to, from) in x[m..].iter_mut().zip(&border) {
        to.copy_from_slice(from);
    }
    for i in (0..m).rev() {
        let row = (0..width)
            .map(|c| {
                let mut s = side[i][reach + c];
                for (j, from) in border.iter().enumerate() {
                    s -= side[i][j] * from[c];
                }
                for j in i + 1..(i + reach + 1).min(m) {
                    s -= band[i][j + reach - i] * x[j][c];
                }
                s / band[i][reach]
            })
            .collect();
        x[i] = row;
    }
    Ok(x)
}

/// On [`NurbsCurve3`]'s terms.
impl<T: Real> HoldsBrackets<T> for PeriodicNurbs3<T> {
    fn held_brackets(&self) -> HeldBrackets<PeriodicNurbs3<Interval>>
    where
        T: geom_core::CertifiedEnclosure,
    {
        crate::memo::session_memo(&self.memo.brackets, "brackets", self.writes(), || {
            HeldBrackets::of(self)
        })
    }
}

impl<T: Real> PeriodicNurbs3<T> {
    /// Writes the loop's own numbers: the two openings are made from them.
    fn writes(&self) -> impl FnOnce(&mut Content) {
        |to| {
            to.scalars(self.knots.iter().copied());
            to.scalars(self.control.iter().flat_map(|p| [p.x, p.y, p.z]));
            self.period.write_content(to);
            to.word(u64::from(self.flipped));
        }
    }

    /// The loop without its tangent, held with it
    /// ([`NurbsCurve3::held_projection`]).
    pub(crate) fn held_projection(&self) -> Arc<PeriodicNurbs3<T::Value>> {
        crate::memo::session_memo(&self.memo.projection, "projection", self.writes(), || {
            Arc::new(geom_core::scalar_map::MapScalar::projected(self))
        })
    }

    /// The period, in the parameter.
    pub fn period(&self) -> T {
        self.period
    }

    /// The spline's degree, odd.
    pub fn degree(&self) -> usize {
        self.base.degree()
    }

    /// How many knots, and control points, a turn holds.
    pub fn knot_count(&self) -> usize {
        self.knots.len()
    }

    /// The same loop run back: the carrier whose point at `t` is this
    /// one's at `−t`.
    #[must_use]
    pub fn reversed(&self) -> Self {
        Self {
            knots: self.knots.clone(),
            control: self.control.clone(),
            period: self.period,
            base: self.base.clone(),
            two_turns: self.two_turns.clone(),
            flipped: !self.flipped,
            turned: self.turned.clone(),
            memo: Arc::default(),
        }
    }

    /// **A test's fixture built at `U`**, every number through `f`, by
    /// the walk its record map takes: test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> PeriodicNurbs3<U> {
        self.walk_by(&geom_core::lift::Stated(f))
    }

    /// The same curve read at another scalar by a record walk: every
    /// stored value through `walk`, and the two openings by theirs
    /// (`NurbsCurve3`'s walk).
    #[must_use]
    pub(crate) fn walk_by<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> PeriodicNurbs3<W::To> {
        let f = |x| walk.of(x);
        PeriodicNurbs3 {
            knots: self.knots.iter().map(|&k| f(k)).collect(),
            control: self.control.iter().map(|p| p.map(f)).collect(),
            period: f(self.period),
            base: self.base.walk_by(walk),
            two_turns: self.two_turns.walk_by(walk),
            flipped: self.flipped,
            turned: Arc::default(),
            memo: Arc::default(),
        }
    }

    /// The same curve with every control point carried through `f`,
    /// which the caller owes affine ([`NurbsCurve3::map_points`]): the
    /// openings' control points are affine combinations of the cyclic
    /// ones, so they map with them.
    #[must_use]
    pub fn map_points(&self, f: impl Fn(Point3<T>) -> Point3<T>) -> Self {
        Self {
            knots: self.knots.clone(),
            control: self.control.iter().map(|p| f(*p)).collect(),
            period: self.period,
            base: self.base.map_points(&f),
            two_turns: self.two_turns.map_points(&f),
            flipped: self.flipped,
            turned: Arc::default(),
            memo: Arc::default(),
        }
    }

    /// **Whether `other` is this curve by value**: the cyclic data
    /// and the sense, every value one by `same`.
    pub fn same_values(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        self.flipped == other.flipped
            && self.knots.len() == other.knots.len()
            && same(self.period, other.period)
            && self
                .knots
                .iter()
                .zip(&other.knots)
                .all(|(&a, &b)| same(a, b))
            && self
                .control
                .iter()
                .zip(&other.control)
                .all(|(p, q)| same(p.x, q.x) && same(p.y, q.y) && same(p.z, q.z))
    }

    /// **[`Self::same_values`] with the two openings beside**: every number
    /// the loop is read from. The cyclic data states the openings to a
    /// rounding, and [`Self::map_points`] maps the two apart, so two loops of
    /// one cyclic data can hold openings that differ.
    #[must_use]
    pub fn same_numbers_by(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        let Self {
            knots: _,
            control: _,
            period: _,
            base,
            two_turns,
            flipped: _,
            turned: _,
            memo: _,
        } = self;
        self.same_values(other, &same)
            && base.same_values(&other.base, &same)
            && two_turns.same_values(&other.two_turns, &same)
    }

    /// The base turn `[u₀, u₀ + T]` in the carrier's parameter, on the
    /// value channel: the span of [`Self::base_opening`].
    pub fn base_span(&self) -> (f64, f64) {
        self.oriented_span(self.base.domain())
    }

    /// The two turns a clamped view lies in, in the carrier's
    /// parameter, on the value channel.
    pub fn view_window(&self) -> (f64, f64) {
        self.oriented_span(self.two_turns.domain())
    }

    fn oriented_span(&self, (lo, hi): (f64, f64)) -> (f64, f64) {
        if self.flipped { (-hi, -lo) } else { (lo, hi) }
    }

    /// The base opening in the stored data's own sense, for a reading
    /// that depends on neither the sense nor the parameter: the hull of
    /// its net, or what the net is made of. A bound on the loop's rates or
    /// its length is asked of the loop itself
    /// ([`Self::length_upper_bound`]), in its own parameter, and so is a
    /// foot ([`Self::project`]).
    pub fn whole_loop(&self) -> &NurbsCurve3<T> {
        &self.base
    }

    /// [`Self::turn_breaks`] in the scalar: the base opening's held
    /// knot values, negated and reversed on the loop run back.
    pub fn turn_breaks_in(&self) -> Vec<T> {
        let breaks: Vec<T> = self.base.knot_values().breakpoints().collect();
        if self.flipped {
            breaks.into_iter().rev().map(|k| T::zero() - k).collect()
        } else {
            breaks
        }
    }

    /// [`Self::base_span`] in the scalar: the base opening's held ends.
    pub fn base_span_in(&self) -> (T, T) {
        let (lo, hi) = self.base.knot_values().domain();
        if self.flipped {
            (T::zero() - hi, T::zero() - lo)
        } else {
            (lo, hi)
        }
    }

    /// The parameter of the stored data at the carrier's `t`.
    fn data_param(&self, t: T) -> T {
        if self.flipped { T::zero() - t } else { t }
    }
}

impl<T: SpanLocate> PeriodicNurbs3<T> {
    /// **The base turn's knot spans' ends**, ascending in the carrier's
    /// parameter, on the value channel: the schedule of a reader that
    /// samples the loop span by span. Not a clamped knot vector: the
    /// first and the last are one knot a period apart.
    pub fn turn_breaks(&self) -> Vec<f64> {
        let breaks = self
            .base
            .knot_values()
            .breakpoint_values()
            .unwrap_or_default();
        if self.flipped {
            breaks.into_iter().rev().map(|k| 0.0 - k).collect()
        } else {
            breaks
        }
    }

    /// A stored view in the carrier's sense.
    fn oriented(&self, net: NurbsCurve3<T>) -> NurbsCurve3<T> {
        if self.flipped { net.reversed() } else { net }
    }

    /// The two-turn opening in the carrier's sense, held with the loop:
    /// what a clamped view is a cut of, and so what holds the speeds a
    /// view and the next over the same knot spans both read
    /// ([`NurbsCurve3::sharing_speeds`]).
    fn run_opening(&self) -> NurbsCurve3<T> {
        self.held_oriented(&self.two_turns, &self.turned.two_turns)
    }

    /// `opening` in the carrier's sense: its clone, and on a loop run back
    /// the reversed one held in `back` ([`Turned`]).
    fn held_oriented(
        &self,
        opening: &NurbsCurve3<T>,
        back: &OnceLock<Held<NurbsCurve3<T>>>,
    ) -> NurbsCurve3<T> {
        if self.flipped {
            crate::memo::session_memo(back, "reversed", by_digest(|| opening.content()), || {
                opening.reversed()
            })
        } else {
            opening.clone()
        }
    }

    /// A certified lower bound on the speed over the whole loop
    /// ([`NurbsCurve3::speed_lower_bound`] of the base opening).
    pub fn speed_lower_bound(&self) -> geom_core::InfSpeed<T> {
        self.base.speed_lower_bound()
    }

    /// A bound on the speed over the whole loop from above
    /// ([`NurbsCurve3::speed_upper_bound`] of the base opening).
    pub fn speed_upper_bound(&self) -> geom_core::SupSpeed<T> {
        self.base.speed_upper_bound()
    }

    /// A bound on `‖C″‖` over the whole loop from above
    /// ([`NurbsCurve3::accel_upper_bound`] of the base opening): finite,
    /// the loop having no crease, and a Lipschitz constant of `C′` across
    /// any stretch of it, the turn's end included.
    pub fn accel_upper_bound(&self) -> T {
        self.base.accel_upper_bound()
    }

    /// **An upper bound on the loop's length between its parameters `a`
    /// and `b`** (either order, wherever they lie along the loop), in
    /// metres: the sum, over the turns the stretch meets, of the base
    /// opening's bound over the part in each
    /// ([`NurbsCurve3::length_upper_bound`]). A turn the stretch does not
    /// reach adds nothing, so a box and each of its members sum one
    /// expression, and the box's bound holds each member's to rounding.
    ///
    /// **Proved at `Interval`**, for the exact periodic curve on the
    /// stored data. Past the base turn that is not the curve
    /// [`Self::eval`] reads, whose knots there are rounded (module docs):
    /// the two agree to that rounding. What the base opening's own ends
    /// leave between two turns, and what falls outside the turns met, is
    /// charged at the loop's greatest speed. **At `f64`** it is the same
    /// expression in round-to-nearest, and no bound on a stretch of a few
    /// ulps: each turn's shift is rounded on its own, so about an ulp of
    /// the parameter between two turns goes uncharged.
    ///
    /// Poison where the statement refuses, at a parameter that is not a
    /// finite number, at a period with width, and on a stretch, its
    /// brackets included, that meets more than [`MOST_TURNS`] turns.
    pub fn length_upper_bound(&self, a: T, b: T) -> T {
        self.length_over_turns(a, b)
            .unwrap_or_else(|| T::from_f64(f64::NAN))
    }

    /// [`Self::length_upper_bound`], `None` where it reads poison for its
    /// parameters.
    fn length_over_turns(&self, a: T, b: T) -> Option<T> {
        let (a, b) = (self.data_param(a), self.data_param(b));
        let (lo, hi) = (a.min(b), a.max(b));
        let (from, to) = (lo.structure_ends()?.lo(), hi.structure_ends()?.hi());
        let turns = Period::new(self.period.point_value()?);
        let start = self.base.domain().0;
        let (first, last) = (turns.turn_from(from, start)?, turns.turn_from(to, start)?);
        if i64::from(last) - i64::from(first) >= MOST_TURNS {
            return None;
        }
        let period = Period::new(self.period);
        let (open, close) = self.base.knot_values().domain();
        let sup = self.base.speed_upper_bound();
        let seam = (self.period - (close - open)).max(T::zero());
        let over = |k: i32| {
            let back = period.times(k);
            self.base.length_upper_bound(lo - back, hi - back) + sup.to_meters(seam)
        };
        let outside = (open + period.times(first) - lo).max(T::zero())
            + (hi - close - period.times(last)).max(T::zero());
        Some(
            (first..=last)
                .map(over)
                .fold(sup.to_meters(outside), |acc, x| acc + x),
        )
    }

    /// **The base opening**: the clamped view over [`Self::base_span`],
    /// whose knots are the stored ones (module docs). The whole loop,
    /// once, and held with it in either sense.
    #[must_use]
    pub fn base_opening(&self) -> NurbsCurve3<T> {
        self.held_oriented(&self.base, &self.turned.base)
    }

    /// **Whether `[a, b]` is a span a clamped view stands over**: forward,
    /// and at most a period long. A whole turn is read as either of its
    /// ends rounds the other: the end a period past the start, or the start
    /// a period before the end.
    /// No, where the period is no single number.
    #[must_use]
    pub fn admits_view(&self, (a, b): (f64, f64)) -> bool {
        self.period
            .point_value()
            .is_some_and(|period| a < b && (b <= a + period || b - period <= a))
    }

    /// **The clamped view over `[a, b]`** (module docs): the curve over
    /// the span as a clamped spline in the carrier's own parameter, its
    /// interior knots the curve's own, each simple. The span is forward
    /// and at most a period long ([`Self::admits_view`]).
    ///
    /// **The view's ends are `a` and `b` themselves**, held in the
    /// scalar, and the loop is cut at them
    /// ([`NurbsCurve3::between`]): an end that moves moves the view's
    /// poles with it. A span inside [`Self::view_window`] is cut from the
    /// two-turn opening as it is. For any other the opening is moved
    /// whole turns first, each knot its own plus those turns of the
    /// period held in the scalar, so nothing is subtracted from an end.
    /// The count of turns is structure: the one that brings the start
    /// into the base turn ([`Period::at_or_above`]).
    ///
    /// A knot at an end's place is no interior knot of the view
    /// (`nurbs/cut.rs`, "An end at a knot").
    ///
    /// # Errors
    ///
    /// [`PeriodicViewError::Span`] for a span that is not forward or is
    /// longer than a period, and for an end that is no single point;
    /// [`PeriodicViewError::Insertion`] where the loop holds a knot as a
    /// box that an end lies in, where the knot insertion at an end
    /// refuses, where two moved knots inside the view round onto one
    /// value, and at an enclosure where a moved one is a box, which the
    /// carrier's door does not admit.
    pub fn clamped_view(&self, (a, b): (T, T)) -> Result<NurbsCurve3<T>, PeriodicViewError> {
        let asked = (a.value_channel(), b.value_channel());
        let (lo, hi) = self.two_turns.domain();
        let (s0, s1) = self.oriented_span(asked);
        let span = PeriodicViewError::Span {
            asked,
            window: self.view_window(),
        };
        let period = self.period.point_value().ok_or(span)?;
        if !self.admits_view(asked) {
            return Err(span);
        }
        let shift = if lo <= s0 && s1 <= hi {
            0.0
        } else {
            s0 - Period::new(period).at_or_above(s0, lo)
        };
        let (r0, r1) = if shift == 0.0 {
            (s0, s1)
        } else {
            (s0 - shift, s1 - shift)
        };
        let inside = lo <= r0 && r0 < r1 && r1 <= hi;
        if !inside {
            return Err(span);
        }
        let ends = if self.flipped {
            (self.data_param(b), self.data_param(a))
        } else {
            (a, b)
        };
        // The base turn is read off the base opening, whose knots and
        // poles no arithmetic with the period has rounded.
        let base_turn = shift == 0.0 && (r0, r1) == self.base.domain();
        let opening = if base_turn {
            &self.base
        } else {
            &self.two_turns
        };
        if base_turn {
            let (open, close) = self.base.knot_values().domain();
            if one_quantity(ends.0, open) && one_quantity(ends.1, close) {
                return Ok(self.base_opening());
            }
        }
        let by = if shift == 0.0 {
            None
        } else {
            let turns = whole_turns(shift, period).ok_or(span)?;
            Some(Period::new(self.period).times(turns))
        };
        // A knot the loop holds as a box stands on both sides of an end
        // inside it. (A knot held as a point and moved is a box a
        // rounding wide, and the end is read beside it.)
        for k in opening.knot_values().breakpoints() {
            let moved = by.map_or(k, |by| k + by);
            for (end, at) in [(ends.0, s0), (ends.1, s1)] {
                if k.point_value().is_none() && touches(moved, end) {
                    return Err(PeriodicViewError::Insertion { asked, at });
                }
            }
        }
        let piece = opening
            .between(by, ends)
            .map_err(|(end, _)| PeriodicViewError::Insertion {
                asked,
                at: if end == End::Low { s0 } else { s1 },
            })?;
        Ok(self.oriented(piece).sharing_speeds(|| self.run_opening()))
    }

    /// The data's parameter for the carrier's `t`, less the whole
    /// periods that bring its bracket's lower end into the base turn
    /// ([`Period::at_or_above`], on the value channel), so a value under
    /// a period wide reads inside the two-turn opening. Poison is
    /// returned as it is, and is the answer where no `i32` holds the
    /// count of periods.
    fn reduced(&self, t: T) -> T {
        let s = self.data_param(t);
        let (lo, _) = self.base.domain();
        let Some(period) = self.period.point_value() else {
            return s;
        };
        let Some((at, _)) = s.structure_ends().map(geom_core::Ends::pair) else {
            return s;
        };
        if !at.is_finite() {
            return s;
        }
        let folded = Period::new(period).at_or_above(at, lo);
        // Past the count the fold itself stops short of the base turn.
        if !(lo <= folded && folded <= self.two_turns.domain().1) {
            return geom_core::poison();
        }
        let shift = at - folded;
        if shift == 0.0 {
            return s;
        }
        whole_turns(shift, period).map_or_else(geom_core::poison, |turns| {
            s - Period::new(self.period).times(turns)
        })
    }

    fn oriented_vec(&self, v: Vec3<T>) -> Vec3<T> {
        if self.flipped { -v } else { v }
    }

    /// The point at `t`.
    pub fn eval(&self, t: T) -> Point3<T> {
        self.two_turns.eval(self.reduced(t))
    }

    /// The loop's rounding scale, held with it
    /// ([`NurbsCurve3::held_scale`]).
    pub(crate) fn held_scale(&self, read: impl FnOnce() -> f64) -> f64 {
        crate::memo::session_memo(&self.memo.scale, "scale", self.writes(), read)
    }

    /// The first derivative at `t`.
    pub fn deriv(&self, t: T) -> Vec3<T> {
        self.oriented_vec(self.two_turns.deriv(self.reduced(t)))
    }

    /// The point and the first derivative at `t`.
    pub fn ders1(&self, t: T) -> (Point3<T>, Vec3<T>) {
        let (p, d) = self.two_turns.ders1(self.reduced(t));
        (p, self.oriented_vec(d))
    }

    /// The second derivative at `t`.
    pub fn deriv2(&self, t: T) -> Vec3<T> {
        self.two_turns.deriv2(self.reduced(t))
    }
}

impl<T: geom_core::CertifiedBounds> PeriodicNurbs3<T> {
    /// **`p`'s foot on the loop**, over the turn [`Self::base_span`]: the
    /// projection onto the base opening, so its parameter is the
    /// carrier's own, on the loop run back too. The loop has no end, so a
    /// run that stops at an end of that opening is asked again of the turn
    /// from its middle, and the nearer of the two stands.
    #[must_use]
    pub fn project(&self, p: Point3<T>) -> super::ProjectionRun3<T> {
        use crate::projection_policy::{Along, mid};
        let run = self.base_opening().project(p);
        let Some(best) = run.best.filter(|b| matches!(b.along, Along::Edge(_))) else {
            return run;
        };
        let (lo, hi) = self.base_span();
        let past = self
            .turn_from(crate::mid_param(lo, hi))
            .map(|turn| turn.project(p));
        match past {
            Some(mut past) => match past.best.as_mut() {
                Some(near) if mid(near.distance) < mid(best.distance) => {
                    if near.t >= hi {
                        near.t -= hi - lo;
                    }
                    past
                }
                _ => run,
            },
            None => run,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp)]
mod tests {
    use super::*;

    /// An uneven loop: points of a tilted, wobbling oval at uneven angles.
    fn loop_points(n: usize) -> Vec<Point3<f64>> {
        (0..n)
            .map(|i| {
                let s = i as f64 / n as f64;
                let a = core::f64::consts::TAU
                    * (s + 0.07 * (3.0 * s * core::f64::consts::TAU).sin() / 3.0);
                Point3::new(
                    2.0 * a.cos(),
                    a.sin() + 0.3 * (2.0 * a).cos(),
                    0.5 * (3.0 * a).sin(),
                )
            })
            .collect()
    }

    fn dist(p: Point3<f64>, q: Point3<f64>) -> f64 {
        (p - q).norm()
    }

    /// A net's interior knots with their multiplicities.
    fn interior(net: &NurbsCurve3<f64>) -> Vec<(f64, usize)> {
        let runs: Vec<(f64, usize)> = net.knot_values().runs().collect();
        runs[1..runs.len() - 1].to_vec()
    }

    /// The fit passes through its points at its knots, closes on one
    /// control point, and its openings hold only simple interior knots.
    #[test]
    fn the_fit_interpolates_and_its_openings_are_simple() {
        let points = loop_points(23);
        let c = PeriodicNurbs3::interpolate(&points).unwrap();
        assert_eq!(c.period(), 1.0);
        let base = c.base_opening();
        assert_eq!(base.domain(), (0.0, 1.0));
        assert_eq!(
            dist(base.control()[0], base.control()[base.control().len() - 1]),
            0.0,
            "the loop closes on one value"
        );
        for net in [&base, &c.two_turns] {
            assert!(
                interior(net).into_iter().all(|(_, m)| m == 1),
                "an opening's interior knots are simple"
            );
        }
        let two: Vec<f64> = interior(&c.two_turns).into_iter().map(|(k, _)| k).collect();
        assert_eq!(two.len(), 2 * points.len() - 1);
        for (i, p) in points.iter().enumerate() {
            let t = c.knots[i];
            assert!(
                dist(c.eval(t), *p) < 1e-13,
                "knot {i}: {}",
                dist(c.eval(t), *p)
            );
            assert!(dist(c.eval(t + 1.0), *p) < 1e-13, "knot {i}, a turn on");
            assert!(
                dist(c.eval(t - 2.0), *p) < 1e-13,
                "knot {i}, two turns back"
            );
        }
    }

    /// The closed curve the quintic rows fit, one turn on `[0, 2)`.
    fn oval(t: f64) -> Point3<f64> {
        let a = core::f64::consts::PI * t;
        Point3::new(
            2.0 * a.cos(),
            a.sin() + 0.3 * (2.0 * a).cos(),
            0.5 * (3.0 * a).sin(),
        )
    }

    /// `n` spans round a turn of 2, each half the one before it to the
    /// middle of the turn and growing back from there, a run of halvings a
    /// placement by measured miss can make.
    fn graded(n: usize) -> Vec<f64> {
        let widths: Vec<f64> = (0..n)
            .map(|i| 0.5_f64.powi(i32::try_from(i.min(n - i)).unwrap()))
            .collect();
        let whole: f64 = widths.iter().sum();
        widths
            .iter()
            .scan(0.0, |at, w| {
                let here = *at;
                *at += 2.0 * w / whole;
                Some(here)
            })
            .collect()
    }

    /// **A quintic loop interpolates on any knots, and stably**: through
    /// its Greville points, C⁴ across the base knot, its views the curve,
    /// on five knots, on even ones and on spans halving seven times over.
    /// A perturbation of its data moves it by no more than a few times
    /// that, which interpolation at the knots themselves does not hold on
    /// the graded ones (it grows it some hundredfold).
    #[test]
    fn a_quintic_loop_stands_on_any_knots() {
        let even = |n: u32| (0..n).map(|i| 2.0 * f64::from(i) / f64::from(n)).collect();
        for (knots, close) in [(even(5), 1.0), (even(40), 1e-6), (graded(15), 1.0)] {
            let sites = cyclic_greville(5, &knots, 2.0);
            let c = PeriodicNurbs3::interpolate_on(5, knots.clone(), 2.0, oval).unwrap();
            assert_eq!((c.degree(), c.knot_count()), (5, knots.len()));
            for &s in &sites {
                let gap = dist(c.eval(s), oval(s));
                assert!(gap < 1e-13, "site {s}: {gap:e}");
            }
            let base = c.base_opening();
            assert_eq!(base.domain(), (0.0, 2.0));
            assert!(interior(&base).into_iter().all(|(_, m)| m == 1));
            let (p0, d0, a0) = base.ders(0.0);
            let (p1, d1, a1) = base.ders(2.0);
            assert_eq!(dist(p0, p1), 0.0, "the loop closes on one value");
            assert!((d0 - d1).norm() < 1e-10 * d0.norm(), "{d0:?} {d1:?}");
            assert!((a0 - a1).norm() < 1e-7 * a0.norm(), "{a0:?} {a1:?}");
            let mut sign = -1.0;
            let shaken = PeriodicNurbs3::interpolate_on(5, knots.clone(), 2.0, |t| {
                sign = -sign;
                let p = oval(t);
                Point3::new(p.x + sign * 1e-6, p.y, p.z)
            })
            .unwrap();
            let view = c.clamped_view((1.3, 2.9)).unwrap();
            assert_eq!(view.degree(), 5);
            for k in 0..=400 {
                let t = 1.3 + 1.6 * f64::from(k) / 400.0;
                assert!(dist(view.eval(t), c.eval(t)) < 1e-12, "the view at {t}");
                assert!(dist(c.eval(t), oval(t)) < close, "the curve at {t}");
                let moved = dist(c.eval(t), shaken.eval(t));
                assert!(moved < 5e-6, "at {t} the shake moves it {moved:e}");
            }
        }
    }

    /// **A loop through points at given parameters passes each at its
    /// own**, and wants one a point and the turn's end.
    #[test]
    fn a_loop_through_points_stands_at_the_parameters_given() {
        let params = [0.0, 0.3, 0.5, 0.9, 1.4, 1.7, 2.0];
        let points: Vec<_> = params[..6].iter().map(|&t| oval(t)).collect();
        let c = PeriodicNurbs3::interpolate_with_params(&points, &params).unwrap();
        assert_eq!((c.degree(), c.period()), (3, 2.0));
        for (p, &t) in points.iter().zip(&params) {
            assert!(dist(c.eval(t), *p) < 1e-13, "at {t}");
        }
        assert!(matches!(
            PeriodicNurbs3::interpolate_with_params(&points, &params[..6]),
            Err(FitError::ParamCountMismatch {
                params: 6,
                points: 6
            })
        ));
    }

    /// An even degree has no knot at a control point's centre, and a turn
    /// of fewer knots than the degree reads one control point twice.
    #[test]
    fn a_loops_degree_is_odd_and_at_most_its_knots() {
        let p = Point3::new(0.0, 0.0, 0.0);
        let knots = |n: u32| (0..n).map(f64::from).collect::<Vec<_>>();
        assert_eq!(
            PeriodicNurbs3::new(4, knots(8), vec![p; 8], 8.0).err(),
            Some(PeriodicError::Degree { degree: 4 })
        );
        assert_eq!(
            PeriodicNurbs3::new(5, knots(4), vec![p; 4], 4.0).err(),
            Some(PeriodicError::Count {
                degree: 5,
                knots: 4,
                control: 4
            })
        );
        assert!(PeriodicNurbs3::new(5, knots(5), vec![p; 5], 5.0).is_ok());
    }

    /// A parameter a turn on is read a turn back: the point in the
    /// second turn is the base opening's, to the rounding of the
    /// second turn's knots.
    #[test]
    fn a_parameter_a_turn_on_reads_the_base_turn() {
        let c = PeriodicNurbs3::interpolate(&loop_points(23)).unwrap();
        let base = c.base_opening();
        for k in 1..40 {
            let x = f64::from(k) / 40.0;
            for turn in [1.0, 2.0, -1.0, 5.0] {
                let gap = dist(c.eval(x + turn), base.eval(x));
                assert!(gap < 1e-13, "x = {x}, turn {turn}: {gap:e}");
            }
        }
    }

    /// The loop is C² across its base knot: the two ends of the base
    /// opening agree in point, first and second derivative.
    #[test]
    fn the_base_knot_is_no_start() {
        let c = PeriodicNurbs3::interpolate(&loop_points(17)).unwrap();
        let base = c.base_opening();
        let (p0, d0, a0) = base.ders(0.0);
        let (p1, d1, a1) = base.ders(1.0);
        assert_eq!(dist(p0, p1), 0.0);
        assert!((d0 - d1).norm() < 1e-11 * d0.norm(), "{:?} {:?}", d0, d1);
        assert!((a0 - a1).norm() < 1e-9 * a0.norm(), "{:?} {:?}", a0, a1);
        // And a shifted loop is the same curve: the fit has no start.
        let mut shifted = loop_points(17);
        shifted.rotate_left(5);
        let s = PeriodicNurbs3::interpolate(&shifted).unwrap();
        let offset = c.knots[5];
        for k in 0..40 {
            let t = k as f64 / 40.0;
            let gap = dist(c.eval(offset + t), s.eval(t));
            assert!(gap < 1e-12, "t = {t}: {gap}");
        }
    }

    /// A clamped view is the curve over its span, on simple knots,
    /// across the base knot's copy and from a knot exactly.
    #[test]
    fn a_clamped_view_is_the_curve_over_its_span() {
        let c = PeriodicNurbs3::interpolate(&loop_points(23)).unwrap();
        let knot = c.knots[9];
        for (a, b) in [
            (0.3, 1.2),
            (0.71, 1.71),
            (knot, knot + 1.0),
            (0.0, 0.4),
            (1.5, 2.0),
            // Past the two turns from the base knot, and before it: cut
            // from the opening moved on whole turns.
            (1.7, 2.2),
            (2.3, 3.1),
            (-0.4, 0.3),
            (-3.25, -2.5),
        ] {
            let view = c.clamped_view((a, b)).unwrap();
            assert_eq!(view.domain(), (a, b));
            assert!(interior(&view).into_iter().all(|(_, m)| m == 1));
            for k in 0..=50 {
                let t = a + (b - a) * f64::from(k) / 50.0;
                let gap = dist(view.eval(t), c.eval(t));
                assert!(gap < 1e-13, "[{a}, {b}] at {t}: {gap}");
            }
        }
        // A view from a knot holds that knot as its end, not inside.
        let view = c.clamped_view((knot, knot + 1.0)).unwrap();
        assert_eq!(interior(&view).len(), c.knot_count() - 1);
        assert!(matches!(
            c.clamped_view((0.5, 2.7)),
            Err(PeriodicViewError::Span { .. })
        ));
        assert!(matches!(
            c.clamped_view((0.5, 0.5)),
            Err(PeriodicViewError::Span { .. })
        ));
    }

    /// **A whole turn has a view whichever end was placed from the other**:
    /// `(b − 1, b)`, where `(b − 1) + 1` rounds an ulp under `b`, as it
    /// does for the edge of two crossed rods, and `(a, a + 1)`, either
    /// sense. An ulp more than either is longer than a turn and has none.
    #[test]
    fn a_whole_turn_placed_from_either_end_has_a_view() {
        let c = PeriodicNurbs3::interpolate(&loop_points(23)).unwrap();
        let end = 0.431_976_387_882_247_4;
        let start = end - 1.0;
        assert!(start + 1.0 < end, "the sum rounds under the end");
        for (c, spans) in [
            (c.clone(), [(start, end), (0.3, 1.3)]),
            (c.reversed(), [(-end, -start), (-1.3, -0.3)]),
        ] {
            for (a, b) in spans {
                let view = c
                    .clamped_view((a, b))
                    .unwrap_or_else(|e| panic!("({a}, {b}): {e:?}"));
                assert_eq!(view.domain(), (a, b));
                for k in 0..=50 {
                    let t = a + (b - a) * f64::from(k) / 50.0;
                    let gap = dist(view.eval(t), c.eval(t));
                    assert!(gap < 1e-13, "({a}, {b}) at {t}: {gap}");
                }
            }
        }
        for (a, b) in [(start, end.next_up()), (0.3, 1.3f64.next_up())] {
            assert!(!c.admits_view((a, b)), "({a}, {b})");
        }
    }

    /// The reversed carrier is the same loop at the negated parameter,
    /// its views the forward views run back.
    #[test]
    fn the_reversed_carrier_reads_the_negated_parameter() {
        let c = PeriodicNurbs3::interpolate(&loop_points(19)).unwrap();
        let r = c.reversed();
        assert_eq!(r.base_span(), (-1.0, 0.0));
        for k in 0..=30 {
            let t = -1.7 + 1.9 * f64::from(k) / 30.0;
            assert_eq!(dist(r.eval(t), c.eval(-t)), 0.0);
            assert_eq!((r.deriv(t) + c.deriv(-t)).norm(), 0.0);
            assert_eq!((r.deriv2(t) - c.deriv2(-t)).norm(), 0.0);
        }
        let view = r.clamped_view((-1.4, -0.6)).unwrap();
        assert_eq!(view.domain(), (-1.4, -0.6));
        for k in 0..=20 {
            let t = -1.4 + 0.8 * f64::from(k) / 20.0;
            assert!(dist(view.eval(t), c.eval(-t)) < 1e-13);
        }
        // The run-back loop's knot spans, ascending in its own parameter.
        let (fwd, back) = (c.turn_breaks_in(), r.turn_breaks_in());
        assert_eq!(r.turn_breaks(), back);
        assert!(back.windows(2).all(|w| w[0] < w[1]), "{back:?}");
        let mirrored: Vec<f64> = fwd.iter().rev().map(|k| -k).collect();
        assert_eq!(back, mirrored);
        assert!(r.reversed().same_values(&c, |a, b| a == b));
        assert!(!r.same_values(&c, |a, b| a == b));
    }

    /// A foot is in the carrier's own parameter in either sense: the loop
    /// evaluated there is the point, and lies on the view cut about it.
    #[test]
    fn a_foot_is_in_the_carriers_own_parameter() {
        let c = PeriodicNurbs3::interpolate(&loop_points(19)).unwrap();
        for c in [c.reversed(), c] {
            let (lo, hi) = c.base_span();
            for k in 1..20 {
                let t = lo + (hi - lo) * f64::from(k) / 20.0;
                let foot = c.project(c.eval(t)).best.unwrap();
                assert!((foot.t - t).abs() < 1e-9, "{} for {t}", foot.t);
                assert!(dist(c.eval(foot.t), c.eval(t)) < 1e-12);
                let view = c.clamped_view((foot.t - 0.1, foot.t + 0.1)).unwrap();
                assert!(dist(view.eval(foot.t), c.eval(t)) < 1e-12);
            }
            // A foot a hair to either side of the loop's own start.
            for off in [-1e-6, 1e-6] {
                let foot = c.project(c.eval(lo + off)).best.unwrap();
                assert!(foot.distance < 1e-14, "{} at {off}", foot.distance);
                assert!((lo..=hi).contains(&foot.t), "{} at {off}", foot.t);
            }
        }
    }

    /// A foot beside the loop's start is found where the base turn's length
    /// rounds longer than the period, so that the turn from its middle has
    /// to be stated by the period.
    #[test]
    fn a_foot_beside_the_start_is_found_where_the_turn_rounds_long() {
        let fit = PeriodicNurbs3::interpolate(&loop_points(19)).unwrap();
        let (start, period) = (0.15_f64, 0.14_f64);
        let knots: Vec<f64> = fit.knots.iter().map(|k| start + k * period).collect();
        let c = PeriodicNurbs3::new(fit.degree(), knots, fit.control.clone(), period).unwrap();
        let (lo, hi) = c.base_span();
        let middle = crate::mid_param(lo, hi);
        assert!(
            !c.admits_view((middle, middle + (hi - lo))),
            "the base turn's own length is over a period here"
        );
        for c in [c.reversed(), c] {
            let (lo, _) = c.base_span();
            for off in [-1e-6, 1e-6] {
                let foot = c.project(c.eval(lo + off)).best.unwrap();
                assert!(foot.distance < 1e-9, "{} at {off}", foot.distance);
            }
        }
    }

    /// A whole turn on the run-back loop reads wherever it starts: its end
    /// is the start plus the period as the caller's parameter rounds it,
    /// whose negation may stand an ulp past the negated start's turn.
    #[test]
    fn a_whole_turn_of_the_run_back_loop_reads_as_its_sum_rounds() {
        let r = PeriodicNurbs3::interpolate(&loop_points(19))
            .unwrap()
            .reversed();
        let a = -0.456_177_391_716_567_74_f64;
        assert!(
            -a > -(a + 1.0) + 1.0,
            "the negated span is a hair over a turn"
        );
        let view = r.clamped_view((a, a + 1.0));
        assert!(view.is_ok(), "{view:?}");
    }

    /// A view that starts an ulp under a knot keeps the knot inside, as
    /// a first span that narrow: the insertion is exact, and nothing
    /// moves the start onto the knot. One an ulp over it leaves the
    /// knot out.
    #[test]
    fn a_view_beside_a_knot_keeps_the_exact_insertion() {
        let c = PeriodicNurbs3::interpolate(&loop_points(23)).unwrap();
        let (knot, next) = (c.knots[9], c.knots[10]);
        let (under, over) = (knot.next_down(), knot.next_up());
        for (start, first) in [(under, knot), (over, next), (knot, next)] {
            let view = c.clamped_view((start, start + 0.5)).unwrap();
            assert_eq!(view.domain(), (start, start + 0.5));
            assert_eq!(interior(&view)[0].0, first, "start {start:e}");
            assert!(dist(view.eval(start), c.eval(start)) < 1e-13);
        }
    }

    /// **A view of a loop is polynomial**, its weights one, where its start
    /// lies a rounding below the loop's base knot too: at `f64` and at a dual
    /// whose end moves, on the loop and on it run back. Red where a weight is
    /// blended at a ratio a rounding under zero, whose two parts do not sum
    /// to one.
    #[test]
    fn a_view_that_starts_a_rounding_below_the_base_knot_keeps_unit_weights() {
        use geom_core::Dual64;
        for points in 7..40 {
            let c = loop_at(points, (0.0, 1.0));
            for start in [0.3 - 0.1 * 3.0, -(2.0_f64.powi(-55)), -1e-17] {
                assert!(start < 0.0, "{start:e}");
                for c in [c.reversed(), c.clone()] {
                    let (a, b) = c.oriented_span((start, 0.61));
                    let view = c.clamped_view((a, b)).unwrap();
                    assert_eq!(view.constant_weight(), Some(1.0), "{points}: [{a:e}, {b}]");
                    let dual = c.fixture_at(Dual64::constant);
                    let view = dual
                        .clamped_view((Dual64::new(a, 0.7), Dual64::new(b, -0.4)))
                        .unwrap();
                    assert_eq!(view.constant_weight(), Some(1.0), "{points}: [{a:e}, {b}]");
                }
            }
        }
    }

    /// A whole turn from a knot's second-turn copy reads, with the knot at
    /// the view's own end left out of it.
    #[test]
    fn a_whole_turn_from_a_knots_second_turn_copy_reads() {
        let c = PeriodicNurbs3::interpolate(&loop_points(265)).unwrap();
        for &u in &c.knots[1..] {
            let s0 = u + 1.0;
            assert!(c.clamped_view((u, u + 1.0)).is_ok());
            assert!(c.clamped_view((s0, 2.0)).is_ok());
            let view = c.clamped_view((s0, s0 + 1.0));
            assert!(view.is_ok(), "u = {u:e}: {view:?}");
            let view = view.unwrap();
            assert_eq!(view.domain(), (s0, s0 + 1.0));
            assert!(interior(&view).iter().all(|k| k.1 == 1));
            let mid = s0 + 0.37;
            assert!(dist(view.eval(mid), c.eval(mid)) < 1e-12, "u = {u:e}");
        }
    }

    /// A period that is no power of two, from a base knot off zero:
    /// views and points whole turns away fold by the period's own rule.
    #[test]
    fn a_non_unit_period_folds_whole_turns() {
        let fit = PeriodicNurbs3::interpolate(&loop_points(13)).unwrap();
        let (lo, t) = (0.3, 0.7);
        let knots: Vec<f64> = fit.knots.iter().map(|k| lo + k * t).collect();
        let c = PeriodicNurbs3::new(3, knots, fit.control.clone(), t).unwrap();
        for (a, b) in [
            (lo + 2.0 * t, lo + 2.5 * t),
            (lo + 3.0 * t, lo + 3.5 * t),
            (lo - t, lo - 0.5 * t),
            (lo - 2.0 * t, lo - 1.5 * t),
            (lo + 1.5 * t, lo + 2.4 * t),
            (lo + 7.0 * t, lo + 7.9 * t),
        ] {
            let view = c.clamped_view((a, b));
            assert!(view.is_ok(), "[{a}, {b}]: {view:?}");
            let view = view.unwrap();
            assert!(interior(&view).iter().all(|k| k.1 == 1), "[{a}, {b}]");
            for k in 0..=20 {
                let s = a + (b - a) * f64::from(k) / 20.0;
                assert!(dist(view.eval(s), c.eval(s)) < 1e-12, "[{a}, {b}] at {s}");
            }
        }
        // A point an ulp under a turn's end is the point at that end.
        for m in 1..6 {
            let edge = lo + f64::from(m) * t;
            let gap = dist(c.eval(edge.next_down()), c.eval(edge));
            assert!(gap < 1e-9, "turn {m}: {gap:e}");
        }
    }

    /// **A parameter more turns away than an `i32` counts reads poison**,
    /// as its view refuses: the two-turn opening read outside its domain
    /// is no point of the loop. One turn fewer still reads.
    #[test]
    fn a_parameter_past_the_count_of_turns_reads_poison() {
        let c = PeriodicNurbs3::interpolate(&loop_points(11)).unwrap();
        let last = f64::from(i32::MAX - 1);
        assert!(dist(c.eval(last + 0.25), c.eval(0.25)) < 1e-12);
        for back in [false, true] {
            let c = if back { c.reversed() } else { c.clone() };
            for t in [last + 1.25, last + 2.25, -last - 2.25, 1e12] {
                let (p, d) = c.ders1(t);
                assert!(p.x.is_nan() && d.x.is_nan(), "at {t}: {p:?}, {d:?}");
                assert!(c.clamped_view((t, t + 0.25)).is_err(), "a view at {t}");
            }
        }
    }

    /// A span longer than a period has no view.
    #[test]
    fn a_span_longer_than_a_period_is_refused() {
        let c = PeriodicNurbs3::interpolate(&loop_points(23)).unwrap();
        for span in [(0.2, 1.9), (0.0, 2.0), (0.5, 1.5 + 1e-9), (-0.3, 0.8)] {
            assert!(
                matches!(c.clamped_view(span), Err(PeriodicViewError::Span { .. })),
                "{span:?}"
            );
        }
        assert!(c.clamped_view((0.5, 1.5)).is_ok(), "a whole turn reads");
    }

    /// A mapped loop is the loop mapped, at every parameter: the cyclic
    /// net and both openings go through the map.
    #[test]
    fn a_mapped_loop_is_the_loop_mapped() {
        let c = PeriodicNurbs3::interpolate(&loop_points(19)).unwrap();
        let f = |p: Point3<f64>| Point3::new(p.y + 1.0, -p.x, 2.0 * p.z);
        let m = c.map_points(f);
        for k in 0..=60 {
            let t = -1.3 + 3.1 * f64::from(k) / 60.0;
            assert!(dist(m.eval(t), f(c.eval(t))) < 1e-13, "t = {t}");
        }
        let (view, want) = (
            m.clamped_view((0.6, 1.4)).unwrap(),
            c.clamped_view((0.6, 1.4)).unwrap(),
        );
        assert!(dist(view.eval(1.1), f(want.eval(1.1))) < 1e-13);
        assert!(dist(m.base_opening().eval(0.4), f(c.base_opening().eval(0.4))) < 1e-13);
        assert!(
            !m.same_values(&c, |a, b| a == b),
            "a moved net is another loop"
        );
    }

    /// C² at every knot of the base turn and of its copy a turn on, read
    /// from both sides on the two-turn opening.
    #[test]
    fn the_loop_is_c2_at_every_knot() {
        let c = PeriodicNurbs3::interpolate(&loop_points(29)).unwrap();
        for (i, &k) in c.knots.iter().enumerate() {
            for u in [k, k + 1.0] {
                if u == 0.0 {
                    continue;
                }
                let (left, right) = c.two_turns.split_at(u).unwrap();
                let (_, dl, al) = left.ders(u);
                let (_, dr, ar) = right.ders(u);
                let j1 = (dl - dr).norm() / dl.norm();
                let j2 = (al - ar).norm() / al.norm().max(1.0);
                assert!(j1 < 1e-10 && j2 < 1e-8, "knot {i} at {u}: {j1:e} {j2:e}");
            }
        }
    }

    #[test]
    fn data_that_is_no_periodic_cubic_is_refused_by_clause() {
        let p = Point3::new(0.0, 0.0, 0.0);
        assert!(matches!(
            PeriodicNurbs3::new(3, vec![0.0, 0.5], vec![p, p], 1.0),
            Err(PeriodicError::Count {
                degree: 3,
                knots: 2,
                control: 2
            })
        ));
        assert_eq!(
            PeriodicNurbs3::new(3, vec![0.0, 0.5, 0.4, 0.8], vec![p; 4], 1.0).err(),
            Some(PeriodicError::Order { index: 2 })
        );
        assert_eq!(
            PeriodicNurbs3::new(3, vec![0.0, 0.2, 0.4, 0.8], vec![p; 4], 0.8).err(),
            Some(PeriodicError::Order { index: 4 })
        );
        assert_eq!(
            PeriodicNurbs3::new(3, vec![0.0, 0.2, 0.4, f64::NAN], vec![p; 4], 1.0).err(),
            Some(PeriodicError::NonFinite)
        );
        assert!(matches!(
            PeriodicNurbs3::interpolate(&[p, p]),
            Err(FitError::TooFewPoints { have: 2, need: 3 })
        ));
    }

    /// **A loop whose knots and period stretch together** (`u ↦ λu`, the
    /// control points still) from the base knot 0.3 at the period 0.7: the
    /// `f64` loop at each `λ`, and the dual loop at `λ = 1` with `λ`'s
    /// motion.
    fn stretching() -> (
        impl Fn(f64) -> PeriodicNurbs3<f64>,
        PeriodicNurbs3<geom_core::Dual64>,
    ) {
        use geom_core::Dual64;
        let fit = PeriodicNurbs3::interpolate(&loop_points(11)).unwrap();
        let (lo, period) = (0.3, 0.7);
        let knots: Vec<f64> = fit.knots.iter().map(|k| lo + k * period).collect();
        let at = move |stretch: f64| {
            let knots = knots.iter().map(|k| k * stretch).collect();
            PeriodicNurbs3::new(3, knots, fit.control.clone(), period * stretch).unwrap()
        };
        let plain = at(1.0);
        let still = Dual64::constant;
        // Each opening's knots are sums of the loop's knots and its period,
        // so they stretch as those do; its control points are ratios of gaps.
        let stretched = |k: f64| Dual64::new(k, k);
        let opening = |net: &NurbsCurve3<f64>| {
            NurbsCurve3::new(
                net.knot_values().fixture_at(stretched),
                net.control().iter().map(|p| p.map(still)).collect(),
                net.weights().iter().map(|&w| still(w)).collect(),
            )
            .unwrap()
        };
        let dual = PeriodicNurbs3 {
            knots: plain.knots.iter().map(|&k| stretched(k)).collect(),
            control: plain.control.iter().map(|p| p.map(still)).collect(),
            period: stretched(period),
            base: opening(&plain.base),
            two_turns: opening(&plain.two_turns),
            flipped: false,
            turned: Arc::default(),
            memo: Arc::default(),
        };
        (at, dual)
    }

    /// The loop on `points`, its base knot at `lo` and its period `period`.
    fn loop_at(points: usize, (lo, period): (f64, f64)) -> PeriodicNurbs3<f64> {
        let fit = PeriodicNurbs3::interpolate(&loop_points(points)).unwrap();
        let knots = fit.knots.iter().map(|k| lo + k * period).collect();
        PeriodicNurbs3::new(3, knots, fit.control.clone(), period).unwrap()
    }

    /// A net's two halves at `u` by the knot plans: `u` inserted to full
    /// multiplicity ([`NurbsCurve3::insert_knot`]), and the knots, poles
    /// and weights parted there.
    fn parted<T: SpanLocate>(net: &NurbsCurve3<T>, u: f64) -> [NurbsCurve3<T>; 2] {
        let mut held = net.knot_values().runs();
        let have = held.find(|(k, _)| k.point_value() == Some(u));
        let missing = net.degree() - have.map_or(0, |(_, m)| m);
        let full = if missing > 0 {
            net.insert_knot(u, missing).unwrap()
        } else {
            net.clone()
        };
        let runs: Vec<_> = full
            .knot_values()
            .runs()
            .map(|(k, m)| (k, core::num::NonZeroUsize::new(m).unwrap()))
            .collect();
        let at = runs
            .iter()
            .position(|(k, _)| k.point_value() == Some(u))
            .unwrap();
        let before: usize = runs[..at].iter().map(|(_, m)| m.get()).sum();
        let clamp = (
            runs[at].0,
            core::num::NonZeroUsize::new(net.degree() + 1).unwrap(),
        );
        let half = |runs: Vec<_>, on: core::ops::Range<usize>| {
            let knots = geom_core::spline::Knots::new(runs, net.degree()).unwrap();
            let (control, weights) = (
                full.control()[on.clone()].to_vec(),
                full.held_weights()[on].to_vec(),
            );
            NurbsCurve3::new(knots, control, weights).unwrap()
        };
        let first = runs[..at].iter().copied().chain([clamp]).collect();
        let second = [clamp]
            .into_iter()
            .chain(runs[at + 1..].iter().copied())
            .collect();
        [
            half(first, 0..before),
            half(second, before - 1..full.control().len()),
        ]
    }

    /// **A view inside the two turns is the opening parted at its ends by
    /// the knot plans, to the bit**: its knots, poles and weights,
    /// with an end inside a span, at a knot and at the opening's own end,
    /// the loop run back too, at `f64` and at `Interval`. Red where the cut
    /// in the scalar takes another arithmetic from the insertion plan's.
    #[test]
    fn a_view_inside_the_two_turns_is_the_parted_opening_to_the_bit() {
        use geom_core::Interval;
        use geom_core::scalar_map::Included as _;
        use geom_core::test_support::RawEnds as _;
        fn at<T: SpanLocate>(c: &PeriodicNurbs3<T>, bits: impl Fn(T) -> (u64, u64)) -> usize {
            let (lo, hi) = c.two_turns.domain();
            let period = c.period().value_channel();
            let breaks = c.two_turns.knot_values().breakpoint_values().unwrap();
            let mut starts: Vec<f64> = (0..23).map(|i| lo + period * f64::from(i) / 23.7).collect();
            starts.extend(breaks.iter().filter(|k| **k < lo + period));
            let mut read = 0;
            for &s0 in &starts {
                let far = breaks.iter().copied().filter(|k| *k > s0);
                let near = [0.013, 0.31, 0.77].map(|x| s0 + x * period);
                for s1 in far.chain(near).filter(|s1| *s1 <= (s0 + period).min(hi)) {
                    if (s0, s1) == c.base.domain() {
                        continue;
                    }
                    let mut split = c.two_turns.clone();
                    if s0 > lo {
                        split = parted(&split, s0)[1].clone();
                    }
                    if s1 < hi {
                        split = parted(&split, s1)[0].clone();
                    }
                    let split = c.oriented(split);
                    let (a, b) = c.oriented_span((s0, s1));
                    let view = c.clamped_view((T::from_f64(a), T::from_f64(b))).unwrap();
                    let all = |net: &NurbsCurve3<T>| -> Vec<(u64, u64)> {
                        let poles = net.control().iter().flat_map(|p| [p.x, p.y, p.z]);
                        let values = net.knot_values().values().iter().copied();
                        let weights = net.held_weights().iter().copied();
                        values.chain(poles).chain(weights).map(&bits).collect()
                    };
                    assert_eq!(all(&view), all(&split), "[{a}, {b}]");
                    read += 1;
                }
            }
            read
        }
        for data in [(0.0, 1.0), (0.3, 0.7)] {
            let c = loop_at(11, data);
            for c in [c.reversed(), c] {
                assert!(at(&c, |x: f64| (x.to_bits(), 0)) > 200);
                let boxed = c.included::<Interval>();
                assert!(at(&boxed, |x: Interval| (x.lo().to_bits(), x.hi().to_bits())) > 200);
            }
        }
    }

    /// **A view whole turns off is the loop there, to a few ulps of its
    /// parameter**: its ends the numbers asked for, and its points at them
    /// and between them against the loop's own at `Interval`, at two
    /// periods and up to a hundred turns either way. Red where the poles are
    /// cut at another parameter than the end the view states.
    #[test]
    fn a_view_whole_turns_off_is_the_loop_to_its_parameters_rounding() {
        use geom_core::Interval;
        use geom_core::scalar_map::Included as _;
        use geom_core::test_support::RawEnds as _;
        for (lo, period) in [(0.0, 1.0), (0.3, 0.7)] {
            let c = loop_at(11, (lo, period));
            let boxed = c.included::<Interval>();
            let speed = c.speed_upper_bound().get();
            for turns in [-100, -5, -1, 2, 5, 100] {
                for i in 0..29 {
                    let a = lo + period * (f64::from(turns) + f64::from(i) / 29.3);
                    let b = a + period * [0.21, 0.6, 0.97][i as usize % 3];
                    let view = c.clamped_view((a, b)).unwrap();
                    assert_eq!(view.domain(), (a, b));
                    let ulp = a.abs().max(b.abs()).max(period) * f64::EPSILON;
                    for k in 0..=8 {
                        let t = if k == 8 {
                            b
                        } else {
                            a + (b - a) * f64::from(k) / 8.0
                        };
                        let (p, q) = (view.eval(t), boxed.eval(Interval::from_f64(t)));
                        for (x, y) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)] {
                            let off = (y.lo() - x).max(x - y.hi()).max(0.0);
                            assert!(
                                off <= 4.0 * ulp * speed,
                                "[{a}, {b}] at {t}: {} ulps of the parameter",
                                off / (ulp * speed)
                            );
                        }
                    }
                }
            }
        }
    }

    /// **An end at a knot that moves otherwise is the loop's view still**:
    /// at a dual, with an end at a knot's value and at another speed, faster
    /// and slower, at either end and at both, inside the two turns and whole
    /// turns off, on the loop and on it run back, the view at a fixed
    /// parameter carries the loop's central difference, and at its own end
    /// the difference of the loop read along that end. The knot is no
    /// interior knot of the view. Red where the knot is taken for the end
    /// (its motion then stands for the end's) and where the span of no width
    /// between the two is kept.
    #[test]
    fn at_a_dual_an_end_beside_a_knot_that_moves_otherwise_reads_the_loop() {
        use geom_core::Dual64;
        let (at, dual) = stretching();
        let plain = at(1.0);
        let h = 1e-6;
        let mut read = 0;
        for back in [false, true] {
            let turn = |c: PeriodicNurbs3<f64>| if back { c.reversed() } else { c };
            let (ahead, behind) = (turn(at(1.0 + h)), turn(at(1.0 - h)));
            let dual = if back { dual.reversed() } else { dual.clone() };
            for (turns, off) in [(0, 0.0), (3, 0.0), (3, 0.11), (-4, 0.0)] {
                let shift = Period::new(dual.period).times(turns);
                let (first, last) = (dual.knots[3] + shift, dual.knots[8] + shift);
                for (r0, r1) in [(0.0, 0.0), (5.0, -3.0), (-2.0, 4.0), (1.5, 0.0)] {
                    let lo = Dual64::new(first.value, first.deriv + r0);
                    let hi = Dual64::new(last.value + off, last.deriv + r1);
                    let (a, b) = if back { (-hi, -lo) } else { (lo, hi) };
                    let view = dual.clamped_view((a, b)).unwrap();
                    let knots: Vec<_> = view.knot_values().runs().collect();
                    let inside = (0..2 * dual.knots.len())
                        .map(|i| {
                            let on = if i < dual.knots.len() { 0 } else { 1 };
                            dual.knots[i % dual.knots.len()]
                                + Period::new(dual.period).times(turns + on)
                        })
                        .filter(|k| lo.value < k.value && k.value < hi.value)
                        .count();
                    assert!(inside >= 4);
                    assert_eq!(knots.len(), inside + 2, "{knots:?}");
                    assert_eq!((knots[0].0.value, knots[0].0.deriv), (a.value, a.deriv));
                    let end = knots[knots.len() - 1].0;
                    assert_eq!((end.value, end.deriv), (b.value, b.deriv));
                    let mut check = |t: Dual64| {
                        let got = view.eval(t);
                        let (p, q) = (
                            ahead.eval(t.value + h * t.deriv),
                            behind.eval(t.value - h * t.deriv),
                        );
                        for (got, p, q) in [(got.x, p.x, q.x), (got.y, p.y, q.y), (got.z, p.z, q.z)]
                        {
                            let want = (p - q) / (2.0 * h);
                            assert!(
                                (got.deriv - want).abs() < 1e-6 * (1.0 + want.abs()),
                                "[{a:?}, {b:?}] at {t:?}: {}, the difference {want}",
                                got.deriv
                            );
                            read += 1;
                        }
                    };
                    check(a);
                    check(b);
                    for k in 1..32 {
                        let t = a.value + (b.value - a.value) * f64::from(k) / 32.0;
                        check(Dual64::constant(t));
                    }
                }
            }
        }
        assert_eq!(read, 2 * 4 * 4 * 33 * 3);
        assert!(
            plain.knots.windows(2).all(|k| k[0] < k[1]),
            "each knot is simple"
        );
    }

    /// **A dual's view over the base turn carries its ends' motion**, on
    /// the opening the loop holds: its value channel is the `f64` view's to
    /// the bit, and its poles move as the loop read along its ends.
    #[test]
    fn at_a_dual_the_base_turn_moves_with_its_ends() {
        use geom_core::Dual64;
        let c = PeriodicNurbs3::interpolate(&loop_points(11)).unwrap();
        let dual = c.fixture_at(Dual64::constant);
        let view = dual
            .clamped_view((Dual64::new(0.0, 1.0), Dual64::new(1.0, 0.5)))
            .unwrap();
        let base = c.base_opening();
        for (p, q) in view.control().iter().zip(base.control()) {
            assert_eq!((p.x.value, p.y.value, p.z.value), (q.x, q.y, q.z));
        }
        let (start, end) = (view.control()[0], view.control()[base.control().len() - 1]);
        let rate = c.deriv(0.0);
        for (p, by) in [(start, 1.0), (end, 0.5)] {
            for (p, r) in [(p.x, rate.x), (p.y, rate.y), (p.z, rate.z)] {
                assert!(
                    (p.deriv - by * r).abs() < 1e-10 * (1.0 + r.abs()),
                    "{p:?}, {r}"
                );
            }
        }
        let still = view.eval(Dual64::constant(0.02));
        assert!(still.x.deriv.abs() + still.y.deriv.abs() + still.z.deriv.abs() < 1e-11);
    }

    /// **At `Interval` a view cut at a knot stands at every turn**, whether
    /// it starts or ends there, and it holds no span of a rounding's width:
    /// each interior
    /// knot is another of the loop's, and the view's points hold the `f64`
    /// loop's to the parameter's rounding. The other knots are multiples of
    /// 1/64, whose sums with the turns are exact, so the carrier's door
    /// admits them; the knot cut at moves to a box about the end, or to
    /// one side of its number. Red where that box is held as an interior
    /// knot (the door refuses it) and where the end is taken only at the
    /// box's own middle.
    #[test]
    fn at_an_enclosure_a_view_cut_at_a_moved_knot_holds_no_sliver() {
        use geom_core::Interval;
        use geom_core::scalar_map::Included as _;
        use geom_core::test_support::RawEnds as _;
        let mut read = 0;
        for knot in [0.3, 0.29, 0.31, 1.0 / 3.0, 0.3125 + f64::EPSILON] {
            let mut knots: Vec<f64> = (0..8).map(|i| f64::from(i) / 8.0).collect();
            knots.insert(3, knot);
            let control = loop_points(9);
            let c = PeriodicNurbs3::new(3, knots, control, 1.0).unwrap();
            for c in [c.reversed(), c] {
                let boxed = c.included::<Interval>();
                for turns in -40_i32..=40 {
                    let by = f64::from(turns);
                    // From the knot, and up to its copy a turn on.
                    let starts = (knot + by, 1.125 + by);
                    let ends = (0.5 + by, (knot + 1.0) + by);
                    for (span, inside) in [(starts, 6), (ends, 6)] {
                        let (a, b) = c.oriented_span(span);
                        let view = boxed
                            .clamped_view((Interval::from_f64(a), Interval::from_f64(b)))
                            .unwrap();
                        let knots: Vec<Interval> = view.knot_values().breakpoints().collect();
                        assert_eq!(knots.len(), inside + 2, "[{a}, {b}]: {knots:?}");
                        for w in knots.windows(2) {
                            assert!(w[1].lo() - w[0].hi() > 0.02, "[{a}, {b}]: {w:?}");
                        }
                        for i in 0..=8 {
                            let t = if i == 8 {
                                b
                            } else {
                                a + (b - a) * f64::from(i) / 8.0
                            };
                            let (p, q) = (view.eval(Interval::from_f64(t)), c.eval(t));
                            for (p, q) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)] {
                                assert!(
                                    p.lo() - 1e-12 <= q && q <= p.hi() + 1e-12,
                                    "[{a}, {b}] at {t}: {p:?} and the loop's {q}"
                                );
                            }
                        }
                        read += 1;
                    }
                }
            }
        }
        assert_eq!(read, 5 * 2 * 81 * 2);
    }

    /// **An end inside a knot the loop holds as a box has no view**, inside
    /// the two turns and whole turns off: the span it lies on is not one for
    /// every member. One beside the box has.
    #[test]
    fn an_end_inside_a_knot_held_as_a_box_has_no_view() {
        use geom_core::Interval;
        let knots: Vec<f64> = (0..8).map(|i| f64::from(i) / 8.0).collect();
        let c = PeriodicNurbs3::new(3, knots, loop_points(8), 1.0).unwrap();
        let boxed = c.fixture_at(|v: f64| {
            if v == 0.25 {
                Interval::from_bounds(0.24, 0.26)
            } else {
                Interval::from_f64(v)
            }
        });
        let view =
            |a: f64, b: f64| boxed.clamped_view((Interval::from_f64(a), Interval::from_f64(b)));
        for turns in [0.0, 3.0] {
            for (a, b) in [(0.25, 0.6), (0.255, 0.6), (0.1, 0.245)] {
                assert!(
                    matches!(
                        view(a + turns, b + turns),
                        Err(PeriodicViewError::Insertion { .. })
                    ),
                    "[{a}, {b}], {turns} turns off"
                );
            }
            assert!(view(0.375 + turns, 0.6 + turns).is_ok(), "{turns}");
        }
    }

    /// **An end that is a box has no view**: which span it lies on, and
    /// whether the span is a turn or more, is not one for every member.
    #[test]
    fn an_end_that_is_a_box_has_no_view() {
        use geom_core::Interval;
        use geom_core::scalar_map::Included as _;
        let c = loop_at(9, (0.0, 1.0)).included::<Interval>();
        let (point, wide) = (Interval::from_f64(0.2), Interval::from_bounds(0.6, 0.61));
        for span in [(point, wide), (-wide, point)] {
            assert!(matches!(
                c.clamped_view(span),
                Err(PeriodicViewError::Span { .. })
            ));
        }
    }

    /// **At `Sym` a view's ends are the expressions asked for**, inside the
    /// two turns and whole turns off, and a knot that is the end by
    /// expression is the end: the view holds it at no other place.
    #[test]
    fn at_sym_a_views_ends_are_the_expressions_asked_for() {
        use geom_core::{Sym, SymBudget};
        let plain = loop_at(9, (0.0, 1.0));
        let c = plain.fixture_at(Sym::<f64>::from_f64);
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        geom_core::sym::with_session(budget, || {
            for turns in [0, 1, 6] {
                let shift = Period::new(c.period).times(turns);
                let (knot, other) = (c.knots[2] + shift, c.knots[5] + shift);
                let own = Sym::<f64>::from_computed(other.value_channel());
                for (hi, name) in [(other, "the knot"), (own, "an unknown at its value")] {
                    let view = c.clamped_view((knot, hi)).unwrap();
                    let (s, e) = view.knot_values().domain();
                    assert_eq!(s.expression(), knot.expression(), "{turns} turns, {name}");
                    assert_eq!(e.expression(), hi.expression(), "{turns} turns, {name}");
                    assert_eq!(view.knot_values().breakpoints().count(), 4, "{name}");
                }
            }
        });
    }

    /// **A clamped view's cuts are not arguments of the curve it
    /// states.** Knot insertion changes no point of the loop, so a view
    /// cut at ends that stand still carries the loop's own derivative
    /// at every parameter in the span, its two ends included: the view
    /// at a dual parameter reads the loop's dual point there, and the
    /// central difference of the `f64` loops either side. At an end
    /// that is an edge whose end parameter carries a tangent, a trim
    /// that moves: read there with that tangent, the view gives the
    /// loop's point and its motion along the trim, though it was asked
    /// for at a constant, so its own end knot stands still (asserted).
    /// That holds inside the two-turn opening and whole turns on, where
    /// the knots and the period carry no tangent, as a loop's do (it is
    /// built at `f64`). Red where a cut's rounding or its moved knots
    /// reach the view's points or their tangents, and where the view
    /// read at its own end with a moving parameter loses the motion.
    #[test]
    fn at_a_dual_a_clamped_view_reads_the_loops_derivative_wherever_it_is_cut() {
        use geom_core::Dual64;
        let plain = PeriodicNurbs3::interpolate(&loop_points(11)).unwrap();
        // The loop's control points moved along an affine field by `h`.
        let moved =
            |h: f64| plain.map_points(|p| Point3::new(p.x + h * p.y, p.y - h * p.x, p.z + 0.3 * h));
        let dual = plain.fixture_at(Dual64::constant).map_points(|p| {
            Point3::new(
                Dual64::new(p.x.value, p.y.value),
                Dual64::new(p.y.value, -p.x.value),
                Dual64::new(p.z.value, 0.3),
            )
        });
        let (h, rate) = (1e-6, 0.7);
        let mut read = 0;
        for (t0, t1) in [(0.13, 0.71), (0.4, 1.3), (7.13, 7.92), (-3.6, -2.9)] {
            let still = Dual64::constant;
            let view = dual.clamped_view((still(t0), still(t1))).unwrap();
            let runs: Vec<(Dual64, usize)> = view.knot_values().runs().collect();
            let (lo, hi) = (runs[0].0, runs[runs.len() - 1].0);
            assert_eq!(
                (lo.value, lo.deriv, hi.value, hi.deriv),
                (t0, 0.0, t1, 0.0),
                "({t0}, {t1}): the view's end knots are the cuts' values"
            );
            for k in 0..=8 {
                let t = match k {
                    0 => t0,
                    8 => t1,
                    _ => t0 + (t1 - t0) * f64::from(k) / 8.0,
                };
                let at = Dual64::new(t, rate);
                let (on_view, on_loop) = (view.eval(at), dual.eval(at));
                let (ahead, behind) = (moved(h).eval(t + rate * h), moved(-h).eval(t - rate * h));
                for (name, v, l, a, b) in [
                    ("x", on_view.x, on_loop.x, ahead.x, behind.x),
                    ("y", on_view.y, on_loop.y, ahead.y, behind.y),
                    ("z", on_view.z, on_loop.z, ahead.z, behind.z),
                ] {
                    let fd = (a - b) / (2.0 * h);
                    assert!(
                        (v.value - l.value).abs() < 1e-13 && (v.deriv - l.deriv).abs() < 1e-11,
                        "({t0}, {t1}) at {t}, {name}: the view {v:?}, the loop {l:?}"
                    );
                    assert!(
                        (v.deriv - fd).abs() < 1e-7,
                        "({t0}, {t1}) at {t}, {name}: the view's tangent {}, the difference {fd}",
                        v.deriv
                    );
                    read += 1;
                }
            }
        }
        assert_eq!(read, 4 * 9 * 3);
    }

    /// **The column interpolation is the loop's**: on the loop's own
    /// chord parameters its net is the base opening, bit for bit but for
    /// the two end rows, which are the first sample itself.
    #[test]
    fn the_periodic_columns_are_the_loops_base_opening() {
        let points = loop_points(11);
        let base = PeriodicNurbs3::interpolate(&points).unwrap().base;
        let mut closed = points.clone();
        closed.push(points[0]);
        let params = NurbsCurve3::<f64>::chord_parameters(&closed).unwrap();
        let rows: Vec<Vec<f64>> = points.iter().map(|p| p.to_array().to_vec()).collect();
        let (knots, net) = interpolate_periodic_columns(&params, &rows).unwrap();
        assert_eq!(knots.knots(), base.knot_values().values());
        let last = net.len() - 1;
        for (i, (row, p)) in net.iter().zip(base.control()).enumerate() {
            let want = if i == 0 || i == last { points[0] } else { *p };
            assert_eq!(row[..], want.to_array(), "row {i}");
        }
        assert!(matches!(
            interpolate_periodic_columns(&params[..11], &rows),
            Err(FitError::ParamCountMismatch { .. })
        ));
    }

    /// **An end stated in `T` over poles cut at its value is not the loop
    /// at a dual.** The view of a still loop has no motion at a fixed
    /// parameter. With its first knot given the motion of the edge's end,
    /// and the poles left where the constant cut put them, it has one; cut
    /// at an end that moves, it has none. So the end and the cut are held
    /// in `T` together.
    #[test]
    fn an_end_that_moves_over_poles_cut_at_a_constant_is_not_the_loop() {
        use geom_core::Dual64;
        let still = PeriodicNurbs3::interpolate(&loop_points(11))
            .unwrap()
            .fixture_at(Dual64::constant);
        let end = Dual64::constant;
        let view = still.clamped_view((end(7.13), end(7.92))).unwrap();
        let moving = |rate: f64| {
            let runs: Vec<_> = view
                .knot_values()
                .runs()
                .enumerate()
                .map(|(i, (k, m))| {
                    let k = if i == 0 {
                        Dual64::new(k.value, rate)
                    } else {
                        k
                    };
                    (k, core::num::NonZeroUsize::new(m).unwrap())
                })
                .collect();
            let knots = geom_core::spline::Knots::new(runs, view.degree()).unwrap();
            NurbsCurve3::new(knots, view.control().to_vec(), view.held_weights().to_vec()).unwrap()
        };
        let speed = |c: &NurbsCurve3<Dual64>| {
            let p = c.eval(Dual64::constant(7.15));
            (p.x.deriv.powi(2) + p.y.deriv.powi(2) + p.z.deriv.powi(2)).sqrt()
        };
        assert!(speed(&moving(0.0)) < 1e-12, "{}", speed(&moving(0.0)));
        assert!(speed(&moving(1.0)) > 0.1, "{}", speed(&moving(1.0)));
        let cut = still
            .clamped_view((Dual64::new(7.13, 1.0), Dual64::new(7.92, -2.0)))
            .unwrap();
        assert!(speed(&cut) < 1e-12, "cut at moving ends: {}", speed(&cut));
    }

    /// **A turn's shift moves with the period.** A loop whose knots and
    /// period stretch together (`u ↦ λu`, the control points still) read at
    /// a fixed parameter whole turns off its base turn: at a dual the
    /// point, the first derivative, and the clamped view over a span there all
    /// carry the central difference of the `f64` loops either side, over the
    /// view's first and last spans too, whether an end is cut inside a span
    /// or at a knot. Red where the shift enters as a number: the tangent
    /// then misses a turn's motion for each turn, and where a view's knots
    /// move and its ends do not, on its end spans.
    #[test]
    fn at_a_dual_a_whole_turns_shift_moves_with_the_period() {
        use geom_core::Dual64;
        let still = Dual64::constant;
        let period = 0.7;
        let (at, dual) = stretching();
        let plain = at(1.0);
        let h = 1e-6;
        let (ahead, behind) = (at(1.0 + h), at(1.0 - h));
        let fd = |a: f64, b: f64| (a - b) / (2.0 * h);
        let knot = plain.knots[4];
        let mut moved = 0.0_f64;
        for back in [false, true] {
            let turn = |c: &PeriodicNurbs3<f64>| if back { c.reversed() } else { c.clone() };
            let (ahead, behind) = (turn(&ahead), turn(&behind));
            let dual = if back { dual.reversed() } else { dual.clone() };
            for (a, b) in [
                (2.13, 2.71),
                (5.0, 5.7),
                (-3.6, -2.95),
                (knot + 3.0 * period, knot + 3.4 * period),
            ] {
                let (a, b) = if back { (-b, -a) } else { (a, b) };
                let view = dual.clamped_view((still(a), still(b))).unwrap();
                assert_eq!(
                    {
                        let (s, e) = view.knot_values().domain();
                        (s.value, e.value)
                    },
                    (a, b)
                );
                for k in 0..=16 {
                    let t = if k == 16 {
                        b
                    } else {
                        a + (b - a) * f64::from(k) / 16.0
                    };
                    let (p, d) = dual.ders1(still(t));
                    let v = view.eval(still(t));
                    let ((pa, da), (pb, db)) = (ahead.ders1(t), behind.ders1(t));
                    for (name, got, view, want, rate, rate_want) in [
                        ("x", p.x, v.x, fd(pa.x, pb.x), d.x, fd(da.x, db.x)),
                        ("y", p.y, v.y, fd(pa.y, pb.y), d.y, fd(da.y, db.y)),
                        ("z", p.z, v.z, fd(pa.z, pb.z), d.z, fd(da.z, db.z)),
                    ] {
                        assert!(
                            (got.deriv - want).abs() < 1e-6 * (1.0 + want.abs()),
                            "[{a}, {b}] at {t}, {name}: tangent {}, difference {want}",
                            got.deriv
                        );
                        assert!(
                            (rate.deriv - rate_want).abs() < 1e-3 * (1.0 + rate_want.abs()),
                            "[{a}, {b}] at {t}, {name}′: tangent {}, difference {rate_want}",
                            rate.deriv
                        );
                        assert!(
                            (view.deriv - want).abs() < 1e-6 * (1.0 + want.abs()),
                            "[{a}, {b}] at {t}, {name}: the view's tangent {}, difference {want}",
                            view.deriv
                        );
                        moved = moved.max(want.abs());
                    }
                }
            }
        }
        assert!(moved > 1.0, "the loops did not move: {moved}");
    }

    /// **A clamped view reads the loop's own speeds on the spans it does not
    /// cut**: over a span with both ends off the knots, the first view's
    /// ask cuts each of its spans and the next view's only the windows that
    /// its two knot insertions moved, as does another view over most of the
    /// same knot spans. What a view answers is what its net answers built
    /// anew. On the loop, on the loop run back, at `f64` and at `Interval`.
    /// Past the two turns a view's knots are moved and its speeds are its
    /// own. A view of a whole turn is the opening the loop holds, so the
    /// second ask cuts nothing. Red where a view shares no cell, where a
    /// loop run back turns its opening anew for each ask, and where one is
    /// shared with a span that reads another window.
    #[test]
    fn a_view_reads_the_loops_speeds_on_the_spans_it_does_not_cut() {
        use crate::curves::nurbs::speed_cuts;
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        /// The windows a cubic's full insertion moves at one end.
        const MOVED: u64 = 3;
        fn at<T: SpanLocate>(c: &PeriodicNurbs3<T>, bits: impl Fn(T) -> (u64, u64)) {
            let (lo, _) = c.base_span();
            let period = c.period().value_channel();
            let ask = |a: f64, b: f64| {
                let ends = (T::from_f64(lo + a * period), T::from_f64(lo + b * period));
                let view = c.clamped_view(ends).unwrap();
                let (cut, spans) = speed_cuts::taken_by(|| view.span_speed_upper_bounds().unwrap());
                let anew = NurbsCurve3::new(
                    view.knot_values().clone(),
                    view.control().to_vec(),
                    view.held_weights().to_vec(),
                )
                .unwrap();
                let own = anew.span_speed_upper_bounds().unwrap();
                assert_eq!(spans.len(), own.len());
                for (k, (x, y)) in spans.iter().zip(&own).enumerate() {
                    assert_eq!(bits(x.1), bits(y.1), "span {k} of the view [{a}, {b}]");
                }
                (cut, spans.len() as u64)
            };
            let (first, spans) = ask(0.137, 0.912);
            assert!(
                first == spans && spans > 40,
                "the first view: {first} of {spans}"
            );
            let (again, _) = ask(0.137, 0.912);
            assert!(
                again <= 2 * MOVED,
                "the same view again: {again} of {spans}"
            );
            let (beside, _) = ask(0.161, 0.853);
            assert!(beside <= 2 * MOVED, "a view inside it: {beside}");
            let turn = || {
                let view = c.clamped_view(c.base_span_in()).unwrap();
                speed_cuts::taken_by(|| view.span_speed_upper_bounds().unwrap().len())
            };
            assert_eq!(turn(), (61, 61), "a whole turn, first");
            assert_eq!(turn(), (0, 61), "a whole turn again");
            // At an enclosure a moved knot can be a box, which the
            // carrier's door does not admit.
            if T::WITNESS == geom_core::Witness::Inexact {
                let (past, spans) = ask(3.137, 3.912);
                assert_eq!(past, spans, "a view whose knots are moved");
            }
        }
        let c = PeriodicNurbs3::interpolate(&loop_points(61)).unwrap();
        for c in [c.reversed(), c] {
            at(&c, |x: f64| (x.to_bits(), 0));
            let boxed = geom_core::scalar_map::Included::included::<Interval>(&c);
            at(&boxed, |x: Interval| (x.lo().to_bits(), x.hi().to_bits()));
        }
    }

    /// Each opening a loop holds run back, by name, and whether it is made.
    fn turned<T: Real>(c: &PeriodicNurbs3<T>) -> [(&'static str, bool); 2] {
        let Turned { base, two_turns } = &*c.turned;
        [
            ("base", base.get().is_some()),
            ("two_turns", two_turns.get().is_some()),
        ]
    }

    /// Each cell of a loop's memo by name, and whether it is filled.
    fn filled<T: Real>(c: &PeriodicNurbs3<T>) -> [(&'static str, bool); 3] {
        let Memo {
            scale,
            projection,
            brackets,
        } = &*c.memo;
        [
            ("scale", scale.get().is_some()),
            ("projection", projection.get().is_some()),
            ("brackets", brackets.get().is_some()),
        ]
    }

    /// Reads every cell a loop run back holds but its brackets.
    fn read_all<T: SpanLocate>(c: &PeriodicNurbs3<T>) {
        assert!(
            c.flipped,
            "a loop the stored way round holds no turned opening"
        );
        let _ = (c.base_opening(), c.run_opening());
        let _ = (c.held_scale(|| 2.0), c.held_projection());
    }

    /// **A loop's memo is its clones' and no other loop's**: a clone taken
    /// before the first read shares every cell, and a loop built from it
    /// (run back, or its points mapped) starts with none, so its brackets
    /// are its own. The openings run back are shared by the loop run back
    /// too, and not by the mapped one. Red where `reversed` or a map carries a cell over, and
    /// under a memo held by value.
    #[test]
    fn a_loop_made_of_another_holds_nothing_of_its_memo() {
        use geom_core::Bounds as _;
        use geom_core::scalar_map::Included as _;
        let c = PeriodicNurbs3::interpolate(&loop_points(9))
            .unwrap()
            .reversed();
        let early = c.clone();
        read_all(&c);
        let _ = c.held_brackets();
        for (cell, filled) in filled(&early).into_iter().chain(turned(&early)) {
            assert!(filled, "a clone does not share {cell}");
        }
        let moved = c.map_points(|p| Point3::new(p.x + 1.0, p.y, p.z));
        for (made, of, shares) in [("run back", c.reversed(), true), ("moved", moved, false)] {
            for (opening, held) in turned(&of) {
                assert_eq!(held, shares, "a loop {made}, the {opening} opening");
            }
            for (cell, filled) in filled(&of) {
                assert!(!filled, "a loop {made} holds the first one's {cell}");
            }
            let (read, own) = (of.held_brackets(), of.included());
            assert!(
                read.read().same_values(&own, |a, b| a.ends() == b.ends()),
                "a loop {made} reads its own brackets"
            );
        }
    }

    /// **A read inside a symbolic session leaves every cell of a loop's
    /// memo empty**, and one outside fills it.
    #[test]
    fn a_session_never_fills_a_loops_memo() {
        use geom_core::{Sym, SymBudget};
        let plain = PeriodicNurbs3::interpolate(&loop_points(9)).unwrap();
        let c = plain.reversed().fixture_at(Sym::<f64>::from_f64);
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        geom_core::sym::with_session(budget, || {
            read_all(&c);
            let _ = c.held_brackets();
        });
        for (cell, filled) in filled(&c).into_iter().chain(turned(&c)) {
            assert!(!filled, "a session's read filled {cell}");
        }
        read_all(&c);
        let _ = c.held_brackets();
        for (cell, filled) in filled(&c).into_iter().chain(turned(&c)) {
            assert!(filled, "a read outside a session left {cell} empty");
        }
    }
}
