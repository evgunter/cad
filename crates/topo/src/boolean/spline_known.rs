//! **What the boolean hands a spline pair's reading as known**: the rows
//! and corners two spline faces share, read off their edges.
//!
//! - **A shared row** is an edge of `F` whose image on its wall
//!   ([`crate::pcurves::pcurve_of`]) is an iso row on a side of its chart
//!   ([`geom_brep::is_side_row`]), whose carrier the side pick also shows
//!   along a side of `G`'s chart, whole or in part: `G`'s image of it,
//!   stated on the same carrier parameter
//!   ([`crate::pcurves::side_image_of`]). That is the pick. Each image is
//!   then certified on its own wall ([`geom_brep::certify_side_row`]), so
//!   the two trace one curve, each on its own wall; a refusal is the
//!   boolean's finding ([`BooleanError::KnownRowUncertified`]), never a
//!   row left out. The reading admits only a row on a side of each chart
//!   ([`geom_brep::ssi::PairRow`]).
//! - **A shared corner** is a vertex of `F` at a corner of its wall's
//!   rectangle (a joint of its loop's lift whose chart point is exactly
//!   two domain ends: where a row held at one meets a column held at
//!   another, [`crate::pcurves::Lift::joint_point`]) and one of `G` at a
//!   corner of its own, their gap not
//!   decided past the band (`spline_pair_shared_corner`). The reading of a corner holds whether or not the
//!   corner is a point of the section, so the pairing only chooses which
//!   corners are read.
//!
//! A row or corner not handed in is the boundary pass's to read, where
//! the section running along a side or through a corner refuses.

use geom::Surface;
use geom_brep::KnownPair;
use geom_core::k_stats::{Magnitude, decide_magnitude};
use geom_core::{Band, Decide, Margin};

use crate::BooleanError;
use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey};
use crate::live::BoundaryMember;
use crate::props::AtRestPolicy;

/// **The rows and corners `F` of `a` and `G` of `b` share** (module
/// docs), in the order `[F, G]`. Empty unless both faces lie on spline
/// walls.
///
/// # Errors
///
/// [`BooleanError::KnownRowUncertified`] where a picked row's image does
/// not certify on its wall.
pub(crate) fn shared<T: Decide + AtRestPolicy>(
    (a, f, sf): (&Body<T>, FaceKey, &Surface<T>),
    (b, g, sg): (&Body<T>, FaceKey, &Surface<T>),
    band: Band,
) -> Result<KnownPair<T>, BooleanError> {
    let mut known = KnownPair::default();
    let (Some(na), Some(nb)) = (sf.spline_chart(), sg.spline_chart()) else {
        return Ok(known);
    };
    let rows_f = images(a, f, band);

    for (ha, ia) in &rows_f {
        let Ok((carrier, t0, t1)) = crate::pcurves::half_edge_carrier(a, *ha) else {
            continue;
        };
        if !geom_brep::is_side_row(sf, ia.pcurve()) {
            continue;
        }
        let uncertified = |error| BooleanError::KnownRowUncertified {
            face: f,
            half_edge: *ha,
            error,
        };
        let over = (&carrier, (t0, t1));
        let Some(ib) =
            crate::pcurves::side_image_of(&carrier, (t0, t1), sg, band).map_err(uncertified)?
        else {
            continue;
        };
        geom_brep::certify_side_row(sf, ia, over, band).map_err(uncertified)?;
        known.rows.push(geom_brep::KnownRow {
            images: [ia.pcurve().clone(), ib],
            span: (t0, t1),
        });
    }
    let (corners_f, corners_g) = (corners(a, f, na), corners(b, g, nb));
    for &(cf, pf) in &corners_f {
        for &(cg, pg) in &corners_g {
            // One point, as two vertices of one body meet (`vertices_meet`,
            // whose decision this is): their gap decided Zero. A gap in
            // the band is read too, since a corner's reading holds
            // whether or not the corner lies on the section.
            let apart = matches!(
                decide_magnitude("spline_pair_shared_corner", Margin::norm3(pf - pg), band),
                Ok(Magnitude::Positive)
            );
            if !apart {
                let pair = geom_brep::ssi::PairCorner([cf, cg]);
                if !known.corners.contains(&pair) {
                    known.corners.push(pair);
                }
            }
        }
    }
    Ok(known)
}

