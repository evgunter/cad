//! **`ellipse_to`**: the stretched circle's arc from a point tip. What
//! it stores, what it refuses, which loops can be written with it, and
//! what the lift writes back.
//!
//! Each shape drawn here is read to its closed loop, and that loop is a
//! profile ([`validates`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
use geom_core::test_support::RawEnds;
use geom_core::{ArcSweep, Decide, Interval, Point2, Real, Sym, Tol, Vec2};
use profile::lift::{LiftOutcome, lift_checked};
use profile::{
    ArcData, Center, ConstructedLoop, ConstructedProfile, ConstructedSegment, DirectionBoundBy,
    Open, PathError, PathErrorKind, Profile, RawLoop, ReplayErrorKind, Segment, SketchPlane, Start,
    Step, Stretched, Target, replay,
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

/// `lp` is a profile.
fn validates(lp: &ConstructedLoop<f64>, what: &str) {
    let got = ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()]).validate(tol());
    assert!(got.is_ok(), "{what}: {got:?}");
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
        validates(&lp, "a chord arc");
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
    let rows: [(&str, PathError<f64>, PathErrorKind, &[&str]); 10] = [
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
            PathErrorKind::ZeroDirection,
            &["(0, 0)"],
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
            &["at least 0.5 m off it", "never moved"],
        ),
        (
            "centre on the tip",
            with(|s| s.c = p(2.0, 0.0)),
            PathErrorKind::DegenerateArcCenter,
            &["within tolerance of an endpoint", "Recourse: move"],
        ),
        (
            "centre on the end",
            with(|s| s.p = s.c),
            PathErrorKind::DegenerateArcCenter,
            &["within tolerance of an endpoint", "Recourse: move"],
        ),
        (
            "flat",
            with(|s| s.factor = 1e30),
            PathErrorKind::DegenerateStretch,
            &["across its stretch", "nearer 1"],
        ),
        (
            "thin",
            with(|s| (s.along, s.factor) = (Vec2::new(0.0, 1.0), 1e-30)),
            PathErrorKind::DegenerateStretch,
            &["along its stretch", "nearer 1"],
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
        format!("{walked:?}").contains("ClosesOnItsEntry(Ellipse)"),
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
        bare.to_string().contains("continue smoothly (`tangent`)"),
        "{bare}"
    );
    let lp = wall()
        .tangent()
        .ellipse_to(head(), tol())
        .and_then(|t| t.line_to(O, tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("declared: {e}"));
    assert_eq!(lp.loop_.constructed_joints(), [1]);
    validates(&lp.loop_, "the wall, then its head");
}

/// The head turned by `tilt` about the wall's top, from whose vertex it
/// leaves to its pole on `side`: `1` counterclockwise about it.
fn tilted(tilt: f64, side: f64) -> Stretched<f64, Point2<f64>> {
    let u = Vec2::new(tilt.cos(), tilt.sin());
    let c = p(2.0 - 2.0 * u.x, 5.0 - 2.0 * u.y);
    Stretched {
        c,
        along: u,
        factor: 2.0,
        winding: if side > 0.0 {
            ArcSweep::Ccw
        } else {
            ArcSweep::Cw
        },
        p: p(c.x - side * u.y, c.y + side * u.x),
    }
}

/// What a refused departure says: its miss, its arm, and what bound the
/// direction.
fn departure(got: PathError<f64>) -> (f64, f64, DirectionBoundBy) {
    match got {
        PathError::DepartureOffDirection { margin, arm, by } => {
            let read = |q| crate::common::told(q).abs();
            (read(&margin), read(&arm), by)
        }
        other => panic!("{other:?}"),
    }
}

/// **A bound direction checks the leg, and never turns it.** Off the
/// direction it refuses with how far over which arm, and in reverse it
/// says so.
#[test]
fn a_bound_direction_is_checked() {
    let tilt = 0.1_f64;
    let off = wall()
        .tangent()
        .ellipse_to(tilted(tilt, 1.0), tol())
        .expect_err("a turned head");
    // At the end of the long axis the conjugate semi-diameter is the
    // short semi-axis.
    let (margin, arm, by) = departure(off);
    assert!((arm - 1.0).abs() < 1e-12, "{arm:?}");
    assert!((margin - tilt.sin()).abs() < 1e-12, "{margin:?}");
    assert_eq!(by, DirectionBoundBy::Tangent);

    let back = wall()
        .tangent()
        .ellipse_to(tilted(0.0, -1.0), tol())
        .expect_err("reversed");
    assert!(
        matches!(
            back,
            PathError::JunctionCusp {
                bound: Some(DirectionBoundBy::Tangent),
                ..
            }
        ),
        "{back:?}"
    );
    // The headline of an undeclared cusp is not this refusal's.
    assert!(back.story().is_none());
}

