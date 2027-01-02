//! **A pocket cut in a cone's side takes its piece back.** The pocket's rim
//! lies on the cone as two arcs of circles and two of hyperbolas, which no
//! carrier kind holds, so they are fitted. Once the piece is back both sides of
//! the rim are one cone, and the join asks at each corner whether the circle and
//! the spline are one curve on it. A spline follows no family of the cone's
//! lines, so the corner stays.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The frustum's radius at a height, over `0..2`.
fn radius(height: f64) -> f64 {
    1.3 - 0.2 * height
}

/// The body built: valid, and of volume `want`.
fn holds(what: &str, got: Result<BooleanResult<f64>, BooleanError>, want: f64) -> AtRestBody<f64> {
    let body = match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    assert_eq!(topo::validate_geometric(&body, tol()), Ok(()), "{what}");
    let v = topo::test_support::pinned_volume(what, &body, tol());
    assert!(v.volume_pad < 1e-4, "{what}: read to {:e}", v.volume_pad);
    assert!(
        (v.volume - want).abs() <= v.volume_pad + 1e-9,
        "{what}: volume {} against {want}",
        v.volume
    );
    body
}

/// What of the frustum lies past `0.5` along one axis and between `lo` and `hi`
/// on the other, over the heights `0.6..1.4`: Simpson's rule over the height,
/// of the disc's part in closed form.
fn pocket(lo: f64, hi: f64) -> f64 {
    let over = |h: f64| {
        let r = radius(h);
        let part = |s: f64| 0.5 * (s * (r * r - s * s).sqrt() + r * r * (s / r).asin()) - 0.5 * s;
        part(hi) - part(lo)
    };
    let n = 200_u32;
    let step = 0.8 / f64::from(n);
    let inner = (1..n).map(|i| f64::from(2 + 2 * (i % 2)) * over(0.6 + f64::from(i) * step));
    (over(0.6) + over(1.4) + inner.sum::<f64>()) * step / 3.0
}

#[test]
fn a_pocket_in_a_cones_side_takes_its_piece_back() {
    let corner = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let outline = vec![
        corner(0.0, 0.0),
        corner(radius(0.0), 0.0),
        corner(radius(2.0), 2.0),
        corner(0.0, 2.0),
    ];
    let frustum = revolved_about_y(outline, Revolution::Full, tol());
    let frustum = finished("the frustum", frustum, tol());
    let whole = 2.0 * PI / 3.0 * (1.3 * 1.3 + 1.3 * 0.9 + 0.9 * 0.9);
    for (x, z, held) in [
        ((-3.0, -0.5), (-0.3, 0.25), pocket(-0.3, 0.25)),
        ((0.5, 3.0), (0.1, 0.5), pocket(0.1, 0.5)),
        ((-0.25, 0.3), (0.5, 3.0), pocket(-0.25, 0.3)),
    ] {
        let what = format!("{x:?}, {z:?}");
        let block = finished("a block", brick::<f64>(x, (0.6, 1.4), z, tol()), tol());
        let cut = topo::subtract(&frustum, &block, tol());
        let cut = holds(&what, cut, whole - held);
        let piece = holds(&what, topo::intersect(&frustum, &block, tol()), held);
        for (a, b) in [(&cut, &piece), (&piece, &cut)] {
            holds(&what, topo::union(a, b, tol()), whole);
        }
    }
}
