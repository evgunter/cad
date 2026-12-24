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

use geom::NurbsSurface;
use geom::{Curve3, NurbsCurve3};
use geom_core::k_stats::decide;
use geom_core::spline::basis::basis_funs_in;
use geom_core::spline::{Built, SpanLocate, SplineError};
use geom_core::{Band, COINCIDENCE_RECOURSE, Decide, Indeterminate, Margin, Point3, Real, Sign};

use crate::ssi::ChartAxis;

geom_core::decisions! {
    /// Where an iso row stands in its chart's domain.
    pub enum IsoRow {
        /// The row is an end of the domain.
        AtDomainEnd,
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
    let weights = s.weights()[base..base + nv].to_vec();
    NurbsCurve3::new(s.knot_values_v().clone(), control, weights).map_err(Built::new)
}

/// `column` run back: its knots reflected through 0
/// ([`KnotVector::negated`](geom_core::spline::KnotVector::negated), exact for every vector), its control
/// points and weights reversed, so on `[−b, −a]` its point at `t` is
/// `column`'s at `−t`. A wrap edge a construction lays against its
/// column's direction is carried by this (D1), on that reflected
/// domain; the seam-class pcurve certification reads the relation back
/// with [`KnotVector::is_reflection_of`](geom_core::spline::KnotVector::is_reflection_of).
///
/// The reflection about the column's own domain, `a + b − t`, is not
/// offered: `a + b − k` is not an `f64` for most knots (`1 − fl(1/3)`,
/// on a four-section loft's column), and a curve on rounded knots is
/// not the column run back.
#[must_use]
pub fn reversed_column<T: SpanLocate>(column: &NurbsCurve3<T>) -> NurbsCurve3<T> {
    NurbsCurve3::new(
        column.knot_values().negated(),
        column.control().iter().rev().copied().collect(),
        column.weights().iter().rev().copied().collect(),
    )
    .unwrap_or_else(|e| unreachable!("a valid curve's net reversed onto its negated knots: {e}"))
}

/// **`carrier` run back**: the curve whose point at `t` is its own at
/// `−t`. A net's is its reflection through 0 ([`reversed_column`]); any
/// other's negates and permutes the numbers it stores
/// ([`Curve3::reversed`]).
///
/// It is exact for every kind in those numbers: none is rounded. Run back
/// twice it is `carrier` again, value for value, and bit for bit but that
/// a knot or a spiric's offset stored as `-0.0` comes back `0.0`. An
/// evaluation is another matter: the point read at `t` and the one read
/// here at `−t` come by different roundings, and can differ by about
/// `1e-15` of the curve's size.
#[must_use]
pub fn carrier_run_back<T: SpanLocate>(carrier: &Curve3<T>) -> Curve3<T> {
    match carrier {
        Curve3::Nurbs(net) => Curve3::Nurbs(std::sync::Arc::new(reversed_column(net))),
        other => other
            .reversed()
            .unwrap_or_else(|| unreachable!("a net alone states no reversal of its own")),
    }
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
    let weights = (0..nu).map(|iu| s.weights()[iu * nv + offset]).collect();
    NurbsCurve3::new(s.knot_values_u().clone(), control, weights).map_err(Built::new)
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
///   `λᵢ = Nᵢ(u*)·wᵢ₀ / Σₖ Nₖ(u*)·wₖ₀`; the row carries weights `1.0`
///   (every sweep wall, a loft whose sections share one arc, and every
///   imported cylinder wall is this case; a loft whose arc sweep differs
///   per section is neither).
///
/// A polynomial net is both at once; any other net refuses
/// [`IsoRowError::WeightsNotSeparable`]. The tests are bitwise on
/// stored structure, never a banded compare.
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
    // The separability tests read the weights' value channel, bitwise
    // (structure decisions); the factors and the row's weights are the
    // held weights.
    let c = s.weights_f64_interim();
    let w = s.weights();
    let along_u_constant = (0..nu).all(|i| (0..nv).all(|j| c[i * nv + j] == c[j]));
    let along_v_constant = (0..nu).all(|i| (0..nv).all(|j| c[i * nv + j] == c[i * nv]));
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
    let mut hulled: Option<Vec<Point3<T>>> = None;
    for index in first.span().index()..=last.span().index() {
        // The locator's range may cross an EMPTY span (interior knot
        // multiplicity); the evaluators skip those the same way.
        let Some(span) = ku.span(index) else {
            continue;
        };
        let n = basis_funs_in(span, u);
        let base = span.span().first_control();
        // `λᵢ = Nᵢ·ωᵢ / Σₖ Nₖ·ωₖ`, the denominator once per span (it
        // does not depend on `j`). In case (a) `ωᵢ = 1` and the
        // denominator is the partition of unity, identically 1 in ℝ:
        // dividing by its enclosure would only widen the row, so the
        // row is the bare sum there — which still encloses the exact
        // point, because the exact `Σ Nᵢ` IS 1.
        let lam: Vec<T> = n
            .iter()
            .enumerate()
            .map(|(r, nr)| *nr * omega[base + r])
            .collect();
        let den = lam.iter().fold(T::zero(), |acc, l| acc + *l);
        let row: Vec<Point3<T>> = (0..nv)
            .map(|j| {
                let (mut x, mut y, mut z) = (T::zero(), T::zero(), T::zero());
                for (r, l) in lam.iter().enumerate() {
                    let p = s.control()[(base + r) * nv + j];
                    x = x + *l * p.x;
                    y = y + *l * p.y;
                    z = z + *l * p.z;
                }
                if along_u_constant {
                    Point3::new(x, y, z)
                } else {
                    Point3::new(x / den, y / den, z / den)
                }
            })
            .collect();
        hulled = Some(match hulled {
            None => row,
            Some(acc) => acc
                .iter()
                .zip(&row)
                .map(|(a, b)| {
                    Point3::new(
                        a.x.enclosure_hull(b.x),
                        a.y.enclosure_hull(b.y),
                        a.z.enclosure_hull(b.z),
                    )
                })
                .collect(),
        });
    }
    // The locator's range is inclusive and its ends are validated
    // spans, so at least one iteration produced a row.
    let Some(control) = hulled else {
        unreachable!("locate_spans returned no nonempty span")
    };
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
    /// The fixed parameter is not either end of the surface's own
    /// domain along its axis, so there is no domain-end float to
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
                    "iso_boundary_row: {name} = {at} is interior to the chart's {name} domain \
                     [{lo}, {hi}] — only a boundary row has a domain-end float to re-state the \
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
/// chart line is a question with a band. The parameter gap is metered at
/// the chart's sup stretch along the axis ([`NurbsSurface::stretch_sup`]),
/// so the band reads metres on the surface, not knot units.
///
/// # Errors
///
/// [`IsoRowError`] — an interior parameter, an escalated coincidence,
/// or a row the spline layer refuses.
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
    let (stretch_u, stretch_v) = fit.stretch_sup();
    let stretch = match axis {
        ChartAxis::U => stretch_u,
        ChartAxis::V => stretch_v,
    };
    let is_end = |end: T| -> Result<bool, IsoRowError<T>> {
        // span-end-gap: sup — metered at the chart's sup stretch, so a Zero is within the band in
        // arc and reads as the domain's end soundly
        let margin = Margin::metered_sup(at - end, stretch);
        let sign =
            decide(IsoRow::AtDomainEnd, margin, band).map_err(|source| IsoRowError::Escalated {
                source: source.erased(),
            })?;
        Ok(sign == Sign::Zero)
    };
    let end = if is_end(h0)? {
        (false, h0)
    } else if is_end(h1)? {
        (true, h1)
    } else {
        return Err(IsoRowError::Interior {
            axis,
            at,
            domain: (a0, a1),
        });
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
