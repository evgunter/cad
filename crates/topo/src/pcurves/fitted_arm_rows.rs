//! **A fit is a pcurve arm of its own** (`Pcurve::Fitted`, held as its
//! door admitted it): the rows that tell a fit from a stated net
//! (`Pcurve::General`) at each reader whose verdict differs by arm.
//!
//! The fixture is `general_lane_rows`' lamina: its diagonal chord `u = v`
//! on the bilinear identity chart takes the general lane, whose door
//! admits a fit.
//!
//! Mutant (`PCERT_RADIAL_PAIR_MUTANT`): `fit-gap-as-defect` (a joint gap
//! at a fit reported as the body's defect) reds
//! [`a_joint_gap_at_a_fit_is_the_lanes_frontier`]. The door's own mutants
//! (`fit-held-as-stated`, `split-child-unchecked`) are geom-brep's, red at
//! `geom_brep`'s `pcurve_cache::fitted_arm_rows`.

use std::sync::Arc;

use geom_brep::{ChartImage, Pcurve, PcurveCache, PcurveCertifyError};
use geom_core::{Band, Point2, Point3, Tol};

use super::general_lane_rows::lamina;
use crate::props::AtRestPolicy;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The lamina's diagonal row, as the mint derives it.
fn diagonal<T: AtRestPolicy>() -> (
    crate::body::Body<T>,
    crate::entity::HalfEdgeKey,
    PcurveCache<T>,
) {
    let (body, [_, diagonal]) = lamina::<T>(0.0);
    let Ok(ChartImage::Certified(row)) = super::derived_pcurve_of(&body, diagonal, band()) else {
        panic!("the diagonal derives admitted, at {}", T::NAME);
    };
    (body, diagonal, row)
}

fn the_lane_admits_a_fit_as_fitted<T: AtRestPolicy>() {
    let (_, _, row) = diagonal::<T>();
    assert!(
        matches!(row.pcurve(), Pcurve::Fitted(_)),
        "the general lane's door admits its fit as a fit, not a stated net, at {}: {:?}",
        T::NAME,
        row.pcurve()
    );
}

#[test]
fn the_lane_admits_a_fit_as_fitted_at_f64() {
    the_lane_admits_a_fit_as_fitted::<f64>();
}

#[test]
fn the_lane_admits_a_fit_as_fitted_at_interval() {
    the_lane_admits_a_fit_as_fitted::<geom_core::Interval>();
}

/// **A split child of a fit is the fit as admitted, checked over the
/// child's own span** (`site`'s split hands `certify_stated_image` the
/// held fit and the child's span): the child's row is over its own span,
/// and a span the fit does not cover refuses.
#[test]
fn a_split_child_of_a_fit_is_checked_over_its_own_span() {
    let (body, diagonal, row) = diagonal::<f64>();
    let (carrier, t0, t1) = super::half_edge_carrier(&body, diagonal).unwrap();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let mid = t0 + 0.5 * (t1 - t0);
    let child = PcurveCache::certify_stated_image(
        row.pcurve(),
        (t0, mid),
        &carrier,
        &surface,
        band(),
        f64::fitted_lane(),
    )
    .expect("a child of the fit over its own half certifies");
    assert!(
        matches!(child.pcurve(), Pcurve::Fitted(_)),
        "the child holds the fit as admitted: {:?}",
        child.pcurve()
    );
    assert_eq!(
        child.params(),
        (t0, mid),
        "the child's row is over the child's span"
    );
    let past = PcurveCache::certify_stated_image(
        row.pcurve(),
        (mid, t1 + (t1 - t0)),
        &carrier,
        &surface,
        band(),
        f64::fitted_lane(),
    );
    assert!(
        past.is_err(),
        "a span past the fit's own is refused by the child's check: {past:?}"
    );
}

/// **A joint gap at a fit is the lane's frontier, at a stated net the
/// body's defect** (DL5.2): the same net, a definite gap from the
/// predecessor's exit, read as a fit and as a stated net.
#[test]
fn a_joint_gap_at_a_fit_is_the_lanes_frontier() {
    let (body, diagonal, row) = diagonal::<f64>();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let chart = super::DescribedChart::of(&surface);
    let periods = super::ChartPeriods::of(&surface, band());
    let fit = row.pcurve().clone();
    let stated = Pcurve::General(Arc::clone(fit.net().unwrap()));
    let (t0, _) = row.params();
    let gap = |image: &Pcurve<f64>| {
        super::decision::decide_plain_joint(
            chart,
            image,
            t0,
            Point2::new(0.3, 0.0),
            Point3::new(0.0, 0.0, 0.0),
            periods,
            band(),
        )
    };
    assert!(
        matches!(gap(&fit), Err(super::decision::PinMiss::FitGap)),
        "a gap at a fit is the drawn fit's: {:?}",
        gap(&fit)
    );
    assert!(
        matches!(gap(&stated), Err(super::decision::PinMiss::Discontinuity)),
        "a gap at a stated net is the body's: {:?}",
        gap(&stated)
    );
}

