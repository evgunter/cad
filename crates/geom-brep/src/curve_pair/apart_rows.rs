//! **Spans shown apart, and not shown.**
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::curve_pair::on_face::{flat, past_on};
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Decide, Interval, Point3, Real, Size, Tol, UnitVec3, Vec3};

use super::nets::{Net, Node, Run, Unclear, Way, search};
use super::{NotApart, PAIR_VISITS, least_way, pieces};
use crate::curve_pair::{Span, SpanEnd};

fn eps() -> f64 {
    Tol::witness().get().eps
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn up() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}

fn x() -> Vec3<f64> {
    Vec3::new(1.0, 0.0, 0.0)
}

fn read(a: (&Curve3<f64>, (f64, f64)), b: (&Curve3<f64>, (f64, f64))) -> Result<(), NotApart> {
    apart(&Span::new(a.0, a.1), &Span::new(b.0, b.1), up())
}

/// Whether the nets show `a` and `b` apart, past the escalation.
fn apart<T: Decide>(a: &Span<'_, T>, b: &Span<'_, T>, normal: Vec3<T>) -> Result<(), NotApart> {
    let least = least_way(a, b, Some(normal), PAIR_VISITS, band())?;
    assert!(least > band().escalate(), "{least}");
    Ok(())
}

/// The clamped cubic on `[0, spans]` over the points of `at`.
fn cubic(spans: usize, at: impl Fn(f64) -> [f64; 2]) -> Curve3<f64> {
    let mut knots = vec![0.0; 3];
    knots.extend((0..=spans).map(|k| k as f64));
    knots.extend([spans as f64; 3]);
    let count = spans + 3;
    let control = (0..count)
        .map(|k| {
            let [x, y] = at(k as f64 / (count - 1) as f64);
            Point3::new(x, y, 0.0)
        })
        .collect();
    let curve = NurbsCurve3::new(
        KnotVector::clamped(knots, 3).unwrap(),
        control,
        vec![1.0; count],
    );
    Curve3::Nurbs(Arc::new(curve.unwrap()))
}

/// Round the circle of radius `1 + out`, six radians of it, a wave on it.
fn skin(spans: usize, out: f64) -> Curve3<f64> {
    cubic(spans, |s| {
        let turn = 6.0 * s;
        let r = 1.0 + 0.02 * (5.0 * turn).sin() + out;
        [r * turn.cos(), r * turn.sin()]
    })
}

fn line(from: [f64; 2], to: [f64; 2]) -> (Curve3<f64>, (f64, f64)) {
    let d = Vec3::new(to[0] - from[0], to[1] - from[1], 0.0);
    let len = d.norm();
    let dir = UnitVec3::along(d);
    (
        Curve3::line(Point3::new(from[0], from[1], 0.0), dir),
        (0.0, len),
    )
}

fn ellipse(centre: [f64; 2], a: f64, b: f64) -> Curve3<f64> {
    Curve3::ellipse(
        Point3::new(centre[0], centre[1], 0.0),
        up(),
        Size::fixture(a),
        Size::fixture(b),
        x(),
    )
    .unwrap()
}

/// **Two long splines close beside each other are apart**, a millimetre
/// between them on a metre, where the search for their meetings gives out.
///
/// Red against: a box test alone, which needs as many pieces as the gap.
#[test]
fn a_thin_skin_on_a_spline_is_apart() {
    for spans in [1, 8, 32, 128] {
        let (inner, outer) = (skin(spans, 0.0), skin(spans, 1e-3));
        let whole = (0.0, spans as f64);
        assert_eq!(read((&inner, whole), (&outer, whole)), Ok(()), "{spans}");
    }
}

/// Two that cross are not shown apart: a spline by a line, an ellipse and
/// a spline.
#[test]
fn spans_that_meet_are_not_shown_apart() {
    let wave = skin(32, 0.0);
    let whole = (0.0, 32.0);
    let (across, run) = line([0.0, 0.0], [0.0, 2.0]);
    assert_eq!(
        read((&wave, whole), (&across, run)),
        Err(NotApart::NotShown)
    );
    let long = ellipse([0.0, 0.0], 1.5, 0.5);
    let turn = (0.0, core::f64::consts::TAU);
    assert_eq!(read((&wave, whole), (&long, turn)), Err(NotApart::NotShown));
    assert_eq!(
        read((&wave, whole), (&wave, whole)),
        Err(NotApart::NotShown)
    );
}

