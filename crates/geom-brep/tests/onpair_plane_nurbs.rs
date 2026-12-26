//! **`OnPair` on a plane × spline pair**: incidence on both surfaces
//! through the plane × NURBS lane's limbs 1 and 2
//! ([`geom_brep::plane_nurbs_incidence`]), and nothing about how they
//! meet. The plane side is its closed-form residual at each sample; the
//! wall side the foot residual and the composite sup of
//! `|S(P(t)) − C(t)|` over the chart image.
//!
//! The fixture is M7-8's: the rational quarter-cylinder wall and a plane
//! through its `u = 0` ruling, and a flat patch lying in a plane, the
//! pair D2 leaves conventional (it under-determines their shared side).
//! The certificate states incidence alone, so the TANGENT plane `x = 1`
//! certifies too, though D2's honest form there is a
//! `TangentIntersection`: which form an edge must carry is tier 3's
//! question, not this certificate's. An `Approx` wall is metered against
//! its fit.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::shared::fixture::{quarter_cylinder_wall, segment, transverse_plane};
use crate::shared::limb::assert_records;
use crate::shared::tol::band;
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::keys::SurfaceKey;
use geom_brep::{
    CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, IncidenceRead,
    PlaneNurbsRefusal, SurfacePair,
};
use geom_core::test_support::upper;
use geom_core::{Point3, Tol, Vec3};
use slotmap::SlotMap;

/// The `x = 1` plane, tangent to [`quarter_cylinder_wall`] along its
/// `u = 0` ruling.
fn tangent_plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ),
    }
}

/// The ruling, `(1, 0, z)` for `z ∈ [0, 1]`, displaced by `off` along
/// `x`: off the wall, and on the `y = 0` plane.
fn ruling(off: f64) -> NurbsCurve3<f64> {
    segment(
        Point3::new(1.0 + off, 0.0, 0.0),
        Point3::new(1.0 + off, 0.0, 1.0),
    )
}

/// Certifies `carrier` as an `OnPair` of `plane` and `wall` through the
/// door, with `lane`.
fn on_pair(
    plane: Surface<f64>,
    wall: Surface<f64>,
    carrier: NurbsCurve3<f64>,
) -> Result<EdgeCurve<f64>, CertifyError> {
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let (s1, s2) = (arena.insert(plane), arena.insert(wall));
    let ends = (carrier.eval(0.0), carrier.eval(1.0));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::on_pair(SurfacePair::new(s1, s2)),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(carrier))),
        param_start: 0.0,
        param_end: 1.0,
    };
    EdgeCurve::certify(
        spec,
        ends.0,
        ends.1,
        move |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
}

fn wall() -> Surface<f64> {
    Surface::Nurbs(Arc::new(quarter_cylinder_wall()))
}

fn assert_on_pair(edge: &EdgeCurve<f64>, what: &str) {
    assert!(
        matches!(edge.description(), EdgeDescription::OnPair { .. }),
        "{what}: {:?}",
        edge.description()
    );
    assert!(
        edge.certificate().max_residual <= Tol::witness().get().eps,
        "{what}: the recorded residual is within ε: {:e}",
        edge.certificate().max_residual
    );
    let bound = edge.certificate().limb_sup;
    assert!(
        bound > 0.0 && bound <= Tol::witness().get().eps,
        "{what}: the lane's limbs ran, and their bound is within ε: {bound:e}"
    );
}

/// The ruling on the transverse plane certifies as an `OnPair`, its
/// recorded limb bound the lane's own incidence numbers on both operands.
#[test]
fn a_ruling_on_a_transverse_plane_certifies_on_the_pair() {
    let edge = on_pair(transverse_plane(), wall(), ruling(0.0)).expect("the ruling lies on both");
    assert_on_pair(&edge, "the transverse plane");
    let lane = geom_brep::plane_nurbs_incidence(
        edge.carrier(),
        edge.params(),
        &transverse_plane(),
        &wall(),
        None,
        band(),
    )
    .expect("the lane alone reads the incidence");
    assert_records(
        edge.certificate(),
        &[lane.on_locus_max, lane.hull_sup],
        "the transverse plane",
    );
}

