//! **`arc_to(Bulge | Via | Center)` from a directed tip** (PATHS-DESIGN
//! §2 "Legs"): each mode's data fix how the arc leaves, and that is
//! checked against the direction bound at the tip. Each program is
//! replayed at `f64` and at `Interval` through the driver, which calls
//! the typed binders, so a row is a claim about both surfaces at both
//! scalars.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use crate::common;

use common::{tol, try_replay_at};
use geom_core::{Interval, Point2, Real};
use profile::{
    ArcData, ConstructedLoop, ConstructedProfile, DirectionBoundBy, PathError, PathErrorKind,
    ReplayError, ReplayErrorKind, Segment, ShapeFaultKind, SketchPlane, Step, Target, chain_shape,
};

fn pt(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

fn to(x: f64, y: f64) -> Target<f64> {
    Target::Point(pt(x, y))
}

fn toward(dx: f64, dy: f64) -> Step<f64> {
    Step::Toward { dx, dy }
}

/// [`common::self_aiming_arcs`], each as a leg.
fn arc(c: Point2<f64>, a: Point2<f64>, sweep: f64, target: Target<f64>) -> [Step<f64>; 3] {
    common::self_aiming_arcs(c, a, sweep, target).map(Step::ArcTo)
}

/// The wall `x = 2` of height `h`, up to `(2, 5)`.
fn wall(h: f64) -> Vec<Step<f64>> {
    vec![Step::Start(pt(2.0, 5.0 - h)), Step::LineTo(to(2.0, 5.0))]
}

/// The quarter of radius 2 that leaves the wall's top at `tilt` from its
/// heading, turning left.
fn head(tilt: f64) -> [Step<f64>; 3] {
    let (sin, cos) = tilt.sin_cos();
    let c = pt(2.0 - 2.0 * cos, 5.0 - 2.0 * sin);
    arc(
        c,
        pt(2.0, 5.0),
        FRAC_PI_2,
        to(c.x - 2.0 * sin, c.y + 2.0 * cos),
    )
}

fn chain(parts: &[&[Step<f64>]]) -> Vec<Step<f64>> {
    parts.concat()
}

/// The path refusal `steps` meets at its last step.
fn refusal<T: Real>(
    replayed: Result<ConstructedLoop<T>, ReplayError<T>>,
    at: usize,
) -> PathError<T> {
    match replayed {
        Err(e) if e.raised_at() == at => match e.kind {
            ReplayErrorKind::Path(p) => p,
            other => panic!("{other:?}"),
        },
        Err(e) => panic!("raised at {}, not {at}: {e}", e.raised_at()),
        Ok(_) => panic!("drew, and a refusal was expected"),
    }
}

/// `steps` refuses at its last step with `kind`, at both scalars; the
/// `f64` refusal.
fn refuses(steps: &[Step<f64>], kind: PathErrorKind, what: &str) -> PathError<f64> {
    let at = steps.len() - 1;
    let got = refusal(try_replay_at::<f64>(steps), at);
    assert_eq!(got.kind(), kind, "{what}, f64: {got}");
    let boxed = refusal(try_replay_at::<Interval>(steps), at);
    assert_eq!(boxed.kind(), kind, "{what}, Interval: {boxed}");
    got
}

/// `steps` draws a loop that validates, at both scalars; the `f64` one.
fn draws(steps: &[Step<f64>], what: &str) -> ConstructedLoop<f64> {
    let lp = try_replay_at::<f64>(steps).unwrap_or_else(|e| panic!("{what}, f64: {e}"));
    ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()])
        .validate(tol())
        .unwrap_or_else(|e| panic!("{what}: {e}"));
    let boxed = try_replay_at::<Interval>(steps).unwrap_or_else(|e| panic!("{what}, box: {e}"));
    ConstructedProfile::new(common::plane_at::<Interval>(SketchPlane::xy()), vec![boxed])
        .validate(tol())
        .unwrap_or_else(|e| panic!("{what}, box: {e}"));
    lp
}

/// What a refused departure says: its miss, its arm, and what bound the
/// direction.
fn departure(got: PathError<f64>) -> (f64, f64, DirectionBoundBy) {
    match got {
        PathError::DepartureOffDirection { margin, arm, by } => {
            let read = |q| common::told(q).abs();
            (read(&margin), read(&arm), by)
        }
        other => panic!("{other:?}"),
    }
}

