//! **An ellipse arc as a profile segment** (`Segment::Ellipse`): a table
//! holds one, validate checks each fact of its redundant form once, and
//! what the kernel does not read yet refuses as unbuilt: whether a loop
//! lies inside one that holds an ellipse arc.
//!
//! An arc's own facts are read ahead of its shape and of its loop's
//! pairs, so its refusals are its own. A flat one is a line.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Arc2, ArcSweep, Decide, Dual, Ellipse2, Interval, Point2, Real, Sym, Tol, UnitVec2, Vec2,
};
use profile::{
    ContactKind, EllipseCheck, EscalationSite, Gate, LoopRole, Profile, ProfileError, ProfileLoop,
    RawLoop, Segment, SegmentKind, SegmentRef, SketchPlane, ValidatedProfile,
};

/// A 2:1 ellipse off the origin, its principal axis turned by 0.3.
fn oval(sweep: f64) -> Ellipse2<f64> {
    Ellipse2 {
        centre: Point2::new(0.25, -0.5),
        principal: UnitVec2::of_angle(0.3),
        semi_u: 2.0,
        semi_v: 1.0,
        sweep,
    }
}

/// `ellipse` as a chord arc from anomaly `from` to anomaly `from +
/// extent`, closed by a line.
fn chorded(ellipse: Ellipse2<f64>, from: f64, extent: f64) -> ProfileLoop<f64> {
    RawLoop::new([
        (
            ellipse.on_phase(UnitVec2::of_angle(from)),
            Segment::Ellipse(ellipse),
        ),
        (
            ellipse.on_phase(UnitVec2::of_angle(from + extent)),
            Segment::Line,
        ),
    ])
}

/// The sine of the shallower of the angles that `ellipse`'s arc from anomaly
/// `from` makes with its chord, at its ends.
fn shallower(ellipse: Ellipse2<f64>, from: f64) -> f64 {
    let ends = [from, from + ellipse.sweep];
    let [a, b] = ends.map(|t| ellipse.on_phase(UnitVec2::of_angle(t)));
    let (chord, u) = ((b - a).normalize(), ellipse.principal.get());
    let sine = |t: f64| {
        let along = u * (-ellipse.semi_u * t.sin())
            + geom_core::Vec2::new(-u.y, u.x) * (ellipse.semi_v * t.cos());
        let along = along.normalize();
        (chord.x * along.y - chord.y * along.x).abs()
    };
    sine(ends[0]).min(sine(ends[1]))
}

/// How far `ellipse`'s arc from anomaly `from` stands off its chord, at the
/// arc's middle.
fn bow(ellipse: Ellipse2<f64>, from: f64) -> f64 {
    let at = |s: f64| ellipse.on_phase(UnitVec2::of_angle(from + s * ellipse.sweep));
    let (a, chord) = (at(0.0), at(1.0) - at(0.0));
    let off = at(0.5) - a;
    (chord.x * off.y - chord.y * off.x).abs() / chord.norm()
}

/// `ellipse` as the one segment of a loop, its vertex at anomaly `from`.
fn whole(ellipse: Ellipse2<f64>, from: f64) -> ProfileLoop<f64> {
    RawLoop::new([(
        ellipse.on_phase(UnitVec2::of_angle(from)),
        Segment::Ellipse(ellipse),
    )])
}

fn holds_ellipse(vp: &ValidatedProfile<f64>) -> bool {
    vp.loops()[0]
        .segments()
        .iter()
        .any(|s| matches!(s.kind, SegmentKind::Ellipse { .. }))
}

fn square(centre: (f64, f64), h: f64) -> ProfileLoop<f64> {
    RawLoop::polygon(
        [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| Point2::new(centre.0 + x, centre.1 + y)),
    )
}

fn validate<T: geom::StoresFoot>(
    loops: Vec<ProfileLoop<T>>,
) -> Result<ValidatedProfile<T>, ProfileError> {
    Profile::new(SketchPlane::<T>::xy(), loops).validate(Tol::witness())
}

/// The first segment of the first loop.
const AT: SegmentRef = SegmentRef {
    loop_index: 0,
    segment_index: 0,
};

fn inconsistent(check: EllipseCheck) -> Option<ProfileError> {
    Some(ProfileError::InconsistentEllipse { at: AT, check })
}

/// The gate a refusal at the first segment escalated on.
fn escalated_on<T: core::fmt::Debug>(got: Result<T, ProfileError>) -> Gate {
    match got {
        Err(ProfileError::Escalated {
            site: EscalationSite::Segment(AT),
            gate,
            ..
        }) => gate,
        other => panic!("an escalation at the first segment, got {other:?}"),
    }
}

