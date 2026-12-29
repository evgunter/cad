//! **What a run joins over a box, it joins at every member** ([`super::over_members`]):
//! two ends some tens of zeros apart along a shallow run, which one pair of a box
//! may read as one meeting and the next as two. A box that answers with nothing
//! left open answers as each of its members, and each of them answers.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_face/carrier_distance.rs",
];

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, TAU};

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, MarginDiag, Point3, Real, Size, UnitVec3, Vec3};
use test_utils::fuzz;

use super::found_meeting_rows::over_a_box;
use super::{
    Hit, Meeting, MeetingKind, Span, SpanEnd, Stand, meet, over_members, stands_on, stretches,
};

const Z: f64 = 1e-9;

/// A line, a circle or an ellipse in the plane `z = 0`.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// Through a point, at an angle from `x`.
    Line([f64; 2], f64),
    /// Its centre, its semi-axes, and its first axis' angle from `x`.
    Round([f64; 2], [f64; 2], f64),
}

/// Two curves and their spans. The first is moved: along `x` or `y`, turned about the
/// origin's `z`, or its first semi-axis longer (`y`, on a line).
#[derive(Clone, Copy, Debug)]
struct Pair {
    curves: [Shape; 2],
    spans: [(f64, f64); 2],
    moved: Moved,
    flip: bool,
}

#[derive(Clone, Copy, Debug)]
enum Moved {
    Slid,
    Along,
    Turned,
    Longer,
}

/// How many meetings and where, `None` where it refuses, and the readings open.
type Said = (Option<Vec<[u8; 2]>>, usize);

impl Pair {
    fn read<T: StoresFoot>(&self, by: T) -> Said {
        let k = T::from_f64;
        let still = T::zero();
        let curve = |shape: Shape, [slid, along, turned, longer]: [T; 4]| {
            let (s, c) = (turned.sin(), turned.cos());
            let at = |[x, y]: [f64; 2]| {
                Point3::new(
                    k(x) * c - k(y) * s + slid,
                    k(x) * s + k(y) * c + along,
                    still,
                )
            };
            let way = |angle: f64| {
                let (y, x) = angle.sin_cos();
                Vec3::new(k(x) * c - k(y) * s, k(x) * s + k(y) * c, still)
            };
            match shape {
                Shape::Line(from, angle) => Curve3::line(at(from), UnitVec3::along(way(angle))),
                Shape::Round(centre, [a, b], angle) => {
                    let frame = Frame::new(at(centre), Vec3::unit_z(), way(angle));
                    let (first, second) = (Size::fixture(k(a) + longer), Size::fixture(k(b)));
                    if a == b {
                        Curve3::Circle(Circle::new(frame, first))
                    } else {
                        Curve3::Ellipse(Ellipse::new(frame, first, second))
                    }
                }
            }
        };
        let by = match (self.moved, self.curves[0]) {
            (Moved::Slid, _) => [by, still, still, still],
            (Moved::Turned, _) => [still, still, by, still],
            (Moved::Longer, Shape::Round(..)) => [still, still, still, by],
            _ => [still, by, still, still],
        };
        let own = curve(self.curves[0], by);
        let other = curve(self.curves[1], [still; 4]);
        let [(a0, a1), (b0, b1)] = self.spans;
        let own = Span::new(&own, (k(a0), k(a1)));
        let other = Span::new(&other, (k(b0), k(b1)));
        let band = Band::new(Z, 10.0 * Z).unwrap();
        let bracket = Bracket::open();
        let met = if self.flip {
            meet(&other, &own, band)
        } else {
            meet(&own, &other, band)
        };
        let place = |hit: Hit<T>| match hit {
            Hit::On { .. } => b'o',
            Hit::End(SpanEnd::Start) => b'S',
            Hit::End(SpanEnd::Stop) => b'T',
        };
        let places = met.ok().map(|met| {
            let mut all: Vec<_> = (met.points.iter())
                .map(|m| [place(m.on_a), place(m.on_b)])
                .collect();
            all.sort_unstable();
            all
        });
        (places, bracket.finish().escalations.len())
    }
}