/// **A joint has one reading, over the lesser of its legs' arms**: after
/// `.tangent()` the leg is held to the bearing over the wall's arm too, so
/// a turn is either smooth, and draws declared, or a corner, and draws
/// undeclared.
///
/// Red where the departure is read over the leg's own arm: beside a short
/// wall there are turns that then refuse both ways round.
#[test]
fn a_joint_is_smooth_or_a_corner_beside_a_short_wall() {
    let eps = tol().eps();
    for wall in [1e-2, 1.0, 100.0] {
        // The leg's own arm is 1.
        let arm = f64::min(wall, 1.0);
        for (turn, smooth) in [(0.5, true), (0.95, true), (11.0, false), (300.0, false)] {
            let tilt = turn * eps / arm;
            let from = || {
                Open.at(p(2.0, 5.0 - wall))
                    .line_to(p(2.0, 5.0), tol())
                    .expect("the wall")
            };
            let what = format!("wall {wall}, a turn of {turn} eps");
            let close = |tip: profile::PartialPath<
                f64,
                profile::path::HasPos<profile::path::WithIncoming>,
                profile::path::NoAng,
            >| {
                tip.line_to(p(-3.0, 5.0 - wall), tol())
                    .and_then(|t| t.line_to(Start, tol()))
                    .unwrap_or_else(|e| panic!("{what}: {e}"))
                    .loop_
            };
            let bare = from().ellipse_to(tilted(tilt, 1.0), tol());
            let declared = from().tangent().ellipse_to(tilted(tilt, 1.0), tol());
            let lp = if smooth {
                let bare = bare.expect_err("undeclared").kind();
                assert_eq!(bare, PathErrorKind::JunctionTurnWithinTolerance, "{what}");
                close(declared.unwrap_or_else(|e| panic!("{what}: {e}")))
            } else {
                let off = departure(declared.expect_err("no smooth joint"));
                assert!((off.1 - arm).abs() < 1e-6, "{what}: {off:?}");
                close(bare.unwrap_or_else(|e| panic!("{what}: {e}")))
            };
            // Validation has read the joints before it comes to the pairs.
            assert_eq!(lp.constructed_joints().len(), usize::from(smooth));
            validates(&lp, &what);
        }
    }
}

/// **The way out depends on what bound the direction, and each works.**
#[test]
fn the_way_out_of_each_departure_draws() {
    let up = |t: f64| {
        Open.at(p(2.0, 5.0))
            .angle(PI / 2.0 + t, tol())
            .expect("the entry's direction")
    };
    let corner = |t: f64| {
        Open.at(p(0.0, 5.0))
            .line_to(p(2.0, 5.0), tol())
            .expect("the floor")
            .turn(PI / 2.0 + t, tol())
            .expect("the corner")
    };
    let (ahead, back) = (tilted(0.0, 1.0), tilted(0.0, -1.0));
    let (askew, askew_back) = (tilted(0.1, 1.0), tilted(0.1, -1.0));
    let draws = |leg: Result<_, PathError<f64>>, what: &str| {
        leg.map(|_| ()).unwrap_or_else(|e| panic!("{what}: {e}"));
    };
    let says = |leg: Result<_, PathError<f64>>, words: &str| {
        let got = leg.map(|_| ()).expect_err(words).to_string();
        assert!(got.contains(words), "`{words}` in: {got}");
    };

    says(
        wall().tangent().ellipse_to(askew, tol()),
        "leave out \"continue smoothly\" (`tangent`)",
    );
    draws(wall().ellipse_to(askew, tol()), "`.tangent()` left out");
    says(
        wall().cusp().ellipse_to(askew_back, tol()),
        "leave out the cusp (`cusp`)",
    );
    draws(wall().ellipse_to(askew_back, tol()), "`.cusp()` left out");
    says(
        wall().tangent().ellipse_to(back, tol()),
        "declare a cusp (`cusp`) in place of \"continue smoothly\" (`tangent`)",
    );
    draws(wall().cusp().ellipse_to(back, tol()), "a cusp declared");
    says(
        wall().cusp().ellipse_to(ahead, tol()),
        "continue smoothly (`tangent`) in place of the cusp (`cusp`)",
    );
    draws(
        wall().tangent().ellipse_to(ahead, tol()),
        "smooth, declared",
    );

    // The same two ends, the other way round.
    let rewound = Stretched {
        winding: ArcSweep::Ccw,
        ..back
    };
    for (what, reversed) in [
        ("tangent", wall().tangent().ellipse_to(back, tol())),
        ("entry", up(0.0).ellipse_to(back, tol())),
        ("corner", corner(0.0).ellipse_to(back, tol())),
    ] {
        says(reversed, "give the leg the other winding");
        draws(
            match what {
                "tangent" => wall().tangent().ellipse_to(rewound, tol()),
                "entry" => up(0.0).ellipse_to(rewound, tol()),
                _ => corner(0.0).ellipse_to(rewound, tol()),
            },
            what,
        );
    }
    let floor = || Open.at(p(0.0, 5.0)).line_to(p(2.0, 5.0), tol());
    for spec in [askew, back] {
        says(up(0.0).ellipse_to(spec, tol()), "leave the direction out");
        draws(
            Open.at(p(2.0, 5.0)).ellipse_to(spec, tol()),
            "the entry's direction left out",
        );
        says(
            corner(0.0).ellipse_to(spec, tol()),
            "leave the direction out",
        );
        draws(
            floor().and_then(|t| t.ellipse_to(spec, tol())),
            "the corner's left out",
        );
    }
}