/// **Incidence alone.** The tangent plane meets the wall along the same
/// ruling with parallel normals, a tangency the wall's curvature
/// determines, so D2's honest form there is a `TangentIntersection`, and
/// the `Intersection` lane refuses it `NotTransverse`
/// (`m7_8_plane_nurbs_edge`). The pair's certificate still passes,
/// incidence being all it states: holding the edge to the form D2 asks
/// of it is tier 3's must-carry check, which no door here is asking.
#[test]
fn a_ruling_on_the_tangent_plane_certifies_incidence_alone() {
    let edge = on_pair(tangent_plane(), wall(), ruling(0.0)).expect("the ruling lies on both");
    assert_on_pair(&edge, "the tangent plane");
}

/// How far off the wall `refused` shows its carrier, `None` where it does
/// not show it off.
fn read_off(refused: &CertifyError) -> Option<f64> {
    match refused.incidence_read()? {
        IncidenceRead::Off(margin) => margin.map(upper),
        IncidenceRead::AtPose(_) | IncidenceRead::Undecided(_) => None,
    }
}

/// **The wall-side falsifier.** The ruling moved to `x = 1 + off` stays
/// exactly on the `y = 0` plane and leaves only the wall, so the wall alone
/// refuses it, as the read of its incidence there, with the distance.
#[test]
fn a_carrier_off_the_wall_is_read_off_it_by_its_distance() {
    let off = 1e3 * Tol::witness().get().eps;
    let refused = on_pair(transverse_plane(), wall(), ruling(off)).expect_err("off the wall");
    assert!(
        read_off(&refused).is_some_and(|d| d >= 0.5 * off && d <= 1.01 * off),
        "a carrier {off:e} m off the wall: {refused:?}"
    );
}

/// **The pair D2 leaves conventional.** A flat NURBS patch in the plane
/// `x = 0` and that plane itself: the two surfaces are one, so they
/// under-determine any locus on both, and the patch's `y = 0` side
/// rests on the pair.
#[test]
fn a_side_a_flat_patch_shares_with_its_plane_certifies_on_the_pair() {
    let edge = on_pair(
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
        },
        Surface::Nurbs(Arc::new(flat_patch())),
        segment(Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 0.0, 1.0)),
    )
    .expect("the side lies on both");
    assert_on_pair(&edge, "the coincident flat patch");
}

/// The flat patch `x = 0` over `y, z ∈ [0, 1]`.
fn flat_patch() -> NurbsSurface<f64> {
    let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(
        k.clone(),
        k,
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 0.0, 1.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 1.0),
        ],
        vec![1.0; 4],
    )
    .unwrap()
}

/// **An `Approx` wall is metered against its fit.** The flat patch
/// `x = 0` over `y, z ∈ [0, 1]` offset by `d`: its fit is the plane
/// `x = ±d` itself, and its `y = 0` side lies on the `y = 0` plane.
#[test]
fn a_side_of_an_approx_wall_certifies_on_the_pair() {
    let approx =
        geom_brep::offset_fit::approx_offset_surface_at(Arc::new(flat_patch()), 0.05, 1e-6, band())
            .expect("the flat patch's offset fits");
    let approx = Surface::Approx(Arc::clone(approx.surface()));
    let side = segment(approx.eval(0.0, 0.0), approx.eval(0.0, 1.0));
    assert_eq!(
        (side.eval(0.0).y, side.eval(1.0).y),
        (0.0, 0.0),
        "the side lies on the y = 0 plane"
    );
    let edge = on_pair(transverse_plane(), approx, side).expect("the side lies on both");
    assert_on_pair(&edge, "the Approx wall");
}