/// **A box joins no two ends that a member keeps apart**: an ellipse's stop on
/// a line, 34 zeros past the line's own start, the ellipse's first axis boxed
/// to a ten-thousandth past where the `f64` run between them stops proving.
/// The middle answers one meeting; the member at its end does not, and
/// refuses. Red where the run is read from the one place that the search held
/// for the whole box: the box then answers one meeting, with nothing open.
#[test]
fn a_box_joins_no_ends_that_a_member_keeps_apart() {
    let pose = Pair {
        curves: [
            Shape::Round(
                [1.305_382_041_177_541_4, -0.084_833_464_467_998_33],
                [1.134_869_080_252_843_4, 0.885_301_739_823_648_7],
                -2.639_529_157_002_147_3,
            ),
            Shape::Line(
                [0.137_229_352_378_272_94, -0.746_649_370_581_941_9],
                (-0.360_512_038_784_329_7_f64).atan2(0.932_754_560_370_286_3),
            ),
        ],
        spans: [
            (-0.337_110_493_470_289_2, 0.562_889_506_529_710_8),
            (0.594_119_412_594_766_5, 1.494_119_446_501_673_4),
        ],
        moved: Moved::Longer,
        flip: true,
    };
    let half = 5.475_157_193_601_132_5e-11;
    let middle = pose.read(0.0);
    assert_eq!((middle.0.map(|all| all.len()), middle.1), (Some(1), 0));
    assert_eq!(pose.read(-half).0, None, "a member refuses");
    let wide = pose.read(Interval::from_bounds(-half, half));
    let leaf = over_a_box(0.0, half, |p| pose.read(p));
    for (over, (answer, open)) in [("a box", wide), ("a leaf's box", leaf)] {
        assert!(answer.is_none() || open > 0, "{over}: {answer:?}");
    }
}

/// A round curve through the origin along `x`, bending to `y`, with its
/// parameter there and its speed.
fn round(rng: &mut fuzz::Rng, circle: bool) -> (Shape, f64, f64) {
    let a = rng.log_uniform(0.05, 3.0);
    let b = if circle {
        a
    } else {
        a * rng.log_uniform(0.2, 0.95)
    };
    let t = [0.0, FRAC_PI_2, rng.range(0.0, TAU)][rng.below(3)];
    let (s, c) = t.sin_cos();
    let (dx, dy) = (-a * s, b * c);
    let turn = -dy.atan2(dx);
    let (ts, tc) = turn.sin_cos();
    let (x, y) = (a * c, b * s);
    let centre = [-(x * tc - y * ts), -(x * ts + y * tc)];
    (Shape::Round(centre, [a, b], turn), t, dx.hypot(dy))
}

/// Two curves through about one point there, all but along each other, the one
/// starting some tens of zeros before the other stops.
fn drawn(rng: &mut fuzz::Rng) -> Pair {
    let x = rng.log_uniform(8.0, 200.0) * Z;
    let (own, at) = match rng.below(3) {
        0 => (Shape::Line([0.0, 0.0], 0.0), 0.0),
        kind => {
            let (own, at, _) = round(rng, kind == 1);
            (own, at)
        }
    };
    let circle = rng.below(3) == 0;
    let (other, on_other, other_speed) = round(rng, circle);
    // At one of its ends the run is all but as wide as it is shown to join at:
    // the zero over `√2` (`run_on_curve`).
    let (near, far) = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
    let most = Z * FRAC_1_SQRT_2 * (1.0 - rng.log_uniform(1e-4, 0.3)) / near.abs().max(far.abs());
    let (lean, off) = ((far - near) * most / x, near * most);
    let leant = |[px, py]: [f64; 2]| {
        let (s, c) = lean.sin_cos();
        [px * c - py * s, px * s + py * c + off]
    };
    let own = match own {
        Shape::Line(from, angle) => Shape::Line(leant(from), angle + lean),
        Shape::Round(centre, axes, angle) => Shape::Round(leant(centre), axes, angle + lean),
    };
    let long = rng.range(0.1, 0.9);
    let spans = [
        (at, at + long),
        (on_other - long, on_other + x / other_speed),
    ];
    let back = [
        (at - long, at),
        (on_other - x / other_speed, on_other + long),
    ];
    Pair {
        curves: [own, other],
        spans: if rng.below(2) == 0 { spans } else { back },
        moved: [Moved::Slid, Moved::Along, Moved::Turned, Moved::Longer][rng.below(4)],
        flip: rng.below(2) == 0,
    }
}

/// **A box about two ends that a shallow run joins answers as its members**:
/// lines, circles and ellipses against circles and ellipses, one quantity of a
/// pair boxed so that the box ends just past where the `f64` answer turns, or
/// just short of it. A member that refuses counts against a box that answers
/// with nothing left open. Red where a run is read from one place for a box: at
/// one seed in eight of this size, and at each of eight drawn 24 times as far.
/// [`a_box_joins_no_ends_that_a_member_keeps_apart`] holds it at every run.
#[test]
fn a_box_about_two_ends_answers_as_its_members() {
    let mut rng = fuzz::start("a_box_about_two_ends_answers_as_its_members");
    let (mut closed, mut turns) = (0, 0);
    for _ in 0..fuzz::scaled(500) {
        let pair = drawn(&mut rng);
        let middle = pair.read(0.0);
        if middle.0.is_none() || middle.1 > 0 {
            continue;
        }
        let side = [1.0, -1.0][rng.below(2)];
        let turned = |by: f64| pair.read(side * by) != middle;
        let Some(mut hi) = (0..24)
            .map(|k| 1e-3 * Z * 2f64.powi(k))
            .find(|&by| turned(by))
        else {
            continue;
        };
        turns += 1;
        let mut lo = 0.0;
        for _ in 0..20 {
            let by = 0.5 * (lo + hi);
            if turned(by) { hi = by } else { lo = by }
        }
        let past = rng.log_uniform(1e-6, 3e-2);
        let half = if rng.below(4) == 0 {
            lo * (1.0 - past)
        } else {
            hi * (1.0 + past)
        };
        let boxed = pair.read(Interval::from_bounds(-half, half));
        if boxed.0.is_none() || boxed.1 > 0 {
            continue;
        }
        closed += 1;
        for by in [-1.0, -0.999, -0.5, 0.0, 0.5, 0.999, 1.0] {
            let member = pair.read(by * half);
            assert_eq!(
                member.0,
                boxed.0,
                "at {by} of {half:e}, {pair:?}, {}",
                fuzz::replay()
            );
        }
    }
    println!("{turns} turns, {closed} boxes answer");
}

