//! **An arc is refused for its radius where the kernel cannot read it at the
//! run's tolerance** (`ProfileError::ArcPastRoundingReach`), in the words of
//! the body's own bound: a radius just under the bound validates and one just
//! past it is refused, by each verb that lowers an arc, by a table, and for a
//! full turn. An ellipse arc is held to it by its longer semi-axis, one that is
//! round and would be stored as a circle's arc included. The bound is on the
//! length alone, so where the arc stands does not enter, and an arc whose bow
//! is within ε is a line whatever its radius.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/validate.rs",
    "crates/geom/src/cover/stored.rs",
    "crates/geom-brep/src/session_box.rs",
    "crates/profile/tests/common/",
];

use crate::common::tol;
use geom_brep::session_box::Kept;
use geom_core::{Arc2, Band, Decide, Ellipse2, Interval, Point2, UnitVec2, Vec2};
use profile::test_support::bulge_loop;
use profile::{
    ArcSweep, Center, ConstructedLoop, ConstructedProfile, Profile, ProfileError, ProfileLoop,
    RawLoop, Segment, SketchPlane, Start, Stretched, Via, start,
};

/// The longest radius read at the run's ε, and the chord every arc here is
/// drawn on: long enough at each ε that its bow is past the band, and that
/// three points on the arc fix its radius.
fn bound() -> (f64, f64) {
    let bound = Band::linear(tol()).unwrap().stored_extent_width().get();
    (bound, bound.sqrt().min(1000.0))
}

/// The sweep of an arc of radius `r` on a chord of `chord`.
fn turn(r: f64, chord: f64) -> f64 {
    2.0 * (chord / (2.0 * r)).asin()
}

/// What validation says of a table.
fn table<T: Decide + geom::StoresFoot>(lp: ProfileLoop<T>) -> Result<(), ProfileError> {
    Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .map(|_| ())
}

/// What validation says of a constructed loop.
fn made(lp: ConstructedLoop<f64>) -> Result<(), ProfileError> {
    ConstructedProfile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .map(|_| ())
}

/// Read at `under` of the bound, refused past it, naming the length `kept` and
/// an ε at which it would be read.
fn read_up_to_the_bound(
    what: &str,
    kept: Kept,
    under: f64,
    read: impl Fn(f64) -> Result<(), ProfileError>,
) {
    let (bound, _) = bound();
    let under = read(under * bound);
    assert!(under.is_ok(), "{what}, under the bound: {under:?}");
    for past in [1.001, 3.0] {
        let got = read(past * bound);
        let Err(ProfileError::ArcPastRoundingReach { past: by, .. }) = &got else {
            panic!("{what}, {past} of the bound: {got:?}");
        };
        assert_eq!(by.what, kept);
        let least = tol().eps() * past;
        assert!(
            (by.admitted_from).is_some_and(|eps| eps >= 0.999 * least && eps <= 1.1 * least),
            "{what}, {past} of the bound: reads from {:?}",
            by.admitted_from
        );
        let words = got.unwrap_err().to_string();
        let shorter = match kept {
            Kept::SemiAxis => "shorter semi-axes",
            Kept::Radius | Kept::Extent(_) => "shorter radius",
        };
        assert!(words.contains(shorter), "{words}");
        assert!(
            !words.contains("move the"),
            "no placement mends it: {words}"
        );
    }
}

