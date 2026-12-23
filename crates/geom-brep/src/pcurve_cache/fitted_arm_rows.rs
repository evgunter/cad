//! **A fit is held as its door admitted it** (`Pcurve::Fitted`): the
//! door's own rows, beside the mutants that read a fit wrongly at it.
//!
//! The fixture: the cubic net `interior_max_cubic`'s numbers, the carrier
//! that net lifted to `z = 0`, admitted as a fit on the flat bilinear patch
//! `S(u, v) = (u, v, 0)` over `[0, 2] × [0, 1]`, which it lies on.
//!
//! Mutants (`PCERT_RADIAL_PAIR_MUTANT`, each red here):
//! - `fit-held-as-stated`: [`the_door_holds_its_fit_as_a_fit`];
//! - `split-child-unchecked`: [`a_split_child_of_a_fit_is_its_own_spans`].
//! - `beside-placed-as-stated`: [`a_fit_moved_a_period_is_read_beside_its_stored_row`];
//! - `earned-refuses-a-fit`: topo `pcurves::fitted_arm_rows`'
//!   `a_fit_crossed_is_fitted_again_at_the_target` (its lamina's lane
//!   admits at `Interval`, this fixture's does not).

use std::sync::Arc;

use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3};

use super::*;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn knots() -> KnotVector {
    KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap()
}

fn net() -> NurbsCurve2<f64> {
    let pts = [(0.0, 0.0), (0.2, 0.0), (1.2, 0.5), (1.6, 1.0), (1.8, 1.0)];
    NurbsCurve2::new(
        knots(),
        pts.map(|(x, y)| Point2::new(x, y)).to_vec(),
        vec![1.0; 5],
    )
    .unwrap()
}

fn flat() -> Surface<f64> {
    Surface::Nurbs(Arc::new(
        geom::NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 2.0, 2.0], 1).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(2.0, 0.0, 0.0),
                Point3::new(2.0, 1.0, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ))
}

fn carrier() -> Curve3<f64> {
    let lifted = net()
        .control()
        .iter()
        .map(|p| Point3::new(p.x, p.y, 0.0))
        .collect();
    Curve3::Nurbs(Arc::new(
        geom::NurbsCurve3::new(knots(), lifted, vec![1.0; 5]).unwrap(),
    ))
}

fn fit() -> PcurveCache<f64> {
    PcurveCache::admit_fit(
        net(),
        0.0,
        1.0,
        &carrier(),
        &flat(),
        band(),
        crate::FittedLane::<f64>::certified(),
    )
    .expect("the net is admitted on the patch it lies on")
}

#[test]
fn the_door_holds_its_fit_as_a_fit() {
    let row = fit();
    assert!(
        matches!(row.pcurve(), Pcurve::Fitted(_)),
        "the fitted lane's door holds a fit, not a stated net: {:?}",
        row.pcurve()
    );
}

/// **A split child of a fit is the fit as admitted, over the child's own
/// span**: the stated door hands the held fit back as held, its checks run
/// over the span asked, and its row is that span's.
#[test]
fn a_split_child_of_a_fit_is_its_own_spans() {
    let row = fit();
    let child = PcurveCache::certify_stated_image(
        row.pcurve(),
        (0.0, 0.5),
        &carrier(),
        &flat(),
        band(),
        Some(crate::FittedLane::<f64>::certified()),
    )
    .expect("a child of the fit over its own half certifies");
    assert!(
        matches!(child.pcurve(), Pcurve::Fitted(_)),
        "the child holds the fit as admitted: {:?}",
        child.pcurve()
    );
    assert_eq!(
        child.params(),
        (0.0, 0.5),
        "the child's row is its own span's"
    );
}

/// **A stretched line's stated net is restated and its fit is not
/// carried** (`PcurveCache::stretched`, the one statement of what a row on
/// a stretched carrier may carry): nothing maps a fit, so the holder drops
/// it and the door fits it again; a stated net is data, restated as a
/// description's image is.
#[test]
fn a_stretch_restates_a_stated_net_and_drops_a_fit() {
    let row = fit();
    assert_eq!(
        row.pcurve().stretched(2.0).err(),
        Some(Unstretched::Fit),
        "a fit's image is not restated"
    );
    assert!(
        matches!(row.stretched(2.0), Ok(RowStretch::NotCarried)),
        "a fitted row is not carried"
    );
    let stated = PcurveCache::certify_stated_image(
        &Pcurve::General(Arc::new(net())),
        (0.0, 1.0),
        &carrier(),
        &flat(),
        band(),
        Some(crate::FittedLane::<f64>::certified()),
    )
    .expect("the stated net certifies");
    let Ok(RowStretch::Carried(moved)) = stated.stretched(2.0) else {
        panic!("a stated net's row is carried, restated");
    };
    assert!(
        matches!(moved.pcurve(), Pcurve::General(_)),
        "{:?}",
        moved.pcurve()
    );
    assert_eq!(moved.params(), (0.0, 2.0), "its span is the stretched one");
}

/// **A fit moved a period is read beside its stored row** (DL5.3): on
/// another sheet the fit stays the stored row, its point the stored one's
/// plus the period, and a stated net of the same numbers is moved as data.
/// Built with `PCERT_RADIAL_PAIR_MUTANT=beside-placed-as-stated`, the fit
/// is placed as a stated net (review R1 and R2's mutant (a)).
#[test]
fn a_fit_moved_a_period_is_read_beside_its_stored_row() {
    let row = fit();
    let period = crate::Period::new(2.0);
    let lifted = LiftedImage::shifted(row.pcurve(), Some((1, period)), None);
    let LiftedImage::Beside { stored, by } = &lifted else {
        panic!("a fit moved a period is read beside: {lifted:?}");
    };
    assert!(
        matches!(stored, Pcurve::Fitted(_)),
        "the stored row: {stored:?}"
    );
    assert_eq!((by.x, by.y), (2.0, 0.0), "one period of u");
    let (t0, t1) = row.params();
    for t in [t0, 0.5 * (t0 + t1), t1] {
        let (p, q) = (row.pcurve().eval(t), lifted.eval(t));
        assert_eq!((q.x, q.y), (p.x + 2.0, p.y), "read beside at {t}");
    }
    let stated = Pcurve::General(Arc::new(net()));
    assert!(
        matches!(
            LiftedImage::shifted(&stated, Some((1, period)), None),
            LiftedImage::Placed(Pcurve::General(_))
        ),
        "a stated net is moved as data"
    );
    assert!(
        matches!(
            LiftedImage::shifted(row.pcurve(), Some((0, period)), None),
            LiftedImage::Placed(Pcurve::Fitted(_))
        ),
        "a fit on the sheet it is stored on is placed as stored"
    );
}
