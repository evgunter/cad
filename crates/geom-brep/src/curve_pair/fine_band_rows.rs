//! **The plane instance at the finest band a run takes**: plain meetings of
//! two edges on one record, metres to tens of metres in size, at an
//! enclosure. Whatever [`meet`] decides of the same two edges the instance
//! decides, and what it decides is what was drawn.
//!
//! **The drawing is the check on the answers**, and shares nothing with the
//! reader: it holds a curve by its offsets from the point where the two were
//! drawn to meet, and finds the other meetings by signs of one curve's level
//! along the other.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/plane.rs",
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-core/src/linalg/rigid_motion.rs",
    "crates/geom/src/curves/conic.rs",
];

use core::f64::consts::{PI, TAU};

use geom::{Circle, Curve3, Ellipse, Frame, Line, Surface};
use geom_core::lift::Stated;
use geom_core::spline::SpanLocate as _;
use geom_core::{Band, Bounds as _, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz;

use super::on_surface::Charted;
use super::{Hit, InOnePlane, MeetFault, MeetRefusal, Meetings, Span, SpanEnd, meet};
use crate::keys::SurfaceKey;

/// The band's zero.
const Z: f64 = 1e-12;

fn band() -> Band {
    Band::new(Z, 10.0 * Z).unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Line,
    Circle,
    Ellipse,
}

/// How a pair is drawn at the point that is on both carriers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Meets {
    /// Inside both.
    Crossing,
    /// At an end of both.
    Joint,
    /// At an end of the first, inside the second.
    EndInside,
    /// The first stops this side of the second by [`BY`].
    Short,
    /// The first stops past the second by [`BY`].
    Past,
}

/// How far a [`Meets::Short`] or [`Meets::Past`] stops from the other.
const BY: f64 = 40.0 * Z;

/// A carrier drawn from the point `0` of it, at parameter `t`: every
/// coordinate is an offset from there, so a reading of the drawing rounds
/// at the curve's size and not at its place.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    kind: Kind,
    /// The first semi-axis' angle, or the line's.
    turn: f64,
    axes: (f64, f64),
    /// The parameter at the point, and the span's.
    t: f64,
    span: (f64, f64),
}

impl Drawn {
    /// `(x, y)` along its own axes, turned.
    fn turned(&self, x: f64, y: f64) -> [f64; 2] {
        let (sin, cos) = self.turn.sin_cos();
        [x * cos - y * sin, x * sin + y * cos]
    }

    /// The carrier's point at `t + s`, less that at `t`.
    fn at(&self, s: f64) -> [f64; 2] {
        if self.kind == Kind::Line {
            return self.turned(s, 0.0);
        }
        // cos(t + s) − cos t and sin(t + s) − sin t, with nothing cancelled.
        let half = 0.5 * s;
        let (sin, cos) = (self.t + half).sin_cos();
        let two = 2.0 * half.sin();
        self.turned(-self.axes.0 * two * sin, self.axes.1 * two * cos)
    }

    fn tangent(&self, s: f64) -> [f64; 2] {
        if self.kind == Kind::Line {
            return self.turned(1.0, 0.0);
        }
        let (sin, cos) = (self.t + s).sin_cos();
        self.turned(-self.axes.0 * sin, self.axes.1 * cos)
    }

    /// `q`'s signed distance from the carrier to first order, positive on
    /// its left; and the offset from `t` of the parameter there.
    fn level(&self, [x, y]: [f64; 2]) -> (f64, f64) {
        let (sin, cos) = self.turn.sin_cos();
        let (x, y) = (x * cos + y * sin, y * cos - x * sin);
        if self.kind == Kind::Line {
            return (y, x);
        }
        let (a, b) = self.axes;
        let (sin, cos) = self.t.sin_cos();
        // The level about the drawn point, where it is zero.
        let (u, v) = (x / a, y / b);
        let level = u * (2.0 * cos + u) + v * (2.0 * sin + v);
        let (gx, gy) = (2.0 * (cos + u) / a, 2.0 * (sin + v) / b);
        // The angle from `t`, of the unit circle's points.
        let (px, py) = (cos + u, sin + v);
        let turned = (cos * py - sin * px).atan2(cos * px + sin * py);
        (-level / gx.hypot(gy), turned)
    }

    fn speed(&self) -> f64 {
        if self.kind == Kind::Line {
            1.0
        } else {
            self.axes.0
        }
    }

