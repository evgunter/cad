//! **Where an ellipse arc meets another segment, through the validating
//! door**: each kind of pair, clear and meeting, at `f64`, `Interval` and
//! `Sym<Interval>`; the bud's and the lantern's meridians; and what a
//! reading in the band refuses as.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::StoresFoot;
use geom_core::sym::{self, Sym, SymBudget};
use geom_core::{Arc2, Ellipse2, Interval, Point2, Tol, UnitVec2};
use profile::{
    ContactKind, Profile, ProfileError, ProfileLoop, RawLoop, Segment, SegmentKind, SketchPlane,
};

type Outcome = Result<(), ProfileError>;

/// `lp` with each number stated at `T`. Every ellipse here has its
/// principal direction along x, which is exact at every scalar.
fn stated<T: StoresFoot>(lp: &ProfileLoop<f64>) -> ProfileLoop<T> {
    let f = T::from_f64;
    let pt = |q: Point2<f64>| Point2::new(f(q.x), f(q.y));
    RawLoop::new(lp.vertices().iter().zip(lp.segments()).map(|(&v, s)| {
        let segment = match *s {
            Segment::Line => Segment::Line,
            Segment::Arc(a) => Segment::Arc(Arc2 {
                centre: pt(a.centre),
                radius: f(a.radius),
                sweep: f(a.sweep),
            }),
            Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 {
                centre: pt(e.centre),
                principal: UnitVec2::exact_x(),
                semi_u: f(e.semi_u),
                semi_v: f(e.semi_v),
                sweep: f(e.sweep),
            }),
        };
        (pt(v), segment)
    }))
}

fn validate<T: StoresFoot>(loops: &[ProfileLoop<f64>]) -> Outcome {
    Profile::new(SketchPlane::<T>::xy(), loops.iter().map(stated).collect())
        .validate(Tol::witness())
        .map(|_| ())
}

