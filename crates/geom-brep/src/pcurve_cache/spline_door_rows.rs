//! **A spline chart's certificate doors end a refusal by the carrier's
//! incidence read** (D3): a carrier off its wall at a read sample ends
//! `Incidence` read off, one read in band of it ends in the read's lever
//! (an `Incidence` read [`crate::IncidenceRead::Undecided`]), never as the image's
//! own bound, and one on it certifies as it did. Each door is read at
//! `f64` and at `Interval`:
//!
//! - [`PcurveCache::certify`] on a stated closed-form image (an iso
//!   column);
//! - [`PcurveCache::admit_fit`] and [`PcurveCache::certify_stated_image`]
//!   on a stated curve-in-UV;
//! - [`PcurveCache::recertify`], a row certified on the wall restated at
//!   rest against a carrier moved off it;
//! - the stated route, [`crate::read_incidence`] and the edge
//!   certificate's stated-image arm ([`crate::EdgeCurve::certify`] of
//!   [`crate::EdgeDescriptionSpec::chart_image`]);
//! - [`crate::read_point_incidence`].
//!
//! On a spline chart a certificate door reads the carrier where the image
//! refuses, or where the certificate's span is not shown to cover the
//! span it is asked about (`incidence_ended`): a certificate that holds
//! already bounds every carrier point of its own span within the band of
//! the wall.
//!
//! The wall is the unit cylinder `z ∈ [0, 1]` over `[0, 1.2]` rad in two
//! rational quadratic sub-arcs, whose knot `u = ½` is the ruling at
//! `0.6` rad. The carrier is that ruling moved out to radius `ρ`: on the
//! wall at `ρ = 1`, a millimetre off it, and a band-scale distance off.
//! The `spline-shown-unread` mutant (`read_shown`'s spline arm passing
//! every carrier unread) reds every off and in-band row.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Decide, Interval, Point2, Point3, Tol, Vec3};

use super::{Pcurve, PcurveCache, PcurveCertifyError};
use crate::{
    CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, FittedLane, NurbsLane, SurfaceKey,
};

/// The certified doors a scalar that may certify holds, handed in by its
/// concrete row.
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)]
struct Lanes<T: geom_core::Certifies> {
    fitted: FittedLane<T>,
    edge: fn(
        EdgeCurveSpec<T>,
        (Point3<T>, Point3<T>),
        &slotmap::SlotMap<SurfaceKey, Surface<T>>,
    ) -> Result<(), CertifyError>,
}

/// The ruling's angle, the wall's knot `u = ½`.
const RULING: f64 = 0.6;

pub(crate) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A distance inside the band: past `zero()`, short of `escalate()`.
pub(crate) fn in_band() -> f64 {
    let b = band();
    0.5 * (b.zero() + b.escalate())
}

/// Where the carrier is put: on the wall, a millimetre off, in band.
#[derive(Clone, Copy, Debug)]
enum Place {
    On,
    Off,
    InBand,
}

impl Place {
    fn radius(self) -> f64 {
        match self {
            Self::On => 1.0,
            Self::Off => 1.0 + 1e-3,
            Self::InBand => 1.0 + in_band(),
        }
    }
}

