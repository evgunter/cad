//! **Iso-curve extraction** for tensor-product NURBS surfaces (M6-3,
//! the loft/sweep assembly's seam substrate).
//!
//! A *clamped* surface's boundary iso-curves are **rows of its own
//! control net, verbatim**: `S(0, v)` is the spline over `knots_v`
//! whose control points are the first u-row (`P[0·nv + j]`) with the
//! matching weights, and likewise for `u = 1` (last u-row) and
//! `v = 0` / `v = 1` (first/last v-columns) over `knots_u`. No
//! arithmetic is performed — extraction is a **copy**, so the
//! extracted curve is exact structure (C6), not an approximation, and
//! two walls that share a control row share the curve bit for bit.
//!
//! An INTERIOR iso-curve `u = u*` is the **de Boor collapse** of the
//! net at `u*` ([`interior_iso_u`]): the same curve in the same `v`
//! space, whose control polygon is a convex combination of the net's
//! u-rows rather than one of them. It is exact in ℝ and computed at
//! the caller's scalar, so at the interval scalar each control point
//! ENCLOSES the exact one — the collapse's rounding lives inside the
//! enclosure the caller certifies, never in a separate term. The
//! collapsed row's WEIGHTS must be structure a carrier can share, so
//! the collapse is offered only for a weight net constant along `u`
//! or along `v`; a net varying along both refuses typed.
//!
//! # Why this lives in `geom-brep` and not beside the payloads
//!
//! **Iso-curve extraction belongs to the EdgeDescription layer, not to
//! the evaluator layer**, and that is a placement rule rather than an
//! accident of which crate the types used to sit in. Extraction is the
//! step that turns one entity's data into *another entity's carrier*:
//! its whole purpose is to hand a curve to an edge, which is what this
//! layer is for. `geom` answers "what is this locus and what does it
//! evaluate to"; it does not know that a surface row is about to
//! become an edge's geometry, and giving it a door that produces
//! carriers would make the evaluator layer aware of the B-rep above
//! it.

use geom::NurbsCurve3;
use geom::NurbsSurface;
use geom_core::k_stats::{AttemptEnd, Ended, Unanswered, decide_measured, read_in_turn};
use geom_core::spline::basis::basis_funs_in;
use geom_core::spline::{Built, SpanLocate, SplineError};
use geom_core::{
    Band, COINCIDENCE_RECOURSE, Decide, Held, Indeterminate, Margin, Point3, Real, Sign,
};

use crate::chart_cover::MEASURED_PARTS;
use crate::ssi::{ChartAxis, ChartEnd, ChartSide};

geom_core::decisions! {
    /// Where an iso row stands in its chart's domain.
    pub enum IsoRow {
        /// The row is an end of the domain.
        AtDomainEnd,
        /// Which end the row is: `Negative` the first, `Positive` the last.
        WhichEnd,
    }
}

/// The `u = 0` (`end = false`) or `u = 1` (`end = true`) boundary
/// iso-curve of a clamped surface: the first/last u-row of the control
/// net over `knots_v`, weights matching.
///
/// # Errors
///
/// [`SplineError::NonPositiveWeight`] or
/// [`SplineError::NonFiniteWeight`] for a bad weight on the extracted
/// row (its `index` counts along the row) — unreachable for a surface
/// `NurbsSurface::new` built, surfaced rather than swallowed (D4 ¶2).
/// The row is this door's build, so the refusal is [`Built`].
pub fn boundary_iso_u<T: SpanLocate>(
    s: &NurbsSurface<T>,
    end: bool,
) -> Result<NurbsCurve3<T>, Built<SplineError>> {
    let (nu, nv) = s.control_counts();
    let base = if end { (nu - 1) * nv } else { 0 };
    let control = s.control()[base..base + nv].to_vec();
    let weights = s.held_weights()[base..base + nv].to_vec();
    NurbsCurve3::new(s.knot_values_v().clone(), control, weights).map_err(Built::new)
}

/// The `v = 0` (`end = false`) or `v = 1` (`end = true`) boundary
/// iso-curve of a clamped surface: the first/last v-column of the
/// control net over `knots_u`, weights matching.
///
/// # Errors
///
/// [`SplineError`], as [`boundary_iso_u`]'s.
pub fn boundary_iso_v<T: SpanLocate>(
    s: &NurbsSurface<T>,
    end: bool,
) -> Result<NurbsCurve3<T>, Built<SplineError>> {
    let (nu, nv) = s.control_counts();
    let offset = if end { nv - 1 } else { 0 };
    let control = (0..nu).map(|iu| s.control()[iu * nv + offset]).collect();
    let weights = (0..nu)
        .map(|iu| s.held_weights()[iu * nv + offset])
        .collect();
    NurbsCurve3::new(s.knot_values_u().clone(), control, weights).map_err(Built::new)
}

/// **The rows of the collapse at `u`, hulled over `spans`**
/// ([`interior_iso_u`]): on each span the sums
/// `[Σᵢ λᵢ·P_ij.x, Σᵢ λᵢ·P_ij.y, Σᵢ λᵢ·P_ij.z, Σᵢ λᵢ]` with
/// `λᵢ = Nᵢ(u)·ωᵢⱼ` at every `j`, `ω` read by its index in the net, and
/// `over` them the row's entry at `j`. Empty only where no span of `spans`
/// is nonempty.
fn collapse<T: SpanLocate, const N: usize>(
    s: &NurbsSurface<T>,
    u: T,
    spans: core::ops::RangeInclusive<usize>,
    omega: impl Fn(usize) -> T,
    over: impl Fn(&[[T; 4]], usize) -> [T; N],
) -> Vec<[T; N]> {
    let nv = s.control_counts().1;
    let ku = s.knot_values_u();
    // The locator's range may cross an EMPTY span (interior knot
    // multiplicity); the evaluators skip those the same way.
    let rows = spans.filter_map(|index| ku.span(index)).map(|span| {
        let n = basis_funs_in(span, u);
        let base = span.span().first_control();
        let sums: Vec<[T; 4]> = (0..nv)
            .map(|j| {
                n.iter().enumerate().fold([T::zero(); 4], |acc, (r, nr)| {
                    let at = (base + r) * nv + j;
                    let l = *nr * omega(at);
                    let p = s.control()[at];
                    [
                        acc[0] + l * p.x,
                        acc[1] + l * p.y,
                        acc[2] + l * p.z,
                        acc[3] + l,
                    ]
                })
            })
            .collect();
        (0..nv).map(|j| over(&sums, j)).collect::<Vec<_>>()
    });
    rows.reduce(|a, b| {
        a.iter()
            .zip(&b)
            .map(|(a, b)| core::array::from_fn(|c| a[c].enclosure_hull(b[c])))
            .collect()
    })
    .unwrap_or_default()
}