/// **A cusp may leave an ellipse arc on a line**: only a straight leg
/// lies back over itself.
#[test]
fn a_cusp_off_an_ellipse_leaves_on_a_line() {
    let lp = Open
        .at(p(0.0, 1.0))
        .ellipse_to(oval(O, (2.0, 1.0), ArcSweep::Cw, p(2.0, 0.0)), tol())
        .expect("the arc")
        .cusp()
        .line(3.0, tol())
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lp.loop_.constructed_joints(), [1]);
}

/// **A leg's joints read its arm at the end that they stand at**: a 2:1
/// quarter's is 1 at the end of its long axis and 2 at the end of its
/// short one, in a joint into it, a joint out of it and a seam on it.
#[test]
fn each_joint_reads_the_arm_at_its_own_end() {
    let lever = |got: PathError<f64>| match got {
        PathError::JunctionTurnWithinTolerance { turn }
        | PathError::SeamTurnWithinTolerance { turn } => crate::common::told(&turn.lever),
        other => panic!("{other:?}"),
    };
    let (c, axes) = (p(0.0, 5.0), (2.0, 1.0));
    let (side, top) = (p(2.0, 5.0), p(0.0, 6.0));
    let quarter = |down: bool| {
        if down {
            Open.at(top)
                .ellipse_to(oval(c, axes, ArcSweep::Cw, side), tol())
        } else {
            Open.at(side)
                .ellipse_to(oval(c, axes, ArcSweep::Ccw, top), tol())
        }
        .expect("the quarter")
    };
    let into = |from: Point2<f64>, at: Point2<f64>, winding, end: Point2<f64>| {
        lever(
            Open.at(from)
                .line_to(at, tol())
                .expect("the leg before")
                .ellipse_to(oval(c, axes, winding, end), tol())
                .expect_err("undeclared"),
        )
    };
    // A turn that is one over the long leg before, and none over the
    // quarter's arm: the joint is read there.
    let askew = 30.0 * tol().eps();
    let seam = |down: bool, before: Point2<f64>| {
        lever(
            quarter(down)
                .line_to(before, tol())
                .and_then(|t| t.line_to(Start, tol()))
                .expect_err("undeclared"),
        )
    };
    for (what, got, want) in [
        (
            "into its side",
            into(p(2.0 + askew, -95.0), side, ArcSweep::Ccw, top),
            1.0,
        ),
        (
            "into its top",
            into(p(-100.0, 6.0 + askew), top, ArcSweep::Cw, side),
            2.0,
        ),
        (
            "out of its side",
            lever(
                quarter(true)
                    .line_to(p(2.0, -9.0), tol())
                    .expect_err("undeclared"),
            ),
            1.0,
        ),
        (
            "out of its top",
            lever(
                quarter(false)
                    .line_to(p(-9.0, 6.0), tol())
                    .expect_err("undeclared"),
            ),
            2.0,
        ),
        ("a seam on its side", seam(false, p(2.0, -9.0)), 1.0),
        ("a seam on its top", seam(true, p(-9.0, 6.0)), 2.0),
    ] {
        assert!((got - want).abs() < 1e-12, "{what}: {got}, not {want}");
    }
}

