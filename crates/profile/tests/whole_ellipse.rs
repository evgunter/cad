//! **`ellipse(c, along, a, b)`**: a whole ellipse as one loop. What it
//! stores, what it refuses, and what the lift writes back.
//!
//! The loop validates alone. Beside, around or inside another loop it
//! refuses until the pairs of an ellipse arc are read, and that refusal
//! is asserted by name: the day they are read those rows red.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, TAU};

use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
use geom_core::{ArcSweep, Dual, Ellipse2, Interval, Point2, Real, Sym, Tol, UnitVec2, Vec2};
use profile::lift::{Fidelity, LiftOutcome, LiftRefusal, lift_checked};
use profile::{
    ClosedLoop, ConstructedProfile, ConstructedSegment, Gate, LoopRole, PathError, PieceRole,
    ProfileError, ProfileLoop, RawLoop, Segment, SegmentKind, SketchPlane, Step, Verb, ellipse,
    replay,
};

fn tol() -> Tol {
    Tol::witness()
}

const C: Point2<f64> = Point2 { x: 0.5, y: -0.25 };

fn draw(along: (f64, f64), a: f64, b: f64) -> Result<ClosedLoop<f64>, PathError<f64>> {
    ellipse(C, Vec2::new(along.0, along.1), a, b, tol())
}

fn stored<T: Real>(closed: &ClosedLoop<T>) -> Ellipse2<T> {
    match closed.loop_.segments() {
        [ConstructedSegment::Ellipse { ellipse }] => *ellipse,
        other => panic!("one ellipse arc, got {other:?}"),
    }
}

/// **One counterclockwise turn at `c + a·along`**, whichever semi-axis is
/// the longer and however long `along` is written; the step keeps the
/// four values as written, and the loop validates alone with the authored
/// carrier.
///
/// Red where the semi-axes swap, where the vertex sits at another end, or
/// where the direction's written length reaches the geometry.
#[test]
fn it_is_one_turn_at_the_end_of_its_first_semi_axis() {
    for (along, unit) in [
        ((1.0, 0.0), (1.0, 0.0)),
        ((3.0, 4.0), (0.6, 0.8)),
        ((0.0, -0.25), (0.0, -1.0)),
    ] {
        for (a, b) in [(2.0, 1.0), (1.0, 2.0)] {
            let what = format!("along {along:?}, {a} by {b}");
            let closed = draw(along, a, b).unwrap_or_else(|e| panic!("{what}: {e}"));
            assert!(
                matches!(
                    closed.program[..],
                    [Step::Ellipse { centre, along: d, a: sa, b: sb }]
                        if centre.same_bits(C) && (d.x, d.y, sa, sb) == (along.0, along.1, a, b)
                ),
                "{what}: {:?}",
                closed.program
            );
            let e = stored(&closed);
            assert_eq!((e.centre.x, e.centre.y), (C.x, C.y), "{what}");
            assert_eq!((e.semi_u, e.semi_v, e.sweep), (a, b, TAU), "{what}");
            assert_eq!((e.principal.get().x, e.principal.get().y), unit, "{what}");
            let [v] = closed.loop_.vertices() else {
                panic!("{what}: one vertex");
            };
            let miss = v.distance(Point2::new(C.x + a * unit.0, C.y + a * unit.1));
            assert!(miss < 1e-15, "{what}: the vertex is {miss:e} off");
            assert!(closed.loop_.constructed_joints().is_empty(), "{what}");

            let vp = ConstructedProfile::new(SketchPlane::xy(), vec![closed.loop_])
                .validate(tol())
                .unwrap_or_else(|e| panic!("{what} validates alone: {e}"));
            let out = &vp.loops()[0];
            assert_eq!(out.role(), LoopRole::Outer);
            assert!(
                matches!(
                    out.segments()[0].kind,
                    SegmentKind::Ellipse { ellipse, turn: ArcSweep::Ccw, .. }
                        if (ellipse.semi_u, ellipse.semi_v) == (a, b)
                ),
                "{what}: {:?}",
                out.segments()
            );
        }
    }
}

/// **The piece keeps its count and its name as one semi-axis passes the
/// other**, and the walk that knows no value gives the same one.
#[test]
fn its_piece_is_the_same_whichever_axis_is_longer() {
    let of = |a, b| draw((1.0, 0.0), a, b).unwrap().structure.pieces;
    let pieces = of(2.0, 1.0);
    assert_eq!(pieces, of(1.0, 2.0));
    assert_eq!(pieces.len(), 1);
    assert_eq!((pieces[0].step, pieces[0].role), (0, PieceRole::Piece(0)));
    let form = draw((1.0, 0.0), 2.0, 1.0).unwrap().program[0].form();
    let shape = profile::chain_shape(&[form]).unwrap();
    assert_eq!(shape.schedule.pieces(), pieces);
    assert!(!shape.continues()[0], "a full turn has no joint");
}

