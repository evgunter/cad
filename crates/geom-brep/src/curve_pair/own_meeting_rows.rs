//! **Each member's own meeting** ([`super::own_meeting`]): where it answers over
//! a box, every member's own crossing is in what it gives, to within the
//! band's zero; beside a tangency, and where a second crossing is within
//! reach, it answers nothing.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, StoresFoot};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real as _, Size, UnitVec3, Vec3};
use test_utils::fuzz;

use super::{Hit, Meeting, MeetingKind, Span, SpanEnd, meet, own_meeting};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The unit circle in the plane `z = 0`, and a line in that plane at the
/// height `y`, turned from the `x` axis by `lean`: it crosses the circle at
/// about the angle whose cosine is `y`.
fn circle<T: StoresFoot>() -> Curve3<T> {
    let k = T::from_f64;
    let v = |x, y, z| Vec3::new(k(x), k(y), k(z));
    let o = Point3::new(k(0.0), k(0.0), k(0.0));
    Curve3::circle(o, v(0.0, 0.0, 1.0), Size::fixture(k(1.0)), v(1.0, 0.0, 0.0))
}

fn line<T: StoresFoot>(y: T, lean: f64) -> Curve3<T> {
    let k = T::from_f64;
    let dir = Vec3::new(k(lean.cos()), k(lean.sin()), k(0.0));
    Curve3::Line(geom::Line {
        origin: Point3::new(k(0.0), y, k(0.0)),
        dir: UnitVec3::along(dir),
    })
}

/// How far `p` lies from the box `q`.
fn off(p: Point3<f64>, q: Point3<Interval>) -> f64 {
    let gap = |x: f64, y: Interval| (y.lo() - x).max(x - y.hi()).max(0.0);
    let gap = Vec3::new(gap(p.x, q.x), gap(p.y, q.y), gap(p.z, q.z));
    gap.norm()
}

/// The one crossing of the arc over `arc` with the line, at the member `y`.
fn crossing(y: f64, lean: f64, arc: (f64, f64)) -> Option<Point3<f64>> {
    let (c, l) = (circle::<f64>(), line(y, lean));
    let met = meet(&Span::new(&c, arc), &Span::new(&l, (-2.0, 2.0)), band()).ok()?;
    let [m] = met.points[..] else { return None };
    matches!((m.on_a, m.kind), (Hit::On { .. }, MeetingKind::Crossing)).then_some(m.point)
}

/// What [`own_meeting`] says of a box: the place alone.
type Own = Result<Point3<Interval>, geom_core::Indeterminate>;

/// The crossing `m` of two carriers at the parameters `s` and `t`.
fn at<T: StoresFoot>(on: &Curve3<T>, s: T, t: T) -> Meeting<T> {
    let hit = |t| Hit::On {
        t,
        margin: geom_core::MarginDiag::value(0.0),
        members: crate::curve_pair::Members::Enclosed,
    };
    Meeting {
        point: on.eval(s),
        on_a: hit(s),
        on_b: hit(t),
        kind: MeetingKind::Crossing,
    }
}

/// What a box from `y - below` to `y + above` about the height `y` gives, of
/// the pair at the crossing of the member `y`, that crossing, and what the
/// reading left on the record ([`recorded`]).
fn over(
    (y, below, above): (f64, f64, f64),
    lean: f64,
    arc: (f64, f64),
) -> Option<(Point3<f64>, Own, Record)> {
    let p = crossing(y, lean, arc)?;
    let k = Interval::from_f64;
    let heights = Interval::from_bounds(y - below, y + above);
    let (c, l) = (circle(), line(heights, lean));
    let spans = (
        &Span::new(&c, (k(arc.0), k(arc.1))),
        &Span::new(&l, (k(-2.0), k(2.0))),
    );
    let on_line = p.x * lean.cos() + (p.y - y) * lean.sin();
    let m = at(&c, k(p.y.atan2(p.x)), k(on_line));
    let (own, left) = recorded(|| own_meeting(spans, &m, band()));
    Some((p, own.map(|(_, q)| q), left))
}

/// What a reading leaves open on the record, and how many verdicts there.
type Record = (Vec<geom_core::Indeterminate>, usize);

/// What `read` answers, and what it leaves on the record.
fn recorded<R>(read: impl FnOnce() -> R) -> (R, Record) {
    let bracket = geom_core::k_stats::Bracket::open();
    let out = read();
    let record = bracket.finish();
    let open = record.escalations.iter().map(|open| open.source).collect();
    (out, (open, record.verdicts.len()))
}

/// The arc left of the circle's top, which a line under the top crosses once.
const LEFT: (f64, f64) = (core::f64::consts::FRAC_PI_2, core::f64::consts::PI);

