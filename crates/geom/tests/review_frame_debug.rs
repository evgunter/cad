//! **A frame's `Debug` does not print every number it stores** (review
//! of PR 9108, n4). `topo::copy_out`'s comparison reads a row's
//! certificate with its support by `Debug` (`PcurveCache::
//! stored_differences`, "which prints every number they store"). The
//! support holds the chart's surface, whose analytic kinds hold a
//! `Frame`, a `RigidMotion` of four stored fields (`origin`, `u`, `v`,
//! `w`). `Frame`'s `Debug` prints `origin`, `axis` (`w`) and `u_ref`
//! (`u`), never `v`, which `RigidMotion` reads as a matrix column.
//!
//! The two run-backs of one frame, `reversed` and
//! `reversed_as_difference`, differ only in the sign of a zero component
//! of `v` and `w`. Where `w` has none and `v` has one, the two frames'
//! `Debug` agree and their stored numbers do not. Red under a frame
//! `Debug` that prints `v` (the row asserts the blind spot, so it goes
//! red the day the comparison can see it).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Point3, RigidMotion, Vec3};

#[test]
fn a_plane_whose_frames_differ_in_v_alone_prints_the_same_debug() {
    let candidates = [
        (Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, -2.0, 1.0)),
        (Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0)),
        (Vec3::new(2.0, 1.0, 2.0), Vec3::new(1.0, 0.0, -1.0)),
    ];
    let mut shown = false;
    for (w, u) in candidates {
        let m = RigidMotion::squared(Point3::new(0.0, 0.0, 0.0), w, u);
        let v = m.v().get();
        let wv = m.w().get();
        if [wv.x, wv.y, wv.z].contains(&0.0) || ![v.x, v.y, v.z].contains(&0.0) {
            continue;
        }
        let plane = |m: RigidMotion<f64>| Surface::Plane {
            frame: geom::Frame::of_motion(&m),
        };
        let (a, b) = (plane(m.reversed()), plane(m.reversed_as_difference()));
        let n = geom_core::scalar_map::stored_numbers::<f64, _>;
        assert_ne!(
            n(&a),
            n(&b),
            "{w:?}, {u:?}: the two run-backs store other numbers"
        );
        assert_eq!(
            format!("{a:?}"),
            format!("{b:?}"),
            "{w:?}, {u:?}: their Debug agrees, so a comparison by Debug misses v"
        );
        shown = true;
    }
    assert!(shown, "no candidate frame has a zero in v and none in w");
}