/// **Each bad datum refuses by its own name**: a semi-axis that is zero
/// or negative names its axis, one in the band is undecided on its own
/// gate, and a zero direction is one.
#[test]
fn a_flat_axis_and_a_zero_direction_refuse_by_name() {
    for (a, b, which) in [
        (0.0, 1.0, "along"),
        (-2.0, 1.0, "along"),
        (2.0, 0.0, "across"),
        (2.0, -1.0, "across"),
        // Both are bad, and equal: not a circle.
        (0.0, 0.0, "along"),
    ] {
        match draw((1.0, 0.0), a, b) {
            Err(refused @ PathError::NonpositiveEllipseSemiAxis { axis, .. }) => {
                assert_eq!(axis, which, "{a} by {b}");
                assert!(refused.to_string().contains(which), "{refused}");
            }
            other => panic!("{a} by {b}: {other:?}"),
        }
    }
    let inside = 0.5 * (1.0 + tol().k()) * tol().eps();
    for (a, b) in [(inside, 1.0), (1.0, inside)] {
        assert_eq!(undecided(draw((1.0, 0.0), a, b)), Gate::PathEllipseSemiAxis);
    }
    let zero = draw((0.0, 0.0), 2.0, 1.0);
    assert!(
        matches!(zero, Err(PathError::ZeroDirection { .. })),
        "{zero:?}"
    );
}

/// The gate a refusal escalated on.
fn undecided<T: Real>(got: Result<ClosedLoop<T>, PathError<T>>) -> Gate {
    match got {
        Err(PathError::Escalated { source, .. }) => {
            source.decided::<Gate>().expect("a gate of this crate")
        }
        other => panic!("an escalation, got {:?}", other.map(|c| c.program)),
    }
}

/// **Two semi-axes that the tolerance does not tell apart refuse**, either
/// way round, as `ellipse_to`'s do, and the refusal names `circle`, which
/// draws the loop. Between, it is undecided on the one gate, and past the
/// band an ellipse is one however round.
#[test]
fn a_nearly_round_one_refuses_and_names_circle() {
    let eps = tol().eps();
    let k = tol().k();
    for turned in [false, true] {
        let near = |gap: f64| {
            let (a, b) = if turned {
                (1.0, 1.0 + gap)
            } else {
                (1.0 + gap, 1.0)
            };
            draw((1.0, 0.0), a, b)
        };
        for gap in [0.0, 0.5 * eps] {
            match near(gap) {
                Err(refused @ PathError::StretchNearCircle { .. }) => {
                    assert!(refused.to_string().contains("`circle`"), "{refused}");
                }
                other => panic!("gap {gap:e}, turned {turned}: {other:?}"),
            }
        }
        assert_eq!(
            undecided(near(0.5 * (1.0 + k) * eps)),
            Gate::PathStretchRound
        );
        let past = near(4.0 * k * eps);
        assert!(past.is_ok(), "turned {turned}: {past:?}");
    }
}

/// The same loop at every lane scalar, off the axes: it is drawn, and it
/// validates, at `Interval`, `Dual` and `Sym` over a box of its first
/// semi-axis that keeps clear of the second. A box that holds a circle is
/// undecided.
#[test]
fn it_draws_and_validates_at_every_lane() {
    fn check<T: geom_core::Decide>(what: &str, a: T) {
        let v = T::from_f64;
        let closed = ellipse(
            Point2::new(v(C.x), v(C.y)),
            Vec2::new(v(3.0), v(4.0)),
            a,
            v(1.0),
            tol(),
        )
        .unwrap_or_else(|e| panic!("{what} draws: {e}"));
        let got = ConstructedProfile::new(SketchPlane::<T>::xy(), vec![closed.loop_])
            .validate(tol())
            .map(|_| ());
        assert!(got.is_ok(), "{what} validates: {got:?}");
    }
    check("Interval", Interval::from_bounds(1.75, 2.25));
    check("Dual", Dual::new(2.0, 1.0));
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let a = Sym::<Interval>::param(
            ParamSymbol::new(test_utils::symbol_id("whole ellipse a")),
            Interval::from_bounds(1.75, 2.25),
        );
        check("Sym<Interval>", a);
    });
    let i = Interval::from_f64;
    let round = ellipse(
        Point2::new(i(0.0), i(0.0)),
        Vec2::new(i(1.0), i(0.0)),
        Interval::from_bounds(0.75, 1.5),
        i(1.0),
        tol(),
    );
    assert_eq!(undecided(round), Gate::PathStretchRound);
}