/// **Every member's crossing is in what the box gives**, to within the zero:
/// a line crossing the circle at sines from one down to where nothing is
/// proved, over boxes that slide the crossing by up to a thousand
/// escalations, further one way than the other of the pair they are read at.
/// Red where the crossing's step is left out, where it is taken backwards, and
/// where a step that has not closed is taken.
#[test]
fn a_box_holds_every_members_own_crossing() {
    let mut rng = fuzz::start("a_box_holds_every_members_own_crossing");
    for _ in 0..fuzz::scaled(1000) {
        let sine = rng.log_uniform(1e-4, 1.0);
        let y = sine.min(1.0).asin().cos();
        let lean = rng.range(-0.3, 0.3) * sine;
        let w = rng.log_uniform(1e-14, 1e-8);
        let (below, above) = (w * rng.range(0.0, 1.0), w * rng.range(0.0, 1.0));
        let Some((_, Ok(own), _)) = over((y, below, above), lean, LEFT) else {
            continue;
        };
        let within = |u: f64| y - below + u * (below + above);
        for u in [0.0, 1.0, rng.range(0.0, 1.0), rng.range(0.0, 1.0)] {
            let Some(p) = crossing(within(u), lean, LEFT) else {
                continue;
            };
            assert!(
                off(p, own) <= band().zero(),
                "sine {sine:e}, -{below:e} to +{above:e}, the member at {u}: {:e} off; {}",
                off(p, own),
                fuzz::replay()
            );
        }
    }
}

/// **A box that slides its crossing one way alone gives that way**: at a
/// hundredth, up to thirty zeros off the pair it is read at, up the arc and
/// down it. Red where the step is taken backwards, or left out.
#[test]
fn a_crossing_slid_one_way_is_given_that_way() {
    let y = 1e-2_f64.asin().cos();
    let w = 3e-10;
    for (below, above) in [(w, 0.0), (0.0, w)] {
        let (at, own, _) = over((y, below, above), 0.0, LEFT).unwrap();
        let own = own.unwrap();
        let far = crossing(y - below + above, 0.0, LEFT).unwrap();
        assert!((far - at).norm() > 25.0 * band().zero(), "it slides");
        assert!(off(far, own) <= band().zero(), "{:e} off", off(far, own));
    }
}

/// **Where the sine crosses zero in the box, and where a second crossing is
/// in reach, no place is given.** A line at a height within the box of the
/// circle's top: it touches it at one member, misses it at another and
/// crosses it twice at a third. And one that crosses twice at every member,
/// so near the top that the two crossings slide past where either stood.
/// The box is left open by a reading that a split may settle. Red where the
/// step is taken with no closest pair proved, and where nothing says that none
/// was given.
#[test]
fn beside_a_tangency_no_place_is_given() {
    let k = Interval::from_f64;
    // The two crossings are `sqrt(2d)` either side of the top, at a depth `d`.
    for (depth, w) in [
        (0.0, 1e-10),
        (0.0, 1e-12),
        (1e-12, 2e-12),
        (1e-10, 5e-11),
        (1e-10, 9e-11),
        (4e-10, 3.9e-10),
        (1e-9, 9e-10),
    ] {
        let y = 1.0 - depth;
        let (c, l) = (circle(), line(Interval::from_bounds(y - w, y + w), 0.0));
        let half = (2.0 * depth).sqrt();
        for x in [-half, half, 0.5 * half] {
            let (s, t) = (core::f64::consts::FRAC_PI_2 - x.asin(), x);
            let spans = (
                &Span::new(&c, (k(0.0), k(core::f64::consts::PI))),
                &Span::new(&l, (k(-2.0), k(2.0))),
            );
            let m = at(&c, k(s), k(t));
            let (own, (open, verdicts)) = recorded(|| own_meeting(spans, &m, band()));
            let pose = format!("{depth:e} below the top, ±{w:e}, at {x:e}");
            assert!(own.is_err(), "{pose}: {own:?}");
            assert!(!open.is_empty() && verdicts == 0, "{pose}: {open:?}");
            assert!(
                open.iter().any(|open| !open.terminal_sliver),
                "{pose}: a split may settle it"
            );
        }
    }
}

/// **A step not shown to close gives no place**: a crossing at the sine 1e-3,
/// of a line whose height is boxed. By `±1e-10` it slides by `±1e-7`, and its
/// place is given. By `±3e-9` it slides by `±3e-6`, the step leaves up to
/// `3e-8`, and it is undecided on that and nothing else. Neither leaves a
/// verdict on the record, which a member's reading would not have. Red where the
/// step is taken whatever it leaves, and where a verdict stays.
#[test]
fn a_step_not_shown_to_close_gives_no_place() {
    let y = 1e-3_f64.asin().cos();
    let own = |half: f64| over((y, half, half), 0.0, LEFT).unwrap();
    let (_, given, (open, verdicts)) = own(1e-10);
    assert!(given.is_ok() && open.is_empty() && verdicts == 0);
    let (_, none, (open, verdicts)) = own(3e-9);
    let open: Vec<_> = open.iter().map(|open| open.predicate).collect();
    assert_eq!(open, [super::PolishRead::Closed.erased()]);
    assert!(none.is_err() && verdicts == 0);
}

