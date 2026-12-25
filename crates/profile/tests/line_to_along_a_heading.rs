//! **`line_to` from a directed tip**: the leg runs along the bound
//! direction, and its target is checked to lie there (PATHS-DESIGN §2
//! "Legs"). Every distance is a multiple of the run's own ε, so each row
//! means the same on every tolerance leg.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;

use geom_core::{Point2, Tol};
use profile::path::program::{Pen, pen};
use profile::path::{HasPos, NoAng, WithIncoming};
use profile::{
    ArcData, ArcSide, Open, PartialPath, PathError, PathErrorKind, ReplayErrorKind, Start, Step,
    Sweep, Target, replay,
};
use test_utils::fuzz::Rng;

test_utils::gated_to![
    "crates/profile/src/path.rs",
    "crates/profile/src/path/program.rs",
    "crates/profile/src/path/shape.rs",
];

fn tol() -> Tol {
    Tol::witness()
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

fn bits(q: Point2<f64>) -> (u64, u64) {
    (q.x.to_bits(), q.y.to_bits())
}

type LegEnd = Result<PartialPath<f64, HasPos<WithIncoming>, NoAng>, PathError<f64>>;

/// A leg to a point, from one tip.
type LegTo = dyn Fn(Point2<f64>) -> LegEnd;

/// How a leg came out: the vertex it ends at, or its refusal's class.
fn outcome(leg: LegEnd) -> Result<(u64, u64), PathErrorKind> {
    match leg {
        Ok(tip) => {
            let Ok(Some(Pen { at, .. })) = pen(tip.recorded(), None, tol()) else {
                panic!("a leg end has a pen")
            };
            Ok(bits(at))
        }
        Err(e) => Err(e.kind()),
    }
}

/// East of the origin, one metre long.
fn east_leg() -> PartialPath<f64, HasPos<WithIncoming>, NoAng> {
    Open.at(p(0.0, 0.0)).line_to(p(1.0, 0.0), tol()).unwrap()
}

/// **The target is on the bound ray, or the leg refuses**, from the entry
/// and at a corner alike. On it within the band, the vertex is the
/// written target bit for bit, and not its projection.
#[test]
fn a_target_is_checked_against_a_written_heading() {
    let (eps, k) = (tol().eps(), tol().k());
    let from_the_entry = |q| {
        Open.at(p(1.0, 0.0))
            .angle(FRAC_PI_2, tol())
            .unwrap()
            .line_to(q, tol())
    };
    let at_a_corner = |q| {
        east_leg()
            .angle(FRAC_PI_2, tol())
            .unwrap()
            .line_to(q, tol())
    };
    let turned = |q| east_leg().turn(FRAC_PI_2, tol()).unwrap().line_to(q, tol());
    let legs: [(&str, &LegTo); 3] = [
        ("from the entry", &from_the_entry),
        ("at a corner", &at_a_corner),
        ("after a turn", &turned),
    ];
    for (what, leg) in legs {
        for miss in [0.0, 0.5 * eps, -0.5 * eps] {
            let q = p(1.0 + miss, 2.0);
            assert_eq!(outcome(leg(q)), Ok(bits(q)), "{what}, {miss:e} off");
        }
        match leg(p(1.0 - 20.0 * k * eps, 2.0)) {
            Err(PathError::ContinuationTargetOffRay { across, along }) => {
                let (across, along) = (crate::common::told(&across), crate::common::told(&along));
                assert!((across - 20.0 * k * eps).abs() < eps, "{what}: {across:e}");
                assert!((along - 2.0).abs() < 1e-9, "{what}: {along}");
            }
            other => panic!("{what}, off the ray: {:?}", outcome(other)),
        }
        for (where_, q, want) in [
            (
                "in band",
                p(1.0 + 0.5 * (1.0 + k) * eps, 2.0),
                PathErrorKind::Escalated,
            ),
            ("behind", p(1.0, -2.0), PathErrorKind::NonpositiveLeg),
            ("at the tip", p(1.0, 0.0), PathErrorKind::NonpositiveLeg),
        ] {
            assert_eq!(outcome(leg(q)), Err(want), "{what}, {where_}");
        }
    }
}

/// **A corner's turn is classified over the leg drawn**, as `line(len)`
/// from the same tip classifies it: a turn definite over the arriving
/// metre is zero over a leg too short to show it, in band over a longer
/// one, and a corner past that. The corner it draws is `line(len)`'s,
/// undeclared.
#[test]
fn a_corner_is_read_over_the_leg_to_the_point() {
    let (eps, k) = (tol().eps(), tol().k());
    // Definite over the arriving metre at every ε a leg runs.
    let turn = 0.01_f64;
    let over = |margin: f64| margin / turn.sin();
    for (len, want) in [
        (
            over(0.5 * eps),
            Some(PathErrorKind::JunctionTurnWithinTolerance),
        ),
        (over(0.5 * (1.0 + k) * eps), Some(PathErrorKind::Escalated)),
        (over(3.0 * k * eps), None),
    ] {
        let tip = || east_leg().turn(turn, tol()).unwrap();
        let q = p(1.0 + len * turn.cos(), len * turn.sin());
        let (by_length, to_point) = (
            outcome(tip().line(len, tol())),
            outcome(tip().line_to(q, tol())),
        );
        assert_eq!(to_point.err(), want, "to a point {len:e} on");
        assert_eq!(by_length.err(), want, "by the length {len:e}");
    }
    let corner = || east_leg().toward(0.0, 1.0, tol()).unwrap();
    let closed = |tip: LegEnd| {
        tip.unwrap()
            .line_to(p(0.0, 2.0), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap()
            .loop_
    };
    let drawn = closed(corner().line_to(p(1.0, 2.0), tol()));
    assert_eq!(drawn.constructed_joints(), &[] as &[usize]);
    assert_eq!(
        format!("{drawn:?}"),
        format!("{:?}", closed(corner().line(2.0, tol())))
    );
}

/// **A cusp's leg runs back along its ray**: off a straight leg it lies
/// over it and refuses at the close, and off an arc it draws.
#[test]
fn a_cusp_leaves_to_a_point_off_an_arc_only() {
    let over_the_leg = east_leg()
        .cusp()
        .line_to(p(-1.0, 0.0), tol())
        .unwrap()
        .line_to(p(0.0, 1.0), tol())
        .unwrap()
        .line_to(Start, tol());
    assert_eq!(
        over_the_leg.map(|_| ()).map_err(|e| e.kind()),
        Err(PathErrorKind::CuspDoublesBackOverLeg)
    );
    // A quarter turn left from (1, 0) heading east ends at (2, 1) heading
    // north, so its cusp heads south.
    let end = p(2.0, -1.0);
    let off_an_arc = east_leg()
        .tangent()
        .arc_to(
            Sweep {
                r: 1.0,
                side: ArcSide::Left,
                angle: FRAC_PI_2,
            },
            tol(),
        )
        .unwrap()
        .cusp()
        .line_to(end, tol())
        .unwrap()
        .line_to(Start, tol())
        .expect("a cusp leaves an arc on a line")
        .loop_;
    assert_eq!(bits(off_an_arc.vertices()[3]), bits(end));
    assert!(
        off_an_arc.constructed_joints().contains(&2),
        "the cusp is a declared joint: {:?}",
        off_an_arc.constructed_joints()
    );
}

/// **A fillet's bound arrival runs on to the point**: the leg is
/// `line(len)`'s from the same tip, drawn from the fillet arc's end past
/// the anchor, and a target short of the anchor is behind the departure.
#[test]
fn a_bound_arrival_runs_on_to_the_point() {
    let arrival = || {
        Open.at(p(0.0, 0.0))
            .toward(1.0, 0.0, tol())
            .unwrap()
            .fillet(0.5, tol())
            .unwrap()
            .at(p(2.0, 1.0), tol())
            .unwrap()
            .toward(0.0, 1.0, tol())
            .unwrap()
    };
    let closed = |tip: LegEnd| {
        tip.unwrap()
            .line_to(p(0.0, 2.0), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap()
            .loop_
    };
    assert_eq!(
        format!("{:?}", closed(arrival().line_to(p(2.0, 2.0), tol()))),
        format!("{:?}", closed(arrival().line(1.0, tol()))),
    );
    assert_eq!(
        outcome(arrival().line_to(p(2.0, 0.75), tol())),
        Err(PathErrorKind::NonpositiveLeg)
    );
    // The entry stands on the arrival's line, so the leg closes.
    let onto_the_start = Open
        .at(p(0.0, 0.0))
        .toward(1.0, 0.0, tol())
        .unwrap()
        .line(4.0, tol())
        .unwrap()
        .toward(0.0, 1.0, tol())
        .unwrap()
        .fillet(0.5, tol())
        .unwrap()
        .at(p(2.0, 2.0), tol())
        .unwrap()
        .toward(-1.0, -1.0, tol())
        .unwrap()
        .line_to(Start, tol())
        .expect("the arrival closes at the entry")
        .loop_;
    assert_eq!(onto_the_start.vertices().len(), 4);
}

/// **Closing**, checked against the ray as any target is: the seam still
/// has to be a corner, or declared, and a chain that has drawn nothing
/// has no seam to read.
#[test]
fn a_directed_leg_closes_at_the_start() {
    let (south, east) = ((0.0, -1.0), (1.0, 0.0));
    // From the entry heading `first`, round to (0, 1), on the y axis, or
    // to (-1, 0), on the x axis.
    let round = |first: (f64, f64), to: Point2<f64>| {
        Open.at(p(0.0, 0.0))
            .toward(first.0, first.1, tol())
            .unwrap()
            .line(1.0, tol())
            .unwrap()
            .line_to(p(1.0, 1.0), tol())
            .unwrap()
            .line_to(to, tol())
            .unwrap()
    };
    let corner = |to: (f64, f64)| {
        round(east, p(0.0, 1.0))
            .toward(to.0, to.1, tol())
            .unwrap()
            .line_to(Start, tol())
    };
    let lp = corner(south).expect("the entry is on the ray").loop_;
    assert_eq!(lp.vertices().len(), 4, "the close mints no vertex");
    assert_eq!(lp.constructed_joints(), &[] as &[usize]);
    assert_eq!(
        corner((0.1, -1.0)).map(|_| ()).map_err(|e| e.kind()),
        Err(PathErrorKind::ContinuationTargetOffRay)
    );

    let smooth = || {
        round(east, p(-1.0, 0.0))
            .toward(east.0, east.1, tol())
            .unwrap()
    };
    assert_eq!(
        smooth()
            .line_to(Start, tol())
            .map(|_| ())
            .map_err(|e| e.kind()),
        Err(PathErrorKind::SeamTurnWithinTolerance)
    );
    let lp = smooth()
        .line_to(Start.arrives_tangent(), tol())
        .expect("the declared seam closes")
        .loop_;
    assert!(lp.constructed_joints().contains(&0));

    let bare = || Open.at(p(0.0, 0.0)).angle(0.3, tol()).unwrap();
    for (what, got) in [
        ("Start", bare().line_to(Start, tol())),
        ("arriving", bare().line_to(Start.arrives_tangent(), tol())),
    ] {
        assert_eq!(
            got.map(|_| ()).map_err(|e| e.kind()),
            Err(PathErrorKind::ClosesWithNothingDrawn),
            "{what}: nothing is drawn"
        );
    }
    let said = Open
        .at(p(0.0, 0.0))
        .line_to(Start, tol())
        .expect_err("from the entry itself")
        .to_string();
    assert!(said.contains("nothing is drawn yet"), "{said}");
    assert!(!said.contains("kernel"), "{said}");
}

/// **The seam is read over the shorter of the close and the first leg**,
/// the close here: a turn at the start that shows over the first metre
/// is zero over a close too short to show it, in band over a longer one,
/// and a corner past that.
#[test]
fn a_seam_is_read_over_the_directed_close() {
    let (eps, k) = (tol().eps(), tol().k());
    let turn = 0.05_f64;
    let zero = 0.5 * (1.0 + k * turn.sin()) * eps;
    assert!(
        k * eps * turn.sin() < zero && zero < eps,
        "K leaves it room"
    );
    for (margin, want) in [
        (zero, Some(PathErrorKind::SeamTurnWithinTolerance)),
        (0.5 * (1.0 + k) * eps, Some(PathErrorKind::Escalated)),
        (3.0 * k * eps, None),
    ] {
        let len = margin / turn.sin();
        let closed = Open
            .at(p(0.0, 0.0))
            .toward(1.0, 0.0, tol())
            .unwrap()
            .line(1.0, tol())
            .unwrap()
            .line_to(p(1.0, 1.0), tol())
            .unwrap()
            .line_to(p(-1.0, 1.0), tol())
            .unwrap()
            .line_to(p(-len * turn.cos(), -len * turn.sin()), tol())
            .unwrap()
            .angle(turn, tol())
            .unwrap()
            .line_to(Start, tol());
        assert_eq!(
            closed.map(|_| ()).map_err(|e| e.kind()).err(),
            want,
            "a close {len:e} long"
        );
    }
}

/// What a program lowers to, or how it refuses: the closed loop, or the
/// refusal with its step, every number spelled to the bit.
fn lowered(steps: &[Step<f64>]) -> (Option<usize>, String) {
    match replay(steps, tol()) {
        Ok(lp) => (None, format!("{lp:?}")),
        Err(e) => {
            let step = e.step();
            match e.kind {
                ReplayErrorKind::Path(e) => (Some(step), format!("{:?}", e.refusal())),
                ReplayErrorKind::Transition { state, verb } => {
                    (Some(step), format!("{state:?} {verb:?}"))
                }
            }
        }
    }
}

/// `head`, a continuation to `target` and `tail`, written with
/// `continue_to` and with `.tangent().line_to`: they lower to one loop,
/// or refuse alike.
fn both_spellings_agree(head: &[Step<f64>], target: Target<f64>, tail: &[Step<f64>]) -> bool {
    let old = [head, &[Step::ContinueTo(target)], tail].concat();
    let new = [head, &[Step::Tangent, Step::LineTo(target)], tail].concat();
    let (old_at, was) = lowered(&old);
    let (new_at, now) = lowered(&new);
    // The new spelling has one step more, before the leg.
    let shifted = old_at.map(|at| at + usize::from(at >= head.len()));
    assert_eq!(
        (shifted, &was),
        (new_at, &now),
        "\n{head:?}\n{target:?}\n{tail:?}\n{}",
        test_utils::fuzz::replay()
    );
    old_at.is_none()
}

/// **`continue_to(t)` is `.tangent().line_to(t)`**, bit for bit, on each
/// way a continuation ends: a point on the ray and near it, after a line,
/// an arc and a run of continuations, the close, undeclared and declared.
#[test]
fn a_continuation_is_a_declared_leg_to_the_point() {
    let eps = tol().eps();
    let to = |x, y| Step::LineTo(Target::Point(p(x, y)));
    let line = vec![Step::At(p(0.0, 0.0)), to(1.0, 0.0)];
    let arc = vec![
        Step::At(p(0.0, 0.0)),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::ArcTo(ArcData::Sweep {
            r: 1.0,
            side: ArcSide::Left,
            angle: 0.7,
        }),
    ];
    let run = vec![
        Step::At(p(0.0, 0.0)),
        to(1.0, 0.0),
        Step::ContinueTo(Target::Point(p(2.0, 0.5 * eps))),
    ];
    let past = [to(3.0, 4.0), to(0.0, 4.0), Step::LineTo(Target::Start)];
    let off_the_arc = {
        let Ok(Some(tip)) = pen(&arc, None, tol()) else {
            panic!("the arc ends")
        };
        tip.at + tip.heading.unwrap().get() * 1.5
    };
    let onto_the_start = vec![
        Step::At(p(0.0, 0.0)),
        to(1.0, 0.0),
        to(1.0, 1.0),
        to(0.0, 1.0),
        to(0.0, 0.5),
    ];
    let along_the_start = vec![
        Step::At(p(0.0, 0.0)),
        to(1.0, 0.0),
        to(1.0, 1.0),
        to(-2.0, 1.0),
        to(-2.0, 0.0),
        to(-1.0, 0.0),
    ];
    type Row<'a> = (&'a [Step<f64>], Target<f64>, &'a [Step<f64>]);
    let builds: [Row; 6] = [
        (&line, Target::Point(p(2.0, 0.0)), &past),
        (&line, Target::Point(p(2.0, -0.5 * eps)), &past),
        (&arc, Target::Point(off_the_arc), &past),
        (&run, Target::Point(p(2.5, 0.0)), &past),
        (&onto_the_start, Target::Start, &[]),
        (&along_the_start, Target::StartArriving, &[]),
    ];
    for (head, target, tail) in builds {
        assert!(
            both_spellings_agree(head, target, tail),
            "{head:?} to {target:?} builds"
        );
    }
}

/// The same, over random chains and targets on, near, off and behind the
/// ray, and closes the last leg heads for.
#[test]
fn no_continuation_differs_from_its_declared_leg() {
    let mut r = test_utils::fuzz::start("line-to-along-a-heading");
    let (eps, k) = (tol().eps(), tol().k());
    let point = |r: &mut Rng| p(r.range(-3.0, 3.0), r.range(-3.0, 3.0));
    let leg = |r: &mut Rng| match r.below(5) {
        0 | 1 => vec![Step::LineTo(Target::Point(point(r)))],
        2 => vec![Step::ArcTo(ArcData::Bulge {
            target: Target::Point(point(r)),
            b: r.range(-0.9, 0.9),
        })],
        3 => vec![
            Step::Tangent,
            Step::ArcTo(ArcData::End {
                target: Target::Point(point(r)),
            }),
        ],
        _ => vec![
            Step::Angle(r.range(-3.0, 3.0)),
            Step::Line(r.range(0.1, 2.0)),
        ],
    };
    for _ in 0..test_utils::fuzz::scaled(2_000) {
        let start = point(&mut r);
        let mut head = vec![Step::At(start)];
        // A direction for the first side, which a close may arrive along.
        let theta = r.range(-3.0, 3.0);
        let first = [Step::Angle(theta), Step::Line(r.range(0.1, 2.0))];
        head.extend(first);
        for _ in 0..r.below(3) {
            head.extend(leg(&mut r));
        }
        let close = r.below(3) == 0;
        if close {
            // Two legs of one line that ends at the start.
            let back = if r.below(2) == 0 {
                theta
            } else {
                r.range(-3.0, 3.0)
            };
            let u = geom_core::Vec2::new(back.cos(), back.sin());
            let (near, far) = (r.range(0.1, 1.0), r.range(1.1, 2.0));
            head.push(Step::LineTo(Target::Point(start - u * far)));
            head.push(Step::LineTo(Target::Point(start - u * near)));
        }
        let Ok(Some(Pen {
            at,
            heading: Some(heading),
            ..
        })) = pen(&head, None, tol())
        else {
            continue;
        };
        let u = heading.get();
        let target = if close {
            [Target::Start, Target::StartArriving][r.below(2)]
        } else {
            let miss = [0.0, 0.0, 0.9, -0.9, 0.5 * (1.0 + k), 2.0 * k][r.below(6)] * eps;
            let along = [r.range(0.1, 2.0), r.range(0.1, 2.0), 5.0 * k * eps, -0.5][r.below(4)];
            Target::Point(at + u * along + geom_core::Vec2::new(-u.y, u.x) * miss)
        };
        let mut tail = Vec::new();
        if !close {
            if r.below(3) == 0 {
                tail.push(Step::Line(r.range(0.1, 1.0)));
            }
            tail.extend(leg(&mut r));
            tail.push(Step::LineTo(Target::Start));
        }
        both_spellings_agree(&head, target, &tail);
    }
}