/// Two spline charts have no incidence lane: the pair refuses as before.
#[test]
fn two_spline_charts_still_refuse_the_pair() {
    assert!(matches!(
        on_pair(
            wall(),
            Surface::Nurbs(Arc::new(quarter_cylinder_wall())),
            ruling(0.0)
        ),
        Err(CertifyError::Unimplemented)
    ));
}

/// **The fit, not the description.** The parabolic cylinder
/// `z = 3v²`, extruded along `x`, offset by `d = 0.05` and fitted
/// coarsely (to `1e-3`): every `v`-iso of the true offset is a straight
/// line in a plane `y = const`, and at `v = 0.75` the fit lies a
/// measured distance off it. The true offset line, on its plane, refuses
/// with that miss wherever the band reads it, and certifies where the
/// band is coarser: the lane meters the fit. A lane that metered the
/// description would certify it at every band.
#[test]
fn an_approx_wall_is_metered_against_its_fit() {
    let kv2 =
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (0..9)
        .map(|k| {
            let (i, j) = (k / 3, k % 3);
            Point3::new(
                f64::from(i) * 0.5,
                f64::from(j) * 0.5,
                [0.0, 0.0, 3.0][j as usize],
            )
        })
        .collect();
    let base = NurbsSurface::new(kv2.clone(), kv2, control, vec![1.0; 9]).unwrap();
    let d = 0.05;
    let approx = geom_brep::offset_fit::approx_offset_surface_at(Arc::new(base), d, 1e-3, band())
        .expect("the parabolic cylinder's offset fits");
    let approx = Surface::Approx(Arc::clone(approx.surface()));
    // The true offset at `v`: `(x, v − 6v·d/n, 3v² + d/n)`, `n = √(1 + 36v²)`.
    let v = 0.75_f64;
    let n = (1.0 + 36.0 * v * v).sqrt();
    let (y, z) = (v - 6.0 * v * d / n, 3.0 * v * v + d / n);
    let line = segment(Point3::new(0.0, y, z), Point3::new(1.0, y, z));
    // The fit's distance from the line within the plane `y`, through
    // the fit's iso that meets the line's `y` at mid-span: an upper
    // bound on its distance from the fit.
    let mut w = v;
    for _ in 0..60 {
        w -= 0.9 * (approx.eval(0.5, w).y - y);
    }
    let miss = (0..=40)
        .map(|i| {
            let p = approx.eval(f64::from(i) / 40.0, w);
            (p.y - y).hypot(p.z - z)
        })
        .fold(0.0_f64, f64::max);
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, y, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let got = on_pair(plane, approx, line);
    println!("the fit lies {miss:e} off the description's line");
    if miss > 2.0 * band().zero() {
        // The read is a sample's distance from the fit, at most the
        // slice's miss.
        let refused = got.expect_err("the description's line is off the fit");
        assert!(
            match read_off(&refused) {
                Some(d) => d > band().zero() && d <= miss,
                None => miss < 2.0 * band().escalate() && refused.incidence_read().is_some(),
            },
            "the refusal reads a miss off the fit within {miss:e}: {refused:?}"
        );
    } else if miss < 0.5 * band().zero() {
        assert_on_pair(&got.expect("within the band of the fit"), "the coarse fit");
    }
}

/// The quarter-circle rim at `z = 0` of [`quarter_cylinder_wall`],
/// radius `r` about `z`, from `x̂` through `angle`.
fn rim(r: f64, angle: f64) -> (Curve3<f64>, f64) {
    (
        Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        angle,
    )
}

/// The `z = 0` plane, the wall's bottom cap.
fn cap() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    }
}

/// The quarter rim's own image on the wall: the arc-rim pick's, which
/// its certificate holds.
fn quarter_image() -> geom_brep::Pcurve<f64> {
    let (carrier, angle) = rim(1.0, core::f64::consts::FRAC_PI_2);
    geom_brep::pick_arc_rim(&carrier, (0.0, angle), &wall(), band())
        .expect("the pick decides")
        .expect("one candidate is the rim's row")
}

