//! **The point that a plane or a line is stored at, brought into the
//! session box** (`crates/geom-core/README.md`, "Where a carrier is held").
//! Any of a carrier's points would serve, so the one it came with is kept
//! where the box holds it. A plane that came with none, or with one outside
//! the box, is stored at its point nearest the origin where the box holds
//! that.
//!
//! **Where the box does not, the point is solved for along the normal's
//! greatest component**, with the two other coordinates at the middle or an
//! end of the box ([`Rod`]). The divisor is then at least 1/√3 of the
//! normal, so over a box of planes the point is as sharp as the planes are.
//! The plane's nearest point in the box has no such bound: on a plane nearly
//! along a face of the box, it moves 1 km for a millimetre of the plane.
//!
//! A line outside the box moves to its point nearest the origin, of those
//! the box holds.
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
use crate::{Bounds, Point3, Real, UnitVec3, Vec3, lit, mid_param};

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
/// where the box holds it; otherwise the origin's foot on the plane where
/// the box holds that; otherwise where the plane meets a [`Rod`]. `at` too
/// where the plane passes the box by, a number is not finite, or `normal` is
/// zero.
#[must_use]
pub fn of_plane(at: Point3<f64>, normal: Vec3<f64>) -> Point3<f64> {
    if in_the_box(at) {
        return at;
    }
    plane_point([at.x, at.y, at.z], [normal.x, normal.y, normal.z]).unwrap_or(at)
}

/// [`of_plane`] for a point outside the box; `None` where it answers `at`.
fn plane_point(at: [f64; 3], normal: [f64; 3]) -> Option<Point3<f64>> {
    let (o, n) = (exact(at)?, exact(normal)?);
    let (c, square) = (dot(&n, &o), dot(&n, &n));
    if square.is_zero() {
        return None;
    }
    let foot = |i: usize| nearest(&c.times(&n[i]), &square);
    let foot = Point3::new(foot(0)?, foot(1)?, foot(2)?);
    if in_the_box(foot) {
        return Some(foot);
    }
    let rod = Rod::nearest(&n, &c)?;
    let (left, over) = rod.meets(&n, &c)?;
    let coordinate = |i: usize| match rod.0[i] {
        Some(stop) => Some(stop.at()),
        None => nearest(&left, &over),
    };
    Some(Point3::new(coordinate(0)?, coordinate(1)?, coordinate(2)?))
}

/// The middle or an end of the session box along one axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    Low,
    Middle,
    High,
}

impl Stop {
    /// Where it stands, along its axis.
    fn at<T: Real>(self) -> T {
        match self {
            Self::Low => T::lit(lit!(-SESSION_BOX_EXTENT)),
            Self::Middle => T::zero(),
            Self::High => T::lit(lit!(SESSION_BOX_EXTENT)),
        }
    }
}

/// **A line of the box along one axis**, `None` at that axis and a [`Stop`]
/// at the two others: an edge, a middle line of a face, or an axis.
///
/// A plane is met along the axis of its normal's greatest component, which
/// is at least 1/√3 of the normal. So the meeting is as sharp as the plane
/// is: over a box of planes it is no wider than √3 times what they move by.
/// The plane's point nearest the origin has no such bound, since where it
/// stands on a face it may run along a plane nearly parallel to the face.
///
/// **A plane that the box holds a point of meets one of the nine in the
/// box.** From one to the next the meeting moves by at most the box's half
/// length, so from the lowest of them to the highest it cannot step over the
/// box.
struct Rod([Option<Stop>; 3]);

impl Rod {
    /// The rod that the plane `n·p = c` meets nearest the origin, of the
    /// nine along `n`'s greatest component that it meets in the box; `None`
    /// where it meets none, and so passes the box by.
    fn nearest(n: &[Dyadic; 3], c: &Dyadic) -> Option<Self> {
        let e = Dyadic::of(SESSION_BOX_EXTENT)?;
        let along = (0..3).rev().max_by_key(|&i| n[i].abs())?;
        let (a, b) = ((along + 1) % 3, (along + 2) % 3);
        let stops = [Stop::Middle, Stop::High, Stop::Low];
        let mut best: Option<(Dyadic, Self)> = None;
        for (at_a, at_b) in stops
            .iter()
            .flat_map(|a| stops.iter().map(move |b| (*a, *b)))
        {
            let mut rod = Self([None; 3]);
            (rod.0[a], rod.0[b]) = (Some(at_a), Some(at_b));
            let (left, over) = rod.meets(n, c)?;
            if left.abs() > e.times(&over) {
                continue;
            }
            // Its square distance from the origin, over the one denominator
            // that all nine have.
            let out = e.times(&over);
            let mut far = left.times(&left);
            for stop in [at_a, at_b] {
                if stop != Stop::Middle {
                    far = far.plus(&out.times(&out));
                }
            }
            if best.as_ref().is_none_or(|(least, _)| far < *least) {
                best = Some((far, rod));
            }
        }
        best.map(|(_, rod)| rod)
    }