/// The wall (module docs).
pub(crate) fn ring<T: Decide>() -> Surface<T> {
    let h = 1.2 / 2.0;
    let mut ku = vec![0.0; 3];
    ku.extend([0.5; 2]);
    ku.extend([1.0; 3]);
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for j in 0..=4 {
        let theta = f64::from(j) * h / 2.0;
        let (r, w) = if j % 2 == 1 {
            (1.0 / (h / 2.0).cos(), (h / 2.0).cos())
        } else {
            (1.0, 1.0)
        };
        for z in [0.0, 1.0] {
            control.push(Point3::new(r * theta.cos(), r * theta.sin(), z));
            weights.push(w);
        }
    }
    let net = NurbsSurface::new(
        KnotVector::clamped(ku, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap();
    Surface::Nurbs(Arc::new(net.fixture_at(T::from_f64)))
}

/// The ruling at `RULING` rad, at radius `place`'s, rising `z = t` over
/// `t ∈ [0, 1]`.
fn ruling<T: Decide>(place: Place) -> Curve3<T> {
    let (c, r) = (T::from_f64, place.radius());
    Curve3::line(
        Point3::new(c(r * RULING.cos()), c(r * RULING.sin()), c(0.0)),
        geom_core::UnitVec3::exact_z(),
    )
}

/// The ruling's column, `(½, t)`.
fn column<T: Decide>() -> Pcurve<T> {
    let c = T::from_f64;
    Pcurve::IsoLine {
        line: crate::ChartLine::column(c(0.5)),
        at0: c(0.0),
        rate: c(1.0),
    }
}

/// The same column as a curve in UV, degree 1.
fn column_curve<T: Decide>() -> Arc<NurbsCurve2<T>> {
    let image = NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![Point2::new(0.5, 0.0), Point2::new(0.5, 1.0)],
        vec![1.0, 1.0],
    )
    .unwrap();
    Arc::new(image.fixture_at(T::from_f64))
}

/// The doors' readings for the ruling at `place`, each named.
// bounds: certify-half — 2026-12-03 (PR 8100), the certify half: a test row's generic caller of
// PcurveCache::recertify, which restates the half's clause; it reads no bracket
fn doors<T: geom_core::Certifies + geom_core::CertifiedEnclosure>(
    place: Place,
    lanes: Lanes<T>,
) -> Vec<(&'static str, Result<(), PcurveCertifyError>)> {
    let (c, b) = (T::from_f64, band());
    let (wall, carrier) = (ring::<T>(), ruling::<T>(place));
    let (t0, t1) = (c(0.0), c(1.0));
    let lane = lanes.fitted;
    let stored = PcurveCache::certify(column(), t0, t1, &ruling::<T>(Place::On), &wall, b)
        .expect("the column certifies on the wall");
    let point = Point3::new(
        c(place.radius() * RULING.cos()),
        c(place.radius() * RULING.sin()),
        c(0.5),
    );
    vec![
        (
            "certify",
            PcurveCache::certify(column(), t0, t1, &carrier, &wall, b).map(|_| ()),
        ),
        (
            "admit_fit",
            PcurveCache::admit_fit(
                std::sync::Arc::unwrap_or_clone(column_curve::<f64>()),
                t0,
                t1,
                &carrier,
                &wall,
                b,
                lane,
            )
            .map(|_| ()),
        ),
        (
            "certify_stated_image",
            PcurveCache::certify_stated_image(
                &Pcurve::General(column_curve()),
                (t0, t1),
                &carrier,
                &wall,
                b,
                Some(lane),
            )
            .map(|_| ()),
        ),
        (
            "recertify",
            stored
                .recertify(&carrier, (t0, t1), &wall, b, Some(lane))
                .map(|_| ()),
        ),
        (
            "read_incidence",
            crate::read_incidence(&carrier, t0, t1, &wall, b),
        ),
        (
            "read_point_incidence",
            crate::read_point_incidence(point, &wall, b),
        ),
    ]
}

/// The edge certificate of the ruling at `place`, described by its
/// stated column on the wall.
fn stated<T: geom_core::Certifies>(place: Place, lanes: Lanes<T>) -> Result<(), CertifyError> {
    let c = T::from_f64;
    let mut table: slotmap::SlotMap<SurfaceKey, Surface<T>> = slotmap::SlotMap::with_key();
    let key = table.insert(ring::<T>());
    let carrier = ruling::<T>(place);
    let ends = (carrier.eval(c(0.0)), carrier.eval(c(1.0)));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, column()),
        carrier: crate::StatedCurve::new(carrier),
        param_start: c(0.0),
        param_end: c(1.0),
    };
    (lanes.edge)(spec, ends, &table)
}

/// The edge certificate's door at one scalar that may certify.
macro_rules! edge_at {
    ($name:ident, $t:ty) => {
        pub(super) fn $name(
            spec: EdgeCurveSpec<$t>,
            (start, end): (Point3<$t>, Point3<$t>),
            table: &slotmap::SlotMap<SurfaceKey, Surface<$t>>,
        ) -> Result<(), CertifyError> {
            EdgeCurve::certify(
                spec,
                start,
                end,
                |k| table.get(k).cloned().ok_or(crate::SurfaceMiss::Stale),
                crate::ReachBounds::exact(geom_core::test_support::fixture_lever(
                    <$t as geom_core::Real>::one(),
                )),
                band(),
                NurbsLane::certified(),
            )
            .map(|_| ())
        }
    };
}
edge_at!(edge_f64, f64);
edge_at!(edge_interval, Interval);