/// An `OnPair` of the cap and the wall: its spec, its two ends, the
/// surfaces, and the wall's key.
type ArcSpec = (
    EdgeCurveSpec<f64>,
    (Point3<f64>, Point3<f64>),
    SlotMap<SurfaceKey, Surface<f64>>,
    SurfaceKey,
);

/// [`ArcSpec`] over `carrier` on `[t0, t1]`.
fn arc_spec(carrier: Curve3<f64>, (t0, t1): (f64, f64)) -> ArcSpec {
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let (s1, s2) = (arena.insert(cap()), arena.insert(wall()));
    let ends = (carrier.eval(t0), carrier.eval(t1));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::on_pair(SurfacePair::new(s1, s2)),
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    };
    (spec, ends, arena, s2)
}

/// The lane's own reading of `carrier` over `[0, angle]` on the cap and the
/// wall, before the door reads the carrier's incidence.
fn arc_lane(
    (carrier, angle): &(Curve3<f64>, f64),
    stated: Option<&geom_brep::Pcurve<f64>>,
) -> Result<geom_brep::PlaneNurbsIncidence, PlaneNurbsRefusal> {
    geom_brep::plane_nurbs_incidence(carrier, (0.0, *angle), &cap(), &wall(), stated, band())
}

/// Certifies `carrier` over `[0, angle]` as an `OnPair` of the cap and
/// the wall, the wall's image `stated` where given.
fn arc_on_pair(
    (carrier, angle): (Curve3<f64>, f64),
    stated: Option<geom_brep::Pcurve<f64>>,
) -> Result<EdgeCurve<f64>, CertifyError> {
    let (spec, ends, arena, wall_key) = arc_spec(carrier, (0.0, angle));
    let stated = stated.map(|pcurve| geom_brep::StatedImage {
        surface: wall_key,
        pcurve,
    });
    EdgeCurve::certify_stated(
        spec,
        ends.0,
        ends.1,
        move |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
        stated.as_ref(),
    )
}

/// **An arc rim certifies on its pair through its exact image.** The
/// fitted image's hull refuses a circle's foot path; the arc-rim
/// certificate compares the wall's boundary row with the circle in the
/// row's own spline space. The pick's image certifies, and so does the
/// same image stated, to the same bound.
#[test]
fn an_arc_rim_certifies_on_its_pair_through_its_exact_image() {
    let quarter = rim(1.0, core::f64::consts::FRAC_PI_2);
    let derived = arc_on_pair(quarter.clone(), None).expect("the rim lies on both");
    assert_on_pair(&derived, "the arc rim");
    let stated = arc_on_pair(quarter, Some(quarter_image())).expect("the stated image certifies");
    assert_eq!(
        stated.certificate().limb_sup,
        derived.certificate().limb_sup,
        "the stated image and the pick's are one image"
    );
}

