//! **A column in band of a chart's side, its bound against a dense
//! sampling of the chart**, and what is refused past the side and where
//! the chart's weights do not separate.
//!
//! The charts are ones on which a column beside a side is not a plain
//! blend of two rows: one whose first `u` span is shorter than the
//! band, one with a knot of the degree's multiplicity a band's width
//! inside the side, and one with weights that vary along `u`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::Curve3;
use geom::{NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{Pcurve, PcurveCache, PcurveCertifyError};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, CertifiedEnclosure, Decide, Interval, Point3};
use std::sync::Arc;

/// Degree 3 in `u` over the interior knots `inner`, degree 2 in `v`, a
/// few metres across, bowed both ways, `wu` the weight of each `u` row.
fn chart(inner: &[f64], wu: impl Fn(usize) -> f64) -> NurbsSurface<f64> {
    let mut ku = vec![0.0; 4];
    ku.extend_from_slice(inner);
    ku.extend([1.0; 4]);
    let ku = KnotVector::clamped(ku, 3).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for i in 0..4 + inner.len() {
        // Greville abscissae, so a short span's rows stand close together
        // and the chart's speed stays that of the whole.
        let g = ku.knots()[i + 1..=i + 3].iter().sum::<f64>() / 3.0;
        for j in 0..4 {
            let v = f64::from(j) / 3.0;
            control.push(Point3::new(
                2.0 * g,
                0.4 * g * (1.0 - g) + 0.2 * v * (1.0 - v),
                v + 0.1 * g * v,
            ));
            weights.push(wu(i));
        }
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

fn charts() -> Vec<(&'static str, NurbsSurface<f64>)> {
    let z = band().zero();
    vec![
        ("plain", chart(&[1.0 / 3.0, 2.0 / 3.0], |_| 1.0)),
        ("short end spans", chart(&[0.7 * z, 1.0 - 0.7 * z], |_| 1.0)),
        (
            "full knots beside the sides",
            chart(&[z, z, z, 1.0 - z, 1.0 - z, 1.0 - z], |_| 1.0),
        ),
        (
            "weights along u",
            chart(&[1.0 / 3.0, 2.0 / 3.0], |i| {
                [2.0, 0.5, 1.5, 1.0, 0.4, 1.7][i]
            }),
        ),
    ]
}

/// The chart's column at `u`, `off` metres to the side of itself.
fn carrier(chart: &NurbsSurface<f64>, u: f64, off: f64) -> NurbsCurve3<f64> {
    let row = geom_brep::interior_iso_u(chart, u).unwrap();
    let moved = row
        .control()
        .iter()
        .map(|p| Point3::new(p.x, p.y + off, p.z))
        .collect();
    NurbsCurve3::new(row.knot_values().clone(), moved, row.weights().to_vec()).unwrap()
}

fn certify<T: Decide>(
    chart: &NurbsSurface<f64>,
    carrier: &NurbsCurve3<f64>,
    u: T,
) -> Result<PcurveCache<T>, PcurveCertifyError> {
    PcurveCache::certify(
        Pcurve::IsoLine {
            line: geom_brep::ChartLine::column(u),
            at0: T::zero(),
            rate: T::one(),
        },
        T::zero(),
        T::one(),
        &Curve3::Nurbs(Arc::new(carrier.fixture_at(T::from_f64))),
        &Surface::Nurbs(Arc::new(chart.fixture_at(T::from_f64))),
        band(),
    )
}

/// The largest `|S(u, v) − C(v)|` over 500 stations.
fn dense(chart: &NurbsSurface<f64>, carrier: &NurbsCurve3<f64>, u: f64) -> f64 {
    (0..=500)
        .map(|i| f64::from(i) / 500.0)
        .map(|v| chart.eval(u, v).distance(carrier.eval(v)))
        .fold(0.0, f64::max)
}

fn stretch(chart: &NurbsSurface<f64>) -> f64 {
    geom_brep::chart_stretch_sup(&Surface::Nurbs(Arc::new(chart.clone())))
        .unwrap()
        .0
        .get()
}

/// Rounding of a chart a few metres across.
const ROUNDING: f64 = 1e-14;

/// Every value in band inside a side certifies, and its bound holds the
/// dense miss of a carrier half the band's zero off the column.
fn the_bound_holds_a_dense_miss<T: Decide + Bounds + CertifiedEnclosure>() {
    let (z, e) = (band().zero(), band().escalate());
    for (name, chart) in charts() {
        let s = stretch(&chart);
        for (side, inward) in [(0.0, 1.0), (1.0, -1.0)] {
            for metres in [1.01 * z, 1.5 * z, 3.0 * z, 0.99 * e, 1.5 * e] {
                let u = side + inward * metres / s;
                for off in [0.0, 0.4 * z] {
                    let c = carrier(&chart, u, off);
                    let row = certify::<T>(&chart, &c, T::from_f64(u)).unwrap_or_else(|x| {
                        panic!("{name}, {metres:e} m inside {side}, off {off:e}: {x:?}")
                    });
                    let bound = row.certificate().envelope.hi();
                    let miss = dense(&chart, &c, u);
                    assert!(
                        miss <= bound + ROUNDING,
                        "{name}, {metres:e} m inside {side}, off {off:e}: {miss:e} past {bound:e}"
                    );
                    assert!(bound <= z, "{name}: {bound:e}");
                }
            }
        }
    }
}

#[test]
fn the_bound_of_a_column_in_band_of_a_side_holds_a_dense_miss_at_f64() {
    the_bound_holds_a_dense_miss::<f64>();
}

#[test]
fn the_bound_of_a_column_in_band_of_a_side_holds_a_dense_miss_at_interval() {
    the_bound_holds_a_dense_miss::<Interval>();
}

/// **A row in band of a `v` side** is the same case on the transpose,
/// where the seam class reads it.
#[test]
fn a_row_in_band_of_a_v_side_certifies() {
    for (name, chart) in charts() {
        let inset = 2.0 * band().zero() / stretch(&chart);
        for v in [inset, 1.0 - inset] {
            let row = PcurveCache::certify(
                Pcurve::IsoLine {
                    line: geom_brep::ChartLine::row(v),
                    at0: 0.0,
                    rate: 1.0,
                },
                0.0,
                1.0,
                &Curve3::Nurbs(Arc::new(carrier(&chart, v, 0.0))),
                &Surface::Nurbs(Arc::new(chart.transposed())),
                band(),
            )
            .unwrap_or_else(|x| panic!("{name}, v = {v}: {x:?}"));
            assert!(row.certificate().envelope < ROUNDING, "{name}, v = {v}");
        }
    }
}

/// A plane patch, `width` metres along `u` by a tenth of a metre.
fn plane_patch(width: f64) -> NurbsSurface<f64> {
    let k = || KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
    let control = [0.0, width]
        .into_iter()
        .flat_map(|x| [0.0, 0.1].map(|z| Point3::new(x, 0.0, z)))
        .collect();
    NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
}

/// A bracket that holds the side, one end in band inside it and the
/// other a hair past it, is bounded over the whole of itself (at `u = 1`
/// the schedule's own enclosure is too wide for the longer ones); one whose
/// other end is in band past the side is refused.
#[test]
fn a_bracket_that_holds_a_side_is_bounded_over_all_of_itself() {
    let z = band().zero();
    let chart = plane_patch(2.0);
    let s = stretch(&chart);
    for (side, inward) in [(0.0, 1.0), (1.0, -1.0)] {
        for (past, inside, holds) in [
            (0.0, 1.2, inward > 0.0),
            (0.3, 1.2, inward > 0.0),
            (0.2, 0.4, true),
            (1.2, 0.3, false),
            (1.2, 0.0, false),
        ] {
            let ends = [side - inward * past * z / s, side + inward * inside * z / s];
            let u = Interval::from_bounds(ends[0].min(ends[1]), ends[0].max(ends[1]));
            let at = f64::max(inside - past, 0.0) / 2.0;
            let c = carrier(&chart, side + inward * at * z / s, 0.0);
            let what = format!("{side} ({past}, {inside})");
            let got = certify::<Interval>(&chart, &c, u);
            let Ok(row) = got else {
                assert!(!holds, "{what}: {:?}", got.err());
                continue;
            };
            assert!(holds, "{what} certified");
            let bound = row.certificate().envelope.hi();
            let miss = ends
                .map(|u| dense(&chart, &c, u))
                .into_iter()
                .fold(0.0, f64::max);
            assert!(miss <= bound + ROUNDING, "{what}: {miss:e} past {bound:e}");
        }
    }
}

/// A chart whose speed along `u` at `u = 0` is a hundredth of its
/// sup, so a value the sup meters in band past that side leaves the
/// chart's surface by less than the band's zero.
fn slow_at_its_side(nonseparable: bool) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
    let control = [0.0, 0.01, 1.0]
        .into_iter()
        .flat_map(|x| [0.0, 1.0].map(|z| Point3::new(x, 0.0, z)))
        .collect();
    let mut weights = vec![1.0; 6];
    if nonseparable {
        weights[5] = 0.9;
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// **A column past the side in band is refused by the side's own read**
/// where the carrier, on the side, does not show it: the collapse would
/// bound the end span's extension there.
fn past_a_slow_side_refuses<T: Decide + Bounds + CertifiedEnclosure>() {
    let chart = slow_at_its_side(false);
    let s = stretch(&chart);
    let past = -2.0 * band().zero() / s;
    let side = carrier(&chart, 0.0, 0.0);
    assert!(dense(&chart, &side, past) < 0.1 * band().zero(), "in reach");
    let refused = certify::<T>(&chart, &side, T::from_f64(past)).unwrap_err();
    let PcurveCertifyError::Escalated { cause, .. } = &refused else {
        panic!("in band past the side: {refused:?}")
    };
    assert!(
        [
            geom_brep::IsoImageRead::Boundary,
            geom_brep::IsoImageRead::Domain
        ]
        .into_iter()
        .any(|read| cause.predicate == Some(read.erased())),
        "{refused:?}"
    );
    // As far inside it is a column of the chart.
    certify::<T>(&chart, &side, T::from_f64(-past)).unwrap();
}

#[test]
fn past_a_slow_side_in_band_the_side_refuses_at_f64() {
    past_a_slow_side_refuses::<f64>();
}

#[test]
fn past_a_slow_side_in_band_the_side_refuses_at_interval() {
    past_a_slow_side_refuses::<Interval>();
}

/// **In band inside a side, a chart whose weights vary both ways refuses
/// by its weights**, as it does clear of the side: the band only picks the
/// lane, and it is the lane it picks that has no way through.
#[test]
fn in_band_of_a_side_weights_that_do_not_separate_are_what_refuses() {
    let chart = slow_at_its_side(true);
    let s = stretch(&chart);
    let side = NurbsCurve3::new(
        chart.knot_values_v().clone(),
        vec![chart.eval(0.0, 0.0), chart.eval(0.0, 1.0)],
        vec![1.0; 2],
    )
    .unwrap();
    for metres in [2.0 * band().escalate(), 2.0 * band().zero()] {
        let refused = certify::<f64>(&chart, &side, metres / s).unwrap_err();
        assert!(
            matches!(refused, PcurveCertifyError::IsoUnsupported { what }
                if what.contains("weight net varies in both directions")),
            "{metres:e} m inside: {}",
            refused.render(geom_brep::recourse::Reading::Build)
        );
    }
}