/// **With a hole, or as one, it refuses as unbuilt**, by name, and for no
/// other reason: the pairs of an ellipse arc are not read yet
/// (`work/ovoid/profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader.md`).
#[test]
fn with_another_loop_it_refuses_as_unbuilt() {
    let oval = |a, b| draw((3.0, 4.0), a, b).unwrap().loop_;
    let circle = |r| profile::circle(C, r, tol()).unwrap().loop_;
    let square = profile::rectangle(C, 9.0, 9.0, tol()).unwrap().loop_;
    for (what, loops) in [
        (
            "an ellipse with a round hole",
            vec![oval(2.0, 1.0), circle(0.25)],
        ),
        (
            "an elliptic hole in a disc",
            vec![circle(4.0), oval(1.0, 2.0)],
        ),
        ("an elliptic hole in a square", vec![square, oval(2.0, 1.0)]),
        ("an elliptic ring", vec![oval(2.0, 1.0), oval(1.0, 0.5)]),
    ] {
        let got = ConstructedProfile::new(SketchPlane::xy(), loops)
            .validate(tol())
            .map(|_| ());
        assert!(
            matches!(got, Err(ProfileError::EllipsePairUnbuilt { .. })),
            "{what}: {got:?}"
        );
    }
}

/// A table of the whole ellipse 2 by 1 about [`C`], its principal axis at
/// `angle`, its vertex at anomaly `from`.
fn table(angle: f64, from: UnitVec2<f64>, sweep: f64) -> ProfileLoop<f64> {
    let ellipse = Ellipse2 {
        centre: C,
        principal: UnitVec2::of_angle(angle),
        semi_u: 2.0,
        semi_v: 1.0,
        sweep,
    };
    RawLoop::new([(ellipse.on_phase(from), Segment::Ellipse(ellipse))])
}

/// **The loop `ellipse` draws lifts back**: its centre and both semi-axes
/// bit for bit, and its direction as the unit vector along the one
/// written, which is all the loop holds of it. The step normalizes that
/// unit vector again, so the loop it redraws can differ in its last bits
/// ([`Fidelity::ValueEqual`]), and does for some of these.
#[test]
fn its_loop_lifts_back_to_the_last_bits_of_its_direction() {
    let unit = (0..40).map(|k| {
        let u = UnitVec2::<f64>::of_angle(0.37 * f64::from(k)).get();
        (u.x, u.y)
    });
    let any = (1..40).map(|k| (f64::from(k) * 0.3 - 5.0, 7.0 - f64::from(k)));
    let mut moved = 0;
    for along in unit.chain([(3.0, 4.0), (-1e3, 1.0)]).chain(any) {
        for (a, b) in [(2.0, 0.7), (0.1, 0.3)] {
            let drawn = draw(along, a, b).unwrap().loop_.into_loop();
            let LiftOutcome::Lifted {
                program,
                fidelity,
                worst_abs,
                ..
            } = lift_checked(&drawn, tol())
            else {
                panic!("{along:?}: the loop lifts");
            };
            moved += usize::from(fidelity == Fidelity::ValueEqual);
            assert!(worst_abs < 1e-15, "{along:?}: off by {worst_abs}");
            let [
                Step::Ellipse {
                    centre,
                    along: lifted,
                    a: la,
                    b: lb,
                },
            ] = program[..]
            else {
                panic!("one step: {program:?}");
            };
            assert_eq!(
                [centre.x, centre.y, la, lb].map(f64::to_bits),
                [C.x, C.y, a, b].map(f64::to_bits),
                "{along:?}"
            );
            let written = Vec2::new(along.0, along.1);
            let near = (lifted - written * (1.0 / written.norm())).norm();
            assert!(near < 1e-15, "{along:?}: {lifted:?}");
        }
    }
    assert!(moved > 0, "some direction moves a last bit");
}