/// Four sides on `[0, 1] × [0, chord]`, the arc on the right one.
fn by_verb(r: f64, verb: &str) -> Result<(), ProfileError> {
    let (_, chord) = bound();
    let (a, b) = (Point2::new(1.0, 0.0), Point2::new(1.0, chord));
    let half = turn(r, chord) / 2.0;
    // `r(1 − cos)`, with no difference of near numbers.
    let bow = 2.0 * r * (half / 2.0).sin().powi(2);
    // An ellipse arc over the right-hand end of its axis along x, `r` long.
    let stretched = |factor: f64| Stretched {
        c: Point2::new(
            1.0 - r * (chord * factor / (2.0 * r)).asin().cos(),
            chord / 2.0,
        ),
        along: Vec2::new(1.0, 0.0),
        factor,
        winding: ArcSweep::Ccw,
        p: b,
    };
    let tip = start(Point2::new(0.0, 0.0)).line_to(a, tol()).unwrap();
    let bent = match verb {
        "bulge" => tip.arc_to(
            profile::Bulge {
                p: b,
                b: (half / 2.0).tan(),
            },
            tol(),
        ),
        "via" => tip.arc_to(
            Via {
                q: Point2::new(1.0 + bow, chord / 2.0),
                p: b,
            },
            tol(),
        ),
        "round ellipse" => tip.ellipse_to(stretched(1.0), tol()),
        "ellipse" => tip.ellipse_to(stretched(3.0), tol()),
        _ => tip.arc_to(
            Center {
                c: Point2::new(1.0 - r * half.cos(), chord / 2.0),
                winding: ArcSweep::Ccw,
                p: b,
            },
            tol(),
        ),
    };
    let lp = bent
        .unwrap()
        .line_to(Point2::new(0.0, chord), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap()
        .loop_;
    made(lp)
}

#[test]
fn each_verbs_arc_is_read_up_to_the_bound() {
    for verb in ["bulge", "via", "center", "round ellipse", "ellipse"] {
        let what = match verb {
            "round ellipse" | "ellipse" => Kept::SemiAxis,
            _ => Kept::Radius,
        };
        read_up_to_the_bound(verb, what, 0.999, |r| by_verb(r, verb));
    }
}

/// A table's arc, about a centre wherever it falls, at both scalars. A
/// box's own width at the bound passes the least ε, so it is read at half.
#[test]
fn a_tables_arc_is_read_up_to_the_bound() {
    fn bowed<T: Decide + geom::StoresFoot>(r: f64) -> Result<(), ProfileError> {
        let (_, chord) = bound();
        let k = T::from_f64;
        let p = |x: f64, y: f64| Point2::new(k(x), k(y));
        table(bulge_loop(vec![
            (p(0.0, 0.0), k(0.0)),
            (p(1.0, 0.0), k((turn(r, chord) / 4.0).tan())),
            (p(1.0, chord), k(0.0)),
            (p(0.0, chord), k(0.0)),
        ]))
    }
    read_up_to_the_bound("a table at f64", Kept::Radius, 0.999, bowed::<f64>);
    read_up_to_the_bound("a table over a box", Kept::Radius, 0.5, bowed::<Interval>);
}

/// One arc at one vertex, its centre at the origin.
#[test]
fn a_full_turn_is_read_up_to_the_bound() {
    read_up_to_the_bound("a full turn", Kept::Radius, 0.999, |r| {
        let arc = Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: r,
            sweep: core::f64::consts::TAU,
        };
        table(<ProfileLoop<f64> as RawLoop<f64>>::new([(
            Point2::new(r, 0.0),
            Segment::Arc(arc),
        )]))
    });
}

/// One ellipse arc at one vertex.
#[test]
fn a_full_turn_of_an_ellipse_is_read_up_to_the_bound() {
    read_up_to_the_bound("an ellipse's full turn", Kept::SemiAxis, 0.999, |r| {
        let ellipse = Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: r / 2.0,
            semi_v: r,
            sweep: core::f64::consts::TAU,
        };
        table(<ProfileLoop<f64> as RawLoop<f64>>::new([(
            Point2::new(r / 2.0, 0.0),
            Segment::Ellipse(ellipse),
        )]))
    });
}

/// **A tolerance is named only where the arc would be read at it.** Two arcs
/// seven times past the bound: one bows by 13ε, which is inside the band at
/// seven times ε, so it would be neither straight nor bent there, and one by
/// 200ε, which is read. The words that name a tolerance and the ones that offer
/// a looser one go together.
#[test]
fn a_tolerance_is_named_only_where_it_would_read_the_arc() {
    let (bound, _) = bound();
    let r = 7.0 * bound;
    for (bow, named) in [(13.0, false), (200.0, true)] {
        let chord = (8.0 * r * bow * tol().eps()).sqrt();
        let p = |x: f64, y: f64| Point2::new(chord * x, chord * y);
        let got = table(bulge_loop(vec![
            (p(0.0, 0.0), 0.0),
            (p(1.0, 0.0), (turn(r, chord) / 4.0).tan()),
            (p(1.0, 1.0), 0.0),
            (p(0.0, 1.0), 0.0),
        ]));
        let Err(ProfileError::ArcPastRoundingReach { past, .. }) = &got else {
            panic!("a bow of {bow} ε: {got:?}");
        };
        assert_eq!(past.admitted_from.is_some(), named, "{bow}: {past:?}");
        let words = got.as_ref().unwrap_err().to_string();
        assert_eq!(words.contains("would read it"), named, "{words}");
        assert_eq!(words.contains("loosen the tolerance"), named, "{words}");
    }
}