/// **A smooth joint into each mode refuses until it is declared, and the
/// declared leg is the one that the mode draws from a point**, bit for
/// bit: the tip checks it and changes nothing.
///
/// Red where a directed tip draws a mode by a kernel of its own, and
/// where the declaration is dropped on the way to the loop.
#[test]
fn a_declared_joint_draws_the_points_own_arc() {
    let rest = [Step::LineTo(to(-3.0, 0.0)), Step::LineTo(Target::Start)];
    for leg in head(0.0) {
        let what = format!("{leg:?}");
        refuses(
            &chain(&[&wall(5.0), &[leg]]),
            PathErrorKind::JunctionTurnWithinTolerance,
            &what,
        );
        let lp = draws(&chain(&[&wall(5.0), &[Step::Tangent, leg], &rest]), &what);
        assert_eq!(lp.constructed_joints(), [1], "{what}");
        let alone = try_replay_at::<f64>(&chain(&[
            &[Step::Start(pt(2.0, 5.0)), leg],
            &rest[..1],
            &[Step::LineTo(Target::Start)],
        ]))
        .unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(
            format!("{:?}", lp.into_loop().segments()[1]),
            format!("{:?}", alone.into_loop().segments()[0]),
            "{what}"
        );
    }
}

/// **Off the bound direction each mode refuses, over the arc's own arm**,
/// the lesser of its radius and chord, and after `.tangent()` no more
/// than the wall's; in reverse it refuses as a cusp, which `.cusp()`
/// declares.
#[test]
fn a_departure_is_read_over_the_arcs_own_arm() {
    let tilt = 0.1_f64;
    // The quarter's chord is 2√2 and its radius 2.
    for (lead, arm, by) in [
        (
            chain(&[&wall(5.0), &[Step::Tangent]]),
            2.0,
            DirectionBoundBy::Tangent,
        ),
        (
            chain(&[&wall(0.5), &[Step::Tangent]]),
            0.5,
            DirectionBoundBy::Tangent,
        ),
        (
            vec![Step::Start(pt(2.0, 5.0)), toward(0.0, 1.0)],
            2.0,
            DirectionBoundBy::Author,
        ),
        (
            vec![
                Step::Start(pt(1.5, 5.0)),
                Step::LineTo(to(2.0, 5.0)),
                Step::Turn(FRAC_PI_2),
            ],
            2.0,
            DirectionBoundBy::Author,
        ),
    ] {
        for leg in head(tilt) {
            let what = format!("{lead:?}, {leg:?}");
            let got = departure(refuses(
                &chain(&[&lead, &[leg]]),
                PathErrorKind::DepartureOffDirection,
                &what,
            ));
            assert!((got.1 - arm).abs() < 1e-12, "{what}: {got:?}");
            assert!((got.0 - arm * tilt.sin()).abs() < 1e-12, "{what}: {got:?}");
            assert_eq!(got.2, by, "{what}");
        }
    }
    // Down the wall's own line, turning into the open side.
    for leg in arc(pt(4.0, 5.0), pt(2.0, 5.0), FRAC_PI_2, to(4.0, 3.0)) {
        let what = format!("{leg:?}");
        let back = refuses(
            &chain(&[&wall(5.0), &[Step::Tangent, leg]]),
            PathErrorKind::JunctionCusp,
            &what,
        );
        assert!(
            matches!(
                back,
                PathError::JunctionCusp {
                    bound: Some(DirectionBoundBy::Tangent),
                    ..
                }
            ),
            "{what}: {back:?}"
        );
        let cusped = chain(&[&wall(5.0), &[Step::Cusp, leg]]);
        let end = try_replay_at::<f64>(&cusped).map(|_| ()).unwrap_err();
        assert_eq!(end.step(), cusped.len(), "`.cusp()` declares it: {end}");
    }
}