/// **A gap past the escalation is apart and one in the band is not**, to a
/// tenth of a zero either side of it: a line over an ellipse's top.
#[test]
fn the_escalation_is_the_line_between() {
    let arc = ellipse([0.0, 0.0], 2.0, 1.0);
    let top = (1.0, 2.0);
    let need = band().escalate();
    let gap = |g: f64| {
        let (over, run) = line([-1.0, 1.0 + g], [1.0, 1.0 + g]);
        read((&arc, top), (&over, run))
    };
    assert_eq!(gap(need + 0.1 * eps()), Ok(()));
    assert_eq!(gap(need - 0.1 * eps()), Err(NotApart::NotShown));
    assert_eq!(gap(0.0), Err(NotApart::NotShown));
}

/// Only the span is read, not the rest of its carrier: an ellipse's lower
/// half is clear of a line across its upper.
#[test]
fn the_rest_of_the_carrier_is_not_read() {
    let whole = ellipse([0.0, 0.0], 2.0, 1.0);
    let (across, run) = line([-3.0, 0.5], [3.0, 0.5]);
    let pi = core::f64::consts::PI;
    assert_eq!(read((&whole, (pi, 2.0 * pi)), (&across, run)), Ok(()));
    assert_eq!(
        read((&whole, (0.0, pi)), (&across, run)),
        Err(NotApart::NotShown)
    );
    let wave = skin(8, 0.0);
    let (at, run) = line([0.5, 0.0], [1.5, 0.0]);
    assert_eq!(read((&wave, (0.5, 7.5)), (&at, run)), Ok(()));
    assert_eq!(
        read((&wave, (0.0, 7.5)), (&at, run)),
        Err(NotApart::NotShown)
    );
}

/// **A span holds the point its end is named at**: a line ending
/// `10.5` zeros off is apart, and named at a vertex half a zero nearer it
/// is not.
///
/// Red against: nodes that hold the carrier's ends alone.
#[test]
fn an_end_named_at_a_vertex_is_read_there() {
    let (floor, across) = line([-1.0, 0.0], [1.0, 0.0]);
    let off = band().escalate() + 0.5 * eps();
    let (post, run) = line([0.0, off], [0.0, 1.0]);
    assert_eq!(read((&floor, across), (&post, run)), Ok(()));
    let named = Span::new(&post, run).joined(
        SpanEnd::Start,
        Point3::new(0.0, off - 0.9 * eps(), 0.0),
        band(),
    );
    let floor = Span::new(&floor, across);
    assert!(apart(&floor, &named, up()).is_err());
}

/// A spiric is not read, and says so, and the door asks the walk.
#[test]
fn a_spiric_is_not_read() {
    let ring = geom::RingTorus::fixture(3.0, 1.0, Tol::witness());
    let oval = Curve3::spiric(Point3::origin(), up(), x(), ring, 0.5, band()).unwrap();
    let (at, run) = line([0.0, 50.0], [1.0, 50.0]);
    let said = read((&oval, (0.0, 1.0)), (&at, run));
    assert_eq!(said, Err(NotApart::Unread));
    let (oval, at) = (Span::new(&oval, (0.0, 1.0)), Span::new(&at, run));
    let door = |a, b| past_on(&flat(), (a, b), &[], band());
    assert!(door(&oval, &at) && door(&at, &oval), "the walk's");
}

