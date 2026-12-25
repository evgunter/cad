//! Review of PR 11061: a joint's gap on a spline chart whose stretch parts
//! over a box.
#![allow(clippy::unwrap_used)]

use super::{ChartPeriods, DescribedChart, PinMiss, decide_plain_joint};
use geom::{NurbsSurface, Surface};
use geom_brep::Pcurve;
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Interval, Point2, Point3, Real};
use std::sync::Arc;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The joint at `(0, 0)` of a bilinear net whose column `u = 1` runs `w`
/// metres along `v`, its predecessor's exit half the band's zero short in `v`.
fn joint<T: geom_core::Decide>(w: T) -> &'static str {
    let k = || Knots::from(KnotVector::unit_segment(core::num::NonZeroUsize::MIN)).fixture_at(T::from_f64);
    let (z, o) = (T::zero(), T::one());
    let control = vec![
        Point3::new(z, z, z),
        Point3::new(z, z, o),
        Point3::new(o, z, z),
        Point3::new(o, z, w),
    ];
    let surface = Surface::Nurbs(Arc::new(
        NurbsSurface::new(k(), k(), control, vec![o; 4]).unwrap(),
    ));
    let image = Pcurve::iso_line_for_tests([0.0, 0.0], [1.0, 0.0]).unwrap();
    match decide_plain_joint(
        DescribedChart::of(&surface),
        &image,
        z,
        Point2::new(z, T::from_f64(0.5e-9)),
        Point3::new(z, z, z),
        ChartPeriods::of(&surface, band()),
        band(),
    ) {
        Ok(_) => "closes",
        Err(PinMiss::Discontinuity) => "a gap, for good",
        Err(PinMiss::Escalated(cause)) if !cause.terminal_sliver => "undecided",
        Err(_) => "other",
    }
}

/// **A box says no gap for good where a member closes.**
#[test]
fn a_joint_whose_members_part_is_undecided_over_their_box() {
    assert_eq!(joint(1.0), "closes");
    assert_eq!(joint(100.0), "a gap, for good");
    assert_eq!(joint(Interval::from_bounds(1.0, 100.0)), "undecided");
}