/// Every door's reading at every place, the misreads gathered so each
/// door that misreads is named.
// bounds: certify-half — 2026-12-03 (PR 8100), the certify half: a test row's generic caller of
// PcurveCache::recertify, which restates the half's clause; it reads no bracket
fn every_door_reads_the_wall<T: geom_core::Certifies + geom_core::CertifiedEnclosure>(
    lanes: Lanes<T>,
) {
    let mut misread = Vec::new();
    let mut check = |door: &str, place: Place, ok: bool, got: String| {
        if !ok {
            misread.push(format!("{door} at {place:?}: {got}"));
        }
    };
    for place in [Place::On, Place::Off, Place::InBand] {
        for (door, got) in doors::<T>(place, lanes) {
            let ok = match place {
                Place::On => got.is_ok(),
                Place::Off => got
                    .as_ref()
                    .err()
                    .is_some_and(|e| read_off(e, Some(geom::SurfaceKind::Nurbs), None)),
                Place::InBand => got.as_ref().err().is_some_and(read_in_band),
            };
            check(door, place, ok, format!("{got:?}"));
        }
        let got = stated::<T>(place, lanes);
        let ok = match place {
            Place::On => got.is_ok(),
            Place::Off => got.as_ref().err().is_some_and(|e| {
                edge_read_off(
                    e,
                    Some(geom::SurfaceKind::Nurbs),
                    Some(geom::CurveKind::Line),
                )
            }),
            Place::InBand => got.as_ref().err().is_some_and(edge_read_in_band),
        };
        check("stated", place, ok, format!("{got:?}"));
    }
    assert!(
        misread.is_empty(),
        "on the wall each door certifies, off it each ends off the chart, and in band of it \
         each ends in the read's lever, at {}:\n{}",
        T::NAME,
        misread.join("\n")
    );
}

#[test]
fn every_door_reads_the_wall_at_f64() {
    every_door_reads_the_wall::<f64>(Lanes {
        fitted: FittedLane::certified(),
        edge: edge_f64,
    });
}

#[test]
fn every_door_reads_the_wall_at_interval() {
    every_door_reads_the_wall::<Interval>(Lanes {
        fitted: FittedLane::certified(),
        edge: edge_interval,
    });
}

/// **At a dual, a curve in UV with no fitted door is read first where it
/// refuses**: on the wall it refuses `FittedLaneUnsupported`, the scalar
/// certifying nothing fitted; off it, the read ends it read off (`Incidence`),
/// so `topo`'s `not_owed`, which excuses the first, never excuses an off
/// carrier.
#[test]
fn at_a_dual_an_off_carrier_ends_off_the_chart_not_at_the_fitted_door() {
    type T = geom_core::Dual64;
    let (c, b) = (<T as geom_core::Real>::from_f64, band());
    let general = |place| {
        PcurveCache::certify_stated_image(
            &super::Pcurve::General(column_curve::<T>()),
            (c(0.0), c(1.0)),
            &ruling::<T>(place),
            &ring::<T>(),
            b,
            None::<geom_core::NoLane>,
        )
        .map(|_| ())
    };
    let on = general(Place::On);
    assert!(
        matches!(on, Err(PcurveCertifyError::FittedLaneUnsupported { .. })),
        "on the wall the dual has no fitted door: {on:?}"
    );
    let off = general(Place::Off);
    assert!(
        off.as_ref()
            .err()
            .is_some_and(|e| read_off(e, Some(geom::SurfaceKind::Nurbs), None)),
        "off the wall the read ends it: {off:?}"
    );
}

/// A general row certified with no fitted lane, its ends on the carrier.
fn general_without_a_lane<T: Decide>(
    image: Arc<NurbsCurve2<T>>,
    (t0, t1): (f64, f64),
    chart: &Surface<T>,
) -> Result<(), PcurveCertifyError> {
    PcurveCache::certify_stated_image(
        &super::Pcurve::General(image),
        (T::from_f64(t0), T::from_f64(t1)),
        &ruling::<T>(Place::On),
        chart,
        band(),
        None::<geom_core::NoLane>,
    )
    .map(|_| ())
}

/// The column's image bowed off it between its ends: on the ruling at
/// `v = 0` and `v = 1`, a tenth of the chart's `u` away at the middle.
fn bowed_curve<T: Decide>() -> Arc<NurbsCurve2<T>> {
    let image = NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![
            Point2::new(0.5, 0.0),
            Point2::new(0.7, 0.5),
            Point2::new(0.5, 1.0),
        ],
        vec![1.0, 1.0, 1.0],
    )
    .unwrap();
    Arc::new(image.fixture_at(T::from_f64))
}