    /// As an edge on `frame`'s plane, the drawn point standing at `at`.
    fn placed(&self, frame: &Frame<f64>, at: [f64; 2]) -> (Curve3<f64>, (f64, f64)) {
        let on = |[x, y]: [f64; 2]| frame.at_local((at[0] + x, at[1] + y, 0.0));
        if self.kind == Kind::Line {
            let (line, length) = Line::chord(on(self.at(self.span.0)), on(self.at(self.span.1)));
            return (Curve3::Line(line), (0.0, length));
        }
        let (sin, cos) = self.t.sin_cos();
        let centre = on(self.turned(-self.axes.0 * cos, -self.axes.1 * sin));
        let (sin, cos) = self.turn.sin_cos();
        let toward = frame.u_ref() * cos + frame.v_ref() * sin;
        let on = Frame::new(centre, frame.axis(), toward);
        let (p, q) = (Size::fixture(self.axes.0), Size::fixture(self.axes.1));
        let params = (self.t + self.span.0, self.t + self.span.1);
        if self.kind == Kind::Circle {
            return (Curve3::Circle(Circle::new(on, p)), params);
        }
        (Curve3::Ellipse(Ellipse::new(on, p, q)), params)
    }

    fn vertices(&self, frame: &Frame<f64>, at: [f64; 2]) -> [Point3<f64>; 2] {
        [self.span.0, self.span.1].map(|s| {
            let [x, y] = self.at(s);
            frame.at_local((at[0] + x, at[1] + y, 0.0))
        })
    }
}

/// Where a meeting is on a drawn span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    Start,
    Inside,
    Stop,
}

