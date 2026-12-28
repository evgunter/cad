//! **A round span against an elliptic wall is `Apart` only where every
//! point of it is past `Kε`** ([`super::conic_elliptic`]), and it is
//! wherever they are: held to a sampled oracle whose distance from the
//! section is the root of its own equation, and to closed forms where the
//! nearest point is known.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{Curve3, Frame, SectionAxes, Surface};
use geom_core::lift::Stated;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

use super::Undecided;
use super::conic_elliptic::{Form, ROUND_SPAN_NOT_CLEAR_OF_AN_ELLIPTIC_WALL as NO_ROOTS};
use super::conic_oracle::{ellipse, unit};
use super::pose::{Pose, PoseRefusal, PoseRung, pose};
use crate::curve_pair::Span;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("the witness band: {e:?}"))
}

/// A wall's placement and semi-axes, a line of its numbers.
#[derive(Clone, Copy, Debug)]
struct Post {
    frame: Frame<f64>,
    semi: [f64; 2],
}

impl Post {
    fn new(origin: Point3<f64>, axis: Vec3<f64>, semi: [f64; 2]) -> Self {
        Self {
            frame: Frame::new(origin, axis, axis.orthonormal_basis().0),
            semi,
        }
    }

    fn wall(&self) -> Surface<f64> {
        Surface::EllipticCylinder {
            frame: self.frame,
            section: SectionAxes::fixture(self.semi[0], self.semi[1], Tol::witness()),
        }
    }

    /// The point at `(x, y)` in the section and `z` along the axis.
    fn at(&self, [x, y, z]: [f64; 3]) -> Point3<f64> {
        self.frame.origin() + self.turned([x, y, z])
    }

    fn turned(&self, [x, y, z]: [f64; 3]) -> Vec3<f64> {
        self.frame.u_ref() * x + self.frame.v_ref() * y + self.frame.axis() * z
    }

    /// `p`'s signed distance from the wall, positive outside: the nearest
    /// point of the section is `(a²x/(t + a²), b²y/(t + b²))` at the one
    /// `t > −m²`, `m` the shorter semi-axis, that puts it on the section, or,
    /// on the long axis inside the sharp ends' centres, off that axis.
    fn distance(&self, p: Point3<f64>) -> f64 {
        let e = p - self.frame.origin();
        let (x, y) = (
            e.dot(self.frame.u_ref()).abs(),
            e.dot(self.frame.v_ref()).abs(),
        );
        let ((x, a), (y, b)) = if self.semi[0] >= self.semi[1] {
            ((x, self.semi[0]), (y, self.semi[1]))
        } else {
            ((y, self.semi[1]), (x, self.semi[0]))
        };
        let on = |t: f64| (a * x / (t + a * a)).powi(2) + (b * y / (t + b * b)).powi(2) - 1.0;
        let sign = if on(0.0) < 0.0 { -1.0 } else { 1.0 };
        let (mut lo, mut hi) = if sign < 0.0 {
            (b * y - b * b, 0.0)
        } else {
            (0.0, a * x.hypot(y) + a * a)
        };
        if on(lo) < 0.0 {
            // Level with the long axis: the foot leaves it.
            let foot = a * a * x / (a * a - b * b);
            let side = b * (1.0 - (foot / a).powi(2)).max(0.0).sqrt();
            return sign * (x - foot).hypot(side);
        }
        for _ in 0..90 {
            let mid = 0.5 * (lo + hi);
            if on(mid) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let t = 0.5 * (lo + hi);
        sign * t.abs() * (x / (t + a * a)).hypot(y / (t + b * b))
    }
}

/// The least and the greatest signed distance of `carrier` over `span`, and
/// where the point nearest the wall is: the extremes of 128 samples, each
/// closed on between its neighbours.
fn extremes(post: &Post, carrier: &Curve3<f64>, (t0, t1): (f64, f64)) -> [(f64, f64); 2] {
    const N: u32 = 128;
    let at = |t: f64| post.distance(carrier.eval(t));
    let step = (t1 - t0) / f64::from(N);
    let read: Vec<(f64, f64)> = (0..=N)
        .map(|k| t0 + step * f64::from(k))
        .map(|t| (at(t), t))
        .collect();
    [1.0, -1.0].map(|way| {
        let less = |x: &(f64, f64), y: &(f64, f64)| (way * x.0).total_cmp(&(way * y.0));
        let mut dips: Vec<_> = (0..read.len())
            .filter(|&k| {
                let near = [k.checked_sub(1), Some(k + 1)];
                near.into_iter()
                    .flatten()
                    .filter_map(|j| read.get(j))
                    .all(|other| less(&read[k], other).is_le())
            })
            .map(|k| read[k])
            .collect();
        dips.sort_by(less);
        dips.truncate(2);
        dips.iter()
            .flat_map(|&(d, t)| {
                let (mut lo, mut hi) = ((t - step).max(t0), (t + step).min(t1));
                for _ in 0..45 {
                    let (p, q) = (lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618);
                    if way * at(p) < way * at(q) {
                        hi = q;
                    } else {
                        lo = p;
                    }
                }
                let t2 = 0.5 * (lo + hi);
                [(d, t), (at(t2), t2)]
            })
            .min_by(less)
            .unwrap()
    })
}

/// What the door says of a span.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Said {
    Apart,
    /// It lies on the wall over its whole length.
    On,
    /// Its distance is in the band's gap.
    Gap,
    /// It meets the wall, touches it, or is not shown to do neither.
    NoRoots,
}