/// **A spiric's end is read at the vertex it is joined to** as well as at its
/// carrier's own: a line square to the spiric's end, past the escalation from
/// the carrier's and within it from the vertex, which stands 0.98 of the zero
/// band nearer, is not shown apart. One past it from both is, in either order
/// and at either end, whichever of the two has the vertex.
///
/// Red where the walk reads the carriers alone.
#[test]
fn an_end_is_read_at_the_vertex_it_is_joined_to() {
    use crate::curve_pair::SpanEnd;
    let ring = geom::RingTorus::fixture(3.0, 1.0, Tol::witness());
    let oval = Curve3::spiric(Point3::origin(), up(), x(), ring, 0.5, band()).unwrap();
    let run = (0.2, 0.5);
    let normal = oval.deriv(run.0).cross(oval.deriv(run.1)).normalize();
    let flat = crate::curve_pair::EdgeOnFace::in_plane(normal);
    let e = band().zero();
    for (which, t, on) in [(SpanEnd::Start, run.0, -1.0), (SpanEnd::Stop, run.1, 1.0)] {
        // Past the end along the spiric, and square to that.
        let past = oval.deriv(t).normalize() * on;
        let side = UnitVec3::along(normal.cross(past));
        for (gap, want) in [(9.1, false), (9.5, false), (9.8, false), (11.0, true)] {
            for on_the_line in [false, true] {
                let far = oval.eval(t) + past * ((gap + 0.98) * e);
                let at = Curve3::line(far, side);
                let line = Span::new(&at, (0.0, 0.1));
                let own = Span::new(&oval, run);
                let (own, other) = if on_the_line {
                    (
                        own,
                        line.joined(SpanEnd::Start, far - past * (0.98 * e), band()),
                    )
                } else {
                    (
                        own.joined(which, oval.eval(t) + past * (0.98 * e), band()),
                        line,
                    )
                };
                let door = |a, b| {
                    crate::curve_pair::apart_past_ends(a, b, &[], Some([&flat, &flat]), band())
                };
                let got = [door(&own, &other), door(&other, &own)];
                assert_eq!(
                    got, [want; 2],
                    "{which:?}, {gap} zeros, line's: {on_the_line}"
                );
            }
        }
    }
}

/// Uniform draws of `(0, 1)`.
fn draws(mut state: u64) -> impl FnMut() -> f64 {
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The planar spline on `(0, 1)` of `degree` over the interior knots
/// `inner`.
fn over(inner: &[f64], degree: usize, net: &[[f64; 2]], weights: Vec<f64>) -> Curve3<f64> {
    let ends = |x: f64| core::iter::repeat_n(x, degree + 1);
    let knots = ends(0.0).chain(inner.iter().copied()).chain(ends(1.0));
    let knots = KnotVector::clamped(knots.collect(), degree).unwrap();
    let net = net.iter().map(|&[x, y]| Point3::new(x, y, 0.0)).collect();
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, net, weights).unwrap()))
}

/// A random spline: of degree two to six, a knot of it repeated or within
/// a hair of another at times, half of them rational, their poles in the
/// unit square flattened by 0.6 and moved up by `shift`.
fn random(next: &mut impl FnMut() -> f64, shift: f64) -> Curve3<f64> {
    let below = |x: f64, n: usize| (x * n as f64) as usize;
    let degree = 2 + below(next(), 5);
    let mut inner = Vec::new();
    for _ in 0..below(next(), 4) {
        let at = 0.05 + 0.9 * next();
        let times = if next() < 0.3 {
            1 + below(next(), degree)
        } else {
            1
        };
        inner.extend(core::iter::repeat_n(at, times));
        if next() < 0.2 && times < degree {
            inner.push(at + 10.0_f64.powf(-3.0 - 10.0 * next()));
        }
    }
    inner.sort_by(f64::total_cmp);
    let count = inner.len() + degree + 1;
    let net: Vec<_> = (0..count).map(|_| [next(), 0.6 * next() + shift]).collect();
    let rational = next() < 0.5;
    let weight = |x: f64| {
        if rational {
            (3.0 * (x - 0.5)).exp()
        } else {
            1.0
        }
    };
    let weights = (0..count).map(|_| weight(next())).collect();
    over(&inner, degree, &net, weights)
}

/// **Two points of a part are never nearer than half the way between them
/// along it**, less what a part leaves out: `|C(s) − C(t)| ≥ ½·l − 3λ/2`,
/// `l` the way and `λ` a quarter of the zero band. Read at `cuts` even
/// places of each part, `l` as the polygon's. The parts run end to end over
/// the whole of `run`.
fn runs_on(c: &Curve3<f64>, run: (f64, f64), parts: &[(f64, f64)], cuts: u32) {
    assert_eq!((parts[0].0, parts[parts.len() - 1].1), run);
    assert!(parts.windows(2).all(|w| w[0].1 == w[1].0), "{parts:?}");
    let left = 0.25 * band().zero();
    for &(l, r) in parts {
        let at = |k: u32| c.eval(l + (r - l) * f64::from(k) / f64::from(cuts));
        let points: Vec<_> = (0..=cuts).map(at).collect();
        for (i, &p) in points.iter().enumerate() {
            let (mut way, mut last) = (0.0, p);
            for &q in &points[i + 1..] {
                way += (q - last).norm();
                last = q;
                let gap = (q - p).norm();
                assert!(
                    gap >= 0.5 * way - 1.5 * left - 1e-14,
                    "({l}, {r}): {gap} on {way}"
                );
            }
        }
    }
}