/// **A defective general image refuses as its defect where no fitted
/// lane is held**, and only a sound one refuses for want of the lane:
/// the mint excuses exactly the second (`topo`'s `not_owed`), so a
/// defect that took the lane's refusal would be carried silently.
fn a_defective_general_row_refuses_as_its_defect_without_a_lane<T: Decide>() {
    let name = T::NAME;
    let sound = general_without_a_lane(column_curve::<T>(), (0.0, 1.0), &ring::<T>());
    assert!(
        matches!(sound, Err(PcurveCertifyError::FittedLaneUnsupported { .. })),
        "{name}: a sound row is refused for want of the lane: {sound:?}"
    );
    let backward = general_without_a_lane(column_curve::<T>(), (1.0, 0.0), &ring::<T>());
    assert!(
        matches!(backward, Err(PcurveCertifyError::IntervalNotForward)),
        "{name}: a backward span is refused as backward: {backward:?}"
    );
    let bowed = general_without_a_lane(bowed_curve::<T>(), (0.0, 1.0), &ring::<T>());
    assert!(
        matches!(bowed, Err(PcurveCertifyError::ResidualExceeded { .. })),
        "{name}: an image off its carrier between its ends is refused at a sample: {bowed:?}"
    );
}

#[test]
fn a_defective_general_row_refuses_as_its_defect_at_a_dual() {
    a_defective_general_row_refuses_as_its_defect_without_a_lane::<geom_core::Dual64>();
}

#[test]
fn a_defective_general_row_refuses_as_its_defect_at_f64_with_the_lane_withheld() {
    a_defective_general_row_refuses_as_its_defect_without_a_lane::<f64>();
}

/// **A row re-certified for an edge longer than the row is read over the
/// edge** (`recertify`): the row certified over `t ∈ [0, 1]` holds, but
/// the edge runs to `t = 1.5`, off the bounded patch past `z = 1`, which
/// the row's certificate says nothing about.
// bounds: certify-half — 2026-12-03 (PR 8100), the certify half: a test row's generic caller of
// PcurveCache::recertify, which restates the half's clause; it reads no bracket
fn a_row_shorter_than_its_edge_is_read_over_the_edge<
    T: geom_core::Certifies + geom_core::CertifiedEnclosure,
>(
    lane: FittedLane<T>,
) {
    let (c, b) = (T::from_f64, band());
    let (wall, carrier) = (ring::<T>(), ruling::<T>(Place::On));
    let row = PcurveCache::certify(column(), c(0.0), c(1.0), &carrier, &wall, b)
        .expect("the row certifies over its own span");
    let over_row = row.recertify(&carrier, (c(0.0), c(1.0)), &wall, b, Some(lane));
    assert!(
        over_row.is_ok(),
        "over the row's own span, at {}: {over_row:?}",
        T::NAME
    );
    let over_edge = row.recertify(&carrier, (c(0.0), c(1.5)), &wall, b, Some(lane));
    assert!(
        over_edge
            .as_ref()
            .err()
            .is_some_and(|e| read_off(e, Some(geom::SurfaceKind::Nurbs), None)),
        "over the edge, past the patch, at {}: {over_edge:?}",
        T::NAME
    );
}

/// **A reversed span asked about is read, not taken as covered**
/// (`covers`): the row certified over `t ∈ [0, 1]` holds no span that runs
/// backwards, so `recertify` over `(1.5, 0)` or `(1, −0.5)`, each reaching
/// past the patch, reads the carrier there and ends it off the chart.
// bounds: certify-half — 2026-12-03 (PR 8100), the certify half: a test row's generic caller of
// PcurveCache::recertify, which restates the half's clause; it reads no bracket
fn a_reversed_edge_span_is_read<T: geom_core::Certifies + geom_core::CertifiedEnclosure>(
    lane: FittedLane<T>,
) {
    let (c, b) = (T::from_f64, band());
    let (wall, carrier) = (ring::<T>(), ruling::<T>(Place::On));
    let row = PcurveCache::certify(column(), c(0.0), c(1.0), &carrier, &wall, b)
        .expect("the row certifies over its own span");
    for (a0, a1) in [(1.5, 0.0), (1.0, -0.5)] {
        let got = row.recertify(&carrier, (c(a0), c(a1)), &wall, b, Some(lane));
        assert!(
            got.as_ref()
                .err()
                .is_some_and(|e| read_off(e, Some(geom::SurfaceKind::Nurbs), None)),
            "over the reversed span ({a0}, {a1}), past the patch, at {}: {got:?}",
            T::NAME
        );
    }
}