fn said<T: crate::ScalarLanes>(
    carrier: &Curve3<T>,
    span: (T, T),
    wall: &Surface<T>,
) -> (Said, Option<(T, T)>) {
    match pose(&Span::new(carrier, span), wall, band()) {
        Ok(Pose::Apart) => (Said::Apart, None),
        Ok(Pose::Lies(_)) => (Said::On, None),
        Err(Undecided { window, why }) => match why {
            PoseRefusal::InBand {
                rung: PoseRung::Extreme,
                ..
            } => (Said::Gap, Some(window)),
            PoseRefusal::Unbuilt(route) if route == NO_ROOTS => (Said::NoRoots, Some(window)),
            why => panic!("{why:?}"),
        },
        Ok(pose) => panic!("{pose:?}"),
    }
}

/// **`Apart` is past `Kε` of the wall, and past `Kε` of the wall is
/// `Apart`**: random circles and ellipses, whole and in part, against walls
/// from round to a hundred times as long as wide, and half of them carried
/// along the wall's normal to a few `ε` of it. A refusal's stretch holds the
/// point nearest the wall, and ends beside the wall where the span meets it.
/// What stands for the distance of a piece is never over it, far from the wall
/// as beside it.
///
/// Mutants, each red: `|G|` over the shorter semi-axis for the floor; the
/// longer semi-axis for the shorter in it; a piece's range read at its middle
/// alone; an undecided piece taken as clear; the turn read for the span; the
/// span named whole where a stretch of it is refused.
#[test]
fn a_round_span_is_apart_where_it_is_past_the_escalation() {
    let kappa = band().escalate();
    let zero = band().zero();
    let mut rng = test_utils::fuzz::start("round-span-elliptic-wall");
    let (mut apart, mut close, mut refused, mut inside, mut part) = (0, 0, 0, 0, 0);
    let mut tight = 0;
    let cases = test_utils::fuzz::scaled(1500);
    for case in 0..cases {
        let axis = unit(|lo, hi| rng.range(lo, hi));
        let ratio = [1.0, 1.0 + 1e-7, 1.4, 5.0, 20.0, 100.0][case % 6];
        let short = rng.log_uniform(0.05, 1.0);
        let semi = if rng.unit() < 0.5 {
            [short * ratio, short]
        } else {
            [short, short * ratio]
        };
        let origin = Point3::new(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0), 0.5);
        let post = Post::new(origin, axis, semi);
        let far = short * ratio;
        let big = far * rng.log_uniform(0.01, 4.0);
        let small = if rng.unit() < 0.4 {
            big
        } else {
            big * rng.range(0.05, 1.0)
        };
        let mut centre = post.at([
            rng.range(-1.5, 1.5) * semi[0],
            rng.range(-1.5, 1.5) * semi[1],
            rng.range(-2.0, 2.0),
        ]);
        let n = unit(|lo, hi| rng.range(lo, hi)).to_array();
        let u = unit(|lo, hi| rng.range(lo, hi)).to_array();
        let t0 = rng.range(-PI, PI);
        let turn = if rng.unit() < 0.4 {
            TAU
        } else {
            rng.range(0.05, 6.0)
        };
        let span = (t0, t0 + turn);
        let made = |c: Point3<f64>| ellipse(c.to_array(), n, u, big, small);
        if case % 2 == 0 {
            // Off the wall by `d` where it was nearest or deepest.
            let d = zero * rng.range(-15.0, 15.0);
            for _ in 0..4 {
                let carrier = made(centre);
                let [least, most] = extremes(&post, &carrier, span);
                let (now, t) = if d < 0.0 { most } else { least };
                let p = carrier.eval(t) - post.frame.origin();
                let g = post.frame.u_ref() * (p.dot(post.frame.u_ref()) / semi[0].powi(2))
                    + post.frame.v_ref() * (p.dot(post.frame.v_ref()) / semi[1].powi(2));
                centre = centre + g.normalize() * (d - now);
            }
        }
        let carrier = made(centre);
        let [(least, t_least), (most, t_most)] = extremes(&post, &carrier, span);
        let (off, nearest) = if least > 0.0 {
            (least, t_least)
        } else {
            (-most, t_most)
        };
        let (said, window) = said(&carrier, span, &post.wall());
        let what = format!(
            "case {case}, {semi:?}, off by {:.3} ε: {said:?} ({})",
            off / zero,
            test_utils::fuzz::replay()
        );
        let conic = carrier.conic().unwrap();
        let section = SectionAxes::fixture(semi[0], semi[1], Tol::witness());
        let from = t0 + turn * rng.unit();
        let piece = (from, from + (t0 + turn - from) * rng.unit().powi(3));
        let [(low, _), (high, _)] = extremes(&post, &carrier, piece);
        let floor = Form::of(conic, &post.frame, section).floor(piece);
        let away = low.max(-high).max(0.0);
        assert!(
            floor <= away * (1.0 + 1e-9) + 1e-13 * (far + big),
            "{what}: a floor of {floor} over {piece:?}, {away} off"
        );
        let slack = 1e-3 * kappa;
        if said == Said::Apart {
            assert!(off > kappa - slack, "{what}");
            apart += 1;
            close += usize::from(off < 2.0 * kappa);
            inside += usize::from(most < 0.0);
            let [(all, _), (over, _)] = extremes(&post, &carrier, (t0, t0 + TAU));
            part += usize::from(all < 0.0 && over > 0.0);
        } else {
            // The form is of the size of the square of the conic's reach over
            // the shorter semi-axis, and resolves no finer than its rounding:
            // an ε at 1e-12 for a conic of tens of metres.
            let reach = (centre - origin).cross(axis).norm() + big;
            let grain = 8.0 * f64::EPSILON * reach * reach / short;
            assert!(off < 1.05 * kappa + grain, "{what}");
            refused += 1;
            let (lo, hi) = window.unwrap();
            let beside = |t: f64| post.distance(carrier.eval(t)).abs() < 1e-3 * short;
            tight += usize::from(beside(lo) && beside(hi));
            assert!(
                lo - 1e-3 <= nearest || off < 0.0,
                "{what}: {lo} {hi} {nearest}"
            );
            assert!(
                nearest <= hi + 1e-3 || off < 0.0,
                "{what}: {lo} {hi} {nearest}"
            );
        }
        if said == Said::Gap {
            assert!(off.abs() < 1.05 * kappa, "{what}");
        }
    }
    println!(
        "{cases}: {apart} apart, {close} close, {inside} inside, {part} in part, {refused} refused, \
         {tight} tight"
    );
    for (which, n) in [
        ("apart", apart),
        ("within twice the escalation", close),
        ("inside the wall", inside),
        ("the rest of the turn crossing", part),
        ("refused", refused),
        (
            "refused over a stretch that ends beside the wall",
            4 * tight,
        ),
    ] {
        assert!(n * 100 > cases, "too few cases {which}: {n}");
    }
}

