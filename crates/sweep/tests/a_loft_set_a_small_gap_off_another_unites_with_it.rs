//! **Two lofts whose walls run a small gap beside each other unite however
//! the pair is turned**: a square loft stands on another's cap, its corners
//! a small step from the lower one's, so a wall of each ends on the plane of
//! a cap of the other.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Tol, Vec3};
use profile::RawLoop;
use sweep::test_support::{finished, rigid_places, turn_about};
use topo::AtRestBody;

fn tol() -> Tol {
    Tol::witness()
}

/// The loft of the squares of half-widths `halves`, moved `d` in `y`, at the
/// heights `zs`, turned by 2 radians about an axis through the origin askew
/// to the world's.
fn turned_loft(halves: [f64; 3], d: f64, zs: [f64; 3]) -> AtRestBody<f64> {
    let square = |h: f64| -> sweep::Section {
        let corners = [(-h, -h + d), (h, -h + d), (h, h + d), (-h, h + d)];
        vec![RawLoop::polygon(corners.map(|(x, y)| Point2::new(x, y)))]
    };
    let places = zs.map(|z| {
        turn_about([0.0; 3], [0.3, -0.5, 0.81], 2.0) * Affine3::translation(Vec3::new(0.0, 0.0, z))
    });
    let loft = sweep::loft_body::<f64>(
        &halves.map(square),
        &rigid_places(&places, tol()),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the loft builds");
    finished("the loft", loft.body.into_body(), tol())
}

/// `body`'s volume and its half-width.
fn weighed(body: &AtRestBody<f64>) -> (f64, f64) {
    let resolution = topo::test_support::pinned_resolution(tol());
    let got = topo::mass_properties(body, tol(), resolution)
        .expect("a volume")
        .enclosure;
    (got.volume, got.volume_pad)
}

/// **A loft slid a thousandth off the one it stands on unites with it,
/// both turned together by 2 radians**, either operand first, and the union
/// holds the two volumes.
///
/// Red against: a wall's slope across a plane read on the world's axes. As
/// drawn the two unite; turned, the search for the roots of the wall's end
/// on the cap's plane, which lies on that plane, spends its cells and the
/// union refuses.
#[test]
fn a_loft_slid_off_another_unites_with_it_turned_off_the_axes() {
    let lower = turned_loft([1.0, 1.3, 1.0], 0.0, [0.0, 0.5, 1.0]);
    let upper = turned_loft([1.0, 1.2, 1.0], 1e-3, [1.0, 1.5, 2.0]);
    let [(a, pa), (b, pb)] = [&lower, &upper].map(weighed);
    for (what, first, second) in [
        ("the lower first", &lower, &upper),
        ("the upper first", &upper, &lower),
    ] {
        let one = topo::union(first, second, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let (volume, pad) = weighed(&one.body().expect("never empty").body);
        assert!(
            (volume - a - b).abs() <= pad + pa + pb + 1e-12,
            "{what}: {volume} ± {pad:e}, and the two hold {a} and {b}"
        );
    }
}