#[test]
fn a_reversed_edge_span_is_read_at_f64() {
    a_reversed_edge_span_is_read::<f64>(FittedLane::certified());
}

#[test]
fn a_reversed_edge_span_is_read_at_interval() {
    a_reversed_edge_span_is_read::<Interval>(FittedLane::certified());
}

#[test]
fn a_row_shorter_than_its_edge_is_read_over_the_edge_at_f64() {
    a_row_shorter_than_its_edge_is_read_over_the_edge::<f64>(FittedLane::certified());
}

#[test]
fn a_row_shorter_than_its_edge_is_read_over_the_edge_at_interval() {
    a_row_shorter_than_its_edge_is_read_over_the_edge::<Interval>(FittedLane::certified());
}

/// **A chart a few roundings wide reads without its foot**: the foot's
/// rectangle, shrunk inside the patch, is empty there, so the read takes
/// the walk alone, on the chart and off it, and never panics.
#[test]
fn a_chart_too_narrow_for_its_foot_is_walked() {
    let lo = 1.0f64;
    let hi = (0..4).fold(lo, |x, _| x.next_up());
    let net = NurbsSurface::new(
        KnotVector::clamped(vec![lo, lo, hi, hi], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
        ],
        vec![1.0; 4],
    )
    .unwrap();
    let wall = Surface::Nurbs(Arc::new(net));
    let on = crate::read_point_incidence(Point3::new(0.5, 0.5, 0.0), &wall, band());
    assert_eq!(on, Ok(()), "a point on the narrow chart");
    let off = crate::read_point_incidence(Point3::new(0.5, 0.5, 1e-3), &wall, band());
    assert!(
        off.as_ref().err().is_some_and(|e| read_off(e, None, None)),
        "a point a millimetre off it: {off:?}"
    );
}

/// **A place in the chart shows a point on, and never off**
/// ([`crate::read_point_incidence_held`]): over a wall that bows a metre, a point
/// on it reads on at its own place, at one the walk has to do without, and at one
/// past the chart's end, brought back to it. Only at its own place does the read
/// hold a distance, the net's point there being the one within the band. A point
/// off the wall reads off at every place, and one in the band is undecided there.
/// Red if a miss at the place is taken for one of the chart, or the place is read
/// past the net's domain.
#[test]
fn a_place_shows_a_point_on_and_never_off() {
    let line = |v: f64| KnotVector::clamped(vec![v, v, 1.0, 1.0], 1).unwrap();
    let net = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        line(0.0),
        [(0.0, 0.0), (0.5, 2.0), (1.0, 0.0)]
            .into_iter()
            .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
            .collect(),
        vec![1.0; 6],
    )
    .unwrap();
    let wall = Surface::Nurbs(Arc::new(net));
    let read = |p: Point3<f64>, place: Option<(f64, f64)>| {
        let place = place.map(|(u, v)| Point2::new(u, v));
        crate::read_point_incidence_held(p, &wall, place, band())
    };
    let zero = band().zero();
    // `x = u`, `z = 4u(1 − u)`: the crown at `u = ½`, an end at `u = 1`.
    let (crown, end) = (Point3::new(0.5, 0.5, 1.0), Point3::new(1.0, 0.5, 0.0));
    let held = |at: Result<Option<crate::Recorded<f64>>, _>| at.map(|r| r.is_some());
    assert_eq!(
        held(read(crown, Some((0.5, 0.5)))),
        Ok(true),
        "its own place"
    );
    assert_eq!(held(read(crown, Some((0.1, 0.5)))), Ok(false), "another");
    assert_eq!(held(read(crown, None)), Ok(false), "none");
    assert_eq!(held(read(end, Some((1.25, 0.5)))), Ok(true), "past the end");
    let raised = |p: Point3<f64>, h: f64| Point3::new(p.x, p.y, p.z + h * zero);
    for place in [Some((0.5, 0.5)), Some((0.1, 0.5)), None] {
        assert!(read(raised(crown, 0.9), place).is_ok(), "{place:?}: within");
        let undecided = read(raised(crown, 1.8), place).expect_err("in the band");
        assert!(
            matches!(
                crate::IncidenceRead::of(&undecided),
                Some(crate::IncidenceRead::Undecided(_))
            ),
            "{place:?}: {undecided:?}"
        );
        let off = read(raised(crown, 40.0), place).expect_err("past it");
        assert!(read_off(&off, None, None), "{place:?}: {off:?}");
    }
}