/// **A length past the bound is the cause named, whatever else is read of the
/// arc**: a table's ellipse arc with one end 5ε off it is undecided within the
/// bound, and past the bound it is refused for its length, a full turn too.
#[test]
fn an_ellipse_arcs_length_is_named_ahead_of_its_ends() {
    let (bound, _) = bound();
    let off = 5.0 * tol().eps();
    let read = |r: f64, sweep: f64| {
        let (u, v) = (r / 2.0, r);
        let arc = Segment::Ellipse(Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: u,
            semi_v: v,
            sweep,
        });
        let start = (Point2::new(u + off, 0.0), arc);
        let rest = [
            (Point2::new(0.0, v), Segment::Line),
            (Point2::new(0.0, 0.0), Segment::Line),
        ];
        let whole = sweep > 6.0;
        let loop_ = core::iter::once(start).chain(rest.into_iter().filter(|_| !whole));
        table(<ProfileLoop<f64> as RawLoop<f64>>::new(loop_))
    };
    for sweep in [core::f64::consts::FRAC_PI_2, core::f64::consts::TAU] {
        let within = read(0.9 * bound, sweep);
        assert!(
            matches!(within, Err(ProfileError::Escalated { .. })),
            "within the bound: {within:?}"
        );
        let past = read(1.5 * bound, sweep);
        assert!(
            matches!(&past, Err(ProfileError::ArcPastRoundingReach { past, .. })
                if past.what == Kept::SemiAxis),
            "past the bound: {past:?}"
        );
    }
}

/// **A negative radius is refused by name**, a full turn's as a partial arc's.
/// Breaks if a full turn's sense, read over that radius, is held against its
/// sweep's before the radius is known positive.
#[test]
fn a_negative_radius_is_refused_by_name() {
    let (a, b) = (Point2::new(1.0, 0.0), Point2::new(0.0, 1.0));
    let arc = |sweep: f64| {
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: -1.0,
            sweep,
        })
    };
    let quarter = vec![(a, arc(core::f64::consts::FRAC_PI_2)), (b, Segment::Line)];
    let whole = vec![(a, arc(core::f64::consts::TAU))];
    for lp in [quarter, whole] {
        let got = table(<ProfileLoop<f64> as RawLoop<f64>>::new(lp));
        assert!(
            matches!(got, Err(ProfileError::InconsistentArc { .. })),
            "{got:?}"
        );
    }
}

/// **A radius that is no finite number is refused too**, though it is no
/// length to compare with the bound: an arc's by the checks of its circle, and
/// a full turn's by its diameter. Breaks if the bound lets one through to a
/// check that reads it as definite.
#[test]
fn a_radius_that_is_no_number_is_refused() {
    for radius in [f64::INFINITY, f64::NAN] {
        let arc = |sweep: f64| {
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius,
                sweep,
            })
        };
        let (a, b) = (Point2::new(1.0, 0.0), Point2::new(0.0, 1.0));
        let quarter = arc(core::f64::consts::FRAC_PI_2);
        let bent = vec![(a, quarter), (b, Segment::Line)];
        let round = vec![(a, arc(core::f64::consts::TAU))];
        for lp in [bent, round] {
            let got = table(<ProfileLoop<f64> as RawLoop<f64>>::new(lp));
            assert!(
                !matches!(got, Ok(()) | Err(ProfileError::ArcPastRoundingReach { .. })),
                "{radius}: {got:?}"
            );
        }
    }
}