/// **Off the wall, both causes, as the lane reads them.** The rim at
/// radius `1 + off` lies on the cap and `off` off the wall. No boundary-row image holds it at the
/// pick's probe, and the wall has none to derive: the refusal is the
/// wall image's, with the wall's distance; the on-wall rim's image stated for it refuses at its
/// certificate's incidence read, as the stated image's own refusal
/// (`StatedImage`: no image is derived in a refused one's place), which
/// reads as that check (the map residual's limb, which the read bounds
/// from below).
#[test]
fn the_lane_refuses_an_arc_rim_off_its_wall_with_both_causes() {
    let off = 1e3 * Tol::witness().get().eps;
    let carrier = rim(1.0 + off, core::f64::consts::FRAC_PI_2);
    let unstated = arc_lane(&carrier, None);
    assert!(
        matches!(
            unstated,
            Err(PlaneNurbsRefusal::WallImage(
                geom_brep::WallImageStop::OffWall { distance, .. }
            )) if distance >= 0.5 * off && distance <= 1.01 * off
        ),
        "the wall holds no image of a rim {off:e} off it: {unstated:?}"
    );
    let refused = arc_lane(&carrier, Some(&quarter_image())).map_err(CertifyError::PlaneNurbs);
    let Err(
        e @ CertifyError::PlaneNurbs(PlaneNurbsRefusal::StatedImage {
            iso: Some(geom_brep::PcurveCheck::ChartIncidence),
            ..
        }),
    ) = &refused
    else {
        panic!("the stated image's certificate reads the rim off the wall: {refused:?}");
    };
    // The read's margin is the rim's distance from the wall, `off`, kept
    // with the exact image's check: its hull floor, below the distance in
    // ℝ and read at `f64` as if exact, so above it by at most the rounding
    // of the wall's unit-sized coordinates (measured `1.00000008e-9` for a
    // rim `1e-9` off, `8.3e-17` over), which the ceiling allows ten times.
    let read = match e.decision() {
        Some((
            geom_brep::CertCheck::PlaneNurbsHullValue,
            geom_brep::recourse::RefusedArm::SignCertain(Some(read)),
        )) => read
            .diagnostic_f64_for_error_text()
            .value()
            .expect("an f64 read is a point margin"),
        other => {
            panic!("the refusal reads as the exact image's check, by the read's margin: {other:?}")
        }
    };
    let ceiling = off + 1e-15;
    assert!(
        read > 0.5 * off && read <= ceiling,
        "the read's margin {read:e} is the rim's distance {off:e}, at most {ceiling:e}"
    );
    assert!(
        e.to_string()
            .contains("exact boundary-row image's certificate reads it off its wall"),
        "the refusal names the exact image's certificate: {e}"
    );
}

/// **A pick read in band takes the fitted image.** The rim `2ε` off the
/// wall sits in the band at the pick's probe. The pick is a lane choice
/// (D3), so the rim reads its fitted image as a definite miss does, and
/// records nothing; that image's own limb 2 then reads the rim off the
/// wall in band at a break, and the lane's escalation is that limb's.
#[test]
fn an_arc_rim_whose_pick_is_in_band_reads_its_fitted_image() {
    let b = band();
    let off = 0.5 * (b.zero() + b.escalate());
    let carrier = rim(1.0 + off, core::f64::consts::FRAC_PI_2);
    assert!(
        geom_brep::pick_arc_rim(&carrier.0, (0.0, carrier.1), &wall(), b).is_err(),
        "the pick is undecided at the rim's row"
    );
    match arc_lane(&carrier, None) {
        Err(PlaneNurbsRefusal::Escalated {
            limb: geom_brep::SsiLimb::HullValueChart,
            ..
        }) => {}
        other => panic!("the fitted image's limb 2 reads the rim in band: {other:?}"),
    }
}

/// **A partial rim takes the row over the arc the row measures.** Half
/// the quarter arc lies on the wall. No closed-form image (the edge's
/// interval onto the whole row) holds it at the pick's probe, nor
/// certifies it; the measured step's does: the whole row over its own
/// arc, the quarter rim's own image, in which the half rim's span lies.
/// The pair certifies through it.
#[test]
fn a_partial_arc_rim_takes_the_rows_arc() {
    let half = rim(1.0, core::f64::consts::FRAC_PI_4);
    assert!(
        geom_brep::arc_rim_candidates(&quarter_cylinder_wall(), 0.0, half.1)
            .into_iter()
            .all(|p| {
                geom_brep::PcurveCache::certify(p, 0.0, half.1, &half.0, &wall(), band()).is_err()
            }),
        "no full-row image over the edge's interval certifies a partial rim"
    );
    let picked = geom_brep::pick_arc_rim(&half.0, (0.0, half.1), &wall(), band())
        .expect("the pick decides")
        .expect("the measured step holds the partial rim");
    assert_same_arc(&picked, &quarter_image(), "the partial rim's image");
    geom_brep::PcurveCache::certify(picked, 0.0, half.1, &half.0, &wall(), band())
        .expect("the row over its own arc certifies the partial rim");
    let edge = arc_on_pair(half, None).expect("the partial rim certifies on its pair");
    assert_on_pair(&edge, "the partial rim, by its exact image");
}

