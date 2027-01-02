//! **The one fillet verb, `fillet_one(from, r, to)`** (PATHS-DESIGN §2,
//! "Fillet"): every pair of an incoming side and an arrival drawn, what
//! its step draws, and what the points it writes mean.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{on_circle, pinned_constructed, rounded_square, try_replay_at};
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6, PI};
use geom_core::{Interval, Point2, Real, Tol};
use profile::Rounding;
use profile::{
    Ahead, ArcArrival, ArcData, ArcSide, ArcSweep, Center, ClosedLoop, CornerReason, CornerWindow,
    Course, DirectedTarget, Direction, FilletFrom, FilletLeg, FilletTo, HalfTurnRadius, Line,
    LineArrival, OverrunLegs, PathError, PathErrorKind, PieceRole, Profile, Radius,
    ReplayErrorKind, Segment, SketchPlane, Start, Step, Target, TargetKind, replay,
    replay_open_recording, replay_recording, start,
};

fn tol() -> Tol {
    Tol::witness()
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

type Pose = (Point2<f64>, Direction<f64>);

fn pose(x: f64, y: f64, dir: Direction<f64>) -> Pose {
    (p(x, y), dir)
}

const NORTH: Direction<f64> = Direction::Toward { dx: 0.0, dy: 1.0 };
const WEST: Direction<f64> = Direction::Toward { dx: -1.0, dy: 0.0 };

/// The seam fillet's arrival.
const SEAM: FilletTo<f64> = FilletTo::Line(LineArrival::EndsAt(DirectedTarget::StartArriving));

fn along((p, dir): Pose) -> FilletTo<f64> {
    FilletTo::Line(LineArrival::Along { p, dir })
}

fn ending((p, dir): Pose) -> DirectedTarget<f64> {
    DirectedTarget::Point { p, dir }
}

fn ends_at(end: Pose) -> FilletTo<f64> {
    FilletTo::Line(LineArrival::EndsAt(ending(end)))
}

/// The fillet of `radius` between the two sides, at the corner where the
/// path turns left: every one here does, but where its test says another.
fn fillet(from: FilletFrom<f64>, radius: f64, to: FilletTo<f64>) -> Step<f64> {
    fillet_to(ArcSide::Left, from, radius, to)
}

fn fillet_to(side: ArcSide, from: FilletFrom<f64>, radius: f64, to: FilletTo<f64>) -> Step<f64> {
    Step::FilletOne(Rounding::between(from, radius, side, to))
}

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
        Step::Start(p(ENTRY.0, ENTRY.1)),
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
    let end_pose = (end, Direction::Angle(1.4 + FRAC_PI_2));
    let q = on_circle(c, 10.0, 1.1);
    let center = |target| FilletTo::Arc(ArcArrival::Center { c, winding, target });
    let via = |end| FilletTo::Arc(ArcArrival::Via { q, end });
    vec![
        ("along", false, along(pose(0.0, 4.0, WEST))),
        ("ends_at", false, ends_at(pose(-1.0, 4.0, WEST))),
        (
            "ends_at(Start)",
            false,
            FilletTo::Line(LineArrival::EndsAt(DirectedTarget::Start { dir: WEST })),
        ),
        ("ends_at(token)", true, SEAM),
        ("center", false, center(at(end))),
        ("center(Start)", false, center(Target::Start)),
        ("center(token)", true, center(Target::StartArriving)),
        (
            "radius",
            false,
            FilletTo::Arc(ArcArrival::Radius {
                r: 10.0,
                side: ArcSide::Left,
                p: end_pose.0,
                dir: end_pose.1,
            }),
        ),
        ("via", false, via(ending(end_pose))),
        (
            "via(Start)",
            false,
            via(DirectedTarget::Start { dir: WEST }),
        ),
        ("via(token)", true, via(DirectedTarget::StartArriving)),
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
    steps.push(self::fillet(from, RADIUS, to));
    if !matches!(
        steps[fillet].form(),
        profile::StepForm::FilletOne(
            _,
            profile::ToForm::EndsAt(TargetKind::Start | TargetKind::StartArriving)
                | profile::ToForm::Center(_, TargetKind::Start | TargetKind::StartArriving)
                | profile::ToForm::Via(TargetKind::Start | TargetKind::StartArriving)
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
                    assert!(a.distance(*b) < tol().eps(), "{what}: {a:?} beside {b:?}");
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
    assert_eq!(drawn, 11 * 11);
}

/// **`along`'s point only fixes its line**: anywhere on it, behind the
/// corner or short of the trim, the fillet is the same, and the tip is
/// its tangent point. `ends_at` the same points refuses, since they are
/// vertices.
#[test]
fn a_point_along_a_line_may_lie_anywhere_on_it() {
    let chain = |to| {
        [
            Step::Start(p(0.0, 0.0)),
            Step::Angle(0.0),
            fillet(FilletFrom::Ahead, 1.0, to),
        ]
    };
    for y in [-3.0, 0.25, 0.5, 1.0, 9.0] {
        let end = pose(4.0, y, NORTH);
        let (path, _) = replay_open_recording(&chain(along(end)), tol())
            .unwrap_or_else(|e| panic!("along y = {y}: {e}"));
        assert!(path.end().distance(p(4.0, 1.0)) < 1e-12, "{:?}", path.end());
        assert_eq!(path.legs().count(), 2);
        let ends = replay_open_recording(&chain(ends_at(end)), tol());
        assert_eq!(ends.is_ok(), y >= 1.0, "ends_at y = {y}: {ends:?}");
    }
}

/// The fillet arc that step `step` drew: its two ends, and the way it
/// turns.
fn fillet_arc(steps: &[Step<f64>], step: usize) -> Result<[Point2<f64>; 2], PathError<f64>> {
    match replay_open_recording(steps, tol()) {
        Ok((path, record)) => {
            let arc = record
                .pieces
                .iter()
                .position(|piece| piece.step == step && piece.role == PieceRole::Arc)
                .expect("a fillet draws its arc");
            // An exact fit draws no run in.
            let from = match arc.checked_sub(1) {
                Some(before) => path.legs().nth(before).unwrap().to,
                None => path.start(),
            };
            Ok([from, path.legs().nth(arc).unwrap().to])
        }
        Err(e) => match e.kind {
            ReplayErrorKind::Path(e) => Err(e),
            other => panic!("{other:?}"),
        },
    }
}

/// A side of a corner: the line x = 0, or the circle about (`c`, 0) through
/// (0, ±`h`), run the way that `up` or `winding` says.
#[derive(Clone, Copy, Debug)]
enum Carrier {
    Line { up: bool },
    Circle { c: f64, winding: ArcSweep },
}

/// The way round of a turn that is counter-clockwise where `ccw`.
fn sign(winding: ArcSweep) -> f64 {
    match winding {
        ArcSweep::Ccw => 1.0,
        ArcSweep::Cw => -1.0,
    }
}

impl Carrier {
    /// The circle's radius, the polar angle halfway between the two
    /// crossings on the shorter way round, and half the turn between them.
    fn lens(c: f64, h: f64) -> (f64, f64, f64) {
        (c.hypot(h), if c > 0.0 { PI } else { 0.0 }, h.atan2(c.abs()))
    }

    /// The point and the heading `past` the second crossing, or as far
    /// short of the first where it is negative.
    fn beyond(self, h: f64, past: f64) -> (Point2<f64>, f64) {
        match self {
            Self::Line { up } => {
                let s = if up { 1.0 } else { -1.0 };
                let y = s * past.signum() * (h + past.abs());
                (p(0.0, y), s * FRAC_PI_2)
            }
            Self::Circle { c, winding } => {
                let (r, mid, half) = Self::lens(c, h);
                let w = sign(winding);
                let at = mid + w * past.signum() * (half + past.abs());
                (on_circle(p(c, 0.0), r, at), at + w * FRAC_PI_2)
            }
        }
    }

    /// The heading at the crossing (0, `y`).
    fn heading(self, y: f64) -> f64 {
        match self {
            Self::Line { up } => {
                if up {
                    FRAC_PI_2
                } else {
                    -FRAC_PI_2
                }
            }
            Self::Circle { c, winding } => y.atan2(-c) + sign(winding) * FRAC_PI_2,
        }
    }
}

/// **`side` names the corner**: whatever the pair of sides, their senses
/// and the way the drawing is turned, the fillet stands where the path turns
/// to that side. A radius that corner cannot take refuses, names that
/// corner, and says where the other is and that it turns the other way.
#[test]
fn the_side_names_the_corner_for_every_pair() {
    let mut r = test_utils::fuzz::start("one-fillet-side");
    let (mut drawn, mut refusals) = ([0; 3], [0; 3]);
    for _ in 0..test_utils::fuzz::scaled(3_000) {
        let h = r.range(0.6, 2.0);
        let circle = |r: &mut test_utils::fuzz::Rng| Carrier::Circle {
            c: [-1.0, 1.0][r.below(2)] * r.range(0.3, 3.0),
            winding: [ArcSweep::Ccw, ArcSweep::Cw][r.below(2)],
        };
        let (kind, incoming, arrival) = match r.below(3) {
            0 => (
                0,
                Carrier::Line {
                    up: r.below(2) == 0,
                },
                circle(&mut r),
            ),
            1 => (
                1,
                circle(&mut r),
                Carrier::Line {
                    up: r.below(2) == 0,
                },
            ),
            _ => (2, circle(&mut r), circle(&mut r)),
        };
        let turn = |y: f64| (arrival.heading(y) - incoming.heading(y)).sin();
        // Neither nearly tangent nor nearly doubling back: at the least
        // tolerance a fillet of almost half a turn is refused
        // (`Gate::FilletHalfTurn`).
        let back = (arrival.heading(h) - incoming.heading(h)).cos();
        if turn(h).abs() < 0.2 || back < -0.5 {
            continue;
        }
        // The whole drawing, turned and carried off.
        let (spin, off) = (r.range(-PI, PI), (r.range(-3.0, 3.0), r.range(-3.0, 3.0)));
        let moved = |q: Point2<f64>| {
            let (s, c) = spin.sin_cos();
            p(c * q.x - s * q.y + off.0, s * q.x + c * q.y + off.1)
        };
        let (tip, heading) = incoming.beyond(h, -0.2);
        let (end, arriving) = arrival.beyond(h, 0.2);
        let from = match incoming {
            Carrier::Line { .. } => FilletFrom::Ahead,
            Carrier::Circle { c, winding } => FilletFrom::Arc(ArcData::Radius {
                r: Carrier::lens(c, h).0,
                side: match winding {
                    ArcSweep::Ccw => ArcSide::Left,
                    ArcSweep::Cw => ArcSide::Right,
                },
            }),
        };
        let to = match arrival {
            Carrier::Line { .. } => ends_at((moved(end), Direction::Angle(arriving + spin))),
            Carrier::Circle { c, winding } => FilletTo::Arc(ArcArrival::Center {
                c: moved(p(c, 0.0)),
                winding,
                target: at(moved(end)),
            }),
        };
        for side in [ArcSide::Left, ArcSide::Right] {
            let left = side == ArcSide::Left;
            let y = if (turn(h) > 0.0) == left { h } else { -h };
            assert_eq!(turn(y) > 0.0, left);
            let (asked, other) = (moved(p(0.0, y)), moved(p(0.0, -y)));
            let steps = |radius| {
                [
                    Step::Start(moved(tip)),
                    Step::Angle(heading + spin),
                    fillet_to(side, from, radius, to),
                ]
            };
            let what = format!(
                "{side:?} of {incoming:?} to {arrival:?}\n{}",
                test_utils::fuzz::replay()
            );
            let ends = fillet_arc(&steps(0.005), 2).unwrap_or_else(|e| panic!("{what}: {e}"));
            for end in ends {
                assert!(
                    end.distance(asked) < 0.1,
                    "{end:?} is off {asked:?}: {what}"
                );
            }
            drawn[kind] += 1;
            // Where the two sides curve apart, any radius fits.
            let refused = match fillet_arc(&steps(40.0), 2) {
                Ok(ends) => {
                    for end in ends {
                        assert!(end.distance(asked) < end.distance(other), "{end:?}: {what}");
                    }
                    continue;
                }
                // One that bends by no more than the tolerance tells from its
                // side is undecided at its own corner.
                Err(PathError::Escalated { .. }) => continue,
                Err(e) => e,
            };
            refusals[kind] += 1;
            let PathError::NoCornerOfPair {
                corners,
                asked: Some(named),
                ..
            } = &refused
            else {
                panic!("{refused:?}: {what}");
            };
            let [corner] = &corners[..] else {
                panic!("{corners:?}: {what}");
            };
            assert!(corner.at.distance(asked) < 1e-9, "{refused}: {what}");
            assert!(named.other.distance(other) < 1e-9, "{refused}: {what}");
            assert_eq!(named.turns, side);
        }
    }
    assert!(
        drawn.iter().chain(&refusals).all(|&n| n > 100),
        "{drawn:?} drawn, {refusals:?} refused"
    );
}

/// The circle of radius 2 about the origin from (0, −2), counter-clockwise,
/// rounded onto `to`. A line x = c heading north meets it twice: at y < 0,
/// where the path turns left, and at y > 0, where it turns right.
fn onto(side: ArcSide, radius: f64, to: FilletTo<f64>) -> [Step<f64>; 2] {
    let end = at(on_circle(p(0.0, 0.0), 2.0, -1.5));
    let arc = ArcData::Center {
        c: p(0.0, 0.0),
        winding: ArcSweep::Ccw,
        target: end,
    };
    [
        Step::Start(p(0.0, -2.0)),
        fillet_to(side, FilletFrom::Arc(arc), radius, to),
    ]
}

/// **`along`'s point has no say between two corners**: anywhere on the
/// line, the fillet is the one at the corner that the side names. An end
/// written between the two leaves the far one out, and asking for that one
/// refuses and does not draw the near one.
#[test]
fn neither_a_point_nor_an_end_picks_the_corner() {
    for (side, y) in [
        (ArcSide::Left, -3.0_f64.sqrt()),
        (ArcSide::Right, 3.0_f64.sqrt()),
    ] {
        for on in [-9.0, -1.7, 0.0, 1.8, 9.0] {
            let steps = onto(side, 0.1, along(pose(1.0, on, NORTH)));
            let [_, foot] = fillet_arc(&steps, 1).unwrap();
            assert!(
                (foot.y - y).abs() < 0.5,
                "{side:?} along y = {on}: {foot:?}"
            );
        }
    }
    let between = ends_at(pose(1.0, 0.0, NORTH));
    let [_, foot] = fillet_arc(&onto(ArcSide::Left, 0.1, between), 1).unwrap();
    assert!((foot.y + 3.0_f64.sqrt()).abs() < 0.5, "{foot:?}");
    let refused = fillet_arc(&onto(ArcSide::Right, 0.1, between), 1).unwrap_err();
    let said = refused.to_string();
    for part in ["turns right", "also cross at", "turns left"] {
        assert!(said.contains(part), "{said}");
    }
}

/// **A sweep that takes the corner asked for past what fits refuses, and
/// never jumps to the other**: the radius growing, and the line sliding off
/// the circle until the two crossings meet.
#[test]
fn a_sweep_past_what_fits_refuses_and_never_jumps() {
    for side in [ArcSide::Left, ArcSide::Right] {
        let sweep = |steps: &dyn Fn(f64) -> [Step<f64>; 2], from: f64, to: f64| {
            let (mut last, mut drew, mut refused) = (None::<Point2<f64>>, 0, 0);
            for k in 1..=2_000 {
                match fillet_arc(&steps(from + (to - from) * f64::from(k) / 2_000.0), 1) {
                    Ok([_, foot]) => {
                        assert_eq!(refused, 0, "{side:?}: step {k} draws again");
                        // The foot slides, and the end of its slide is steep.
                        let moved = last.map_or(0.0, |l| l.distance(foot));
                        assert!(moved < 0.2, "{side:?}: step {k} jumps {moved} to {foot:?}");
                        (last, drew) = (Some(foot), drew + 1);
                    }
                    Err(_) => refused += 1,
                }
            }
            assert!(
                drew > 100 && refused > 100,
                "{side:?}: {drew} drawn, {refused} refused"
            );
        };
        sweep(
            &|radius| onto(side, radius, ends_at(pose(1.0, 4.0, NORTH))),
            0.0,
            12.0,
        );
        sweep(&|x| onto(side, 0.05, along(pose(x, 0.0, NORTH))), 0.3, 2.2);
    }
}

/// **An S-bend of two equal circles rounds the side that is written**,
/// however it is turned. Its two crossings are mirror images, and the
/// fillets there have the same setbacks, so nothing but the side tells them
/// apart.
#[test]
fn an_s_bend_of_two_equal_circles_rounds_the_written_side() {
    // Unit circles about (∓0.8, 0), which cross at (0, ±0.6).
    let half = 0.6_f64.atan2(0.8);
    for k in 0..720 {
        let spin = f64::from(k) * PI / 360.0 + 0.1;
        let (one, two) = (
            on_circle(p(0.0, 0.0), 0.8, spin + PI),
            on_circle(p(0.0, 0.0), 0.8, spin),
        );
        let tip = on_circle(one, 1.0, spin - half - 0.4);
        let steps = |side| {
            let arc = ArcData::Center {
                c: one,
                winding: ArcSweep::Ccw,
                target: at(on_circle(one, 1.0, spin - half - 0.3)),
            };
            let onto = ArcArrival::Center {
                c: two,
                winding: ArcSweep::Cw,
                target: at(on_circle(two, 1.0, spin + PI - half - 0.4)),
            };
            [
                Step::Start(tip),
                fillet_to(side, FilletFrom::Arc(arc), 0.1, FilletTo::Arc(onto)),
            ]
        };
        for (side, y) in [(ArcSide::Left, -0.6), (ArcSide::Right, 0.6)] {
            let corner = on_circle(p(0.0, 0.0), y, spin + FRAC_PI_2);
            for end in fillet_arc(&steps(side), 1).unwrap_or_else(|e| panic!("{spin}: {e}")) {
                assert!(end.distance(corner) < 0.3, "{side:?} at {spin}: {end:?}");
            }
        }
    }
}

/// **The tour's rocker**: two circles joined by two straight flanks, whose
/// four blends all turn right, two at each of the crossings that a line
/// makes with a circle, going in and coming out.
#[test]
fn the_rockers_four_blends_all_turn_right() {
    let toward = |dx, dy| Direction::Toward { dx, dy };
    let (boss, hub) = (p(7.0, 0.0), p(0.0, 0.0));
    let onto = |c: Point2<f64>, r: f64, (dx, dy): (f64, f64)| {
        FilletTo::Arc(ArcArrival::Center {
            c,
            winding: ArcSweep::Ccw,
            target: at(p(c.x + dx * r, c.y + dy * r)),
        })
    };
    let about = |r| {
        FilletFrom::Arc(ArcData::Radius {
            r,
            side: ArcSide::Left,
        })
    };
    let blend = |from, to| fillet_to(ArcSide::Right, from, 0.5, to);
    let steps = [
        Step::Start(p(5.05, -1.6)),
        Step::Toward { dx: 2.1, dy: 0.8 },
        blend(FilletFrom::Ahead, onto(boss, 1.5, (1.0, 0.0))),
        Step::Tangent,
        blend(about(1.5), along(pose(4.05, 1.35, toward(-4.1, 0.3)))),
        Step::Tangent,
        blend(FilletFrom::Ahead, onto(hub, 2.5, (-1.0, 0.0))),
        Step::Tangent,
        blend(about(2.5), along(pose(3.0, -1.75, toward(2.0, -0.5)))),
        Step::Tangent,
        Step::FilletOne(Rounding::between(
            FilletFrom::Ahead,
            1.0,
            ArcSide::Left,
            SEAM,
        )),
    ];
    let (rocker, record) = replay_recording(&steps, tol()).unwrap();
    let arcs: Vec<_> = record
        .pieces
        .iter()
        .enumerate()
        .filter(|(_, piece)| piece.role == PieceRole::Arc)
        .map(|(k, _)| rocker.vertices()[k])
        .collect();
    // Each blend leaves its first side close to its own crossing: under the
    // boss and over it, over the hub and under it.
    for (from, near) in arcs
        .iter()
        .zip([(6.0, -1.2), (6.0, 1.2), (2.1, 1.5), (2.0, -1.5)])
    {
        assert!(
            from.distance(p(near.0, near.1)) < 0.9,
            "{from:?} is not near {near:?}"
        );
    }
    assert_eq!(arcs.len(), 5);
    validates(rocker, "the rocker");
}

/// **The guide's two arcs into a line**, which turn opposite ways: the
/// circle that runs on to y = 3 turns left onto it, and the quarter turn
/// that crosses y = 1.5 turns right.
#[test]
fn the_guides_two_arcs_into_a_line() {
    let line = |x, y| along(pose(x, y, WEST));
    let blended = [
        Step::Start(p(5.0, 0.0)),
        fillet(
            FilletFrom::Arc(ArcData::Center {
                c: p(0.0, 0.0),
                winding: ArcSweep::Ccw,
                target: at(on_circle(p(0.0, 0.0), 5.0, 0.1)),
            }),
            0.5,
            line(0.0, 3.0),
        ),
    ];
    let [_, foot] = fillet_arc(&blended, 1).unwrap();
    assert!(
        (foot.x - 3.742).abs() < 1e-3 && (foot.y - 3.0).abs() < 1e-12,
        "{foot:?}"
    );
    let swept = [
        Step::Start(p(0.0, 0.0)),
        Step::LineTo(at(p(2.0, 0.0))),
        Step::Tangent,
        fillet_to(
            ArcSide::Right,
            FilletFrom::Arc(ArcData::End {
                target: at(p(3.0, 1.0)),
            }),
            0.1,
            line(0.0, 1.5),
        ),
    ];
    let [_, foot] = fillet_arc(&swept, 3).unwrap();
    assert!(
        (foot.x - 1.078).abs() < 1e-3 && (foot.y - 1.5).abs() < 1e-12,
        "{foot:?}"
    );
}

/// **A trim past a written point of the path refuses**, at each of the
/// three: the incoming arc's own end, the arrival's end, and the entry.
#[test]
fn a_trim_past_a_written_point_refuses() {
    let refused = |steps: &[Step<f64>]| match replay(steps, tol()).map_err(|e| e.kind) {
        Err(ReplayErrorKind::Path(PathError::NoCornerOfPair { corners, .. })) => {
            let [corner] = &corners[..] else {
                panic!("{corners:?}");
            };
            corner.reason.clone()
        }
        other => panic!("{other:?}"),
    };
    let overrun = |steps: &[Step<f64>]| match refused(steps) {
        CornerReason::AnchorOutsideTrimmedExtent { overrun, .. } => overrun,
        other => panic!("{other:?}"),
    };
    let with = |west, from, bearing, radius, to| {
        let (mut steps, fillet) = pair(west, bearing, from, to);
        steps[fillet] = self::fillet(from, radius, to);
        steps
    };
    let ahead = Some(Step::Toward { dx: 1.0, dy: 1.0 });
    // The corner is (4, 4): the arrival ends 0.1 past it, and the entry is
    // 9 past it.
    let ends = ends_at(pose(3.9, 4.0, WEST));
    let steps = with(false, FilletFrom::Ahead, ahead, 0.3, ends);
    assert_eq!(overrun(&steps), OverrunLegs::One(FilletLeg::Outgoing));
    // Heading north-west the corner is (−4, 4), 1 short of the entry, and the
    // setback is r·tan(22.5°).
    let north_west = Some(Step::Toward { dx: -1.0, dy: 1.0 });
    let steps = with(true, FilletFrom::Ahead, north_west, 3.0, SEAM);
    assert_eq!(overrun(&steps), OverrunLegs::One(FilletLeg::Outgoing));
    // The arc's own end stands just short of the corner with y = 4.
    let [bulge, ..] = crate::common::self_aiming_arcs(
        p(0.0, 3.0),
        p(0.0, 0.0),
        FRAC_PI_2 + 0.3,
        at(on_circle(p(0.0, 3.0), 3.0, 0.3)),
    );
    let line = ends_at(pose(0.0, 4.0, WEST));
    let steps = with(false, FilletFrom::Arc(bulge), None, 0.3, line);
    assert_eq!(overrun(&steps), OverrunLegs::One(FilletLeg::Incoming));
    // A corner behind the arrival's end is no corner of it.
    let ends = ends_at(pose(5.0, 4.0, WEST));
    let steps = with(false, FilletFrom::Ahead, ahead, 0.3, ends);
    assert!(matches!(
        refused(&steps),
        CornerReason::OutsideAnchors(CornerWindow::BehindArrivalAnchor)
    ));
}

/// **`Arc::via`'s through-point is a written point of the path**: a trim
/// past it refuses, with the numbers of the stretch from the corner to it,
/// and so does a corner that lies past it. Short of the trim it is on the
/// run out.
#[test]
fn a_trim_past_a_through_point_refuses() {
    // West along y = −1 onto the circle of radius 2 about the origin,
    // counter-clockwise to (0, 2): the corner is at angle −30°.
    let centre = p(0.0, 0.0);
    let corner = -FRAC_PI_6;
    let fitted = |past: f64, end: DirectedTarget<f64>| {
        let steps = [
            Step::Start(p(5.0, -1.0)),
            Step::Toward { dx: -1.0, dy: 0.0 },
            fillet_to(
                ArcSide::Right,
                FilletFrom::Ahead,
                0.3,
                FilletTo::Arc(ArcArrival::Via {
                    q: on_circle(centre, 2.0, corner + past),
                    end,
                }),
            ),
        ];
        replay_open_recording(&steps, tol())
    };
    let top = ending(pose(0.0, 2.0, WEST));
    let (path, _) = fitted(1.0, top).unwrap();
    let foot = path.legs().nth(1).unwrap().to;
    let setback = foot.y.atan2(foot.x) - corner;
    assert!(setback > 0.1, "{setback}");
    let window = 20.0 * tol().eps();
    fitted(setback + window, top).unwrap();
    for past in [setback - window, 0.02] {
        let e = fitted(past, top).unwrap_err();
        let ReplayErrorKind::Path(PathError::NoCornerOfPair { corners, .. }) = &e.kind else {
            panic!("{e}");
        };
        let [one] = &corners[..] else {
            panic!("{corners:?}")
        };
        assert!(one.at.distance(on_circle(centre, 2.0, corner)) < 1e-9);
        let CornerReason::ThroughPointOffRun {
            trimmed: Some(fit),
            radius_at_point: Some(_),
            ..
        } = &one.reason
        else {
            panic!("{e}");
        };
        let available = crate::common::told(&fit.available);
        assert!((available - 2.0 * past).abs() < 1e-9, "{available}");
        let said = e.to_string();
        for part in [
            "the arc's through-point (",
            "move the through-point along",
            "or use a radius of",
        ] {
            assert!(said.contains(part), "{said}");
        }
        assert!(!said.contains("anchor the arrival"), "{said}");
    }
    // A corner between the point and the end, a little past the point or
    // most of a turn: the end is past it already, so the point is what the
    // sentence names and moves.
    for past in [-0.2, 2.3] {
        let e = fitted(past, top).unwrap_err();
        assert!(
            matches!(&e.kind, ReplayErrorKind::Path(PathError::NoCornerOfPair { corners, .. })
            if matches!(corners[0].reason, CornerReason::ThroughPointOffRun { trimmed: None, .. })),
            "{e}"
        );
        let said = e.to_string();
        for part in [
            "the arc's through-point (",
            "between the corner and the arc's end",
        ] {
            assert!(said.contains(part), "{said}");
        }
        assert!(!said.contains("anchor the arrival"), "{said}");
    }
}

/// **A through-point is held where the fillet ends exactly at the
/// arrival's end too**: no run is drawn there, so a point short of the end
/// is on no piece, however the end stands within the tolerance of the trim;
/// and one at the trim is held.
#[test]
fn a_through_point_short_of_an_exact_fit_refuses() {
    let centre = p(0.0, 0.0);
    // The drawing and its mirror image, whose circle runs clockwise.
    for s in [1.0, -1.0] {
        let corner = -FRAC_PI_6;
        let on = |angle: f64| on_circle(centre, 2.0, s * angle);
        let side = if s > 0.0 {
            ArcSide::Right
        } else {
            ArcSide::Left
        };
        let fitted = |q: f64, end: f64| {
            let steps = [
                Step::Start(p(5.0, -s)),
                Step::Toward { dx: -1.0, dy: 0.0 },
                fillet_to(
                    side,
                    FilletFrom::Ahead,
                    0.3,
                    FilletTo::Arc(ArcArrival::Via {
                        q: on(q),
                        end: ending((on(end), Direction::Angle(s * (end + FRAC_PI_2)))),
                    }),
                ),
            ];
            fillet_arc(&steps, 2).map(|[_, foot]| s * foot.y.atan2(foot.x))
        };
        let trim = fitted(corner + 1.0, 2.0).unwrap();
        for k in -4..=4 {
            let end = trim + f64::from(k) * 0.1 * tol().eps();
            let drawn = fitted(0.5 * (corner + trim), end).unwrap_err();
            assert!(
                matches!(&drawn, PathError::NoCornerOfPair { corners, .. }
                if matches!(corners[0].reason, CornerReason::ThroughPointOffRun { trimmed: Some(_), .. })),
                "{s}, {k}: {drawn}"
            );
        }
        fitted(trim, 2.0).expect("a point at the trim is on the run");
    }
}

/// What a refusal of one corner offers for its radius.
fn named_radius(e: &PathError<f64>) -> Option<f64> {
    let PathError::NoCornerOfPair { corners, .. } = e else {
        return None;
    };
    match &corners[0].reason {
        CornerReason::AnchorOutsideTrimmedExtent {
            radius_at_anchor: named,
            ..
        }
        | CornerReason::ThroughPointOffRun {
            radius_at_point: named,
            ..
        } => named.as_ref().map(crate::common::told),
        CornerReason::NearHalfTurn { radius, .. } => radius.as_ref().map(|r| match r {
            HalfTurnRadius::LargestThatFits(r) | HalfTurnRadius::AtMost(r) => {
                crate::common::told(r)
            }
        }),
        _ => None,
    }
}

/// **A radius that a refusal names builds**, whatever refused and whichever
/// of the written points bounds it: a radius that the ends alone admit can
/// still pass a `via`'s point, or leave the incoming arc's own off its run.
#[test]
fn a_named_radius_builds() {
    let names = |from, r, side, to, lead: &[Step<f64>]| {
        let round = |r| [lead, &[fillet_to(side, from, r, to)]].concat();
        let refused = fillet_arc(&round(r), lead.len()).err()?;
        let named = named_radius(&refused);
        if let Some(named) = named {
            // Past the corner, the joint at the tip and the stored arc are read
            // by gates of their own.
            let past = |e: &PathError<f64>| {
                !matches!(
                    e.kind(),
                    PathErrorKind::NoCornerOfPair | PathErrorKind::NoCornerForFillet
                )
            };
            if let Err(e) = fillet_arc(&round(named), lead.len())
                && !past(&e)
            {
                panic!(
                    "{named} refuses: {e}\nit was named by {refused}\n{:?}\n{}",
                    round(r),
                    test_utils::fuzz::replay()
                );
            }
        }
        let PathError::NoCornerOfPair { corners, .. } = &refused else {
            return None;
        };
        let bounded = matches!(
            corners[0].reason,
            CornerReason::AnchorOutsideTrimmedExtent { .. }
                | CornerReason::ThroughPointOffRun {
                    trimmed: Some(_),
                    ..
                }
                | CornerReason::NearHalfTurn { .. }
        );
        bounded.then_some(named.is_some())
    };
    // A radius that the end admits and the through-point does not.
    let lead = [
        Step::Start(p(-1.96184774, -2.58776388)),
        Step::Angle(0.38898813),
        Step::Line(2.0),
        Step::LineTo(at(p(-1.83901019, -2.18707329))),
    ];
    let bulge = FilletFrom::Arc(ArcData::Bulge {
        target: at(p(-2.06099522, 2.12101101)),
        b: 1.19070360,
    });
    let via = FilletTo::Arc(ArcArrival::Via {
        q: p(1.22828438, 1.44476537),
        end: ending(pose(
            -2.20752854,
            0.62691759,
            Direction::Toward {
                dx: 0.88231647,
                dy: -0.24484342,
            },
        )),
    });
    for r in [0.0181236536, 0.05, 0.2, 1.0] {
        names(bulge, r, ArcSide::Left, via, &lead);
    }

    let mut r = test_utils::fuzz::start("one-fillet-named-radius");
    // By arrival, how many were bounded, and how many named a radius.
    let mut told = [[0; 2]; 4];
    for _ in 0..test_utils::fuzz::scaled(60_000) {
        let pt = |r: &mut test_utils::fuzz::Rng| p(r.range(-3.0, 3.0), r.range(-3.0, 3.0));
        let dir = |r: &mut test_utils::fuzz::Rng| Direction::Angle(r.range(-PI, PI));
        let tip = pt(&mut r);
        let mut lead = vec![Step::Start(pt(&mut r)), Step::LineTo(at(tip))];
        let (turn, radius) = (r.range(-2.5, 2.5), r.range(0.5, 4.0));
        let (spoke, side) = (
            r.range(-PI, PI),
            [ArcSide::Left, ArcSide::Right][r.below(2)],
        );
        let centre = on_circle(tip, radius, spoke);
        let end = on_circle(centre, radius, spoke + PI + turn);
        let arcs = crate::common::self_aiming_arcs(centre, tip, turn, at(end));
        let from = if r.below(4) == 0 {
            lead.push(Step::Angle(r.range(-PI, PI)));
            FilletFrom::Ahead
        } else {
            FilletFrom::Arc(arcs[r.below(3)])
        };
        let (c, rr, a) = (pt(&mut r), r.range(0.5, 4.0), r.range(-PI, PI));
        let (sweep, short) = (r.range(0.2, 3.0), r.range(0.0, 1.0));
        let (end, q) = (on_circle(c, rr, a), on_circle(c, rr, a - short * sweep));
        let arrives = Direction::Angle(a + FRAC_PI_2);
        let kind = r.below(4);
        let to = match kind {
            0 => ends_at((pt(&mut r), dir(&mut r))),
            1 => FilletTo::Arc(ArcArrival::Center {
                c,
                winding: [ArcSweep::Ccw, ArcSweep::Cw][r.below(2)],
                target: at(end),
            }),
            2 => FilletTo::Arc(ArcArrival::Radius {
                r: rr,
                side: [ArcSide::Left, ArcSide::Right][r.below(2)],
                p: end,
                dir: dir(&mut r),
            }),
            _ => FilletTo::Arc(ArcArrival::Via {
                q,
                end: ending((end, arrives)),
            }),
        };
        if let Some(named) = names(from, r.log_uniform(0.02, 6.0), side, to, &lead) {
            told[kind][0] += 1;
            told[kind][1] += usize::from(named);
        }
    }
    // At the least ε a radius at the edge of its window is often undecided,
    // and then it is not named.
    let least = test_utils::eps_row(tol().eps()) == "least";
    let share = if least { 2 } else { 20 };
    for [bounded, named] in told {
        assert!(
            named > 50 && (bounded - named) * share <= bounded,
            "{told:?}"
        );
    }
}

/// **The courses of a path with a fillet run end to end**, as
/// `a_paths_courses_run_end_to_end` holds them of the legs: each piece turns
/// from the direction it departs along to the one it arrives along, and
/// ends where it is drawn to, and the next departs along that one. The arc
/// off a bound bearing departs along the bearing, and not along its own
/// tangent, which a check holds to it within the tolerance.
#[test]
fn a_fillets_courses_run_end_to_end() {
    let off = |a: f64, b: f64| (a - b).sin().atan2((a - b).cos());
    let angle = |u: geom_core::UnitVec2<f64>| u.get().y.atan2(u.get().x);
    let mut held = 0;
    let ahead = (Some(FRAC_PI_4), FilletFrom::Ahead);
    let arcs = incoming_arcs();
    let bare = arcs[..3].iter().map(|&arc| (None, FilletFrom::Arc(arc)));
    // An arm is no longer than the arcs' radius.
    let tilt = 0.5 * tol().eps() / 3.0;
    let headed = (arcs.iter()).map(|&arc| (Some(tilt), FilletFrom::Arc(arc)));
    for (bearing, from) in core::iter::once(ahead).chain(bare).chain(headed) {
        for (name, _, to) in arrivals() {
            if name.contains("Start") || name.contains("token") {
                continue;
            }
            let (steps, fillet) = pair(false, bearing.map(Step::Angle), from, to);
            let what = format!("{from:?} from {bearing:?} to {name}");
            let (path, record) = replay_open_recording(&steps[..=fillet], tol())
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            let legs: Vec<_> = path.legs().collect();
            for (k, leg) in legs.iter().enumerate() {
                let (departs, arrives) = (angle(leg.departs), angle(leg.arrives));
                let (turn, end) = match leg.course {
                    Course::Ellipse => panic!("{what}: no ellipse is drawn"),
                    Course::Straight { length } => (0.0, on_circle(leg.from, length, departs)),
                    Course::Turn { angle, centre_left } => {
                        let centre = on_circle(leg.from, centre_left, departs + FRAC_PI_2);
                        let end = on_circle(centre, centre_left, departs + angle - FRAC_PI_2);
                        (angle, end)
                    }
                };
                assert!(
                    off(departs + turn, arrives).abs() < 1e-12,
                    "{what}: piece {k}"
                );
                assert!(
                    end.distance(leg.to) < 20.0 * tol().eps() + 1e-12,
                    "{what}: piece {k} ends at {end:?}, drawn to {:?}",
                    leg.to
                );
            }
            let first = (record.pieces.iter())
                .position(|piece| piece.step == fillet)
                .unwrap();
            for pair in legs[first..].windows(2) {
                let (one, next) = (angle(pair[0].arrives), angle(pair[1].departs));
                assert!(off(one, next).abs() < 1e-12, "{what}: {one} then {next}");
            }
            if let Some(bearing) = bearing {
                let departs = angle(legs[first].departs);
                assert!(
                    off(departs, bearing).abs() < 1e-3 * tilt + 1e-15,
                    "{what}: {departs}"
                );
                held += 1;
            }
        }
    }
    assert!(held >= 30, "{held}");
}

/// **Two lines that `along` meets turn over the fillet's own radius**, so
/// sliding the point along its line never changes whether the corner
/// builds; and a refusal there does not send its author to the point.
#[test]
fn a_shallow_corner_onto_a_line_reads_no_point_of_it() {
    // A line crossing the axis at x = 1 mm, at 1e-3 rad.
    let fitted = |turn: f64, back: f64, radius: f64| {
        let steps = [
            Step::Start(p(0.0, 0.0)),
            Step::Angle(0.0),
            fillet(
                FilletFrom::Ahead,
                radius,
                along(pose(
                    1e-3 + back * turn.cos(),
                    back * turn.sin(),
                    Direction::Angle(turn),
                )),
            ),
        ];
        replay_open_recording(&steps, tol()).map(|(path, _)| path.end())
    };
    let one = fitted(1e-3, 0.0, 1.0);
    for back in [-1e-3, -1.0, 5e-4, 1.0, 30.0] {
        match (&one, fitted(1e-3, back, 1.0)) {
            (Ok(one), Ok(slid)) => assert!(one.distance(slid) < tol().eps(), "{back}"),
            (Err(one), Err(slid)) => assert_eq!(one.to_string(), slid.to_string(), "{back}"),
            (one, slid) => panic!("{back}: {one:?} beside {slid:?}"),
        }
    }
    if test_utils::eps_row(tol().eps()) != "1e-6" {
        one.unwrap();
    }
    let flat = 0.1 * tol().eps();
    for back in [0.0, 1.0, 100.0] {
        let said = fitted(flat, back, 1.0).unwrap_err().to_string();
        assert!(said.contains(profile::FILLET_ALONG_TURN_RECOURSE), "{said}");
        assert!(!said.contains("anchor"), "{said}");
    }
}

/// **A fillet's foot can stand far down a line that has no end**, here one
/// and a half radii of the incoming circle from the corner, and is no
/// overrun of it.
#[test]
fn a_foot_far_along_a_line_is_no_overrun() {
    // The unit circle about the origin from (0, 1), counter-clockwise, onto
    // the line y = −0.9 heading west: the first corner is at x = −√0.19.
    let steps = [
        Step::Start(p(0.0, 1.0)),
        fillet_to(
            ArcSide::Right,
            FilletFrom::Arc(ArcData::Center {
                c: p(0.0, 0.0),
                winding: ArcSweep::Ccw,
                target: at(on_circle(p(0.0, 0.0), 1.0, FRAC_PI_2 + 0.1)),
            }),
            1.0,
            along(pose(0.0, -0.9, WEST)),
        ),
    ];
    let (path, _) = replay_open_recording(&steps, tol()).unwrap();
    let foot = path.end();
    assert!(-0.19_f64.sqrt() - foot.x > 1.5, "{foot:?}");
}

/// **A radius that is not positive refuses**, whatever the sides.
#[test]
fn a_radius_that_is_not_positive_refuses() {
    let arc = incoming_arcs()[2];
    for (_, west, to) in arrivals() {
        for (bearing, from) in [
            (Some(Step::Toward { dx: 1.0, dy: 1.0 }), FilletFrom::Ahead),
            (None, FilletFrom::Arc(arc)),
        ] {
            for radius in [0.0, -RADIUS] {
                let (mut steps, fillet) = pair(west, bearing, from, to);
                steps[fillet] = self::fillet(from, radius, to);
                assert_eq!(
                    refusal(&steps[..=fillet]),
                    PathErrorKind::NonpositiveFilletRadius,
                    "{radius}: {from:?} to {to:?}"
                );
            }
        }
    }
}

/// The kind `steps` refuses with, drawn as a path.
fn refusal(steps: &[Step<f64>]) -> PathErrorKind {
    match replay_open_recording(steps, tol())
        .map(|_| ())
        .unwrap_err()
        .kind
    {
        ReplayErrorKind::Path(e) => e.refusal().kind(),
        other => panic!("{other:?}"),
    }
}

/// **The token checks a direction the arrival's own data fix, and supplies
/// one they leave open**: at an entry left by the diagonal, `Arc::center`
/// arrives off it and refuses, and `Line::ends_at` runs along it.
#[test]
fn the_token_checks_a_centre_and_supplies_a_line() {
    let from = FilletFrom::Arc(incoming_arcs()[2]);
    let token = FilletTo::Arc(ArcArrival::Center {
        c: p(-5.0, -6.0),
        winding: ArcSweep::Ccw,
        target: Target::StartArriving,
    });
    let (steps, _) = pair(false, None, from, token);
    let refused = replay(&steps, tol()).unwrap_err();
    assert!(
        matches!(&refused.kind, ReplayErrorKind::Path(e)
            if e.refusal().kind() == PathErrorKind::SeamArrivalOffDirection),
        "{refused}"
    );
    // From the right of the entry's diagonal, x − y = −9.
    let steps = [
        Step::Start(p(0.0, 0.0)),
        Step::LineTo(at(p(-1.0, -1.0))),
        Step::LineTo(at(p(3.0, -1.0))),
        Step::LineTo(at(p(3.0, 2.0))),
        Step::Toward { dx: -1.0, dy: 0.0 },
        fillet(FilletFrom::Ahead, RADIUS, SEAM),
    ];
    let lp = replay(&steps, tol()).unwrap();
    assert!(lp.constructed_joints().contains(&0));
    validates(lp, "the diagonal seam");
}

/// **`Line::ends_at` the entry along a written direction closes at a
/// corner**, and one that turns by nothing there refuses.
#[test]
fn a_line_that_ends_at_the_entry_makes_a_corner_there() {
    let close = |west, dir| {
        let to = FilletTo::Line(LineArrival::EndsAt(DirectedTarget::Start { dir }));
        let (steps, _) = pair(west, None, FilletFrom::Arc(incoming_arcs()[2]), to);
        replay(&steps, tol())
    };
    let lp = close(false, WEST).unwrap();
    assert!(!lp.constructed_joints().contains(&0));
    validates(lp, "the corner at the entry");
    let smooth = close(true, WEST).unwrap_err();
    assert!(
        matches!(&smooth.kind, ReplayErrorKind::Path(e)
            if e.refusal().kind() == PathErrorKind::SeamTurnWithinTolerance),
        "{smooth}"
    );
}

/// **`Arc::radius`'s run out stores the radius that was written**, and not
/// one read back off its end.
#[test]
fn a_written_arrival_radius_is_stored_as_written() {
    let c = p(-5.0, -6.0);
    let mut rounded = 0;
    for k in 0..40 {
        let angle = 1.3 + 0.01 * f64::from(k);
        let r = 10.0;
        let end = (on_circle(c, r, angle), Direction::Angle(angle + FRAC_PI_2));
        let to = FilletTo::Arc(ArcArrival::Radius {
            r,
            side: ArcSide::Left,
            p: end.0,
            dir: end.1,
        });
        let (steps, fillet) = pair(false, None, FilletFrom::Arc(incoming_arcs()[2]), to);
        let (path, _) = replay_open_recording(&steps[..=fillet], tol()).unwrap();
        let Segment::Arc(run) = path.legs().last().unwrap().segment.segment() else {
            panic!("the run out is no arc");
        };
        assert_eq!(run.radius.to_bits(), r.to_bits(), "{angle}");
        rounded += usize::from((end.0 - run.centre).norm().to_bits() != r.to_bits());
    }
    assert!(rounded > 0, "no end reads its radius back rounded");
}

/// **An exact fit draws no run**: the arc is the whole side, and the step
/// ends or closes where the side does.
#[test]
fn an_exact_fit_draws_no_run() {
    let fillet = |to| fillet(FilletFrom::Ahead, 1.0, to);
    let roles = |record: &profile::ReplayStructure, step| -> Vec<PieceRole> {
        (record.pieces.iter())
            .filter(|piece| piece.step == step)
            .map(|piece| piece.role)
            .collect()
    };
    // Off the tip itself, to a side that ends at the tangent point.
    let steps = [
        Step::Start(p(0.0, 0.0)),
        Step::Angle(0.0),
        fillet(ends_at(pose(1.0, 1.0, NORTH))),
    ];
    let (path, record) = replay_open_recording(&steps, tol()).unwrap();
    assert_eq!(roles(&record, 2), [PieceRole::Arc]);
    assert!(path.end().distance(p(1.0, 1.0)) < 1e-12);
    // The seam fillet whose arc ends at the entry.
    let steps = [
        Step::Start(p(0.0, 0.0)),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::Line(3.0),
        Step::LineTo(at(p(3.0, 3.0))),
        Step::LineTo(at(p(-1.0, 3.0))),
        Step::Toward { dx: 0.0, dy: -1.0 },
        fillet(SEAM),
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
    let closed: ClosedLoop<f64> = start(p(0.0, 0.0))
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
        .fillet_one(Ahead, 0.5, Line::ends_at(Start.arrives_tangent()), tol())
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
            Step::Start(p(0.0, 0.0)),
            Step::Angle(0.0),
            fillet(FilletFrom::Ahead, 1.0, along(pose(4.0, 9.0, NORTH))),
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

/// **After `along` the tip holds the written line, and its own arc's arm**:
/// a straight continuation is checked against the line as the pose states
/// it, and a corner there is read over the fillet's arc.
#[test]
fn along_leaves_the_written_line_and_the_arcs_arm() {
    let mut told_apart = 0;
    for k in 1..30 {
        let theta = 0.5 + 0.07 * f64::from(k);
        let at_line = p(4.0 + 0.3 * theta.cos(), 0.3 * theta.sin());
        let lead = [
            Step::Start(p(0.0, 0.0)),
            Step::Angle(0.0),
            fillet(
                FilletFrom::Ahead,
                0.25,
                along((at_line, Direction::Angle(theta))),
            ),
        ];
        let kind = |rest: &[Step<f64>]| {
            let e = replay_open_recording(&[&lead[..], rest].concat(), tol()).unwrap_err();
            match e.kind {
                ReplayErrorKind::Path(e) => e.refusal().clone(),
                other => panic!("{other:?}"),
            }
        };
        let target = p(
            at_line.x + 3.0 * theta.cos(),
            at_line.y + 3.0 * theta.sin() + 0.5,
        );
        let side = |from: Point2<f64>| {
            let dir = geom_core::UnitVec2::of_angle(theta).get();
            geom_core::Line2 { origin: from, dir }.side(target)
        };
        let PathError::ContinuationTargetOffRay { across, .. } =
            kind(&[Step::Tangent, Step::LineTo(at(target))])
        else {
            panic!("{theta}");
        };
        let across = crate::common::told(&across);
        assert_eq!(across.to_bits(), side(at_line).to_bits(), "{theta}");
        let (path, _) = replay_open_recording(&lead, tol()).unwrap();
        told_apart += usize::from(side(path.end()).to_bits() != across.to_bits());
        let PathError::JunctionTurnWithinTolerance { turn } =
            kind(&[Step::Angle(theta), Step::Line(1.0)])
        else {
            panic!("{theta}");
        };
        let arc = path.legs().last().unwrap();
        let chord = path.legs().next().unwrap().to.distance(arc.to);
        let lever = crate::common::told(&turn.lever);
        assert!((lever - chord.min(0.25)).abs() < 1e-12, "{theta}: {lever}");
    }
    assert!(
        told_apart > 0,
        "no tangent point reads off the written line"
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
        let leg = [Step::Start(p(0.0, 0.0)), Step::Angle(bearing)];
        let line = along(pose(0.0, 4.0, WEST));
        let fillet = fillet(FilletFrom::Arc(center), 0.3, line);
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
    // The other way about: a written arc past half a turn has its radius for
    // an arm, and the run in comes round nearly to the tip, so its chord is
    // 1000 times shorter. Only the reading of the written arc is off.
    let round = |tilt: f64| {
        let turn = PI + 0.3;
        let centre = p(0.0, 3.0);
        let arc = ArcData::Center {
            c: centre,
            winding: ArcSweep::Ccw,
            target: at(on_circle(centre, 3.0, turn - FRAC_PI_2)),
        };
        let fillet = fillet_to(
            ArcSide::Right,
            FilletFrom::Arc(arc),
            3e-4,
            along(pose(-3e-3, -1.0, Direction::Toward { dx: 0.0, dy: -1.0 })),
        );
        [Step::ArcTo(arc), fillet].map(|step| {
            let steps = [Step::Start(p(0.0, 0.0)), Step::Angle(tilt), step];
            replay_open_recording(&steps, tol())
                .err()
                .map(|e| match e.kind {
                    ReplayErrorKind::Path(e) => e.kind(),
                    other => panic!("{other:?}"),
                })
        })
    };
    assert_eq!(round(0.0), [None, None]);
    assert_eq!(round(20.0 * tol().eps()), [Some(DepartureOffDirection); 2]);
}

/// **From a leg end an incoming arc's joint is read as `arc_to`'s is**: one
/// that turns by nothing, undeclared, refuses, and one that doubles back is
/// a cusp.
#[test]
fn an_incoming_arc_from_a_leg_end_is_read_as_a_joint() {
    let arc = incoming_arcs()[2];
    let line = along(pose(0.0, 4.0, WEST));
    for (from, kind) in [
        (-2.0, PathErrorKind::JunctionTurnWithinTolerance),
        (2.0, PathErrorKind::JunctionCusp),
    ] {
        let leg = [Step::Start(p(from, 0.0)), Step::LineTo(at(p(0.0, 0.0)))];
        let fillet = fillet(FilletFrom::Arc(arc), RADIUS, line);
        for step in [Step::ArcTo(arc), fillet] {
            assert_eq!(refusal(&[&leg[..], &[step]].concat()), kind, "{step:?}");
        }
    }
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
        let steps = [Step::Start(tip), fillet(FilletFrom::Arc(bulge), 0.25, to)];
        replay(&steps, tol()).map_err(|e| match e.kind {
            ReplayErrorKind::Path(e) => e.kind(),
            other => panic!("{other:?}"),
        })
    };
    let center = |target| {
        FilletTo::Arc(ArcArrival::Center {
            c: p(0.5, 0.0),
            winding: ArcSweep::Ccw,
            target,
        })
    };
    for reads in [
        SEAM,
        center(Target::StartArriving),
        FilletTo::Arc(ArcArrival::Via {
            q: p(-0.5, 0.0),
            end: DirectedTarget::StartArriving,
        }),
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
    let open = start(p(0.0, 0.0))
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
    let round = Radius {
        r: 0.5,
        side: ArcSide::Left,
    };
    let refused = open.clone().fillet_one(arc, round, to, tol()).unwrap_err();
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
    let to = arrivals()[7].2;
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
