//! **A loft wall's row read in band takes the lane a definite miss
//! takes** (D3: a lane choice records nothing, and in band takes the
//! lane definite takes).
//!
//! The fixture is the `f64` loft of a profile with one semicircular
//! edge, its carriers held as points at `f64` and at `Interval`
//! (`common::semicircle_wall`; at `Interval` it is not the loft built
//! there), which the loft cuts into two quarter walls: the first, its
//! arc wall, a rational-quadratic spline
//! chart whose seams are described as `IsoLine` images on the
//! neighbouring walls and whose rims are its `IsoArc` rows. The wall is
//! re-charted in place onto its surface moved by a distance inside the
//! band, its edges' descriptions left as they were:
//!
//! - a seam's pick (`pcurve_iso_wall_seam`) shows no column, and the
//!   seam takes its `General` image;
//! - a rim's pick (`pcurve_iso_arc_row_direction`) shows no row, and the
//!   rim takes its `General` image too; moved past the band, it ends off
//!   the chart, as the wall's incidence read.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::semicircle_wall::{
    arc_wall, band, derived, in_band, recharted, semicircle_prism, wall_half_edges,
};
use geom_core::{Bounds, Vec3};
use topo::{AtRestPolicy, Body, FaceKey, HalfEdgeKey, Pcurve, PcurveMintError};

/// The arc wall, its rims (the `IsoArc` rows) and its seams (the
/// columns, `u` held).
fn wall_rows<T: AtRestPolicy + Bounds>(
    body: &Body<T>,
) -> (FaceKey, Vec<HalfEdgeKey>, Vec<HalfEdgeKey>) {
    let wall = arc_wall(body);
    let (mut rims, mut seams) = (Vec::new(), Vec::new());
    for h in wall_half_edges(body, wall) {
        match body.pcurve(h).map(|c| c.pcurve()) {
            Some(Pcurve::IsoArc { .. }) => rims.push(h),
            Some(Pcurve::IsoLine { line, .. }) if line.axis == geom_brep::ChartAxis::U => {
                seams.push(h);
            }
            other => panic!("{h:?}: the wall's rows are exact iso images: {other:?}"),
        }
    }
    assert_eq!((rims.len(), seams.len()), (2, 2), "two rims and two seams");
    (wall, rims, seams)
}

/// `body` with `wall` re-charted in place onto its surface moved by
/// `lift`.
fn moved<T: AtRestPolicy>(body: &Body<T>, wall: FaceKey, lift: Vec3<f64>) -> Body<T> {
    let lift = lift.map(T::from_f64);
    recharted(body, wall, |net| net.map_points(|p| p + lift), false)
}