/// `got` and `want` compared as rows ([`test_utils::arc_row`]).
fn assert_same_arc(got: &geom_brep::Pcurve<f64>, want: &geom_brep::Pcurve<f64>, what: &str) {
    test_utils::arc_row::assert_same_row(&arc_row(got), &arc_row(want), what);
}

fn arc_row(image: &geom_brep::Pcurve<f64>) -> test_utils::arc_row::ArcRow {
    let geom_brep::Pcurve::IsoArc {
        t0, angle, breaks, ..
    } = image
    else {
        panic!("an IsoArc image: {image:?}")
    };
    let (p0, pd) = image.iso_arc_segment().expect("an IsoArc image");
    test_utils::arc_row::ArcRow {
        p0: [p0.x, p0.y],
        pd: [pd.x, pd.y],
        breaks: format!("{breaks:?}"),
        t0: *t0,
        angle: *angle,
    }
}

/// **The measured arc is moved onto the branch the edge lies on.** The
/// half rim stated a whole turn on, `[τ + π/8, τ + 3π/8]`: the row's
/// start corner reads at azimuth `0`, and the arc that holds the span
/// starts at `τ`, a turn from the principal read. The pick decides that
/// turn and the image certifies over the span; read at the principal
/// branch, the image's arc would hold none of it.
#[test]
fn the_measured_arc_takes_the_branch_its_edge_lies_on() {
    let (carrier, quarter) = rim(1.0, core::f64::consts::FRAC_PI_2);
    let tau = core::f64::consts::TAU;
    let (t0, span) = (tau + quarter / 4.0, quarter / 2.0);
    let picked = geom_brep::pick_arc_rim(&carrier, (t0, span), &wall(), band())
        .expect("the pick decides")
        .expect("the measured step holds the rim a turn on");
    let row = arc_row(&picked);
    assert!(
        (row.t0 - tau).abs() < 1e-12 && (row.angle - quarter).abs() < 1e-12,
        "the row's arc a turn on: ({}, {})",
        row.t0,
        row.angle
    );
    geom_brep::PcurveCache::certify(picked, t0, t0 + span, &carrier, &wall(), band())
        .expect("the image certifies over the span a turn on");
}

/// **A polynomial row states no turn.** The quarter wall's net with unit
/// weights is no circle's rational form: its rows' interior weight is
/// `1`, which states a zero turn, so the measured step offers no image
/// rather than one of zero arc. The wall's own rational rows offer one
/// per row and direction.
#[test]
fn a_polynomial_row_offers_no_measured_arc() {
    let (carrier, quarter) = rim(1.0, core::f64::consts::FRAC_PI_2);
    let rational = quarter_cylinder_wall();
    let control: Vec<Point3<f64>> = rational.control().to_vec();
    let polynomial = NurbsSurface::new(
        crate::shared::fixture::kv2(),
        crate::shared::fixture::kv1(),
        control,
        vec![1.0; 6],
    )
    .unwrap();
    let span = (quarter / 4.0, quarter / 2.0);
    assert_eq!(
        geom_brep::arc_rim_measured(&carrier, &rational, span, band()).len(),
        4,
        "the rational wall: one measured image per row and direction"
    );
    assert!(
        geom_brep::arc_rim_measured(&carrier, &polynomial, span, band()).is_empty(),
        "a polynomial row offers no measured image"
    );
}