/// **An ellipse draws or refuses the same from each of its points, and
/// named along either axis**, however thin: what the factor may be is
/// read off the semi-axes, in metres.
#[test]
fn an_ellipse_is_one_from_every_point_and_either_name() {
    let eps = tol().eps();
    for (thin, want) in [
        (1e3 * eps, Ok(())),
        (20.0 * eps, Ok(())),
        (5.0 * eps, Err(PathErrorKind::Escalated)),
        (0.5 * eps, Err(PathErrorKind::DegenerateStretch)),
    ] {
        for (long, name) in [(1.0, "by its short axis"), (1.0, "by its long axis")] {
            let spec = |end| {
                let (along, factor) = if name.contains("short") {
                    (Vec2::new(1.0, 0.0), thin / long)
                } else {
                    (Vec2::new(0.0, 1.0), long / thin)
                };
                Stretched {
                    c: O,
                    along,
                    factor,
                    winding: ArcSweep::Ccw,
                    p: end,
                }
            };
            // From near each vertex and between, to a point well round.
            for from in [0.3, 1.0, PI / 2.0, 2.6] {
                let on = |t: f64| p(thin * t.cos(), long * t.sin());
                let got = Open
                    .at(on(from))
                    .ellipse_to(spec(on(from + 2.0)), tol())
                    .map(|_| ())
                    .map_err(|e| e.kind());
                // A point of a very thin ellipse is on it to a rounding of
                // its long axis.
                assert_eq!(got, want, "{thin:e} thin, {name}, from {from}");
            }
        }
    }
    // A factor is no length: one far under the tolerance is an ellipse
    // where its semi-axes are.
    let thin = Stretched {
        c: O,
        along: Vec2::new(1.0, 0.0),
        factor: 1e-10,
        winding: ArcSweep::Ccw,
        p: p(-1.0, 0.0),
    };
    assert!(Open.at(p(1.0, 0.0)).ellipse_to(thin, tol()).is_ok());
}

/// The distance from `q` to the ellipse `(a, b)` about the origin, by a
/// scan of its quadrant narrowed onto the least.
fn distance((a, b): (f64, f64), q: Point2<f64>) -> f64 {
    let at = |t: f64| p(a * t.cos(), b * t.sin()).distance(p(q.x.abs(), q.y.abs()));
    let (mut lo, mut hi) = (0.0, PI / 2.0);
    for _ in 0..40 {
        let step = (hi - lo) / 64.0;
        let k = (0..=64)
            .min_by(|&i, &j| at(lo + step * f64::from(i)).total_cmp(&at(lo + step * f64::from(j))))
            .expect("a scan");
        let mid = lo + step * f64::from(k);
        (lo, hi) = ((mid - step).max(0.0), (mid + step).min(PI / 2.0));
    }
    at(f64::midpoint(lo, hi))
}

/// **An end is accepted within the band of the ellipse, and the arc lands
/// within it of the end**, however slender and small the ellipse is and
/// wherever on it the end stands.
///
/// Red where the check reads a slope past the sharp end, which takes an
/// end many times the tolerance off, and where the sweep runs to the
/// end's ray from the centre, which lands as far along it as the ellipse
/// is slender.
#[test]
fn an_accepted_end_is_within_the_band() {
    let eps = tol().eps();
    let mut drawn = 0;
    for (a, ratio) in [(1.0, 10.0), (1.0, 1e3), (0.1, 1e2), (0.1, 1e3), (0.01, 1e3)] {
        let b = a / ratio;
        if b < 20.0 * eps {
            continue;
        }
        for k in 0..40 {
            // Close to the sharp end, and out along the flat side.
            let t = 1e-7 * 1.5e7_f64.powf(f64::from(k) / 39.0);
            let (q, n) = (
                on(O, (a, b), t),
                Vec2::new(t.cos() / a, t.sin() / b).normalize(),
            );
            for dir in [n, Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0)] {
                for off in [-2.0, 0.5, 0.95, 1.05, 3.0, 30.0, 300.0] {
                    let end = q + dir.normalize() * (off * eps);
                    let from = p(-a, 0.0);
                    let Ok(tip) = Open
                        .at(from)
                        .ellipse_to(oval(O, (a, b), ArcSweep::Ccw, end), tol())
                    else {
                        continue;
                    };
                    drawn += 1;
                    let what = format!("{a} by {b}, to ({}, {})", end.x, end.y);
                    let far = distance((a, b), end) / eps;
                    assert!(far <= 1.0 + 1e-6, "{what}: accepted {far} eps off");
                    let Ok(lp) = tip
                        .line_to(p(-3.0, -7.0), tol())
                        .and_then(|t| t.line_to(Start, tol()))
                    else {
                        continue;
                    };
                    let lands = ellipse_of(&lp.loop_, 0).landing(from).distance(end) / eps;
                    assert!(lands <= 1.0 + 1e-3, "{what}: lands {lands} eps from it");
                }
            }
        }
    }
    assert!(drawn > 200, "{drawn} drawn");
}

