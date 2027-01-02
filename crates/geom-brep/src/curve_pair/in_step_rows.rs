//! **One curve on two nets is one run** ([`super::walk`], "One curve on two
//! nets"): a part of an edge against the whole of it on a net of its own, a
//! straight spline against a line, and what is near enough to be taken for
//! one and is none.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Interval, Point3, Real, UnitVec3};

use super::{Hit, MeetFault, MeetRefusal, Meetings, Sense, Span, SpanEnd, meet};
use crate::roots::Unsettled;

type Met = Result<Meetings<f64>, MeetRefusal<f64>>;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn at([x, y]: [f64; 2]) -> Point3<f64> {
    Point3::new(x, y, 0.0)
}

/// The one-span spline of degree `poles.len() − 1` on `[0, 1]`.
fn bezier(poles: &[[f64; 2]], weights: &[f64]) -> NurbsCurve3<f64> {
    let d = poles.len() - 1;
    let knots = [vec![0.0; d + 1], vec![1.0; d + 1]].concat();
    let knots = KnotVector::clamped(knots, d).unwrap();
    NurbsCurve3::new(
        knots,
        poles.iter().copied().map(at).collect(),
        weights.to_vec(),
    )
    .unwrap()
}

/// An arch: `(x, 1.2·x·(1 − x))`.
fn arch() -> NurbsCurve3<f64> {
    bezier(&[[0.0, 0.0], [0.5, 0.6], [1.0, 0.0]], &[1.0; 3])
}

/// `c` over `[lo, hi]` on a net and a domain of its own.
fn part(c: &NurbsCurve3<f64>, lo: f64, hi: f64) -> NurbsCurve3<f64> {
    c.cut_to((lo, hi)).unwrap().0.on_domain(0.0, 1.0).unwrap()
}

fn curve(c: &NurbsCurve3<f64>) -> Curve3<f64> {
    Curve3::Nurbs(Arc::new(c.clone()))
}

/// The line `y = height` from `x = 0`.
fn level(height: f64) -> Curve3<f64> {
    Curve3::line(
        at([0.0, height]),
        UnitVec3::along(at([1.0, 0.0]) - at([0.0; 2])),
    )
}

fn whole(c: &Curve3<f64>) -> Span<'_, f64> {
    match c {
        Curve3::Nurbs(n) => Span::new(c, n.domain()),
        _ => Span::new(c, (0.0, 1.0)),
    }
}

/// `a` against `b` in both orders, and against `b` run back in both.
fn every_way(a: &Curve3<f64>, b: &Curve3<f64>) -> [(Met, Sense); 4] {
    let Curve3::Nurbs(n) = b else {
        panic!("the second is a spline")
    };
    let back = Curve3::Nurbs(Arc::new(n.reversed()));
    [(b, Sense::Same), (&back, Sense::Opposite)]
        .map(|(b, sense)| {
            [
                (meet(&whole(a), &whole(b), band()), sense),
                (meet(&whole(b), &whole(a), band()), sense),
            ]
        })
        .concat()
        .try_into()
        .unwrap()
}

/// One run, which way it goes, a point of it inside both, and nothing beside.
fn one_run(a: &Curve3<f64>, b: &Curve3<f64>, label: &str) {
    for (met, sense) in every_way(a, b) {
        let met = met.unwrap_or_else(|e| panic!("{label}: one run: {:?}", e.fault));
        assert_eq!(met.shared, Some(sense), "{label}");
        assert!(met.shares_a_run(), "{label}: {met:?}");
        assert!(
            met.beside.is_empty() && met.undecided.is_none(),
            "{label}: {met:?}"
        );
    }
}

/// Refused at the walk's budget: no run is claimed, and no meeting.
fn not_read(a: &Curve3<f64>, b: &Curve3<f64>, label: &str) {
    for (met, _) in every_way(a, b) {
        let fault = met.map(|met| met.shared).unwrap_err().fault;
        assert_eq!(fault, MeetFault::Unsettled(Unsettled::Exhausted), "{label}");
    }
}

/// **A part of an edge on a net of its own runs with it**: at either end, in
/// the middle and over all of it; past its end, where each has a part the
/// other has not; raised to degree three; and with a knot of its own. Both
/// orders, both ways round. Red where the two are not brought to one net, or
/// the map is always taken to rise.
#[test]
fn a_part_of_an_edge_on_its_own_net_runs_with_it() {
    let arch = arch();
    let all = curve(&arch);
    for (lo, hi) in [(0.0, 1.0), (0.0, 0.3), (0.6, 1.0), (0.25, 0.75), (0.1, 0.9)] {
        let own = part(&arch, lo, hi);
        one_run(&all, &curve(&own), &format!("{lo} to {hi}"));
        let raised = own.elevate_degree(1).unwrap();
        one_run(&all, &curve(&raised), &format!("{lo} to {hi}, raised"));
        let knotted = own.insert_knot(0.375, 1).unwrap();
        one_run(
            &all,
            &curve(&knotted),
            &format!("{lo} to {hi}, with a knot"),
        );
    }
    let (left, right) = (part(&arch, 0.0, 0.7), part(&arch, 0.4, 1.0));
    one_run(&curve(&left), &curve(&right), "two that lap");
}