/// `f` inside a symbolic session, as the driver runs a leaf.
fn in_session<R>(f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), f).0
}

/// **A whole ellipse is a loop**, from any vertex and in either sense:
/// the outer runs counterclockwise, its carrier is the stored one bit
/// for bit, and its recorded phases are its vertex's own.
#[test]
fn a_whole_ellipse_validates_with_its_carrier_verbatim() {
    for sweep in [TAU, -TAU] {
        for from in [0.0, 0.7, FRAC_PI_2, 4.0] {
            let given = oval(sweep);
            let vp = validate(vec![whole(given, from)])
                .unwrap_or_else(|e| panic!("sweep {sweep}, from {from}: {e}"));
            let out = &vp.loops()[0];
            assert_eq!(out.role(), LoopRole::Outer);
            let [seg] = out.segments() else {
                panic!("one segment, got {}", out.segments().len());
            };
            let SegmentKind::Ellipse {
                ellipse,
                turn,
                phases,
            } = seg.kind
            else {
                panic!("an ellipse arc, got {:?}", seg.kind);
            };
            assert_eq!(turn, ArcSweep::Ccw, "an outer runs counterclockwise");
            let want = Ellipse2 {
                sweep: TAU,
                ..given
            };
            assert_eq!(format!("{ellipse:?}"), format!("{want:?}"));
            for phase in phases {
                let miss = (phase.get() - Vec2::new(from.cos(), from.sin())).norm();
                assert!(miss < 1e-14, "from {from}: {phase:?} is {miss:e} off");
            }
        }
    }
}

/// The same loop at every lane scalar: `Interval`, `Dual`, and `Sym`
/// over a box of the long semi-axis that keeps clear of the short one.
#[test]
fn a_whole_ellipse_validates_at_every_lane() {
    let table = whole(oval(TAU), 0.0);
    let at_i = validate(vec![table.fixture_at(Interval::from_f64)]);
    assert!(at_i.is_ok(), "Interval: {:?}", at_i.err());
    let at_d = validate(vec![table.fixture_at(|c| Dual::new(c, 1.0))]);
    assert!(at_d.is_ok(), "Dual: {:?}", at_d.err());
    in_session(|| {
        for long in [(1.75, 2.25), (1.5, 6.0)] {
            let at_s = validate(vec![boxed(Some(long), 1.0)]);
            assert!(at_s.is_ok(), "Sym<Interval> {long:?}: {:?}", at_s.err());
        }
    });
}

type Lane = Sym<Interval>;

/// The whole ellipse about the origin along x, its vertex at its long
/// end: `semi_u` the parameter over `long`, or the short semi-axis's own
/// value where that is `None`.
fn boxed(long: Option<(f64, f64)>, short: f64) -> ProfileLoop<Lane> {
    let param = |name: &str, (lo, hi): (f64, f64)| {
        Lane::param(
            ParamSymbol::new(test_utils::symbol_id(name)),
            Interval::from_bounds(lo, hi),
        )
    };
    let semi_v = param("ellipse short", (short - 0.25, short + 0.25));
    let semi_u = long.map_or(semi_v, |over| param("ellipse long", over));
    let zero = Lane::zero();
    RawLoop::new([(
        Point2::new(semi_u, zero),
        Segment::Ellipse(Ellipse2 {
            centre: Point2::new(zero, zero),
            principal: UnitVec2::exact_x(),
            semi_u,
            semi_v,
            sweep: Lane::tau(),
        }),
    )])
}

/// **Semi-axes the band cannot tell apart are a circle's**, refused
/// ahead of every other reading and sent to `arc_to`: within ε, equal,
/// and equal as forms over a box of their one value. Past the band an
/// ellipse is an ellipse, however round.
#[test]
fn semi_axes_within_the_band_refuse_and_name_arc_to() {
    let eps = Tol::witness().eps();
    let near = |gap: f64, turned: bool| {
        let (semi_u, semi_v) = if turned {
            (1.0, 1.0 + gap)
        } else {
            (1.0 + gap, 1.0)
        };
        validate(vec![whole(
            Ellipse2 {
                semi_u,
                semi_v,
                ..oval(TAU)
            },
            0.0,
        )])
    };
    for turned in [false, true] {
        for gap in [0.0, 0.5 * eps] {
            let got = near(gap, turned);
            let Err(refused @ ProfileError::EllipseNearCircle { at: AT, .. }) = &got else {
                panic!("gap {gap:e}, turned {turned}: {got:?}");
            };
            let said = refused.to_string();
            assert!(said.contains("write an arc (`arc_to`)"), "{said}");
        }
        let k = Tol::witness().k();
        let got = near(0.5 * (1.0 + k) * eps, turned);
        assert_eq!(escalated_on(got), Gate::EllipseSemiAxesApart);
        let got = near(4.0 * k * eps, turned);
        assert!(got.is_ok(), "turned {turned}: {:?}", got.err());
    }
    in_session(|| {
        let got = validate(vec![boxed(None, 1.0)]);
        assert!(
            matches!(got, Err(ProfileError::EllipseNearCircle { at: AT, .. })),
            "one form for both semi-axes: {:?}",
            got.map(|_| ())
        );
    });
}

