// Re-read probes (r2) for PR 9245 at 54c961ad88e. Drop in as crates/topo/src/pcurves/r2_probes.rs
// with '#[cfg(test)] #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] mod r2_probes;' in pcurves.rs.
// At 54c961ad88e: five pass (the first read's findings 2, 3, 6 are fixed; 8 and 9 measure), and
// probe_a_closable_gap_at_a_fit_on_a_skewed_chart is red (re-read question 4).
//! Review probes (r2) for PR 9245: the first read's five, ported to the
//! re-read head 54c961ad88e, and one for the re-read's question 4.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{ChartImage, LiftedImage, Pcurve, PcurveCache};
use geom_core::spline::KnotVector;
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

/// First read, finding 2: the far gap (1.22 on the identity chart) must
/// not read `FitGap`.
#[test]
fn probe_fit_gap_far_past_every_admitted_fit() {
    let (body, diagonal, row) = diagonal::<f64>();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let chart = super::DescribedChart::of(&surface);
    let periods = super::ChartPeriods::of(&surface, band());
    let fit = row.pcurve().clone();
    let (t0, _) = row.params();
    let r = super::decision::decide_plain_joint(
        chart,
        &fit,
        t0,
        Point2::new(0.3, 0.0),
        Point3::new(0.0, 0.0, 0.0),
        periods,
        band(),
    );
    eprintln!("PROBE far gap: {r:?}");
    assert!(matches!(r, Err(super::decision::PinMiss::Discontinuity)), "{r:?}");
}

/// First read, finding 3: a stored fit's refusal is decided by its arm,
/// under either label.
#[test]
fn probe_a_stored_fits_refusal_keeps_its_term_by_the_label() {
    let (mut body, diagonal, row) = diagonal::<f64>();
    let (carrier, t0, t1) = super::half_edge_carrier(&body, diagonal).unwrap();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    body.attach_pcurve(diagonal, row.clone());
    let stored = super::derived_pcurve_of(&body, diagonal, band()).unwrap();
    let tight = Band::new(3.0e-15, 3.2e-15).unwrap();
    let walk = |image: ChartImage<f64>| super::decision::Walked {
        key: diagonal,
        carrier: carrier.clone(),
        image,
        element: None,
    };
    let door = |w: &super::decision::Walked<f64>| super::mint::fitted_door(w, &surface, tight);
    let first = |r: Result<_, Vec<(_, geom_brep::PcurveCertifyError)>>| match r {
        Ok(_) => "certified".to_owned(),
        Err(v) => format!("{:?}", v[0].1),
    };
    let s = first(super::decision::certify_walked(
        vec![walk(stored)],
        &surface,
        tight,
        Some(&door),
    ));
    let i = first(super::decision::certify_walked(
        vec![walk(ChartImage::Image {
            pcurve: row.pcurve().clone(),
            t0,
            t1,
        })],
        &surface,
        tight,
        Some(&door),
    ));
    eprintln!("PROBE label: Stated -> {s}\nPROBE label: Image -> {i}");
    assert_eq!(s, i, "the arm decides, not the label");
}

/// First read, finding 6: a described fit crossed reads no panic.
#[test]
fn probe_a_described_fit_crossed_panics() {
    use geom_core::scalar_map::MapScalar;
    let (body, _, row) = diagonal::<geom_core::Interval>();
    let key = body.described_surfaces().next().unwrap().0;
    let spec: geom_brep::EdgeDescriptionSpec<geom_core::Interval> =
        geom_brep::EdgeDescriptionSpec::chart_image(key, row.pcurve().clone());
    let crossed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        format!("{:?}", MapScalar::projected(&spec))
    }));
    eprintln!("PROBE described fit crossed: {crossed:?}");
    assert!(crossed.is_ok());
}

/// First read, NOTE 8: a fit's net in the stated arm still certifies and
/// maps (the guarantee is the census's, by the fix pass's own text).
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
    )
    .expect("certifies");
    eprintln!(
        "PROBE launder: General={} translates={}",
        matches!(stored.pcurve(), Pcurve::General(_)),
        stored.pcurve().translate(0.5, 0.0).is_some()
    );
}