/// **The meetings of a drawn pair**, each its point and its place on both,
/// by signs of the second's level along the first; `None` where one is too
/// near a touch or an end for this reading.
fn drawn_meetings(a: &Drawn, b: &Drawn) -> Option<Vec<([f64; 2], [At; 2])>> {
    const STEPS: usize = 4000;
    let near = 1e-7;
    let place = |d: &Drawn, s: f64| {
        let to = [(d.span.0, At::Start), (d.span.1, At::Stop)]
            .map(|(e, at)| (((s - e) * d.speed()).abs(), at));
        for (off, at) in to {
            if off < 0.5 * Z {
                return Some(Some(at));
            }
        }
        if to[0].0 < 30.0 * Z || to[1].0 < 30.0 * Z {
            return None;
        }
        Some((d.span.0 < s && s < d.span.1).then_some(At::Inside))
    };
    let on_b = |q: [f64; 2]| {
        let s = b.level(q).1;
        if b.kind == Kind::Line {
            return s;
        }
        // The copy nearest the span.
        let mid = 0.5 * (b.span.0 + b.span.1);
        s + TAU * ((mid - s) / TAU).round()
    };
    let mut out = Vec::new();
    let mut push = |s: f64| {
        let q = a.at(s);
        let (Some(on_a), Some(on_b)) = (place(a, s)?, place(b, on_b(q))?) else {
            return Some(());
        };
        out.push((q, [on_a, on_b]));
        Some(())
    };
    // The point drawn, and the rest of the first's span off it.
    let (s0, s1) = a.span;
    if s0 <= 0.0 && 0.0 <= s1 {
        push(0.0)?;
    }
    let level = |s: f64| b.level(a.at(s)).0;
    let clear = 1e-3 / a.speed().max(1.0);
    for (from, to) in [(s0, s1.min(-clear)), (s0.max(clear), s1)] {
        if from >= to {
            continue;
        }
        let at = |k: usize| from + (to - from) * k as f64 / STEPS as f64;
        let mut last = level(from);
        for k in 1..=STEPS {
            let next = level(at(k));
            let slope = a.tangent(at(k));
            let slope = slope[0].hypot(slope[1]) * (to - from) / STEPS as f64;
            if (last > 0.0) == (next > 0.0) {
                // A pair of roots in one step, or an end by the other.
                if next.abs() < near || (last.abs().min(next.abs()) < 0.02 * slope) {
                    return None;
                }
            } else {
                let (mut lo, mut hi) = (at(k - 1), at(k));
                for _ in 0..80 {
                    let mid = 0.5 * (lo + hi);
                    if (level(mid) > 0.0) == (last > 0.0) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let root = 0.5 * (lo + hi);
                if (next - last).abs() < 0.05 * slope {
                    return None;
                }
                push(root)?;
            }
            last = next;
        }
    }
    Some(out)
}

fn draw(rng: &mut fuzz::Rng, kind: Kind) -> Drawn {
    let turn = rng.range(-PI, PI);
    let (axes, t) = match kind {
        Kind::Line => ((0.0, 0.0), 0.0),
        Kind::Circle => {
            let r = rng.range(4.0, 25.0);
            ((r, r), rng.range(-PI, PI))
        }
        Kind::Ellipse => {
            let p = rng.range(8.0, 40.0);
            ((p, p * rng.range(0.2, 0.9)), rng.range(-PI, PI))
        }
    };
    let size = if kind == Kind::Line {
        rng.range(2.0, 40.0)
    } else {
        rng.range(0.3, 3.0)
    };
    let before = size * rng.range(0.1, 0.9);
    Drawn {
        kind,
        turn,
        axes,
        t,
        span: (-before, size - before),
    }
}

fn ended(rng: &mut fuzz::Rng, d: Drawn, past: f64) -> Drawn {
    let size = d.span.1 - d.span.0;
    let span = if rng.below(2) == 0 {
        (-past, size)
    } else {
        (-size, past)
    };
    Drawn { span, ..d }
}

/// The sines that a plain meeting's angle is drawn over.
const PLAIN: (f64, f64) = (0.4, 1.0);

/// A pair drawn to meet as `how`, at an angle whose sine is `least` or more:
/// at random where that is plain, and else turned to about one in the range.
fn pair(
    rng: &mut fuzz::Rng,
    kinds: [Kind; 2],
    how: Meets,
    (least, most): (f64, f64),
) -> Option<[Drawn; 2]> {
    let [mut a, b] = kinds.map(|k| draw(rng, k));
    if least < PLAIN.0 {
        let ([ax, ay], [bx, by]) = (a.tangent(0.0), b.tangent(0.0));
        a.turn += by.atan2(bx) - ay.atan2(ax) + rng.log_uniform(least, most);
    }
    let ([ax, ay], [bx, by]) = (a.tangent(0.0), b.tangent(0.0));
    let sine = (ax * by - ay * bx) / (ax.hypot(ay) * bx.hypot(by));
    if sine.abs() < least {
        return None;
    }
    // Past the second by `BY` across it, in the first's parameter.
    let by = BY / (sine.abs() * ax.hypot(ay));
    Some(match how {
        Meets::Crossing => [a, b],
        Meets::Joint => [ended(rng, a, 0.0), ended(rng, b, 0.0)],
        Meets::EndInside => [ended(rng, a, 0.0), b],
        Meets::Short => [ended(rng, a, -by), b],
        Meets::Past => [ended(rng, a, by), b],
    })
}

fn frame(tilted: bool) -> Frame<f64> {
    if tilted {
        return Frame::new(
            Point3::new(1e3, 700.0, -300.0),
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(3.0, 0.0, -1.0),
        );
    }
    let (up, along) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    Frame::new(Point3::origin(), up, along)
}

type Answer = Result<Meetings<Interval>, MeetRefusal<Interval>>;

/// `[the instance's answer, the reader in space's]`.
fn answers(pair: [&Drawn; 2], frame: &Frame<f64>, at: [f64; 2]) -> [Answer; 2] {
    let f = <Interval as Real>::from_f64;
    let made = pair.map(|d| {
        let (c, (t0, t1)) = d.placed(frame, at);
        let ends = d.vertices(frame, at);
        let ends = ends.map(|q| Point3::new(f(q.x), f(q.y), f(q.z)));
        (c.fixture_at(Stated(f)), (f(t0), f(t1)), ends)
    });
    let spans = [0, 1].map(|k| {
        let (c, params, [p, q]) = &made[k];
        Span::new(c, *params)
            .joined(SpanEnd::Start, *p, band())
            .joined(SpanEnd::Stop, *q, band())
    });
    let key = SurfaceKey::default();
    let record = Charted::record(
        key,
        &Surface::Plane {
            frame: frame.fixture_at(f),
        },
    );
    let held = InOnePlane::on_record(&record, spans.map(|s| (key, s))).unwrap();
    [held.meet(band()), meet(&spans[0], &spans[1], band())]
}

fn why(r: &MeetRefusal<Interval>) -> String {
    match r.fault {
        MeetFault::Escalated(i) | MeetFault::Touch(i) => {
            i.predicate.map_or("unnamed", |p| p.name()).to_owned()
        }
        other => format!("{other:?}"),
    }
}

/// What is wrong with an answer, against the drawing's.
fn wrong(
    got: &Meetings<Interval>,
    want: &[([f64; 2], [At; 2])],
    frame: &Frame<f64>,
    at: [f64; 2],
) -> Option<String> {
    if got.shared.is_some() || got.points.len() != want.len() {
        return Some(format!("{} meetings of {want:?}", got.points.len()));
    }
    let place = |hit: Hit<Interval>| match hit {
        Hit::On { .. } => At::Inside,
        Hit::End(SpanEnd::Start) => At::Start,
        Hit::End(SpanEnd::Stop) => At::Stop,
    };
    want.iter().find_map(|&([x, y], places)| {
        let q = frame.at_local((at[0] + x, at[1] + y, 0.0));
        let near = got.points.iter().any(|m| {
            let p = [m.point.x, m.point.y, m.point.z].map(|x| x.middle().unwrap());
            (Point3::new(p[0], p[1], p[2]) - q).norm() < 10.0 * Z
                && [place(m.on_a), place(m.on_b)] == places
        });
        (!near).then(|| format!("nothing at {x}, {y}, {places:?}"))
    })
}

const KINDS: [[Kind; 2]; 6] = [
    [Kind::Line, Kind::Line],
    [Kind::Line, Kind::Circle],
    [Kind::Line, Kind::Ellipse],
    [Kind::Circle, Kind::Circle],
    [Kind::Circle, Kind::Ellipse],
    [Kind::Ellipse, Kind::Ellipse],
];

const HOWS: [Meets; 5] = [
    Meets::Crossing,
    Meets::Joint,
    Meets::EndInside,
    Meets::Short,
    Meets::Past,
];

/// **The instance decides what the reader in space decides, and both rightly**:
/// every kind of pair, in every pose of [`Meets`], on both planes and in both
/// orders. It prints how many each refuses, a line for each kind and pose.
///
/// Circles are drawn to 25 m in radius. At 40 m on the tilted plane, 1.3 km
/// out, coordinates round at a fifth of the zero, and in about one crossing in
/// 400 the circles' own boxes place it to no better than 1.4 zeros along them.
/// The reader in space holds no crossing to its place, and answers.
///
/// Red where a root is read on the boxes that its arm gave it, where an
/// ellipse's root is read on the other over its box, and, on the tilted plane,
/// where an image is moved by a difference of two turned vectors.
#[test]
fn the_instance_decides_what_the_reader_in_space_does() {
    let mut rng = fuzz::start("the_instance_decides_what_the_reader_in_space_does");
    let mut faults = Vec::new();
    // Pairs whose drawing is read, and those too near a touch or an end for it.
    let mut drawn = [0; 2];
    println!("refused by the instance alone, by the reader in space alone, by both");
    for (how, kinds) in HOWS.iter().flat_map(|h| KINDS.map(|k| (*h, k))) {
        for tilted in [false, true] {
            let frame = frame(tilted);
            let mut refused = [0; 3];
            let mut read = 0;
            for _ in 0..fuzz::scaled(8) {
                let Some([a, b]) = pair(&mut rng, kinds, how, PLAIN) else {
                    continue;
                };
                let at = [rng.range(-5.0, 5.0), rng.range(-5.0, 5.0)];
                for pair in [[&a, &b], [&b, &a]] {
                    read += 1;
                    let [held, space] = answers(pair, &frame, at);
                    let want = drawn_meetings(pair[0], pair[1]);
                    drawn[usize::from(want.is_none())] += 1;
                    let at_odds = |got| wrong(got, want.as_ref()?, &frame, at);
                    let unlike = space.as_ref().ok().and_then(at_odds);
                    let unlike = unlike.map(|f| format!("the reader in space: {f}"));
                    let fault = match (&held, &space) {
                        (Err(r), Ok(_)) => {
                            refused[0] += 1;
                            Some(format!("refused on {}", why(r)))
                        }
                        (Err(_), Err(_)) => {
                            refused[2] += 1;
                            None
                        }
                        (Ok(got), other) => {
                            refused[1] += usize::from(other.is_err());
                            at_odds(got)
                        }
                    };
                    faults.extend(
                        [fault, unlike].into_iter().flatten().map(|f| {
                            format!("{how:?}, tilted {tilted}, at {at:?}: {f}\n  {pair:?}")
                        }),
                    );
                }
            }
            println!("{how:?} {kinds:?}, tilted {tilted}: {refused:?} of {read}");
        }
    }
    println!("{drawn:?} drawings read and not");
    assert!(
        drawn[0] >= 9 * drawn[1],
        "{drawn:?} drawings read and not; {}",
        fuzz::replay()
    );
    assert!(
        faults.is_empty(),
        "{} faults; {}\n{}",
        faults.len(),
        fuzz::replay(),
        faults.join("\n")
    );
}

/// **Two pairs that one of the readings alone decides**: a circle and an
/// ellipse at their joint, whose root reads zero on the ellipse at one value
/// of its box and not over it; and a circle that ends on another, whose gap is
/// within the zero at the middles of its places and not between their boxes.
#[test]
fn a_root_is_read_at_one_value_of_its_box() {
    let circle = |r, turn, t, span| Drawn {
        kind: Kind::Circle,
        turn,
        axes: (r, r),
        t,
        span,
    };
    let oval = Drawn {
        kind: Kind::Ellipse,
        turn: -0.229_418_230_343_792_38,
        axes: (38.913_072_706_355_166, 31.825_813_885_339_173),
        t: 1.940_132_718_942_802_4,
        span: (-0.728_125_669_826_058_3, 0.0),
    };
    let joined = circle(
        14.281_412_141_517_8,
        -0.862_809_445_407_186_6,
        -1.641_778_778_981_876_7,
        (-0.984_393_643_735_013_6, 0.0),
    );
    let through = circle(
        20.504_398_999_851_844,
        0.976_682_216_762_601_9,
        -1.396_247_647_875_306_3,
        (-1.667_864_984_709_632_7, 1.177_213_290_223_535_5),
    );
    let ends = circle(
        22.456_875_380_048_064,
        -2.433_779_110_842_146_5,
        -0.634_771_319_911_054_7,
        (-2.129_544_798_136_799, 0.0),
    );
    let pairs = [
        (
            joined,
            oval,
            false,
            [-1.158_834_342_742_599_3, -3.115_582_976_739_489],
        ),
        (
            through,
            ends,
            true,
            [-1.882_440_717_123_924_6, -2.073_592_938_777_083_3],
        ),
    ];
    for (a, b, tilted, at) in pairs {
        let frame = frame(tilted);
        for pair in [[&a, &b], [&b, &a]] {
            let [held, _] = answers(pair, &frame, at);
            let got = held.unwrap_or_else(|r| panic!("refused on {}: {pair:?}", why(&r)));
            let want = drawn_meetings(pair[0], pair[1]).unwrap();
            assert_eq!(wrong(&got, &want, &frame, at), None, "{pair:?}");
        }
    }
}

/// **A box wider than the zero is no meeting at one of its values**: a line
/// across a circle, its origin a box three zeros to each side across it. The
/// middles of its parameters' boxes are read on the whole line's box, which
/// holds lines past the zero from there.
#[test]
fn a_line_whose_box_is_wider_than_the_zero_refuses() {
    let i = <Interval as Real>::from_f64;
    let flat = frame(false);
    let round = Circle::new(flat, Size::fixture(1.0));
    let round = Curve3::Circle(round).fixture_at(Stated(i));
    let key = SurfaceKey::default();
    let record = Charted::record(
        key,
        &Surface::Plane {
            frame: flat.fixture_at(i),
        },
    );
    for (half, answers) in [(0.0, true), (0.2 * Z, true), (3.0 * Z, false)] {
        let (line, length) = Line::chord(Point3::new(0.0, 0.25, 0.0), Point3::new(2.0, 0.25, 0.0));
        let Curve3::Line(mut line) = Curve3::Line(line).fixture_at(Stated(i)) else {
            unreachable!("a line lifts to a line")
        };
        line.origin.y = line.origin.y + Interval::from_bounds(-half, half);
        let line = Curve3::Line(line);
        let spans = [
            Span::new(&line, (i(0.0), i(length))),
            Span::new(&round, (i(-1.0), i(1.0))),
        ];
        for [a, b] in [[spans[0], spans[1]], [spans[1], spans[0]]] {
            let held = InOnePlane::on_record(&record, [(key, a), (key, b)]).unwrap();
            let got = held.meet(band());
            assert_eq!(got.is_ok(), answers, "{half:e}: {got:?}");
        }
    }
}

/// **A crossing is given to within the zero, however shallow it is**: the box
/// of its point is no wider than the zero and the carrier's own. Two readers
/// match a meeting by its distance against the band, and at a sine of 10⁻⁵ a
/// root's box is thousands of zeros long where the curves are within one.
#[test]
fn a_shallow_crossing_is_placed_to_the_zero() {
    let mut rng = fuzz::start("a_shallow_crossing_is_placed_to_the_zero");
    for kinds in KINDS {
        let (mut answered, mut read) = (0, 0);
        for sines in [(0.05, 0.4), (1e-3, 0.05), (1e-5, 1e-3)] {
            for _ in 0..fuzz::scaled(8) {
                let Some([a, b]) = pair(&mut rng, kinds, Meets::Crossing, sines) else {
                    continue;
                };
                for pair in [[&a, &b], [&b, &a]] {
                    read += 1;
                    let [held, _] = answers(pair, &frame(false), [1.0, 2.0]);
                    let Ok(got) = held else { continue };
                    answered += 1;
                    for m in &got.points {
                        for x in [m.point.x, m.point.y] {
                            let wide = x.ends().unwrap().width() / Z;
                            assert!(wide < 3.0, "{wide} zeros: {pair:?}; {}", fuzz::replay());
                        }
                    }
                }
            }
        }
        println!("{kinds:?}: {answered} answered of {read}");
        assert!(
            10 * answered >= read,
            "{kinds:?}: {answered} answered of {read}; {}",
            fuzz::replay()
        );
    }
}

/// **A place is held to the zero where it is handed out**: an arc of a circle
/// 25 m in radius, its parameters up to 10,000 turns out, across a line. A move
/// by turns widens a parameter with their count, past the zero before the
/// hundredth. Red where the spread is read before the move.
#[test]
fn a_place_many_turns_out_is_held_to_the_zero() {
    let i = <Interval as Real>::from_f64;
    let flat = frame(false);
    let radius = 25.0;
    let round = Curve3::Circle(Circle::new(flat, Size::fixture(radius))).fixture_at(Stated(i));
    let (line, length) = Line::chord(Point3::new(0.0, 7.5, 0.0), Point3::new(50.0, 7.5, 0.0));
    let line = Curve3::Line(line).fixture_at(Stated(i));
    let key = SurfaceKey::default();
    let frame = flat.fixture_at(i);
    let record = Charted::record(key, &Surface::Plane { frame });
    for turns in [0.0, 1.0, 10.0, 100.0, 1000.0, 10000.0] {
        let arc = Span::new(&round, (i(turns * TAU - 1.0), i(turns * TAU + 1.0)));
        let across = Span::new(&line, (i(0.0), i(length)));
        let held = InOnePlane::on_record(&record, [(key, arc), (key, across)]).unwrap();
        let got = held.meet(band());
        assert!(got.is_ok() || turns > 1.0, "{turns} turns out: {got:?}");
        for m in got.iter().flat_map(|m| &m.points) {
            let Hit::On { t, .. } = m.on_a else {
                panic!("{turns} turns out: {m:?}")
            };
            let wide = radius * t.ends().unwrap().width() / Z;
            assert!(wide <= 1.0, "{turns} turns out: {wide} zeros wide");
        }
    }
}

/// **A root that nothing shows to be where its box is, and whose box reads
/// past a span's end, is refused and not called no meeting**: two pairs of
/// ellipses that cross a second time at a shallow angle, past the first's end.
/// Red where a place is taken from a box that is not proved to hold the root.
#[test]
fn an_unproved_root_past_an_end_is_refused() {
    let oval = |turn, axes, t, span| Drawn {
        kind: Kind::Ellipse,
        turn,
        axes,
        t,
        span,
    };
    let pairs = [
        (
            oval(
                3.001_468_568_980_034,
                (11.825_257_310_317_01, 7.416_020_742_041_374),
                1.423_877_728_119_679_3,
                (-1.756_497_085_757_159_1, -3.674_831_935_387_127e-12),
            ),
            oval(
                -1.525_098_689_931_169_6,
                (13.528_762_674_044_93, 7.565_680_944_978_032),
                -1.380_369_442_842_101,
                (-0.808_044_846_808_796_3, 1.162_997_494_295_597_6),
            ),
            [1.026_793_613_338_387_7, 3.510_323_128_935_436],
        ),
        (
            oval(
                0.943_879_121_518_667,
                (32.002_634_400_234_94, 19.602_191_663_873_715),
                -1.660_177_002_198_438_3,
                (-0.212_521_569_951_274_75, 0.767_327_740_619_060_8),
            ),
            oval(
                -0.098_052_979_114_367_39,
                (27.756_272_580_906_39, 8.062_878_788_722_418),
                -1.152_270_919_798_655,
                (-0.685_313_885_646_821_8, 1.977_936_639_932_068_4),
            ),
            [-4.042_141_298_253_446, 4.797_326_457_678_221],
        ),
    ];
    for (a, b, at) in &pairs {
        let [held, _] = answers([a, b], &frame(false), *at);
        assert!(held.is_err(), "answered: {held:?}, {a:?} and {b:?}");
    }
}

/// **A carrier boxed wider than its vertices is never said to miss what a
/// member meets**: lines through (3/5, 4/5) of the unit circle that end a
/// little past it, at most the square of their box's width, where the curves
/// bend by about as much as that within the box. The box of a line's origin
/// holds the one drawn, and its vertices are the drawn line's. Red where a
/// place is read past the span's end on a box that leaves a member's root out.
#[test]
fn a_line_boxed_wider_than_its_vertices_is_not_said_to_miss() {
    let i = <Interval as Real>::from_f64;
    let flat = frame(false);
    let key = SurfaceKey::default();
    let record = Charted::record(
        key,
        &Surface::Plane {
            frame: flat.fixture_at(i),
        },
    );
    let box_of = |side: f64, wide: f64| {
        let end = side * wide;
        Interval::from_bounds(end.min(0.0), end.max(0.0))
    };
    let missed = |zero: f64, (lean, seam): (f64, f64), sides: [f64; 2], wide: f64, past: f64| {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let (sin, cos) = lean.sin_cos();
        let at = |s: f64| Point3::new(0.6 + s * cos, 0.8 + s * sin, 0.0);
        let drawn = [at(-0.3), at(past)];
        let (line, length) = Line::chord(drawn[0], drawn[1]);
        let Curve3::Line(mut line) = Curve3::Line(line).fixture_at(Stated(i)) else {
            unreachable!("a line lifts to a line")
        };
        line.origin.x = line.origin.x + box_of(sides[0], wide);
        line.origin.y = line.origin.y + box_of(sides[1], wide);
        let line = Curve3::Line(line);
        let toward = Vec3::new(seam.cos(), seam.sin(), 0.0);
        let round = Circle::new(
            Frame::new(flat.origin(), flat.axis(), toward),
            Size::fixture(1.0),
        );
        let round = Curve3::Circle(round).fixture_at(Stated(i));
        let middle = 0.8_f64.atan2(0.6) - seam;
        let [from, to] = drawn.map(|q| Point3::new(i(q.x), i(q.y), i(q.z)));
        let crossing = Span::new(&line, (i(0.0), i(length)))
            .joined(SpanEnd::Start, from, band)
            .joined(SpanEnd::Stop, to, band);
        let arc = Span::new(&round, (i(middle - 0.5), i(middle + 0.5)));
        [[crossing, arc], [arc, crossing]]
            .into_iter()
            .any(|[a, b]| {
                let held = InOnePlane::on_record(&record, [(key, a), (key, b)]).unwrap();
                matches!(held.meet(band), Ok(m) if m.points.is_empty())
            })
    };
    let mut wrong = Vec::new();
    for zero in [1e-12, 1e-9] {
        if missed(zero, (-0.3, 0.0), [-1.0, -1.0], 1e-3, 1e-7) {
            wrong.push(format!("the pinned line, at {zero:e}"));
        }
    }
    for lean in [-1.0, -0.6, -0.3, 0.3, 0.6, 1.0, 1.3, 1.9, 2.3] {
        for seam in [0.0, 0.4, 0.8, 1.2] {
            for sides in [-1.0, 1.0]
                .into_iter()
                .flat_map(|x| [-1.0, 0.0, 1.0].map(|y| [x, y]))
            {
                for (wide, share) in [(1e-3, 0.1), (1e-3, 0.3), (1e-2, 0.1), (1e-2, 1.0)] {
                    if missed(Z, (lean, seam), sides, wide, share * wide * wide) {
                        wrong.push(format!(
                            "lean {lean}, seam {seam}, {sides:?} by {wide:e}, past {share}"
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} said to miss a member's meeting: {wrong:#?}",
        wrong.len()
    );
}