/// **On an analytic chart the fitted doors read the carrier first**, as
/// every closed-form door does: a curve in UV offered for a line off its
/// cylinder ends read off (`Incidence`), not the lane's refusal of an analytic
/// chart (`ImageMismatch`), which a line on it still takes.
#[test]
fn an_analytic_chart_reads_the_carrier_before_the_fitted_lane() {
    let b = band();
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let line = |r: f64| {
        Curve3::line(
            Point3::new(r, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        )
    };
    let general = |r| {
        PcurveCache::admit_fit(
            std::sync::Arc::unwrap_or_clone(column_curve::<f64>()),
            0.0,
            1.0,
            &line(r),
            &cylinder,
            b,
            FittedLane::certified(),
        )
        .map(|_| ())
    };
    let on = general(1.0);
    assert!(
        matches!(on, Err(PcurveCertifyError::ImageMismatch { .. })),
        "a line on the cylinder takes the lane's refusal: {on:?}"
    );
    let off = general(1.0 + 1e-3);
    assert!(
        off.as_ref()
            .err()
            .is_some_and(|e| read_off(e, Some(geom::SurfaceKind::Cylinder), None)),
        "a line off the cylinder ends off the chart: {off:?}"
    );
}

fn read_off(
    e: &crate::PcurveCertifyError,
    chart: Option<geom::SurfaceKind>,
    carrier: Option<geom::CurveKind>,
) -> bool {
    let crate::PcurveCertifyError::Incidence(r) = e else {
        return false;
    };
    matches!(r.read(), crate::IncidenceRead::Off(_)) && kinds_are(r.kinds(), chart, carrier)
}

fn read_in_band(e: &crate::PcurveCertifyError) -> bool {
    matches!(
        crate::IncidenceRead::of(e),
        Some(crate::IncidenceRead::Undecided(_))
    )
}

fn edge_read_off(
    e: &crate::CertifyError,
    chart: Option<geom::SurfaceKind>,
    carrier: Option<geom::CurveKind>,
) -> bool {
    let crate::CertifyError::Incidence(r) = e else {
        return false;
    };
    matches!(r.read(), crate::IncidenceRead::Off(_)) && kinds_are(r.kinds(), chart, carrier)
}

fn edge_read_in_band(e: &crate::CertifyError) -> bool {
    matches!(e.incidence_read(), Some(crate::IncidenceRead::Undecided(_)))
}

fn kinds_are(
    kinds: Option<(geom::SurfaceKind, geom::CurveKind)>,
    chart: Option<geom::SurfaceKind>,
    carrier: Option<geom::CurveKind>,
) -> bool {
    kinds.is_some_and(|(c, k)| chart.is_none_or(|x| x == c) && carrier.is_none_or(|x| x == k))
}

/// **What a row door refuses at a dual, against what its base refuses**
/// (review of PR 9108, DUAL-DESIGN DL3: "every finding a base-scalar
/// build makes at a door is made in the same build, at that door or at
/// the finish that repeats it, or the door refuses at a dual"). Each row
/// builds the same door call at `f64` and at `Dual64` and asks that the
/// dual refuses where the base does. Green on the merge base f44fabb512;
/// red on 44bf3aeddc, where the closed-form door's checks, the
/// incidence read and the wrong-door refusal all run inside the
/// certify half, which a dual short-circuits.
mod a_dual_row_door_refuses_where_its_base_does {
    use super::*;

    type D = geom_core::Dual64;

    fn closed_form_door<T: Decide>(
        image: Pcurve<T>,
        place: Place,
    ) -> Result<(), PcurveCertifyError> {
        let c = T::from_f64;
        PcurveCache::certify(
            image,
            c(0.0),
            c(1.0),
            &ruling::<T>(place),
            &ring::<T>(),
            band(),
        )
        .map(|_| ())
    }

    /// A ruling a millimetre off the wall, read through the closed-form
    /// door with the column image: the base refuses; so must the dual.
    #[test]
    fn an_off_wall_column_refuses_at_the_closed_form_door_at_a_dual() {
        let base = closed_form_door::<f64>(column(), Place::Off);
        assert!(base.is_err(), "the base refuses: {base:?}");
        let dual = closed_form_door::<D>(column(), Place::Off);
        assert!(
            dual.is_err(),
            "the dual builds what its base refuses: {dual:?}"
        );
    }

    /// A general image handed to the closed-form door: the wrong door,
    /// refused at every scalar on the merge base.
    #[test]
    fn a_general_image_refuses_at_the_closed_form_door_at_a_dual() {
        let base = closed_form_door::<f64>(Pcurve::General(column_curve()), Place::On);
        assert!(
            matches!(
                base,
                Err(PcurveCertifyError::FittedGradeAtClosedFormDoor { .. })
            ),
            "the base refuses the wrong door: {base:?}"
        );
        let dual = closed_form_door::<D>(Pcurve::General(column_curve()), Place::On);
        assert!(
            matches!(
                dual,
                Err(PcurveCertifyError::FittedGradeAtClosedFormDoor { .. })
            ),
            "the dual takes a general image through the closed-form door: {dual:?}"
        );
    }

    /// A dual row restated against a carrier off the wall: the base
    /// refuses; so must the dual.
    #[test]
    fn a_row_restated_off_the_wall_refuses_at_a_dual() {
        fn restated<T: Decide>() -> Result<(), PcurveCertifyError> {
            let c = T::from_f64;
            let wall = ring::<T>();
            let row = PcurveCache::certify(
                column(),
                c(0.0),
                c(1.0),
                &ruling::<T>(Place::On),
                &wall,
                band(),
            )
            .expect("the column certifies on the wall");
            row.restated(
                &ruling::<T>(Place::Off),
                &wall,
                band(),
                None::<geom_core::NoLane>,
            )
            .map(|_| ())
        }
        let base = restated::<f64>();
        assert!(base.is_err(), "the base refuses: {base:?}");
        let dual = restated::<D>();
        assert!(
            dual.is_err(),
            "the dual restates what its base refuses: {dual:?}"
        );
    }

    /// **A pin of the fitted door's refusal**, not of the dual's checks:
    /// the general door, a ruling a millimetre off the wall, the base with
    /// its fitted door and the dual with none, end alike, read off the wall
    /// (the dual's missing door never decides first). A lane-less general
    /// image was refused at a dual before the row doors ran their checks
    /// there too, so this row does not tell the two apart.
    #[test]
    fn a_general_row_off_the_wall_is_read_off_with_its_fitted_door_or_without() {
        fn general<T: Decide>(
            lane: Option<impl crate::FittedLaneOf<T>>,
        ) -> Result<(), PcurveCertifyError> {
            let c = T::from_f64;
            PcurveCache::certify_stated_image(
                &super::Pcurve::General(column_curve::<T>()),
                (c(0.0), c(1.0)),
                &ruling::<T>(Place::Off),
                &ring::<T>(),
                band(),
                lane,
            )
            .map(|_| ())
        }
        let base = general::<f64>(Some(FittedLane::certified()));
        let dual = general::<D>(None::<geom_core::NoLane>);
        let off = |e: &Result<(), PcurveCertifyError>| {
            e.as_ref()
                .err()
                .is_some_and(|e| read_off(e, Some(geom::SurfaceKind::Nurbs), None))
        };
        assert!(off(&base), "the base refuses, read off: {base:?}");
        assert!(off(&dual), "the dual refuses as its base: {dual:?}");
    }

    /// The door a stated image's kind names, a closed-form image (the
    /// column) on a ruling off the wall: refused alike at the base and at
    /// a dual, whose checks run there.
    #[test]
    fn an_off_wall_stated_image_refuses_at_its_door_at_a_dual() {
        fn stated<T: Decide>(
            lane: Option<impl crate::FittedLaneOf<T>>,
        ) -> Result<(), PcurveCertifyError> {
            let c = T::from_f64;
            PcurveCache::certify_stated_image(
                &column::<T>(),
                (c(0.0), c(1.0)),
                &ruling::<T>(Place::Off),
                &ring::<T>(),
                band(),
                lane,
            )
            .map(|_| ())
        }
        let base = stated::<f64>(Some(FittedLane::certified()));
        let dual = stated::<D>(None::<geom_core::NoLane>);
        assert!(base.is_err(), "the base refuses: {base:?}");
        assert!(
            dual.as_ref().err().map(core::mem::discriminant)
                == base.as_ref().err().map(core::mem::discriminant),
            "the dual refuses as its base: {dual:?} against {base:?}"
        );
    }

    /// The projected door: a cylinder's ruling's projected image, read
    /// against the ruling a millimetre off the wall, refuses alike.
    #[test]
    fn an_off_wall_projected_row_refuses_at_the_projected_door_at_a_dual() {
        fn projected_door<T: Decide>(
            lane: Option<impl crate::FittedLaneOf<T>>,
        ) -> Result<(), PcurveCertifyError> {
            let c = T::from_f64;
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, Tol::witness()),
            }
            .fixture_at(geom_core::lift::Embed);
            let ruling = |r: f64| {
                let (line, _) = geom::Line::chord(
                    Point3::new(c(r), c(0.0), c(0.0)),
                    Point3::new(c(r), c(0.0), c(1.0)),
                );
                Curve3::Line(line)
            };
            let image = super::super::projected::project(
                &ruling(1.0),
                Some((c(0.0), c(1.0))),
                &wall,
                band(),
            )
            .unwrap_or_else(|e| panic!("the ruling projects at {}: {e:?}", T::NAME));
            PcurveCache::certify_projected(
                image,
                c(0.0),
                c(1.0),
                &ruling(1.001),
                &wall,
                band(),
                lane,
            )
            .map(|_| ())
        }
        let base = projected_door::<f64>(Some(FittedLane::certified()));
        let dual = projected_door::<D>(None::<geom_core::NoLane>);
        assert!(base.is_err(), "the base refuses: {base:?}");
        assert!(
            dual.as_ref().err().map(core::mem::discriminant)
                == base.as_ref().err().map(core::mem::discriminant),
            "the dual refuses as its base: {dual:?} against {base:?}"
        );
    }
}