/// **The interior iso-curve `u = u*` of a clamped surface, by de Boor
/// collapse** — the curve `S(u*, ·)` in the surface's own `v` spline
/// space (`knots_v`, degree `q`), with control polygon
///
/// ```text
/// Q_j = Σᵢ λᵢ(j)·P_ij,   λᵢ(j) = Nᵢ(u*)·wᵢⱼ / Σₖ Nₖ(u*)·wₖⱼ
/// ```
///
/// (a convex combination of the net's u-rows at each `j`) and the
/// weights `W_j = Σᵢ Nᵢ(u*)·wᵢⱼ`. Exact in ℝ: it is the row that
/// inserting `u*` to multiplicity `p` would expose as a control-net
/// copy, which is why [`boundary_iso_u`] (multiplicity already `p+1`)
/// is a copy with no arithmetic.
///
/// **Weights are structure (C6), so the row's weight vector must be
/// structure too.** A carrier compared against this row in the same
/// rational space needs `W` as stored `f64`s, which holds exactly when
/// the net's weights factor in a way an exact `f64` test can see:
///
/// - **constant along `u`** (`wᵢⱼ == w₀ⱼ` for every `i`, bitwise):
///   `W_j = w₀ⱼ` in ℝ and `λᵢ = Nᵢ(u*) / Σₖ Nₖ(u*)`; the row carries
///   row 0's weights;
/// - **constant along `v`** (`wᵢⱼ == wᵢ₀` for every `j`, bitwise):
///   `W_j` is the same number at every `j` and cancels, so the curve
///   is the polynomial `Σⱼ Nⱼ(v)·Q_j` with
///   `λᵢ = Nᵢ(u*)·wᵢ₀ / Σₖ Nₖ(u*)·wₖ₀`; the row's weights are `1.0`
///   (every sweep wall, a loft whose sections share one arc, and every
///   imported cylinder wall is this case; a loft whose arc sweep differs
///   per section is neither).
///
/// A polynomial net is both at once; any other net refuses
/// [`IsoRowError::WeightsNotSeparable`]. The tests are bitwise on
/// stored structure, never a banded compare. They read the weights'
/// values, and at a dual a weight may move out of its case: the row's
/// points and weights then move as the collapse over every weight does
/// ([`SpanLocate::moving_as`]). In the case constant along `u` that
/// tangent is divided by an enclosure of `W_j` where the value is not, so
/// over a box of `u` it is wider than the value, and unbounded where the
/// enclosure of `W_j` reaches zero.
///
/// **At the interval scalar** `u*` may straddle a knot: every span it
/// overlaps is collapsed on its own polynomial and the rows are hulled
/// per coordinate ([`SpanLocate::enclosure_hull`], the evaluator's own
/// idiom), so each `Q_j` encloses the exact one. Total on the
/// arithmetic — a poisoned `u*` poisons the row (D4) — and
/// comparison-free on `T`: the only comparisons are the weight tests
/// on `f64` structure and the sealed locator.
///
/// # Errors
///
/// [`IsoRowError::WeightsNotSeparable`] for a net that factors neither
/// way; [`IsoRowError::Structure`] for a row that is not valid spline
/// structure — unreachable for a surface `NurbsSurface::new` built,
/// surfaced rather than swallowed (D4 ¶2).
pub fn interior_iso_u<T: SpanLocate>(
    s: &NurbsSurface<T>,
    u: T,
) -> Result<NurbsCurve3<T>, IsoRowError<T>> {
    let (nu, nv) = s.control_counts();
    // Separability is the net's own answer, of numbers compared exactly or
    // of a net written over one column; the factors and the row's weights
    // are the held weights.
    let w = s.held_weights();
    let constant = s.weights_constant();
    let (along_u_constant, along_v_constant) = (constant.u, constant.v);
    // The per-row factor `ωᵢ` of `λᵢ ∝ Nᵢ(u*)·ωᵢ`, and the weights the
    // row is wrapped with (module docs: the two separable cases).
    let (omega, weights): (Vec<T>, Vec<T>) = if along_u_constant {
        (vec![T::one(); nu], w[..nv].to_vec())
    } else if along_v_constant {
        ((0..nu).map(|i| w[i * nv]).collect(), vec![T::one(); nv])
    } else {
        return Err(IsoRowError::WeightsNotSeparable {
            control_counts: (nu, nv),
        });
    };
    let ku = s.knot_values_u();
    let Some((first, last)) = ku.locate(u) else {
        // A poison `u*` locates no span, and the row is poison in every
        // channel `u*` carries.
        let control = vec![Point3::<T>::origin().map(|_| geom_core::spline::poison_from(u)); nv];
        return NurbsCurve3::new(s.knot_values_v().clone(), control, weights).map_err(|e| {
            IsoRowError::Structure {
                source: Built::new(e),
            }
        });
    };
    let spans = || first.span().index()..=last.span().index();
    // `λᵢ = Nᵢ·ωᵢ / Σₖ Nₖ·ωₖ`. In the case constant along `u` `ωᵢ = 1` and
    // the denominator is the partition of unity, identically 1 in ℝ:
    // dividing by its enclosure would only widen the row, so the row is
    // the bare sum there — which still encloses the exact point, because
    // the exact `Σ Nᵢ` IS 1.
    let exact = collapse(
        s,
        u,
        spans(),
        |at| omega[at / nv],
        |sums, j| {
            let [x, y, z, den] = sums[j];
            if along_u_constant {
                [x, y, z]
            } else {
                [x / den, y / den, z / den]
            }
        },
    );
    // The locator's range is inclusive and its ends are validated
    // spans, so at least one of them produced a row.
    assert_eq!(exact.len(), nv, "locate_spans returned no nonempty span");
    // The two cases hold of the weights' values. Where a weight moves out
    // of its case, the row moves as the collapse over every weight does:
    // the point `Σᵢ Nᵢ·wᵢⱼ·P_ij / W_j` with the weight `W_j`, over the
    // first column's `W` in the case constant along `v`, where the row's
    // is `1`.
    let whole = std::cell::OnceCell::new();
    let (control, weights) = (exact.iter().zip(&weights).enumerate())
        .map(|(j, (&[x, y, z], &on))| {
            let [x, y, z, on] = T::moving_as([x, y, z, on], w, || {
                whole.get_or_init(|| {
                    collapse(
                        s,
                        u,
                        spans(),
                        |at| w[at],
                        |sums, j| {
                            let [x, y, z, on] = sums[j];
                            let scale = if along_u_constant {
                                T::one()
                            } else {
                                sums[0][3]
                            };
                            [x / on, y / on, z / on, on / scale]
                        },
                    )
                })[j]
            });
            (Point3::new(x, y, z), on)
        })
        .unzip();
    NurbsCurve3::new(s.knot_values_v().clone(), control, weights).map_err(|e| {
        IsoRowError::Structure {
            source: Built::new(e),
        }
    })
}