/// The door's answer at `f64` and at `Interval`.
fn numeric_lanes(loops: &[ProfileLoop<f64>]) -> [(&'static str, Outcome); 2] {
    [
        ("f64", validate::<f64>(loops)),
        ("Interval", validate::<Interval>(loops)),
    ]
}

/// The door's answer at `Sym<Interval>`.
fn symbolic(loops: &[ProfileLoop<f64>]) -> Outcome {
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 16,
    };
    sym::with_session(budget, || validate::<Sym<Interval>>(loops)).0
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

/// The ellipse about `c` with semi-axes `u` along x and `v` along y.
fn ellipse(c: (f64, f64), (u, v): (f64, f64), sweep: f64) -> Ellipse2<f64> {
    Ellipse2 {
        centre: p(c.0, c.1),
        principal: UnitVec2::exact_x(),
        semi_u: u,
        semi_v: v,
        sweep,
    }
}

fn at(e: Ellipse2<f64>, phase: f64) -> Point2<f64> {
    e.on_phase(UnitVec2::of_angle(phase))
}

fn whole(e: Ellipse2<f64>) -> ProfileLoop<f64> {
    RawLoop::new([(at(e, 0.3), Segment::Ellipse(Ellipse2 { sweep: TAU, ..e }))])
}

fn circle(c: (f64, f64), radius: f64) -> ProfileLoop<f64> {
    let arc = Arc2 {
        centre: p(c.0, c.1),
        radius,
        sweep: TAU,
    };
    RawLoop::new([(p(c.0 + radius, c.1), Segment::Arc(arc))])
}

/// The triangle over the base `y = height`, its apex far above.
fn above(height: f64) -> ProfileLoop<f64> {
    RawLoop::polygon([p(-5.0, height), p(5.0, height), p(0.0, height + 9.0)])
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Say {
    Crossing,
    Tangency,
    Overlap,
    /// The pairs are clear, and the refusal is containment's.
    Clear,
}

fn said(got: &Outcome) -> Option<Say> {
    Some(match got {
        Err(ProfileError::NonSimple { kind, .. }) => match kind {
            ContactKind::Crossing => Say::Crossing,
            ContactKind::Overlap => Say::Overlap,
            ContactKind::Touch => return None,
        },
        Err(ProfileError::TangentialContact { .. }) => Say::Tangency,
        Err(ProfileError::EllipseContainmentUnbuilt { .. }) => Say::Clear,
        _ => return None,
    })
}

/// The 2:1 ellipse the rows of [`others`] stand against.
fn host() -> Ellipse2<f64> {
    ellipse((0.0, 0.0), (2.0, 1.0), TAU)
}

/// A line, a circle and an ellipse against [`host`]: crossing it, touching
/// it, lying along it, and clear of it.
fn others() -> Vec<(&'static str, ProfileLoop<f64>, Say)> {
    let oval = |c, semi| whole(ellipse(c, semi, TAU));
    vec![
        ("line across", above(0.5), Say::Crossing),
        ("line touching", above(1.0), Say::Tangency),
        ("line clear", above(1.25), Say::Clear),
        ("circle across", circle((2.0, 0.0), 0.5), Say::Crossing),
        ("circle touching", circle((3.0, 0.0), 1.0), Say::Tangency),
        ("circle clear", circle((4.0, 0.0), 1.0), Say::Clear),
        ("circle on its centre", circle((0.0, 0.0), 0.5), Say::Clear),
        (
            "ellipse across",
            oval((0.5, 0.25), (1.0, 2.0)),
            Say::Crossing,
        ),
        (
            "ellipse touching",
            oval((3.0, 0.0), (1.0, 2.0)),
            Say::Tangency,
        ),
        (
            "ellipse on its centre",
            oval((0.0, 0.0), (1.0, 0.75)),
            Say::Clear,
        ),
        (
            "ellipse along it",
            oval((0.0, 0.0), (2.0, 1.0)),
            Say::Overlap,
        ),
    ]
}

/// **Each pair says how it meets**, whichever loop is named first.
#[test]
fn each_pair_with_an_ellipse_says_how_it_meets() {
    for (name, other, want) in others() {
        for (order, loops) in [
            ("ellipse first", [whole(host()), other.clone()]),
            ("ellipse second", [other.clone(), whole(host())]),
        ] {
            for (lane, got) in numeric_lanes(&loops) {
                assert_eq!(said(&got), Some(want), "{name}, {order}, {lane}: {got:?}");
            }
        }
    }
}

/// The same over symbols, where a line or a circle is the other.
#[test]
fn a_line_or_a_circle_and_an_ellipse_say_how_they_meet_over_symbols() {
    for (name, other, want) in others() {
        if !name.starts_with("ellipse") {
            let got = symbolic(&[whole(host()), other]);
            assert_eq!(said(&got), Some(want), "{name}: {got:?}");
        }
    }
}

/// The same over symbols, where both are ellipses: seconds each.
#[test]
fn two_ellipses_say_how_they_meet_over_symbols() {
    for (name, other, want) in others() {
        if name.starts_with("ellipse") {
            let got = symbolic(&[whole(host()), other]);
            assert_eq!(said(&got), Some(want), "{name}: {got:?}");
        }
    }
}

/// **A loop's own pairs**: an ellipse arc and the line back over it, and
/// two halves, are simple; an arc whose far neighbour comes back through
/// it is not.
#[test]
fn a_loop_with_ellipse_arcs_is_read_against_itself() {
    let half = ellipse((0.0, 0.0), (2.0, 1.0), PI);
    let (right, left) = (at(half, 0.0), at(half, PI));
    let chord = RawLoop::new([(right, Segment::Ellipse(half)), (left, Segment::Line)]);
    let halves = RawLoop::new([
        (right, Segment::Ellipse(half)),
        (left, Segment::Ellipse(half)),
    ]);
    // The triangle's far side, from below the arc to above it.
    let quarter = Ellipse2 {
        sweep: FRAC_PI_2,
        ..half
    };
    let through = RawLoop::new([
        (right, Segment::Ellipse(quarter)),
        (at(half, FRAC_PI_2), Segment::Line),
        (p(3.0, 1.0), Segment::Line),
        (p(0.5, 0.25), Segment::Line),
    ]);
    // The triangle whose third corner is on the arc opposite.
    let corner = RawLoop::new([
        (right, Segment::Ellipse(half)),
        (left, Segment::Line),
        (at(half, 1.0), Segment::Line),
    ]);
    for (lane, got) in numeric_lanes(&[chord]) {
        assert_eq!(got, Ok(()), "chord, {lane}");
    }
    for (lane, got) in numeric_lanes(&[halves]) {
        assert_eq!(got, Ok(()), "halves, {lane}");
    }
    for (lane, got) in numeric_lanes(&[through]) {
        assert_eq!(said(&got), Some(Say::Crossing), "through, {lane}: {got:?}");
    }
    for (lane, got) in numeric_lanes(&[corner]) {
        assert!(
            matches!(
                got,
                Err(ProfileError::NonSimple {
                    kind: ContactKind::Touch,
                    ..
                })
            ),
            "corner, {lane}: {got:?}"
        );
    }
}

/// **An ellipse arc a sliver short of a whole turn is a segment like any
/// other**: the reader places a point by the span's own parameter, whose
/// width at the gap is the gap's, so there is no refusal of the kind a
/// circular arc has (`NearFullArc`).
#[test]
fn an_ellipse_arc_a_sliver_short_of_a_turn_validates() {
    let eps = Tol::witness().eps();
    for gap in [1e4 * eps, 0.01] {
        let e = ellipse((0.0, 0.0), (2.0, 1.0), TAU - gap);
        let lp = RawLoop::new([
            (at(e, 0.3), Segment::Ellipse(e)),
            (at(e, 0.3 - gap), Segment::Line),
        ]);
        for (lane, got) in numeric_lanes(&[lp]) {
            assert_eq!(got, Ok(()), "a gap of {gap:e}, {lane}");
        }
    }
}

/// **A clearance in the band escalates, and says which two segments.**
#[test]
fn a_clearance_in_the_band_is_undecided() {
    let tol = Tol::witness();
    let between = 0.5 * (1.0 + tol.k()) * tol.eps();
    let e = ellipse((0.0, 0.0), (2.0, 1.0), TAU);
    for (lane, got) in numeric_lanes(&[whole(e), above(1.0 + between)]) {
        let Err(refused @ ProfileError::MeetingUndecided { first, second, .. }) = &got else {
            panic!("{lane}: {got:?}");
        };
        assert_eq!((first.loop_index, second.loop_index), (0, 1), "{lane}");
        let text = refused.to_string();
        assert!(text.contains("meet is undecided"), "{lane}: {text}");
    }
}

/// **A crossing that was decided answers, whatever else was not**: a line
/// that crosses the ellipse and stops in the band past its far side crosses
/// it, and one that stops there from outside is undecided.
#[test]
fn a_decided_crossing_outranks_an_end_in_the_band() {
    let far = 2.0 + in_the_gap();
    let from = |x: f64| {
        RawLoop::new([
            (p(x, 0.0), Segment::Line),
            (p(far, 0.0), Segment::Line),
            (p(far + 1.0, 5.0), Segment::Line),
            (p(x, 5.0), Segment::Line),
        ])
    };
    for (lane, got) in numeric_lanes(&[whole(host()), from(-3.0)]) {
        assert_eq!(said(&got), Some(Say::Crossing), "{lane}: {got:?}");
    }
    for (lane, got) in numeric_lanes(&[whole(host()), from(4.0)]) {
        assert!(
            matches!(got, Err(ProfileError::MeetingUndecided { .. })),
            "{lane}: {got:?}"
        );
    }
}

/// **A crossing at a whole ellipse's own vertex is a crossing**: its seam is
/// no end, so nothing stops there.
#[test]
fn a_crossing_at_a_whole_ellipses_vertex_is_a_crossing() {
    let across = RawLoop::new([
        (p(3.0, 0.0), Segment::Line),
        (p(1.0, 0.0), Segment::Line),
        (p(1.0, 5.0), Segment::Line),
        (p(3.0, 5.0), Segment::Line),
    ]);
    // The circle's own vertex is the ellipse's too.
    let round = Arc2 {
        centre: p(2.5, 0.5),
        radius: 0.5_f64.sqrt(),
        sweep: TAU,
    };
    for (name, other) in [
        ("line", across),
        ("circle", RawLoop::new([(p(2.0, 0.0), Segment::Arc(round))])),
        ("ellipse", whole(ellipse((1.0, 0.0), (1.0, 2.0), TAU))),
    ] {
        for (lane, got) in numeric_lanes(&[whole(host()), other]) {
            assert_eq!(said(&got), Some(Say::Crossing), "{name}, {lane}: {got:?}");
        }
    }
}

/// **A shallow crossing is never called clear**: two curves that dip a few
/// bands into one another cross, or how they meet is said not to be read,
/// which is no verdict on the profile.
#[test]
fn a_shallow_crossing_is_never_clear() {
    let eps = Tol::witness().eps();
    let mut unread = 0;
    for deep in [12.0, 50.0, 1e3].map(|k| k * eps) {
        for (name, other) in [
            ("line", above(1.0 - deep)),
            ("circle", circle((0.0, 1.5 - deep), 0.5)),
            (
                "ellipse",
                whole(ellipse((0.0, 1.5 - deep), (1.0, 0.5), TAU)),
            ),
        ] {
            for (lane, got) in numeric_lanes(&[whole(host()), other]) {
                let what = format!("{name}, {deep:e} deep, {lane}");
                match &got {
                    Err(refused @ ProfileError::MeetingUnread { .. }) => {
                        unread += 1;
                        let text = refused.to_string();
                        assert!(text.contains("says nothing about the profile"), "{text}");
                    }
                    Err(ProfileError::MeetingUndecided { .. }) => {}
                    _ => assert_eq!(said(&got), Some(Say::Crossing), "{what}: {got:?}"),
                }
            }
        }
    }
    assert!(unread > 0);
}

/// **A half-oval whose height runs over a range validates over the whole of
/// it**, closed by its chord and by a corner: its two ends stand still, and
/// each neighbour's vertex on it is that end.
#[test]
fn a_half_oval_of_a_ranged_height_validates() {
    fn half<T: StoresFoot>(height: T, corner: bool) -> Outcome {
        let f = T::from_f64;
        let pt = |x: f64, y: f64| Point2::new(f(x), f(y));
        let arc = Ellipse2 {
            centre: pt(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: f(2.0),
            semi_v: height,
            sweep: f(PI),
        };
        let mut lp = vec![
            (pt(2.0, 0.0), Segment::Ellipse(arc)),
            (pt(-2.0, 0.0), Segment::Line),
        ];
        if corner {
            lp.push((pt(0.0, -1.0), Segment::Line));
        }
        Profile::new(SketchPlane::<T>::xy(), vec![RawLoop::new(lp)])
            .validate(Tol::witness())
            .map(|_| ())
    }
    let range = Interval::from_bounds(0.9, 1.1);
    for corner in [false, true] {
        assert_eq!(half(range, corner), Ok(()), "corner: {corner}");
    }
}

/// A flower's meridian with its belly stretched along the axis by
/// `factor`: a disc line, a neck cone where there is one, the belly, a
/// pucker cone, a lip line and the axis close.
fn meridian(
    [globe, top, mouth, lip, drop]: [f64; 5],
    neck: Option<(f64, f64)>,
    factor: f64,
) -> ProfileLoop<f64> {
    let r_top = (globe.powi(2) - top.powi(2)).sqrt();
    let r_mouth = (globe.powi(2) - mouth.powi(2)).sqrt();
    let shoulder = neck.map_or(0.0, |(r, deg)| (r_top - r) / deg.to_radians().tan());
    let centre = shoulder + factor * top;
    let brim = centre + factor * mouth;
    let sweep = mouth.atan2(r_mouth) - (-top).atan2(r_top);
    let belly = ellipse((0.0, centre), (globe, factor * globe), sweep);
    let mut table = vec![(p(0.0, 0.0), Segment::Line)];
    table.extend(neck.map(|(r, _)| (p(r, 0.0), Segment::Line)));
    table.extend([
        (p(r_top, shoulder), Segment::Ellipse(belly)),
        (p(r_mouth, brim), Segment::Line),
        (p(lip, brim + drop), Segment::Line),
        (p(0.0, brim + drop), Segment::Line),
    ]);
    RawLoop::new(table)
}

/// **The lily's meridians validate**: the bud's and the open lantern's.
#[test]
fn the_lilys_meridians_validate_with_an_ellipse_belly() {
    let bud = meridian([0.125, 0.113, 0.095, 0.014, 0.22], None, 1.6);
    let lantern = meridian([0.44, 0.40, 0.36, 0.09, 0.16], Some((0.052, 70.0)), 1.6);
    for (name, lp) in [("bud", bud), ("lantern", lantern)] {
        for (lane, got) in numeric_lanes(core::slice::from_ref(&lp)) {
            assert_eq!(got, Ok(()), "{name}, {lane}");
        }
        let vp = Profile::new(SketchPlane::<f64>::xy(), vec![lp])
            .validate(Tol::witness())
            .unwrap();
        let ellipses = vp.loops()[0]
            .segments()
            .iter()
            .filter(|s| matches!(s.kind, SegmentKind::Ellipse { .. }))
            .count();
        assert_eq!(ellipses, 1, "{name}");
    }
}

/// The bud's meridian over symbols, which a second takes.
#[test]
fn the_buds_meridian_validates_over_symbols() {
    let bud = meridian([0.125, 0.113, 0.095, 0.014, 0.22], None, 1.6);
    assert_eq!(symbolic(&[bud]), Ok(()));
}

/// **Two arcs that run within the band of each other between two shared
/// vertices are not a simple loop**: whatever the reader calls it, the
/// loop does not validate.
#[test]
fn two_ellipse_arcs_a_hair_apart_do_not_validate() {
    let eps = Tol::witness().eps();
    for apart in [0.0, 0.25 * eps, 2.0 * eps] {
        let out = ellipse((0.0, 0.0), (2.0, 1.0), PI);
        let back = Ellipse2 {
            semi_v: 1.0 + apart,
            sweep: -PI,
            ..out
        };
        let lens = RawLoop::new([
            (p(2.0, 0.0), Segment::Ellipse(out)),
            (p(-2.0, 0.0), Segment::Ellipse(back)),
        ]);
        for (lane, got) in numeric_lanes(&[lens]) {
            assert!(got.is_err(), "{apart:e} apart, {lane}");
        }
    }
}

/// A clearance in the band's gap.
fn in_the_gap() -> f64 {
    let tol = Tol::witness();
    0.5 * (1.0 + tol.k()) * tol.eps()
}

/// **What two carriers do off the spans is nothing to the spans**: each
/// other loop comes within the band of the 2:1 ellipse, or touches it, at
/// its top, and the profile holds the ellipse's lower half alone.
#[test]
fn carriers_that_graze_off_the_spans_are_clear() {
    let low = ellipse((0.0, 0.0), (2.0, 1.0), PI);
    let half: ProfileLoop<f64> = RawLoop::new([
        (p(-2.0, 0.0), Segment::Ellipse(low)),
        (p(2.0, 0.0), Segment::Line),
    ]);
    for gap in [0.0, in_the_gap()] {
        for (name, other) in [
            ("line", above(1.0 + gap)),
            ("circle", circle((0.0, 1.5 + gap), 0.5)),
            ("ellipse", whole(ellipse((0.0, 1.5 + gap), (1.0, 0.5), TAU))),
        ] {
            for (lane, got) in numeric_lanes(&[half.clone(), other]) {
                assert_eq!(
                    said(&got),
                    Some(Say::Clear),
                    "{name}, {gap:e}, {lane}: {got:?}"
                );
            }
        }
    }
}