/// **No part of a random spline closes on itself** ([`runs_on`]), and most
/// are cut into parts.
///
/// Red against: a leg that leans the other way taken into a part.
#[test]
fn no_part_of_a_random_spline_comes_back_to_itself() {
    let mut next = draws(0x1234_5678_9abc_def1);
    let mut cut = 0;
    for _ in 0..60 {
        let c = random(&mut next, 0.0);
        if let Ok(parts) = crate::curve_pair::parts_that_run_on(&Span::new(&c, (0.0, 1.0)), band())
        {
            runs_on(&c, (0.0, 1.0), &parts, 60);
            cut += usize::from(parts.len() > 1);
        }
    }
    assert!(cut > 30, "{cut}");
}

/// **What a part leaves out is counted in all**: a smooth sextic whose
/// pieces each go on along `x` by two legs and round a loop by four
/// shorter ones, a sixty-fourth of the band each. The loop is many bands
/// across, and each leg of it far under one.
///
/// Red against: legs left out by how long each is.
#[test]
fn legs_too_short_to_read_do_not_add_up_to_a_loop() {
    let zero = band().zero();
    let (on, off, spans) = (1.01 * zero / 64.0, 0.99 * zero / 64.0, 600);
    let mut at = [2.0, -0.2];
    let mut net = vec![
        [0.0, 0.0],
        [0.3, -0.1],
        [0.8, -0.18],
        [1.2, -0.2],
        [1.6, -0.2],
    ];
    net.push([at[0] - on, at[1]]);
    for k in 0..spans {
        // Once round and on by 0.4 of a turn, but never straight back.
        let turn = (504.0 * (f64::from(k) + 0.5) / f64::from(spans)) % 360.0;
        let turn = if turn < 180.0 {
            turn.min(140.0)
        } else {
            turn.max(220.0)
        };
        let (sin, cos) = turn.to_radians().sin_cos();
        at[0] += on;
        net.push(at);
        for _ in 0..4 {
            at = [at[0] + off * cos, at[1] + off * sin];
            net.push(at);
        }
        at[0] += on;
    }
    let [x, y] = at;
    net.extend([[x + on, y], [x + 0.4, y], [x + 0.8, y], [x + 1.2, -0.18]]);
    net.extend([[x + 1.7, -0.1], [4.0, 0.0]]);
    let count = f64::from(spans + 2);
    let inner: Vec<f64> = (1..=spans + 1)
        .flat_map(|k| core::iter::repeat_n(f64::from(k) / count, 5))
        .collect();
    let c = over(&inner, 6, &net, vec![1.0; net.len()]);
    if let Ok(parts) = crate::curve_pair::parts_that_run_on(&Span::new(&c, (0.0, 1.0)), band()) {
        runs_on(&c, (0.0, 1.0), &parts, 600);
        panic!("no part is as long as the escalation: {parts:?}");
    }
}

/// **A span as short as rounding says no way and costs nothing**: two knots
/// a hair apart, and a run that starts a hair before a knot, on a cubic
/// arch; and a chain whose first link is a tenth of the band long and runs
/// back. The rest runs on, so the spline is one part.
///
/// Red against: a piece with no way of its own refused, or its way kept
/// for the part it starts.
#[test]
fn a_hair_between_two_knots_is_no_part() {
    let net = [
        [0.0, 0.0],
        [0.7, 0.2],
        [1.5, 0.3],
        [2.5, 0.3],
        [3.3, 0.2],
        [4.0, 0.0],
    ];
    let one = |c: &Curve3<f64>, run: (f64, f64)| {
        let parts = crate::curve_pair::parts_that_run_on(&Span::new(c, run), band());
        assert_eq!(parts, Ok(vec![run]), "{run:?}");
    };
    for hair in [1e-16, 1e-13, 1e-11, 1e-10, 1e-9, 1e-8] {
        one(&over(&[0.5, 0.5 + hair], 3, &net, vec![1.0; 6]), (0.0, 1.0));
        one(&over(&[0.5], 3, &net[..5], vec![1.0; 5]), (0.5 - hair, 1.0));
        one(&over(&[0.5], 3, &net[..5], vec![1.0; 5]), (0.0, 0.5 + hair));
    }
    let back = [
        [0.0, 0.0],
        [-0.1 * band().zero(), 0.0],
        [1.0, 0.0],
        [2.0, 0.0],
    ];
    one(&over(&[0.3, 0.6], 1, &back, vec![1.0; 4]), (0.0, 1.0));
}

