//! What the edge door's mint reads at a dual on a chart image it derives
//! and on one the spec states.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::FRAC_PI_2;

use geom::{Curve3, Surface};
use geom_brep::{
    CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, SurfaceKey, chart_pcurve_over,
};
use geom_core::{Decide, Dual64, Interval, Point3, Real, Vec3};
use slotmap::SlotMap;

use crate::shared::tol::band;

fn cylinder_z<T: Real>() -> Surface<T> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
    }
}

/// The unit circle about the z axis through `(cx, 0, 0)`: the
/// cylinder's rim at `cx = 0`, off the wall elsewhere.
fn rim<T: Real>(cx: f64) -> Curve3<T> {
    Curve3::circle(
        Point3::new(T::from_f64(cx), T::zero(), T::zero()),
        Vec3::unit_z(),
        geom_core::Size::fixture(T::one()),
        Vec3::unit_x(),
    )
}

/// The edge door on the quarter of `rim(cx)` under a `Chart`
/// description on the unit cylinder: derived, or stating the image of
/// the rim that is on the wall.
fn attach<T: Decide>(cx: f64, stated: bool) -> Result<(), CertifyError> {
    let mut arena: SlotMap<SurfaceKey, Surface<T>> = SlotMap::with_key();
    let k = arena.insert(cylinder_z::<T>());
    let (t0, t1) = (T::zero(), T::from_f64(FRAC_PI_2));
    let carrier = rim::<T>(cx);
    let description = if stated {
        let image = chart_pcurve_over(&rim::<T>(0.0), t0, t1, &cylinder_z(), band())
            .expect("the rim's image");
        EdgeDescriptionSpec::chart_image(k, image)
    } else {
        EdgeDescriptionSpec::chart(k)
    };
    let spec = EdgeCurveSpec {
        description,
        carrier: geom_brep::StatedCurve::new(carrier.clone()),
        param_start: t0,
        param_end: t1,
    };
    EdgeCurve::attach(
        spec,
        carrier.eval(t0),
        carrier.eval(t1),
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(T::one())),
        band(),
        None,
        &[],
    )
    .map(drop)
}

fn kind(got: &Result<(), CertifyError>) -> String {
    match got {
        Ok(()) => "Ok".into(),
        Err(e) => format!("{e:?}").chars().take(60).collect(),
    }
}

/// **A dual's mint reads the closed-form incidence test on a chart
/// image it derives, and no read on one the spec states.** A quarter
/// circle half a metre off the unit cylinder: under a derived image
/// every scalar refuses `Incidence` (the mint's, `derive_class_zero`'s
/// `incident_as`, a dual included); under a stated image a certifying
/// scalar refuses `Incidence` (the certify half's read, after the pins)
/// and a dual attaches. Red under a mint that reads the stated image.
///
/// The dual's half pins today's shape (geom-core DL5.3: a dual runs no
/// certify half). Whether a dual's edge door runs checks 3–6 on its value
/// channel, or a finish repeats them, is BOXFINISH's design row
/// (`work/dualfinish/a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six.md`);
/// a ruling there that the dual refuses inverts the stated case's dual
/// assertion, and that inversion is the ruling's, not a regression.
#[test]
fn a_duals_mint_reads_incidence_on_a_derived_chart_image_and_not_on_a_stated_one() {
    let incidence = |got: Result<(), CertifyError>| matches!(got, Err(CertifyError::Incidence(_)));
    assert!(incidence(attach::<f64>(0.5, false)), "f64, derived");
    assert!(
        incidence(attach::<Dual64>(0.5, false)),
        "dual, derived: the mint reads incidence"
    );
    assert!(incidence(attach::<f64>(0.5, true)), "f64, stated");
    assert!(incidence(attach::<Interval>(0.5, true)), "interval, stated");
    assert_eq!(
        kind(&attach::<Dual64>(0.5, true)),
        "Ok",
        "dual, stated: nothing reads the carrier"
    );
    for stated in [false, true] {
        assert_eq!(kind(&attach::<f64>(0.0, stated)), "Ok");
        assert_eq!(kind(&attach::<Dual64>(0.0, stated)), "Ok");
    }
}