/// **An edge running past its image's arc is refused.** The quarter
/// rim's image holds every sub-span of its arc; a span reaching before
/// its start or past its end runs off the bounded wall, and the door's
/// incidence read ends it before the image's span gate is reached.
#[test]
fn an_iso_arc_refuses_a_span_past_its_arc() {
    let (carrier, quarter) = rim(1.0, core::f64::consts::FRAC_PI_2);
    let certify = |t0: f64, t1: f64| {
        geom_brep::PcurveCache::certify(quarter_image(), t0, t1, &carrier, &wall(), band())
    };
    certify(0.2, 0.9).expect("a span inside the arc certifies");
    for (t0, t1) in [(-0.01, 0.9), (0.2, quarter + 0.01)] {
        match certify(t0, t1) {
            Err(e)
                if matches!(
                    geom_brep::IncidenceRead::of(&e),
                    Some(geom_brep::IncidenceRead::Off(_))
                ) => {}
            other => panic!("[{t0}, {t1}] runs past the arc [0, {quarter}]: {other:?}"),
        }
    }
}

/// **A stated image is certified as it stands, not swapped for the
/// pick's.** The wall's other row stated as the rim's image is refused
/// by its own certificate, though the pick's image holds and the image
/// the lane derives would certify the edge: `Ok` would then cover an
/// image that was refused, so the edge refuses as the stated image's
/// refusal, carrying its check.
#[test]
fn a_wrong_stated_image_is_not_swapped_for_the_pick() {
    let quarter = rim(1.0, core::f64::consts::FRAC_PI_2);
    let wrong = geom_brep::arc_rim_candidates(&quarter_cylinder_wall(), 0.0, quarter.1)
        .into_iter()
        .find(|p| {
            geom_brep::PcurveCache::certify(p.clone(), 0.0, quarter.1, &quarter.0, &wall(), band())
                .is_err()
        })
        .expect("a candidate that is not the rim's row");
    arc_on_pair(quarter.clone(), None).expect("the rim certifies on its pair with no image stated");
    match arc_on_pair(quarter, Some(wrong)) {
        Err(CertifyError::PlaneNurbs(PlaneNurbsRefusal::StatedImage { iso: Some(_), .. })) => {}
        other => panic!("a wrong stated image refuses as itself: {other:?}"),
    }
}

/// **A split child certifies at rest as it did at the op.** The
/// `[0, π/4]` half of the quarter rim, with its parent's stored image
/// stated — whose arc covers it — certifies, and so does the child
/// alone, through the image the pick measures for it, which is the
/// parent's. Re-certification reads the stored image as the op did
/// (`recertify_stated`, tier 3's).
#[test]
fn a_split_child_recertifies_through_its_parents_stored_image() {
    let (carrier, _) = rim(1.0, core::f64::consts::FRAC_PI_2);
    let span = (0.0, core::f64::consts::FRAC_PI_4);
    let (spec, ends, arena, wall_key) = arc_spec(carrier, span);
    let stated = geom_brep::StatedImage {
        surface: wall_key,
        pcurve: quarter_image(),
    };
    let surfaces = |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale);
    let lane = geom_brep::NurbsLane::<f64>::certified;
    let child = EdgeCurve::certify_stated(
        spec.clone(),
        ends.0,
        ends.1,
        surfaces,
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        lane(),
        Some(&stated),
    )
    .expect("the child certifies through its parent's image");
    let alone = EdgeCurve::certify(
        spec,
        ends.0,
        ends.1,
        surfaces,
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        lane(),
    )
    .expect("the child alone certifies through the image picked for it");
    let [alone, own] = [&alone, &child].map(|e| e.certificate().limb_sup);
    assert!(
        alone > 0.0 && own > 0.0 && (alone - own).abs() < 1e-12,
        "the picked image and the parent's are one row: {alone} / {own}"
    );
    child
        .recertify_stated(
            ends.0,
            ends.1,
            surfaces,
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            lane(),
            Some(&stated),
        )
        .expect("the child re-certifies through the stored image");
}