/// The carrier and interval of `h`'s edge, and the surface of the face
/// it bounds.
fn edge_on_wall<T: AtRestPolicy>(
    body: &Body<T>,
    h: HalfEdgeKey,
) -> (geom::Curve3<T>, (T, T), geom::Surface<T>) {
    let edge = body.get_half_edge(h).unwrap().edge;
    let curve = body
        .get_curve_geom(body.get_edge(edge).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap();
    let surface = body
        .face_surface(body.face_of_half_edge(h).unwrap())
        .unwrap()
        .clone();
    (curve.carrier().clone(), curve.params(), surface)
}

/// **A seam in the band takes its `General` image.** The quarter wall
/// moved `in_band()` along `y`: each seam's own column, stored on the
/// native wall, reads in band on the moved one. Through the profile's
/// vertex, at `x = 2`, `y` is the wall's normal, so the closed-form
/// columns and the column the foot names are undecided too, and the
/// seam takes the general lane. At the sub-arc joint, the arc's apex at
/// `x = 3`, the normal is `x`: the move slides the seam along the wall,
/// the column its foot names holds, and the seam takes that `IsoLine`.
fn a_seam_in_the_band_takes_its_general_image<
    T: AtRestPolicy + Bounds + geom_core::PlaneUnitTarget,
>() {
    let body = semicircle_prism::<T>();
    let (wall, _, seams) = wall_rows(&body);
    let lifted = moved(&body, wall, Vec3::new(0.0, in_band(), 0.0));
    let mut kinds = Vec::new();
    for h in seams {
        let column = body.pcurve(h).unwrap().pcurve().clone();
        let (carrier, (t0, t1), surface) = edge_on_wall(&lifted, h);
        assert!(
            geom_brep::probe_pick(
                "pcurve_iso_wall_seam",
                &carrier,
                (t0, t1 - t0),
                &surface,
                band(),
                [column],
            )
            .is_err(),
            "{h:?}: the seam's column reads in band, at {}",
            T::NAME
        );
        let at_joint = carrier.eval(t0).x.lo() > 2.5;
        let got = derived(&lifted, h);
        let general = takes_the_general_lane(&got);
        let foot = matches!(got, Ok(Pcurve::IsoLine { .. }));
        assert!(
            if at_joint { foot } else { general },
            "{h:?} (at the joint: {at_joint}): at {}: {got:?}",
            T::NAME
        );
        kinds.push(at_joint);
    }
    kinds.sort_unstable();
    assert_eq!(kinds, [false, true], "one vertex seam and one joint seam");
}

#[test]
fn a_seam_in_the_band_takes_its_general_image_at_f64() {
    a_seam_in_the_band_takes_its_general_image::<f64>();
}

#[test]
fn a_seam_in_the_band_takes_its_general_image_at_interval() {
    a_seam_in_the_band_takes_its_general_image::<geom_core::Interval>();
}

/// **A rim in the band takes its `General` image.** The wall moved
/// `in_band()` along `z`, its rows' normal: every arc-rim candidate is
/// undecided at the probe, so the rim is not shown on a row, and the lane
/// choice reads the wall's incidence (`geom_brep::read_edge_incidence`),
/// which does not show either rim off: the bottom rim, which the wall has
/// left within the band, and the top rim, inside the moved wall where no
/// row holds it, take the general image, as the seams do. Moved a
/// millimetre instead, the bottom rim's read is decided off and it ends
/// `CarrierOffChart`; the top rim still takes its general image.
fn a_rim_in_the_band_takes_its_general_image<
    T: AtRestPolicy + Bounds + geom_core::PlaneUnitTarget,
>() {
    let body = semicircle_prism::<T>();
    let (wall, rims, _) = wall_rows(&body);
    let near = moved(&body, wall, Vec3::new(0.0, 0.0, in_band()));
    let off = moved(&body, wall, Vec3::new(0.0, 0.0, 1e-3));
    let height = |h: HalfEdgeKey| {
        let (carrier, (t0, _), _) = edge_on_wall(&body, h);
        carrier.eval(t0).z.lo()
    };
    let bottom = rims
        .iter()
        .map(|&h| height(h))
        .fold(f64::INFINITY, f64::min);
    for h in rims {
        let (carrier, (t0, t1), surface) = edge_on_wall(&near, h);
        assert!(
            geom_brep::pick_arc_rim(&carrier, (t0, t1 - t0), &surface, band()).is_err(),
            "{h:?}: the pick reads in band, at {}",
            T::NAME
        );
        let got = derived(&near, h);
        assert!(
            takes_the_general_lane(&got),
            "{h:?}: a rim in the band takes its General image, at {}: {got:?}",
            T::NAME
        );
        let got = derived(&off, h);
        if height(h) > bottom {
            assert!(
                matches!(got, Ok(Pcurve::General(_))),
                "{h:?}: the top rim, inside the moved wall, takes its General image, at {}: \
                 {got:?}",
                T::NAME
            );
            continue;
        }
        let kinds = (
            topo::readback::face_carrier_kind(&off, off.face_of_half_edge(h).unwrap()).unwrap(),
            topo::readback::edge_carrier_kind(&off, off.get_half_edge(h).unwrap().edge).unwrap(),
        );
        assert_eq!(
            kinds,
            (geom::SurfaceKind::Nurbs, geom::CurveKind::Circle),
            "{h:?}: the rim is a circle on the spline wall"
        );
        assert!(
            matches!(
                &got,
                Err(PcurveMintError::Certify { error, .. })
                    if matches!(geom_brep::IncidenceRead::of(error), Some(geom_brep::IncidenceRead::Off(_)))
                        && error.chart_carrier_kinds() == Some(kinds)
            ),
            "{h:?}: a rim its wall moved a millimetre from ends off the chart, at {}: {got:?}",
            T::NAME
        );
    }
}

#[test]
fn a_rim_in_the_band_takes_its_general_image_at_f64() {
    a_rim_in_the_band_takes_its_general_image::<f64>();
}

#[test]
fn a_rim_in_the_band_takes_its_general_image_at_interval() {
    a_rim_in_the_band_takes_its_general_image::<geom_core::Interval>();
}

/// Whether `got` is the general lane's answer: its admitted `General` row,
/// or, for a carrier in band of its wall, its door's refusal, which ends
/// as the wall's incidence read in band (undecided, never definite). The
/// lane admits its fit where it derives it, so an image its door refuses
/// is never handed back unadmitted.
fn takes_the_general_lane<T: geom_core::Real>(
    got: &Result<geom_brep::Pcurve<T>, topo::PcurveMintError>,
) -> bool {
    match got {
        Ok(geom_brep::Pcurve::General(_)) => true,
        Err(topo::PcurveMintError::Certify { error, .. }) => {
            geom_brep::IncidenceRead::of(error).is_some_and(|read| !read.is_definite())
        }
        _ => false,
    }
}
