//! **What a run joins over a box, it joins at every member**
//! ([`super::every_members_place`]):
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
use geom_core::solved::Reach;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, MarginDiag, Point3, Real, Size, UnitVec3, Vec3};
use test_utils::fuzz;

use super::found_meeting_rows::over_a_box;
use super::on_surface::Charted;
use super::one_spline_rows::spline;
use super::{
    Candidate, Found, Hit, InOnePlane, Meeting, MeetingKind, Members, Root, Span, SpanEnd, Stand,
    WindowBound, WindowSpans, every_members_place, meet, run_from, stands_on, stretches,
};

const Z: f64 = 1e-9;

/// One box at least of this many about a turn answers, in the draw.
const FLOOR: usize = 20;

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
/// pair boxed so that the box ends just past where the `f64` answer turns, which
/// few answer, or some of the way there, which most do. A member that refuses
/// counts against a box that answers with nothing left open. Red where a run is
/// read from one place for a box, at some seeds alone:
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
        let half = if rng.below(2) == 0 {
            lo * rng.range(0.05, 0.99)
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
    assert!(FLOOR * closed > turns, "{closed} boxes of {turns} answer");
}

fn on<T>(t: T) -> Hit<T> {
    Hit::On {
        t,
        margin: MarginDiag::value(0.0),
        members: Members::Enclosed,
    }
}

/// The ellipse of semi-axes `a` and `b`, or the circle where they are one, with
/// its first axis at `angle`.
fn turned<T: StoresFoot>(centre: [f64; 2], [a, b]: [f64; 2], angle: f64) -> Curve3<T> {
    let k = T::from_f64;
    let (y, x) = angle.sin_cos();
    let frame = Frame::new(
        Point3::new(k(centre[0]), k(centre[1]), k(0.0)),
        Vec3::unit_z(),
        Vec3::new(k(x), k(y), k(0.0)),
    );
    let (first, second) = (Size::fixture(k(a)), Size::fixture(k(b)));
    if a == b {
        Curve3::Circle(Circle::new(frame, first))
    } else {
        Curve3::Ellipse(Ellipse::new(frame, first, second))
    }
}

fn band() -> Band {
    Band::new(Z, 10.0 * Z).unwrap()
}

/// **A meeting's place over a box holds every member's foot and no more than it
/// has to**: a point beside an ellipse, boxed along it, whose foot is held at
/// the middle's. What more it is said to reach is added, over the speed, and a
/// span's end is one parameter. Red where the reach that the foot's search
/// proved is dropped, or the one that is added, or the larger is taken for the two.
#[test]
fn a_meetings_place_over_a_box_holds_every_members() {
    let (at, wide): (f64, f64) = (0.7, 1e-10);
    let own = turned::<f64>([0.0; 2], [2.0, 1.0], 0.0);
    let (p, d) = own.ders1(at);
    let way = d * (1.0 / d.norm());
    let boxed = turned::<Interval>([0.0; 2], [2.0, 1.0], 0.0);
    let k = Interval::from_f64;
    let span = Span::new(&boxed, (k(0.0), k(1.0)));
    let over = Interval::from_bounds(-wide, wide);
    let along = Vec3::new(k(way.x), k(way.y), k(way.z));
    let point = Point3::new(k(p.x), k(p.y), k(p.z)) + along * over;
    let hit = span.contact(point, k(at), band()).unwrap().unwrap();
    let place = every_members_place(&span, hit);
    let own_span = Span::new(&own, (0.0, 1.0));
    for by in [-1.0, -0.5, 0.5, 1.0] {
        let foot = own_span.foot(p + way * (by * wide), at, band()).seed();
        assert!(place.lo() <= foot && foot <= place.hi(), "{by}: {place:?}");
    }
    let shift = wide / d.norm();
    let wide = place.hi() - at;
    assert!(wide < 8.0 * shift, "{wide:e} against {shift:e}");
    // The two are of one size, so that neither alone holds their sum.
    let more = wide * d.norm();
    let reaching = |hit: Hit<Interval>| hit.reaching(Members::Within(Reach::metres(more)));
    let place = every_members_place(&span, reaching(hit));
    let both = place.hi() - at;
    assert!(
        both >= 1.99 * wide,
        "what more it reaches: {both:e}, {wide:e}"
    );
    let end = every_members_place(&span, reaching(Hit::End(SpanEnd::Stop)));
    assert_eq!((end.lo(), end.hi()), (1.0, 1.0));
}