/// **What a refused end is told is never over its distance**, and is it
/// close by outside.
#[test]
fn a_refused_end_is_told_no_more_than_its_distance() {
    for (axes, end) in [
        ((1000.0, 1.0), p(500.0, 0.0)),
        ((1000.0, 1.0), p(999.0, 0.0)),
        ((1000.0, 1.0), p(1000.0, 0.01)),
        ((1000.0, 1.0), p(700.0, 0.3)),
        ((2.0, 1.0), p(1.0, 0.0)),
        ((2.0, 1.0), p(3.0, 0.0)),
        ((2.0, 1.0), p(0.0, 1.01)),
    ] {
        let got = Open
            .at(p(0.0, axes.1))
            .ellipse_to(oval(O, axes, ArcSweep::Cw, end), tol())
            .expect_err("off the ellipse");
        let PathError::StretchEndOffEllipse { ref off, .. } = got else {
            panic!("{got:?}")
        };
        let (told, far) = (crate::common::told(off), distance(axes, end));
        assert!(
            told > 0.0 && told <= far * (1.0 + 1e-9),
            "{end:?}: told {told}, {far} off"
        );
        assert!(got.to_string().contains("at least"), "{got}");
    }
}

/// The sine of the shallower of the angles that `e`'s arc makes with its
/// chord, at its ends `from` and `to`.
fn shallower(e: geom_core::Ellipse2<f64>, from: Point2<f64>, to: Point2<f64>) -> f64 {
    let chord = (to - from).normalize();
    let sine = |v: Point2<f64>| {
        let (phase, u) = (e.phase_at(v).get(), e.principal.get());
        let along = u * (-e.semi_u * phase.y) + Vec2::new(-u.y, u.x) * (e.semi_v * phase.x);
        let along = along.normalize();
        (chord.x * along.y - chord.y * along.x).abs()
    };
    sine(from).min(sine(to))
}