/// The straight cubic along the line, evenly, `off` above it.
fn even(off: f64) -> Curve3<f64> {
    let third = 1.0 / 3.0;
    curve(&bezier(
        &[
            [-0.5, off],
            [-0.5 + third, off],
            [-0.5 + 2.0 * third, off],
            [0.5, off],
        ],
        &[1.0; 4],
    ))
}

/// The same path run unevenly.
fn uneven(off: f64) -> Curve3<f64> {
    curve(&bezier(
        &[[-0.5, off], [-0.4, off], [0.3, off], [0.5, off]],
        &[1.0; 4],
    ))
}

/// **A straight spline runs with a line where it runs evenly**, within the
/// zero of it; 5 zeros off it escalates, and 30 off the two meet nowhere. One
/// that runs unevenly along the line is not read, and refuses at each.
#[test]
fn a_straight_spline_runs_with_a_line_where_it_runs_evenly() {
    let line = level(0.0);
    one_run(&line, &even(0.0), "on it");
    one_run(&line, &even(0.5e-9), "half a zero off");
    not_read(&line, &uneven(0.0), "uneven");
    not_read(&line, &uneven(0.5e-9), "uneven, half a zero off");
    not_read(&line, &uneven(5e-9), "uneven, five zeros off");
    not_read(&line, &uneven(30e-9), "uneven, thirty zeros off");
    for (met, _) in every_way(&line, &even(5e-9)) {
        let fault = met.map(|met| met.shared).unwrap_err().fault;
        assert!(matches!(fault, MeetFault::Escalated(_)), "{fault:?}");
    }
    for (met, _) in every_way(&line, &even(30e-9)) {
        let met = met.unwrap_or_else(|e| panic!("30 off: {:?}", e.fault));
        assert!(met.shared.is_none() && met.points.is_empty(), "{met:?}");
    }
}

/// **Weights one up to a factor are one set; any others are charged.** A
/// rational arch runs with its part whose weights are all three times as
/// large. Two nets with one set of poles and two of weights share their ends
/// and their middle and are two curves: no run. Red where the reading leaves
/// the weights out.
#[test]
fn nets_with_other_weights_are_one_run_only_up_to_a_factor() {
    let poles = [[0.0, 0.0], [0.5, 0.6], [1.0, 0.0]];
    let arch = bezier(&poles, &[1.0, 0.7, 1.3]);
    let own = part(&arch, 0.2, 0.9);
    let thrice = own.weights().iter().map(|w| 3.0 * w).collect();
    let own = NurbsCurve3::new(own.knot_values().clone(), own.control().to_vec(), thrice);
    one_run(
        &curve(&arch),
        &curve(&own.unwrap()),
        "three times the weights",
    );
    let wave = [[0.0, 0.0], [0.3, 0.4], [0.7, -0.4], [1.0, 0.0]];
    let (light, heavy) = (
        bezier(&wave, &[1.0; 4]),
        bezier(&wave, &[1.0, 1.5, 1.5, 1.0]),
    );
    assert!((light.eval(0.25) - heavy.eval(0.25)).norm() > 1e-3);
    for (met, _) in every_way(&curve(&light), &curve(&heavy)) {
        let shared = met.map_or_else(|e| e.shared, |met| met.shared);
        assert_eq!(shared, None, "two curves");
    }
}

/// **The weights' charge reaches to the farthest pole, wherever the two ends
/// stand**: two nets on one loop of poles, whose ends are 50 zeros apart and
/// whose weights differ by a hundredth, share their ends and their middle and
/// are two curves. Red where the reach is read from the first pole to the last.
#[test]
fn a_loop_of_poles_with_other_weights_is_no_run() {
    let shut = 50.0 * band().zero();
    let loop_of = [[0.0, 0.0], [0.6, 0.4], [shut - 0.6, -0.4], [shut, 0.0]];
    let (light, heavy) = (
        bezier(&loop_of, &[1.0; 4]),
        bezier(&loop_of, &[1.0, 1.01, 1.01, 1.0]),
    );
    assert!((light.eval(0.25) - heavy.eval(0.25)).norm() > 1e-4);
    for (met, _) in every_way(&curve(&light), &curve(&heavy)) {
        let shared = met.map_or_else(|e| e.shared, |met| met.shared);
        assert_eq!(shared, None, "two curves");
    }
}