/// Each half-edge of `face` whose image on its wall is an iso row, with
/// that image.
fn images<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Vec<(HalfEdgeKey, geom_brep::ChartImage<T>)> {
    let view = body.proven_face(face);
    view.boundary()
        .filter_map(|member| match member {
            BoundaryMember::Edge { he, .. } => Some(he),
            BoundaryMember::Isolated { .. } => None,
        })
        .filter_map(|he| {
            let image = crate::pcurves::derived_pcurve_of(body, he, band).ok()?;
            matches!(
                image.pcurve(),
                geom_brep::Pcurve::IsoLine { .. } | geom_brep::Pcurve::IsoArc { .. }
            )
            .then_some((he, image))
        })
        .collect()
}

/// The corners of `net`'s rectangle a joint of `face`'s boundary stands
/// at exactly, each with the wall's point there: each end of each iso
/// image of each loop, as the loop's lift reads it
/// ([`crate::pcurves::Lift::joint_point`], [`crate::pcurves::Lift::exit_point`]).
/// Where a row meets a column that point is the meet of their held
/// values, so a corner is found wherever both lines are held at domain
/// ends, however the images' maps read their own ends; an end between
/// two images on one line is the image's value there, a corner only
/// where it is one exactly.
///
/// **A loop with no lift to read hands in no corner**
/// ([`crate::pcurves::Lift::read`] refuses: a member stores no image, or
/// no element on the joint into it). A finished body has none: tier 3
/// refuses a curved face that stores no rows (`PcurveMintError::Unminted`),
/// and the boolean takes finished bodies. Such a loop is a face a caller
/// reads mid-operation or off an unfinished body, and its corners are
/// left out, not derived: a corner handed in only widens what the pair's
/// reading may read, so leaving one out can refuse a section through it
/// (the boundary pass's `ssi_pair_boundary`, as
/// `sweep`'s `a_sheath_grafted_on_its_blade` shows with every corner left
/// out) and can accept nothing. The rows above are read from derived
/// images and do not need the lift.
fn corners<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    net: &geom::NurbsSurface<T>,
) -> Vec<(geom_brep::ssi::ChartCorner, geom_core::Point3<T>)> {
    use geom_brep::ssi::ChartCorner;
    use geom_core::period::domain_end as end;
    let (du, dv) = (net.knot_values_u().domain(), net.knot_values_v().domain());
    let mut out: Vec<(ChartCorner, geom_core::Point3<T>)> = Vec::new();
    for (r#loop, _) in body.proven_face(face).cycles() {
        // No lift to read: no corner from this loop (the doc above).
        let Ok(lift) = crate::pcurves::Lift::read(body, r#loop) else {
            continue;
        };
        for (i, row) in lift.rows().iter().enumerate() {
            if row.coordinate_line().is_none() {
                continue;
            }
            for p in [lift.joint_point(i), lift.exit_point(i)] {
                let (Some(u), Some(v)) = (end(p.x, du), end(p.y, dv)) else {
                    continue;
                };
                let corner = ChartCorner { u, v };
                if out.iter().all(|(c, _)| *c != corner) {
                    out.push((corner, net.eval(p.x, p.y)));
                }
            }
        }
    }
    out
}

