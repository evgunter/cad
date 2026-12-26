//! **Each member's own meeting** ([`super::own_meeting`]): where it answers over
//! a box, every member's own crossing is in what it gives, to within the
//! band's zero; beside a tangency, and where a second crossing is within
//! reach, it answers nothing.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, StoresFoot};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real as _, Size, UnitVec3, Vec3};
use test_utils::fuzz;

use super::{Hit, MeetingKind, Span, meet, own_meeting};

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
        dir: UnitVec3::squared(dir),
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
type Own = Result<Option<Point3<Interval>>, geom_core::Indeterminate>;

/// What a box of `±w` about the height `y` gives, of the pair at the middle
/// member's own crossing, and that crossing.
fn over((y, w): (f64, f64), lean: f64, arc: (f64, f64)) -> Option<(Point3<f64>, Own)> {
    let p = crossing(y, lean, arc)?;
    let k = Interval::from_f64;
    let (c, l) = (circle(), line(Interval::from_bounds(y - w, y + w), lean));
    let spans = (
        &Span::new(&c, (k(arc.0), k(arc.1))),
        &Span::new(&l, (k(-2.0), k(2.0))),
    );
    let on_line = p.x * lean.cos() + (p.y - y) * lean.sin();
    let at = (k(p.y.atan2(p.x)), k(on_line));
    Some((
        p,
        own_meeting(spans, at, band()).map(|own| own.map(|(_, q)| q)),
    ))
}

/// **Every member's crossing is in what the box gives**, to within the zero:
/// a line crossing the circle at sines from one down to where nothing is
/// proved, over boxes that slide the crossing by up to a thousand
/// escalations. Red where the crossing's step is left out, and where a step
/// that has not closed is taken.
#[test]
fn a_box_holds_every_members_own_crossing() {
    let mut rng = fuzz::start("a_box_holds_every_members_own_crossing");
    let (mut gave, mut slid) = (0, 0);
    for _ in 0..fuzz::scaled(1000) {
        let sine = rng.log_uniform(1e-4, 1.0);
        let at = sine.min(1.0).asin();
        let y = at.cos();
        let lean = rng.range(-0.3, 0.3) * sine;
        let w = rng.log_uniform(1e-14, 1e-8);
        let arc = (core::f64::consts::FRAC_PI_2, core::f64::consts::PI);
        let Some((middle, Ok(Some(own)))) = over((y, w), lean, arc) else {
            continue;
        };
        gave += 1;
        for d in [-1.0, 1.0, 0.0, rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)] {
            let Some(p) = crossing(y + d * w, lean, arc) else {
                continue;
            };
            slid += usize::from((p - middle).norm() > band().zero());
            assert!(
                off(p, own) <= band().zero(),
                "sine {sine:e}, ±{w:e}, the member at {d}: {:e} off; {}",
                off(p, own),
                fuzz::replay()
            );
        }
    }
    assert!(
        gave > 0 && slid > 0,
        "{gave} gave, {slid} slid past the zero"
    );
}

/// **Where the sine crosses zero in the box, and where a second crossing is
/// in reach, no place is given.** A line at a height within the box of the
/// circle's top: it touches it at one member, misses it at another and
/// crosses it twice at a third. And one that crosses twice at every member,
/// so near the top that the two crossings slide past where either stood.
/// Red where the step is taken with no closest pair proved.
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
            let own = own_meeting(spans, (k(s), k(t)), band());
            assert!(
                !matches!(own, Ok(Some(_))),
                "{depth:e} below the top, ±{w:e}, at {x:e}: {own:?}"
            );
        }
    }
}

/// **A step not shown to close gives no place**: a crossing at a thousandth,
/// slid by `±1e-7`, gives its place, and slid by `±3e-6`, where the step
/// leaves up to `3e-8`, is undecided on that and nothing else. Red where the
/// step is taken whatever it leaves.
#[test]
fn a_step_not_shown_to_close_gives_no_place() {
    let sine: f64 = 1e-3;
    let y = sine.asin().cos();
    let arc = (core::f64::consts::FRAC_PI_2, core::f64::consts::PI);
    let own = |w: f64| over((y, w), 0.0, arc).unwrap().1;
    assert!(matches!(own(1e-10), Ok(Some(_))));
    let open = own(3e-9).unwrap_err();
    assert_eq!(open.predicate, Some(super::PolishRead::Closed.erased()));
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
            dir: UnitVec3::squared(Vec3::new(from_y.sin(), from_y.cos(), k(0.0))),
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
    let own = own_meeting(spans, (k(0.0), k(0.0)), band());
    let (_, own) = own.unwrap().unwrap();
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
    let at = (2.0, -0.4);
    let bracket = geom_core::k_stats::Bracket::open();
    let (s, p) = own_meeting(spans, at, band()).unwrap().unwrap();
    let record = bracket.finish();
    assert_eq!(s.to_bits(), at.0.to_bits());
    assert_eq!((p - c.eval(at.0)).norm().to_bits(), 0.0_f64.to_bits());
    assert!(record.verdicts.is_empty() && record.escalations.is_empty());
}