/// **An end that the leg accepts, validation accepts**, from either end
/// of the arc: beside a slender ellipse, the most of the tolerance that
/// the end may stand off is all it stands off when it is read back.
///
/// *Not yet* where the line that closes the loop leaves the arc at so
/// shallow an angle that the two cross past the band of the corner: an end
/// `d` off the arc puts that crossing `d/sin φ` from it, and validation
/// reads it as another meeting
/// (`work/ovoid/an-end-that-ellipse-to-accepts-is-refused-at-a-shallow-corner.md`).
///
/// Red if the arc is swept to a vertex and not to its foot, or placed
/// from a vertex with slack.
#[test]
fn an_accepted_end_is_accepted_by_validation() {
    let eps = tol().eps();
    let mut held = 0;
    for (a, b) in [(2.0, 1.0), (1.0, 0.1), (1.0, 1e-2), (1.0, 1e-3)] {
        for k in 0..60 {
            let t = 1e-3 * 3e3_f64.powf(f64::from(k) / 59.0);
            let n = Vec2::new(t.cos() / a, t.sin() / b).normalize();
            for off in [-0.9, 0.9] {
                let end = on(O, (a, b), t) + n * (off * eps);
                let from = p(0.0, -b);
                let drawn = Open
                    .at(from)
                    .ellipse_to(oval(O, (a, b), ArcSweep::Ccw, end), tol())
                    .and_then(|t| t.line_to(Start, tol()));
                let Ok(lp) = drawn else { continue };
                let e = ellipse_of(&lp.loop_, 0);
                for table in [
                    RawLoop::new([(from, Segment::Ellipse(e)), (end, Segment::Line)]),
                    RawLoop::new([(end, Segment::Ellipse(e.reversed())), (from, Segment::Line)]),
                ] {
                    let got = Profile::new(SketchPlane::xy(), vec![table]).validate(tol());
                    let past = off.abs() / shallower(e, from, end) > 0.99 * tol().k();
                    let another = matches!(
                        got,
                        Err(profile::ProfileError::NonSimple { .. }
                            | profile::ProfileError::MeetingUndecided { .. }
                            | profile::ProfileError::MeetingUnread { .. })
                    );
                    let what = format!("{a} by {b}, at {t}, {off} eps off: {got:?}");
                    assert!(got.is_ok() || (past && another), "{what}");
                    // The refusal's way out, which holds: the corner on the arc.
                    if let Err(refused) = got {
                        let said = refused.to_string();
                        assert!(
                            said.ends_with("put that corner exactly on both curves"),
                            "{said}"
                        );
                        let on = on(O, (a, b), t);
                        let fixed = Open
                            .at(from)
                            .ellipse_to(oval(O, (a, b), ArcSweep::Ccw, on), tol())
                            .and_then(|t| t.line_to(Start, tol()))
                            .expect("an end on the ellipse");
                        validates(&fixed.loop_, &what);
                    }
                    held += 1;
                }
            }
        }
    }
    assert!(held > 600, "{held} held");
}

/// **A stretch direction may have any length but zero**, and the ellipse
/// is the one that its unit names.
#[test]
fn a_stretch_direction_is_read_by_its_ratio() {
    let drawn = |along| {
        let u = Vec2::new(0.6, 0.8);
        let spec = Stretched {
            c: O,
            along,
            factor: 2.0,
            winding: ArcSweep::Ccw,
            p: Point2::new(-u.y, u.x),
        };
        let lp = Open
            .at(Point2::new(2.0 * u.x, 2.0 * u.y))
            .ellipse_to(spec, tol())
            .and_then(|t| t.line_to(Start, tol()))
            .expect("a quarter of the ellipse, and its chord");
        ellipse_of(&lp.loop_, 0)
    };
    let unit = drawn(Vec2::new(0.6, 0.8));
    for along in [(3.0, 4.0), (3e-3, 4e-3), (3e6, 4e6)] {
        let got = drawn(Vec2::new(along.0, along.1));
        let turned = got.principal.get() - unit.principal.get();
        assert!(turned.norm() < 1e-15, "{along:?}: {got:?}");
        assert!((got.semi_u - 2.0).abs() < 1e-14, "{along:?}: {got:?}");
        assert!((got.semi_v - 1.0).abs() < 1e-14, "{along:?}: {got:?}");
    }
}