/// A box of semi-axes that holds an equal pair is undecided, at each
/// enclosure lane: it holds a circle and it holds ellipses.
#[test]
fn a_box_that_holds_a_circle_escalates() {
    let table = whole(
        Ellipse2 {
            semi_u: 1.0,
            ..oval(TAU)
        },
        FRAC_PI_2,
    );
    // The long semi-axis alone is widened: it is the one stored value
    // equal to 1.0 that the start, at the short end, does not lie on.
    let wide = table.fixture_at(Interval::from_f64);
    let Segment::Ellipse(ellipse) = wide.segments()[0] else {
        panic!("an ellipse arc");
    };
    let wide = RawLoop::new([(
        wide.vertices()[0],
        Segment::Ellipse(Ellipse2 {
            semi_u: Interval::from_bounds(0.75, 1.5),
            ..ellipse
        }),
    )]);
    assert_eq!(
        escalated_on(validate(vec![wide])),
        Gate::EllipseSemiAxesApart
    );
    in_session(|| {
        assert_eq!(
            escalated_on(validate(vec![boxed(Some((0.8, 1.5)), 1.0)])),
            Gate::EllipseSemiAxesApart
        );
    });
}

/// **Each consistency condition refuses under its own name**: a
/// semi-axis that is not positive, a start off the carrier, a sweep that
/// does not land, a sweep past a turn, a full turn between two vertices,
/// and a one-vertex arc that is no full turn.
#[test]
fn each_inconsistent_fact_refuses_under_its_own_check() {
    let refused = |lp| validate(vec![lp]).map(|_| ()).err();
    for (semi_u, semi_v) in [(-2.0, 1.0), (2.0, 0.0), (0.0, 1.0), (2.0, -1.0)] {
        let flat = Ellipse2 {
            semi_u,
            semi_v,
            ..oval(TAU)
        };
        let lp = RawLoop::new([(Point2::new(2.0, 0.0), Segment::Ellipse(flat))]);
        assert_eq!(
            refused(lp),
            inconsistent(EllipseCheck::SemiAxis),
            "semi-axes {semi_u}, {semi_v}"
        );
    }

    let moved = |lp: &ProfileLoop<f64>, k: usize, by: Vec2<f64>| {
        let table: Vec<_> = (lp.vertices().iter().zip(lp.segments()).enumerate())
            .map(|(i, (&v, &s))| (if i == k { v + by } else { v }, s))
            .collect();
        RawLoop::new(table)
    };
    let arc = chorded(oval(1.5), 0.2, 1.5);
    let off = Vec2::new(1e-3, 1e-3);
    assert_eq!(
        refused(moved(&arc, 0, off)),
        inconsistent(EllipseCheck::OnCarrier)
    );
    assert_eq!(
        refused(moved(&arc, 1, off)),
        inconsistent(EllipseCheck::OnCarrier)
    );
    assert_eq!(
        refused(chorded(oval(1.5), 0.2, 1.4)),
        inconsistent(EllipseCheck::Landing),
        "an end on the carrier that the sweep does not reach"
    );
    assert_eq!(
        refused(chorded(oval(1.5 + TAU), 0.2, 1.5)),
        inconsistent(EllipseCheck::SweepRange),
        "a turn too many lands, and is out of range"
    );
    assert_eq!(
        refused(chorded(oval(TAU), 0.2, 1.5)),
        inconsistent(EllipseCheck::SweepRange),
        "a full turn between two vertices"
    );
    assert_eq!(
        refused(whole(oval(2.0 * TAU), 0.0)),
        inconsistent(EllipseCheck::SweepRange),
        "two turns at one vertex"
    );
    assert_eq!(
        refused(whole(oval(PI), 0.0)),
        inconsistent(EllipseCheck::SweepRange),
        "a half turn at one vertex"
    );
    assert_eq!(
        refused(whole(oval(1e-15), 0.0)),
        inconsistent(EllipseCheck::SweepRange),
        "no turn at all"
    );
}

