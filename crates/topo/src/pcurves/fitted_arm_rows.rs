//! **A fit is a pcurve arm of its own** (`Pcurve::Fitted`, held as its
//! door admitted it): the rows that tell a fit from a stated net
//! (`Pcurve::General`) at each reader whose verdict differs by arm.
//!
//! The fixture is `general_lane_rows`' lamina: its diagonal chord `u = v`
//! on the bilinear identity chart takes the general lane, whose door
//! admits a fit.
//!
//! Mutants (`PCERT_RADIAL_PAIR_MUTANT`): `fit-gap-as-defect` (a joint gap
//! within a fit's allowance reported as the body's defect) reds
//! [`a_joint_gap_at_a_fit_is_the_lanes_frontier`]; `every-fit-gap-is-fit-gap`
//! (every gap at a fit reported as the lane's frontier) reds
//! [`a_gap_past_every_admitted_fit_is_the_bodys_defect`]. Each fit reader's mutant
//! (`crate::fit_mutants`, `spline_trim`'s `SPLINE_TRIM_MUTANT`) reds its
//! row here: `arrived-fit-dropped`
//! [`a_fit_arriving_at_a_joint_is_charged_its_allowance`],
//! `seam-face-arm-dropped` [`a_seam_side_a_fit_places_carries_its_allowance`],
//! `spline-trim-chain-fit-dropped`
//! [`a_trim_a_fits_loop_bounds_is_charged_its_allowance`]. The door's own mutants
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

/// The same net read as a fit and as a stated net, decided at a joint
/// whose predecessor exits at `entry + offset`: the two verdicts. The entry
/// is the chart's corner `(1, 1)`, so an offset runs inward: a step off the
/// chart is measured nowhere.
fn joint_gap_reads(
    at: Band,
    offset: impl Fn(Point2<f64>, Band) -> Point2<f64>,
) -> (
    Result<(), super::decision::PinMiss>,
    Result<(), super::decision::PinMiss>,
) {
    let (body, diagonal, row) = diagonal::<f64>();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let chart = super::DescribedChart::of(&surface);
    let periods = super::ChartPeriods::of(&surface, band());
    let fit = row.pcurve().clone();
    let stated = Pcurve::General(Arc::clone(fit.net().unwrap()));
    let (t0, _) = row.params();
    let prev = offset(fit.eval(t0), at);
    let gap = |image: &Pcurve<f64>| {
        super::decision::decide_plain_joint(
            chart,
            image,
            t0,
            prev,
            Point3::new(0.0, 0.0, 0.0),
            periods,
            at,
        )
        .map(|_| ())
    };
    (gap(&fit), gap(&stated))
}

/// **A gap within a fit's allowance is the lane's frontier, at a stated
/// net the body's defect** (DL5.2). The joint is decided at a band whose
/// sliver is narrower than the fit's allowance (the band's zero, which
/// the row's check decided its envelope within): a predecessor exiting a
/// quarter of the zero past the escalate threshold is a definite gap from
/// the stated net, and less the allowance it is within the zero, so
/// another fit the check admits could meet it. At the witness band the
/// same gap less the allowance is in the sliver, and refuses typed as
/// undecided. Built with `PCERT_RADIAL_PAIR_MUTANT=fit-gap-as-defect`,
/// the fit's read is the body's defect.
#[test]
fn a_joint_gap_at_a_fit_is_the_lanes_frontier() {
    let narrow = Band::new(band().zero(), 1.5 * band().zero()).unwrap();
    let (fit, stated) = joint_gap_reads(narrow, |entry, b| {
        Point2::new(entry.x - b.escalate() - 0.25 * b.zero(), entry.y)
    });
    assert!(
        matches!(fit, Err(super::decision::PinMiss::FitGap)),
        "a gap within a fit's allowance is the drawn fit's: {fit:?}"
    );
    assert!(
        matches!(stated, Err(super::decision::PinMiss::Discontinuity)),
        "the same gap at a stated net is the body's: {stated:?}"
    );
    let (fit, stated) = joint_gap_reads(band(), |entry, b| {
        Point2::new(entry.x - b.escalate() - 0.5 * b.zero(), entry.y)
    });
    assert!(
        matches!(fit, Err(super::decision::PinMiss::Escalated(..))),
        "a gap whose allowance leaves it in the sliver is undecided: {fit:?}"
    );
    assert!(
        matches!(stated, Err(super::decision::PinMiss::Discontinuity)),
        "and at a stated net the body's: {stated:?}"
    );
}

