//! Review probes (r2) for PR 9245, at its frozen head 356f46240.
//!
//! Three of these are red at that head, each a finding of the review:
//! - `probe_fit_gap_far_past_every_admitted_fit`: a joint gap of 1.22 on
//!   the identity chart, against a fit whose envelope is 3.5e-15 and a
//!   band of 1e-9, reads `PinMiss::FitGap` ("not yet"), not the body's
//!   defect.
//! - `probe_a_stored_fits_refusal_keeps_its_term_by_the_label`: a stored
//!   fit, which `derived_pcurve_of` hands back as `ChartImage::Stated`,
//!   keeps its own term (`FittedLimb`) when its re-check refuses, where
//!   the same fit labelled `Image` is the lane's gap (`NoGeneralLane`).
//! - `probe_a_described_fit_crossed_panics`: a public
//!   `EdgeDescriptionSpec::chart_image` holding a stored fit, crossed to
//!   `Interval`, panics in `MapScalar for Pcurve` (`unreachable!`).
//!
//! Two are green and measure:
//! - `probe_a_fit_laundered_as_stated_certifies_and_maps`: a fit's net put
//!   in the stated arm certifies through the stated door and takes
//!   `translate` and `map_scalar`.
//! - `probe_beside_sum_rounding_at_f64`: the uncharged rounding of a
//!   `LiftedImage::Beside` sum at f64, against the fit's envelope.

use std::sync::Arc;

use geom_brep::{ChartImage, LiftedImage, Pcurve, PcurveCache};
use geom_core::{Band, Point2, Point3, Tol, Vec2};

use super::general_lane_rows::lamina;
use crate::props::AtRestPolicy;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn diagonal<T: AtRestPolicy>() -> (
    crate::body::Body<T>,
    crate::entity::HalfEdgeKey,
    PcurveCache<T>,
) {
    let (body, [_, diagonal]) = lamina::<T>(0.0);
    let Ok(ChartImage::Certified(row)) = super::derived_pcurve_of(&body, diagonal, band()) else {
        panic!("the diagonal derives admitted");
    };
    (body, diagonal, row)
}

/// Claim 6: the FitGap row's gap against the fit's certified envelope
/// and the band.
#[test]
fn probe_fit_gap_far_past_every_admitted_fit() {
    let (body, diagonal, row) = diagonal::<f64>();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let chart = super::DescribedChart::of(&surface);
    let periods = super::ChartPeriods::of(&surface, band());
    let fit = row.pcurve().clone();
    let (t0, _) = row.params();
    let entry = fit.eval(t0);
    let prev = Point2::new(0.3, 0.0);
    let env = row.certificate().envelope;
    let b = band();
    eprintln!(
        "PROBE fitgap: entry={entry:?} prev={prev:?} gap={:e} envelope={env:e} band.zero={:e} band.escalate={:e}",
        ((entry.x - prev.x).powi(2) + (entry.y - prev.y).powi(2)).sqrt(),
        b.zero(),
        b.escalate()
    );
    let r = super::decision::decide_plain_joint(
        chart,
        &fit,
        t0,
        prev,
        Point3::new(0.0, 0.0, 0.0),
        periods,
        b,
    );
    eprintln!("PROBE fitgap verdict: {r:?}");
    assert!(
        !matches!(r, Err(super::decision::PinMiss::FitGap)),
        "a gap of 0.3 on an identity chart against a fit whose envelope is {env:e} \
         (band zero {:e}) is no admitted fit's: it is the body's defect, read as FitGap",
        b.zero()
    );
}

/// Claims 1–3: a fit's net put into the stated arm certifies through the
/// stated door and then takes every map.
#[test]
fn probe_a_fit_laundered_as_stated_certifies_and_maps() {
    let (body, diagonal, row) = diagonal::<f64>();
    let (carrier, t0, t1) = super::half_edge_carrier(&body, diagonal).unwrap();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let laundered = Pcurve::General(Arc::clone(row.pcurve().net().unwrap()));
    let stored = PcurveCache::certify_stated_image(
        &laundered,
        (t0, t1),
        &carrier,
        &surface,
        band(),
        f64::fitted_lane(),
    );
    eprintln!("PROBE launder: {:?}", stored.as_ref().map(|r| r.pcurve().clone()));
    let stored = stored.expect("certifies");
    assert!(matches!(stored.pcurve(), Pcurve::General(_)));
    assert!(stored.pcurve().translate(0.5, 0.0).is_some());
    assert!(
        stored.pcurve().map_scalar::<geom_core::Interval>(geom_core::lift::Embed).is_some()
    );
}

