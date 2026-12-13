//! **A height's bounded extent holds a trough in a window too small for
//! the window's own crest test**, which cancels to a few ulps of the
//! swing: on an arc-held ellipse of semi-axes `11388` and `5989` near
//! its anchor, the height along the inward normal at `t₀` from a point
//! `4.3e-9` outside has its trough at `t₀`, and over windows of
//! `1.3·w`, `w` from `2e-9` to `1e-7`, holding `t₀` off their middle,
//! the extent's lower end stays at or below the least of the height at
//! 201 parameters and at `t₀` ([`ConicPoly::extent_rounded`]). The
//! window's own test read an end for the trough on 2096 of these 6000
//! windows, past it by up to `2e-15`.

#![allow(
    clippy::expect_used,
    reason = "the fixture is a stated ellipse, which builds"
)]

use crate::curves::boxes::ArcWindow;
use crate::{Conic as _, Curve3};
use geom_core::{Point3, Size, Vec3};

#[test]
fn a_heights_bounded_extent_holds_a_trough_its_windows_test_cannot_see() {
    let s = Point3::new(243.867_409_790_033_66, -966.246_928_497_268_3, 0.125);
    let semi = (
        Size::fixture(11_387.701_322_913_905),
        Size::fixture(5_989.301_555_032_827),
    );
    let curve = Curve3::ellipse_anchored(s, Vec3::unit_z(), Vec3::unit_x(), semi)
        .expect("an anchored ellipse");
    let k = curve.conic().expect("an ellipse");
    let position = k.position();
    for i in 0..2000 {
        let t0 = -2.5e-6 + f64::from(i) * 1.0e-9;
        let d = k.derivative_at(t0);
        let normal = Vec3::new(d.y, -d.x, 0.0).normalize();
        let height = position.height(k.point_at(t0) + normal * 4.3e-9, -normal);
        for w in [2.0e-9, 1.0e-8, 1.0e-7] {
            let (lo, hi) = (t0 - 0.3 * w, t0 + w);
            let least = (0..=200)
                .map(|j| height.at(lo + (hi - lo) * f64::from(j) / 200.0))
                .fold(height.at(t0), f64::min);
            let (bound, _) = height.extent_rounded(&ArcWindow::new(lo, hi));
            assert!(
                bound.lower_end() <= least,
                "t₀ {t0:e}, w {w:e}: the extent's least {:e} past the height's {least:e}",
                bound.lower_end()
            );
        }
    }
}
