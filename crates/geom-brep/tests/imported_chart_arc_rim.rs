//! **The IMPORTED-chart arc-rim lane, at the certifier's own door**
//! (#327; PR #391 review MINOR-1: the five imported-chart pcurve fixes
//! rode a single wild fixture and had no unit test in the crates they
//! change).
//!
//! M8-3's arc-rim class was written for charts the kernel BUILDS: the
//! unit square `[0,1]²`, sub-arc knots at exact `k/m`, and the rim's
//! increasing carrier parameter running with increasing chart `u`. A
//! chart the kernel IMPORTS satisfies none of those by default. This
//! suite states the three generalizations as executable facts, on a
//! chart shaped exactly like dm1's cylinder wall — `u ∈ [0, 3√3]`,
//! interior knots at `√3` and `2√3` each rounded on its own, so they
//! miss exact thirds of the domain by ~2·10⁻¹⁴.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::Curve3;
use geom::{NurbsSurface, Surface};
use geom_brep::{Pcurve, PcurveCache, pick_arc_rim};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};

const R: f64 = 0.005;
const H: f64 = 0.01;

/// dm1's wall shape: a full-period rational-quadratic cylinder as ONE
/// patch, degree 2 × 1, `u ∈ [0, 3√3]` with the file's own rounded
/// interior knots, `v ∈ [0, 1]`.
fn imported_wall() -> Surface<f64> {
    scaled_wall(1.0)
}

/// [`imported_wall`] with every weight multiplied by `c`: the same
/// surface, its arc column `c, c/2, c, …`.
fn scaled_wall(c: f64) -> Surface<f64> {
    weighted_wall(|k| if k % 2 == 0 { c } else { 0.5 * c })
}

/// [`imported_wall`]'s net with the weight `w(k)` on control row `k`.
fn weighted_wall(w: impl Fn(usize) -> f64) -> Surface<f64> {
    let tau = core::f64::consts::TAU;
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for k in 0..7 {
        let on = k % 2 == 0;
        let theta = tau * (k as f64) / 6.0;
        let rr = if on { R } else { 2.0 * R };
        for v in [0.0, H] {
            control.push(Point3::new(rr * theta.cos(), rr * theta.sin(), v));
            weights.push(w(k));
        }
    }
    // The file's printed knots, each rounded independently — NOT exact
    // thirds of the domain. This is the input the bitwise knot check
    // used to refuse.
    let ku = KnotVector::clamped(
        vec![
            0.0,
            0.0,
            0.0,
            1.7320508075689,
            1.7320508075689,
            3.4641016151377,
            3.4641016151377,
            5.1961524227066,
            5.1961524227066,
            5.1961524227066,
        ],
        2,
    )
    .unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, control, weights).unwrap(),
    ))
}

fn rim(axis_z: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, axis_z),
        geom_core::Size::fixture(R),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

fn breaks() -> KnotVector {
    KnotVector::clamped(vec![0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0], 1).unwrap()
}

/// The FORWARD rim on an imported chart: `p0 = (u₀, v)` and the whole
/// displacement `pd = (u₁ − u₀, 0)`. Under the pre-#327 code every one
/// of `side_of`, the expected sub-arc knots and `slack_affine` was
/// written against a literal `0`/`1`, so this certification asked
/// about an interior column and refused.
#[test]
fn a_forward_arc_rim_certifies_on_a_non_unit_chart() {
    let tau = core::f64::consts::TAU;
    let cache = PcurveCache::certify(
        Pcurve::IsoArc {
            line: geom_brep::ChartLine::row(0.0),
            g0: 0.0,
            gd: 5.1961524227066,
            t0: 0.0,
            angle: tau,
            breaks: breaks(),
            ends: Box::default(),
        },
        0.0,
        tau,
        &rim(1.0),
        &imported_wall(),
        band(),
    )
    .expect("a full-period rim on its own imported wall must certify");
    // The metered knot slack is real but tiny: the file's knots miss
    // exact thirds by ~2e-14 and the chart's u-stretch is ~6e-3 m per
    // unit, so it contributes ~1e-16 m — paid, not assumed away.
    assert!(
        cache.certificate().envelope < 1e-9,
        "envelope {:e}",
        cache.certificate().envelope
    );
}

