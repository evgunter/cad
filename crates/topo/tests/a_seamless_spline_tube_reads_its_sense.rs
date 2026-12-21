//! **A seamless spline tube's wall reads its side, and a flip of it is
//! refused at check 6.** The wall is a net closed in `u` (a rounded
//! square swept straight up), between a floor rim and a roof rim that
//! each run once round it, with no seam: one face whose two loops each
//! wind the chart's closed channel, built through public Euler doors
//! alone, as `a_seamless_pipe_cut_by_an_oblique_plane_measures` builds
//! its cylinder (no constructor states a seamless band). Its loops bound
//! no chart polygon, so check 6 reads the wall's side by the strip form
//! `−Σ∮ v du` over the two rims (`topo::spline_trim::chart_side`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::lift::Embed;
use geom_core::spline::KnotVector;
use geom_core::{CertifiedBounds, Decide, Interval, Point3, Real, Sign, Tol, Vec3};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite, Rechart};
use topo::validate::{ValidationError, validate_closed, validate_geometric};
use topo::{AtRestPolicy, Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The wall: a rounded square of half-side 1 swept from `z = 0` to
/// `z = h`, `u` once round it counterclockwise about `+z` over `[0, 1]`
/// and `v` up it over `[0, 1]`. Its first and last columns coincide and
/// their legs are parallel and equal, so it is closed and smooth in `u`,
/// with no crease (each interior knot is single on a quadratic).
fn wall(h: f64) -> NurbsSurface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| [0.0, h].map(|z| Point3::new(x, y, z)))
        .collect();
    NurbsSurface::new(ku, kv, control, vec![1.0; 12]).unwrap()
}

/// A rim: the wall's floor row, counterclockwise about `+z`, or its roof
/// row reversed (on the row's symmetric knots, `t ↦ 1 − t`), stated as
/// its image on the wall.
fn rim<T: Real>(key: topo::SurfaceKey, net: &NurbsSurface<f64>, roof: bool) -> EdgeCurveSpec<T> {
    let row = geom_brep::boundary_iso_v(net, roof).unwrap();
    let (row, v, u) = if roof {
        let control = row.control().iter().rev().copied().collect();
        let weights = row.weights().iter().rev().copied().collect();
        let row = geom::NurbsCurve3::new(row.knot_values().clone(), control, weights).unwrap();
        (row, 1.0, (1.0, 0.0))
    } else {
        (row, 0.0, (0.0, 1.0))
    };
    let f = T::from_f64;
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            key,
            Pcurve::iso_row(f(v), (f(u.0), f(u.1)), (T::zero(), T::one())),
        ),
        carrier: Curve3::Nurbs(Arc::new(row)).fixture_at(Embed),
        param_start: T::zero(),
        param_end: T::one(),
    }
}

/// The tube `h` tall at the scalar `T`, closed by plane caps, and its
/// wall.
fn tube<T: Decide + AtRestPolicy>(h: f64) -> (Body<T>, FaceKey) {
    let net = wall(h);
    let p = |x: f64, y: f64, z: f64| Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(p(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(net.clone())).fixture_at(Embed),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let floor = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            rim(key, &net, false),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: floor.he_plus,
                he2: floor.he_plus,
            },
            p(1.0, 0.0, h),
            tol(),
        )
        .unwrap();
    let roof = body
        .mef(
            MefSite::Chords {
                he1: strut.he_minus,
                he2: strut.he_minus,
            },
            rim(key, &net, true),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let plane = |z: f64, n: f64| Surface::Plane {
        frame: geom::Frame::new(
            p(0.0, 0.0, z),
            Vec3::new(T::zero(), T::zero(), T::from_f64(n)),
            Vec3::unit_x().map(T::from_f64),
        ),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -1.0), floor.face, geom_brep::FaceSense::ALONG),
            Rechart::new(plane(h, 1.0), roof.face, geom_brep::FaceSense::ALONG),
        ],
        &[],
        tol(),
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    (body, seed.face)
}

/// **The honest wall reads `Positive` and passes check 6; its bit
/// flipped, it is refused there by name**, at `f64` and at `Interval`.
/// The tube's two rims each wind the wall's closed channel, so its
/// loops bound no chart polygon: the strip form reads the band between
/// them.
///
/// The honest tube is refused today at check 7, and only there: the
/// spline flux lane reads no ring (`RingOnCurvedFace`), and a seamless
/// tube's second rim is one.
///
/// *Breaks if* a closed-channel spline wall goes unread at check 6
/// again (the flip passes it), or the strip form reads the honest wall
/// against its bit.
#[test]
fn a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6() {
    row::<f64>("f64");
}

/// [`a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6`]
/// at `Interval`.
#[test]
fn at_interval_a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6() {
    row::<Interval>("Interval");
}

/// The two rows' assertions at the scalar `T`.
fn row<T: Decide + topo::CertifiedPolicy<Finished = topo::AtRestBody<T>> + CertifiedBounds>(
    scalar: &str,
) {
    let (body, wall) = tube::<T>(2.0);
    assert_eq!(validate_closed(&body), Ok(()), "{scalar}: tiers 1 and 2");
    assert_eq!(
        topo::test_support::spline_chart_side(&body, wall, tol()),
        Ok(Sign::Positive),
        "{scalar}: the honest wall's loops encode the chart normal's side"
    );
    let findings = validate_geometric(&body, tol()).err().unwrap_or_default();
    let ring_lane = |e: &ValidationError| {
        matches!(
            e,
            ValidationError::VolumeUncomputable {
                source: topo::MassPropsError::RingOnCurvedFace { face },
                ..
            } if *face == wall
        )
    };
    assert!(
        findings.iter().all(ring_lane),
        "{scalar}: the honest tube is refused only where the flux lane reads no ring \
             on its wall, got {findings:?}"
    );
    let flipped = body.flipped_face_sense_for_tests(wall, tol()).unwrap();
    assert_eq!(
        topo::test_support::spline_chart_side(&flipped, wall, tol()),
        Ok(Sign::Positive),
        "{scalar}: the flip moves no loop"
    );
    let findings = validate_geometric(&flipped, tol())
        .err()
        .unwrap_or_default();
    let inverted = ValidationError::CurvedSenseInverted { face: wall };
    assert!(
        findings.contains(&inverted),
        "{scalar}: the flipped wall is refused at check 6, got {findings:?}"
    );
    assert!(
        findings.iter().all(|e| ring_lane(e) || *e == inverted),
        "{scalar}: and by nothing the honest tube is not, got {findings:?}"
    );
}