/// **How far a member's can lie goes with the meeting that is listed**: a
/// polished pair's by its window, and a touch's by its spread. Red where either
/// is dropped on the way to the list.
#[test]
fn a_candidates_reach_goes_with_its_meeting() {
    let k = Interval::from_f64;
    let far = 1e-6;
    let line = |way| Curve3::line(Point3::origin(), way);
    let (along, across) = (line(UnitVec3::exact_x()), line(UnitVec3::exact_y()));
    let whole = (k(-1.0), k(1.0));
    let (a, b) = (Span::new(&along, whole), Span::new(&across, whole));
    let window = WindowBound {
        floor: k(f64::NEG_INFINITY),
        reach: k(f64::INFINITY),
        bend: k(f64::INFINITY),
        members: k(far),
        spans: WindowSpans::Held,
    };
    let at = |bound, members| Candidate {
        point: Point3::origin(),
        ta: k(0.0),
        tb: k(0.0),
        bound,
        root: Root::Own,
        members,
    };
    let mut listed = [Found::default(), Found::default(), Found::default()];
    listed[0].read_posed(&a, &b, at(Some(window), window.of_both()), band());
    let touch = at(None, [Members::Within(Reach::metres(far)); 2]);
    listed[1].read(&a, &b, touch, band());
    listed[2].read_placed(&a, &b, touch, band());
    let labels = ["a pair", "a touch", "a touch of two in one plane"];
    for (label, found) in labels.into_iter().zip(listed) {
        let place = every_members_place(&a, found.points[0].on_a);
        assert!(
            place.lo() <= -far && far <= place.hi(),
            "{label}: {place:?}"
        );
    }
}

/// **A polished pair's place over a box holds each member's**: a spline that a line
/// crosses, found by the walk, and two ellipses that cross where their planes do, at
/// a small angle, found by the pose. The second is slid, and the pair is polished at
/// the middle of the box. Red where either leaves its window's bound out.
#[test]
fn a_polished_pairs_place_over_a_box_holds_every_members() {
    fn read<T: StoresFoot>(slid: T, pose: bool) -> Vec<[T; 2]> {
        let k = T::from_f64;
        let (first, second) = if pose {
            let tilted = |x: f64, y: T, tilt: f64, b: f64| {
                let (up, side) = (k(tilt.cos()), k(tilt.sin()));
                let frame = Frame::new(
                    Point3::new(k(x), y, k(0.0)),
                    Vec3::new(k(0.0), k(0.0) - side, up),
                    Vec3::unit_x(),
                );
                Curve3::Ellipse(Ellipse::new(
                    frame,
                    Size::fixture(k(1.0)),
                    Size::fixture(k(b)),
                ))
            };
            (tilted(0.0, k(0.0), 0.0, 0.9), tilted(0.0, slid, 0.2, 0.6))
        } else {
            let net = [[0.0, 0.0], [0.4, 0.9], [0.8, -0.7], [1.2, 0.5]];
            let net = net.map(|[x, y]| Point3::new(k(x), k(y), k(0.0)));
            let line = Curve3::line(
                Point3::new(k(0.5) + slid, k(-1.0), k(0.0)),
                UnitVec3::exact_y(),
            );
            (spline(3, net.to_vec(), &[1.0; 4]), line)
        };
        let spans = if pose {
            [(-0.5, 0.5); 2]
        } else {
            [(0.0, 1.0), (0.0, 2.0)]
        };
        let [a, b] = [(&first, spans[0]), (&second, spans[1])]
            .map(|(c, (from, to))| Span::new(c, (k(from), k(to))));
        let met = meet(&a, &b, band()).unwrap();
        let place = |m: &Meeting<T>| {
            [
                every_members_place(&a, m.on_a),
                every_members_place(&b, m.on_b),
            ]
        };
        met.points.iter().map(place).collect()
    }
    let half = 1e-10;
    for pose in [false, true] {
        let held = read(Interval::from_bounds(-half, half), pose);
        assert_eq!(held.len(), 1, "{pose}");
        for by in [-1.0, -0.5, 0.5, 1.0] {
            let own = read(by * half, pose);
            assert_eq!(own.len(), 1, "{pose}, {by}");
            for (own, held) in own[0].iter().zip(held[0]) {
                let holds = held.lo() <= *own && *own <= held.hi();
                assert!(
                    holds && held.hi() - held.lo() < 1e-6,
                    "{pose}, {by}: {own:e}, {held:?}"
                );
            }
        }
    }
}