/// **A gap past every admitted fit stays the body's defect** (review R2,
/// claim 6): a predecessor exiting at `(0.3, 0)`, a gap of about 1.2 on
/// the identity chart, is past the fit's allowance and the band, so no
/// fit its certificate admits meets it. Built with
/// `PCERT_RADIAL_PAIR_MUTANT=every-fit-gap-is-fit-gap`, the fit's read is
/// the lane's frontier.
#[test]
fn a_gap_past_every_admitted_fit_is_the_bodys_defect() {
    let (fit, stated) = joint_gap_reads(band(), |_, _| Point2::new(0.3, 0.0));
    assert!(
        matches!(fit, Err(super::decision::PinMiss::Discontinuity)),
        "a gap past every admitted fit is the body's: {fit:?}"
    );
    assert!(
        matches!(stated, Err(super::decision::PinMiss::Discontinuity)),
        "and at a stated net: {stated:?}"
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
        geom_core::scalar_map::MapScalar::projected(&fit).is_none(),
        "a fit does not cross as itself"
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
        geom_core::scalar_map::MapScalar::projected(&stated).is_some(),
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
    let crossed = MapScalar::projected(&row);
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

/// **The arm decides a fit's refusal, not the label it comes back
/// under** (review R2, claim 2): a stored fit comes back from the mint as
/// `ChartImage::Stated`, and refused at a band its envelope exceeds, it is
/// the lane's gap as it is labelled `Image`: one fit, one refusal.
#[test]
fn a_stored_fits_refusal_is_the_lanes_gap_under_either_label() {
    let (mut body, diagonal, row) = diagonal::<f64>();
    let (carrier, t0, t1) = super::half_edge_carrier(&body, diagonal).unwrap();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    body.attach_pcurve(diagonal, row.clone());
    let stored = super::derived_pcurve_of(&body, diagonal, band()).unwrap();
    assert!(
        matches!(
            &stored,
            ChartImage::Stated {
                pcurve: Pcurve::Fitted(_),
                ..
            }
        ),
        "a stored fit comes back stated, as a fit: {stored:?}"
    );
    let tight = Band::new(3.0e-15, 3.2e-15).unwrap();
    let walk = |image: ChartImage<f64>| super::decision::Walked {
        key: diagonal,
        carrier: carrier.clone(),
        image,
        element: None,
    };
    let door = |w: &super::decision::Walked<f64>| super::mint::fitted_door(w, &surface, tight);
    let first = |image| match super::decision::certify_walked(
        vec![walk(image)],
        &surface,
        tight,
        Some(&door),
    ) {
        Ok(_) => panic!("a band the fit's envelope exceeds refuses it"),
        Err(refused) => refused[0].1.clone(),
    };
    let as_stated = first(stored);
    let as_image = first(ChartImage::Image {
        pcurve: row.pcurve().clone(),
        t0,
        t1,
    });
    assert_eq!(
        format!("{as_stated:?}"),
        format!("{as_image:?}"),
        "one fit, one refusal"
    );
    assert!(
        matches!(
            as_stated,
            PcurveCertifyError::Escalated {
                check: geom_brep::PcurveCheck::GeneralLane,
                ..
            }
        ),
        "undecided at the lane: {as_stated:?}"
    );
}

/// **A description stating a fit crosses as no image** (review R2's
/// probe, which panicked): a stored row's fit, handed to the public
/// `EdgeDescriptionSpec::chart_image` and crossed by the record map, is a
/// chart description with no image, which the target derives as it does
/// for any spec that states none. Nothing maps the fit (DL5.3); at its
/// own scalar the description door refuses it typed
/// ([`a_described_fit_is_refused_at_the_description_door`]).
#[test]
fn a_described_fit_crosses_as_no_image() {
    use geom_core::scalar_map::MapScalar;
    let (body, _, row) = diagonal::<f64>();
    let key = body.described_surfaces().next().unwrap().0;
    let spec = geom_brep::EdgeDescriptionSpec::chart_image(key, row.pcurve().clone());
    let crossed = MapScalar::projected(&spec);
    assert!(
        matches!(
            crossed,
            geom_brep::EdgeDescriptionSpec::Chart { image: None, .. }
        ),
        "a described fit crosses as no image: {crossed:?}"
    );
}

/// **A fit arriving at a joint is charged its allowance** (DL5.2): a
/// stated net entering half the sliver past the escalate threshold from a
/// fit's exit is a definite gap from a stated predecessor, and within the
/// allowance of the fit that arrives, so the lane's frontier. Built with
/// `PCERT_RADIAL_PAIR_MUTANT=arrived-fit-dropped`, the arriving fit is read
/// as stated and the gap is the body's defect.
#[test]
fn a_fit_arriving_at_a_joint_is_charged_its_allowance() {
    let (body, diagonal, row) = diagonal::<f64>();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let chart = super::DescribedChart::of(&surface);
    let periods = super::ChartPeriods::of(&surface, band());
    let fit = row.pcurve().clone();
    let (t0, _) = row.params();
    let narrow = Band::new(band().zero(), 1.5 * band().zero()).unwrap();
    let d = narrow.escalate() + 0.25 * narrow.zero();
    let entering = Pcurve::General(Arc::new(
        fit.net().unwrap().map_points(|p| Point2::new(p.x - d, p.y)),
    ));
    let read = |arrived| {
        super::decision::decide_plain_joint_from(
            chart,
            &entering,
            t0,
            arrived,
            Point3::new(0.0, 0.0, 0.0),
            periods,
            narrow,
        )
        .map(|_| ())
    };
    let from_fit = read(super::decision::Arrived::of(&fit, t0));
    assert!(
        matches!(from_fit, Err(super::decision::PinMiss::FitGap)),
        "a gap within the arriving fit's allowance is the lane's: {from_fit:?}"
    );
    let from_point = read(super::decision::Arrived::point(fit.eval(t0)));
    assert!(
        matches!(from_point, Err(super::decision::PinMiss::Discontinuity)),
        "the same gap from a stated point is the body's: {from_point:?}"
    );
}

/// **A seam side a fit places carries its allowance** (DL5.2): the
/// seam's spline side read at the lamina diagonal's point, which its fit
/// places, carries the fit's allowance into the dihedral
/// (`geom_brep::FitAllowance`). Built with
/// `PCERT_RADIAL_PAIR_MUTANT=seam-face-arm-dropped`, it carries none.
#[test]
fn a_seam_side_a_fit_places_carries_its_allowance() {
    let (body, diagonal, _) = diagonal::<f64>();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let edge = body
        .get_edge(body.get_half_edge(diagonal).unwrap().edge)
        .unwrap();
    let Some(crate::CurveGeom::Certified(curve)) = body.get_curve_geom(edge.curve) else {
        panic!("the diagonal holds a certified curve");
    };
    let side = super::seam_face(&body, diagonal, &surface, Some(curve), band())
        .expect("the diagonal's point is placed");
    assert!(
        matches!(
            side.face(),
            geom_brep::SeamFace::Spline {
                allowance: Some(_),
                ..
            }
        ),
        "a fit's point carries its allowance"
    );
}

/// **A trim a fit's loop bounds is charged its allowance** (DL5.2): the
/// lamina minted, the trim of the face its diagonal fit bounds is read
/// from the loop's chain, which carries the fit's allowance into every
/// reading of the trim (`spline_trim::Chain`). Built with
/// `SPLINE_TRIM_MUTANT=spline-trim-chain-fit-dropped`, it carries none.
#[test]
fn a_trim_a_fits_loop_bounds_is_charged_its_allowance() {
    let (mut body, [_, diagonal]) = lamina::<f64>(0.0);
    crate::mint_pcurves(&mut body, Tol::witness()).expect("the lamina mints");
    assert!(
        matches!(
            body.pcurve(diagonal).map(|r| r.pcurve()),
            Some(Pcurve::Fitted(_))
        ),
        "the diagonal stores its fit"
    );
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let chart = surface.spline_chart().expect("a spline chart");
    let cells = crate::spline_trim::bezier_cells(chart).expect("the chart's cells");
    let trim =
        crate::spline_trim::Trim::of(&body, face, chart, &cells, super::PIECE_VISITS, band())
            .expect("the trim is read");
    assert!(
        trim.allowance_for_tests().is_some(),
        "the trim is charged the fit's allowance"
    );
}

/// **A split of a fit in a body checks each child over its own span**
/// (DL5.2): the minted lamina's diagonal, split at its middle, stores on
/// each half of each child a fit over that child's span of the carrier.
/// The fast twin of sweep's slow `split_edge_fitted_rows`. Built with
/// `PCERT_RADIAL_PAIR_MUTANT=split-child-unchecked`, a child's row is read
/// over the fit's whole domain.
#[test]
fn a_split_of_a_fit_in_a_body_holds_each_childs_own_span() {
    let (mut body, [_, diagonal]) = lamina::<f64>(0.0);
    crate::mint_pcurves(&mut body, Tol::witness()).expect("the lamina mints");
    let edge = body.get_half_edge(diagonal).unwrap().edge;
    let (t0, t1) = body.pcurve(diagonal).expect("the diagonal's row").params();
    let t = 0.5 * (t0 + t1);
    let created = body
        .split_edge(edge, t, Tol::witness())
        .expect("the diagonal splits");
    let mut spans = Vec::new();
    for ek in [edge, created.new_edge] {
        let e = body.get_edge(ek).unwrap();
        for h in [e.he_plus, e.he_minus] {
            let row = body.pcurve(h).expect("each child's half stores a row");
            assert!(
                matches!(row.pcurve(), Pcurve::Fitted(_)),
                "{h:?}: a fit's child is a fit: {:?}",
                row.pcurve()
            );
            spans.push(row.params());
        }
    }
    for span in &spans {
        assert!(
            *span == (t0, t) || *span == (t, t1),
            "each row is over its child's own span, (t0, t) or (t, t1): {spans:?}"
        );
    }
}

/// **A fit crossed is fitted again at the target**
/// (`geom_brep::RowImage::earned`, DL5.3): the diagonal's row at
/// `Interval`, projected to its value scalar (the copy-out's crossing),
/// crosses as no image, and the target's lane fits its own, which is a
/// fit. Built with `PCERT_RADIAL_PAIR_MUTANT=earned-refuses-a-fit`, the
/// target refuses.
#[test]
fn a_fit_crossed_is_fitted_again_at_the_target() {
    use geom_core::interval::Interval;
    use geom_core::scalar_map::MapScalar;
    let (body, diagonal, row) = diagonal::<Interval>();
    let (carrier, ..) = super::half_edge_carrier(&body, diagonal).unwrap();
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.proven_face(face).expect_described().clone();
    let crossed = MapScalar::projected(&row);
    assert!(crossed.pcurve().is_none(), "a fit crosses as no image");
    let earned = crossed
        .earned(
            &carrier,
            &surface,
            band(),
            Some(geom_brep::FittedLane::<Interval>::certified()),
        )
        .unwrap_or_else(|e| panic!("the target's lane fits its own: {e:?}"));
    assert!(
        matches!(earned.pcurve(), Pcurve::Fitted(_)),
        "the target's row is its own fit: {:?}",
        earned.pcurve()
    );
}

/// **A description stating a fit is refused at the description door**
/// (DL5.3: a fit is the lane's proposal, which no description states):
/// the lamina's diagonal described in its chart by its own fit is
/// `CertifyError::FitStated`. Built with
/// `PCERT_RADIAL_PAIR_MUTANT=described-fit-admitted`, the door takes it as
/// a stated image.
#[test]
fn a_described_fit_is_refused_at_the_description_door() {
    let (mut body, diagonal, row) = diagonal::<f64>();
    let edge = body.get_half_edge(diagonal).unwrap().edge;
    let face = body.face_of_half_edge(diagonal).unwrap();
    let surface = body.get_face(face).unwrap().surface;
    let (carrier, t0, t1) = super::half_edge_carrier(&body, diagonal).unwrap();
    let spec = geom_brep::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::chart_image(surface, row.pcurve().clone()),
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    };
    let got = body.set_edge_curve(edge, spec, Tol::witness());
    assert!(
        matches!(
            got,
            Err(crate::EulerOpError::DescriptionUncertified {
                error: geom_brep::CertifyError::FitStated,
                ..
            })
        ),
        "a described fit is refused typed: {got:?}"
    );
}