/// **A joint is smooth or a corner, and never neither**, beside a wall
/// shorter than the arc's arm: a turn within the band draws declared, and
/// one past it draws undeclared.
///
/// Red where the departure is read over the arc's own arm alone.
#[test]
fn a_joint_is_smooth_or_a_corner_beside_a_short_wall() {
    let eps = tol().eps();
    for h in [1e-2, 1.0, 100.0] {
        let arm = f64::min(h, 2.0);
        for (turn, smooth) in [(0.5, true), (300.0, false)] {
            for leg in head(turn * eps / arm) {
                let what = format!("wall {h}, a turn of {turn} eps, {leg:?}");
                let rest = [Step::LineTo(to(-3.0, 5.0 - h)), Step::LineTo(Target::Start)];
                let bare = chain(&[&wall(h), &[leg]]);
                let said = chain(&[&wall(h), &[Step::Tangent, leg]]);
                let (drawn, refused, kind) = if smooth {
                    (said, bare, PathErrorKind::JunctionTurnWithinTolerance)
                } else {
                    (bare, said, PathErrorKind::DepartureOffDirection)
                };
                refuses(&refused, kind, &what);
                let lp = draws(&chain(&[&drawn, &rest]), &what);
                assert_eq!(lp.constructed_joints().len(), usize::from(smooth), "{what}");
            }
        }
    }
}

/// **A corner that a director bound is read as it was bound**: a leg along
/// it passes the check, a definite turn draws a corner with no joint
/// declared, and one that only the wall's longer arm tells from nothing
/// refuses at the leg, over the leg's own.
#[test]
fn a_bound_corner_keeps_its_own_reading() {
    let floor = [Step::Start(pt(-3.0, 5.0)), Step::LineTo(to(2.0, 5.0))];
    for turn in [Step::Turn(FRAC_PI_2), toward(0.0, 1.0)] {
        for leg in head(0.0) {
            let what = format!("{turn:?}, {leg:?}");
            let lp = draws(
                &chain(&[&floor, &[turn, leg, Step::LineTo(Target::Start)]]),
                &what,
            );
            assert!(lp.constructed_joints().is_empty(), "{what}");
        }
    }
    let slight = Step::Turn(0.2 * tol().eps());
    for leg in head(0.0) {
        refuses(
            &chain(&[&wall(100.0), &[slight, leg]]),
            PathErrorKind::JunctionTurnWithinTolerance,
            &format!("{leg:?}"),
        );
    }
}

/// **A `Bulge` that is a line has no arc's arm**: it is read along its
/// chord, over the chord's length, and draws the line where it is on the
/// direction. A bulge near nothing is an arc of a vast radius, whose arm
/// is its chord too.
#[test]
fn a_flat_bulge_is_read_along_its_chord() {
    let flat = |b: f64, x: f64| {
        Step::ArcTo(ArcData::Bulge {
            target: to(2.0 + x, 9.0),
            b,
        })
    };
    let lead = [Step::Start(pt(2.0, 5.0)), toward(0.0, 1.0)];
    for b in [0.0, 1e-15] {
        let what = format!("bulge {b}");
        let off = departure(refuses(
            &chain(&[&lead, &[flat(b, 3.0)]]),
            PathErrorKind::DepartureOffDirection,
            &what,
        ));
        assert!((off.1 - 5.0).abs() < 1e-12, "{what}: {off:?}");
        assert!((off.0 - 3.0).abs() < 1e-12, "{what}: {off:?}");
        let lp = draws(
            &chain(&[
                &wall(5.0),
                &[
                    Step::Tangent,
                    flat(b, 0.0),
                    Step::LineTo(to(-1.0, 5.0)),
                    Step::LineTo(Target::Start),
                ],
            ]),
            &what,
        );
        assert_eq!(lp.constructed_joints(), [1], "{what}");
        let stored = lp.into_loop().segments()[1];
        assert_eq!(matches!(stored, Segment::Line), b == 0.0, "{stored:?}");
    }
    let back = Step::ArcTo(ArcData::Bulge {
        target: to(2.0, 1.0),
        b: 0.0,
    });
    refuses(
        &chain(&[&lead, &[back]]),
        PathErrorKind::JunctionCusp,
        "straight back",
    );
}

/// **A leg not definitely longer than the tolerance spans no arc**, in any
/// mode, from a bound direction, a leg end or a plain point: a joint
/// levered by it reads any turn as smooth, so the leg after it would leave
/// at the arc's far tangent with the turn unsaid. An open path has no
/// check behind this one.
#[test]
fn a_leg_within_tolerance_spans_no_arc() {
    let floor = [Step::Start(pt(0.0, 0.0)), toward(1.0, 0.0), Step::Line(4.0)];
    let declared = chain(&[&floor, &[Step::Tangent]]);
    let k = tol().k();
    for (chord, kind) in [
        (0.5, PathErrorKind::DegenerateArcChord),
        (0.5 * (1.0 + k), PathErrorKind::Escalated),
    ] {
        let end = to(4.0, chord * tol().eps());
        for b in [0.0, 1e-12, (FRAC_PI_2 / 4.0).tan(), 1.0] {
            let leg = Step::ArcTo(ArcData::Bulge { target: end, b });
            for lead in [&declared[..], &floor, &[Step::Start(pt(4.0, 0.0))]] {
                let steps = chain(&[lead, &[leg]]);
                refuses(&steps, kind, &format!("{steps:?}"));
                let open = profile::replay_open(
                    &chain(&[&steps, &[Step::Tangent, Step::Line(3.0)]]),
                    tol(),
                );
                let at = open.expect_err("the path refuses it too").raised_at();
                assert_eq!(at, steps.len() - 1, "{steps:?}");
            }
        }
    }
}