/// **Nothing maps a fit** (DL5.3): every chart map refuses it, and a
/// stated net of the same numbers takes each.
#[test]
fn nothing_maps_a_fit_and_a_stated_net_takes_every_map() {
    let (_, _, row) = diagonal::<f64>();
    let fit = row.pcurve().clone();
    let stated = Pcurve::General(Arc::clone(fit.net().unwrap()));
    let period = geom_brep::Period::new(1.0);
    assert!(fit.translate(0.5, 0.0).is_none(), "a fit is not translated");
    assert!(
        fit.shift_branch(1, period).is_none(),
        "a fit is not shifted a period"
    );
    assert!(fit.mirror_v().is_none(), "a fit is not mirrored");
    assert!(
        fit.map_scalar::<geom_core::Interval>(geom_core::lift::Embed)
            .is_none(),
        "a fit is not crossed to another scalar"
    );
    assert!(
        stated.translate(0.5, 0.0).is_some(),
        "a stated net is translated"
    );
    assert!(
        stated.shift_branch(1, period).is_some(),
        "a stated net is shifted"
    );
    assert!(stated.mirror_v().is_some(), "a stated net is mirrored");
    assert!(
        stated
            .map_scalar::<geom_core::Interval>(geom_core::lift::Embed)
            .is_some(),
        "a stated net crosses"
    );
}

/// **A fit's refusal at its door is the lane's gap; a stated net's is its
/// own term** (`geom_brep::minted_refusal`): one refusal relabelled by the
/// arm of the image it refused.
#[test]
fn a_fits_refusal_is_the_lanes_gap_and_a_stated_nets_its_own() {
    let (body, diagonal, row) = diagonal::<f64>();
    let (carrier, _, _) = super::half_edge_carrier(&body, diagonal).unwrap();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let fit = row.pcurve().clone();
    let stated = Pcurve::General(Arc::clone(fit.net().unwrap()));
    let refused = || PcurveCertifyError::ResidualExceeded {
        check: geom_brep::PcurveCheck::Envelope,
        sample: 0,
    };
    let as_fit = geom_brep::minted_refusal(refused(), &fit, &carrier, &surface);
    let as_stated = geom_brep::minted_refusal(refused(), &stated, &carrier, &surface);
    assert!(
        matches!(as_stated, PcurveCertifyError::ResidualExceeded { .. }),
        "a stated net's refusal is its own term: {as_stated:?}"
    );
    assert!(
        !matches!(as_fit, PcurveCertifyError::ResidualExceeded { .. }),
        "a fit's refusal is relabelled as the lane's gap: {as_fit:?}"
    );
}

/// **A fit crosses copy-out as no image** (`RowImage`): the target fits its
/// own; a stated net crosses as itself.
#[test]
fn a_fit_crosses_as_no_image_and_a_stated_net_as_itself() {
    use geom_core::scalar_map::MapScalar;
    let (_, _, row) = diagonal::<geom_core::Interval>();
    let crossed = MapScalar::crossed_to(&row, &geom_core::lift::ValueChannel);
    assert!(
        crossed.pcurve().is_none(),
        "a fit crosses as no image: {:?}",
        crossed.pcurve()
    );
}

/// **A fit's speed is read off its held net** (`Pcurve::speed_bound`), as
/// a stated net's is: the bound is a fact about the stored value, and the
/// mesher that reads it charges the row's envelope at its corner.
#[test]
fn a_fits_speed_is_read_as_a_stated_nets() {
    let (_, _, row) = diagonal::<f64>();
    let fit = row.pcurve().clone();
    let stated = Pcurve::General(Arc::clone(fit.net().unwrap()));
    let (t0, t1) = row.params();
    let (a, b) = (fit.speed_bound(t0, t1), stated.speed_bound(t0, t1));
    assert!(a.is_ok(), "a fit's speed bound is read: {a:?}");
    assert_eq!(a, b, "the fit's bound is the stated net's");
}