/// **An arc whose bow is within ε is a line, whatever its radius**: the
/// square's side bows by a tenth of ε, on a chord long enough that its radius
/// is past the bound.
#[test]
fn an_arc_flat_within_eps_is_a_line_past_the_bound() {
    let (bound, _) = bound();
    let side = tol().eps() * 3e7_f64.max(0.1 / tol().eps());
    let r = side * side / (0.8 * tol().eps());
    assert!(r > 1.2 * bound, "{r:e} against {bound:e}");
    let p = |x: f64, y: f64| Point2::new(side * x, side * y);
    let square = bulge_loop(vec![
        (p(0.0, 0.0), 0.0),
        (p(1.0, 0.0), (turn(r, side) / 4.0).tan()),
        (p(1.0, 1.0), 0.0),
        (p(0.0, 1.0), 0.0),
    ]);
    assert_eq!(table(square), Ok(()));
}

/// **An arc that a line crosses past the bound is refused by name**, and not
/// read clear of it: at the least ε an arc of radius 986 km whose own chord's
/// neighbour starts on it to under the radius's rounding, and crosses it 11 mm
/// inside both.
#[test]
fn a_far_arc_that_a_line_crosses_is_refused_by_name() {
    if tol().eps() > test_utils::least_eps() * (1.0 + 1e-9) {
        test_utils::vacuity::stood_down(
            "ε above the least admitted",
            "the radius is past the least ε's bound alone",
        );
        return;
    }
    let p = Point2::new;
    let arc = Arc2 {
        centre: p(21_456.866_226_188_446, 986_372.231_727_422_4),
        radius: 985_719.094_557_891_4,
        sweep: 9.928_611_851_947_718e-8,
    };
    let lp = <ProfileLoop<f64> as RawLoop<f64>>::new([
        (
            p(602.620_593_837_498_7, 873.762_010_125_094_1),
            Segment::Arc(arc),
        ),
        (
            p(602.718_440_155_818_8, 873.759_939_592_797_3),
            Segment::Line,
        ),
        (
            p(602.691_014_795_873_6, 873.760_519_939_185_8),
            Segment::Line,
        ),
    ]);
    let got = table(lp);
    assert!(
        matches!(got, Err(ProfileError::ArcPastRoundingReach { .. })),
        "{got:?}"
    );
}

/// Four lenses, each an arc of radius about 7.3e5 m and the chord that closes
/// it, 10.3 to 11.9 least ε wide: `(start, end, bulge)` of the arc.
type Lens = ((f64, f64), (f64, f64), f64);

const LENSES: [Lens; 4] = [
    (
        (8.191611212304761e-1, 4.7278271436708463e-1),
        (8.113812364013288e-1, 4.6451302760181334e-1),
        3.888760250940968e-09,
    ),
    (
        (-1.1397726560416199e-1, 1.68582610158772e0),
        (-1.2536398480149535e-1, 1.6832149900894735e0),
        4.001175202600075e-09,
    ),
    (
        (-1.9493880793654998e0, -1.0115182783283845e0),
        (-1.9401034714610665e0, -1.0176147058121157e0),
        3.80422340311801e-09,
    ),
    (
        (1.470202016609492e-1, 1.360385627891691e0),
        (1.5594410993226657e-1, 1.352427237063906e0),
        -4.095305074216438e-09,
    ),
];

/// **A lens too far-centred to read is refused by name**, and not as a
/// sliver, a tangency or a crossing of its own chord.
#[test]
fn a_far_arcs_lens_is_refused_by_name_at_the_least_eps() {
    if tol().eps() > test_utils::least_eps() * (1.0 + 1e-9) {
        test_utils::vacuity::stood_down(
            "ε above the least admitted",
            "the lenses are sized to the least ε: at a wider one they are slivers",
        );
        return;
    }
    for ((x0, y0), (x1, y1), bulge) in LENSES {
        let got = table(bulge_loop(vec![
            (Point2::new(x0, y0), bulge),
            (Point2::new(x1, y1), 0.0),
        ]));
        assert!(
            matches!(got, Err(ProfileError::ArcPastRoundingReach { .. })),
            "{got:?}"
        );
    }
}