/// First read, NOTE 9: the beside sum's rounding against the charge
/// `LiftedImage::sum_rounding` now gives it.
#[test]
fn probe_beside_sum_rounding_at_f64() {
    let (_, _, row) = diagonal::<f64>();
    let fit = row.pcurve().clone();
    let (t0, t1) = row.params();
    let mut worst_ratio = 0.0_f64;
    for k in 1..=40 {
        let by = Vec2::new(
            std::f64::consts::TAU * f64::from(k),
            -std::f64::consts::TAU * f64::from(k) * 0.5,
        );
        let lifted = LiftedImage::Beside {
            stored: fit.clone(),
            by,
        };
        for i in 0..=200 {
            let t = t0 + (t1 - t0) * f64::from(i) / 200.0;
            let p = fit.eval(t);
            let q = lifted.eval(t);
            let mut err = 0.0_f64;
            for (a, b, s) in [(p.x, by.x, q.x), (p.y, by.y, q.y)] {
                let (big, small) = if a.abs() > b.abs() { (a, b) } else { (b, a) };
                err += ((s - big) - small).abs();
            }
            let charge = lifted.sum_rounding(q);
            if charge > 0.0 {
                worst_ratio = worst_ratio.max(err / charge);
            }
        }
    }
    eprintln!("PROBE beside: worst rounding / charge = {worst_ratio}");
    assert!(worst_ratio <= 1.0);
}

/// Re-read, question 4: on a skewed chart `S(u, v) = (u + s·v, v, 0)` a
/// chart offset `(−s·d, d)` is a model step of `d`. A predecessor exiting
/// `d = 0.9·zero` from a fit's entry is within one fit's allowance in
/// metres, so another admitted fit could meet it; the gap metered through
/// the chart's sup stretch is `≈ s·d`.
#[test]
fn probe_a_closable_gap_at_a_fit_on_a_skewed_chart() {
    let s = 100.0;
    let lin = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let map = |u: f64, v: f64| Point3::new(u + s * v, v, 0.0);
    let surface = Surface::Nurbs(Arc::new(
        NurbsSurface::new(
            lin(),
            lin(),
            vec![map(0.0, 0.0), map(0.0, 1.0), map(1.0, 0.0), map(1.0, 1.0)],
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let (a, b) = (Point2::new(0.2, 0.3), Point2::new(0.7, 0.6));
    let net = NurbsCurve2::new(lin(), vec![a, b], vec![1.0, 1.0]).unwrap();
    let carrier = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(lin(), vec![map(a.x, a.y), map(b.x, b.y)], vec![1.0, 1.0]).unwrap(),
    ));
    let row = PcurveCache::admit_fit(
        net,
        0.0,
        1.0,
        &carrier,
        &surface,
        band(),
        geom_brep::FittedLane::<f64>::certified(),
    )
    .expect("the net is admitted on the patch it lies on");
    let fit = row.pcurve().clone();
    assert!(matches!(fit, Pcurve::Fitted(_)));
    let stated = Pcurve::General(Arc::clone(fit.net().unwrap()));
    let chart = super::DescribedChart::of(&surface);
    let periods = super::ChartPeriods::of(&surface, band());
    let entry = fit.eval(0.0);
    let d = 0.9 * band().zero();
    let prev = Point2::new(entry.x - s * d, entry.y + d);
    let model = {
        let (p, q) = (map(entry.x, entry.y), map(prev.x, prev.y));
        ((p.x - q.x).powi(2) + (p.y - q.y).powi(2)).sqrt()
    };
    let read = |image: &Pcurve<f64>| {
        super::decision::decide_plain_joint(
            chart,
            image,
            0.0,
            prev,
            carrier.eval(0.0),
            periods,
            band(),
        )
        .map(|_| ())
    };
    let (f, g) = (read(&fit), read(&stated));
    eprintln!(
        "PROBE skew: model gap {model:e} (zero {:e}, escalate {:e}), envelope {:e}; fit: {f:?}; stated: {g:?}",
        band().zero(),
        band().escalate(),
        row.certificate().envelope
    );
    assert!(
        !matches!(f, Err(super::decision::PinMiss::Discontinuity)),
        "a model gap of {model:e}, within one fit's allowance, read as the body's defect"
    );
}
