//! **A chart's frame is read as the rotation it holds, in each lane.** A
//! chart's frame is a rigid motion, so no row here builds one off its
//! convention: the rows pin a frame on a rounded unit axis at a far
//! placement, and a composed frame levered 900 m, at each scalar's mint.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{PcurveCache, PcurveCertifyError, chart_pcurve};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real, Vec3};

use crate::shared::tol::band;

/// **No hand-made defect: an f64-normalized tilted axis at a far
/// placement.** `normalize(1, 2, 3)` is unit only to rounding (`δ` a
/// few ulps), and the bare `Interval` lift of an f64 body carries that
/// datum as the chart. At `1e9` m along the axis — `sym11`'s furthest
/// placement — the axial channel's `2δ·h` is the residual, and the
/// ruling's origin is itself rounded there by about an ulp of `1e9`.
/// Each scalar's mint either images it or reads its incidence in band
/// (the box's slide that far out is wider than any band); never a
/// definite miss. The control, on each image minted: whatever its
/// certificate answers, it is never under the residual's certified lower
/// bound at `t = 0` (the f64 dense sample is itself rounding at 1e9 m).
#[test]
fn a_rounded_unit_axis_at_a_far_placement_is_never_under_its_residual() {
    let eps = geom_core::Tol::witness().eps();
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    let u_ref = axis.cross(Vec3::unit_x()).normalize();
    let radius = 1.0;
    let far = 1.0e9;
    println!(
        "axis length − 1 = {:e}, u_ref length − 1 = {:e}, tilt = {:e}",
        axis.norm() - 1.0,
        u_ref.norm() - 1.0,
        axis.dot(u_ref)
    );
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), axis, u_ref),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let ruling = Curve3::line(
        Point3::origin() + u_ref * radius + axis * far,
        geom::stated_direction(axis),
    );
    let lift = |x: f64| Interval::from_f64(x);
    let (si, ci) = (
        cyl.fixture_at(geom_core::lift::Stated(&lift)),
        ruling.fixture_at(geom_core::lift::Stated(lift)),
    );
    let by_incidence = |lane: &str, e: &PcurveCertifyError| {
        assert!(
            geom_brep::IncidenceRead::of(e).is_some_and(|read| !read.is_definite()),
            "{lane}: the mint refuses only by its incidence read in band: {e:?}"
        );
    };
    // The residual's certified lower bound at `t = 0`, at chart point `q`.
    let floor =
        |q: geom_core::Point2<Interval>| si.eval(q.x, q.y).distance(ci.eval(lift(0.0))).lo();
    let mut minted = 0;
    match chart_pcurve(&ruling, &cyl, band()) {
        Ok(pf) => {
            minted += 1;
            let q = pf.eval(0.0);
            let r = floor(geom_core::Point2::new(lift(q.x), lift(q.y)));
            let cert = PcurveCache::certify(pf, 0.0, 1.0, &ruling, &cyl, band());
            println!(
                "[rounded axis far] f64 eps {eps:e}: certify {cert:?}; residual lower bound {r:e}"
            );
            if let Ok(cache) = cert {
                let env = cache.certificate().envelope;
                assert!(
                    env >= r,
                    "UNSOUND at f64: certified envelope {env:e} under the residual's lower bound {r:e}"
                );
            }
        }
        Err(e) => by_incidence("f64", &e),
    }
    match chart_pcurve(&ci, &si, band()) {
        Ok(pi) => {
            minted += 1;
            let r = floor(pi.eval(lift(0.0)));
            let cert = PcurveCache::certify(pi, lift(0.0), lift(1.0), &ci, &si, band());
            println!(
                "[rounded axis far] interval eps {eps:e}: certify {cert:?}; residual lower bound {r:e}"
            );
            if let Ok(cache) = cert {
                let env = cache.certificate().envelope.hi();
                assert!(
                    env >= r,
                    "UNSOUND at Interval: certified envelope {env:e} under the residual's lower bound {r:e}"
                );
            }
        }
        Err(e) => by_incidence("Interval", &e),
    }
    assert!(minted > 0, "at least the f64 mint images the ruling");
}

