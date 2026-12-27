//! **The point that a plane or a line is stored at, brought into the
//! session box** (`crates/geom-core/README.md`, "Where a carrier is held").
//! Any of a carrier's points would serve, so the one it came with is kept
//! where the box holds it. Otherwise it moves along the carrier to the
//! carrier's point nearest the origin, of those the box holds.
//!
//! The choice reads the carrier alone, never where its edges or faces
//! stand: a STEP file prints the stored point, and one computed from a
//! printed vertex would move by a rounding at each round trip. The box is
//! one box at every ε, so the point is too.
//!
//! The new point is computed exactly from the point and direction given
//! here and rounded once, each coordinate to the nearest `f64`: at `f64`
//! the rounding of the products would take a carrier stated 1,000 km off
//! with it by 1e-10 m. What was rounded before it came here is not undone.
//! A file's direction that is not unit is scaled to one first, and at
//! 1,000 km that alone moves a plane by up to 7e-11 m.

use crate::exact::{Dyadic, dot};
use crate::tolerance::SESSION_BOX_EXTENT;
use crate::{Point3, Vec3};

/// Whether the session box holds `p`.
fn in_the_box(p: Point3<f64>) -> bool {
    [p.x, p.y, p.z]
        .iter()
        .all(|c| c.abs() <= SESSION_BOX_EXTENT)
}

/// The exact values of `v`; `None` where one is no finite number.
fn exact(v: [f64; 3]) -> Option<[Dyadic; 3]> {
    let [x, y, z] = v.map(Dyadic::of);
    Some([x?, y?, z?])
}

/// `num / den` (`den` positive), to the nearest `f64`.
fn nearest(num: &Dyadic, den: &Dyadic) -> Option<f64> {
    let (lo, hi) = Dyadic::ratio_bounds(num, den)?;
    let twice = num.plus(num);
    let middle = Dyadic::of(lo)?.plus(&Dyadic::of(hi)?).times(den);
    Some(if twice < middle { lo } else { hi })
}

/// **The stored point of the line through `at` along `along`**: `at` where
/// the box holds it; otherwise the line's point nearest the origin, of those
/// the box holds. `at` too where there is no such point: the line passes the
/// box by, a number is not finite, or `along` is zero.
#[must_use]
pub fn of_line(at: Point3<f64>, along: Vec3<f64>) -> Point3<f64> {
    if in_the_box(at) {
        return at;
    }
    line_point([at.x, at.y, at.z], [along.x, along.y, along.z]).unwrap_or(at)
}

/// [`of_line`] for a point outside the box; `None` where it answers `at`.
fn line_point(at: [f64; 3], along: [f64; 3]) -> Option<Point3<f64>> {
    let (o, d) = (exact(at)?, exact(along)?);
    let e = Dyadic::of(SESSION_BOX_EXTENT)?;
    // A parameter of the line is a ratio, its denominator positive. The
    // origin's foot, then the faces of the box: the point nearest the
    // origin is the foot where the box holds it, and otherwise the end of
    // the line's run in the box that is nearer the foot.
    let foot = (dot(&o, &d).negated(), dot(&d, &d));
    if foot.1.is_zero() {
        return None;
    }
    let mut run: Option<[(Dyadic, Dyadic); 2]> = None;
    let less = |a: &(Dyadic, Dyadic), b: &(Dyadic, Dyadic)| a.0.times(&b.1) < b.0.times(&a.1);
    for (o, d) in o.iter().zip(&d) {
        if d.is_zero() {
            if o.abs() > e {
                return None;
            }
            continue;
        }
        let falling = *d < Dyadic::zero();
        let reaches = |face: &Dyadic| {
            let gap = face.minus(o);
            (if falling { gap.negated() } else { gap }, d.abs())
        };
        let (low, high) = (reaches(&e.negated()), reaches(&e));
        let (enters, leaves) = if falling { (high, low) } else { (low, high) };
        run = Some(match run {
            None => [enters, leaves],
            Some([first, last]) => [
                if less(&first, &enters) { enters } else { first },
                if less(&leaves, &last) { leaves } else { last },
            ],
        });
    }
    let [first, last] = run?;
    if less(&last, &first) {
        return None;
    }
    let (t, over) = if less(&foot, &first) {
        first
    } else if less(&last, &foot) {
        last
    } else {
        foot
    };
    let coordinate = |i: usize| nearest(&o[i].times(&over).plus(&t.times(&d[i])), &over);
    Some(Point3::new(coordinate(0)?, coordinate(1)?, coordinate(2)?))
}