    /// Where the plane `n·p = c` meets the rod, along it: a ratio, its
    /// denominator positive. `None` where the plane runs along the rod.
    fn meets(&self, n: &[Dyadic; 3], c: &Dyadic) -> Option<(Dyadic, Dyadic)> {
        let (mut left, mut over) = (c.clone(), Dyadic::zero());
        for (stop, n) in self.0.iter().zip(n) {
            match stop {
                Some(stop) => left = left.minus(&n.times(&Dyadic::of(stop.at())?)),
                None => over = n.clone(),
            }
        }
        if over.is_zero() {
            None
        } else if over < Dyadic::zero() {
            Some((left.negated(), over.negated()))
        } else {
            Some((left, over))
        }
    }
}

/// **The origin's foot on the plane `normal·p = offset`**, its point nearest
/// the origin: `offset·normal`.
#[must_use]
pub fn plane_foot<T: Real>(normal: UnitVec3<T>, offset: T) -> Point3<T> {
    Point3::origin() + normal.get() * offset
}

/// **The stored point of the plane `normal·p = offset`**, which no point was
/// stated for: [`of_plane`]'s rule, over any scalar. Its [`plane_foot`]
/// where the box holds that, or where the plane passes the box by, and
/// otherwise where it meets a [`Rod`].
///
/// Only which of these it is is read at `f64`, off the middle of each
/// number. That picks a formula, and the point is computed in `T` from the
/// plane and the box's extent, so it moves as the plane does. A run over a
/// box may pick another than a run at one point of it: each holds a point of
/// its plane. Over a box the point can pass the session box by the width of
/// its own bracket, which the gate on a stored extent then reads at its far
/// end (`geom_brep::session_box::stored_past_reach`).
// sole-bounds: selection — which formula gives the point; each gives a point of the plane, and no
// verdict reads which was taken
#[must_use]
pub fn of_offset_plane<T: Bounds>(normal: UnitVec3<T>, offset: T) -> Point3<T> {
    let foot = plane_foot(normal, offset);
    let Some(rod) = rod_under(foot, normal, offset) else {
        return foot;
    };
    let n = [normal.get().x, normal.get().y, normal.get().z];
    let (mut left, mut over) = (offset, T::one());
    for (stop, n) in rod.0.iter().zip(n) {
        match stop {
            Some(stop) => left = left - n * stop.at(),
            None => over = n,
        }
    }
    let [x, y, z] = rod.0.map(|stop| stop.map_or(left / over, Stop::at));
    Point3::new(x, y, z)
}

