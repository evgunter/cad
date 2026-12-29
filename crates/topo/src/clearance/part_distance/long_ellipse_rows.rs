//! **A short piece of a very long ellipse** ([`super::about_its_middle`]): its
//! box is about as wide as the piece is long, wherever on the arc the ellipse
//! is held.

use geom::Curve3;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Vec3};

use super::{Stretch, farthest_from_vertex};

/// The ellipse of half-axes `a` along `z` and 1 along `y`, held at the point
/// `1/√a` before its tip, half a unit under it, over a box that moves it by
/// `wide` either way; and the parameter of the tip.
fn long_ellipse(a: f64, wide: f64) -> (Curve3<Interval>, f64) {
    let iv = |x: f64| Interval::from_bounds(x - wide, x + wide);
    let exact = |x: f64| Interval::from_bounds(x, x);
    let (sin, cos) = (-1.0 / a.sqrt()).sin_cos();
    let frame = geom::Frame::new(
        Point3::new(iv(1.0), iv(0.0), iv(0.5)),
        Vec3::new(exact(-1.0), exact(0.0), exact(0.0)),
        Vec3::new(exact(0.0), exact(0.0), exact(1.0)),
    );
    let size = |x: f64| geom_core::Size::fixture(exact(x));
    let held = geom::Ellipse::anchored_at(frame, (size(a), size(1.0)), (exact(cos), exact(sin)));
    (Curve3::Ellipse(held), 1.0 / a.sqrt())
}

/// **The first `1e-8` past the tip is held within `1.1e-8` of the tip, and not
/// of a point `2e-9` before it**, at half-axes `1e4`, `1e5` and `1e6`, still and
/// over a box a hundredth of the piece wide: the farthest point of the piece
/// stands `1e-8` from the one and `1.2e-8` from the other. And the piece's box
/// holds each of its points.
///
/// Red where the piece is read by its form over the range alone, whose box is
/// `√a` times too tall; or if the middle's reach is read short of the piece's
/// ends.
#[test]
fn a_short_piece_of_a_long_ellipse_is_as_near_as_it_is_long() {
    let (long, level) = (1e-8, 1.1e-8);
    for a in [1e4, 1e5, 1e6] {
        for wide in [0.0, 1e-10] {
            let (carrier, tip) = long_ellipse(a, wide);
            let span = (tip, tip + long);
            let s = Stretch::of(&carrier, span).unwrap();
            let at = |t: f64| carrier.eval(Interval::from_bounds(t, t));
            let far = |v: &Point3<Interval>| farthest_from_vertex(v, &s);
            assert!(
                far(&at(tip)) <= level,
                "{a:e}, {wide:e}: {:e}",
                far(&at(tip))
            );
            let before = at(tip - 0.2 * long);
            assert!(far(&before) > level, "{a:e}, {wide:e}: {:e}", far(&before));
            for k in 0..=32 {
                let p = at(span.0 + (span.1 - span.0) * f64::from(k) / 32.0);
                for (p, held) in [(p.x, s.enc.x), (p.y, s.enc.y), (p.z, s.enc.z)] {
                    assert!(
                        held.lo() <= p.hi() && p.lo() <= held.hi(),
                        "{a:e}, {wide:e}: place {k}, {p:?} in {held:?}"
                    );
                }
            }
        }
    }
}
