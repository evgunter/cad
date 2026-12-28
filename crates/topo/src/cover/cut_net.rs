//! **A spline wall's cover, drawn in**: the control net of the wall with
//! every knot span cut, whose hull holds the wall and stands much nearer it
//! than the wall's own net does. A wall bulged toward
//! a plane stands nearer it than its net, by centimetres on a round
//! barrel of a metre, so the net's own hull crosses planes the wall is
//! clear of. [`super::face_cover_toward`] meets it into the cover.

use geom::NurbsSurface;
use geom::cover::Cover;
use geom_core::spline::algebra::split_points;
use geom_core::spline::plan_inputs::refine_in_place;
use geom_core::spline::{Knots, SpanLocate};
use geom_core::{Point3, Real};

/// How many pieces each knot span is cut into, each way.
// work-bound: unspendable — it always runs in full; the number is how near the wall the cover stands
const PIECES: usize = 8;

/// A homogeneous control point, the weight last.
type Control<T> = [T; 4];

/// The step from a cut's parameter, a place the code chose, to the
/// scalar.
fn cut_at<T: Real>(u: f64) -> T {
    T::from_place(u)
}

/// The parameters that cut every span of `knots` into [`PIECES`].
fn cuts<T: SpanLocate>(knots: &Knots<T>) -> Vec<f64> {
    let breaks: Vec<f64> = knots.breakpoints().map(T::value_channel).collect();
    breaks
        .windows(2)
        .flat_map(|span| split_points(span[0], span[1], PIECES))
        .collect()
}

/// `row` with every span of `knots` cut; none for knots wider than a
/// point.
fn cut<T: SpanLocate>(knots: &Knots<T>, row: &[Control<T>], at: &[f64]) -> Option<Vec<Control<T>>> {
    let step = |x: Control<T>, y: Control<T>, t: T| {
        core::array::from_fn(|c| T::homogeneous_step(x[c], y[c], t))
    };
    refine_in_place(knots, row, at, &cut_at, step).ok()?
}

/// **The hull of `wall`'s net with every span cut**: it holds the wall,
/// each point of which is a positive blend of the cut net's. None where
/// a weight is not shown positive, a knot is wider than a point, or a
/// coordinate is no number.
pub(super) fn cut_net<T: SpanLocate>(wall: &NurbsSurface<T>) -> Option<Cover<T>> {
    let (ku, kv) = (wall.knot_values_u(), wall.knot_values_v());
    let (_, nv) = wall.control_counts();
    let net: Vec<Control<T>> = wall
        .control()
        .iter()
        .zip(wall.held_weights())
        .map(|(p, &w)| [p.x * w, p.y * w, p.z * w, w])
        .collect();
    let at = cuts(kv);
    let rows: Vec<Vec<Control<T>>> = net
        .chunks(nv)
        .map(|row| cut(kv, row, &at))
        .collect::<Option<_>>()?;
    let at = cuts(ku);
    let mut points = Vec::new();
    for j in 0..rows.first()?.len() {
        let column: Vec<Control<T>> = rows.iter().map(|row| row[j]).collect();
        for [x, y, z, w] in cut(ku, &column, &at)? {
            if !w.structure_positive() {
                return None;
            }
            points.push(Point3::new(x / w, y / w, z / w));
        }
    }
    Cover::net(points)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::Arc;

    use geom::Surface;
    use geom_core::scalar_map::Included as _;
    use geom_core::spline::KnotVector;
    use geom_core::{Interval, Vec3};

    use super::*;

    /// A round barrel's quarter: circles of radius 1, 1.4 and 1 at heights
    /// 0, 1 and 2, blended on two spans.
    fn barrel() -> NurbsSurface<f64> {
        let (half, heights) = (0.5_f64.sqrt(), [0.0, 0.5, 1.5, 2.0]);
        let mut points = Vec::new();
        for (r, z) in [1.0, 1.4, 1.4, 1.0].into_iter().zip(heights) {
            points.extend([(r, 0.0), (r, r), (0.0, r)].map(|(x, y)| Point3::new(x, y, z)));
        }
        let u = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let v = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        NurbsSurface::new(u, v, points, [1.0, half, 1.0].repeat(4)).unwrap()
    }

    /// **The cut net holds the wall and hugs it**: along every direction
    /// tried its support is no less than the wall's own farthest station,
    /// and stands off it by a sixtieth of what the wall's own net does, or less.
    #[test]
    fn the_cut_net_holds_the_wall_and_stands_nearer_it_than_its_net() {
        let wall = barrel();
        let own = Surface::Nurbs(Arc::new(wall.clone())).cover().unwrap();
        let cut = cut_net(&wall).unwrap();
        let held: NurbsSurface<Interval> = wall.included();
        let certified = cut_net(&held).unwrap();
        let s = 0.5_f64.sqrt();
        for d in [
            Vec3::new(s, s, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.6, 0.48, 0.64),
        ] {
            let mut far = f64::NEG_INFINITY;
            for i in 0..=64_u32 {
                for j in 0..=64_u32 {
                    let p = wall.eval(f64::from(i) / 64.0, f64::from(j) / 64.0);
                    far = far.max((p - Point3::origin()).dot(d));
                }
            }
            let (plain, tight) = (own.support(d), cut.support(d));
            let rounding = 1e-14;
            assert!(tight >= far - rounding, "{d:?}: {tight} under {far}");
            assert!(tight <= plain + rounding, "{d:?}: {tight} past {plain}");
            assert!(
                tight - far <= (plain - far) / 60.0 + rounding,
                "{d:?}: {far}, {tight}, {plain}"
            );
            let at_interval = certified.support(d.included());
            assert!(
                geom_core::interval::certified_hi(at_interval) >= far,
                "{d:?}"
            );
        }
    }
}