/// **A stored ellipse whose start stands off it is not what the lift
/// writes**, which is the ellipse through that start, however near its
/// end comes back to its start: the lift says so and does not call the two
/// equal.
///
/// Red if the lift compares the arc's end alone, which shows its size only
/// in proportion to the chord.
#[test]
fn a_start_off_its_ellipse_is_no_lift() {
    let eps = tol().eps();
    // The lift reads a metre to 1e-12.
    if 0.5 * eps < 2e-12 {
        return;
    }
    for (semi_u, semi_v) in [(0.01, 1.0), (0.1, 1.0), (1.0, 2.0), (2.0, 1.0)] {
        for gap in [1e-1, 1e-3, 1e-5, 1e2 * eps] {
            let e = geom_core::Ellipse2 {
                centre: O,
                principal: geom_core::UnitVec2::exact_x(),
                semi_u,
                semi_v,
                sweep: 2.0 * PI - gap / f64::max(semi_u, semi_v),
            };
            let end = e.on_phase(geom_core::UnitVec2::of_angle(e.sweep));
            for off in [0.5, 0.9] {
                let start = p(semi_u + off * eps, 0.0);
                let table = RawLoop::new([(start, Segment::Ellipse(e)), (end, Segment::Line)]);
                let got = lift_checked(&table, tol());
                assert!(
                    !matches!(got, LiftOutcome::Lifted { .. }),
                    "{semi_u} by {semi_v}, {gap} short, {off} eps off: {got:?}"
                );
            }
        }
    }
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
        validates(&lp.loop_, "a quarter ellipse on its axes");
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
        Step::Tangent,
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
    assert_eq!(got.raised_at(), 5);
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
        validates(&lp.loop_, "a half ellipse");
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
    validates(&lp.loop_, "an ellipse in two halves");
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
    validates(&from_the_pole.loop_, "the head from its pole");

    let seamed_there = Open
        .at(p(2.0, 5.0))
        .ellipse_to(oval(c, axes, ArcSweep::Ccw, p(0.0, 6.0)), tol())
        .and_then(|t| t.line_to(O, tol()))
        .and_then(|t| t.line_to(p(2.0, 0.0), tol()))
        .and_then(|t| t.line_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("seamed at the wall's top: {e}"));
    assert_eq!(seamed_there.loop_.constructed_joints(), [0]);
    validates(&seamed_there.loop_, "the head seamed at its wall");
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
        .and_then(|t| t.tangent().line_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("at a corner: {e}"));
    assert_eq!(at_a_corner.loop_.constructed_joints(), [0, 1, 2, 3]);
    validates(&at_a_corner.loop_, "the slot");
    let on_a_wall = Open
        .at(p(2.0, 2.0))
        .line_to(p(2.0, 5.0), tol())
        .and_then(|t| t.tangent().ellipse_to(ends(high, p(-2.0, 5.0)), tol()))
        .and_then(|t| t.tangent().line(5.0, tol()))
        .and_then(|t| t.tangent().ellipse_to(ends(low, p(2.0, 0.0)), tol()))
        .and_then(|t| t.tangent().line_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("on a wall: {e}"));
    assert_eq!(on_a_wall.loop_.constructed_joints(), [0, 1, 2, 3, 4]);
    validates(&on_a_wall.loop_, "the slot seamed on a wall");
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
    validates(&lp.loop_, "the hollow vessel");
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
        .and_then(|t| t.tangent().line_to(Start.arrives_tangent(), tol()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lp.loop_.constructed_joints(), [0, 3]);
    validates(&lp.loop_, "two heads");
}

/// **The lily's meridians**, whose belly is the globe stretched along the
/// axis: the bud's, from the disk to the lip, and the open lantern's, whose
/// neck is a cone between the disk and the belly. Each is drawn up from the
/// axis and down from the lip, and is a profile either way.
#[test]
fn the_lilys_meridians_draw_both_ways() {
    let stretch = 1.6;
    for (what, [globe, top, mouth, lip_r, lip_drop], neck) in [
        ("the bud", [0.125, 0.113, 0.095, 0.014, 0.22], None),
        (
            "the lantern",
            [0.44, 0.40, 0.36, 0.09, 0.16],
            Some((0.052, 70.0_f64)),
        ),
    ] {
        let long = globe * stretch;
        // The belly's radius at a height of the unstretched globe, and that
        // height stretched.
        let at = |h: f64| ((globe * globe - h * h).sqrt(), h * stretch);
        let ((r_top, below), (r_mouth, above)) = (at(top), at(mouth));
        let shoulder = neck.map_or(0.0, |(r, deg)| (r_top - r) / deg.to_radians().tan());
        let c = p(0.0, shoulder + below);
        let (rim, pucker) = (p(r_top, shoulder), p(r_mouth, c.y + above));
        let tip = p(lip_r, pucker.y + lip_drop);
        let belly = |winding, end| Stretched {
            c,
            along: Vec2::new(0.0, 1.0),
            factor: stretch,
            winding,
            p: end,
        };
        let disk = neck.map(|(r, _)| p(r, 0.0));
        let up = Open.at(O);
        let up = match disk {
            Some(disk) => up.line_to(disk, tol()).and_then(|t| t.line_to(rim, tol())),
            None => up.line_to(rim, tol()),
        }
        .and_then(|t| t.ellipse_to(belly(ArcSweep::Ccw, pucker), tol()))
        .and_then(|t| t.line_to(tip, tol()))
        .and_then(|t| t.line_to(p(0.0, tip.y), tol()))
        .and_then(|t| t.line_to(Start, tol()))
        .unwrap_or_else(|e| panic!("{what}, up: {e}"));
        let down = Open
            .at(p(0.0, tip.y))
            .line_to(tip, tol())
            .and_then(|t| t.line_to(pucker, tol()))
            .and_then(|t| t.ellipse_to(belly(ArcSweep::Cw, rim), tol()))
            .and_then(|t| match disk {
                Some(disk) => t.line_to(disk, tol()),
                None => Ok(t),
            })
            .and_then(|t| t.line_to(O, tol()))
            .and_then(|t| t.line_to(Start, tol()))
            .unwrap_or_else(|e| panic!("{what}, down: {e}"));
        let from_the_axis = 1 + usize::from(disk.is_some());
        for (lp, k) in [(up.loop_, from_the_axis), (down.loop_, 2)] {
            let e = ellipse_of(&lp, k);
            assert!((e.semi_u - long).abs() < 1e-15 && (e.semi_v - globe).abs() < 1e-15);
            assert!(lp.constructed_joints().is_empty());
            validates(&lp, what);
        }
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
    validates(&lp.loop_, "the filleted loop");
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
        Step::ArcTo(ArcData::End {
            target: Target::Start,
        }),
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

/// **A whole ellipse stored in two halves lifts as the two.** One stored
/// in one turn is `ellipse`'s (`whole_ellipse.rs`).
#[test]
fn a_whole_ellipse_in_two_halves_lifts_as_the_two() {
    let arc = |sweep| {
        Segment::Ellipse(geom_core::Ellipse2 {
            centre: O,
            principal: geom_core::UnitVec2::of_angle(0.0),
            semi_u: 2.0,
            semi_v: 1.0,
            sweep,
        })
    };
    let halves = RawLoop::new([(p(2.0, 0.0), arc(PI)), (p(-2.0, 0.0), arc(PI))]);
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

/// **A stretch too near 1 sends its reader to `arc_to`, which draws the
/// leg**: the same centre, winding and ends, with the stretch left out.
#[test]
fn the_near_circle_recourse_draws() {
    let near = oval(O, (2.0, 2.0), ArcSweep::Ccw, p(0.0, 2.0));
    let got = Open
        .at(p(2.0, 0.0))
        .ellipse_to(near, tol())
        .expect_err("a circle");
    assert_eq!(got.kind(), PathErrorKind::StretchNearCircle);
    assert!(got.to_string().contains("`arc_to`"), "{got}");
    let Stretched {
        c, winding, p: end, ..
    } = near;
    let arc = Center { c, winding, p: end };
    assert!(Open.at(p(2.0, 0.0)).arc_to(arc, tol()).is_ok());
}

/// **A loop far from the origin lifts, drawn either way round**: what
/// undoing its stretch makes of the rounding of its vertices is no defect
/// of the lift.
#[test]
fn a_far_ellipse_lifts_either_way_round() {
    let mut lifted = 0;
    for far in [10.0, 100.0, 1000.0] {
        for factor in [0.01, 0.1, 0.5, 2.0, 100.0] {
            for k in 0..60 {
                let k = f64::from(k);
                let c = p(far * (1.3 * k).sin(), far * (2.1 * k).cos());
                let (turn, from) = (0.37 * k, 0.91 * k);
                let u = Vec2::new(turn.cos(), turn.sin());
                let at = |t: f64| {
                    let (x, y) = (factor * t.cos(), t.sin());
                    p(c.x + x * u.x - y * u.y, c.y + x * u.y + y * u.x)
                };
                let spec = Stretched {
                    c,
                    along: u,
                    factor,
                    winding: ArcSweep::Ccw,
                    p: at(from + 2.0),
                };
                let Ok(lp) = Open
                    .at(at(from))
                    .ellipse_to(spec, tol())
                    .and_then(|t| t.line_to(Start, tol()))
                else {
                    continue;
                };
                let e = ellipse_of(&lp.loop_, 0);
                let there =
                    RawLoop::new([(at(from), Segment::Ellipse(e)), (spec.p, Segment::Line)]);
                let back = RawLoop::new([
                    (spec.p, Segment::Ellipse(e.reversed())),
                    (at(from), Segment::Line),
                ]);
                for table in [there, back] {
                    let got = lift_checked(&table, tol());
                    assert!(
                        !matches!(got, LiftOutcome::Mismatch { .. }),
                        "{far} m out by {factor}: {got:?}"
                    );
                    // At the finest tolerance the farthest loops are past
                    // what their vertices resolve, and refuse.
                    lifted += usize::from(matches!(got, LiftOutcome::Lifted { .. }));
                }
            }
        }
    }
    assert!(lifted > 800, "{lifted} lifted");
}