/// The REVERSED rim: the same wall, a carrier that winds the other way,
/// `p0 = (u₁, v)` and `pd = (u₀ − u₁, 0)`. A cylinder's two rims
/// routinely wind oppositely in a file, so exactly one of them is this
/// case. Before the u-direction pick the mint emitted the forward image
/// for it — which does not refuse, it traverses the wall BACKWARDS —
/// and the certifier compared its control list in the wrong order.
#[test]
fn a_reversed_arc_rim_certifies_on_a_non_unit_chart() {
    let tau = core::f64::consts::TAU;
    let cache = PcurveCache::certify(
        Pcurve::IsoArc {
            line: geom_brep::ChartLine::row(0.0),
            g0: 5.1961524227066,
            gd: -5.1961524227066,
            t0: 0.0,
            angle: tau,
            breaks: breaks(),
            ends: Box::default(),
        },
        0.0,
        tau,
        &rim(-1.0),
        &imported_wall(),
        band(),
    )
    .expect("a reversed full-period rim must certify too");
    assert!(cache.certificate().envelope < 1e-9);
}

/// And the generalization did not become a licence: a rim placed at
/// `u = 1` of the same chart (exactly the value the old code treated as
/// a boundary) still refuses typed. Its fixed channel `v = 0` IS a
/// boundary; what is wrong is the LOCUS — the image `u ∈ [1, 6.196]`
/// is not the rim's — and the schedule residual (check 3, millimetres
/// at `t = 0`) refuses it before any boundary question is asked.
#[test]
fn an_interior_column_still_refuses() {
    let tau = core::f64::consts::TAU;
    let outcome = PcurveCache::certify(
        Pcurve::IsoArc {
            line: geom_brep::ChartLine::row(0.0),
            g0: 1.0,
            gd: 5.1961524227066,
            t0: 0.0,
            angle: tau,
            breaks: breaks(),
            ends: Box::default(),
        },
        0.0,
        tau,
        &rim(1.0),
        &imported_wall(),
        band(),
    );
    assert!(
        matches!(
            outcome,
            Err(geom_brep::PcurveCertifyError::ResidualExceeded { sample: 0, .. })
        ),
        "u = 1 of a [0, 3√3] chart is the wrong locus for this rim, refused at the schedule: \
         {outcome:?}"
    );
}

/// The SEAM class on the same imported chart (M8-4): the boundary
/// column an `Intersection` seam's chart image lands on is a knot-domain
/// end, so a `u = 0` image over the chart's own boundary row certifies —
/// and the `u = 1` restatement of it, which a `[0, 1]` literal would
/// have called a boundary, is a DIFFERENT locus from the carrier and
/// refuses at the schedule residual, before the boundary question.
#[test]
fn a_seam_column_certifies_on_a_non_unit_chart() {
    let wall = imported_wall();
    let Surface::Nurbs(ref payload) = wall else {
        panic!("the imported wall is a described NURBS chart")
    };
    let column = geom_brep::boundary_iso_u(payload.as_ref(), false)
        .expect("the chart's own start column re-wraps as a curve");
    let carrier = Curve3::Nurbs(std::sync::Arc::new(column));
    let seam = |u: f64| {
        PcurveCache::certify(
            Pcurve::IsoLine {
                line: geom_brep::ChartLine::column(u),
                at0: 0.0,
                rate: 1.0,
            },
            0.0,
            1.0,
            &carrier,
            &wall,
            band(),
        )
    };
    let cache = seam(0.0).expect("the chart's own boundary column certifies as a seam");
    assert!(
        cache.certificate().envelope < 1e-9,
        "envelope {:e}",
        cache.certificate().envelope
    );
    // `u = 1` is a different locus from the carrier (the `u = 0` row),
    // so it refuses TYPED at the residual, which measures the distance
    // between the two loci before the boundary question is reached.
    let refusal = seam(1.0).expect_err("u = 1 is not the carrier's column");
    assert!(
        matches!(
            refusal,
            geom_brep::PcurveCertifyError::ResidualExceeded { sample: 0, .. }
        ),
        "the refusal is the schedule residual at the first sample: {refusal:?}"
    );
}

