//! **The one fillet verb, `fillet_one(from, r, to)`** (PATHS-DESIGN §2,
//! "Fillet"): every pair of an incoming side and an arrival drawn, what
//! its step draws, and what the points it writes mean.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{on_circle, pinned_constructed, rounded_square, try_replay_at};
use core::f64::consts::{FRAC_PI_2, FRAC_PI_6, PI};
use geom_core::{Interval, Point2, Real, Tol};
use profile::{
    Ahead, ArcData, ArcSide, ArcSweep, Arriving, Bearing, Center, ClosedLoop, CornerReason,
    CornerWindow, FilletFrom, FilletTo, Line, Open, PathError, PathErrorKind, PieceRole, Pose,
    Profile, ReplayErrorKind, Segment, SketchPlane, Start, Step, Target, replay,
    replay_open_recording, replay_recording,
};

fn tol() -> Tol {
    Tol::witness()
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

fn pose(x: f64, y: f64, dir: Bearing<f64>) -> Pose<f64> {
    Pose {
        point: p(x, y),
        dir,
    }
}

const NORTH: Bearing<f64> = Bearing::Toward { dx: 0.0, dy: 1.0 };
const WEST: Bearing<f64> = Bearing::Toward { dx: -1.0, dy: 0.0 };

fn at(point: Point2<f64>) -> Target<f64> {
    Target::Point(point)
}

/// Bit for bit.
#[track_caller]
fn same(a: Point2<f64>, b: Point2<f64>, what: &str) {
    assert!(a.equals_exactly(b), "{what}: {a:?} is not {b:?}");
}

fn validates(lp: profile::ConstructedLoop<f64>, what: &str) {
    Profile::new(SketchPlane::xy(), vec![lp.into_loop()])
        .validate(tol())
        .unwrap_or_else(|e| panic!("{what}: {e}"));
}

/// The rounded square is nine pieces, two for each fillet inside the loop
/// and three for the seam's, whose run out ends at the entry; nothing
/// moves the entry or the first side.
#[test]
fn the_rounded_square_is_nine_pieces_and_closes_on_the_entry() {
    use PieceRole::{Arc, RunIn, RunOut};
    let square = rounded_square();
    let drawn: Vec<_> = square
        .structure
        .pieces
        .iter()
        .map(|p| (p.step, p.role))
        .collect();
    let want = [
        (2, RunIn),
        (2, Arc),
        (4, RunIn),
        (4, Arc),
        (6, RunIn),
        (6, Arc),
        (8, RunIn),
        (8, Arc),
        (8, RunOut),
    ];
    assert_eq!(drawn, want);
    let lp = pinned_constructed(square);
    same(lp.vertices()[0], p(0.0, -2.0), "the entry");
    // Every joint is tangent by construction, the seam and the joints
    // `.tangent()` declared among them.
    assert_eq!(lp.constructed_joints(), (0..9).collect::<Vec<_>>());
    validates(lp, "the square");
}

/// The lead of the pairs' chain: from the entry, round to the origin. It
/// leaves the entry west, or by the diagonal where the arrival at the
/// entry has to turn.
const ENTRY: (f64, f64) = (-5.0, 4.0);

fn lead(west: bool) -> Vec<Step<f64>> {
    let mut steps = vec![
        Step::At(p(ENTRY.0, ENTRY.1)),
        Step::LineTo(at(if west { p(-6.0, 4.0) } else { p(-6.0, 3.0) })),
        Step::LineTo(at(p(-6.0, -2.0))),
        Step::LineTo(at(p(0.0, -2.0))),
        Step::LineTo(at(p(0.0, 0.0))),
    ];
    if west {
        steps.insert(1, Step::Toward { dx: -1.0, dy: 0.0 });
    }
    steps
}

/// The incoming arc: about (0, 3) from the origin, which it leaves east,
/// to 60° short of due east, written in every mode.
fn incoming_arcs() -> [ArcData<f64>; 7] {
    let (centre, sweep) = (p(0.0, 3.0), FRAC_PI_6);
    let end = on_circle(centre, 3.0, -FRAC_PI_2 + sweep);
    let [bulge, via, center] = crate::common::self_aiming_arcs(centre, p(0.0, 0.0), sweep, at(end));
    let side = ArcSide::Left;
    [
        bulge,
        via,
        center,
        ArcData::Sweep {
            r: 3.0,
            side,
            angle: sweep,
        },
        ArcData::ArcLen {
            r: 3.0,
            side,
            len: 3.0 * sweep,
        },
        ArcData::End { target: at(end) },
        ArcData::Radius { r: 3.0, side },
    ]
}

/// Every arrival, with whether its entry leaves west. The lines run west
/// along y = 4 and the arcs about (−5, −6) at radius 10, both through the
/// entry, which they reach heading west.
fn arrivals() -> Vec<(&'static str, bool, FilletTo<f64>)> {
    let (c, winding) = (p(-5.0, -6.0), ArcSweep::Ccw);
    let end = on_circle(c, 10.0, 1.4);
    let ending = Pose {
        point: end,
        dir: Bearing::Angle(1.4 + FRAC_PI_2),
    };
    let q = on_circle(c, 10.0, 1.1);
    let center = |target| FilletTo::Center { c, winding, target };
    let via = |end| FilletTo::Via { q, end };
    vec![
        ("along", false, FilletTo::Along(pose(0.0, 4.0, WEST))),
        ("along(Start)", true, FilletTo::AlongStart),
        ("ends_at", false, FilletTo::EndsAt(pose(-1.0, 4.0, WEST))),
        ("center", false, center(at(end))),
        ("center(Start)", false, center(Target::Start)),
        ("center(token)", true, center(Target::StartArriving)),
        (
            "radius",
            false,
            FilletTo::Radius {
                r: 10.0,
                side: ArcSide::Left,
                end: ending,
            },
        ),
        ("via", false, via(Arriving::Point(ending))),
        ("via(Start)", false, via(Arriving::Start(WEST))),
        ("via(token)", true, via(Arriving::StartArriving)),
    ]
}

const RADIUS: f64 = 0.3;

/// `lead`, the bearing if any, the fillet, and home where it does not
/// close.
fn pair(
    west: bool,
    bearing: Option<Step<f64>>,
    from: FilletFrom<f64>,
    to: FilletTo<f64>,
) -> (Vec<Step<f64>>, usize) {
    let mut steps = lead(west);
    steps.extend(bearing);
    let fillet = steps.len();
    steps.push(Step::FilletOne {
        from,
        radius: RADIUS,
        to,
    });
    if !matches!(
        steps[fillet].form(),
        profile::StepForm::FilletOne(
            _,
            profile::ToForm::AlongStart
                | profile::ToForm::Center(
                    _,
                    profile::TargetKind::Start | profile::TargetKind::StartArriving
                )
                | profile::ToForm::Via(
                    profile::TargetKind::Start | profile::TargetKind::StartArriving
                )
        )
    ) {
        steps.push(Step::LineTo(at(p(-4.5, 6.0))));
        steps.push(Step::LineTo(Target::Start));
    }
    (steps, fillet)
}

/// **Every incoming side against every arrival draws**, at each tip the
/// side is admitted at: the step draws its run in, its arc, and its run
/// out where the arrival has an end; it moves no vertex drawn before it;
/// each way of writing the one incoming arc draws one loop; the loop
/// validates, and replays over an interval guided by its own record.
#[test]
fn every_pair_of_sides_draws() {
    let toward = |dx, dy| Some(Step::Toward { dx, dy });
    let mut drawn = 0;
    for (name, west, to) in arrivals() {
        let ahead = (toward(1.0, 1.0), FilletFrom::Ahead);
        let arcs = incoming_arcs();
        // The self-aiming modes from the leg end, then every mode from the
        // bearing they leave along.
        let bare = arcs[..3].iter().map(|&arc| (None, FilletFrom::Arc(arc)));
        let headed = arcs.iter().map(|&a| (toward(1.0, 0.0), FilletFrom::Arc(a)));
        let mut one: Option<Vec<Point2<f64>>> = None;
        for (k, (bearing, from)) in core::iter::once(ahead)
            .chain(bare.chain(headed))
            .enumerate()
        {
            let what = format!("{from:?} from {bearing:?} to {name}");
            let (steps, fillet) = pair(west, bearing, from, to);
            let (lp, record) =
                replay_recording(&steps, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
            let roles: Vec<PieceRole> = (record.pieces.iter())
                .filter(|piece| piece.step == fillet)
                .map(|piece| piece.role)
                .collect();
            let all = [PieceRole::RunIn, PieceRole::Arc, PieceRole::RunOut];
            let want = if name == "along" { &all[..2] } else { &all[..] };
            assert_eq!(roles, want, "{what}");
            let v = lp.vertices();
            same(v[0], p(ENTRY.0, ENTRY.1), &format!("{what}: the entry"));
            let first = if west { p(-6.0, 4.0) } else { p(-6.0, 3.0) };
            same(v[1], first, &format!("{what}: the first side"));
            same(v[4], p(0.0, 0.0), &format!("{what}: the tip"));
            let Segment::Arc(arc) = lp.segments()[5].segment() else {
                panic!("{what}: the fillet is no arc");
            };
            assert!((arc.radius - RADIUS).abs() < 1e-12, "{what}: {arc:?}");
            if k > 0 {
                let one = one.get_or_insert_with(|| v.to_vec());
                assert_eq!(one.len(), v.len(), "{what}");
                for (a, b) in one.iter().zip(v) {
                    assert!(a.distance(*b) < 1e-9, "{what}: {a:?} beside {b:?}");
                }
            }
            let lifted: Vec<Step<Interval>> = (steps.iter())
                .map(|s| s.fixture_at(Interval::from_f64))
                .collect();
            // At the least ε a box about these coordinates is as wide as the
            // band, so there the stored form may be left undecided.
            let least = test_utils::eps_row(tol().eps()) == "least";
            match profile::replay_guided(&lifted, &record, tol()).map_err(|e| e.kind) {
                Ok(_) => {}
                Err(ReplayErrorKind::Path(e))
                    if least && e.refusal().kind() == PathErrorKind::Escalated => {}
                Err(e) => panic!("{what}, over an interval: {e:?}"),
            }
            validates(lp, &what);
            drawn += 1;
        }
    }
    assert_eq!(drawn, 10 * 11);
}

/// **`along`'s point only fixes its line**: anywhere on it, behind the
/// corner or short of the trim, the fillet is the same, and the tip is
/// its tangent point. `ends_at` the same points refuses, since they are
/// vertices.
#[test]
fn a_point_along_a_line_may_lie_anywhere_on_it() {
    let chain = |to| {
        [
            Step::At(p(0.0, 0.0)),
            Step::Angle(0.0),
            Step::FilletOne {
                from: FilletFrom::Ahead,
                radius: 1.0,
                to,
            },
        ]
    };
    for y in [-3.0, 0.25, 0.5, 1.0, 9.0] {
        let end = pose(4.0, y, NORTH);
        let (path, _) = replay_open_recording(&chain(FilletTo::Along(end)), tol())
            .unwrap_or_else(|e| panic!("along y = {y}: {e}"));
        assert!(path.end().distance(p(4.0, 1.0)) < 1e-12, "{:?}", path.end());
        assert_eq!(path.legs().count(), 2);
        let ends = replay_open_recording(&chain(FilletTo::EndsAt(end)), tol());
        assert_eq!(ends.is_ok(), y >= 1.0, "ends_at y = {y}: {ends:?}");
    }
}

/// **Where a line leaves two corners ahead on an arc, `along`'s point
/// picks the one behind it**, and where neither is, both stand and the
/// nearest fits.
#[test]
fn a_point_along_a_line_picks_between_two_corners() {
    // The circle about the origin from (0, −2), counter-clockwise, and the
    // line x = 1 heading north: corners at (1, −√3) and (1, √3).
    let corner_y = 3.0_f64.sqrt();
    let steps = |y| {
        [
            Step::At(p(0.0, -2.0)),
            Step::FilletOne {
                from: FilletFrom::Arc(ArcData::Bulge {
                    target: at(on_circle(p(0.0, 0.0), 2.0, -1.4)),
                    b: ((FRAC_PI_2 - 1.4) / 4.0).tan(),
                }),
                radius: 0.1,
                to: FilletTo::Along(pose(1.0, y, NORTH)),
            },
        ]
    };
    let ends = |y| {
        replay_open_recording(&steps(y), tol())
            .unwrap_or_else(|e| panic!("y = {y}: {e}"))
            .0
            .end()
    };
    // Behind the point: the near corner alone.
    let near = ends(0.0);
    assert!((near.y + corner_y).abs() < 0.5, "{near:?}");
    // Neither is behind it, and the fillet is one of the two.
    let either = ends(-5.0);
    assert!((either.y.abs() - corner_y).abs() < 0.5, "{either:?}");
    // A trim past the point is no refusal.
    let short = ends(-corner_y + 0.01);
    assert_eq!((short.x, short.y), (near.x, near.y));
    assert!(near.y > -corner_y + 0.01, "the trim passes the point");
}

/// **A trim past a written point of the path refuses**, at each of the
/// three: the incoming arc's own end, the arrival's end, and the entry.
#[test]
fn a_trim_past_a_written_point_refuses() {
    let refused = |steps: &[Step<f64>]| match replay(steps, tol()).map_err(|e| e.kind) {
        Err(ReplayErrorKind::Path(PathError::NoCornerOfPair { corners, .. })) => corners
            .iter()
            .map(|c| match &c.reason {
                CornerReason::AnchorOutsideTrimmedExtent { overrun, .. } => format!("{overrun:?}"),
                other => format!("{other:?}"),
            })
            .collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    let with = |west, from, bearing, radius, to| {
        let (mut steps, fillet) = pair(west, bearing, from, to);
        let Step::FilletOne { radius: r, .. } = &mut steps[fillet] else {
            unreachable!()
        };
        *r = radius;
        steps
    };
    let ahead = Some(Step::Toward { dx: 1.0, dy: 1.0 });
    // The corner is (4, 4): the arrival ends 0.1 past it, and the entry is
    // 9 past it.
    let ends = FilletTo::EndsAt(pose(3.9, 4.0, WEST));
    let steps = with(false, FilletFrom::Ahead, ahead, 0.3, ends);
    assert_eq!(refused(&steps), ["One(Outgoing)"]);
    let steps = with(true, FilletFrom::Ahead, ahead, 5.0, FilletTo::AlongStart);
    assert!(refused(&steps)[0].contains("Outgoing") || refused(&steps)[0].contains("Both"));
    // The arc's own end stands just short of the corner with y = 4.
    let [bulge, ..] = crate::common::self_aiming_arcs(
        p(0.0, 3.0),
        p(0.0, 0.0),
        FRAC_PI_2 + 0.3,
        at(on_circle(p(0.0, 3.0), 3.0, 0.3)),
    );
    let line = FilletTo::Along(pose(0.0, 4.0, WEST));
    let steps = with(false, FilletFrom::Arc(bulge), None, 0.3, line);
    assert_eq!(refused(&steps), ["One(Incoming)"]);
    // A corner behind the arrival's end is no corner of it.
    let ends = FilletTo::EndsAt(pose(5.0, 4.0, WEST));
    let steps = with(false, FilletFrom::Ahead, ahead, 0.3, ends);
    let behind = CornerReason::OutsideAnchors(CornerWindow::BehindArrivalAnchor);
    assert_eq!(refused(&steps), [format!("{behind:?}")]);
}

/// **An exact fit draws no run**: the arc is the whole side, and the step
/// ends or closes where the side does.
#[test]
fn an_exact_fit_draws_no_run() {
    let fillet = |to| Step::FilletOne {
        from: FilletFrom::Ahead,
        radius: 1.0,
        to,
    };
    let roles = |record: &profile::ReplayStructure, step| -> Vec<PieceRole> {
        (record.pieces.iter())
            .filter(|piece| piece.step == step)
            .map(|piece| piece.role)
            .collect()
    };
    // Off the tip itself, to a side that ends at the tangent point.
    let steps = [
        Step::At(p(0.0, 0.0)),
        Step::Angle(0.0),
        fillet(FilletTo::EndsAt(pose(1.0, 1.0, NORTH))),
    ];
    let (path, record) = replay_open_recording(&steps, tol()).unwrap();
    assert_eq!(roles(&record, 2), [PieceRole::Arc]);
    assert!(path.end().distance(p(1.0, 1.0)) < 1e-12);
    // The seam fillet whose arc ends at the entry.
    let steps = [
        Step::At(p(0.0, 0.0)),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::Line(3.0),
        Step::LineTo(at(p(3.0, 3.0))),
        Step::LineTo(at(p(-1.0, 3.0))),
        Step::Toward { dx: 0.0, dy: -1.0 },
        fillet(FilletTo::AlongStart),
    ];
    let (lp, record) = replay_recording(&steps, tol()).unwrap();
    assert_eq!(roles(&record, 6), [PieceRole::RunIn, PieceRole::Arc]);
    same(lp.vertices()[0], p(0.0, 0.0), "the entry");
    assert!(lp.constructed_joints().contains(&0));
    validates(lp, "the exact seam fillet");
}

/// **The seam fillet moves no earlier piece, so the first side may be an
/// arc**: its run out runs along the direction that arc left the entry.
#[test]
fn a_seam_fillet_closes_on_a_first_side_that_is_an_arc() {
    let closed: ClosedLoop<f64> = Open
        .at(p(0.0, 0.0))
        .toward(1.0, 0.0, tol())
        .unwrap()
        .arc_to(
            profile::Sweep {
                r: 2.0,
                side: ArcSide::Left,
                angle: PI,
            },
            tol(),
        )
        .unwrap()
        .tangent()
        .line_to(p(-3.0, 4.0), tol())
        .unwrap()
        .toward(0.0, -1.0, tol())
        .unwrap()
        .fillet_one(Ahead, 0.5, Line::along(Start), tol())
        .unwrap();
    let lp = pinned_constructed(closed);
    assert_eq!(lp.vertices().len(), 5);
    same(lp.vertices()[0], p(0.0, 0.0), "the entry");
    assert!(matches!(lp.segments()[0].segment(), Segment::Arc(_)));
    assert!(lp.constructed_joints().contains(&0));
    validates(lp, "the D");
}

/// **`.tangent()` after `along` carries on along the written line**, and a
/// director there makes a corner.
#[test]
fn a_leg_after_along_leaves_the_tangent_point() {
    let after = |rest: &[Step<f64>]| {
        let mut steps = vec![
            Step::At(p(0.0, 0.0)),
            Step::Angle(0.0),
            Step::FilletOne {
                from: FilletFrom::Ahead,
                radius: 1.0,
                to: FilletTo::Along(pose(4.0, 9.0, NORTH)),
            },
        ];
        steps.extend(rest);
        replay_open_recording(&steps, tol()).map(|(path, _)| path.end())
    };
    let end = after(&[Step::Tangent, Step::LineTo(at(p(4.0, 3.0)))]).unwrap();
    same(end, p(4.0, 3.0), "the written end");
    after(&[Step::LineTo(at(p(3.0, 3.0)))]).unwrap();
    let off = after(&[Step::Tangent, Step::LineTo(at(p(4.1, 3.0)))]).unwrap_err();
    assert!(
        matches!(&off.kind, ReplayErrorKind::Path(e)
            if e.kind() == PathErrorKind::ContinuationTargetOffRay),
        "{off}"
    );
    let undeclared = after(&[Step::LineTo(at(p(4.0, 3.0)))]).unwrap_err();
    assert!(
        matches!(&undeclared.kind, ReplayErrorKind::Path(e)
            if e.kind() == PathErrorKind::JunctionTurnWithinTolerance),
        "{undeclared}"
    );
}

/// **An incoming arc that fixes its own departure is held to a bound
/// bearing as `arc_to` holds it**: off it refuses, in reverse refuses as a
/// cusp, and one within tolerance over the arc as it is written is read
/// again over the run that is drawn, which can be longer.
#[test]
fn an_incoming_arc_is_held_to_the_bearing_bound() {
    let kind = |bearing: f64, turn: f64| {
        let centre = p(0.0, 3.0);
        let [_, _, center] = crate::common::self_aiming_arcs(
            centre,
            p(0.0, 0.0),
            turn,
            at(on_circle(centre, 3.0, turn - FRAC_PI_2)),
        );
        let leg = [Step::At(p(0.0, 0.0)), Step::Angle(bearing)];
        let line = FilletTo::Along(pose(0.0, 4.0, WEST));
        let fillet = Step::FilletOne {
            from: FilletFrom::Arc(center),
            radius: 0.3,
            to: line,
        };
        let sharp = replay_open_recording(&[&leg[..], &[Step::ArcTo(center)]].concat(), tol());
        let filleted = replay_open_recording(&[&leg[..], &[fillet]].concat(), tol());
        [sharp.err(), filleted.err()].map(|e| {
            e.map(|e| match e.kind {
                ReplayErrorKind::Path(e) => e.kind(),
                other => panic!("{other:?}"),
            })
        })
    };
    use PathErrorKind::{DepartureOffDirection, JunctionCusp};
    assert_eq!(kind(0.0, FRAC_PI_6), [None, None]);
    assert_eq!(kind(0.5, FRAC_PI_6), [Some(DepartureOffDirection); 2]);
    assert_eq!(kind(PI, FRAC_PI_6), [Some(JunctionCusp); 2]);
    // Half of ε over a written arc 0.03 long, and 50 ε over the run in,
    // whose arm is its radius.
    let tilt = 0.5 * tol().eps() / 0.03;
    assert_eq!(kind(tilt, 0.01), [None, Some(DepartureOffDirection)]);
}

/// **An arrival that reads the direction the chain left its entry along
/// needs a side drawn first** (PATHS-DESIGN §1b): the seam fillet and the
/// two declared tangent seams. One that writes its own direction, or fixes
/// it, closes on the first step.
#[test]
fn an_arrival_that_reads_the_entry_needs_a_side_drawn() {
    let bulge = ArcData::Center {
        c: p(-0.5, 0.0),
        winding: ArcSweep::Ccw,
        target: at(p(0.5, 0.0)),
    };
    let tip = p(0.0, -(0.75_f64.sqrt()));
    let close = |to| {
        let steps = [
            Step::At(tip),
            Step::FilletOne {
                from: FilletFrom::Arc(bulge),
                radius: 0.25,
                to,
            },
        ];
        replay(&steps, tol()).map_err(|e| match e.kind {
            ReplayErrorKind::Path(e) => e.kind(),
            other => panic!("{other:?}"),
        })
    };
    let center = |target| FilletTo::Center {
        c: p(0.5, 0.0),
        winding: ArcSweep::Ccw,
        target,
    };
    for reads in [
        FilletTo::AlongStart,
        center(Target::StartArriving),
        FilletTo::Via {
            q: p(-0.5, 0.0),
            end: Arriving::StartArriving,
        },
    ] {
        assert_eq!(
            close(reads).unwrap_err(),
            PathErrorKind::ClosesWithNothingDrawn,
            "{reads:?}"
        );
    }
    // The lens, in two steps.
    let lens = close(center(Target::Start)).unwrap();
    assert_eq!(lens.vertices().len(), 3);
    validates(lens, "the lens");
}

/// **It never leaves an older verb's fillet half drawn**: at a point an
/// open fillet anchors, and along a side a binder resolved, it refuses.
#[test]
fn it_leaves_no_older_fillets_arrival() {
    let to = Line::along(pose(-4.0, 6.0, WEST));
    let open = Open
        .at(p(0.0, 0.0))
        .toward(1.0, 0.0, tol())
        .unwrap()
        .fillet(0.5, tol())
        .unwrap()
        .at(p(4.0, 2.0), tol())
        .unwrap();
    let arc = Center {
        c: p(4.0, 0.0),
        winding: ArcSweep::Ccw,
        p: p(2.0, 0.0),
    };
    let refused = open.clone().fillet_one(arc, 0.5, to, tol()).unwrap_err();
    assert_eq!(refused.kind(), PathErrorKind::ArcLegOnOpenFillet);
    let bound = open.toward(0.0, 1.0, tol()).unwrap();
    let refused = bound.fillet_one(Ahead, 0.5, to, tol()).unwrap_err();
    assert_eq!(refused.kind(), PathErrorKind::ArcLegOnBoundArrival);
}

/// The radii a step writes are each credited with the arc it drew.
#[test]
fn each_radius_is_credited_with_its_arc() {
    use profile::RadiusRole::{Carrier, Carrier2, Fillet};
    let [.., radius] = incoming_arcs();
    let to = arrivals()[6].2;
    let bearing = Some(Step::Angle(0.0));
    let (steps, fillet) = pair(false, bearing, FilletFrom::Arc(radius), to);
    let (_, record) = replay_recording(&steps, tol()).unwrap();
    let credited: Vec<_> = record
        .radii
        .iter()
        .map(|r| (r.step, r.role, r.segment))
        .collect();
    assert_eq!(
        credited,
        [
            (fillet, Carrier, 4),
            (fillet, Fillet, 5),
            (fillet, Carrier2, 6)
        ]
    );
}

/// A closed chain replays at an interval on its own, unguided.
#[test]
fn the_rounded_square_replays_over_an_interval() {
    let program = rounded_square().program;
    let lp = try_replay_at::<Interval>(&program).unwrap();
    assert_eq!(lp.vertices().len(), 9);
}
