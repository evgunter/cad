//! **`ellipse_to`**: the stretched circle's arc from a point tip. What
//! it stores, what it refuses, which loops can be written with it, and
//! what the lift writes back.
//!
//! A loop with an ellipse arc and any other leg refuses at validation
//! until the pairs are read, so the shapes here are read as far as the
//! closed loop and that refusal is asserted by name
//! ([`unbuilt_pair`]): the day the pairs are read each of those rows
//! reds, and becomes a row that the loop validates.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
use geom_core::test_support::RawEnds;
use geom_core::{ArcSweep, Decide, Interval, Point2, Real, Sym, Tol, Vec2};
use profile::lift::{LiftOutcome, LiftRefusal, lift_checked};
use profile::{
    Center, ConstructedLoop, ConstructedProfile, ConstructedSegment, Gate, Open, PathError,
    PathErrorKind, ProfileError, RawLoop, ReplayErrorKind, Segment, SketchPlane, Start, Step,
    Stretched, Target, replay,
};

fn tol() -> Tol {
    Tol::witness()
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

/// The ellipse about `c` with semi-axes `(a, b)` along x and y, as the
/// spec that draws its arc to `end`.
fn oval<E>(c: Point2<f64>, (a, b): (f64, f64), winding: ArcSweep, end: E) -> Stretched<f64, E> {
    Stretched {
        c,
        along: Vec2::new(1.0, 0.0),
        factor: a / b,
        winding,
        p: end,
    }
}

/// The point of that ellipse at eccentric anomaly `t`.
fn on(c: Point2<f64>, (a, b): (f64, f64), t: f64) -> Point2<f64> {
    p(c.x + a * t.cos(), c.y + b * t.sin())
}

fn ellipse_of<T: Real>(lp: &ConstructedLoop<T>, k: usize) -> geom_core::Ellipse2<T> {
    match lp.segments()[k] {
        ConstructedSegment::Ellipse { ellipse } => ellipse,
        ref other => panic!("segment {k} is an ellipse arc, got {other:?}"),
    }
}

/// `lp` refuses at validation because a pair with an ellipse arc is not
/// read yet, and for no other reason.
fn unbuilt_pair(lp: &ConstructedLoop<f64>, what: &str) {
    let got = ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()]).validate(tol());
    assert!(
        matches!(got, Err(ProfileError::EllipsePairUnbuilt { .. })),
        "{what}: {got:?}"
    );
}

/// The refusal of an ellipse leg `spec` from the tip at (2, 0), the
/// second point of its chain.
fn refused(spec: Stretched<f64, Point2<f64>>) -> PathError<f64> {
    Open.at(p(2.0, -1.0))
        .line_to(p(2.0, 0.0), tol())
        .expect("the first leg")
        .ellipse_to(spec, tol())
        .err()
        .unwrap_or_else(|| panic!("the leg refuses"))
}

const O: Point2<f64> = Point2 { x: 0.0, y: 0.0 };

// ------------------------------------------------------------------
// The lowering
// ------------------------------------------------------------------

/// **The leg stores the stretched circle**: its centre and direction are
/// the authored ones, its semi-axes the pulled-back radius and that
/// times the factor, its sweep the eccentric anomaly between its ends in
/// the authored sense, and its ends the authored points.
///
/// Red where the stretch runs along the other axis, where the sweep is
/// the polar angle, or where the winding is dropped.
#[test]
fn the_leg_stores_the_stretched_circle() {
    let (c, axes) = (p(0.5, -0.25), (2.0, 1.0));
    for (from, sweep) in [(0.0, 1.0), (0.4, PI), (0.4, 5.0), (0.4, -2.0), (3.0, -5.5)] {
        let winding = if sweep > 0.0 {
            ArcSweep::Ccw
        } else {
            ArcSweep::Cw
        };
        let (a, b) = (on(c, axes, from), on(c, axes, from + sweep));
        let lp = Open
            .at(a)
            .ellipse_to(oval(c, axes, winding, b), tol())
            .and_then(|tip| tip.line_to(Start, tol()))
            .unwrap_or_else(|e| panic!("from {from} by {sweep}: {e}"))
            .loop_;
        let got = ellipse_of(&lp, 0);
        assert_eq!((got.centre.x, got.centre.y), (c.x, c.y));
        assert_eq!((got.principal.get().x, got.principal.get().y), (1.0, 0.0));
        for (what, got, want) in [
            ("semi_u", got.semi_u, 2.0),
            ("semi_v", got.semi_v, 1.0),
            ("sweep", got.sweep, sweep),
        ] {
            assert!(
                (got - want).abs() < 1e-14,
                "{from} by {sweep}, {what}: {got}"
            );
        }
        assert_eq!((lp.vertices()[1].x, lp.vertices()[1].y), (b.x, b.y));
        unbuilt_pair(&lp, "a chord arc");
    }
}