/// **The interior iso-curve `u = u*`, whatever the net's weights**:
/// [`interior_iso_u`]'s row where that gives one, and where the weights vary
/// along both parameters the same collapse with its weights
/// `W_j = Σᵢ Nᵢ(u*)·wᵢⱼ` computed.
///
/// Such a row is exact in ℝ as the other is, and its weights are a rounding off
/// the ones it stands for. So a reader that compares another curve with it in
/// its rational space charges what their weights differ by. An end on a
/// collapsed side is the side's own stored point.
///
/// # Errors
///
/// [`IsoRowError::Structure`], as [`interior_iso_u`]'s.
pub(crate) fn interior_row_u<T: SpanLocate>(
    s: &NurbsSurface<T>,
    u: T,
) -> Result<NurbsCurve3<T>, IsoRowError<T>> {
    match interior_iso_u(s, u) {
        Err(IsoRowError::WeightsNotSeparable { .. }) => {}
        row => return row,
    }
    let (_, nv) = s.control_counts();
    let Some((first, last)) = s.knot_values_u().locate(u) else {
        unreachable!("a poison parameter's row is given for any weights")
    };
    let w = s.held_weights();
    let spans = first.span().index()..=last.span().index();
    let rows = collapse(
        s,
        u,
        spans,
        |at| w[at],
        |sums, j| {
            let [x, y, z, on] = sums[j];
            [x / on, y / on, z / on, on]
        },
    );
    let ends = [(ChartEnd::Low, 0), (ChartEnd::High, nv - 1)].map(|(end, j)| {
        let side = ChartSide {
            fixed: ChartAxis::V,
            end,
        };
        crate::chart_singularity::spline_collapsed_row(s, side).map(|_| j)
    });
    let (control, weights) = (rows.iter().enumerate())
        .map(|(j, &[x, y, z, on])| {
            let at = if ends.contains(&Some(j)) {
                s.control()[j]
            } else {
                Point3::new(x, y, z)
            };
            (at, on)
        })
        .unzip();
    NurbsCurve3::new(s.knot_values_v().clone(), control, weights).map_err(|e| {
        IsoRowError::Structure {
            source: Built::new(e),
        }
    })
}

/// Why [`iso_boundary_row`] or [`interior_iso_u`] could not hand back
/// a row.
#[derive(Clone, Debug)]
pub enum IsoRowError<T: Real> {
    /// The fixed parameter is neither end of the surface's own domain
    /// along its axis, inside it or past it, so there is no domain-end float to
    /// re-state the description at ([`iso_boundary_row`]'s contract;
    /// the `u` collapse itself is [`interior_iso_u`]).
    Interior {
        /// The axis the row holds fixed.
        axis: ChartAxis,
        /// The parameter asked for, echoed as data.
        at: T,
        /// The surface's domain along `axis`.
        domain: (f64, f64),
    },
    /// The row is not valid spline structure — unreachable for a surface
    /// `NurbsSurface::new` built, surfaced rather than swallowed
    /// (D4 ¶2). Its text is the fact alone: the holder ends it, by
    /// whether the surface was built or read at rest.
    Structure {
        /// The spline layer's typed refusal of the row this door built.
        source: Built<SplineError>,
    },
    /// The domain-endpoint coincidence test escalated.
    Escalated {
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// The weight net varies along BOTH parameters, so the collapsed
    /// row's weights `W_j = Σᵢ Nᵢ(u*)·wᵢⱼ` are computed, not structure:
    /// no stored carrier can share the row's rational space, which is
    /// the seam class's whole hypothesis ([`interior_iso_u`]).
    WeightsNotSeparable {
        /// The net's `(nu, nv)` control counts.
        control_counts: (usize, usize),
    },
}

impl<T: Real> core::fmt::Display for IsoRowError<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Interior { axis, at, domain } => {
                let name = match axis {
                    ChartAxis::U => "u",
                    ChartAxis::V => "v",
                };
                write!(
                    f,
                    "iso_boundary_row: {name} = {at} is at neither end of the chart's {name} \
                     domain [{lo}, {hi}] — only a boundary row has a domain-end float to re-state the \
                     description at",
                    at = geom_core::prose::computed(at, geom_core::Dimension::Dimensionless),
                    lo = geom_core::Readable(domain.0),
                    hi = geom_core::Readable(domain.1),
                )
            }
            Self::Structure { source } => write!(
                f,
                "a surface's control net, or the iso row read from it, is not valid spline \
                 structure: {source}"
            ),
            Self::Escalated { source } => source
                .undecided(
                    "whether an edge lies on the boundary of its face's fitted surface",
                    source.ending(COINCIDENCE_RECOURSE),
                )
                .fmt(f),
            Self::WeightsNotSeparable { control_counts } => write!(
                f,
                "interior_iso_u: the ({}, {}) weight net varies along both u and v, \
                 so the collapsed row's weights are computed rather than structure and no \
                 carrier can share its rational space",
                control_counts.0, control_counts.1
            ),
        }
    }
}

impl<T: Real> std::error::Error for IsoRowError<T> {}

