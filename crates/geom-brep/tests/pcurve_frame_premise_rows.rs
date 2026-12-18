//! **A chart's frame is read as the rotation it holds, in each lane.** A
//! chart's frame is a rigid motion, so no row here builds one off its
//! convention: the rows pin a frame on a rounded unit axis at a far
//! placement, and a composed frame levered 900 m, at each scalar's mint.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{PcurveCache, PcurveCertifyError, chart_pcurve};
use geom_core::{Bounds, Interval, Point3, Real, Vec3};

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
        cyl.map_scalar(geom_core::lift::Stated(&lift)),
        ruling.map_scalar(geom_core::lift::Stated(lift)),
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

/// A xorshift draw, the reviewer's probe's (PR 9031), so the row below
/// reads the frame that probe found.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        #[allow(clippy::cast_precision_loss)]
        let x = (self.0 >> 11) as f64 / (1u64 << 53) as f64;
        x
    }

    fn unit(&mut self) -> geom_core::UnitVec3<f64> {
        loop {
            let v = Vec3::new(self.next() - 0.5, self.next() - 0.5, self.next() - 0.5);
            if v.norm() > 0.05 {
                return geom_core::UnitVec3::new(v, "premise_draw_axis", band()).unwrap();
            }
        }
    }

    fn turn(&mut self) -> geom_core::RigidMotion<f64> {
        let a = self.unit();
        geom_core::RigidMotion::rotation(a, 6.0 * self.next()).unwrap()
    }
}

/// **A cylinder rim 900 m up a composed frame's axis: the two lanes
/// never contradict.** The frame is the fourteenth farthest from its
/// rotation of 6,000 composed or carried (the reviewer's probe, PR 9031,
/// case 100158), stored on the cylinder and, moved 900 m up its axis, on
/// the rim circle. At `f64` the lemma reads the stored axes as the
/// rotation they hold, so its envelope does not carry the axis's
/// distance from that rotation times the 900 m it acts over: the probe's
/// 50-digit oracle puts the truth at `1.9e-13` m against an envelope of
/// `1.5e-15`. At `Interval` the chart and the carrier are lifted through
/// `map_scalar`, each the enclosure of its rotation, so that distance is
/// inside its incidence read. The row pins:
///
/// - each frame stands within the mint invariant's 32 u of its rotation;
/// - the `f64` lane certifies;
/// - the `Interval` lane certifies, or refuses only in band (its
///   incidence read undecided, or an escalation), never as a definite
///   miss: at ε 1e-12 and below the enclosure, `[0, 3.2e-12]` m, is in
///   band.
#[test]
fn a_rim_far_up_a_composed_frames_axis_is_never_contradicted_between_lanes() {
    use geom_core::test_support::polar_distance;
    let tol = geom_core::Tol::witness();
    let mut draw = Draw(0x9031_c0de_5eed_0002);
    let mut pool: Vec<(f64, geom_core::RigidMotion<f64>)> = (0..6000)
        .map(|i| {
            let m = if i % 2 == 0 {
                (0..8).fold(geom_core::RigidMotion::<f64>::world(), |m, _| {
                    draw.turn().compose(m).unwrap()
                })
            } else {
                geom::Frame::new(Point3::origin(), draw.unit().get(), draw.unit().get())
                    .motion()
                    .carried_by(draw.turn())
            };
            let (d_axis, d_seam) = polar_distance(&m);
            (d_axis.max(d_seam), m)
        })
        .collect();
    pool.sort_by(|a, b| b.0.total_cmp(&a.0));
    let motion = pool[13].1;
    let (lever, radius) = (900.0_f64, 1.0_f64);
    let origin = Point3::new(3.0, -2.0, 1.0);
    let chart_motion = motion.with_origin(origin);
    let rim_motion =
        chart_motion.with_origin(origin + geom::Frame::of_motion(&chart_motion).axis() * lever);
    let mint = 32.0 * geom_core::UNIT_ROUNDOFF;
    for m in [&chart_motion, &rim_motion] {
        let (d_axis, d_seam) = polar_distance(m);
        assert!(
            d_axis.max(d_seam) <= mint,
            "a frame within the mint invariant of its rotation: ({d_axis:e}, {d_seam:e})"
        );
    }
    let cyl = Surface::Cylinder {
        frame: geom::Frame::of_motion(&chart_motion),
        radius: geom::Radius::fixture(radius, tol),
    };
    let rim = Curve3::Circle(geom::Circle::new(
        geom::Frame::of_motion(&rim_motion),
        geom_core::Size::fixture(radius),
    ));
    let embed = geom_core::lift::Embed;
    let iv = <Interval as Real>::from_f64;
    let (si, ci) = (cyl.map_scalar(embed), rim.map_scalar(embed));
    let tau = core::f64::consts::TAU;
    let envelope = chart_pcurve(&rim, &cyl, band())
        .and_then(|p| PcurveCache::certify(p, 0.0, tau, &rim, &cyl, band()))
        .map(|c| c.certificate().envelope)
        .unwrap_or_else(|e| panic!("the f64 lane certifies the rim: {e:?}"));
    let at_interval = chart_pcurve(&ci, &si, band())
        .and_then(|p| PcurveCache::certify(p, iv(0.0), iv(tau), &ci, &si, band()));
    println!(
        "[rim 900 m up] f64 envelope {envelope:e}; Interval {:?}",
        at_interval.as_ref().map(|c| c.certificate().envelope.hi())
    );
    if let Err(e) = &at_interval {
        assert!(
            geom_brep::IncidenceRead::of(e).is_some_and(|read| !read.is_definite())
                || matches!(e, PcurveCertifyError::Escalated { .. }),
            "the Interval lane refuses only in band where f64 certifies: {e:?}"
        );
    }
}