/// **The arc pattern is a ratio, not an end weight of `1`.** The same
/// wall with every weight scaled by `2` is the same surface, its column
/// `2, 1, 2, …`, and
/// certifies with the unit wall's envelope to the bit; scaled by `3`
/// (`3, 1.5, 3, …`, whose ratio is still exactly `1/2`) it certifies
/// too. A column with one even row's weight an ulp off the end weight
/// is not one scale of the pattern and refuses typed at it: the ulp
/// keeps its locus within the schedule, so the pattern is the deciding
/// check.
#[test]
fn a_scaled_arc_column_certifies_and_a_broken_pattern_refuses() {
    let tau = core::f64::consts::TAU;
    let certify = |wall: &Surface<f64>| {
        PcurveCache::certify(
            Pcurve::IsoArc {
                line: geom_brep::ChartLine::row(0.0),
                g0: 0.0,
                gd: 5.1961524227066,
                t0: 0.0,
                angle: tau,
                breaks: breaks(),
                ends: Box::default(),
            },
            0.0,
            tau,
            &rim(1.0),
            wall,
            band(),
        )
    };
    let unit = certify(&imported_wall()).expect("the unit wall certifies");
    let twice = certify(&scaled_wall(2.0)).expect("a wall scaled by 2 is the same arc");
    assert_eq!(
        twice.certificate().envelope.to_bits(),
        unit.certificate().envelope.to_bits(),
        "scaled by 2: envelope {:e}, the unit wall's {:e}",
        twice.certificate().envelope,
        unit.certificate().envelope
    );
    let thrice = certify(&scaled_wall(3.0)).expect("a wall scaled by 3 is the same arc");
    assert!(
        thrice.certificate().envelope < 1e-9,
        "scaled by 3: envelope {:e}",
        thrice.certificate().envelope
    );
    let broken = weighted_wall(|k| match k {
        2 => 1.0f64.next_up(),
        k if k % 2 == 0 => 1.0,
        _ => 0.5,
    });
    match certify(&broken) {
        Err(geom_brep::PcurveCertifyError::IsoUnsupported { what }) => {
            assert!(what.contains("interior ratio"), "{what}");
        }
        other => panic!("an end weight off the pattern must refuse typed: {other:?}"),
    }
}

/// One sub-arc of dm1's split wall: a quarter turn, `u ∈ [0, K]` on the
/// file's knot, its column stated at end weights `1` and `2` with
/// interior weight `1` — the quarter arc `1, √2/2, 1` read through a
/// Möbius change of its parameter.
fn skewed_quarter_wall() -> Surface<f64> {
    let k = 0.27027027027027;
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for (x, y, w) in [(R, 0.0, 1.0), (R, R, 1.0), (0.0, R, 2.0)] {
        for v in [0.0, H] {
            control.push(Point3::new(x, y, v));
            weights.push(w);
        }
    }
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, k, k, k], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, control, weights).unwrap(),
    ))
}