/// **Where a knot falls says nothing of the curve**: a bend that is read is
/// read with a knot more put in it, however near its start, its end or
/// another knot, and over a run that starts or ends beside a knot. Forty
/// random bends; and some of just under 120 degrees, whose last leg leans
/// just enough before a knot beside the end, and not after it.
///
/// Red against: a first piece kept short beside a next one that bends too
/// far for it; a leg of rounding read for the way across a cut; and one
/// share asked of a long leg and of a short one.
#[test]
fn a_knot_put_in_a_bend_does_not_change_what_is_read() {
    let mut next = draws(0x5555_1234_9abc_def1);
    let read = |c: &NurbsCurve3<f64>, run: (f64, f64)| {
        let c = Curve3::Nurbs(Arc::new(c.clone()));
        crate::curve_pair::parts_that_run_on(&Span::new(&c, run), band())
    };
    let nurbs = |c: Curve3<f64>| match c {
        Curve3::Nurbs(c) => (*c).clone(),
        _ => unreachable!(),
    };
    let mut bends = Vec::new();
    for k in 0..40 {
        let degree = 2 + (next() * 4.0) as usize;
        let spans = 1 + (next() * 4.0) as usize;
        let inner: Vec<f64> = (1..spans)
            .map(|k| (k as f64 + 0.6 * (next() - 0.5)) / spans as f64)
            .collect();
        // Legs that turn one way, by as much as 100 degrees at a time.
        let (mut at, mut turn) = (
            [f64::from(k % 2) * 100.0, 0.0],
            core::f64::consts::TAU * next(),
        );
        let mut net = vec![at];
        for _ in 1..degree + spans {
            let long = 0.3 + next();
            at = [at[0] + long * turn.cos(), at[1] + long * turn.sin()];
            net.push(at);
            turn += 100_f64.to_radians() * next();
        }
        bends.push(over(&inner, degree, &net, vec![1.0; net.len()]));
    }
    let mut cut = 0;
    for (k, c) in bends.into_iter().map(nurbs).enumerate() {
        let Ok(plain) = read(&c, (0.0, 1.0)) else {
            continue;
        };
        cut += usize::from(plain.len() > 1);
        let mid = 0.1 + 0.8 * next();
        let with = |c: &NurbsCurve3<f64>, u: f64| c.insert_knot(u, 1).unwrap();
        let at_mid = with(&c, mid);
        for d in [1e-7, 1e-6, 1e-3, 0.1, 0.3, 1.0, 3.0, 8.0, 30.0].map(|d| d * band().zero()) {
            let ok = |what: &str, c: &NurbsCurve3<f64>, run: (f64, f64)| {
                let got = read(c, run);
                assert!(got.is_ok(), "bend {k}, {what} at {d:e}: {got:?}");
            };
            if mid + d > mid {
                ok("two knots", &with(&at_mid, mid + d), (0.0, 1.0));
            }
            if 1.0 - d < 1.0 {
                ok("past the start", &with(&c, d), (0.0, 1.0));
                ok("before the end", &with(&c, 1.0 - d), (0.0, 1.0));
            }
            if read(&at_mid, (mid, 1.0)).is_ok() {
                ok("a run from before", &at_mid, (mid - d, 1.0));
            }
            if read(&at_mid, (0.0, mid)).is_ok() {
                ok("a run to past", &at_mid, (0.0, mid + d));
            }
        }
    }
    assert!(cut > 15, "{cut}");
    for bands in [0.5, 1.0, 3.0, 8.0] {
        // A bend small enough that it turns by more than rounding over a
        // few bands of it.
        let (size, d) = (1e5 * band().zero(), 1e-5 * bands);
        let (h, w) = (60_f64.to_radians() - 1.3 * d).sin_cos();
        let net = [[-w, 0.0], [0.0, h], [w, 0.0]].map(|p| p.map(|x| x * size));
        let bend = nurbs(over(&[], 2, &net, vec![1.0; 3]));
        let got = read(&bend.insert_knot(1.0 - d, 1).unwrap(), (0.0, 1.0));
        assert!(
            got.is_ok(),
            "120 degrees, {bands} bands before the end: {got:?}"
        );
    }
}