/// **Two curves whose points stand still can cross at a moving place**: a
/// line, and another turning about a fixed point half the zero off it. The pair
/// found there is two points at every member, and each member's own crossing is
/// the gap over its sine along the line, some fifty zeros off. Red where a
/// pair of points is handed back as found over a box.
#[test]
fn a_line_turning_about_a_point_beside_another_crosses_it_elsewhere() {
    fn through<T: StoresFoot>(x: f64, from_y: T) -> Curve3<T> {
        let k = T::from_f64;
        Curve3::Line(geom::Line {
            origin: Point3::new(k(x), k(0.0), k(0.0)),
            dir: UnitVec3::along(Vec3::new(from_y.sin(), from_y.cos(), k(0.0))),
        })
    }
    let (off_it, sine, w) = (1.0 + 0.5e-9, 1e-2, 1e-3);
    let k = Interval::from_f64;
    let still = through(1.0, k(0.0));
    let turning = through(off_it, Interval::from_bounds(sine - w, sine + w));
    for p in [still.eval(k(0.0)), turning.eval(k(0.0))] {
        let one = [p.x, p.y, p.z].map(super::polish::is_point);
        assert_eq!(one, [true; 3], "the pair is points: {p:?}");
    }
    let reach = (k(-1.0), k(1.0));
    let spans = (&Span::new(&still, reach), &Span::new(&turning, reach));
    let own = own_meeting(spans, &at(&still, k(0.0), k(0.0)), band());
    let (_, own) = own.unwrap();
    for d in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        let (a, b) = (through(1.0, 0.0), through(off_it, sine + d * w));
        let spans = (&Span::new(&a, (-1.0, 1.0)), &Span::new(&b, (-1.0, 1.0)));
        let met = meet(spans.0, spans.1, band()).unwrap_or_else(|why| panic!("{:?}", why.fault));
        let [m] = met.points[..] else {
            panic!("the member at {d}: {} meetings", met.points.len())
        };
        let far = off(m.point, own);
        assert!(far <= band().zero(), "the member at {d}: {far:e} off");
    }
}

/// **At a point scalar the meeting is handed back as found**, a pair off it
/// as it stands and nothing read. Red where the step is taken there.
#[test]
fn at_a_point_the_meeting_is_as_found() {
    let (c, l) = (circle::<f64>(), line(0.5, 0.0));
    let spans = (&Span::new(&c, (0.0, 3.0)), &Span::new(&l, (-2.0, 2.0)));
    let on = (2.0, -0.4);
    let bracket = geom_core::k_stats::Bracket::open();
    let (s, p) = own_meeting(spans, &at(&c, on.0, on.1), band()).unwrap();
    let record = bracket.finish();
    assert_eq!(s.to_bits(), on.0.to_bits());
    assert_eq!((p - c.eval(on.0)).norm().to_bits(), 0.0_f64.to_bits());
    assert!(record.verdicts.is_empty() && record.escalations.is_empty());
}

/// **A meeting is within the zero of both curves, and at the second's end it
/// is that end**, off the first by most of the zero: a line, and another that
/// ends nine tenths of the zero short of it, over a box of that gap and at its
/// members. A reader that wants the first curve's own point asks it at the
/// first's parameter, which is as near. Red where the point is taken for one
/// of the first curve.
#[test]
fn a_meeting_at_the_second_curves_end_is_that_end() {
    fn read<T: StoresFoot>(gap: T) -> (T, T) {
        let k = T::from_f64;
        let ruled = |origin, dir| Curve3::Line(geom::Line { origin, dir });
        let first = ruled(Point3::new(k(0.0), k(0.0), k(0.0)), UnitVec3::exact_x());
        let second = ruled(Point3::new(k(0.25), gap, k(0.0)), UnitVec3::exact_y());
        let spans = (
            &Span::new(&first, (k(-1.0), k(1.0))),
            &Span::new(&second, (k(0.0), k(1.0))),
        );
        let met = meet(spans.0, spans.1, band()).unwrap_or_else(|why| panic!("{:?}", why.fault));
        let [m] = met.points[..] else {
            panic!("{} meetings", met.points.len())
        };
        let (Hit::On { t, .. }, Hit::End(SpanEnd::Start)) = (m.on_a, m.on_b) else {
            panic!("at the second's start: {m:?}")
        };
        (m.point.y, (m.point - first.eval(t)).norm())
    }
    let zero = band().zero();
    let over = read(Interval::from_bounds(0.88 * zero, 0.92 * zero));
    assert!(over.0.lo() > 0.8 * zero, "off the first: {:?}", over.0);
    assert!(over.1.hi() <= zero, "within the zero of it: {:?}", over.1);
    for gap in [0.88, 0.9, 0.92] {
        let (off, from_the_first) = read(gap * zero);
        assert!((off - gap * zero).abs() < 1e-3 * zero, "{off:e}");
        assert!(from_the_first <= zero, "{from_the_first:e}");
    }
}