/// The rod that [`of_offset_plane`]'s point is on; `None` where it is the
/// plane's `foot`.
// sole-bounds: selection — as `of_offset_plane`, whose choice this is
fn rod_under<T: Bounds>(foot: Point3<T>, normal: UnitVec3<T>, offset: T) -> Option<Rod> {
    let middle = |x: T| x.ends().map(|e| mid_param(e.lo(), e.hi()));
    let foot = Point3::new(middle(foot.x)?, middle(foot.y)?, middle(foot.z)?);
    if in_the_box(foot) {
        return None;
    }
    let n = normal.get();
    let n = exact([middle(n.x)?, middle(n.y)?, middle(n.z)?])?;
    Rod::nearest(&n, &Dyadic::of(middle(offset)?)?)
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
    /// and otherwise at its foot, or where the box does not hold that where
    /// it meets the nearest rod**. One that passes the box by is held as
    /// stated. *Breaks if* a point in the box moves, or the foot is taken
    /// where the box does not hold it.
    #[test]
    fn a_plane_is_held_at_its_foot_or_on_a_rod_of_the_box() {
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
            // The foot is (1040, 520, 0): 2600 = 2·800 + 1000.
            ([1300.0, 0.0, 0.0], [2.0, 1.0, 0.0], [800.0, E, 0.0]),
            ([-1300.0, 0.0, 0.0], [2.0, 1.0, 0.0], [-800.0, -E, 0.0]),
            // An edge of the box: 6500 = 4·875 + 2·1000 + 1000.
            ([1625.0, 0.0, 0.0], [4.0, 2.0, 1.0], [875.0, E, E]),
            ([1625.0, 0.0, 0.0], [4.0, 2.0, -1.0], [875.0, E, -E]),
            // The corner itself.
            ([3000.0, 0.0, 0.0], [1.0, 1.0, 1.0], [E, E, E]),
        ] {
            assert_eq!(bits(of_plane(p(at), v(n))), bits(p(want)), "{at:?} {n:?}");
        }
    }

    /// The plane `n·p = offset` of the unit normal along `n`.
    fn unit(n: [f64; 3]) -> UnitVec3<f64> {
        UnitVec3::along(v(n))
    }

    /// **A plane that no point is stated for is held at its foot, bit for
    /// bit, while the box holds that, and otherwise at a point of it in the
    /// box**, whichever way it stands and however little of it is in there:
    /// 20,000 planes drawn through the box, down to one part in 1e9 from
    /// passing it by, their normals' lesser components from 1 to 1e-8.
    /// *Breaks if* a foot in the box moves, or a plane that the box holds a
    /// point of is stored outside it.
    #[test]
    fn a_plane_that_meets_the_box_is_held_in_it() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut draw = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[allow(clippy::cast_precision_loss)] // a share of the draw's 53 bits
            let share = (state >> 11) as f64 / (1_u64 << 53) as f64;
            2.0 * share - 1.0
        };
        let (mut feet, mut rods) = (0, 0);
        for _ in 0..20_000 {
            let n = [0; 3].map(|_| draw() * 10.0_f64.powf(4.0 * draw() - 4.0));
            let n = unit(n);
            let farthest = E * (n.get().x.abs() + n.get().y.abs() + n.get().z.abs());
            let short = 10.0_f64.powf(4.0 * draw() - 5.0);
            let offset = farthest * (1.0 - short) * draw().signum();
            let (at, foot) = (of_offset_plane(n, offset), plane_foot(n, offset));
            if in_the_box(foot) {
                assert_eq!(bits(at), bits(foot), "{n:?} {offset}");
                feet += 1;
                continue;
            }
            rods += 1;
            let past = [at.x, at.y, at.z]
                .into_iter()
                .fold(0.0, |m: f64, c| m.max(c.abs()))
                - E;
            assert!(past <= 1e-12, "{n:?} {offset}: held at {at:?}");
            let off = (at - Point3::origin()).dot(n.get()) - offset;
            assert!(off.abs() <= 1e-12, "{n:?} {offset}: {off:e} off the plane");
        }
        assert!(feet > 1_000 && rods > 1_000, "{feet} feet, {rods} on a rod");
    }

    /// **Over a box of planes the point is as sharp as the planes are**: one
    /// upright near `x = 1000.0005`, tilted by 1e-6, its offset good to
    /// 1 mm, is held to a few millimetres. Its point nearest the origin runs
    /// 1 km along it over that millimetre. *Breaks if* the point is solved
    /// for along any but the normal's greatest component.
    #[test]
    fn a_plane_nearly_along_a_face_is_held_as_sharply_as_it_is_known() {
        use crate::Interval;
        let n = Vec3::new(1.0, 1e-6, 0.0).map(Interval::from_f64);
        let n = UnitVec3::along(n);
        let offset = Interval::from_bounds(1000.0, 1000.001);
        let held = of_offset_plane(n, offset);
        for c in [held.x, held.y, held.z] {
            let ends = c.ends().unwrap();
            assert!(ends.width() <= 2e-3, "{ends:?}");
            assert!(ends.mag() <= E + 2e-3, "{ends:?}");
        }
        assert_eq!(
            held.y.ends().unwrap().point(),
            Some(E),
            "on a face of the box"
        );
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