/// **A corner beside an end is not walked up to**: a run that starts, or
/// ends, a few bands from a corner is refused as short by what is read of
/// its net, and one that turns as sharply over a few bands too.
///
/// Red against: a next piece halved on below the escalation.
#[test]
fn a_corner_beside_an_end_leaves_a_short_part() {
    use crate::curve_pair::PartsUnread::ShortPart;
    let d = 3.0 * band().zero();
    let read =
        |c: &Curve3<f64>| crate::curve_pair::parts_that_run_on(&Span::new(c, (0.0, 1.0)), band());
    let corner = |net: &[[f64; 2]]| read(&over(&[0.5], 1, net, vec![1.0; 3]));
    assert_eq!(corner(&[[0.0, 0.0], [d, 0.0], [-0.5, 1.0]]), Err(ShortPart));
    assert_eq!(corner(&[[-0.5, 1.0], [d, 0.0], [0.0, 0.0]]), Err(ShortPart));
    let hook = [[0.0, 0.0], [d, 0.0], [d, d], [-1.0, d], [-2.0, 0.0]];
    let hook = read(&over(&[0.3, 0.6], 2, &hook, vec![1.0; 5]));
    assert!(
        matches!(
            hook,
            Err(ShortPart | crate::curve_pair::PartsUnread::TurnsBack)
        ),
        "{hook:?}"
    );
}

/// **A spline is cut in time its spans set**, and is read however many it
/// has: five thousand of them, each a piece that runs on.
///
/// Red against: a cap on the pieces a spline may have.
#[test]
fn a_spline_of_many_spans_is_cut() {
    let c = skin(5000, 0.0);
    let parts = crate::curve_pair::parts_that_run_on(&Span::new(&c, (0.0, 5000.0)), band());
    runs_on(&c, (0.0, 5000.0), &parts.unwrap(), 60);
}

/// **Control points held too loosely say no way**, and that is why a box of
/// them is not cut.
#[test]
fn a_net_held_too_loosely_is_not_cut() {
    use crate::curve_pair::PartsUnread;
    let cut = |wide: f64| {
        let x = |x: f64| Interval::from_bounds(x - wide, x + wide);
        let net = [[0.0, 0.0], [1.0, 1.0], [2.0, 0.0]];
        let net = net.map(|[a, b]| Point3::new(x(a), x(b), Interval::from_f64(0.0)));
        let knots = geom_core::spline::Knots::from(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        );
        let weights = vec![Interval::from_f64(1.0); 3];
        let c = NurbsCurve3::new(knots.fixture_at(Interval::from_f64), net.to_vec(), weights);
        let c = Curve3::Nurbs(Arc::new(c.unwrap()));
        let run = (Interval::from_f64(0.0), Interval::from_f64(1.0));
        crate::curve_pair::parts_that_run_on(&Span::new(&c, run), band()).map(|p| p.len())
    };
    assert!(cut(1e-6).is_ok());
    assert_eq!(cut(2.0), Err(PartsUnread::Loose));
}

/// **No pair is shown apart that a sample of it brings within the band**,
/// over random splines ([`random`]), and most that stand apart are shown.
#[test]
fn no_random_pair_is_shown_apart_wrongly() {
    let mut next = draws(0x9e37_79b9_7f4a_7c15);
    let (mut shown, mut clear) = (0, 0);
    for _ in 0..60 {
        let (a, b) = (random(&mut next, 0.0), random(&mut next, 0.35));
        let said = read((&a, (0.0, 1.0)), (&b, (0.0, 1.0)));
        let on =
            |c: &Curve3<f64>| -> Vec<_> { (0..=80).map(|k| c.eval(k as f64 / 80.0)).collect() };
        let (pa, pb) = (on(&a), on(&b));
        let least = pa
            .iter()
            .flat_map(|p| pb.iter().map(|q| (*p - *q).norm()))
            .fold(f64::INFINITY, f64::min);
        // A crossing is a sign the samples' polygons meet, within the
        // sampling's own sagitta.
        let polygons_cross = pa.windows(2).any(|p| {
            pb.windows(2).any(|q| {
                let side = |a: Point3<f64>, b: Point3<f64>, c: Point3<f64>| {
                    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
                };
                side(p[0], p[1], q[0]) * side(p[0], p[1], q[1]) < 0.0
                    && side(q[0], q[1], p[0]) * side(q[0], q[1], p[1]) < 0.0
            })
        });
        if said.is_ok() {
            shown += 1;
            assert!(!polygons_cross && least > band().escalate(), "{least}");
        }
        if !polygons_cross && least > 0.02 {
            clear += 1;
            assert_eq!(said, Ok(()), "{least}");
        }
    }
    assert!(shown >= clear && clear > 5 && shown < 50, "{shown} {clear}");
}