/// **The boundary row of a chart at a fixed parameter, selected by the
/// stored parameter** — [`boundary_iso_u`] (`axis` [`ChartAxis::U`],
/// the `u = const` row) or [`boundary_iso_v`] (`ChartAxis::V`) with the
/// end decided rather than passed, which is what a consumer holding an
/// iso chart image's fixed parameter actually has.
///
/// Returns the row together with the DOMAIN endpoint it sits at, as the
/// chart holds it, so the caller re-states the description against the
/// chart's own end knot rather than the parameter it came in with.
///
/// The coincidence `at = a₀` / `at = a₁` is a named margined decide
/// (`IsoRow::AtDomainEnd`), not an equality: a stored parameter and a
/// held end knot are two values, and asking whether they name the same
/// chart line is a question with a band. It is asked of the distance
/// between the chart's rows at the two, held from both sides in one
/// decision ([`geom_core::k_stats::decide_measured`]): the gap metered at
/// the chart's sup stretch along the axis ([`crate::stretch_ends`]) shows
/// the rows within the band, and two points of the rows at one parameter
/// show them apart. The stretch alone shows nothing past the band, where the
/// chart is slow beside that end. A parameter past an end names no row of
/// the chart: the end cell's polynomials, carried on, stand in for one, and
/// it is refused wherever the stretch does not show it at the end.
///
/// **Both ends are asked before either refuses**, in turn
/// ([`read_in_turn`], under `IsoRow::WhichEnd`). On a net closed along the
/// axis the rows at its two ends are one curve, so at the last end's
/// parameter the first is open: far off by the stretch, and no distance
/// away by the points. That says nothing of the last, which answers, and
/// nothing left open at the first stays on the record beside its answer.
/// Where both ends are shown, as on an axis collapsed under the band, the
/// first answers.
///
/// # Errors
///
/// [`IsoRowError`] — a parameter shown at neither end, one shown at none
/// with either open, or a row the spline layer refuses.
pub fn iso_boundary_row<T: Decide>(
    fit: &NurbsSurface<T>,
    axis: ChartAxis,
    at: T,
    band: Band,
) -> Result<(NurbsCurve3<T>, T), IsoRowError<T>> {
    // The domain as the chart holds it; the refusal names its value
    // channel.
    let held = match axis {
        ChartAxis::U => fit.knot_values_u(),
        ChartAxis::V => fit.knot_values_v(),
    };
    let (a0, a1) = held.structure_f64_interim().domain();
    let (h0, h1) = held.domain();
    // A parameter of the chart is no length: the gap from the end knot
    // is metered at the chart's certified sup stretch along that axis
    // (D4 (iii)), so a Zero puts the two rows within the band of each
    // other on the surface.
    let (stretch_u, stretch_v) = crate::stretch_ends(fit);
    let stretch = match axis {
        ChartAxis::U => stretch_u,
        ChartAxis::V => stretch_v,
    };
    // The points of the row at `x`, at even parameters across it.
    let across = match axis {
        ChartAxis::U => fit.knot_values_v().domain(),
        ChartAxis::V => fit.knot_values_u().domain(),
    };
    let on_row = |x: T, k: u32| {
        let y = across.0 + (across.1 - across.0) * (T::integer(k) / T::integer(MEASURED_PARTS));
        match axis {
            ChartAxis::U => fit.eval(x, y),
            ChartAxis::V => fit.eval(y, x),
        }
    };
    let is_end = |end: T| {
        let within = Held::read((at - end).abs()) * Held::bound(stretch.greatest().get());
        decide_measured(
            IsoRow::AtDomainEnd,
            Margin::held(within).upper_bound(),
            || {
                (0..=MEASURED_PARTS)
                    .map(|k| on_row(at, k).distance(on_row(end, k)))
                    .fold(T::zero(), |apart, d| apart.max(d))
                    .without_tangent()
            },
            band,
        )
        .map(|decided| decided.sign == Sign::Zero)
    };
    let ends = [(h0, Sign::Negative), (h1, Sign::Positive)];
    let read = read_in_turn(IsoRow::WhichEnd, ends, |(end, which)| {
        let ended = |ending| Err(Ended { ending, report: () });
        Ok::<_, core::convert::Infallible>(match is_end(end) {
            Ok(true) => Ok(which),
            Ok(false) => ended(AttemptEnd::Unread),
            Err(open) => ended(open.into()),
        })
    });
    let end = match read {
        Ok(Ok(Sign::Negative)) => (false, h0),
        Ok(Ok(Sign::Positive)) => (true, h1),
        Ok(Ok(Sign::Zero)) => unreachable!("an attempt answers the end it asked"),
        Ok(Err(Unanswered::Escalated { escalation, .. })) => {
            return Err(IsoRowError::Escalated { source: escalation });
        }
        Ok(Err(Unanswered::Unrecorded { .. })) => {
            return Err(IsoRowError::Interior {
                axis,
                at,
                domain: (a0, a1),
            });
        }
        Err(never) => match never {},
    };
    let row = match axis {
        ChartAxis::U => boundary_iso_u(fit, end.0),
        ChartAxis::V => boundary_iso_v(fit, end.0),
    }
    .map_err(|source| IsoRowError::Structure { source })?;
    Ok((row, end.1))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Point3;
    use geom_core::spline::KnotVector;

    use super::*;

    /// The shared 3×2 (u×v) bilinear-ish fixture.
    fn surface() -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        // Row-major iu·nv + iv, nv = 2.
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.5),
            Point3::new(1.0, 0.0, 0.2),
            Point3::new(1.0, 1.0, 0.9),
            Point3::new(2.0, 0.0, -0.3),
            Point3::new(2.0, 1.0, 0.1),
        ];
        NurbsSurface::<f64>::new(ku, kv, control, vec![geom_core::Real::one(); 6]).unwrap()
    }

    /// A poison `u*` locates no span, so the collapsed row is poison in
    /// every channel `u*` carries — at `Dual` the derivative channel
    /// too, where a bare `from_f64(NaN)` would be a dual constant whose
    /// derivative reads as a zero.
    #[test]
    fn a_poison_iso_parameter_collapses_to_a_row_poison_in_every_dual_channel() {
        let s = surface();
        let ku = s.knots_u_f64_interim().clone();
        let kv = s.knots_v_f64_interim().clone();
        let control: Vec<Point3<geom_core::Dual64>> = s
            .control()
            .iter()
            .map(|p| p.map(geom_core::Dual64::constant))
            .collect();
        let dual = NurbsSurface::new(
            geom_core::spline::Knots::from(ku).fixture_at(geom_core::Real::from_f64),
            geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
            control,
            vec![geom_core::Real::one(); 6],
        )
        .unwrap();
        let row = interior_iso_u(&dual, geom_core::Dual64::variable(f64::NAN))
            .expect("a separable net collapses");
        for p in row.control() {
            for c in [p.x, p.y, p.z] {
                assert!(c.value.is_nan() && c.deriv.is_nan(), "{p:?}");
            }
        }
    }

    /// The collapse reads the surface's HELD weights: a weight held as a
    /// `Dual` variable (one quantity along its u-row, so the net is
    /// constant along `v` on its value channel) moves the row's points
    /// exactly as it moves the surface at `(u*, v)`, value and tangent.
    #[test]
    fn the_collapsed_row_carries_a_held_weights_tangent() {
        use geom_core::Dual64;
        let s = surface();
        let c = Dual64::constant;
        let w = Dual64::variable(0.6);
        let dual = NurbsSurface::new(
            geom_core::spline::Knots::from(s.knots_u_f64_interim().clone()).fixture_at(c),
            geom_core::spline::Knots::from(s.knots_v_f64_interim().clone()).fixture_at(c),
            s.control().iter().map(|p| p.map(c)).collect(),
            vec![c(1.0), c(1.0), w, w, c(1.0), c(1.0)],
        )
        .unwrap();
        let u = 0.3;
        let row = interior_iso_u(&dual, c(u)).expect("a separable net collapses");
        let mut moved = false;
        for j in 0..=8 {
            let v = f64::from(j) / 8.0;
            let (on_row, on_surface) = (row.eval(c(v)), dual.eval(c(u), c(v)));
            for (a, b) in [
                (on_row.x, on_surface.x),
                (on_row.y, on_surface.y),
                (on_row.z, on_surface.z),
            ] {
                assert!((a.value - b.value).abs() < 1e-14, "v={v}: {a:?} vs {b:?}");
                assert!((a.deriv - b.deriv).abs() < 1e-12, "v={v}: {a:?} vs {b:?}");
                moved |= b.deriv != 0.0;
            }
        }
        assert!(moved, "the held weight reached no point of the row");
    }

    /// **A weight that moves out of its case moves the row as it moves the
    /// surface**: on nets whose weights are constant along `u`, along `v`
    /// and both, one weight moves alone. The row is the surface at
    /// `(u*, v)`, value and tangent, its values the plain row's bit for
    /// bit. Red where a case drops the weights that it reads as constant.
    #[test]
    fn a_weight_moving_out_of_its_case_moves_the_row() {
        use geom_core::Dual64;
        let s = surface();
        let c = Dual64::constant;
        let nets = [
            [1.0; 6],
            [0.6, 1.7, 0.6, 1.7, 0.6, 1.7],
            [0.6, 0.6, 1.7, 1.7, 0.9, 0.9],
        ];
        for (net, u) in nets.iter().flat_map(|n| [(n, 0.3), (n, 0.5), (n, 0.8)]) {
            let plain = NurbsSurface::new(
                s.knot_values_u().clone(),
                s.knot_values_v().clone(),
                s.control().to_vec(),
                net.to_vec(),
            )
            .unwrap();
            let plain = interior_iso_u(&plain, u).unwrap();
            let mut moved = false;
            for k in 0..net.len() {
                let mut w = net.map(c);
                w[k] = Dual64::variable(net[k]);
                let dual = NurbsSurface::new(
                    s.knot_values_u().fixture_at(c),
                    s.knot_values_v().fixture_at(c),
                    s.control().iter().map(|p| p.map(c)).collect(),
                    w.to_vec(),
                )
                .unwrap();
                let row = interior_iso_u(&dual, c(u)).expect("a separable net collapses");
                for (p, q) in row.control().iter().zip(plain.control()) {
                    let p = p.to_array().map(|x| x.value.to_bits());
                    assert_eq!(p, q.to_array().map(f64::to_bits), "{net:?}, {k}, u={u}");
                }
                for (p, q) in row.held_weights().iter().zip(plain.weights()) {
                    assert_eq!(p.value.to_bits(), q.to_bits(), "{net:?}, {k}, u={u}");
                }
                for v in [0.0, 0.2, 0.7, 1.0] {
                    let on = [row.eval(c(v)), dual.eval(c(u), c(v))].map(Point3::to_array);
                    for (a, b) in on[0].iter().zip(on[1]) {
                        assert!(
                            (a.value - b.value).abs() < 1e-14,
                            "{net:?}, {k}: {a:?} vs {b:?}"
                        );
                        assert!(
                            (a.deriv - b.deriv).abs() < 1e-12,
                            "{net:?}, {k}: {a:?} vs {b:?}"
                        );
                        moved |= b.deriv.abs() > 1e-2;
                    }
                }
            }
            assert!(moved, "{net:?}: no weight moved the row");
        }
    }

    /// **A boxed row holds the row of every member**, value and tangent: on
    /// the nets of [`interior_iso_u`]'s cases, one weight's tangent a box,
    /// and `u` a box astride the knot `0.5`, where the net's two spans have
    /// two tangents, and its tangent a box. Red where the row is one
    /// span's.
    #[test]
    fn a_boxed_row_holds_every_members_row_across_a_knot() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Dual64, DualInterval, Interval};
        let s = surface();
        let row = |w: &[Dual64], u: Dual64| {
            let c = Dual64::constant;
            let net = NurbsSurface::new(
                s.knot_values_u().fixture_at(c),
                s.knot_values_v().fixture_at(c),
                s.control().iter().map(|p| p.map(c)).collect(),
                w.to_vec(),
            );
            interior_iso_u(&net.unwrap(), u).unwrap()
        };
        let (values, rates, turns) = ([0.45, 0.55], [0.5, 1.0], [-0.25, 0.5]);
        let iv = |[a, b]: [f64; 2]| Interval::from_bounds(a, b);
        let c = |x: f64| DualInterval::constant(Interval::from_f64(x));
        for net in [
            [1.0; 6],
            [0.6, 1.7, 0.6, 1.7, 0.6, 1.7],
            [0.6, 0.6, 1.7, 1.7, 0.9, 0.9],
        ] {
            for k in 0..net.len() {
                let mut w = net.map(c);
                w[k] = DualInterval::new(iv([net[k]; 2]), iv(rates));
                let boxed = NurbsSurface::new(
                    s.knot_values_u().fixture_at(c),
                    s.knot_values_v().fixture_at(c),
                    s.control()
                        .iter()
                        .map(|p| p.map(Interval::from_f64))
                        .map(|p| p.map(DualInterval::constant))
                        .collect(),
                    w.to_vec(),
                );
                let boxed =
                    interior_iso_u(&boxed.unwrap(), DualInterval::new(iv(values), iv(turns)))
                        .unwrap();
                let flat = |row: &NurbsCurve3<DualInterval>| -> Vec<DualInterval> {
                    let points = row.control().iter().flat_map(|p| p.to_array());
                    points.chain(row.held_weights().iter().copied()).collect()
                };
                let boxed = flat(&boxed);
                for member in 0..20_u32 {
                    let (a, b, t) = (member / 4, member as usize % 2, member as usize / 2 % 2);
                    let u = values[0] + (values[1] - values[0]) * f64::from(a) / 4.0;
                    let mut w = net.map(Dual64::constant);
                    w[k] = Dual64::new(net[k], rates[b]);
                    let member = row(&w, Dual64::new(u, turns[t]));
                    let points = member.control().iter().flat_map(|p| p.to_array());
                    for (m, held) in points
                        .chain(member.held_weights().iter().copied())
                        .zip(&boxed)
                    {
                        let within = |x: f64, held: Interval| {
                            held.lo() - 1e-12 <= x && x <= held.hi() + 1e-12
                        };
                        assert!(
                            within(m.value, held.value) && within(m.deriv, held.deriv),
                            "{net:?}, weight {k}, u={u}: {m:?} in {held:?}"
                        );
                    }
                }
            }
        }
    }

    /// [`iso_boundary_row`] selects the row the stored parameter names,
    /// hands back the chart's OWN end knot for it, and refuses an
    /// interior parameter rather than approximating one.
    ///
    /// The row is asserted against the surface, not against a constant:
    /// it carries `knots_v` verbatim, which is the whole reason a
    /// consumer extracts instead of elevating and refining its own
    /// carrier into that space.
    #[test]
    fn iso_boundary_row_selects_by_parameter_and_refuses_the_interior() {
        let s = surface();
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let (u0, u1) = s.knots_u_f64_interim().domain();

        let (first, at) =
            iso_boundary_row(&s, ChartAxis::U, u0, band).expect("the u0 row extracts");
        assert_eq!(
            at, u0,
            "the description is re-stated at the chart's own float"
        );
        assert_eq!(
            first.knots_f64_interim().knots(),
            s.knots_v_f64_interim().knots()
        );
        let want = boundary_iso_u(&s, false).unwrap();
        assert!(
            first
                .control()
                .iter()
                .zip(want.control())
                .all(|(a, b)| a.equals_exactly(*b)),
            "the selected row IS the u0 row, point for point"
        );

        let (last, at) = iso_boundary_row(&s, ChartAxis::U, u1, band).expect("the u1 row extracts");
        assert_eq!(at, u1);
        let want = boundary_iso_u(&s, true).unwrap();
        assert!(
            last.control()
                .iter()
                .zip(want.control())
                .all(|(a, b)| a.equals_exactly(*b)),
            "and the u1 row for the other end"
        );

        let mid = (u0 + u1) * 0.5;
        let e =
            iso_boundary_row(&s, ChartAxis::U, mid, band).expect_err("an interior u has no row");
        assert!(
            matches!(e, IsoRowError::Interior { axis: ChartAxis::U, at, domain }
                if at == mid && domain == (u0, u1)),
            "expected the interior refusal echoing the ask, got {e}"
        );

        // The `v` axis selects a column the same way: its row runs over
        // `knots_u`, and an interior `v` refuses naming its axis.
        let (v0, v1) = s.knots_v_f64_interim().domain();
        for (end, v) in [(false, v0), (true, v1)] {
            let (column, at) =
                iso_boundary_row(&s, ChartAxis::V, v, band).expect("a boundary column extracts");
            assert_eq!(at, v);
            assert_eq!(
                column.knots_f64_interim().knots(),
                s.knots_u_f64_interim().knots()
            );
            let want = boundary_iso_v(&s, end).unwrap();
            assert!(
                column
                    .control()
                    .iter()
                    .zip(want.control())
                    .all(|(a, b)| a.equals_exactly(*b)),
                "the selected column IS the v = {v} column, point for point"
            );
        }
        let e = iso_boundary_row(&s, ChartAxis::V, 0.5 * (v0 + v1), band)
            .expect_err("an interior v has no row");
        assert!(
            matches!(
                e,
                IsoRowError::Interior {
                    axis: ChartAxis::V,
                    ..
                }
            ),
            "expected the interior refusal on v, got {e}"
        );
        assert!(e.to_string().contains("v = 0.5"), "{e}");
    }

    /// The collapse IS `S(u*, ·)`: on the 3×2 fixture, at a mid-span
    /// `u*` and at the interior knot, the extracted curve matches dense
    /// evaluation; at a domain end it is the boundary row bit for bit.
    #[test]
    fn interior_iso_matches_surface_evaluation() {
        let s = surface();
        for u in [0.25, 0.5, 0.8] {
            let c = interior_iso_u(&s, u).unwrap();
            assert_eq!(
                c.knots_f64_interim().knots(),
                s.knots_v_f64_interim().knots()
            );
            for i in 0..=8 {
                let t = f64::from(i) / 8.0;
                assert!(
                    c.eval(t).distance(s.eval(u, t)) < 1e-15,
                    "u* = {u}, v = {t}"
                );
            }
        }
        let end = interior_iso_u(&s, 1.0).unwrap();
        let copy = boundary_iso_u(&s, true).unwrap();
        assert!(
            end.control()
                .iter()
                .zip(copy.control())
                .all(|(a, b)| a.equals_exactly(*b)),
            "at a domain end the collapse is the boundary row's copy"
        );
    }

    /// A rational net whose weights vary along `u` only (a quarter
    /// circle swept in `v`, case (b)): the collapse carries the weights
    /// through `λ` and the row is wrapped polynomial. The transposed
    /// net (the quarter circle as the `v` profile, case (a)) wraps row
    /// 0's weights. A net varying both ways refuses typed.
    #[test]
    fn interior_iso_rational_cases() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let h = core::f64::consts::FRAC_1_SQRT_2;
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for (x, y, w) in [(1.0, 0.0, 1.0), (1.0, 1.0, h), (0.0, 1.0, 1.0)] {
            for z in [0.0, 2.0] {
                control.push(Point3::new(x, y, z));
                weights.push(w);
            }
        }
        let s = NurbsSurface::<f64>::new(ku.clone(), kv.clone(), control.clone(), weights.clone())
            .unwrap();
        let c = interior_iso_u(&s, 0.3).unwrap();
        assert!(
            c.weights().iter().all(|w| *w == 1.0),
            "case (b) wraps polynomial"
        );
        for i in 0..=4 {
            let t = f64::from(i) / 4.0;
            let p = c.eval(t);
            assert!(p.distance(s.eval(0.3, t)) < 1e-14);
            assert!(
                (p.x.hypot(p.y) - 1.0).abs() < 1e-14,
                "on the cylinder: {p:?}"
            );
        }
        // Case (a): the same quarter circle as the PROFILE in `v`, swept
        // along `u` — weights vary along `v` only, so the collapsed row
        // carries row 0's weights and is the rational arc itself.
        let sa = {
            let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let mut control = Vec::new();
            let mut weights = Vec::new();
            for z in [0.0, 2.0] {
                for (x, y, w) in [(1.0, 0.0, 1.0), (1.0, 1.0, h), (0.0, 1.0, 1.0)] {
                    control.push(Point3::new(x, y, z));
                    weights.push(w);
                }
            }
            NurbsSurface::<f64>::new(ku, kv, control, weights).unwrap()
        };
        let c = interior_iso_u(&sa, 0.3).unwrap();
        assert_eq!(
            c.weights(),
            &[1.0, h, 1.0],
            "case (a) wraps row 0's weights"
        );
        for i in 0..=4 {
            let t = f64::from(i) / 4.0;
            let p = c.eval(t);
            assert!(p.distance(sa.eval(0.3, t)) < 1e-14);
            assert!(
                (p.x.hypot(p.y) - 1.0).abs() < 1e-14,
                "on the cylinder: {p:?}"
            );
        }
        weights[3] = 0.9;
        let s = NurbsSurface::<f64>::new(ku, kv, control, weights).unwrap();
        let e = interior_iso_u(&s, 0.3).expect_err("a net varying both ways has no shared space");
        assert!(
            matches!(
                e,
                IsoRowError::WeightsNotSeparable {
                    control_counts: (3, 2)
                }
            ),
            "{e}"
        );
    }

    /// **A net whose weights vary along both parameters has a row for a reader
    /// that takes computed weights**, the surface's own at that parameter, and
    /// one that ends at a collapsed side ends at its stored point.
    #[test]
    fn a_net_weighted_both_ways_has_a_row_of_computed_weights() {
        let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let pole = Point3::new(0.1, 0.2, 0.3);
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for (x, y, wu) in [(1.0, 0.0, 1.0), (1.0, 1.0, 0.7), (0.0, 1.0, 1.3)] {
            for (r, z, wv) in [(0.0, 0.0, 0.9), (1.0, 0.1, 0.6), (0.8, 1.0, 1.7)] {
                control.push(if r == 0.0 {
                    pole
                } else {
                    Point3::new(r * x, r * y, z)
                });
                weights.push(wu * wv);
            }
        }
        let s = NurbsSurface::<f64>::new(knots(), knots(), control, weights).unwrap();
        assert!(interior_iso_u(&s, 0.3).is_err());
        let c = super::interior_row_u(&s, 0.3).unwrap();
        assert!(c.control()[0].equals_exactly(pole));
        for i in 0..=8 {
            let t = f64::from(i) / 8.0;
            assert!(c.eval(t).distance(s.eval(0.3, t)) < 1e-15);
        }
    }

    /// A parameter that is on the row for one member of a box and off it
    /// for another is undecided over the box, and no interior parameter.
    #[test]
    fn a_boundary_row_whose_members_part_is_undecided_over_their_box() {
        fn at<T: Decide>(w: T) -> Result<bool, IsoRowError<T>> {
            let k = || {
                geom_core::spline::Knots::from(KnotVector::unit_segment(
                    core::num::NonZeroUsize::MIN,
                ))
                .fixture_at(T::from_f64)
            };
            let (z, o) = (T::zero(), T::one());
            // `w` metres along `u`.
            let control = [(z, z), (z, o), (w, z), (w, o)].map(|(x, y)| Point3::new(x, y, z));
            let net = NurbsSurface::new(k(), k(), control.to_vec(), vec![o; 4]).unwrap();
            let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
            match iso_boundary_row(&net, ChartAxis::U, T::from_f64(0.5e-9), band) {
                Ok(_) => Ok(true),
                Err(IsoRowError::Interior { .. }) => Ok(false),
                Err(e) => Err(e),
            }
        }
        assert!(at(1.0).unwrap());
        assert!(!at(100.0).unwrap());
        let boxed = at(geom_core::Interval::from_bounds(1.0, 100.0));
        assert!(
            matches!(&boxed, Err(IsoRowError::Escalated { source }) if !source.terminal_sliver),
            "{:?}",
            boxed.err()
        );
    }

    /// **A row the stretch puts past the band and the chart does not is
    /// open.** The chart's rows stand at `x = 0, 0.01, 1`, so beside `u = 0`
    /// it is a hundredth as fast as its sup: at `u = 2e-8`, inside the end
    /// and past it, the row is `4e-10` m from the boundary row. A row
    /// `20ε` off is at neither end.
    #[test]
    fn a_row_near_a_slow_side_is_not_called_off_it() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let control = [0.0, 0.01, 1.0]
            .into_iter()
            .flat_map(|x| [0.0, 1.0].map(|z| Point3::new(x, 0.0, z)))
            .collect();
        let net = NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = |u: f64| iso_boundary_row(&net, ChartAxis::U, u, band).map(|(_, end)| end);
        assert!(matches!(read(1e-10), Ok(end) if end == 0.0));
        for u in [2e-8, -2e-8] {
            assert!(net.eval(u, 0.5).distance(net.eval(0.0, 0.5)) < 0.5 * band.zero());
            let got = read(u);
            assert!(
                matches!(got, Err(IsoRowError::Escalated { .. })),
                "u = {u:e}: {got:?}"
            );
        }
        for u in [1e-6, -1e-6] {
            let got = read(u);
            assert!(
                matches!(got, Err(IsoRowError::Interior { .. })),
                "u = {u:e}: {got:?}"
            );
        }
    }

    /// **Each end of a net closed along the axis is read**, and leaves no
    /// escalation. The rows at its two ends are one curve, so at the last
    /// end's parameter the first is open: past the band by the stretch, and
    /// no distance off by the points. Half-way round, where the loop stands
    /// off its start, the parameter is at neither end. Both ways round, at
    /// `f64` and at `Interval`.
    #[test]
    fn each_end_of_a_closed_net_is_read() {
        fn read<T: Decide>() {
            let loop_knots =
                || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
            let segment = || KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
            let held = |k: KnotVector| geom_core::spline::Knots::from(k).fixture_at(T::from_f64);
            let ring = [(0.0, 1.0), (4.0, -3.0), (-4.0, -3.0), (0.0, 1.0)];
            let at = |(x, y): (f64, f64), z: f64| Point3::new(x, y, z).map(T::from_f64);
            let around_u = ring
                .iter()
                .flat_map(|&p| [at(p, 0.0), at(p, 1.0)])
                .collect();
            let around_v = [0.0, 1.0]
                .into_iter()
                .flat_map(|z| ring.map(|p| at(p, z)))
                .collect();
            let nets = [
                (ChartAxis::U, held(loop_knots()), held(segment()), around_u),
                (ChartAxis::V, held(segment()), held(loop_knots()), around_v),
            ];
            let band = Band::new(1e-9, 1e-8).unwrap();
            for (axis, ku, kv, control) in nets {
                let net = NurbsSurface::new(ku, kv, control, vec![T::one(); 8]).unwrap();
                for (end, last) in [(T::zero(), false), (T::one(), true)] {
                    let scope = geom_core::k_stats::Bracket::open();
                    let got = iso_boundary_row(&net, axis, end, band);
                    let recorded = scope.finish();
                    let (row, fixed) = got.unwrap_or_else(|e| panic!("{axis:?} {last}: {e}"));
                    let same = |a: T, b: T| a.structure_ends() == b.structure_ends();
                    assert!(same(fixed, end), "{axis:?} {last}: {fixed:?}");
                    let want = match axis {
                        ChartAxis::U => boundary_iso_u(&net, last),
                        ChartAxis::V => boundary_iso_v(&net, last),
                    }
                    .unwrap();
                    assert!(
                        (row.control().iter().zip(want.control()))
                            .all(|(a, b)| same(a.x, b.x) && same(a.y, b.y) && same(a.z, b.z))
                    );
                    assert!(recorded.escalations.is_empty(), "{axis:?} {last}");
                }
                let half = iso_boundary_row(&net, axis, T::from_f64(0.5), band);
                assert!(
                    matches!(half, Err(IsoRowError::Interior { .. })),
                    "{axis:?}: {half:?}"
                );
            }
        }
        read::<f64>();
        read::<geom_core::Interval>();
    }

    /// **Two ends whose rows stand near each other are both asked, whatever
    /// the net's closing reads**: here the last row is five zeros off the
    /// first, which is in band and called neither closed nor open.
    #[test]
    fn the_last_end_of_a_nearly_closed_net_is_read() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let control = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (5e-9, 0.0)]
            .into_iter()
            .flat_map(|(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
            .collect();
        let net = NurbsSurface::new(ku, kv, control, vec![1.0; 8]).unwrap();
        assert!(!crate::spline_net_closes(&net, ChartAxis::U, band));
        for u in [0.0, 1.0] {
            let got = iso_boundary_row(&net, ChartAxis::U, u, band).map(|(_, end)| end);
            assert!(matches!(got, Ok(end) if end == u), "u = {u}: {got:?}");
        }
    }

    /// The boundary-row coincidence escalating, raised for real at
    /// each margin kind: its sentence says what was being decided,
    /// keeps what the kind adds to the ending (a lever in front of the
    /// door's, or, at a value, the tolerance arm after it), and routes
    /// the one lever a door without a declaration has, once.
    #[test]
    fn an_escalated_row_states_its_decision_and_no_declaration() {
        let band = geom_core::Band::new(1e-6, 1e-3).unwrap();
        let s = surface();
        let value = iso_boundary_row(&s, ChartAxis::U, 1e-4, band).map(|_| ());
        let invalid = iso_boundary_row(&s, ChartAxis::U, f64::NAN, band).map(|_| ());
        let enclosure = iso_boundary_row(
            &s.fixture_at(<geom_core::Interval as Real>::from_f64),
            ChartAxis::U,
            geom_core::Interval::from_bounds(-1e-4, 1e-4),
            band,
        )
        .map(|_| ())
        .map_err(|e| match e {
            IsoRowError::Escalated { source } => IsoRowError::<f64>::Escalated { source },
            other => panic!("the straddling enclosure escalates, got {other}"),
        });
        for (kind, got, added) in [
            (
                "value",
                value,
                "or, if this size is intended, tighten the tolerance below",
            ),
            (
                "invalid",
                invalid,
                "Recourse: check the operation's inputs upstream, then",
            ),
            (
                "enclosure",
                enclosure,
                "Recourse: subdivide the parameter box",
            ),
        ] {
            let e = got.expect_err("the margin is in the band");
            let IsoRowError::Escalated { source } = &e else {
                panic!("{kind}: {e}");
            };
            let text = e.to_string();
            assert!(
                text.starts_with(&format!(
                    "whether an edge lies on the boundary of its face's fitted surface is \
                     undecided: {}. Recourse: ",
                    source.payload()
                )),
                "{kind}: the one undecided shape: {text}"
            );
            assert!(
                test_utils::refusal::subjectless_escalations(&text).is_empty(),
                "{kind}: the escalation names its decision: {text}"
            );
            assert_eq!(
                test_utils::refusal::recourse_markers(&text),
                1,
                "{kind}: one recourse: {text}"
            );
            assert!(
                text.contains(added),
                "{kind}: the margin kind keeps what it adds to the ending: {text}"
            );
            // The door's one lever, labelled (the marker count above
            // reads the label) and — on a band-decided arm whose margin
            // gives one — followed by the tolerance below which a
            // smaller one decides it. An unreadable or straddling
            // margin puts its own lever in front of the door's, so the
            // door's is read by `contains` rather than by position. Never a declaration:
            // this door takes none.
            assert!(
                text.contains(COINCIDENCE_RECOURSE) && !text.contains("declare"),
                "{kind}: no declaration is offered where none is taken: {text}"
            );
        }
    }

    /// A 3×2 (u×v) bilinear-ish surface: boundary extraction matches
    /// dense evaluation along each boundary.
    #[test]
    fn boundary_isos_match_surface_evaluation() {
        let s = surface();
        let u0 = boundary_iso_u(&s, false).unwrap();
        let u1 = boundary_iso_u(&s, true).unwrap();
        let v0 = boundary_iso_v(&s, false).unwrap();
        let v1 = boundary_iso_v(&s, true).unwrap();
        for i in 0..=8 {
            let t = f64::from(i) / 8.0;
            assert!(u0.eval(t).distance(s.eval(0.0, t)) < 1e-15);
            assert!(u1.eval(t).distance(s.eval(1.0, t)) < 1e-15);
            assert!(v0.eval(t).distance(s.eval(t, 0.0)) < 1e-15);
            assert!(v1.eval(t).distance(s.eval(t, 1.0)) < 1e-15);
        }
    }
}