/// **What keeps a stored whole ellipse from lifting is said as it is**: a
/// large slender one from any axis end lifts, since its vertex is rounded
/// at its size; one whose vertex is off the end by less than the
/// tolerance is a mismatch, with how far; one that `ellipse` refuses says
/// why.
#[test]
fn a_stored_one_says_what_keeps_it() {
    let oval = |a: f64, b: f64, angle: f64| Ellipse2 {
        centre: C,
        principal: UnitVec2::of_angle(angle),
        semi_u: a,
        semi_v: b,
        sweep: TAU,
    };
    let at = |a: f64, b: f64, angle: f64, phase: UnitVec2<f64>| {
        let ellipse = oval(a, b, angle);
        RawLoop::new([(ellipse.on_phase(phase), Segment::Ellipse(ellipse))])
    };
    // Each end is walked to from the end of the short axis, which carries
    // that end's rounding out to the long one, and is near the origin,
    // where a coordinate's own last bits are finer than the ellipse's.
    let mut rounded = 0;
    for k in 0..60 {
        let turn = 0.11 * f64::from(k);
        for end in 0..4 {
            let quarters = f64::from(end);
            let about = oval(0.09, 90.0, turn);
            let out = about.on_phase(UnitVec2::of_angle(quarters * FRAC_PI_2)) - about.centre;
            let ellipse = Ellipse2 {
                centre: Point2::new(0.01, -0.02) - out,
                ..about
            };
            let short = ellipse.on_phase(UnitVec2::exact_x());
            let vertex = ellipse.point_from(short, quarters / 4.0);
            let lp = RawLoop::new([(vertex, Segment::Ellipse(ellipse))]);
            let got = lift_checked(&lp, tol());
            match got {
                LiftOutcome::Lifted { worst_abs, .. } => {
                    rounded += usize::from(worst_abs > 1e-12);
                }
                LiftOutcome::Refused(LiftRefusal::Unclassified(_))
                | LiftOutcome::ReplayRefused { .. }
                    if tol().eps() < 1e-11 => {}
                _ => panic!("turned {turn}, end {end}: {got:?}"),
            }
        }
    }
    assert!(
        rounded > 0 || tol().eps() < 1e-11,
        "some vertex is rounded past what a coordinate of its own is"
    );

    let half_eps = UnitVec2::of_angle(0.5 * tol().eps());
    let got = lift_checked(&at(2.0, 1.0, 0.3, half_eps), tol());
    match got {
        LiftOutcome::Mismatch { worst_abs, .. } => {
            assert!((worst_abs / tol().eps() - 0.5).abs() < 0.1, "{worst_abs}");
        }
        // Half of 1e-12 is a rounding of its own.
        LiftOutcome::Lifted { .. } if tol().eps() < 1e-11 => {}
        _ => panic!("a vertex half the tolerance off the end: {got:?}"),
    }

    // Ten kilometres at 1e-12 is past what some scenes resolve, and the
    // step's own refusal says so.
    let mut refused = 0;
    for k in 0..200 {
        let drawn = at(1e4, 330.0, 0.031 * f64::from(k), UnitVec2::exact_x());
        match lift_checked(&drawn, tol()) {
            LiftOutcome::Lifted { .. } => {}
            LiftOutcome::ReplayRefused { .. }
            | LiftOutcome::Refused(LiftRefusal::Unclassified(_))
                if tol().eps() < 1e-11 =>
            {
                refused += 1;
            }
            got => panic!("turn {k}: {got:?}"),
        }
    }
    assert_eq!(refused > 0, tol().eps() < 1e-11);
}

/// **A stored whole ellipse lifts to `ellipse` from the end of either
/// axis**, along the axis its vertex is on; from any other vertex, and
/// clockwise, `ellipse` does not draw it and the lift says so.
#[test]
fn a_stored_one_lifts_from_an_axis_end() {
    let quarter = |k: i32| {
        [
            UnitVec2::exact_x(),
            UnitVec2::exact_y(),
            -UnitVec2::exact_x(),
            -UnitVec2::exact_y(),
        ][usize::try_from(k).unwrap()]
    };
    for angle in [0.0, 0.3] {
        for k in 0..4 {
            let lp = table(angle, quarter(k), TAU);
            let LiftOutcome::Lifted { program, .. } = lift_checked(&lp, tol()) else {
                panic!("angle {angle}, end {k}: {:?}", lift_checked(&lp, tol()));
            };
            let [Step::Ellipse { along, a, b, .. }] = program[..] else {
                panic!("one step: {program:?}");
            };
            let want = if k % 2 == 0 { (2.0, 1.0) } else { (1.0, 2.0) };
            assert_eq!((a, b), want, "angle {angle}, end {k}");
            let to = angle + f64::from(k) * FRAC_PI_2;
            assert!((along - Vec2::new(to.cos(), to.sin())).norm() < 1e-15);
            let again = replay(&program, tol()).unwrap();
            assert!(again.vertices()[0].distance(lp.vertices()[0]) < 1e-14);
        }
    }
    for (what, lp) in [
        ("off its axes", table(0.3, UnitVec2::of_angle(0.7), TAU)),
        ("clockwise", table(0.3, UnitVec2::exact_x(), -TAU)),
    ] {
        let got = lift_checked(&lp, tol());
        assert!(
            matches!(got, LiftOutcome::Refused(LiftRefusal::WholeEllipseOffForm)),
            "{what}: {got:?}"
        );
    }
}

/// The verb is written at the entry alone, and nothing follows it.
#[test]
fn it_is_a_whole_loop_and_nothing_else() {
    let step = draw((1.0, 0.0), 2.0, 1.0).unwrap().program[0];
    assert_eq!(step.verb(), Verb::Ellipse);
    for steps in [
        vec![Step::At(C), step],
        vec![step, Step::Tangent],
        vec![step, step],
    ] {
        assert!(replay(&steps, tol()).is_err(), "{steps:?}");
    }
}