/// Two ellipses about one centre in one plane, the first slid along `x`: each
/// meeting's places on both. The second is the first unslid where they are to be
/// `one` curve.
fn places_in_one_plane<T: StoresFoot>(slid: T, spans: [[f64; 2]; 2], one: bool) -> Vec<[T; 2]> {
    let k = T::from_f64;
    let up = || Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let oval = |x: T, axes: [f64; 2]| {
        let frame = Frame::new(
            Point3::new(x, k(0.0), k(0.0)),
            Vec3::unit_z(),
            Vec3::unit_x(),
        );
        let [a, b] = axes.map(|r| Size::fixture(k(r)));
        Curve3::Ellipse(Ellipse::new(frame, a, b))
    };
    let first = oval(slid, [1.0, 0.6]);
    let second = oval(k(0.0), if one { [1.0, 0.6] } else { [0.7, 0.9] });
    let [a, b] = [(&first, spans[0]), (&second, spans[1])]
        .map(|(c, [from, to])| Span::new(c, (k(from), k(to))));
    let key = crate::keys::SurfaceKey::default();
    let plane = Charted::record(key, &geom::Surface::Plane { frame: up() });
    let pair = InOnePlane::on_record(&plane, [(key, a), (key, b)]).unwrap();
    let met = pair.meet(band()).unwrap();
    let place = |m: &Meeting<T>| {
        [
            every_members_place(&a, m.on_a),
            every_members_place(&b, m.on_b),
        ]
    };
    met.points.iter().map(place).collect()
}

/// **A place on the second of two ellipses given in one plane holds each
/// member's**, a crossing's and a shared run's middle: it is the foot of the
/// first's point, one number over a box. Red where the search's reach is dropped
/// of either.
#[test]
fn a_place_on_the_second_ellipse_of_a_plane_holds_every_members() {
    let half = 1e-10;
    for (label, spans, one) in [
        ("a crossing", [[0.1, 1.5]; 2], false),
        ("a run inside the second", [[0.3, 1.1], [0.1, 1.4]], true),
        ("a run inside the first", [[0.1, 1.4], [0.3, 1.1]], true),
        ("a run of a part of each", [[0.1, 1.1], [0.3, 1.4]], true),
        ("a run on the closed first", [[0.0, TAU], [0.3, 1.1]], true),
        ("a run on the closed second", [[0.3, 1.1], [0.0, TAU]], true),
    ] {
        let held = places_in_one_plane(Interval::from_bounds(-half, half), spans, one);
        let widest = held.iter().flatten().map(|p| p.hi() - p.lo());
        assert!(
            widest.fold(0.0, f64::max) < 40.0 * half,
            "{label}: {held:?}"
        );
        // The run's middle, and its two ends.
        assert_eq!(held.len(), if one { 3 } else { 1 }, "{label}");
        for by in [-1.0, -0.5, 0.5, 1.0] {
            let own = places_in_one_plane(by * half, spans, one);
            assert_eq!(own.len(), held.len(), "{label}, {by}");
            for (own, held) in own.iter().flatten().zip(held.iter().flatten()) {
                let holds = held.lo() <= *own && *own <= held.hi();
                assert!(holds, "{label}, {by}: {own:e}, {held:?}");
            }
        }
    }
}