/// **A closing leg is checked at both ends**: its departure against the
/// bound direction, and its seam as from a point, where a smooth one is
/// declared on the target.
#[test]
fn a_closing_leg_is_checked_at_both_ends() {
    // Three sides of a 3 by 2 plate, and its tip at the top left.
    let plate = [
        Step::Start(pt(0.0, 0.0)),
        Step::LineTo(to(3.0, 0.0)),
        Step::LineTo(to(3.0, 2.0)),
        Step::LineTo(to(0.0, 2.0)),
    ];
    let tip = pt(0.0, 2.0);
    let cap = |t| arc(pt(0.0, 1.0), tip, core::f64::consts::PI, t);
    // Leaves down and to the left, and arrives down and to the right.
    let bow = |t| arc(pt(1.0, 1.0), tip, FRAC_PI_2, t);
    for i in 0..3 {
        let (smooth, sharp) = (cap(Target::Start)[i], bow(Target::Start)[i]);
        let what = format!("{smooth:?}, {sharp:?}");
        refuses(
            &chain(&[&plate, &[Step::Tangent, smooth]]),
            PathErrorKind::SeamTurnWithinTolerance,
            &what,
        );
        let lp = draws(
            &chain(&[&plate, &[Step::Tangent, cap(Target::StartArriving)[i]]]),
            &what,
        );
        assert_eq!(lp.constructed_joints(), [0, 3], "{what}");

        let along = toward(-FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
        let lp = draws(&chain(&[&plate, &[along, sharp]]), &what);
        assert!(lp.constructed_joints().is_empty(), "{what}");
        refuses(
            &chain(&[&plate, &[along, bow(Target::StartArriving)[i]]]),
            PathErrorKind::SeamArrivalOffDirection,
            &what,
        );
        for (t, how) in [
            (Target::Start, "sharp"),
            (Target::StartArriving, "declared"),
        ] {
            refuses(
                &chain(&[&plate, &[Step::Tangent, bow(t)[i]]]),
                PathErrorKind::DepartureOffDirection,
                &format!("{how}: {what}"),
            );
        }
    }
}

/// **The order refusals stand from a bound direction**, at the replay and
/// at the shape alike: the leg does not close on the point it leaves, nor
/// leave a fillet's bound arrival.
#[test]
fn the_order_refusals_stand_from_a_bound_direction() {
    let up = toward(0.0, 1.0);
    let quarter = |t| arc(pt(0.0, 5.0), pt(2.0, 5.0), FRAC_PI_2, t);
    let entry = [Step::Start(pt(2.0, 5.0)), up];
    let arrival = [
        Step::Start(pt(-3.0, 0.0)),
        toward(1.0, 0.0),
        Step::Fillet { radius: 0.5 },
        Step::At(pt(2.0, 5.0)),
        up,
    ];
    for i in 0..3 {
        for (lead, t, kind) in [
            (&entry[..], Target::Start, PathErrorKind::DegenerateArcChord),
            (
                &entry[..],
                Target::StartArriving,
                PathErrorKind::DegenerateArcChord,
            ),
            (
                &arrival[..],
                to(0.0, 7.0),
                PathErrorKind::ArcLegOnBoundArrival,
            ),
        ] {
            let steps = chain(&[lead, &[quarter(t)[i]]]);
            let what = format!("{steps:?}");
            refuses(&steps, kind, &what);
            let forms: Vec<_> = steps.iter().map(Step::form).collect();
            let fault = chain_shape(&forms).expect_err("the shape refuses it too");
            assert_eq!(fault.step, steps.len() - 1, "{what}");
            assert!(
                matches!(fault.kind, ShapeFaultKind::Order(f) if f.kind() == kind),
                "{what}: {fault:?}"
            );
        }
    }
}