/// A start off a slender ellipse is read in metres at either end: the
/// same offset refuses at the sharp end and at the flat one, though the
/// ellipse's level function is a hundred times steeper across the flat.
#[test]
fn a_start_off_a_slender_ellipse_is_read_in_metres_at_either_end() {
    let slender = Ellipse2 {
        centre: Point2::new(0.0, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0,
        semi_v: 0.01,
        sweep: TAU,
    };
    let eps = Tol::witness().eps();
    let k = Tol::witness().k();
    let start = |p| validate(vec![RawLoop::new([(p, Segment::Ellipse(slender))])]).map(|_| ());
    for (end, out) in [
        (Point2::new(1.0, 0.0), Vec2::new(1.0, 0.0)),
        (Point2::new(0.0, 0.01), Vec2::new(0.0, 1.0)),
    ] {
        assert_eq!(start(end + out * (0.25 * eps)), Ok(()), "{out:?}, within ε");
        assert_eq!(
            start(end + out * (4.0 * k * eps)).err(),
            inconsistent(EllipseCheck::OnCarrier),
            "{out:?}, past the band"
        );
    }
}

/// `table` at `T`, its principal direction along x and so exact.
fn along_x_at<T: Decide>(table: &ProfileLoop<f64>, f: impl Fn(f64) -> T) -> ProfileLoop<T> {
    RawLoop::new(
        (table.vertices().iter().zip(table.segments())).map(|(v, s)| {
            let segment = match s {
                Segment::Line => Segment::Line,
                Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 {
                    centre: e.centre.map(&f),
                    principal: UnitVec2::exact_x(),
                    semi_u: f(e.semi_u),
                    semi_v: f(e.semi_v),
                    sweep: f(e.sweep),
                }),
                Segment::Arc(_) => panic!("no arc here"),
            };
            (v.map(&f), segment)
        }),
    )
}