fn on<T>(t: T) -> Hit<T> {
    Hit::On {
        t,
        margin: MarginDiag::value(0.0),
    }
}

/// **A meeting's place over a box holds every member's foot and no more than it
/// has to**: a point beside an ellipse, boxed along it, whose foot is held at
/// the middle's. A polished pair's holds its charge too, over the speed, and a
/// span's end is one parameter. Red where the foot's shift is left out, or the
/// pair's charge.
#[test]
fn a_meetings_place_over_a_box_holds_every_members() {
    fn oval<T: StoresFoot>() -> Curve3<T> {
        let k = T::from_f64;
        let frame = Frame::new(
            Point3::new(k(0.0), k(0.0), k(0.0)),
            Vec3::unit_z(),
            Vec3::unit_x(),
        );
        Curve3::Ellipse(Ellipse::new(
            frame,
            Size::fixture(k(2.0)),
            Size::fixture(k(1.0)),
        ))
    }
    let (at, wide): (f64, f64) = (0.7, 1e-8);
    let own = oval::<f64>();
    let (p, d) = own.ders1(at);
    let way = d * (1.0 / d.norm());
    let boxed = oval::<Interval>();
    let span = Span::new(&boxed, (Interval::from_f64(0.0), Interval::from_f64(1.0)));
    let over = Interval::from_bounds(-wide, wide);
    let point = {
        let k = Interval::from_f64;
        let along = Vec3::new(k(way.x), k(way.y), k(way.z));
        Point3::new(k(p.x), k(p.y), k(p.z)) + along * over
    };
    let held = on(Interval::from_f64(at));
    let place = |members: f64| over_members(&span, held, (point, Interval::from_f64(members)));
    let own_span = Span::new(&own, (0.0, 1.0));
    let band = Band::new(Z, 10.0 * Z).unwrap();
    for by in [-1.0, -0.5, 0.5, 1.0] {
        let foot = own_span.foot(p + way * (by * wide), at, band).seed();
        let place = place(0.0);
        assert!(place.lo() <= foot && foot <= place.hi(), "{by}: {place:?}");
    }
    let shift = wide / d.norm();
    assert!(
        place(0.0).hi() - at < 3.0 * shift,
        "no wider than it has to"
    );
    let charge = 1e-6;
    assert!(place(charge).hi() - at >= charge / d.norm(), "the charge");
    let end = over_members(
        &span,
        Hit::End(SpanEnd::Stop),
        (point, Interval::from_f64(charge)),
    );
    assert_eq!((end.lo(), end.hi()), (1.0, 1.0));
}

/// **Two meetings are parted between the places that hold every member's**: the
/// second line crosses the first where some member's halfway point is, and not
/// where the held places' is. Red where the halfway point is taken of those.
#[test]
fn two_stretches_are_parted_between_every_members_places() {
    let k = Interval::from_f64;
    let line = |x: f64, way| Curve3::line(Point3::new(k(x), k(0.0), k(0.0)), way);
    let along = line(0.0, UnitVec3::exact_x());
    let across = line(0.55, UnitVec3::exact_y());
    let a = Span::new(&along, (k(-1.0), k(2.0)));
    let b = Span::new(&across, (k(-1.0), k(1.0)));
    let points = [0.0, 1.0].map(|t| Meeting {
        point: along.eval(k(t)),
        on_a: on(k(t)),
        on_b: on(k(0.0)),
        kind: MeetingKind::Crossing,
    });
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let parted = |by: f64| {
        let places: Vec<_> = stands_on((&a, &b), &points, &[k(0.0); 2])
            .into_iter()
            .map(|[on_a, on_b]| {
                let over = on_a.over + Interval::from_bounds(-by, by);
                [Stand { over, ..on_a }, on_b]
            })
            .collect();
        stretches((&a, &places), &b, (&points, &[0, 1]), band).is_ok()
    };
    assert!(parted(0.01), "every halfway point is off the other line");
    assert!(!parted(0.1), "some member's is on it");
}