/// **A spline that comes back to the line's end, where their run ended, meets
/// it there once more beside the run**, at that end of the line, both ways
/// round. Red where the way the run goes does not say which end of the line it
/// is.
#[test]
fn a_return_to_the_runs_end_is_a_meeting_beside_it() {
    let line = level(0.0);
    let path = [[0.5, 0.0], [1.5, 0.0], [1.5, 1.0], [1.3, 0.6], [1.0, 0.0]];
    let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0], 1).unwrap();
    let back = NurbsCurve3::new(knots, path.map(at).to_vec(), vec![1.0; 5]).unwrap();
    for (k, (met, sense)) in every_way(&line, &curve(&back)).into_iter().enumerate() {
        let met = met.unwrap_or_else(|e| panic!("{k}: {:?}", e.fault));
        assert_eq!(met.shared, Some(sense), "{k}");
        assert!(met.undecided.is_none(), "{k}: {met:?}");
        let [m] = &met.beside[..] else {
            panic!("{k}: one meeting beside the run: {met:?}")
        };
        let (on_line, on_back) = if k % 2 == 0 {
            (m.on_a, m.on_b)
        } else {
            (m.on_b, m.on_a)
        };
        let far = match sense {
            Sense::Same => SpanEnd::Stop,
            Sense::Opposite => SpanEnd::Start,
        };
        assert_eq!(on_line, Hit::End(SpanEnd::Stop), "{k}");
        assert_eq!(on_back, Hit::End(far), "{k}");
        assert!((m.point - at([1.0, 0.0])).norm() <= band().zero(), "{k}");
    }
}

/// **Two edges that lap by a few zeros share no run**: a line and a straight
/// spline that starts 3 or 20 zeros before the line stops. Red where a run
/// needs no length.
#[test]
fn a_lap_of_a_few_zeros_is_no_run() {
    let line = level(0.0);
    for lap in [3e-9, 20e-9] {
        let on = 1.0 - lap;
        let third = 1.0 / 3.0;
        let next = curve(&bezier(
            &[
                [on, 0.0],
                [on + third, 0.0],
                [on + 2.0 * third, 0.0],
                [on + 1.0, 0.0],
            ],
            &[1.0; 4],
        ));
        for (met, _) in every_way(&line, &next) {
            let shared = met.map_or_else(|e| e.shared, |met| met.shared);
            assert_eq!(shared, None, "a lap of {lap:e}");
        }
    }
}

/// **At `Interval`, over points**, a whole edge on a net of its own runs with
/// it: run back, with a knot of its own, raised, moved by 0.4 zeros along the
/// chord, and a straight one with a line. A part of one is refused typed: its
/// ends' feet are enclosures there, and a net is cut only at a point.
#[test]
fn a_whole_edge_on_its_own_net_runs_with_it_at_interval() {
    let point = |p: &Point3<f64>| {
        Point3::new(
            Interval::from_f64(p.x),
            Interval::from_f64(p.y),
            Interval::from_f64(p.z),
        )
    };
    let lift = |c: &NurbsCurve3<f64>| {
        let knots: Knots<Interval> = c.knot_values().fixture_at(Interval::from_f64);
        let weights = c.weights().iter().map(|&w| Interval::from_f64(w)).collect();
        let net = NurbsCurve3::new(knots, c.control().iter().map(point).collect(), weights);
        Curve3::Nurbs(Arc::new(net.unwrap()))
    };
    let whole = |c: &Curve3<Interval>| match c {
        Curve3::Nurbs(n) => n.knot_values().domain(),
        _ => (Interval::zero(), Interval::one()),
    };
    let met = |a: &Curve3<Interval>, b: &Curve3<Interval>| {
        let spans = [a, b].map(|c| Span::new(c, whole(c)));
        [(0, 1), (1, 0)].map(|(x, y)| meet(&spans[x], &spans[y], band()))
    };
    let arch = arch();
    let along = Point3::new(Interval::one(), Interval::zero(), Interval::zero());
    let line = Curve3::line(
        point(&at([0.0; 2])),
        UnitVec3::along(along - point(&at([0.0; 2]))),
    );
    let by = 0.4e-9;
    let moved = bezier(&[[by, 0.0], [0.5 + by, 0.6], [1.0 + by, 0.0]], &[1.0; 3]);
    let straight = bezier(&[[0.0, 0.0], [0.5, 0.0], [1.0, 0.0]], &[1.0; 3]);
    for (label, a, b, sense) in [
        (
            "run back",
            lift(&arch),
            lift(&arch.reversed()),
            Sense::Opposite,
        ),
        (
            "a knot",
            lift(&arch),
            lift(&arch.insert_knot(0.375, 1).unwrap()),
            Sense::Same,
        ),
        (
            "raised",
            lift(&arch),
            lift(&arch.elevate_degree(1).unwrap()),
            Sense::Same,
        ),
        ("moved", lift(&arch), lift(&moved), Sense::Same),
        ("on a line", line, lift(&straight), Sense::Same),
    ] {
        for met in met(&a, &b) {
            let met = met.unwrap_or_else(|e| panic!("{label}: {:?}", e.fault));
            assert_eq!(met.shared, Some(sense), "{label}");
            assert!(
                met.shares_a_run() && met.beside.is_empty(),
                "{label}: {met:?}"
            );
        }
    }
    for met in met(&lift(&arch), &lift(&part(&arch, 0.25, 0.75))) {
        let refused = met.unwrap_err();
        assert_eq!(refused.fault, MeetFault::Unsettled(Unsettled::Exhausted));
        assert_eq!(refused.shared, None);
    }
}