/// **At an enclosure scalar every member is read**: a box of radii that
/// reaches the line is not apart, and one that stops short is.
#[test]
fn a_box_is_apart_only_where_every_member_is() {
    let at = |lo: f64, hi: f64| {
        let r = Interval::from_bounds(lo, hi);
        let zero = Interval::from_f64(0.0);
        let one = Interval::from_f64(1.0);
        let arc = Curve3::ellipse(
            Point3::new(zero, zero, zero),
            Vec3::new(zero, zero, one),
            Size::fixture(Interval::from_f64(4.0)),
            Size::fixture(r),
            Vec3::new(one, zero, zero),
        )
        .unwrap();
        let point = |x: f64| Point3::new(Interval::from_f64(x), Interval::from_f64(2.0), zero);
        let over = Curve3::line(point(-1.0), UnitVec3::exact_x());
        let span = |t: f64| Interval::from_f64(t);
        apart(
            &Span::new(&arc, (span(1.0), span(2.0))),
            &Span::new(&over, (span(0.0), span(2.0))),
            Vec3::new(zero, zero, one),
        )
    };
    assert_eq!(at(1.0, 1.9), Ok(()));
    assert!(at(1.0, 2.1).is_err());
}

/// **A search that runs out answers nothing**, and one at its coordinates'
/// resolution says that.
#[test]
fn a_search_that_runs_out_answers_nothing() {
    let x = Interval::from_f64;
    let node = |u: f64, v: f64| Node {
        at: [x(u), x(v)],
        weight: x(1.0),
    };
    let run = |nodes: Vec<Node<2>>| Run::over(&[Net::new(nodes).unwrap()]).unwrap();
    let (a, b) = (
        run(vec![node(0.0, 0.0), node(1.0, 0.0)]),
        run(vec![node(0.0, 0.1), node(1.0, 0.1)]),
    );
    let size = |b: &super::nets::Extents<2>| b[0].1 - b[0].0;
    // Boxes alone, asked for more than a hair under the gap.
    let boxes = |a: &Run<2>, b: &Run<2>, _: &mut usize| {
        Way::AtLeast(
            super::nets::between(a.bounds(), b.bounds(), [1.0; 2]) - a.bounds()[0].1
                + a.bounds()[0].0,
        )
    };
    assert!(search((&a, &b), 0.05, 1 << 10, size, boxes).is_ok());
    assert_eq!(search((&a, &b), 0.05, 5, size, boxes), Err(Unclear::Spent));
    let least = run(vec![node(0.5, 0.5), node(0.5, 0.5)]);
    let none = |_: &Run<2>, _: &Run<2>, _: &mut usize| Way::AtLeast(0.0);
    assert_eq!(
        search((&least, &least), 0.05, 1 << 10, size, none),
        Err(Unclear::Resolved)
    );
    assert!(
        Net::<2>::new(vec![Node {
            at: [x(0.0); 2],
            weight: x(0.0)
        }])
        .is_none()
    );
    assert!(pieces(&Span::new(&skin(1, 0.0), (0.0, 1.0))).is_some());
}

/// **The door asks the nets** ([`crate::curve_pair::apart_past_ends`]): two
/// long splines a micrometre apart.
///
/// Red against: the walk alone, which gives out on them at ε = 1e-9 and
/// 1e-12.
#[test]
fn the_door_reads_two_spans_side_by_side_by_their_nets() {
    let gap = (100.0 * band().escalate()).max(1e-6);
    let whole = (0.0, 8.0);
    let (inner, outer) = (skin(8, 0.0), skin(8, gap));
    let (a, b) = (Span::new(&inner, whole), Span::new(&outer, whole));
    assert!(past_on(&flat(), (&a, &b), &[], band()));
}