/// **A row's support is compared by its stored numbers** (the review of
/// PR 9108, F1): two copies of one certified row whose supports differ
/// in their chart's frame `v` alone, which a frame's `Debug` does not
/// print, differ in `support`. Red under a comparison by `Debug`.
mod a_support_is_compared_by_its_numbers {
    use super::*;

    /// Two planes of one frame run back two ways (`reversed`,
    /// `reversed_as_difference`), differing in the sign of a zero of `v`
    /// alone: a frame's `Debug` does not print `v`, so the two print alike
    /// and store other numbers (the review of PR 9108's witness).
    fn planes_apart_in_v_alone() -> (geom::Surface<f64>, geom::Surface<f64>) {
        use geom_core::{Point3, RigidMotion, Vec3};
        let candidates = [
            (Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, -2.0, 1.0)),
            (Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0)),
            (Vec3::new(2.0, 1.0, 2.0), Vec3::new(1.0, 0.0, -1.0)),
        ];
        let plane = |m: RigidMotion<f64>| geom::Surface::Plane {
            frame: geom::Frame::of_motion(&m),
        };
        for (w, u) in candidates {
            let m = RigidMotion::squared(Point3::new(0.0, 0.0, 0.0), w, u);
            let (v, wv) = (m.linear().c1, m.linear().c2);
            if [wv.x, wv.y, wv.z].contains(&0.0) || ![v.x, v.y, v.z].contains(&0.0) {
                continue;
            }
            let (a, b) = (plane(m.reversed()), plane(m.reversed_as_difference()));
            assert_eq!(
                format!("{a:?}"),
                format!("{b:?}"),
                "the witness: the two planes print alike"
            );
            return (a, b);
        }
        panic!("no candidate frame has a zero in v and none in w")
    }

    #[test]
    fn a_support_whose_chart_differs_in_v_alone_is_a_difference() {
        let row = PcurveCache::certify(
            column(),
            0.0,
            1.0,
            &ruling::<f64>(Place::On),
            &ring::<f64>(),
            band(),
        )
        .expect("the column certifies on the wall");
        let (a, b) = planes_apart_in_v_alone();
        let on = |surface: geom::Surface<f64>| {
            let mut held = row.certified.clone();
            let support = held
                .support
                .as_deref()
                .expect("the column's row has a support");
            held.support = Some(Arc::new(super::super::RowSupport {
                surface,
                ..support.clone()
            }));
            PcurveCache {
                certified: held,
                ..row.clone()
            }
        };
        assert_eq!(
            on(a).stored_differences(&on(b)),
            ["support"],
            "a support apart in its chart's v alone"
        );
    }
}