/// **A row at unequal end weights holds its arc rim.** The pick shows
/// the quarter rim on the row in either winding, its image carrying the
/// row's end weights in its own order, and the image certifies. The
/// same image read as the standard form (no end weights) is a
/// different parameterization of the row, and refuses.
#[test]
fn a_row_at_unequal_end_weights_holds_its_arc_rim() {
    let quarter = core::f64::consts::FRAC_PI_2;
    let wall = skewed_quarter_wall();
    let against = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        geom_core::Size::fixture(R),
        Vec3::new(0.0, 1.0, 0.0),
    );
    for (what, carrier, ends) in [
        ("with u", rim(1.0), vec![1.0_f64, 2.0]),
        ("against u", against, vec![2.0, 1.0]),
    ] {
        let image = pick_arc_rim(&carrier, (0.0, quarter), &wall, band())
            .unwrap_or_else(|e| panic!("{what}: the pick decides, got {e:?}"))
            .unwrap_or_else(|| panic!("{what}: the row holds the rim"));
        let Pcurve::IsoArc { ends: held, .. } = &image else {
            panic!("{what}: an arc-rim image, got {image:?}")
        };
        assert_eq!(
            &**held,
            ends.as_slice(),
            "{what}: the image carries the row's end weights"
        );
        let cache = PcurveCache::certify(image.clone(), 0.0, quarter, &carrier, &wall, band())
            .unwrap_or_else(|e| panic!("{what}: the rim certifies, got {e:?}"));
        assert!(
            cache.certificate().envelope < 1e-9,
            "{what}: envelope {:e}",
            cache.certificate().envelope
        );
        let Pcurve::IsoArc {
            line,
            g0,
            gd,
            t0,
            angle,
            breaks,
            ..
        } = image
        else {
            unreachable!()
        };
        let standard = Pcurve::IsoArc {
            line,
            g0,
            gd,
            t0,
            angle,
            breaks: breaks.clone(),
            ends: Box::default(),
        };
        let standard = PcurveCache::certify(standard, 0.0, quarter, &carrier, &wall, band());
        assert!(
            matches!(
                standard,
                Err(geom_brep::PcurveCertifyError::ResidualExceeded { .. }
                    | geom_brep::PcurveCertifyError::IsoUnsupported { .. })
            ),
            "{what}: the standard-form image is not this row's parameter: {standard:?}"
        );
        // An end weight an ulp off the row's: the schedule cannot see it,
        // and the map's identity with the row rests on it.
        let mut off = ends.clone();
        off[1] = f64::from_bits(off[1].to_bits() + 1);
        let nudged = Pcurve::IsoArc {
            line,
            g0,
            gd,
            t0,
            angle,
            breaks: breaks.clone(),
            ends: off.into(),
        };
        let nudged = PcurveCache::certify(nudged, 0.0, quarter, &carrier, &wall, band());
        assert!(
            matches!(
                nudged,
                Err(geom_brep::PcurveCertifyError::IsoUnsupported { .. })
            ),
            "{what}: end weights not the row's refuse at the structure: {nudged:?}"
        );
    }
    // Each sub-arc's weight is its own margin: a half row at end weights
    // `1, 2, 1` whose second sub-arc's weight is off by five bands of the
    // radius refuses there, where the first sub-arc's reads the circle.
    let half = |second: f64| {
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for (x, y, w) in [
            (R, 0.0, 1.0),
            (R, R, 1.0),
            (0.0, R, 2.0),
            (-R, R, second),
            (-R, 0.0, 1.0),
        ] {
            for v in [0.0, H] {
                control.push(Point3::new(x, y, v));
                weights.push(w);
            }
        }
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(ku, kv, control, weights).unwrap(),
        ))
    };
    let pi = core::f64::consts::PI;
    for (second, certifies) in [(1.0, true), (1.0 + 5.0 * band().zero() / R, false)] {
        let wall = half(second);
        let image = pick_arc_rim(&rim(1.0), (0.0, pi), &wall, band())
            .expect("the pick decides")
            .expect("the row holds the half rim at its probe");
        let got = PcurveCache::certify(image, 0.0, pi, &rim(1.0), &wall, band());
        assert_eq!(
            got.is_ok(),
            certifies,
            "the second sub-arc's weight {second}: {got:?}"
        );
    }
    // A rim covering part of the row: the measured step reads the row's
    // turn off its weights at unit end weight.
    let (t0, span) = (0.3, 0.9);
    let image = pick_arc_rim(&rim(1.0), (t0, span), &wall, band())
        .expect("the pick decides")
        .expect("the row holds the part of the rim");
    PcurveCache::certify(image, t0, t0 + span, &rim(1.0), &wall, band())
        .expect("the part of the rim certifies on the row's arc");
}