/// A pose whose nearest point is known: a conic by its centre, normal and
/// first semi-axis in the section's coordinates, its semi-axes, and its
/// span.
type Known = (&'static str, [[f64; 3]; 3], [f64; 2], (f64, f64));

/// The poses that people make, each `d` off a wall of semi-axes `a > b`.
fn known([a, b]: [f64; 2], d: f64) -> Vec<Known> {
    const TURN: (f64, f64) = (0.0, TAU);
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let sharp = b * b / a;
    let r = 0.7 * b;
    vec![
        ("a rim round the post", [[0.0; 3], z, x], [a + d; 2], TURN),
        (
            "an oval round the post",
            [[0.0; 3], z, x],
            [2.0 * a, b + d],
            TURN,
        ),
        ("a disc in the bore", [[0.0; 3], z, x], [b - d; 2], TURN),
        (
            "a rim beside the flat",
            [[0.0, b + r + d, 1.0], z, x],
            [r; 2],
            TURN,
        ),
        (
            "a rim beside the sharp end",
            [[a + r + d, 0.0, 1.0], z, x],
            [r; 2],
            TURN,
        ),
        (
            "an oval beside the sharp end",
            [[a + r + d, 0.0, 1.0], z, x],
            [r, 3.0 * r],
            TURN,
        ),
        (
            "a rim in a plane along the axis, outside",
            [[0.0, b + d, 0.0], y, x],
            [0.7 * a; 2],
            TURN,
        ),
        (
            "a rim in the axis's plane, inside",
            [[0.0; 3], x, y],
            [b - d; 2],
            TURN,
        ),
        (
            "an oval in the axis's plane, inside",
            [[0.0; 3], y, z],
            [9.0 * a, a - d],
            TURN,
        ),
        (
            "a quarter whose turn crosses",
            [[a + d - 2.0 * sharp, 0.0, 0.0], z, x],
            [2.0 * sharp; 2],
            (-0.25 * PI, 0.25 * PI),
        ),
        (
            "half an oval in the axis's plane, outside",
            [[a + r + d, 0.0, 0.0], y, x],
            [r, 2.0 * r],
            (FRAC_PI_2, 1.5 * PI),
        ),
    ]
}

/// **The poses that people make read by their closed form**, at a point and
/// at an enclosure: past `Kε` apart, in the gap undecided, and within `ε`
/// or through the wall no miss. The wall runs from nearly round to a hundred
/// times as long as wide.
///
/// Mutants, each red: the least slope over a piece for the greatest; an
/// undecided piece taken as clear.
#[test]
fn the_known_poses_read_by_their_closed_forms() {
    let zero = band().zero();
    let point = |x: f64| Interval::from_bounds(x, x);
    let post = |semi| {
        Post::new(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(1.0, 2.0, 2.0) / 3.0,
            semi,
        )
    };
    for ratio in [1.01, 1.5, 5.0, 20.0, 100.0] {
        let semi = [0.4 * ratio, 0.4];
        let post = post(semi);
        let wall = post.wall();
        let boxed = wall.fixture_at(Stated(&point));
        for (eps, want) in [
            (-1e3, Said::NoRoots),
            (-0.5, Said::NoRoots),
            (0.5, Said::NoRoots),
            (3.0, Said::Gap),
            (8.0, Said::Gap),
            (12.0, Said::Apart),
            (1e3, Said::Apart),
        ] {
            for (what, [centre, normal, along], [p, q], span) in known(semi, eps * zero) {
                let carrier = ellipse(
                    post.at(centre).to_array(),
                    post.turned(normal).to_array(),
                    post.turned(along).to_array(),
                    p,
                    q,
                );
                let read = said(&carrier, span, &wall).0;
                assert_eq!(read, want, "{what}, {ratio}:1, {eps} ε off");
                if ![1.5, 100.0].contains(&ratio) || ![0.5, 3.0, 12.0].contains(&eps) {
                    continue;
                }
                let lifted = carrier.fixture_at(Stated(&point));
                let ends = (point(span.0), point(span.1));
                let read = said(&lifted, ends, &boxed).0;
                assert_eq!(read, want, "{what} at an enclosure, {ratio}:1, {eps} ε off");
            }
        }
    }
}

/// **A conic on the wall lies on it, whole and in part, and one that parts from
/// it by more than the band anywhere on the span does not**: the wall's own
/// rim, and the oval that a plane through the short axis cuts from it.
///
/// Mutant: a point decided off that leaves the span to be read as on.
#[test]
fn a_conic_on_the_wall_lies_on_it() {
    let zero = band().zero();
    for ratio in [1.01, 5.0, 100.0] {
        let [a, b] = [0.4 * ratio, 0.4];
        let axis = Vec3::new(1.0, 2.0, 2.0) / 3.0;
        let post = Post::new(Point3::new(0.3, -0.2, 0.1), axis, [a, b]);
        // The plane rises by `tan 0.6` along the long axis.
        let (rise, along) = (
            [-0.6_f64.sin(), 0.0, 0.6_f64.cos()],
            [0.6_f64.cos(), 0.0, 0.6_f64.sin()],
        );
        for (what, normal, along, long) in [
            ("the rim", [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], a),
            ("a leaning cut", rise, along, a / 0.6_f64.cos()),
        ] {
            for (over, want) in [(0.0, Said::On), (100.0 * zero, Said::NoRoots)] {
                let carrier = ellipse(
                    post.at([0.0; 3]).to_array(),
                    post.turned(normal).to_array(),
                    post.turned(along).to_array(),
                    long + over,
                    b - over,
                );
                for span in [(0.0, TAU), (-0.3, 1.9)] {
                    let read = said(&carrier, span, &post.wall()).0;
                    assert_eq!(read, want, "{what}, {ratio}:1, {over:e} over, {span:?}");
                }
            }
        }
    }
}
