//! **A round span against an elliptic wall is `Apart` only where every
//! point of it is past `Kε`** ([`super::conic_elliptic`]), and it is
//! wherever they are: held to a sampled oracle whose distance from the
//! section is the root of its own equation, and to closed forms where the
//! nearest point is known. **Where a span meets the wall, every root is
//! found**, against the same oracle.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{Curve3, Frame, SectionAxes, Surface};
use geom_core::lift::Stated;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

use super::Undecided;
use super::conic_elliptic::Form;
use super::conic_oracle::{crossings, ellipse, settled_outside, unit};
use super::cross::cross;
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
    /// The walk finds where it meets the wall.
    Walked,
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
            // `Extreme` where the nearest point is in the gap, and `WithinBand`
            // where the whole span is so near that whether it lies on the wall is.
            PoseRefusal::InBand {
                rung: PoseRung::Extreme | PoseRung::WithinBand,
                ..
            } => (Said::Gap, Some(window)),
            why => panic!("{why:?} ({})", test_utils::fuzz::replay()),
        },
        Ok(Pose::Isolated(_)) => (Said::Walked, None),
        Ok(pose) => panic!("{pose:?}"),
    }
}

/// **`Apart` is past `Kε` of the wall, and past `Kε` of the wall is
/// `Apart`**: random circles and ellipses, whole and in part, against walls
/// from round to a hundred times as long as wide, and half of them carried
/// along the wall's normal to a few `ε` of it. A refusal's stretch holds the
/// point nearest the wall. A span that the walk reads has every root it has
/// found, each within `ε` of the wall, outside the stretches it leaves unread,
/// and each of those comes near the wall.
/// What stands for the distance of a piece is never over it, far from the wall
/// as beside it.
///
/// Mutants, each red: `|G|` over the shorter semi-axis for the floor; the
/// longer semi-axis for the shorter in it; a piece's range read at its middle
/// alone; an undecided piece taken as clear; the turn read for the span; the
/// span named whole where a stretch of it is refused; and the walk's second
/// harmonic left out of its step's fourth derivative.
#[test]
fn a_round_span_is_apart_where_it_is_past_the_escalation() {
    let kappa = band().escalate();
    let zero = band().zero();
    let mut rng = test_utils::fuzz::start("round-span-elliptic-wall");
    let (mut apart, mut close, mut refused, mut inside, mut part) = (0, 0, 0, 0, 0);
    let (mut met, mut whole) = (0, 0);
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
            refused += usize::from(said == Said::Gap);
            if let Some((lo, hi)) = window {
                assert!(
                    lo - 1e-3 <= nearest && nearest <= hi + 1e-3,
                    "{what}: {lo} {hi} {nearest}"
                );
            }
            if said == Said::Walked {
                let distance = |t: f64| post.distance(carrier.eval(t));
                let (found, unread) = match cross(&Span::new(&carrier, span), &post.wall(), band())
                {
                    Ok(read) => (read.meetings, Vec::new()),
                    Err(e) => (e.found, e.windows.iter().map(|w| w.window).collect()),
                };
                let roots = crossings(distance, t0, t0 + TAU);
                settled_outside(&found, &unread, (&roots, distance), &carrier, span, band())
                    .unwrap_or_else(|e| panic!("{what}: {e}"));
                for &(lo, hi) in &unread {
                    let near = (0..=64)
                        .map(|k| distance(lo + (hi - lo) * f64::from(k) / 64.0).abs())
                        .fold(f64::INFINITY, f64::min);
                    // *Not yet* `1.05 Kε`: the walk refuses stretches that come no
                    // nearer than twice that
                    // (`work/lathe/the-walk-beside-an-elliptic-wall-leaves-a-window-unread-fourteen-eps-off.md`).
                    assert!(near < 4.0 * kappa + grain, "{what}: unread {near} off");
                }
                met += found.len();
                whole += usize::from(unread.is_empty() && !found.is_empty());
            }
        }
        if said == Said::Gap {
            assert!(off.abs() < 1.05 * kappa, "{what}");
        }
    }
    println!(
        "{cases}: {apart} apart, {close} close, {inside} inside, {part} in part, {refused} refused, \
         {met} met, {whole} read whole"
    );
    for (which, n) in [
        ("apart", apart),
        ("within twice the escalation", close),
        ("inside the wall", inside),
        ("the rest of the turn crossing", part),
        ("refused", refused),
        ("meetings", met),
        ("met and read whole", whole),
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
            (-1e3, Said::Walked),
            (-0.5, Said::Walked),
            (0.5, Said::Walked),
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

/// **A cut edge is the walk's**: a rim of a ring that crosses a leaned post,
/// from its seam to where it meets the wall, and from there on; and one ended
/// five `ε` past the wall, whose end is in the gap. The edge crosses the
/// wall steeply and is near nothing else.
///
/// Mutants, each red at the least `ε`: the span's ends left unasked, with its
/// halvings stopped at 40; and the halvings so stopped alone, on the ends past
/// the wall.
#[test]
fn a_span_that_ends_on_the_wall_is_the_walks() {
    let lean = Vec3::new(0.7, -0.4, 2.0).normalize();
    // The unit circle swept along the lean, whose axis stands at
    // `(0.35, -0.2)` at the height 1, two from the rims' centre.
    let wall = Surface::EllipticCylinder {
        frame: Frame::new(Point3::origin(), lean, Vec3::new(0.4, 0.7, 0.0).normalize()),
        section: SectionAxes::fixture(1.0, lean.z, Tol::witness()),
    };
    for r in [2.25, 1.75] {
        let rim = ellipse([2.35, -0.2, 1.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], r, r);
        let cos: f64 = (1.0 - 4.0 - r * r) / (4.0 * r);
        let meets = cos.acos();
        // The wall's distance along the rim grows by this a radian there.
        let rate = 2.0 * r * meets.sin();
        for past in [0.0, 5.0] {
            let t = meets + past * band().zero() / rate;
            // What runs on from five `ε` past the wall meets it nowhere.
            let on = if past > 0.0 { Said::Gap } else { Said::Walked };
            for (span, want) in [
                ((0.0, t), Said::Walked),
                ((-t, t), Said::Walked),
                ((t - 0.1, t), Said::Walked),
                ((t, PI), on),
                ((t, t + 0.1), on),
            ] {
                let read = said(&rim, span, &wall).0;
                assert_eq!(read, want, "{r}, {past} ε past, {span:?}");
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
            for (over, want) in [
                (0.0, Said::On),
                // Every point within `Kε`, and some past `ε`.
                (5.0 * zero, Said::Gap),
                (100.0 * zero, Said::Walked),
            ] {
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

/// **A point's floor is under its distance from the wall**: random points about walls from round to forty times as
/// long as wide.
///
/// Mutant, red: the longer semi-axis for the shorter in the floor.
#[test]
fn a_points_floor_is_under_its_distance_from_the_wall() {
    let mut rng = test_utils::fuzz::start("elliptic-wall-point-floor");
    for case in 0..test_utils::fuzz::scaled(2000) {
        let axis = unit(|lo, hi| rng.range(lo, hi));
        let semi = [rng.log_uniform(0.05, 2.0), rng.log_uniform(0.05, 2.0)];
        let post = Post::new(Point3::new(0.3, -0.2, 0.5), axis, semi);
        let p = post.at([
            rng.range(-2.0, 2.0) * semi[0],
            rng.range(-2.0, 2.0) * semi[1],
            0.3,
        ]);
        let floor = crate::elliptic_wall::Wall::of(&post.frame, semi, |x| x).point_floor(p);
        let off = post.distance(p).abs();
        assert!(
            floor <= off * (1.0 + 1e-9) + 1e-14 && floor >= 0.0,
            "case {case}, {semi:?}: a floor of {floor}, {off} off ({})",
            test_utils::fuzz::replay()
        );
    }
}

/// **What the walk steps along a conic is the wall's form, and its bounds
/// hold**: the value and three derivatives against the form written out and
/// its harmonics, the fourth derivative nowhere past its bound and near it
/// somewhere, and over a cell no point's form past its ceiling times the
/// point's distance from the wall.
///
/// Each conic's cells are one about any parameter, up to half a radian
/// either way, and one about its point nearest the wall's axis, up to a
/// radian and a half: the form and its slope are least there, and over the
/// cell they grow past what they read at its middle.
///
/// Mutants, each red: the second harmonic taken once for sixteen times in
/// the bound; the ceiling read at the middle alone, its slope's growth and
/// its form's both left out; the greater semi-axis for the shorter in it.
#[test]
fn the_walks_step_and_its_bounds_hold_along_a_conic() {
    use crate::conic_distance::{ConicDistance, Surface as On};
    let mut rng = test_utils::fuzz::start("round-span-elliptic-step");
    let mut tightest = 0.0_f64;
    for case in 0..test_utils::fuzz::scaled(300) {
        let axis = unit(|lo, hi| rng.range(lo, hi));
        let semi = [rng.log_uniform(0.05, 2.0), rng.log_uniform(0.05, 2.0)];
        let post = Post::new(Point3::new(0.3, -0.2, 0.5), axis, semi);
        let far = semi[0].max(semi[1]);
        let centre = post.at([
            rng.range(-1.5, 1.5) * semi[0],
            rng.range(-1.5, 1.5) * semi[1],
            0.3,
        ]);
        let (n, u) = (
            unit(|lo, hi| rng.range(lo, hi)).to_array(),
            unit(|lo, hi| rng.range(lo, hi)).to_array(),
        );
        let big = far * rng.log_uniform(0.05, 3.0);
        let carrier = ellipse(centre.to_array(), n, u, big, big * rng.range(0.2, 1.0));
        let conic = carrier.conic().unwrap();
        let wall = On::of(&post.wall()).unwrap();
        let walked = ConicDistance::new(conic, wall);
        let form = |t: f64| {
            let q = carrier.eval(t) - post.frame.origin();
            let (x, y) = (
                q.dot(post.frame.u_ref()) / semi[0],
                q.dot(post.frame.v_ref()) / semi[1],
            );
            x * x + y * y - 1.0
        };
        // Its harmonics, exact for a polynomial of degree two.
        let harmonic = |k: i32| {
            (0..8).fold((0.0, 0.0), |(c, s), j| {
                let t = TAU * f64::from(j) / 8.0;
                let (sin, cos) = (f64::from(k) * t).sin_cos();
                (c + form(t) * cos / 4.0, s + form(t) * sin / 4.0)
            })
        };
        let parts = [(1.0, harmonic(1)), (2.0, harmonic(2))];
        let size = 1.0 + parts.iter().map(|(_, (c, s))| c.hypot(*s)).sum::<f64>();
        let nth = |t: f64, order: i32| {
            parts
                .iter()
                .map(|&(k, (c, s))| {
                    let at = k * t + f64::from(order) * FRAC_PI_2;
                    k.powi(order) * (c * at.cos() + s * at.sin())
                })
                .sum::<f64>()
        };
        let t = rng.range(-PI, PI);
        let jet = walked.step_jet(t);
        let what = format!("case {case} ({})", test_utils::fuzz::replay());
        assert!((jet[0] - form(t)).abs() <= 1e-13 * size, "{what}: {jet:?}");
        for (order, read) in (1..4).zip(&jet[1..]) {
            let want = nth(t, order);
            assert!((read - want).abs() <= 1e-11 * size, "{what}: {read} {want}");
        }
        let bound = walked.step_fourth(2);
        let most = (0..256)
            .map(|k| nth(TAU * f64::from(k) / 256.0, 4).abs())
            .fold(0.0, f64::max);
        assert!(most <= bound * (1.0 + 1e-9), "{what}: {most} over {bound}");
        tightest = tightest.max(most / bound);
        let nearest = (0..64)
            .map(|k| TAU * f64::from(k) / 64.0)
            .min_by(|&a, &b| form(a).total_cmp(&form(b)))
            .unwrap();
        for (t, w) in [
            (t, rng.log_uniform(1e-3, 0.5)),
            (nearest, rng.range(0.3, 1.5)),
        ] {
            let ceiling = walked.step_per_metre(wall.step().unwrap(), t, w);
            for k in 0..=16 {
                let at = t - w + w * f64::from(k) / 8.0;
                let (f, d) = (form(at).abs(), post.distance(carrier.eval(at)).abs());
                assert!(
                    f <= ceiling * d * (1.0 + 1e-9) + 1e-12 * size,
                    "{what}: {f} past {ceiling} by {d} at {at} of {t} ± {w}"
                );
            }
        }
    }
    assert!(tightest > 0.9, "the bound is nowhere near: {tightest}");
}