/// **The place of a touch over a box holds each member's**: a circle that an
/// ellipse touches inside, slid by less than a hundredth of the zero. The touch
/// is placed at the middle of a bracket, one number for the box. Red where its
/// spread is not on the candidate.
#[test]
fn a_touchs_place_over_a_box_holds_every_members() {
    fn read<T: StoresFoot>(slid: T) -> [T; 2] {
        let k = T::from_f64;
        let radius = 0.247_104;
        let axes = [0.325_232, 0.135_091];
        let round = Curve3::Circle(Circle::new(
            Frame::new(
                Point3::new(slid, k(axes[1] - radius), k(0.0)),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            Size::fixture(k(radius)),
        ));
        let oval = turned::<T>([0.0; 2], axes, 0.0);
        let near = (k(FRAC_PI_2 - 0.4), k(FRAC_PI_2 + 0.4));
        let (a, b) = (Span::new(&oval, near), Span::new(&round, near));
        let met = meet(&a, &b, band()).unwrap();
        let [touch] = &met.points[..] else {
            panic!("{met:?}")
        };
        assert!(matches!(touch.kind, MeetingKind::Touch { .. }), "{touch:?}");
        [
            every_members_place(&a, touch.on_a),
            every_members_place(&b, touch.on_b),
        ]
    }
    let half = 4.8e-12;
    let places = read(Interval::from_bounds(-half, half));
    for by in [-1.0, -0.3, 0.0, 0.3, 1.0] {
        for (place, own) in places.iter().zip(read(by * half)) {
            assert!(
                place.lo() <= own && own <= place.hi(),
                "{by}: {own:e}, {place:?}"
            );
        }
    }
}

/// **A box answers as its members where a root is an enclosure already**: an
/// ellipse's arc and a circle's in one plane that cross twice within the zero,
/// at no width and at a small one. Red where a root solved over the box is
/// widened by a search's reach, which it has none of: the run to it is then not
/// shown at any width.
#[test]
fn a_root_solved_over_a_box_is_no_wider_than_it_was() {
    let own: ([f64; 2], [f64; 2], f64) = (
        [-0.032_337_668_801_299_13, 0.079_664_239_225_239_78],
        [0.105_313_083_657_058_67, 0.070_339_060_862_563_11],
        2.644_153_131_069_185,
    );
    let other = ([0.0, 0.103_388_944_193_862_8], [0.103_388_944_193_862_8; 2]);
    for half in [0.0, 1e-13] {
        let k = Interval::from_f64;
        let slid = Vec3::new(Interval::from_bounds(-half, half), k(0.0), k(0.0));
        let Curve3::Ellipse(oval) = turned::<Interval>(own.0, own.1, own.2) else {
            unreachable!("an ellipse")
        };
        let frame = oval.frame().with_origin(oval.frame().origin() + slid);
        let (first, second) = (Size::fixture(k(own.1[0])), Size::fixture(k(own.1[1])));
        let oval = Curve3::Ellipse(Ellipse::new(frame, first, second));
        let round = turned::<Interval>(other.0, other.1, -FRAC_PI_2);
        let a = Span::new(
            &oval,
            (k(1.953_392_613_551_514_3), k(2.254_154_801_565_527)),
        );
        let b = Span::new(&round, (k(-0.000_507_076_683_424_603_3), k(0.3)));
        let key = crate::keys::SurfaceKey::default();
        let frame = Frame::new(
            Point3::new(k(0.0), k(0.0), k(0.0)),
            Vec3::unit_z(),
            Vec3::unit_x(),
        );
        let plane = super::on_surface::Charted::record(key, &geom::Surface::Plane { frame });
        let pair = InOnePlane::on_record(&plane, [(key, a), (key, b)]).unwrap();
        let met = pair.meet(band()).map(|met| met.points.len());
        assert_eq!(met.as_ref().ok(), Some(&1), "± {half:e}: {met:?}");
    }
}

/// **A run joins two ends only where its place on the other curve is held too**:
/// a line's start on an arc, and the arc's stop fifty zeros along the line. The
/// arc goes from the one to the other, or round the rest of its circle, and which
/// is read halfway on it. Red where that is read between the held places.
#[test]
fn a_run_joins_only_where_the_other_curves_place_is_every_members() {
    let k = Interval::from_f64;
    let run = 50.0 * Z;
    let along = Curve3::line(Point3::origin(), UnitVec3::exact_x());
    let round = turned::<Interval>([0.0, 1.0], [1.0; 2], -FRAC_PI_2);
    let own = Span::new(&along, (k(0.0), k(1.0)));
    let other = Span::new(&round, (k(-1.0), k(run)));
    let joined = |by: f64| {
        let wide = |t: f64| k(t) + Interval::from_bounds(-by, by);
        let stand = |hit: Hit<Interval>, over| Stand { hit, over };
        let start = stand(Hit::End(SpanEnd::Start), k(0.0));
        let stop = stand(Hit::End(SpanEnd::Stop), k(run));
        let on = [
            [start, stand(on(k(0.0)), wide(0.0))],
            [stand(on(k(run)), k(run)), stop],
        ];
        run_from(&own, SpanEnd::Start, &other, &on, band())
    };
    assert_eq!(joined(0.0), [(0, 1)]);
    assert_eq!(joined(1.0), [], "some member's halfway point is far off");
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
    let parted = |by: f64| {
        let places: Vec<_> = stands_on((&a, &b), &points)
            .into_iter()
            .map(|[on_a, on_b]| {
                let over = on_a.over + Interval::from_bounds(-by, by);
                [Stand { over, ..on_a }, on_b]
            })
            .collect();
        stretches((&a, &places), &b, (&points, &[0, 1]), band()).is_ok()
    };
    assert!(parted(0.01), "every halfway point is off the other line");
    assert!(!parted(0.1), "some member's is on it");
}

/// **And so round the seam of a closed span**: two meetings either side of a
/// circle's seam, a tenth past it between them, and a line that crosses the circle
/// a twentieth past that. Red where the way over the seam is halved between the held places.
#[test]
fn two_stretches_are_parted_over_a_seam_between_every_members_places() {
    let k = Interval::from_f64;
    let round = turned::<Interval>([0.0; 2], [1.0; 2], 0.0);
    let (y, x) = 0.15_f64.sin_cos();
    let out = UnitVec3::along(Vec3::new(k(x), k(y), k(0.0)));
    let across = Curve3::line(Point3::new(k(x), k(y), k(0.0)), out);
    let a = Span::new(&round, (k(0.0), k(TAU))).endless();
    let b = Span::new(&across, (k(-0.5), k(0.5)));
    let points = [0.6, TAU - 0.4].map(|t| Meeting {
        point: round.eval(k(t)),
        on_a: on(k(t)),
        on_b: on(k(0.0)),
        kind: MeetingKind::Crossing,
    });
    let parted = |by: f64| {
        let wide = |[on_a, on_b]: [Stand<Interval>; 2]| {
            let over = on_a.over + Interval::from_bounds(-by, by);
            [Stand { over, ..on_a }, on_b]
        };
        let places = stands_on((&a, &b), &points);
        let places: Vec<_> = places.into_iter().map(wide).collect();
        stretches((&a, &places), &b, (&points, &[0, 1]), band()).is_ok()
    };
    assert!(parted(0.01), "every halfway point is off the line");
    assert!(!parted(0.1), "some member's is on it");
}