/// **The stretch is along `along`, turned or squeezed**: the same
/// ellipse written along its long axis by 2 and along its short one by a
/// half is one carrier in two spellings.
#[test]
fn a_squeeze_across_is_a_stretch_along() {
    let (a, b) = (on(O, (2.0, 1.0), 0.3), on(O, (2.0, 1.0), 2.0));
    let draw = |along, factor| {
        let spec = Stretched {
            c: O,
            along,
            factor,
            winding: ArcSweep::Ccw,
            p: b,
        };
        let lp = Open
            .at(a)
            .ellipse_to(spec, tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        ellipse_of(&lp.loop_, 0)
    };
    let (long, short) = (
        draw(Vec2::new(1.0, 0.0), 2.0),
        draw(Vec2::new(0.0, 1.0), 0.5),
    );
    for (one, other) in [
        (long.semi_u, short.semi_v),
        (long.semi_v, short.semi_u),
        (long.sweep, short.sweep),
    ] {
        assert!((one - other).abs() < 1e-14, "{long:?} against {short:?}");
    }
}

/// The same leg at a lane scalar, its lane's reading of what it stores
/// holding the `f64` one.
fn holds_the_f64_leg<T: Decide + RawEnds>() {
    let l = T::from_f64;
    let pt = |q: Point2<f64>| Point2::new(l(q.x), l(q.y));
    let (c, a, b) = (p(0.5, -0.25), p(2.5, -0.25), p(0.5, 0.75));
    let draw = |c: Point2<f64>| oval(c, (2.0, 1.0), ArcSweep::Ccw, b);
    let at_f64 = Open
        .at(a)
        .ellipse_to(draw(c), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap();
    let want = ellipse_of(&at_f64.loop_, 0);
    let spec = Stretched {
        c: pt(c),
        along: Vec2::new(l(1.0), l(0.0)),
        factor: l(2.0),
        winding: ArcSweep::Ccw,
        p: pt(b),
    };
    let lane = Open
        .at(pt(a))
        .ellipse_to(spec, tol())
        .unwrap_or_else(|e| panic!("the lane draws the leg: {e}"))
        .line_to(Start, tol())
        .unwrap_or_else(|e| panic!("the lane closes: {e}"));
    let got = ellipse_of(&lane.loop_, 0);
    for (got, want) in [
        (got.semi_u, want.semi_u),
        (got.semi_v, want.semi_v),
        (got.sweep, want.sweep),
    ] {
        assert!(
            got.lo() <= want && want <= got.hi() && got.hi() - got.lo() < 1e-12,
            "{}..{} against {want}",
            got.lo(),
            got.hi()
        );
    }
}

/// **Every lane replays the leg**: `Interval`, and `Sym` over `f64` and
/// over `Interval`.
#[test]
fn every_lane_draws_the_leg() {
    holds_the_f64_leg::<f64>();
    holds_the_f64_leg::<Interval>();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let session = |f: fn()| with_session_rules(budget, SymRules::shipped(), f).0;
    session(holds_the_f64_leg::<Sym<f64>>);
    session(holds_the_f64_leg::<Sym<Interval>>);
}

/// A wall of height `h` and its declared head, over the lane: the head's
/// centre and end ride `h`.
fn a_declared_head_draws<T: Decide>(h: T) {
    let l = T::from_f64;
    let lp = Open
        .at(Point2::new(l(2.0), l(0.0)))
        .toward(l(0.0), l(1.0), tol())
        .and_then(|t| t.line(h, tol()))
        .and_then(|t| {
            let head = Stretched {
                c: Point2::new(l(0.0), h),
                along: Vec2::new(l(1.0), l(0.0)),
                factor: l(2.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(l(0.0), h + l(1.0)),
            };
            t.tangent().ellipse_to(head, tol())
        })
        .and_then(|t| t.line_to(Point2::new(l(0.0), l(0.0)), tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("the head draws: {e}"));
    assert_eq!(lp.loop_.constructed_joints(), [1]);
}

/// **A declared smooth joint draws on every lane**.
#[test]
fn every_lane_draws_a_declared_head() {
    a_declared_head_draws(5.0_f64);
    a_declared_head_draws(Interval::from_f64(5.0));
    a_declared_head_draws(Sym::<Interval>::from_f64(5.0));
}

/// **A leg over a box of its size decides as one leg**: the factor a
/// parameter, and the end the pole the stretch does not move.
#[test]
fn a_boxed_factor_draws_one_leg() {
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let l = S::from_f64;
        let k = S::param(
            ParamSymbol::new(test_utils::symbol_id("factor")),
            Interval::from_bounds(1.5, 2.5),
        );
        // From the pole of the unit half circle across the stretch to the
        // vertex along it, which the stretch carries to (k, 0).
        let spec = Stretched {
            c: Point2::new(l(0.0), l(0.0)),
            along: Vec2::new(l(1.0), l(0.0)),
            factor: k,
            winding: ArcSweep::Cw,
            p: Point2::new(k, l(0.0)),
        };
        // The pole's tangent is the stretch's own direction at every
        // factor, so a bound one checks over the box.
        let bound = Open
            .at(Point2::new(l(0.0), l(1.0)))
            .toward(l(1.0), l(0.0), tol())
            .unwrap_or_else(|e| panic!("the box binds: {e}"));
        if let Err(e) = bound.ellipse_to(spec, tol()) {
            panic!("the box checks: {e}");
        }
        let lp = Open
            .at(Point2::new(l(0.0), l(1.0)))
            .ellipse_to(spec, tol())
            .unwrap_or_else(|e| panic!("the box draws: {e}"))
            .line_to(Start, tol())
            .unwrap_or_else(|e| panic!("the box closes: {e}"));
        let got = ellipse_of(&lp.loop_, 0);
        assert!(got.semi_u.lo() <= 1.5 && got.semi_u.hi() >= 2.5, "{got:?}");
        assert!(got.semi_u.hi() - got.semi_u.lo() < 1.0 + 1e-9, "{got:?}");
    });
}

// ------------------------------------------------------------------
// The refusals
// ------------------------------------------------------------------

/// **Each datum refuses in its own words**, with its own way out.
#[test]
fn each_datum_refuses_in_its_own_words() {
    let good = oval(O, (2.0, 1.0), ArcSweep::Ccw, p(0.0, 1.0));
    let with = |edit: fn(&mut Stretched<f64, Point2<f64>>)| {
        let mut spec = good;
        edit(&mut spec);
        refused(spec)
    };
    let rows: [(&str, PathError<f64>, PathErrorKind, &[&str]); 9] = [
        (
            "zero factor",
            with(|s| s.factor = 0.0),
            PathErrorKind::NonpositiveStretchFactor,
            &["stretched by 0", "a positive number"],
        ),
        (
            "mirrored",
            with(|s| s.factor = -2.0),
            PathErrorKind::NonpositiveStretchFactor,
            &["stretched by -2"],
        ),
        (
            "no direction",
            with(|s| s.along = Vec2::new(0.0, 0.0)),
            PathErrorKind::StretchAlongNotUnit,
            &["has length 0", "unit vector"],
        ),
        (
            "not a unit",
            with(|s| s.along = Vec2::new(3.0, 4.0)),
            PathErrorKind::StretchAlongNotUnit,
            &["(3, 4) has length 5", "divided by its length"],
        ),
        (
            "a circle",
            refused(oval(O, (2.0, 2.0), ArcSweep::Ccw, p(0.0, 2.0))),
            PathErrorKind::StretchNearCircle,
            &["`arc_to`"],
        ),
        (
            "off the ellipse",
            with(|s| s.p = p(0.0, 1.5)),
            PathErrorKind::StretchEndOffEllipse,
            &["0.5 m off", "never moved"],
        ),
        (
            "centre on the tip",
            with(|s| s.c = p(2.0, 0.0)),
            PathErrorKind::DegenerateArcCenter,
            &["within tolerance of an endpoint"],
        ),
        (
            "flat",
            with(|s| s.factor = 1e30),
            PathErrorKind::DegenerateStretch,
            &["nearer 1"],
        ),
        (
            "back to its tip",
            with(|s| s.p = p(2.0, 0.0)),
            PathErrorKind::DegenerateEllipseChord,
            &["another point of the ellipse"],
        ),
    ];
    for (what, got, kind, says) in rows {
        assert_eq!(got.kind(), kind, "{what}: {got}");
        for words in says {
            assert!(
                got.to_string().contains(words),
                "{what}: `{words}` in: {got}"
            );
        }
    }
}

/// **A very short leg refuses by name, whichever way round**, and the
/// way round is not what makes it short: two ends the tolerance reads as
/// one point refuse for the sliver and for all but it, and an end off the
/// ellipse is refused at any length the ends are apart.
#[test]
fn a_very_short_leg_is_held_to_its_ellipse() {
    let eps = tol().eps();
    // Along the 2:1 ellipse from its vertex: `t` of its eccentric anomaly.
    let on = |t: f64| p(2.0 * t.cos(), t.sin());
    for winding in [ArcSweep::Ccw, ArcSweep::Cw] {
        let to = |end| oval(O, (2.0, 1.0), winding, end);
        for (what, end, kind) in [
            (
                "one point",
                on(0.5 * eps),
                PathErrorKind::DegenerateEllipseChord,
            ),
            ("in the band", on(3.0 * eps), PathErrorKind::Escalated),
            (
                "off the ellipse",
                p(2.0 + 100.0 * eps, 1e-4),
                PathErrorKind::StretchEndOffEllipse,
            ),
        ] {
            assert_eq!(refused(to(end)).kind(), kind, "{what}, {winding:?}");
        }
    }
}

/// **A short leg on its ellipse draws as a circle's does**: the arc is
/// stored whole, and validation reads one flatter than the tolerance as
/// the straight run between its ends.
#[test]
fn a_flat_leg_is_read_as_a_circles_is() {
    // Two units off the centre, so it stands a quarter of the tolerance
    // off its chord.
    let t = tol().eps().sqrt();
    let from = || {
        Open.at(p(3.0, 0.0))
            .line_to(p(2.0, 0.0), tol())
            .expect("the first leg")
    };
    let close = |at: profile::path::PartialPath<
        f64,
        profile::path::HasPos<profile::path::WithIncoming>,
        profile::path::NoAng,
    >| {
        let lp = at.line_to(Start, tol()).expect("closes").loop_;
        ConstructedProfile::new(SketchPlane::xy(), vec![lp])
            .validate(tol())
            .map(|_| ())
    };
    let oval = from()
        .ellipse_to(
            oval(O, (2.0, 1.0), ArcSweep::Ccw, p(2.0 * t.cos(), t.sin())),
            tol(),
        )
        .expect("the ellipse's");
    let round = from()
        .arc_to(
            Center {
                c: O,
                winding: ArcSweep::Ccw,
                p: p(2.0 * t.cos(), 2.0 * t.sin()),
            },
            tol(),
        )
        .expect("the circle's");
    let (oval, round) = (close(oval), close(round));
    assert_eq!(format!("{oval:?}"), format!("{round:?}"));
}

/// **An end off a slender ellipse refuses at its flat side as at its
/// sharp end**, whichever end the leg starts from and whichever way it
/// goes round.
#[test]
fn a_slender_ellipse_holds_its_end_either_way_round() {
    let off = 100.0 * tol().eps();
    let (flat, sharp) = (p(0.0, 1.0), p(1000.0, 0.0));
    for winding in [ArcSweep::Ccw, ArcSweep::Cw] {
        for (what, from, to) in [
            (
                "its end outside, on the flat side",
                sharp,
                p(0.0, 1.0 + off),
            ),
            ("its end inside, on the flat side", sharp, p(0.0, 1.0 - off)),
            ("its start off the flat side", p(0.0, 1.0 + off), sharp),
            ("its end off the sharp end", flat, p(1000.0 + off, 0.0)),
        ] {
            let got = Open
                .at(from)
                .ellipse_to(oval(O, (1000.0, 1.0), winding, to), tol())
                .map(|_| ())
                .map_err(|e| e.kind());
            assert_eq!(
                got,
                Err(PathErrorKind::StretchEndOffEllipse),
                "{what}, {winding:?}"
            );
        }
        let true_end = Open
            .at(sharp)
            .ellipse_to(oval(O, (1000.0, 1.0), winding, flat), tol());
        assert!(true_end.is_ok(), "{winding:?}");
    }
}

/// **How far the end is off is read in metres**, at either end of the
/// stretch: an end off by 100 ε refuses on either axis of a 1000:1
/// ellipse, and one off by a tenth of ε draws.
///
/// Red where the check reads the un-stretched circle's radii, which hold
/// an end on the long axis a thousand times nearer than it is.
#[test]
fn the_end_is_read_in_metres_at_either_axis() {
    let eps = tol().eps();
    let axes = (1000.0, 1.0);
    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
        let draw = |off: f64| {
            let end = if dx > 0.0 {
                p(1000.0 + off, 0.0)
            } else {
                p(0.0, -1.0 - off)
            };
            Open.at(p(0.0, 1.0))
                .ellipse_to(oval(O, axes, ArcSweep::Cw, end), tol())
        };
        let far = draw(100.0 * eps).err().map(|e| e.kind());
        assert_eq!(
            far,
            Some(PathErrorKind::StretchEndOffEllipse),
            "along ({dx}, {dy})"
        );
        assert!(draw(0.1 * eps).is_ok(), "along ({dx}, {dy})");
    }
}

/// **A factor just past the band of a circle draws, inside it refuses to
/// `arc_to`, and the refusal reads the semi-axes apart in metres.**
#[test]
fn a_stretch_near_one_is_read_by_its_semi_axes() {
    let eps = tol().eps();
    let draw = |apart: f64| {
        let end = p(0.0, 1.0);
        Open.at(p(1.0 + apart, 0.0))
            .ellipse_to(oval(O, (1.0 + apart, 1.0), ArcSweep::Ccw, end), tol())
    };
    assert!(draw(100.0 * eps).is_ok());
    let near = draw(0.01 * eps).err().map(|e| e.kind());
    assert_eq!(near, Some(PathErrorKind::StretchNearCircle));
}

/// **One leg draws no whole ellipse**, by the lattice and by the walk of
/// the shape alike, and the refusal is an ellipse's: it names no circle
/// and offers no form that does not exist.
#[test]
fn one_leg_draws_no_whole_ellipse() {
    let start = p(2.0, 0.0);
    let seen = [
        Open.at(start)
            .ellipse_to(oval(O, (2.0, 1.0), ArcSweep::Ccw, Start), tol())
            .err(),
        Open.at(start)
            .ellipse_to(
                oval(O, (2.0, 1.0), ArcSweep::Ccw, Start.arrives_tangent()),
                tol(),
            )
            .err(),
    ];
    for got in seen {
        let got = got.expect("one leg refuses");
        assert_eq!(got.kind(), PathErrorKind::DegenerateEllipseChord);
        let says = got.to_string();
        assert!(
            says.contains("whole ellipse") && says.contains("Recourse: end the leg at another"),
            "{says}"
        );
        assert!(!says.contains("circle"), "{says}");
    }
    let one = [
        Step::At(start),
        Step::EllipseTo {
            c: O,
            along: Vec2::new(1.0, 0.0),
            factor: 2.0,
            winding: ArcSweep::Ccw,
            target: Target::Start,
        },
    ];
    let walked = profile::chain_shape(&one.map(|s| s.form())).expect_err("the walk refuses");
    assert!(
        format!("{walked:?}").contains("EllipseClosesOnItsEntry"),
        "{walked:?}"
    );
}

/// The wall x = 2 up to (2, 5), the second vertex of its chain.
fn wall() -> profile::PartialPath<
    f64,
    profile::path::HasPos<profile::path::WithIncoming>,
    profile::path::NoAng,
> {
    Open.at(p(2.0, 0.0))
        .line_to(p(2.0, 5.0), tol())
        .expect("the wall")
}

/// The 2:1 head on that wall, up over it to the axis.
fn head() -> Stretched<f64, Point2<f64>> {
    oval(p(0.0, 5.0), (2.0, 1.0), ArcSweep::Ccw, p(0.0, 6.0))
}

/// **A smooth joint into the leg refuses until it is declared, and
/// declaring it draws the leg**: the refusal's own recourse, followed.
#[test]
fn a_smooth_joint_into_the_leg_is_declared() {
    let bare = wall().ellipse_to(head(), tol()).expect_err("undeclared");
    assert_eq!(bare.kind(), PathErrorKind::JunctionTurnWithinTolerance);
    assert!(
        bare.to_string().contains("declare it: .tangent()"),
        "{bare}"
    );
    let lp = wall()
        .tangent()
        .ellipse_to(head(), tol())
        .and_then(|t| t.line_to(O, tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("declared: {e}"));
    assert_eq!(lp.loop_.constructed_joints(), [1]);
    unbuilt_pair(&lp.loop_, "the wall, then its head");
}

/// **A bound direction checks the leg, and never turns it.** Off the
/// direction it refuses with how far, in reverse it is a cusp, and
/// `.cusp()` is what declares one.
#[test]
fn a_bound_direction_is_checked() {
    let off = wall()
        .tangent()
        .ellipse_to(
            oval(p(0.5, 4.0), (2.0, 1.0), ArcSweep::Ccw, p(0.5, 4.0)),
            tol(),
        )
        .expect_err("a centre on its own end");
    assert_eq!(off.kind(), PathErrorKind::DegenerateArcCenter);

    // The vertex of the head turned a little about the wall's top.
    let tilt = 0.1_f64;
    let u = Vec2::new(tilt.cos(), tilt.sin());
    let c = p(2.0 - 2.0 * u.x, 5.0 - 2.0 * u.y);
    let turned = |winding, side: f64| Stretched {
        c,
        along: u,
        factor: 2.0,
        winding,
        p: p(c.x - side * u.y, c.y + side * u.x),
    };
    let off = wall()
        .tangent()
        .ellipse_to(turned(ArcSweep::Ccw, 1.0), tol())
        .expect_err("a turned head");
    let PathError::DepartureOffDirection { margin, arm } = off else {
        panic!("{off:?}")
    };
    // At the end of the long axis the conjugate semi-diameter is the
    // short semi-axis.
    let read = |q| crate::common::told(q).abs();
    assert!((read(&arm) - 1.0).abs() < 1e-12, "{arm:?}");
    assert!((read(&margin) - tilt.sin()).abs() < 1e-12, "{margin:?}");

    let back = oval(p(0.0, 5.0), (2.0, 1.0), ArcSweep::Cw, p(0.0, 4.0));
    let cusp = wall()
        .tangent()
        .ellipse_to(back, tol())
        .expect_err("reversed");
    assert_eq!(cusp.kind(), PathErrorKind::JunctionCusp);
    let declared = wall().cusp().ellipse_to(back, tol()).map(|_| ());
    assert!(declared.is_ok(), "{declared:?}");
}

/// **A written direction is checked the same way**, at the entry and at a
/// corner: `.angle`, `.toward` and `.turn` each name how the leg leaves.
#[test]
fn a_written_direction_is_checked() {
    let entry = |dx: f64, dy: f64| {
        Open.at(p(2.0, 5.0))
            .toward(dx, dy, tol())
            .and_then(|t| t.ellipse_to(head(), tol()))
            .map(|_| ())
            .map_err(|e| e.kind())
    };
    assert_eq!(entry(0.0, 1.0), Ok(()));
    assert_eq!(entry(1.0, 1.0), Err(PathErrorKind::DepartureOffDirection));
    assert_eq!(entry(0.0, -1.0), Err(PathErrorKind::JunctionCusp));
    // From the floor at (2, 5), a right angle up into the head.
    let floor = || {
        Open.at(p(0.0, 5.0))
            .line_to(p(2.0, 5.0), tol())
            .expect("the floor")
    };
    for corner in [
        floor().turn(PI / 2.0, tol()),
        floor().angle(PI / 2.0, tol()),
    ] {
        let lp = corner
            .and_then(|t| t.ellipse_to(head(), tol()))
            .and_then(|t| t.line_to(Start, tol()))
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(lp.loop_.constructed_joints().is_empty());
        unbuilt_pair(&lp.loop_, "a quarter ellipse on its axes");
    }
}

/// From a bound direction too, the leg cannot close on the point it
/// leaves, and it does not leave a fillet's bound arrival.
#[test]
fn the_order_refusals_stand_from_a_bound_direction() {
    let spec = |target| Step::EllipseTo {
        c: O,
        along: Vec2::new(1.0, 0.0),
        factor: 2.0,
        winding: ArcSweep::Ccw,
        target,
    };
    let up = Step::Toward { dx: 0.0, dy: 1.0 };
    let whole = [Step::At(p(2.0, 0.0)), up, spec(Target::Start)];
    let arrival = [
        Step::At(p(-3.0, -3.0)),
        Step::Toward { dx: 1.0, dy: 0.0 },
        Step::Fillet { radius: 0.5 },
        Step::At(p(2.0, 0.0)),
        up,
        spec(Target::Point(p(0.0, 1.0))),
    ];
    for (steps, kind) in [
        (whole.to_vec(), PathErrorKind::DegenerateEllipseChord),
        (arrival.to_vec(), PathErrorKind::ArcLegOnBoundArrival),
    ] {
        let got = replay(&steps, tol()).expect_err("refuses");
        assert!(
            matches!(&got.kind, ReplayErrorKind::Path(e) if e.kind() == kind),
            "{got:?}"
        );
        let forms: Vec<_> = steps.iter().map(Step::form).collect();
        assert!(
            profile::chain_shape(&forms).is_err(),
            "the walk of the shape refuses it too"
        );
    }
}

/// An open fillet takes no ellipse arrival, in words that say so.
#[test]
fn an_open_fillet_takes_no_ellipse() {
    let steps = [
        Step::At(O),
        Step::LineTo(Target::Point(p(4.0, 0.0))),
        Step::Fillet { radius: 0.5 },
        Step::At(p(5.0, 3.0)),
        Step::EllipseTo {
            c: p(5.0, 5.0),
            along: Vec2::new(1.0, 0.0),
            factor: 2.0,
            winding: ArcSweep::Ccw,
            target: Target::Start,
        },
    ];
    let got = replay(&steps, tol()).expect_err("refuses");
    assert_eq!(got.raised_at(), 4);
    assert!(
        got.to_string().contains("no fillet takes an ellipse"),
        "{got}"
    );
}

// ------------------------------------------------------------------
// What can be written
// ------------------------------------------------------------------

/// The half ellipse on its chord, either way round.
#[test]
fn a_half_ellipse_with_its_chord() {
    for winding in [ArcSweep::Ccw, ArcSweep::Cw] {
        let lp = Open
            .at(p(2.0, 0.0))
            .ellipse_to(oval(O, (2.0, 1.0), winding, p(-2.0, 0.0)), tol())
            .and_then(|tip| tip.line_to(Start, tol()))
            .unwrap_or_else(|e| panic!("{winding:?}: {e}"));
        unbuilt_pair(&lp.loop_, "a half ellipse");
    }
}

/// **An ellipse in two halves is a loop of two legs**, each joint
/// declared: the second leaves as the first arrives, and the seam's
/// target declares the other.
#[test]
fn an_ellipse_in_two_halves() {
    let first = || {
        Open.at(p(2.0, 0.0))
            .ellipse_to(oval(O, (2.0, 1.0), ArcSweep::Ccw, p(-2.0, 0.0)), tol())
            .expect("the first half")
    };
    let second = oval(O, (2.0, 1.0), ArcSweep::Ccw, Start.arrives_tangent());
    let bare = first().ellipse_to(second, tol()).expect_err("undeclared");
    assert_eq!(bare.kind(), PathErrorKind::JunctionTurnWithinTolerance);
    let lp = first()
        .tangent()
        .ellipse_to(second, tol())
        .unwrap_or_else(|e| panic!("declared: {e}"));
    assert_eq!(lp.loop_.constructed_joints(), [0, 1]);
    unbuilt_pair(&lp.loop_, "an ellipse in two halves");
}

/// **A vessel's 2:1 head**, tangent to its wall, drawn both ways round:
/// from the pole down, whose wall leaves the arc, and with the wall's top
/// for the seam.
#[test]
fn a_two_to_one_head_draws_either_way() {
    let (c, axes) = (p(0.0, 5.0), (2.0, 1.0));
    let from_the_pole = Open
        .at(p(0.0, 6.0))
        .ellipse_to(oval(c, axes, ArcSweep::Cw, p(2.0, 5.0)), tol())
        .expect("the head")
        .tangent()
        .line(5.0, tol())
        .and_then(|t| t.line_to(O, tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("from the pole: {e}"));
    assert_eq!(from_the_pole.loop_.constructed_joints(), [1]);
    unbuilt_pair(&from_the_pole.loop_, "the head from its pole");

    let seamed_there = Open
        .at(p(2.0, 5.0))
        .ellipse_to(oval(c, axes, ArcSweep::Ccw, p(0.0, 6.0)), tol())
        .and_then(|t| t.line_to(O, tol()))
        .and_then(|t| t.line_to(p(2.0, 0.0), tol()))
        .and_then(|t| t.line_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("seamed at the wall's top: {e}"));
    assert_eq!(seamed_there.loop_.constructed_joints(), [0]);
    unbuilt_pair(&seamed_there.loop_, "the head seamed at its wall");
}

/// The slot with elliptic ends, seamed on a cap's corner and seamed in
/// the middle of a wall: every joint of it is smooth.
#[test]
fn a_slot_with_elliptic_ends() {
    let axes = (2.0, 1.0);
    let (low, high) = (O, p(0.0, 5.0));
    let ends = |c, end| oval(c, axes, ArcSweep::Ccw, end);
    let at_a_corner = Open
        .at(p(-2.0, 0.0))
        .ellipse_to(ends(low, p(2.0, 0.0)), tol())
        .and_then(|t| t.tangent().line(5.0, tol()))
        .and_then(|t| t.tangent().ellipse_to(ends(high, p(-2.0, 5.0)), tol()))
        .and_then(|t| t.continue_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("at a corner: {e}"));
    assert_eq!(at_a_corner.loop_.constructed_joints(), [0, 1, 2, 3]);
    unbuilt_pair(&at_a_corner.loop_, "the slot");
    let on_a_wall = Open
        .at(p(2.0, 2.0))
        .line_to(p(2.0, 5.0), tol())
        .and_then(|t| t.tangent().ellipse_to(ends(high, p(-2.0, 5.0)), tol()))
        .and_then(|t| t.tangent().line(5.0, tol()))
        .and_then(|t| t.tangent().ellipse_to(ends(low, p(2.0, 0.0)), tol()))
        .and_then(|t| t.continue_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("on a wall: {e}"));
    assert_eq!(on_a_wall.loop_.constructed_joints(), [0, 1, 2, 3, 4]);
    unbuilt_pair(&on_a_wall.loop_, "the slot seamed on a wall");
}

/// **A hollow vessel's half section**: two heads outside, two inside, and
/// four smooth joints between walls and heads, two of them into an
/// ellipse arc.
#[test]
fn a_hollow_vessel_with_two_heads() {
    let (low, high) = (O, p(0.0, 5.0));
    let (outer, inner) = ((2.0, 1.0), (1.8, 0.9));
    let lp = Open
        .at(p(0.0, -1.0))
        .ellipse_to(oval(low, outer, ArcSweep::Ccw, p(2.0, 0.0)), tol())
        .and_then(|t| t.tangent().line(5.0, tol()))
        .and_then(|t| {
            t.tangent()
                .ellipse_to(oval(high, outer, ArcSweep::Ccw, p(0.0, 6.0)), tol())
        })
        .and_then(|t| t.line_to(p(0.0, 5.9), tol()))
        .and_then(|t| t.ellipse_to(oval(high, inner, ArcSweep::Cw, p(1.8, 5.0)), tol()))
        .and_then(|t| t.tangent().line(5.0, tol()))
        .and_then(|t| {
            t.tangent()
                .ellipse_to(oval(low, inner, ArcSweep::Cw, p(0.0, -0.9)), tol())
        })
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lp.loop_.constructed_joints(), [1, 2, 5, 6]);
    unbuilt_pair(&lp.loop_, "the hollow vessel");
}

/// A vessel with a head at each end, its half section on the axis: one
/// tangent joint into an ellipse arc.
#[test]
fn a_vessel_with_two_heads() {
    let axes = (2.0, 1.0);
    let lp = Open
        .at(p(2.0, 5.0))
        .ellipse_to(oval(p(0.0, 5.0), axes, ArcSweep::Ccw, p(0.0, 6.0)), tol())
        .and_then(|t| t.line_to(p(0.0, -1.0), tol()))
        .and_then(|t| t.ellipse_to(oval(O, axes, ArcSweep::Ccw, p(2.0, 0.0)), tol()))
        .and_then(|t| t.continue_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lp.loop_.constructed_joints(), [0, 3]);
    unbuilt_pair(&lp.loop_, "two heads");
}

/// **The lily's bud**, whose belly is the globe stretched along the
/// axis: drawn from the disk up and from the tip down.
#[test]
fn the_buds_meridian_draws_both_ways() {
    let (globe, top, mouth) = (0.125, 0.113, 0.095);
    let (lip_r, lip_drop, stretch) = (0.014, 0.22, 1.6);
    let long = globe * stretch;
    // Heights of the belly at the disk's rim and at the pucker.
    let at = |r: f64| long * (1.0 - (r / globe) * (r / globe)).sqrt();
    let c = p(0.0, at(top));
    let (disk, pucker) = (p(top, 0.0), p(mouth, c.y + at(mouth)));
    let tip = p(mouth + lip_r, pucker.y + lip_drop);
    let belly = |winding, end| Stretched {
        c,
        along: Vec2::new(0.0, 1.0),
        factor: stretch,
        winding,
        p: end,
    };
    let up = Open
        .at(O)
        .line_to(disk, tol())
        .and_then(|t| t.ellipse_to(belly(ArcSweep::Ccw, pucker), tol()))
        .and_then(|t| t.line_to(tip, tol()))
        .and_then(|t| t.line_to(p(0.0, tip.y), tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("from the disk: {e}"));
    let down = Open
        .at(p(0.0, tip.y))
        .line_to(tip, tol())
        .and_then(|t| t.line_to(pucker, tol()))
        .and_then(|t| t.ellipse_to(belly(ArcSweep::Cw, disk), tol()))
        .and_then(|t| t.line_to(O, tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("from the tip: {e}"));
    for (lp, k) in [(up.loop_, 1), (down.loop_, 2)] {
        let e = ellipse_of(&lp, k);
        assert!((e.semi_u - long).abs() < 1e-15 && (e.semi_v - globe).abs() < 1e-15);
        assert!(lp.constructed_joints().is_empty());
        unbuilt_pair(&lp, "the bud");
    }
}

/// **`.tangent().fillet(r)` leaves an ellipse arc along its ray**, as it
/// leaves any leg: the run in, the arc and the arrival follow it.
#[test]
fn a_ray_fillet_leaves_an_ellipse_arc() {
    let lp = Open
        .at(p(0.0, 1.0))
        .ellipse_to(oval(O, (2.0, 1.0), ArcSweep::Cw, p(2.0, 0.0)), tol())
        .expect("the arc")
        .tangent()
        .fillet(0.5, tol())
        .and_then(|t| t.toward(-1.0, 0.0, tol()))
        .and_then(|t| t.to(p(0.0, -3.0), tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("{e}"));
    let kinds: String = (lp.loop_.segments().iter())
        .map(|s| match s {
            ConstructedSegment::Line { .. } => 'l',
            ConstructedSegment::Arc { .. } => 'a',
            ConstructedSegment::Ellipse { .. } => 'e',
        })
        .collect();
    assert_eq!(kinds, "elall", "arc, run in, fillet, arrival, close");
    unbuilt_pair(&lp.loop_, "the filleted loop");
}

/// **A tangent arc closing after an ellipse arc continues no circle**:
/// the shape's walk says that the seam is a joint of two carriers, as
/// the values do.
///
/// Red where the walk takes the ellipse arc for a circle's.
#[test]
fn a_tangent_close_on_an_ellipse_is_two_carriers() {
    let steps = [
        Step::At(p(2.0, 0.0)),
        Step::EllipseTo {
            c: O,
            along: Vec2::new(1.0, 0.0),
            factor: 2.0,
            winding: ArcSweep::Ccw,
            target: Target::Point(p(-2.0, 0.0)),
        },
        Step::Tangent,
        Step::TangentArcTo(Target::Start),
    ];
    let circle = [
        steps[0],
        Step::ArcTo(profile::ArcData::Center {
            c: O,
            winding: ArcSweep::Ccw,
            target: Target::Point(p(-2.0, 0.0)),
        }),
        steps[2],
        steps[3],
    ];
    let continues = |steps: &[Step<f64>; 4]| {
        profile::chain_shape(&steps.map(|s| s.form()))
            .expect("the shape closes")
            .continues()
            .into_iter()
            .any(|on| on)
    };
    assert!(!continues(&steps), "an ellipse arc is no circle's");
    assert!(continues(&circle), "a circle's own tangent arc runs on");
}

// ------------------------------------------------------------------
// The lift
// ------------------------------------------------------------------

/// The table of `lp`, lifted and replayed.
fn lifted(lp: &ConstructedLoop<f64>) -> Vec<Step<f64>> {
    let table = lp.clone().into_loop();
    match lift_checked(&table, tol()) {
        LiftOutcome::Lifted { program, .. } => program,
        other => panic!("the loop lifts, got {other:?}"),
    }
}

/// **An ellipse arc lifts to `ellipse_to`**, and the replay is the loop:
/// between sharp corners, left tangent, and entered tangent, at the seam
/// and mid-chain.
#[test]
fn an_ellipse_arc_lifts_to_the_verb() {
    let axes = (2.0, 1.0);
    let c = p(0.0, 5.0);
    let sharp = Open
        .at(p(2.0, 0.0))
        .ellipse_to(oval(O, axes, ArcSweep::Cw, p(-2.0, 0.0)), tol())
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap();
    let left = Open
        .at(p(0.0, 6.0))
        .ellipse_to(oval(c, axes, ArcSweep::Cw, p(2.0, 5.0)), tol())
        .and_then(|t| t.tangent().line(5.0, tol()))
        .and_then(|t| t.line_to(O, tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap();
    for lp in [&sharp.loop_, &left.loop_] {
        let program = lifted(lp);
        assert!(
            program.iter().any(|s| matches!(s, Step::EllipseTo { .. })),
            "{program:?}"
        );
    }
    // The slot, tangent all round, its arcs and walls each in a table's
    // own order.
    let cap = |c, sweep| {
        Segment::Ellipse(geom_core::Ellipse2 {
            centre: c,
            principal: geom_core::UnitVec2::of_angle(0.0),
            semi_u: 2.0,
            semi_v: 1.0,
            sweep,
        })
    };
    let slot = RawLoop::new([
        (p(-2.0, 0.0), cap(O, PI)),
        (p(2.0, 0.0), Segment::Line),
        (p(2.0, 5.0), cap(c, PI)),
        (p(-2.0, 5.0), Segment::Line),
    ]);
    // The head entered from its wall, mid-chain.
    let entered = RawLoop::new([
        (O, Segment::Line),
        (p(2.0, 0.0), Segment::Line),
        (p(2.0, 5.0), cap(c, PI / 2.0)),
        (p(0.0, 6.0), Segment::Line),
    ]);
    for (what, table, smooth) in [("the slot", slot, 1), ("the head", entered, 1)] {
        match lift_checked(&table, tol()) {
            LiftOutcome::Lifted {
                rotation, program, ..
            } => {
                assert_eq!(rotation, 0, "{what}: {program:?}");
                let declared = (program.windows(2))
                    .filter(|w| matches!(w, [Step::Tangent, Step::EllipseTo { .. }]))
                    .count();
                assert_eq!(declared, smooth, "{what}: {program:?}");
            }
            other => panic!("{what} lifts, got {other:?}"),
        }
    }
}

/// **A stored whole ellipse is refused by name**, since no one step draws
/// it, and one stored in two halves lifts as the two.
#[test]
fn a_whole_ellipse_does_not_lift() {
    let whole = |sweep| {
        Segment::Ellipse(geom_core::Ellipse2 {
            centre: O,
            principal: geom_core::UnitVec2::of_angle(0.0),
            semi_u: 2.0,
            semi_v: 1.0,
            sweep,
        })
    };
    let one = RawLoop::new([(p(2.0, 0.0), whole(2.0 * PI))]);
    assert!(matches!(
        lift_checked(&one, tol()),
        LiftOutcome::Refused(LiftRefusal::WholeEllipse)
    ));
    let halves = RawLoop::new([(p(2.0, 0.0), whole(PI)), (p(-2.0, 0.0), whole(PI))]);
    match lift_checked(&halves, tol()) {
        LiftOutcome::Lifted { program, .. } => assert!(matches!(
            program.as_slice(),
            [
                Step::At(_),
                Step::EllipseTo { .. },
                Step::Tangent,
                Step::EllipseTo {
                    target: Target::StartArriving,
                    ..
                }
            ]
        )),
        other => panic!("the halves lift, got {other:?}"),
    }
}

/// A `Center` leg and the leg a stretch by 1 would be, for the reader of
/// the near-circle row: the verb it is sent to draws the arc.
#[test]
fn the_near_circle_recourse_draws() {
    let center = Center {
        c: O,
        winding: ArcSweep::Ccw,
        p: p(0.0, 2.0),
    };
    assert!(Open.at(p(2.0, 0.0)).arc_to(center, tol()).is_ok());
    let gate = Gate::PathStretchRound;
    assert!(gate.kind().lever().contains("`arc_to`"));
}
