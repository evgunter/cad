//! **A seamless spline tube's wall reads its side, and a flip of it is
//! refused at check 6.** The wall is a net closed in one channel (a
//! rounded square swept straight up, round it in `u` or in `v`), between
//! a floor rim and a roof rim that
//! each run once round it, with no seam: one face whose two loops each
//! wind the chart's closed channel, built through public Euler doors
//! alone, as `a_seamless_pipe_cut_by_an_oblique_plane_measures` builds
//! its cylinder (no constructor states a seamless band). Its loops bound
//! no chart polygon, so check 6 reads the wall's side by the strip form
//! over the two rims (`−Σ∮ v du`, or `Σ∮ u dv` round in `v`;
//! `topo::spline_trim::chart_side`).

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

/// Which channel of the wall's net runs round the tube.
#[derive(Clone, Copy, Debug)]
enum Round {
    /// `u` round it counterclockwise about `+z`, `v` up it.
    U,
    /// `u` up it, `v` round it clockwise about `+z`.
    V,
}

/// The wall: a rounded square of half-side 1 swept from `z = 0` to
/// `z = h`, one channel once round it over `[0, 1]` and the other up it
/// over `[0, 1]` (`round`), so that `S_u × S_v` points out either way.
/// Its first and last rows round it coincide and their legs are parallel
/// and equal, so it is closed and smooth in that channel, with no crease
/// (each interior knot is single on a quadratic).
fn wall(h: f64, round: Round) -> NurbsSurface<f64> {
    let about =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap();
    let up = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    match round {
        Round::U => {
            let control = ring
                .iter()
                .flat_map(|&(x, y)| [0.0, h].map(|z| Point3::new(x, y, z)))
                .collect();
            NurbsSurface::new(about, up, control, vec![1.0; 12]).unwrap()
        }
        Round::V => {
            let control = [0.0, h]
                .iter()
                .flat_map(|&z| ring.iter().map(move |&(x, y)| Point3::new(x, -y, z)))
                .collect();
            NurbsSurface::new(up, about, control, vec![1.0; 12]).unwrap()
        }
    }
}

/// A rim, stated as its image on the wall: the floor runs
/// counterclockwise about `+z`, the roof clockwise. Each is the wall's
/// boundary row or column round it, reversed where it runs the other
/// way (on its symmetric knots, `t ↦ 1 − t`).
fn rim<T: Real>(
    key: topo::SurfaceKey,
    net: &NurbsSurface<f64>,
    round: Round,
    roof: bool,
) -> EdgeCurveSpec<T> {
    let (curve, reversed) = match round {
        Round::U => (geom_brep::boundary_iso_v(net, roof).unwrap(), roof),
        Round::V => (geom_brep::boundary_iso_u(net, roof).unwrap(), !roof),
    };
    let curve = if reversed {
        let control = curve.control().iter().rev().copied().collect();
        let weights = curve.weights().iter().rev().copied().collect();
        geom::NurbsCurve3::new(curve.knot_values().clone(), control, weights).unwrap()
    } else {
        curve
    };
    let f = T::from_f64;
    let level = f(if roof { 1.0 } else { 0.0 });
    let along = if reversed {
        (f(1.0), f(0.0))
    } else {
        (f(0.0), f(1.0))
    };
    let image = match round {
        Round::U => Pcurve::iso_row(level, along, (T::zero(), T::one())),
        Round::V => Pcurve::iso_column(level, along, (T::zero(), T::one())),
    };
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, image),
        carrier: Curve3::Nurbs(Arc::new(curve)).fixture_at(Embed).into(),
        param_start: T::zero(),
        param_end: T::one(),
    }
}

/// The tube `h` tall at the scalar `T`, its wall round in `round`,
/// closed by plane caps, and its wall.
fn tube<T: Decide + AtRestPolicy>(h: f64, round: Round) -> (Body<T>, FaceKey) {
    let net = wall(h, round);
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
            rim(key, &net, round, false),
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
            rim(key, &net, round, true),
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
/// flipped, it is refused there by name**, with its net round the tube
/// in `u` and in `v`. The tube's two rims each wind the wall's closed
/// channel, so its loops bound no chart polygon: the strip form reads
/// the band between them.
///
/// The honest tube is refused today at check 7, and only there: each of
/// its rims winds the closed channel, and the spline flux lane reads only
/// loops that close on the chart
/// (`work/quad/a-spline-face-whose-loops-wind-its-chart-has-no-volume-lane.md`).
/// The row pins that finding as present, so it goes red, to be re-pinned as
/// `Ok`, when that lane reads one.
///
/// *Breaks if* a closed-channel spline wall goes unread at check 6
/// again (the flip passes it), the strip form reads the honest wall
/// against its bit on either channel, or a winding chain is closed onto
/// its start moved the wrong way.
#[test]
fn a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6() {
    row::<f64>("f64", Round::U);
    row::<f64>("f64", Round::V);
}

/// [`a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6`]
/// at `Interval`.
#[test]
fn at_interval_a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6() {
    row::<Interval>("Interval", Round::U);
    row::<Interval>("Interval", Round::V);
}

/// The rows' assertions at the scalar `T`, the wall round in `round`.
fn row<T: Decide + topo::CertifiedPolicy<Finished = topo::AtRestBody<T>> + CertifiedBounds>(
    scalar: &str,
    round: Round,
) {
    let at = format!("{scalar}, round in {round:?}");
    let (body, wall) = tube::<T>(2.0, round);
    assert_eq!(validate_closed(&body), Ok(()), "{at}: tiers 1 and 2");
    assert_eq!(
        topo::test_support::spline_chart_side(&body, wall, tol()),
        Ok(Sign::Positive),
        "{at}: the honest wall's loops encode the chart normal's side"
    );
    let ring_lane = |e: &ValidationError| {
        matches!(
            e,
            ValidationError::VolumeUncomputable {
                source: topo::MassPropsError::Face {
                    face,
                    source: geom_brep::props::PropsError::QuadratureUnsupported { .. },
                },
                ..
            } if *face == wall
        )
    };
    let findings = validate_geometric(&body, tol()).err().unwrap_or_default();
    assert!(
        !findings.is_empty() && findings.iter().all(ring_lane),
        "{at}: the honest tube is refused where the flux lane reads no loop that winds \
         its wall, and only there, got {findings:?}"
    );
    let flipped = body.flipped_face_sense_for_tests(wall, tol()).unwrap();
    assert_eq!(
        topo::test_support::spline_chart_side(&flipped, wall, tol()),
        Ok(Sign::Positive),
        "{at}: the flip moves no loop"
    );
    let findings = validate_geometric(&flipped, tol())
        .err()
        .unwrap_or_default();
    let inverted = ValidationError::CurvedSenseInverted { face: wall };
    assert!(
        findings.contains(&inverted),
        "{at}: the flipped wall is refused at check 6, got {findings:?}"
    );
    assert!(
        findings.iter().all(|e| ring_lane(e) || *e == inverted),
        "{at}: and by nothing the honest tube is not, got {findings:?}"
    );
}
