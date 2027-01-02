//! **A rod standing in a thicker one that it touches along a ruling**, the ends
//! flush and the seams of each turned: a wall of one that comes nowhere near the
//! ruling is a wall of a carrier that touches the other all the same.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom_core::{Point2, Tol};
use sweep::test_support::prism_at;
use topo::test_support::{brick, finished, resolution};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// A rod of radius `r` about `(0.75, y)` from `z = 1`, `h` tall, its wall in
/// `walls` equal arcs from the angle `seam`.
fn rod(y: f64, r: f64, h: f64, (walls, seam): (u32, f64)) -> AtRestBody<f64> {
    let bulge = (PI / (2.0 * f64::from(walls))).tan();
    let corner = |i: u32| {
        let at = seam + TAU * f64::from(i) / f64::from(walls);
        (Point2::new(0.75 + r * at.cos(), y + r * at.sin()), bulge)
    };
    let raw = prism_at((0..walls).map(corner).collect(), 1.0, h, tol());
    finished("rod", raw, tol())
}

/// The result's volume, and that the check of a body at rest passes it.
fn measured(what: &str, got: Result<BooleanResult<f64>, BooleanError>) -> (f64, BooleanBody<f64>) {
    let Ok(BooleanResult::Body(got)) = got else {
        panic!("{what}: {:?}", got.err());
    };
    let checked = got.body.validate_pseudomanifold(got.contacts(), tol());
    assert!(checked.is_ok(), "{what}: {checked:?}");
    let volume = topo::mass_properties(&got.body, tol(), resolution(1e-6)).unwrap();
    (volume.enclosure.volume, got)
}

/// **The two unite and meet at every turn of their seams**, and a slot cut
/// across the ruling out of the union takes what it holds of the thicker rod.
/// Red where two walls that no direction parts are glued though the ruling lies
/// off one of them: the ops refuse `CurvedPierceUnsupported`.
#[test]
fn a_rod_flush_in_a_rod_that_it_touches_builds_at_every_seam() {
    let slot = finished(
        "slot",
        brick::<f64>((0.65, 0.85), (0.4, 0.6), (1.1, 1.4), tol()),
        tol(),
    );
    // The slot's part in the thick rod: above its lowest arc, 0.3 tall.
    let under = |x: f64| 0.5 * (x * (0.5625 - x * x).sqrt() + 0.5625 * (x / 0.75).asin());
    let cut = 0.3 * (0.2 * (0.6 - 1.25) + 2.0 * under(0.1));
    for (thick, thin) in [
        ((3, 0.645_598_383_417_526_1), (2, 0.102_649_509_062_665_79)),
        ((3, 0.570_836_822_208_638_6), (4, 0.450_305_832_867_874_23)),
        ((4, 0.178_806_997_551_418_24), (2, 1.418_744_043_379_441_2)),
    ] {
        let (a, b) = (rod(1.25, 0.75, 0.5, thick), rod(0.75, 0.25, 0.25, thin));
        for (x, y, order) in [(&a, &b, "thick first"), (&b, &a, "thin first")] {
            let what = format!("{thick:?} {thin:?} {order}");
            let (volume, united) = measured(&what, topo::union(x, y, tol()));
            assert!((volume - 0.281_25 * PI).abs() < 1e-5, "{what}: {volume}");
            let (volume, _) = measured(&what, topo::intersect(x, y, tol()));
            assert!((volume - 0.015_625 * PI).abs() < 1e-5, "{what}: {volume}");
            let (volume, _) = measured(&what, topo::subtract(&united.body, &slot, tol()));
            let left = 0.281_25 * PI - cut;
            assert!((volume - left).abs() < 1e-5, "{what}: {volume} for {left}");
        }
    }
}