/// Claim 4: a fit read beside a deck element several periods away, at
/// f64: the rounding of the translation sum (eval and chart_box) that no
/// reader charges.
#[test]
fn probe_beside_sum_rounding_at_f64() {
    let (_, _, row) = diagonal::<f64>();
    let fit = row.pcurve().clone();
    let (t0, t1) = row.params();
    let period = std::f64::consts::TAU;
    let mut worst_eval = 0.0_f64;
    let mut worst_box_excl = 0.0_f64;
    for k in 1..=40 {
        let by = Vec2::new(period * f64::from(k), -period * f64::from(k) * 0.5);
        let lifted = LiftedImage::Beside { stored: fit.clone(), by };
        for i in 0..=200 {
            let t = t0 + (t1 - t0) * f64::from(i) / 200.0;
            let p = fit.eval(t);
            let q = lifted.eval(t);
            // The sum's rounding: exact error of p.x + by.x.
            for (a, b, s) in [(p.x, by.x, q.x), (p.y, by.y, q.y)] {
                let (big, small) = if a.abs() > b.abs() { (a, b) } else { (b, a) };
                let err = (s - big) - small;
                worst_eval = worst_eval.max(err.abs());
            }
        }
        for (a, b) in [(0.13, 0.71), (0.29, 0.53), (0.31, 0.97)] {
            let (s0, s1) = (t0 + (t1 - t0) * a, t0 + (t1 - t0) * b);
            let w = fit.chart_box(s0, s1);
            let lw = lifted.chart_box(s0, s1);
            // Exact low edges w.u_min + by.x: the lifted box excludes the
            // exact translated point when its rounded min is above it.
            for (lo, d, got) in [(w.u_min, by.x, lw.u_min), (w.v_min, by.y, lw.v_min)] {
                let (big, small) = if lo.abs() > d.abs() { (lo, d) } else { (d, lo) };
                let err = (got - big) - small; // got − exact
                if err > 0.0 {
                    worst_box_excl = worst_box_excl.max(err);
                }
            }
            for (hi, d, got) in [(w.u_max, by.x, lw.u_max), (w.v_max, by.y, lw.v_max)] {
                let (big, small) = if hi.abs() > d.abs() { (hi, d) } else { (d, hi) };
                let err = (got - big) - small;
                if err < 0.0 {
                    worst_box_excl = worst_box_excl.max(-err);
                }
            }
        }
    }
    eprintln!(
        "PROBE beside f64: worst eval sum rounding {worst_eval:e}; worst box edge inside the exact \
         translated box {worst_box_excl:e}; envelope {:e}; band.zero {:e}",
        row.certificate().envelope,
        band().zero()
    );
}


/// Claim 2: a stored fit comes back `ChartImage::Stated`, and
/// `certify_walked` relabels a refusal by the label, not the arm: the
/// same fit, refused at a band its envelope exceeds, keeps its own term
/// as `Stated` and is the lane's gap as `Image`.
#[test]
fn probe_a_stored_fits_refusal_keeps_its_term_by_the_label() {
    let (mut body, diagonal, row) = diagonal::<f64>();
    let (carrier, t0, t1) = super::half_edge_carrier(&body, diagonal).unwrap();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    body.attach_pcurve(diagonal, row.clone());
    let stored = super::derived_pcurve_of(&body, diagonal, band()).unwrap();
    eprintln!(
        "PROBE stored label: {} arm Fitted={}",
        match &stored {
            ChartImage::Stated { .. } => "Stated",
            ChartImage::Image { .. } => "Image",
            ChartImage::Certified(_) => "Certified",
        },
        matches!(stored.pcurve(), Pcurve::Fitted(_))
    );
    let tight = Band::new(3.0e-15, 3.2e-15).unwrap();
    let walk = |image: ChartImage<f64>| super::decision::Walked {
        key: diagonal,
        carrier: carrier.clone(),
        image,
        element: None,
    };
    let door = |w: &super::decision::Walked<f64>| super::mint::fitted_door(w, &surface, tight);
    let as_stated = super::decision::certify_walked(vec![walk(stored)], &surface, tight, Some(&door));
    let as_image = super::decision::certify_walked(
        vec![walk(ChartImage::Image {
            pcurve: row.pcurve().clone(),
            t0,
            t1,
        })],
        &surface,
        tight,
        Some(&door),
    );
    let first = |r: Result<_, Vec<(_, geom_brep::PcurveCertifyError)>>| match r {
        Ok(_) => "certified".to_owned(),
        Err(v) => format!("{:?}", v[0].1),
    };
    let (s, i) = (first(as_stated), first(as_image));
    eprintln!("PROBE stored fit refusal as Stated: {s}\nPROBE same fit as Image: {i}");
    assert_eq!(s, i, "one fit, one refusal: the label decides the relabel, not the arm");
}

/// `MapScalar for Pcurve`'s `unreachable!`: a description stating a fit
/// (a stored row's image, which `chart_image` invites as "a restriction
/// of an already-certified image") crossed to another scalar panics
/// where the door would refuse it typed (`CertifyError::FitStated`).
#[test]
fn probe_a_described_fit_crossed_panics() {
    use geom_core::scalar_map::MapScalar;
    let (body, diagonal, row) = diagonal::<f64>();
    let key = body.described_surfaces().next().unwrap().0;
    let spec: geom_brep::EdgeDescriptionSpec<f64> = geom_brep::EdgeDescriptionSpec::chart_image(key, row.pcurve().clone());
    let crossed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _: geom_brep::EdgeDescriptionSpec<geom_core::Interval> = MapScalar::crossed_to(&spec, &geom_core::lift::Embed);
    }));
    eprintln!("PROBE described fit crossed: panicked = {}", crossed.is_err());
    assert!(crossed.is_ok(), "a public value crossed panics instead of refusing typed");
}