/// The ellipse about `(x, 0)`, its principal along x.
fn along_x(x: f64, (semi_u, semi_v): (f64, f64), sweep: f64) -> Ellipse2<f64> {
    Ellipse2 {
        centre: Point2::new(x, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u,
        semi_v,
        sweep,
    }
}

/// **A sweep too short to bow does not excuse the vertices**: an arc flat
/// to the band whose end stands metres from where it lands, whose start is
/// off the carrier, or whose whole ellipse is elsewhere refuses for that,
/// at each lane. Read flat first, it is a line between any two points.
#[test]
fn a_flat_arc_is_held_to_its_vertices_before_it_is_a_line() {
    let eps = Tol::witness().eps();
    // Past the sweep-length gate, and a bow of `sweep²/8` within ε.
    let short = eps.sqrt();
    let corner = |a: (f64, f64), ellipse| {
        RawLoop::new([
            (Point2::new(a.0, a.1), Segment::Ellipse(ellipse)),
            (Point2::new(0.0, 5.0), Segment::Line),
            (Point2::new(-5.0, 0.0), Segment::Line),
        ])
    };
    let near = along_x(0.0, (1.0, 0.5), short);
    for (name, table) in [
        ("the end far from the landing", corner((1.0, 0.0), near)),
        ("the start off it too", corner((2.0, 0.0), near)),
        (
            "the ellipse elsewhere",
            corner((1.0, 0.0), along_x(100.0, (1.0, 0.5), short)),
        ),
    ] {
        let want = inconsistent(EllipseCheck::OnCarrier);
        let got = validate(vec![along_x_at(&table, |x| x)]).err();
        assert_eq!(got, want, "{name}, f64");
        let got = validate(vec![along_x_at(&table, Interval::from_f64)]).err();
        assert_eq!(got, want, "{name}, Interval");
        in_session(|| {
            let got = validate(vec![along_x_at(&table, Lane::from_f64)]).err();
            assert_eq!(got, want, "{name}, Sym<Interval>");
        });
    }
    // Both vertices on the carrier, and the sweep nowhere near the second.
    let table = RawLoop::new([
        (Point2::new(1.0, 0.0), Segment::Ellipse(near)),
        (Point2::new(0.0, 0.5), Segment::Line),
        (Point2::new(-5.0, 0.0), Segment::Line),
    ]);
    let got = validate(vec![table]).err();
    assert_eq!(got, inconsistent(EllipseCheck::Landing));
}

/// **An arc and its reverse get one verdict, and each end is held to the
/// carrier in metres**, whatever the aspect. A start just within ε at the
/// flat end, carried by its level and not its distance, would put the end
/// that many times farther off at the sharp one.
#[test]
fn an_arc_and_its_reverse_get_one_verdict() {
    let eps = Tol::witness().eps();
    for aspect in [10.0, 1e2, 1e3, 1e4] {
        let v = 1.0 / aspect;
        let arc = along_x(0.0, (1.0, v), -FRAC_PI_2);
        let both = |a: Point2<f64>, b: Point2<f64>| {
            let third = (Point2::new(0.0, -3.0), Segment::Line);
            [
                vec![(a, Segment::Ellipse(arc)), (b, Segment::Line), third],
                vec![
                    (b, Segment::Ellipse(arc.reversed())),
                    (a, Segment::Line),
                    third,
                ],
            ]
            .map(|table| validate(vec![RawLoop::new(table)]).map(|_| ()))
        };
        let a = Point2::new(0.0, v + 0.9 * eps);
        // Where the level would carry it, `0.9·aspect·ε` past the tip.
        let level = Point2::new(1.0 + 0.9 * eps * aspect, 0.0);
        if aspect > 1e2 {
            for got in both(a, level) {
                assert_eq!(got.err(), inconsistent(EllipseCheck::OnCarrier), "{aspect}");
            }
        }
        for b in [Point2::new(1.0, 0.0), Point2::new(1.0 + 0.4 * eps, 0.0)] {
            for got in both(a, b) {
                assert_eq!(got, Ok(()), "{aspect}, {b:?}: both ends are within ε");
            }
        }
        // Beside the tip by what the start is above the flat: on the
        // carrier, and there an anomaly that the way back takes farther.
        let [ahead, back] = both(a, arc.landing(a)).map(|got| format!("{got:?}"));
        assert_eq!(
            ahead.contains("Escalated"),
            back.contains("Escalated"),
            "{aspect}: {ahead}, {back}"
        );
        assert_eq!(
            ahead == "Ok(())",
            back == "Ok(())",
            "{aspect}: {ahead}, {back}"
        );
    }
}

/// A vertex past a needle's tip and a hair to its side is not read as on
/// it, though the level function's slope there says so.
#[test]
fn a_vertex_past_a_needles_tip_is_not_read_as_on_it() {
    let eps = Tol::witness().eps();
    let b = 1e-3 * eps.sqrt();
    let past = 300.0 * eps;
    let vertex = Point2::new(1.0 + past, b * (2.0 * past).sqrt());
    let needle = Segment::Ellipse(along_x(0.0, (1.0, b), TAU));
    let got = validate(vec![RawLoop::new([(vertex, needle)])]).err();
    // At the tightest row the needle itself is thinner than the band.
    assert!(got.is_some(), "a vertex 300 ε off its needle");
    if b > 1e2 * eps {
        assert!(
            matches!(got, Some(ProfileError::Escalated { gate, .. }) if gate == Gate::EllipseEndsStraddle),
            "{got:?}"
        );
    }
}

/// **A vertex within ε of a needle is never called off it**, beside its
/// tip too, where its foot is read many times its distance away. It is on
/// the needle or undecided.
#[test]
fn a_vertex_beside_a_needles_tip_is_never_called_off_it() {
    let eps = Tol::witness().eps();
    for b in [0.3, 0.1, 0.03, 0.01].map(|k| k * eps.sqrt()) {
        for beside in [0.1, 0.5, 0.9] {
            let needle = Segment::Ellipse(along_x(0.0, (1.0, b), TAU));
            let vertex = Point2::new(1.0, beside * eps);
            let got = validate(vec![RawLoop::new([(vertex, needle)])]).map(|_| ());
            assert!(
                matches!(got, Ok(()) | Err(ProfileError::Escalated { .. })),
                "{b:e}, {beside}: {got:?}"
            );
        }
    }
}

/// **A sound arc is never called inconsistent**, however slender and
/// however far out: where rounding is past the band it is said to be
/// unresolved, or escalates. A seeded sweep of aspects to 1.5e6 and
/// centres to 1e6 m, a half of its arcs from about a tip.
#[test]
fn a_sound_arc_is_never_called_inconsistent() {
    let mut rng = test_utils::fuzz::start("profile::a_sound_ellipse_arc");
    let (mut read, mut unresolved) = (0, 0);
    let thinnest = 1e2 * Tol::witness().eps();
    let thin = 2.0 * Tol::witness().k() * Tol::witness().eps();
    for _ in 0..4_000 {
        // No thinner than a semi-axis the run's ε can read.
        let v = (1.0 / (1.5 * 10_f64.powf(rng.range(0.0, 6.0)))).max(thinnest);
        let (semi_u, semi_v) = if rng.range(0.0, 1.0) < 0.5 {
            (1.0, v)
        } else {
            (v, 1.0)
        };
        let out = 10_f64.powf(rng.range(-1.0, 6.0));
        let at = UnitVec2::of_angle(rng.range(0.0, TAU)).get() * out;
        let sweep = rng.range(0.3, 5.9) * if rng.range(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
        let ellipse = Ellipse2 {
            centre: Point2::new(at.x, at.y),
            principal: UnitVec2::of_angle(rng.range(0.0, TAU)),
            semi_u,
            semi_v,
            sweep,
        };
        let from = if rng.range(0.0, 1.0) < 0.5 {
            rng.range(0.0, TAU)
        } else {
            let tip = if semi_u > semi_v { 0.0 } else { FRAC_PI_2 };
            tip + rng.range(-1.0, 1.0) * 10_f64.powf(rng.range(-6.0, 0.0))
        };
        match validate(vec![chorded(ellipse, from, sweep)]) {
            Err(ProfileError::InconsistentEllipse { check, .. }) => {
                panic!("{check:?} of a sound arc: {ellipse:?}")
            }
            Err(ProfileError::EllipseBelowSceneResolution { .. }) => unresolved += 1,
            // A fact's own reading in the band.
            Err(ProfileError::Escalated { .. }) => {}
            // An arc that bows from its chord by about the band: the reader's
            // distance is from below, and reads under the bow.
            Err(ProfileError::MeetingUndecided { .. }) if bow(ellipse, from) <= thin => {}
            // A corner whose last digit, over a shallow angle, is past the band
            // of where the two cross
            // (`work/ovoid/a-shallow-corner-is-past-the-band-of-its-own-root-at-a-fine-tolerance.md`).
            Err(
                ProfileError::NonSimple { .. }
                | ProfileError::MeetingUndecided { .. }
                | ProfileError::MeetingUnread { .. },
            ) if f64::EPSILON * (out + 1.0) / shallower(ellipse, from) > thin => {}
            Ok(_) => read += 1,
            Err(e) => panic!("{e:?} of a sound arc and its chord: {ellipse:?}"),
        }
    }
    assert!(read > 1_000, "{read} read, {unresolved} unresolved");
}

/// **From a slender ellipse's slow end to its fast one a vertex's
/// rounding grows by the aspect**, so a sound quarter far out can miss
/// its landing by many ε though its coordinates round far within it. It
/// is told that the scene cannot resolve it, and never that its numbers
/// disagree.
#[test]
fn a_rounding_carried_to_the_fast_end_is_unresolved() {
    let eps = Tol::witness().eps();
    let mut rng = test_utils::fuzz::pinned("profile::a_rounding_at_the_fast_end", 0x9e11);
    let mut unresolved = 0;
    for _ in 0..200 {
        // Coordinates that round within a hundredth of ε, on 1e5:1.
        let at = UnitVec2::of_angle(rng.range(0.0, TAU)).get() * (1e13 * eps);
        let ellipse = Ellipse2 {
            centre: Point2::new(at.x, at.y),
            principal: UnitVec2::of_angle(rng.range(0.0, TAU)),
            semi_u: 1e8 * eps,
            semi_v: 1e3 * eps,
            sweep: FRAC_PI_2,
        };
        match validate(vec![chorded(ellipse, 0.0, FRAC_PI_2)]) {
            Err(ProfileError::InconsistentEllipse { check, .. }) => {
                panic!("{check:?} of a sound arc: {ellipse:?}")
            }
            Err(ProfileError::EllipseBelowSceneResolution { check, .. }) => {
                assert_eq!(check, EllipseCheck::Landing);
                unresolved += 1;
            }
            _ => {}
        }
    }
    assert!(unresolved > 0, "no landing missed by more than the band");
}

/// A turn that is short of whole at the ellipse's fast end and whole at
/// its slow one is undecided: neither a full turn nor an arc is claimed.
#[test]
fn a_sweep_that_the_two_ends_read_apart_is_undecided() {
    let gap = 1e2 * Tol::witness().k() * Tol::witness().eps();
    let arc = along_x(0.0, (1.0, 1e-4), TAU - gap);
    let got = validate(vec![chorded(arc, 0.3, TAU - gap)]);
    assert_eq!(escalated_on(got), Gate::EllipseSweepStraddle);
}

/// Over a box of semi-axes, a vertex a metre past every ellipse in it is
/// off its carrier, as it is off a circle over that box.
#[test]
fn a_vertex_off_every_ellipse_of_a_box_is_inconsistent() {
    in_session(|| {
        let table = boxed(Some((1.75, 2.25)), 1.0);
        let Segment::Ellipse(ellipse) = table.segments()[0] else {
            panic!("an ellipse arc");
        };
        let tip = table.vertices()[0];
        for past in [1.0, -1.0] {
            let vertex = Point2::new(tip.x + Lane::from_f64(past), tip.y);
            let got = validate(vec![RawLoop::new([(vertex, Segment::Ellipse(ellipse))])]).err();
            assert_eq!(got, inconsistent(EllipseCheck::OnCarrier), "{past}");
        }
    });
}

/// The magnitude a difference is resolved at counts the semi-axes, which
/// no coordinate need show: beside a vast flat ellipse's middle every
/// coordinate is small.
#[test]
fn a_vast_ellipse_is_unresolved_however_near_its_coordinates() {
    let vast = along_x(0.0, (1e15, 1.0), TAU);
    let vertex = Point2::new(0.0, 2.0);
    let got = validate(vec![RawLoop::new([(vertex, Segment::Ellipse(vast))])]).map(|_| ());
    assert!(
        matches!(
            got,
            Err(ProfileError::EllipseBelowSceneResolution {
                check: EllipseCheck::OnCarrier,
                ..
            })
        ),
        "{got:?}"
    );
}

/// Where the coordinates round by more than the band, a difference that
/// reads off the carrier is not said to be the input's.
#[test]
fn a_difference_past_the_scenes_resolution_is_not_called_inconsistent() {
    let far = Ellipse2 {
        centre: Point2::new(1e15, 0.0),
        ..oval(TAU)
    };
    let lp = RawLoop::new([(Point2::new(1e15 + 3.0, 0.0), Segment::Ellipse(far))]);
    let got = validate(vec![lp]).map(|_| ());
    assert!(
        matches!(
            got,
            Err(ProfileError::EllipseBelowSceneResolution {
                at: AT,
                check: EllipseCheck::OnCarrier,
                ..
            })
        ),
        "{got:?}"
    );
}

/// **Two loops of which one holds an ellipse refuse at containment**, as
/// unbuilt and never as a fault of the profile: their pairs are read, and
/// no loop here meets the other. One across the other is a crossing.
#[test]
fn an_ellipse_beside_another_loop_refuses_at_containment() {
    let circle = RawLoop::new([(
        Point2::new(11.0, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(10.0, 0.0),
            radius: 1.0,
            sweep: TAU,
        }),
    )]);
    for (name, loops) in [
        (
            "beside a square",
            vec![whole(oval(TAU), 0.0), square((10.0, 0.0), 1.0)],
        ),
        ("beside a circle", vec![circle, whole(oval(TAU), 0.0)]),
        (
            "around a square",
            vec![whole(oval(TAU), 0.0), square((0.25, -0.5), 0.1)],
        ),
        (
            "in a square",
            vec![square((0.0, 0.0), 9.0), whole(oval(TAU), 0.0)],
        ),
    ] {
        let got = validate(loops).map(|_| ());
        assert!(
            matches!(got, Err(ProfileError::EllipseContainmentUnbuilt { .. })),
            "{name}: {got:?}"
        );
    }
    let across = validate(vec![square((2.0, 0.0), 1.0), whole(oval(TAU), 0.0)]).map(|_| ());
    assert!(
        matches!(
            across,
            Err(ProfileError::NonSimple {
                kind: ContactKind::Crossing,
                ..
            })
        ),
        "{across:?}"
    );
}

/// A chord arc whose bow is within ε is its chord, as a circular arc's
/// is: the loop then holds no ellipse, and validates as its lines.
#[test]
fn an_ellipse_arc_flat_to_the_band_is_a_line() {
    // At the flat end of a 100:1 ellipse the bow over a half-anomaly `h`
    // is `h²/2` of the short semi-axis.
    let long = Ellipse2 {
        centre: Point2::new(0.0, -0.01),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0,
        semi_v: 0.01,
        sweep: 1.0,
    };
    let eps = Tol::witness().eps();
    let bowed = |sag: f64| {
        let h = (2.0 * sag / long.semi_v).sqrt();
        let arc = Ellipse2 {
            sweep: 2.0 * h,
            ..long
        };
        let end = |e: f64| arc.on_phase(UnitVec2::of_angle(FRAC_PI_2 + e));
        let (a, b) = (end(-h), end(h));
        validate(vec![RawLoop::new([
            (a, Segment::Ellipse(arc)),
            (b, Segment::Line),
            (Point2::new(0.0, -1.0), Segment::Line),
        ])])
    };
    // The chord is `2h`, so it is a length at every ε row this runs.
    let flat = bowed(0.25 * eps).unwrap_or_else(|e| panic!("a flat arc: {e}"));
    let kinds = flat.loops()[0].segments();
    assert!(
        kinds
            .iter()
            .all(|s| matches!(s.kind, SegmentKind::Line { .. })),
        "{kinds:?}"
    );
    let bowed = bowed(1e4 * eps).unwrap_or_else(|e| panic!("a bow past the band: {e}"));
    assert!(
        holds_ellipse(&bowed),
        "a bow past the band is an ellipse arc"
    );
}

/// Round a slender ellipse's sharp end the bow is along the ellipse, so a
/// short arc there stands off its chord by a part of the *greater*
/// semi-axis and is no line, though it is narrower than the band is.
#[test]
fn an_arc_round_a_sharp_end_is_no_line() {
    let bow = 50.0 * Tol::witness().k() * Tol::witness().eps();
    let h = (2.0 * bow).sqrt();
    let arc = along_x(0.0, (1.0, 1e-3), 2.0 * h);
    let end = |e: f64| arc.on_phase(UnitVec2::of_angle(e));
    let table = RawLoop::new([
        (end(-h), Segment::Ellipse(arc)),
        (end(h), Segment::Line),
        (Point2::new(0.0, -2.0), Segment::Line),
    ]);
    let got = validate(vec![table]).unwrap_or_else(|e| panic!("{e}"));
    assert!(holds_ellipse(&got));
}

/// A validated ellipse's own value channel is the `f64` form: the same
/// numbers, and phases at the vertex they were minted at.
#[test]
fn a_validated_ellipses_value_channel_is_its_f64_form() {
    let table = whole(oval(TAU), 0.7);
    let at_f = validate(vec![table.clone()]).unwrap();
    let at_d = validate(vec![table.fixture_at(|c| Dual::new(c, 1.0))]).unwrap();
    let down = at_d.value_channel().unwrap();
    let kind = |vp: &ValidatedProfile<f64>| format!("{:?}", vp.loops()[0].segments());
    assert_eq!(kind(&down), kind(&at_f));

    // At an enclosure the recorded phases have width, so the channel
    // mints them again, each at its own vertex.
    let exact = whole(along_x(0.0, (2.0, 1.0), TAU), 0.7);
    let at_i = validate(vec![along_x_at(&exact, Interval::from_f64)]).unwrap();
    let down = at_i.value_channel().unwrap();
    let SegmentKind::Ellipse { phases, .. } = down.loops()[0].segments()[0].kind else {
        panic!("an ellipse arc");
    };
    let want = Vec2::new(0.7_f64.cos(), 0.7_f64.sin());
    for phase in phases {
        assert!((phase.get() - want).norm() < 1e-14, "{phase:?}");
    }
}

/// The scalar crossings and the reversal copy the stored carrier: a
/// table's value channel is its own `f64`, a profile lifted to
/// `Interval` holds each number as a point and the principal direction
/// as an enclosure of its unit, and reversal negates the sweep alone.
#[test]
fn crossings_and_reversal_copy_the_carrier() {
    let table = whole(oval(TAU), 0.7);
    let shown = |lp: &ProfileLoop<f64>| format!("{:?} {:?}", lp.vertices(), lp.segments());
    let up = table.fixture_at(|c| Dual::new(c, 1.0));
    assert_eq!(shown(&up.value_channel()), shown(&table));

    let Segment::Ellipse(back) = table.reversed().segments()[0] else {
        panic!("an ellipse arc");
    };
    assert_eq!(format!("{back:?}"), format!("{:?}", oval(-TAU)));

    let lifted = validate(vec![table])
        .unwrap()
        .lift_onto(SketchPlane::<Interval>::xy())
        .unwrap();
    let SegmentKind::Ellipse { ellipse, .. } = lifted.loops()[0].segments()[0].kind else {
        panic!("an ellipse arc");
    };
    let lohi = |x: Interval| (x.lo(), x.hi());
    assert_eq!(lohi(ellipse.semi_u), (2.0, 2.0));
    assert_eq!(lohi(ellipse.semi_v), (1.0, 1.0));
    assert_eq!(lohi(ellipse.centre.y), (-0.5, -0.5));
    let axis = UnitVec2::<f64>::of_angle(0.3).get();
    let (lo, hi) = lohi(ellipse.principal.get().x);
    assert!(
        lo <= axis.x && axis.x <= hi && hi - lo < 1e-15,
        "{lo}..{hi}"
    );
}