/// **The stored point of the plane through `at` square to `normal`**: `at`
/// where the box holds it; otherwise the plane's point nearest the origin,
/// of those the box holds. `at` too where there is no such point: the plane
/// passes the box by, a number is not finite, or `normal` is zero.
#[must_use]
pub fn of_plane(at: Point3<f64>, normal: Vec3<f64>) -> Point3<f64> {
    if in_the_box(at) {
        return at;
    }
    plane_point([at.x, at.y, at.z], [normal.x, normal.y, normal.z]).unwrap_or(at)
}

/// [`of_plane`] for a point outside the box; `None` where it answers `at`.
///
/// The point is `λ·n` with each coordinate kept within the box, for the one
/// `λ` that puts it on the plane. As `λ` grows from zero the coordinates
/// reach the box's faces in the order of the normal's components, greatest
/// first, so the faces it stands on are the first few of them.
fn plane_point(at: [f64; 3], normal: [f64; 3]) -> Option<Point3<f64>> {
    let (o, n) = (exact(at)?, exact(normal)?);
    let e = Dyadic::of(SESSION_BOX_EXTENT)?;
    // The plane is `n·p = c`; below it is taken on `n`'s own side, `c ≥ 0`.
    let c = dot(&n, &o);
    let behind = c < Dyadic::zero();
    let mut order = [0, 1, 2];
    order.sort_by_key(|&i| std::cmp::Reverse(n[i].abs()));
    let mut left = c.abs();
    for on_faces in 0..3 {
        let free = &order[on_faces..];
        let square = free
            .iter()
            .fold(Dyadic::zero(), |sum, &i| sum.plus(&n[i].times(&n[i])));
        if square.is_zero() {
            return None;
        }
        // `λ = left / square`, and the greatest free coordinate is the
        // first to pass the box.
        let greatest = n[order[on_faces]].abs();
        if left.times(&greatest) <= e.times(&square) {
            let coordinate = |i: usize| {
                let along = if behind { n[i].negated() } else { n[i].clone() };
                if free.contains(&i) {
                    nearest(&left.times(&along), &square)
                } else if along < Dyadic::zero() {
                    Some(-SESSION_BOX_EXTENT)
                } else {
                    Some(SESSION_BOX_EXTENT)
                }
            };
            return Some(Point3::new(coordinate(0)?, coordinate(1)?, coordinate(2)?));
        }
        left = left.minus(&greatest.times(&e));
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::*;
    use crate::exact::sub;

    const E: f64 = SESSION_BOX_EXTENT;

    fn p(v: [f64; 3]) -> Point3<f64> {
        Point3::new(v[0], v[1], v[2])
    }

    fn v(v: [f64; 3]) -> Vec3<f64> {
        Vec3::new(v[0], v[1], v[2])
    }

    fn bits(p: Point3<f64>) -> [u64; 3] {
        [p.x, p.y, p.z].map(f64::to_bits)
    }

    /// How far `q` stands off the plane, exactly but for the last division.
    fn off_plane(q: Point3<f64>, at: [f64; 3], n: [f64; 3]) -> f64 {
        let (q, at, n) = (exact([q.x, q.y, q.z]), exact(at), exact(n));
        let (q, at, n) = (q.unwrap(), at.unwrap(), n.unwrap());
        dot(&n, &sub(&q, &at)).magnitude_above() / dot(&n, &n).magnitude_above().sqrt()
    }

    /// **A plane is held where its own point is while the box holds that,
    /// and otherwise at its point nearest the origin of those in the box**:
    /// its foot, a point of a face, or a point of an edge of the box. One
    /// that passes the box by is held as stated. *Breaks if* a point in the
    /// box moves, or the foot is taken where the box does not hold it.
    #[test]
    fn a_plane_is_held_at_its_nearest_point_in_the_box() {
        for (at, n) in [
            ([1.0, 2.0, 3.0], [0.3, -0.4, 0.5]),
            ([E, -E, E], [0.0, 0.0, 1.0]),
            // 1,000 m along each axis is the corner, and this is past it.
            ([3001.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
            ([0.0, 0.0, 1001.0], [0.0, 0.0, 1.0]),
        ] {
            assert_eq!(
                bits(of_plane(p(at), v(n))),
                bits(p(at)),
                "as stated: {at:?}"
            );
        }
        for (at, n, want) in [
            ([5e6, 0.0, 3.0], [0.0, 0.0, 1.0], [0.0, 0.0, 3.0]),
            ([5e6, 0.0, -3.0], [0.0, 0.0, -2.0], [0.0, 0.0, -3.0]),
            // The foot is (1200, 600, 0): 3000 = 2·1000 + 1000.
            ([1500.0, 0.0, 0.0], [2.0, 1.0, 0.0], [E, E, 0.0]),
            // The foot is (1040, 520, 0): 2600 = 2·1000 + 600.
            ([1300.0, 0.0, 0.0], [2.0, 1.0, 0.0], [E, 600.0, 0.0]),
            ([-1300.0, 0.0, 0.0], [2.0, 1.0, 0.0], [-E, -600.0, 0.0]),
            // Two faces: 6500 = 4·1000 + 2·1000 + 500.
            ([1625.0, 0.0, 0.0], [4.0, 2.0, 1.0], [E, E, 500.0]),
            ([1625.0, 0.0, 0.0], [4.0, 2.0, -1.0], [E, E, -500.0]),
            // The corner itself.
            ([3000.0, 0.0, 0.0], [1.0, 1.0, 1.0], [E, E, E]),
        ] {
            assert_eq!(bits(of_plane(p(at), v(n))), bits(p(want)), "{at:?} {n:?}");
        }
    }

    /// **A line is held where its own point is while the box holds that, and
    /// otherwise at its point nearest the origin of those in the box**: its
    /// foot, or the end of its run in the box. One that passes the box by,
    /// askew or along an axis, is held as stated. *Breaks if* a point in the
    /// box moves, or a far one is left outside.
    #[test]
    fn a_line_is_held_at_its_nearest_point_in_the_box() {
        for (at, d) in [
            ([1.0, 2.0, 3.0], [0.3, -0.4, 0.5]),
            ([E, -E, 0.0], [1.0, 1.0, 0.0]),
            ([1200.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([1500.0, 1500.0, 0.0], [1.0, -1.0, 0.0]),
        ] {
            assert_eq!(bits(of_line(p(at), v(d))), bits(p(at)), "as stated: {at:?}");
        }
        for (at, d, want) in [
            ([0.0, 3.0, -5000.0], [0.0, 0.0, 1.0], [0.0, 3.0, 0.0]),
            ([0.0, 3.0, 5000.0], [0.0, 0.0, 1.0], [0.0, 3.0, 0.0]),
            ([1300.0, 600.0, 0.0], [1.0, -1.0, 0.0], [950.0, 950.0, 0.0]),
            // Nearest the origin at (1080, 540, 0), past the box.
            ([1200.0, 300.0, 0.0], [1.0, -2.0, 0.0], [E, 700.0, 0.0]),
        ] {
            assert_eq!(bits(of_line(p(at), v(d))), bits(p(want)), "{at:?} {d:?}");
        }
    }

    /// **A held point leaves the carrier by the rounding of its own
    /// coordinates alone**, whatever the stated point's distance: at most
    /// half the last place of 1,000 m along each axis, 1e-13 m. A slide at
    /// `f64` from 1,000 km off leaves a plane by 1,000 times that.
    /// *Breaks if* a product or a sum of the slide is rounded.
    #[test]
    fn a_held_point_is_off_its_carrier_by_its_own_rounding_alone() {
        let half_a_place = 0.5 * (E - E.next_down());
        let bound = 3.0_f64.sqrt() * half_a_place * (1.0 + 1e-12);
        let mut far = 0;
        for i in 0..200_u32 {
            let a = f64::from(i) * 0.7 + 0.1;
            let n = [a.cos() * 0.6, a.sin() * 0.6, 0.8 * (0.3 * a).cos()];
            let t = v(n).cross(v([0.3, 0.2, 0.9]));
            // A point near the middle of the box, and one 1,000 km from it.
            let near = [300.0 * (1.3 * a).sin(), 200.0 * (0.9 * a).cos(), 70.0];
            let at = [
                near[0] + 1e6 * t.x,
                near[1] + 1e6 * t.y,
                near[2] + 1e6 * t.z,
            ];
            let held = of_plane(p(at), v(n));
            assert!(in_the_box(held), "{held:?}");
            assert!(
                off_plane(held, at, n) <= bound,
                "{:e}",
                off_plane(held, at, n)
            );
            far += u32::from(!in_the_box(p(at)));

            let on = of_line(p(at), t);
            assert!(in_the_box(on), "{on:?}");
            let gap = sub(&exact([on.x, on.y, on.z]).unwrap(), &exact(at).unwrap());
            let across = crate::exact::cross(&gap, &exact([t.x, t.y, t.z]).unwrap());
            let off = across
                .map(|c| c.magnitude_above())
                .into_iter()
                .fold(0.0, f64::max)
                / t.norm();
            assert!(off <= 2.0 * bound, "{off:e}");
        }
        assert_eq!(far, 200, "each point is stated outside the box");
    }
}