/// **A cylinder rim 1.2 km up a composed frame's axis: the two lanes
/// never contradict, and the `f64` lane does not charge the frame.** The
/// frame is stated by its stored numbers: one of 6,000 composed or
/// carried in the review's probe (PR 9031), 10.1 u from its rotation
/// (axis 5.3 u, seam 10.1 u, `polar_distance`). The chart is a unit
/// cylinder on it at `(3, −2, 1)`, and the rim circle carries the same
/// axes 1,200 m up its axis, its farthest coordinate `794` m, in the
/// session box. At
/// `f64` the lemma reads the stored axes as
/// the rotation they hold; at `Interval` each frame is the enclosure of
/// its rotation (its inclusion). The row pins:
///
/// - the rim on the chart: the `f64` lane certifies at every ε row, at ε
///   1e-12 with an envelope of `7.1e-13`. An envelope that also charges the
///   frame's distance from its rotation at the lever passes ε there and
///   escalates (`Envelope`, measured on the tree that charged it), so the
///   row goes red at ε 1e-12 on such a tree;
/// - the same rim, then: the `Interval` lane certifies, or refuses only
///   in band, never a definite miss;
/// - the rim off the chart by ten times the escalation band: the
///   `Interval` lane reads a definite miss (its enclosure clear of 0) and
///   the `f64` lane does not certify. Where `Interval` is definite, `f64`
///   agrees.
#[test]
fn a_rim_far_up_a_composed_frames_axis_is_never_contradicted_between_lanes() {
    let tol = geom_core::Tol::witness();
    let col = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
    let linear = geom_core::Mat3::from_cols(
        col(
            -0.873_211_056_587_237_3,
            -0.038_233_867_939_806_99,
            -0.485_840_119_788_561_8,
        ),
        col(
            -0.297_567_152_057_344_46,
            -0.747_674_877_656_442_1,
            0.593_663_260_896_197_6,
        ),
        col(
            -0.385_948_494_841_324_93,
            0.662_963_384_104_873_8,
            0.641_500_826_707_129,
        ),
    );
    let axis = linear.c2;
    let at = |h: f64| {
        let m = geom_core::RigidMotion::check_rigid(&geom_core::Affine3::from_parts(
            linear,
            Vec3::new(3.0, -2.0, 1.0) + axis * h,
        ))
        .expect("the stored numbers are a rigid motion within rounding");
        geom::Frame::of_motion(&m)
    };
    let (lever, radius) = (1200.0_f64, 1.0_f64);
    let mint = 8.0 * geom_core::UNIT_ROUNDOFF;
    let (d_axis, d_seam) = geom_core::test_support::polar_distance(&at(0.0).motion());
    assert!(
        d_axis.max(d_seam) <= mint,
        "the frame within the mint invariant of its rotation: ({d_axis:e}, {d_seam:e})"
    );
    let cyl = Surface::Cylinder {
        frame: at(0.0),
        radius: geom::Radius::fixture(radius, tol),
    };
    let rim = |r: f64| Curve3::Circle(geom::Circle::new(at(lever), geom_core::Size::fixture(r)));
    let embed = geom_core::lift::Embed;
    let iv = <Interval as Real>::from_f64;
    let si = cyl.fixture_at(embed);
    let tau = core::f64::consts::TAU;
    let f64_lane = |c: &Curve3<f64>| {
        chart_pcurve(c, &cyl, band())
            .and_then(|p| PcurveCache::certify(p, 0.0, tau, c, &cyl, band()))
            .map(|cache| cache.certificate().envelope)
    };
    let interval_lane = |c: &Curve3<f64>| {
        let ci = c.fixture_at(embed);
        chart_pcurve(&ci, &si, band())
            .and_then(|p| PcurveCache::certify(p, iv(0.0), iv(tau), &ci, &si, band()))
            .map(|cache| cache.certificate().envelope.hi())
    };
    let definite = |e: &PcurveCertifyError| {
        geom_brep::IncidenceRead::of(e).is_some_and(|read| read.is_definite())
            || matches!(e, PcurveCertifyError::ResidualExceeded { .. })
    };

    let on = rim(radius);
    let envelope = f64_lane(&on)
        .unwrap_or_else(|e| panic!("the f64 lane certifies the rim on its chart: {e:?}"));
    let at_interval = interval_lane(&on);
    println!("[rim 1.2 km up] on: f64 envelope {envelope:e}; Interval {at_interval:?}");
    if let Err(e) = &at_interval {
        assert!(
            !definite(e),
            "the Interval lane refuses only in band where f64 certifies: {e:?}"
        );
    }

    let off = rim(radius + 10.0 * band().escalate());
    let (off_f64, off_interval) = (f64_lane(&off), interval_lane(&off));
    println!("[rim 1.2 km up] off: f64 {off_f64:?}; Interval {off_interval:?}");
    assert!(
        off_interval.as_ref().is_err_and(definite),
        "the Interval lane reads the rim 10·Kε off its chart as a definite miss: {off_interval:?}"
    );
    assert!(
        off_f64.is_err(),
        "where Interval is definite, the f64 lane does not certify: {off_f64:?}"
    );
}