/// Review rows (PR 9170): the known row's certificate refusing, on the
/// bent ring of `tests/a_circle_no_row_holds_ends_alike_in_every_form.rs`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod known_row_review_rows {
    use std::sync::Arc;

    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol};

    use crate::test_support::{CylFrame, CylKey, cyl_wall_sheet_keyed};
    use crate::{Body, BooleanError, FaceKey};

    const TURN: f64 = 1.2;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The fixture's ring: the unit cylinder over `TURN` in two rational
    /// sub-arcs, its `v = 0` row's second middle control point pushed off.
    fn ring(push: f64) -> NurbsSurface<f64> {
        let m = 2;
        let h = TURN / 2.0;
        let mut ku = vec![0.0; 3];
        ku.extend([0.5; 2]);
        ku.extend([1.0; 3]);
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for j in 0..=2 * m {
            let theta = f64::from(j) * h / 2.0;
            let (reach, w) = if j % 2 == 1 {
                (1.0 / (h / 2.0).cos(), (h / 2.0).cos())
            } else {
                (1.0, 1.0)
            };
            for (z, bend) in [(0.0, push), (1.0, 0.0)] {
                let r = reach * if j == 3 { 1.0 + bend } else { 1.0 };
                control.push(Point3::new(r * theta.cos(), r * theta.sin(), z));
                weights.push(w);
            }
        }
        NurbsSurface::new(
            KnotVector::clamped(ku, 2).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            weights,
        )
        .unwrap()
    }

    /// The cylinder sheet with its wall swapped for [`ring`]`(push)`: an
    /// unminted body, its rims described as before.
    fn sheet(push: f64) -> (Body<f64>, FaceKey, Surface<f64>) {
        sheet_at::<f64>(push)
    }

    /// [`sheet`] at `T`.
    fn sheet_at<T: geom_core::Decide + crate::AtRestPolicy>(
        push: f64,
    ) -> (Body<T>, FaceKey, Surface<T>) {
        let mut body = Body::<T>::new();
        let (wall, cyl) = cyl_wall_sheet_keyed(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            (0.0, TURN),
            (0.0, 1.0),
            Tol::witness(),
        );
        let net = Surface::Nurbs(Arc::new(ring(push).map_scalar(T::from_f64)));
        let body = body.with_surface_moved_for_tests(cyl, net.clone()).unwrap();
        (body, wall, net)
    }

    fn in_band_push() -> f64 {
        let b = band();
        0.5 * (b.zero() + b.escalate()) * (1.0 + (TURN / 4.0).cos())
    }

    /// The control: two true rings share their rows.
    #[test]
    fn two_true_rings_share_their_rims() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(0.0);
        let known = super::shared((&a, f, &sf), (&b, g, &sg), band()).expect("shared rows");
        assert!(known.rows.len() >= 2, "{} rows", known.rows.len());
    }

    /// `G`'s wall bent in band under a rim of `F`: the side pick shows the
    /// row on `G`, its certificate refuses, and the boolean refuses.
    #[test]
    fn a_row_picked_on_g_whose_certificate_refuses_is_the_booleans_finding() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(in_band_push());
        let got = super::shared((&a, f, &sf), (&b, g, &sg), band());
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { face, .. }) if face == f),
            "{:?}",
            got.map(|k| k.rows.len())
        );
    }

    /// `F`'s own wall bent in band under its rim: the PR's text says a
    /// picked row whose image does not certify is "never a row left out".
    #[test]
    fn a_row_picked_on_f_whose_certificate_refuses_is_the_booleans_finding() {
        let (a, f, sf) = sheet(in_band_push());
        let (b, g, sg) = sheet(0.0);
        let got = super::shared((&a, f, &sf), (&b, g, &sg), band());
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { .. })),
            "F's bent rim is left out with no finding: {:?}",
            got.map(|k| k.rows.len())
        );
    }

    /// The refusal's standing where the certificate read in band.
    #[test]
    fn an_in_band_known_row_refusal_is_not_a_limit_no_tolerance_moves() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(in_band_push());
        let Err(e) = super::shared((&a, f, &sf), (&b, g, &sg), band()) else {
            panic!("refuses")
        };
        println!("standing: {:?}\ndisplay: {e}", e.refusal());
        assert_ne!(
            e.refusal(),
            Ok(geom_brep::ladder::Refusal::Limit),
            "an in-band reading classed as a limit: {e}"
        );
    }

    /// A dual on the same pair: DL5.3 says a dual holds no certificate
    /// and makes no finding of its own. This row records what the head
    /// does: the dual runs the picked row's certificate itself.
    #[test]
    fn a_dual_reaches_the_known_rows_certificate() {
        use geom_core::Dual64;
        let (a, f, sf) = sheet_at::<Dual64>(0.0);
        let (b, g, sg) = sheet_at::<Dual64>(in_band_push());
        let got = super::shared((&a, f, &sf), (&b, g, &sg), band());
        println!("dual: {:?}", got.as_ref().map(|k| k.rows.len()));
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { .. })),
            "the dual answers as its base: {:?}",
            got.map(|k| k.rows.len())
        );
        // Site 1 at a dual: the bent rim's own derive.
        let (a, f, _) = sheet_at::<Dual64>(in_band_push());
        let refusing = a
            .half_edges()
            .map(|(k, _)| k)
            .filter(|&h| a.face_of_half_edge(h) == Some(f))
            .filter(|&h| crate::pcurves::pcurve_of(&a, h, band()).is_err())
            .count();
        println!("dual site 1 refusing half-edges: {refusing}");
        assert_eq!(refusing, 1);
    }
}
