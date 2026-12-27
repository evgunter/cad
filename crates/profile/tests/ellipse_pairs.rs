//! **Where an ellipse arc meets another segment, through the validating
//! door**: each kind of pair, clear and meeting, at `f64`, `Interval` and
//! `Sym<Interval>`; the bud's and the lantern's meridians; and what a
//! reading in the band refuses as.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::StoresFoot;
use geom_core::sym::{self, Sym, SymBudget};
use geom_core::{Arc2, Ellipse2, Interval, Point2, Tol, UnitVec2, Vec2};
use profile::{
    ContactKind, JointCarriers, PairUnread, Profile, ProfileError, ProfileLoop, RawLoop, Segment,
    SegmentKind, SketchPlane,
};

type Outcome = Result<(), ProfileError>;

/// How deep a lobe beside a corner the reader certifies as the corner's own, in ε
/// (`run_on_curve` in `geom_brep::curve_face::carrier_distance`).
const CERTIFIED: f64 = core::f64::consts::FRAC_1_SQRT_2;

/// `lp` with each number stated at `T`. An ellipse whose principal direction
/// is along x has it exact at every scalar.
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
                principal: if e.principal.get().y == 0.0 {
                    UnitVec2::exact_x()
                } else {
                    UnitVec2::normalized(Vec2::new(f(e.principal.get().x), f(e.principal.get().y)))
                },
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

/// The whole ellipse, stored at its vertex of phase `phase`.
fn whole_from(e: Ellipse2<f64>, phase: f64) -> ProfileLoop<f64> {
    RawLoop::new([(at(e, phase), Segment::Ellipse(Ellipse2 { sweep: TAU, ..e }))])
}

/// The whole ellipse, its vertex away from where any row's meeting is.
fn whole(e: Ellipse2<f64>) -> ProfileLoop<f64> {
    whole_from(e, 0.3)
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
            "circle nearly on its centre, across",
            circle((0.02, 0.01), 1.5),
            Say::Crossing,
        ),
        (
            "circle nearly on its centre, inside",
            circle((0.02, 0.01), 0.95),
            Say::Clear,
        ),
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

/// **A clearance in the band escalates, and says which two segments**,
/// whether the other is a line, a circle or an ellipse.
#[test]
fn a_clearance_in_the_band_is_undecided() {
    let gap = in_the_gap();
    for (name, other) in [
        ("line", above(1.0 + gap)),
        ("circle", circle((0.0, 1.5 + gap), 0.5)),
        ("ellipse", whole(ellipse((0.0, 1.5 + gap), (1.0, 0.5), TAU))),
    ] {
        for (lane, got) in numeric_lanes(&[whole(host()), other]) {
            let Err(refused @ ProfileError::MeetingUndecided { first, second, .. }) = &got else {
                panic!("{name}, {lane}: {got:?}");
            };
            assert_eq!(
                (first.loop_index, second.loop_index),
                (0, 1),
                "{name}, {lane}"
            );
            let text = refused.to_string();
            assert!(text.contains("meet is undecided"), "{name}, {lane}: {text}");
        }
    }
}

/// **A run that was found overlaps, whatever else was not decided**: two
/// arcs of one ellipse that share a run and part in the band, at the far
/// ends of a second run or at the ends of the one.
#[test]
fn a_decided_run_outranks_an_end_in_the_band() {
    let eps = Tol::witness().eps();
    let part = |semi, from: f64, to: f64| {
        let e = ellipse((0.0, 0.0), semi, to - from);
        RawLoop::new([
            (at(e, from), Segment::Ellipse(e)),
            (at(e, to), Segment::Line),
        ])
    };
    let speed = (4.0 * 0.4_f64.sin().powi(2) + 0.4_f64.cos().powi(2)).sqrt();
    let round = [
        part((2.0, 1.0), 0.4, 4.0),
        part((2.0, 1.0), 3.5, TAU + 0.4 + in_the_gap() / speed),
    ];
    let within = |semi, from: f64, to: f64, by: (f64, f64)| {
        [
            part(semi, from, to),
            part(semi, from + by.0 * eps, to + by.1 * eps),
        ]
    };
    for (name, loops) in [
        ("round", round),
        (
            "short at its end",
            within((1.0, 1.8271), 2.1586, 6.9976, (2.28, -13.18)),
        ),
        (
            "long at its end",
            within((1.0, 1.8248), 6.0281, 6.9365, (1.91, 12.82)),
        ),
    ] {
        for (lane, got) in numeric_lanes(&loops) {
            assert_eq!(said(&got), Some(Say::Overlap), "{name}, {lane}: {got:?}");
        }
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
    // Each whole curve is stored at (2, 0), where the others cross it.
    let v = p(2.0, 0.0);
    let vertex = |lp: &ProfileLoop<f64>| lp.vertices()[0];
    let round = Arc2 {
        centre: p(2.5, 0.5),
        radius: 0.5_f64.sqrt(),
        sweep: TAU,
    };
    // `v` is its point at the angle of 0.8 and 0.6, where its tangent is
    // not the 2:1's.
    let tilted = ellipse((2.0 - 1.25 * 0.8, -0.75 * 0.6), (1.25, 0.75), TAU);
    let from_v = |lp: ProfileLoop<f64>| {
        assert!((vertex(&lp) - v).norm() < 1e-15, "{:?}", vertex(&lp));
        lp
    };
    let host = from_v(whole_from(host(), 0.0));
    for (name, other) in [
        ("line", across),
        ("circle", from_v(RawLoop::new([(v, Segment::Arc(round))]))),
        ("ellipse", from_v(whole_from(tilted, 0.6_f64.atan2(0.8)))),
    ] {
        for (lane, got) in numeric_lanes(&[host.clone(), other]) {
            assert_eq!(said(&got), Some(Say::Crossing), "{name}, {lane}: {got:?}");
        }
    }
}

/// **A shallow crossing is never called clear**: two curves that dip into
/// one another cross from 50ε deep, and at 12ε a line does, while of two
/// curved ones it is said that how they meet was not read, which is no
/// verdict on the profile. An `Interval`'s own width may leave any of them
/// undecided.
#[test]
fn a_shallow_crossing_is_never_clear() {
    let eps = Tol::witness().eps();
    for deep in [12.0, 50.0, 1e3] {
        let dip = 0.5 + 1.0 - deep * eps;
        for (name, other) in [
            ("line", above(1.0 - deep * eps)),
            ("circle", circle((0.0, dip), 0.5)),
            ("ellipse", whole(ellipse((0.0, dip), (1.0, 0.5), TAU))),
        ] {
            let read = name == "line" || deep > 12.0;
            for (lane, got) in numeric_lanes(&[whole(host()), other]) {
                let what = format!("{name}, {deep}ε deep, {lane}: {got:?}");
                match &got {
                    Err(refused @ ProfileError::MeetingUnread { why, .. }) => {
                        assert!(!read && matches!(why, PairUnread::Reading(_)), "{what}");
                        let text = refused.to_string();
                        assert!(text.contains("says nothing about the profile"), "{text}");
                    }
                    Err(ProfileError::MeetingUndecided { .. }) => {
                        assert_eq!(lane, "Interval", "{what}");
                    }
                    _ => assert!(read && said(&got) == Some(Say::Crossing), "{what}"),
                }
            }
        }
    }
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

/// **Two arcs that run within ε of each other between two shared vertices
/// overlap**, and a gap in the band between them is undecided.
#[test]
fn two_ellipse_arcs_a_hair_apart_overlap_or_are_undecided() {
    let eps = Tol::witness().eps();
    for apart in [0.0, 0.25, 0.9, 2.0, 5.0] {
        let out = ellipse((0.0, 0.0), (2.0, 1.0), PI);
        let back = Ellipse2 {
            semi_v: 1.0 + apart * eps,
            sweep: -PI,
            ..out
        };
        let lens = RawLoop::new([
            (p(2.0, 0.0), Segment::Ellipse(out)),
            (p(-2.0, 0.0), Segment::Ellipse(back)),
        ]);
        for (lane, got) in numeric_lanes(&[lens]) {
            let what = format!("{apart}ε apart, {lane}: {got:?}");
            if apart < 1.0 {
                assert_eq!(said(&got), Some(Say::Overlap), "{what}");
            } else {
                assert!(
                    matches!(got, Err(ProfileError::MeetingUndecided { .. })),
                    "{what}"
                );
            }
        }
    }
}

/// The arc of a circle from `a` to `b` through `m`.
fn through(a: Point2<f64>, m: Point2<f64>, b: Point2<f64>) -> Segment<f64> {
    let (m, b) = (m - a, b - a);
    let det = 2.0 * (m.x * b.y - m.y * b.x);
    let (mm, bb) = (m.norm_squared(), b.norm_squared());
    let to_centre = Vec2::new((mm * b.y - bb * m.y) / det, (m.x * bb - b.x * mm) / det);
    let (from, to) = (-to_centre, b - to_centre);
    Segment::Arc(Arc2 {
        centre: a + to_centre,
        radius: to_centre.norm(),
        sweep: (from.x * to.y - from.y * to.x).atan2(from.dot(to)),
    })
}

/// `q` moved off the origin's circle through it by `by`.
fn lifted(q: Point2<f64>, by: f64) -> Point2<f64> {
    let out = q - p(0.0, 0.0);
    q + out * (by / out.norm())
}

/// **A loop of three arcs doubled on itself, with no width, is not
/// simple**: an ellipse arc, and back over it two arcs of circles, all
/// within ε of it. Each pair shares a vertex, and the third corner is an end
/// of one that lies on the other. An `Interval`'s own width may leave that
/// undecided.
#[test]
fn a_loop_of_three_arcs_with_no_width_does_not_validate() {
    let eps = Tol::witness().eps();
    // A leg under 2√ε long is flat to the band, so a line, and one over 9√ε
    // an arc: one leg of the way back is each.
    for (long, split, off) in [(12.0, 0.05, 0.4), (15.0, 0.95, -0.4), (10.0, 0.9, -0.4)] {
        let long = long * eps.sqrt();
        let e = ellipse((0.0, 0.0), (1.0, 1.005), long);
        let on = |t: f64| at(e, 5.24 + t * long);
        let corner = lifted(on(split), off * eps);
        let loops = [RawLoop::new([
            (on(0.0), Segment::Ellipse(e)),
            (on(1.0), through(on(1.0), on(0.5 * (1.0 + split)), corner)),
            (corner, through(corner, on(0.5 * split), on(0.0))),
        ])];
        for (lane, got) in numeric_lanes(&loops) {
            let touch = matches!(
                got,
                Err(ProfileError::NonSimple {
                    kind: ContactKind::Touch,
                    ..
                })
            );
            let wide = matches!(got, Err(ProfileError::MeetingUndecided { .. }));
            assert!(
                touch || (lane == "Interval" && wide),
                "corner at {split}, {lane}: {got:?}"
            );
        }
    }
}

/// **Nor is an ellipse arc and an arc of a circle back over it**, within ε
/// of it from one vertex to the other: the stretch at the one vertex took in
/// the other. An `Interval`'s own width may leave that undecided.
#[test]
fn an_ellipse_arc_and_a_circles_with_no_width_overlap() {
    let eps = Tol::witness().eps();
    // Long enough to bow past the band, and the circle's middle off it.
    let long = 9.5 * eps.sqrt();
    for v in [0.7, 0.995, 1.005, 1.05] {
        let e = ellipse((0.0, 0.0), (1.0, v), long);
        let on = |t: f64| at(e, t * long);
        let middle = lifted(on(0.5), 0.2 * eps);
        let back = through(on(1.0), middle, on(0.0));
        let (first, second) = (Segment::Ellipse(e), Segment::Ellipse(e.reversed()));
        let circle = match back {
            Segment::Arc(arc) => Segment::Arc(arc.reversed()),
            _ => unreachable!("`through` draws an arc"),
        };
        for (order, table) in [
            ("ellipse first", [(on(0.0), first), (on(1.0), back)]),
            ("circle first", [(on(0.0), circle), (on(1.0), second)]),
        ] {
            for (lane, got) in numeric_lanes(&[RawLoop::new(table)]) {
                let wide = matches!(got, Err(ProfileError::MeetingUndecided { .. }));
                assert!(
                    said(&got) == Some(Say::Overlap) || (lane == "Interval" && wide),
                    "1 by {v}, {order}, {lane}: {got:?}"
                );
            }
        }
    }
}

/// **Two arcs of one ellipse are on one carrier**, as two of one circle are:
/// halves, and thirds stored about the other axis. Two of different ellipses
/// that share a tangent are not.
#[test]
fn two_arcs_of_one_ellipse_are_recorded_on_one_carrier() {
    let joints = |lp: ProfileLoop<f64>| {
        let vp = Profile::new(SketchPlane::<f64>::xy(), vec![lp])
            .validate(Tol::witness())
            .unwrap();
        let read = vp.loops()[0].decided_joints();
        read.iter().map(|j| j.carriers).collect::<Vec<_>>()
    };
    let part = |n: usize| ellipse((0.3, -0.2), (2.0, 1.0), TAU / n as f64);
    for n in [2, 3] {
        let table = (0..n).map(|k| {
            let from = at(part(n), 0.4 + TAU * k as f64 / n as f64);
            let turned = Ellipse2 {
                principal: UnitVec2::exact_y(),
                semi_u: 1.0,
                semi_v: 2.0,
                ..part(n)
            };
            let arc = if k == 1 { turned } else { part(n) };
            (from, Segment::Ellipse(arc))
        });
        let got = joints(RawLoop::new(table));
        assert_eq!(got, vec![JointCarriers::Same; n], "{n} arcs");
    }
    // An egg: the halves of two ellipses that share an axis across.
    let half = |u: f64| ellipse((0.0, 0.0), (u, 1.0), PI);
    let egg = RawLoop::new([
        (p(0.0, -1.0), Segment::Ellipse(half(2.0))),
        (p(0.0, 1.0), Segment::Ellipse(half(1.5))),
    ]);
    assert_eq!(joints(egg), vec![JointCarriers::Tangent; 2]);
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

/// An arc of the 2:1 ellipse, or of a circle, from phase −0.1 to 0.7.
fn bow(round: bool) -> Ellipse2<f64> {
    let semi = if round { (1.5, 1.5) } else { (2.0, 1.0) };
    ellipse((0.0, 0.0), semi, 0.8)
}

/// [`bow`]'s arc as a segment: a circle's where `round`.
fn hosted(round: bool, host: Ellipse2<f64>) -> Segment<f64> {
    if round {
        Segment::Arc(Arc2 {
            centre: host.centre,
            radius: host.semi_u,
            sweep: host.sweep,
        })
    } else {
        Segment::Ellipse(host)
    }
}

/// What a leg that folds back over [`bow`] is.
#[derive(Clone, Copy, Debug)]
enum Leg {
    Line,
    Circle,
    Ellipse,
}

/// **A leg that folds back at its joint with an arc, crosses it, and runs
/// clear**: from the arc's end through the arc's own point one chord back,
/// where the hollow between the leg and the arc is `hollow`, and on until it
/// is far past; a line closes the loop. The host is an ellipse's arc, or a
/// circle's where `round`.
fn folded(round: bool, leg: Leg, hollow: f64) -> ProfileLoop<f64> {
    let host = bow(round);
    let (first, joint) = (at(host, -0.1), at(host, 0.7));
    let speed = (host.semi_u * 0.7_f64.sin()).hypot(host.semi_v * 0.7_f64.cos());
    let bend = speed.powi(3) / (host.semi_u * host.semi_v);
    // A leg of twice the arc's radius of curvature bows half as much.
    let sag = if matches!(leg, Leg::Line) {
        hollow
    } else {
        2.0 * hollow
    };
    let back = at(host, 0.7 - (8.0 * bend * sag).sqrt() / speed);
    let chord = back - joint;
    let along = chord * (1.0 / chord.norm());
    let radius = 2.0 * bend;
    // The centre of the circle through both on the arc's own side.
    let inward = Vec2::new(along.y, -along.x);
    let centre = joint.mid(back) + inward * (radius.powi(2) - 0.25 * chord.norm_squared()).sqrt();
    assert!(
        centre.x.hypot(centre.y) < 2.0 * radius
            && (centre - joint).dot(at(host, 0.7) - host.centre) < 0.0
    );
    let turn = UnitVec2::chord(joint - centre).0;
    let (segment, end) = match leg {
        Leg::Line => (Segment::Line, joint + along * 0.8),
        Leg::Circle => {
            let arc = Arc2 {
                centre,
                radius,
                sweep: -0.3,
            };
            (Segment::Arc(arc), arc.landing(joint))
        }
        Leg::Ellipse => {
            // Round enough that it bows as the circle does, and no circle.
            let arc = Ellipse2 {
                centre,
                principal: turn,
                semi_u: radius,
                semi_v: 1.01 * radius,
                sweep: -0.3,
            };
            (Segment::Ellipse(arc), arc.landing(joint))
        }
    };
    RawLoop::new([
        (first, hosted(round, host)),
        (joint, segment),
        (end, Segment::Line),
    ])
}

/// **A neighbour that folds back, crosses and runs clear is no vertex's
/// touch, where the hollow between the two is past ε**: on an ellipse's arc
/// as on a circle's, whichever kind the leg is. A deep one crosses. One in
/// the band is a touch, or how it meets is not said. One within [`CERTIFIED`] may
/// be the corner's own; but `seg`'s closed forms name every crossing they read,
/// at any depth.
#[test]
fn a_neighbour_that_folds_back_across_an_arc_past_the_zero_does_not_validate() {
    let eps = Tol::witness().eps();
    for round in [false, true] {
        for leg in [Leg::Line, Leg::Circle, Leg::Ellipse] {
            let closed_forms = round && !matches!(leg, Leg::Ellipse);
            for hollow in [0.1, 0.5, 0.9, 3.0, 12.0, 50.0, 200.0] {
                for (lane, got) in numeric_lanes(&[folded(round, leg, hollow * eps)]) {
                    let what = format!("{leg:?}, round {round}, {hollow}ε, {lane}: {got:?}");
                    let open = matches!(
                        got,
                        Err(ProfileError::MeetingUndecided { .. }
                            | ProfileError::MeetingUnread { .. }
                            | ProfileError::Escalated { .. })
                    );
                    if got.is_ok() {
                        assert!(hollow < CERTIFIED && !closed_forms, "{what}");
                        continue;
                    }
                    match said(&got) {
                        Some(Say::Crossing) => assert!(hollow > 1.0 || closed_forms, "{what}"),
                        Some(Say::Tangency) => assert!(hollow < 1.0, "{what}"),
                        _ => assert!(open && (hollow < 200.0 || lane == "Interval"), "{what}"),
                    }
                }
            }
        }
    }
}

/// **A leg back over [`bow`]'s arc from a corner that stands off it**, by
/// `off` along the arc's outward normal, and turned by `turn` toward that
/// normal from the way back along the arc; a line closes the loop. A curved
/// leg bends with the arc, half as much, and its carrier holds the corner.
fn from_a_corner_off(round: bool, leg: Leg, off: f64, turn: f64, length: f64) -> ProfileLoop<f64> {
    let host = bow(round);
    let (sin, cos) = 0.7_f64.sin_cos();
    let speed = (host.semi_u * sin).hypot(host.semi_v * cos);
    let bend = speed.powi(3) / (host.semi_u * host.semi_v);
    let back = Vec2::new(host.semi_u * sin, -host.semi_v * cos) * (1.0 / speed);
    let out = Vec2::new(-back.y, back.x);
    let joint = at(host, 0.7) + out * off;
    let along = back * turn.cos() + out * turn.sin();
    let radius = 2.0 * bend;
    let centre = joint + Vec2::new(along.y, -along.x) * radius;
    let sweep = -length / radius;
    let (segment, end) = match leg {
        Leg::Line => (Segment::Line, joint + along * length),
        Leg::Circle => {
            let arc = Arc2 {
                centre,
                radius,
                sweep,
            };
            (Segment::Arc(arc), arc.landing(joint))
        }
        Leg::Ellipse => {
            let arc = Ellipse2 {
                centre,
                principal: UnitVec2::chord(joint - centre).0,
                semi_u: radius,
                semi_v: 1.01 * radius,
                sweep,
            };
            (Segment::Ellipse(arc), arc.landing(joint))
        }
    };
    RawLoop::new([
        (at(host, -0.1), hosted(round, host)),
        (joint, segment),
        (end, Segment::Line),
    ])
}

/// **A crossing past a corner's band is refused, though the corner stands off
/// the arc by less than ε, where the lobe is past what the reader certifies**
/// (`ε/√2`). A stored corner may miss its arc by up to ε. A leg from 0.9ε
/// outside the arc, turned in, crosses it past the corner's band. *Not yet*
/// excused, as one from nearer is
/// (`a_crossing_that_closes_a_lobe_within_the_zero_is_the_corners`). From 0.9ε inside it
/// does not meet the arc again, and that loop validates, but that a box at
/// the finest band may leave it undecided. An ellipse's arc and a circle's
/// answer alike.
#[test]
fn a_crossing_past_a_corner_off_its_arc_does_not_validate() {
    let eps = Tol::witness().eps();
    let shallow = 30.0 * eps.sqrt();
    for round in [true, false] {
        for leg in [Leg::Line, Leg::Circle, Leg::Ellipse] {
            for (off, crosses) in [(0.9, true), (-0.9, false)] {
                let lp = from_a_corner_off(round, leg, off * eps, -shallow, shallow);
                for (lane, got) in numeric_lanes(&[lp]) {
                    let what = format!("{leg:?}, round {round}, {off}ε off, {lane}: {got:?}");
                    let unsettled = lane == "Interval"
                        && matches!(got, Err(ProfileError::MeetingUndecided { .. }));
                    assert!(got.is_err() == crosses || unsettled, "{what}");
                }
            }
        }
    }
}

/// **A crossing beside a corner is the corner's own where the two part by less
/// than ε before it**: the corner 0.1 to 0.7ε outside an ellipse's arc, and a
/// leg back that crosses the arc past the corner's band and runs on inside it. A
/// leg that parts from its arc by 1.2ε and crosses there does not validate.
///
/// *Not yet* of two ellipse arcs: the run between is read along a line or a circle
/// alone, so that leg may be refused, as is one from 0.9ε off.
#[test]
fn a_crossing_that_closes_a_lobe_within_the_zero_is_the_corners() {
    let eps = Tol::witness().eps();
    let shallow = 30.0 * eps.sqrt();
    for leg in [Leg::Line, Leg::Circle, Leg::Ellipse] {
        let of =
            |off: f64| validate::<f64>(&[from_a_corner_off(false, leg, off, -shallow, shallow)]);
        for off in [0.1, 0.5, 0.7] {
            let got = of(off * eps);
            let read = !matches!(leg, Leg::Ellipse);
            assert!(got.is_ok() || !read, "{leg:?}, {off}ε off: {got:?}");
        }
        let got = validate::<f64>(&[folded(false, leg, 1.2 * eps)]);
        assert!(got.is_err(), "{leg:?}, 1.2ε deep");
    }
}

/// **A corner known to a box hides no crossing that every point of the box
/// has, but one that closes a lobe within ε.** The leg of
/// [`from_a_corner_off`], back over the ellipse's arc from a corner outside it
/// that is a box a last digit wide. Each point of the box crosses the arc far
/// past the corner's band. From 0.5ε off the lobe is the corner's own. From
/// 0.9ε the reader does not certify it so, and the loop never validates, though
/// it may be left undecided.
#[test]
fn a_boxed_corner_hides_no_crossing_but_its_own() {
    let eps = Tol::witness().eps();
    let exact = <Interval as geom_core::Real>::from_f64;
    let host = bow(false);
    let on = at(host, 0.7);
    let (sin, cos) = 0.7_f64.sin_cos();
    let out = Vec2::new(host.semi_v * cos, host.semi_u * sin).normalize();
    let mut hidden = Vec::new();
    for off in [0.5, 0.9] {
        // The crossing stands `off / turn` zeros from the corner.
        for turn in [30.0, 100.0, 300.0].map(|k| k * eps.sqrt()) {
            if off / turn < 15.0 {
                continue;
            }
            let on_the_arc = from_a_corner_off(false, Leg::Line, 0.0, -turn, turn);
            let lp = stated::<Interval>(&on_the_arc);
            let mut table: Vec<_> = lp
                .vertices()
                .iter()
                .copied()
                .zip(lp.segments().iter().copied())
                .collect();
            let along = exact(off * eps);
            table[1].0 = Point2::new(
                exact(on.x) + along * exact(out.x),
                exact(on.y) + along * exact(out.y),
            );
            let plane = SketchPlane::<Interval>::xy();
            if Profile::new(plane, vec![RawLoop::new(table)])
                .validate(Tol::witness())
                .is_ok()
            {
                hidden.push((off, turn));
            }
        }
    }
    assert!(
        hidden.iter().all(|&(off, _)| off < CERTIFIED),
        "off by, turned by: {hidden:?}"
    );
}

/// **A crossing past a corner is the corner's own from a corner near its arc, and
/// refused from one past [`CERTIFIED`] of it, at every scalar.** Eight loops at the
/// finest tolerance, each an ellipse's arc from `first` to a corner up to 0.23 ε off
/// the arc as it is run, a line to `end`, and a line back; and each again with its
/// corner 0.85 ε off the same way. Seven of the lines cross the arc past their
/// corner, and until then the two part by at most what the corner is off. A box of no
/// width leaves the crossing's distance from the corner undecided, which is no answer
/// that there is none.
#[test]
fn a_crossing_whose_distance_a_box_leaves_open_is_the_corners_only_from_near_its_arc() {
    // The corners are off by a share of this ε, so at a coarser one they are
    // other loops.
    if Tol::witness().eps() > 1.4e-12 {
        return;
    }
    // `first`, the semi-axis along y, the sweep, the corner and `end`.
    let loops = [
        (
            [0.8346996074778441, 0.35099732671895406],
            0.6373593809488617,
            2.106323451495509,
            [-0.8995491781234495, 0.2784110065128952],
            [-0.8993507633573281, 0.2786710738911667],
        ),
        (
            [0.831934775230179, 1.0646955034184638],
            1.9188078482673414,
            0.5911149670909301,
            [0.3815481134461159, 1.7736480776717352],
            [1.5101797544549456, 0.8797622586073062],
        ),
        (
            [0.05886228363664082, 1.564608556564752],
            1.5673261235820815,
            2.135740797998219,
            [-0.8746668940322039, -0.7597213450504098],
            [-0.8786518226467016, -0.7476105105704289],
        ),
        (
            [0.8426265951836052, 0.6241080426573323],
            1.1589786644077071,
            2.3284624939830887,
            [-0.9702642355143617, 0.2805286568441054],
            [-0.9702622520677816, 0.28053787130181007],
        ),
        (
            [0.8103564857883377, -0.7143772034505027],
            1.2192044494255632,
            2.383183251197707,
            [-0.18527417436369245, 1.1980962017177048],
            [-0.18486585784871556, 1.1981896585277718],
        ),
        (
            [-0.6172429254690984, 1.4255471006267555],
            1.8118920850616536,
            1.9461653339679323,
            [-0.5057004899285596, -1.5631358144298637],
            [-0.5072333856484695, -1.561493042202847],
        ),
        (
            [-0.3091669872300857, 1.4967394171693567],
            1.5738456279587179,
            2.1864532354402684,
            [-0.5978549124866901, -1.2616014718319735],
            [-0.598034891961198, -1.2613901299993409],
        ),
        (
            [0.8774825260831827, 0.8533962620129427],
            1.7793597708898816,
            2.17979033837204,
            [-0.8953438409539028, 0.7924833884038652],
            [-0.8927343895460357, 0.8016234903988287],
        ),
    ];
    let eps = Tol::witness().eps();
    let mut past = 0;
    for ([a, b], semi_v, sweep, corner, end) in loops {
        let point = |[x, y]: [f64; 2]| p(x, y);
        let (first, corner) = (p(a, b), point(corner));
        // The arc is run through its first vertex. The way out of it at the corner, and
        // how far out the corner is.
        let (sin, cos) = (b / semi_v).atan2(a).sin_cos();
        let q = corner - (first - p(cos, semi_v * sin));
        let steep = Vec2::new(2.0 * q.x, 2.0 * q.y / (semi_v * semi_v));
        let off = (q.x * q.x + (q.y / semi_v).powi(2) - 1.0) / steep.norm();
        assert!(off.abs() < 0.3 * eps, "{first:?}: {off:e}");
        let moved = steep.normalize() * (0.85 * eps * off.signum() - off);
        // From there the line still crosses the ellipse ahead of it, or it does not.
        let (q, way) = (q + moved, point(end) - corner - moved);
        let level = q.x * q.x + (q.y / semi_v).powi(2) - 1.0;
        let half = q.x * way.x + q.y * way.y / (semi_v * semi_v);
        let crosses =
            half < 0.0 && half * half > level * (way.x * way.x + (way.y / semi_v).powi(2));
        past += usize::from(crosses);
        for (corner, sound) in [(corner, true), (corner + moved, !crosses)] {
            let arc = Segment::Ellipse(ellipse((0.0, 0.0), (1.0, semi_v), sweep));
            let table = [
                (first, arc),
                (corner, Segment::Line),
                (point(end), Segment::Line),
            ];
            // The verdict is the same from either end of the arc.
            for start in [0, 1] {
                let mut table = table;
                table.rotate_left(start);
                for (lane, got) in numeric_lanes(&[RawLoop::new(table)]) {
                    let what = format!("{lane}, from {start}, {first:?}: {got:?}");
                    let open = matches!(got, Err(ProfileError::MeetingUndecided { .. }));
                    if sound {
                        assert!(got.is_ok() || (open && lane == "Interval"), "{what}");
                    } else {
                        assert!(got.is_err(), "{what}");
                    }
                }
            }
        }
    }
    assert!(past >= 7, "{past} cross from a corner moved off");
}

/// **A leg that comes back to its arc within ε of their corner and only touches it is
/// refused**, as `seg` refuses one from a circle's arc: a circle's arc from a corner
/// inside the ellipse's, turned out by a share of `√ε`. *Not yet* the corner's own,
/// though the two part by less than a pair that crosses there does
/// (`work/ovoid/a-corners-own-crossing-is-refused-by-the-plane-reader.md`).
///
/// Red where a touch that the corner's stretch took in is passed as a crossing is.
#[test]
fn a_touch_beside_a_corner_is_no_crossing_of_the_corners() {
    let eps = Tol::witness().eps();
    for (off, turn) in [(-0.4, -0.2), (-0.4, -0.05), (-0.2, -0.3)] {
        let lp = from_a_corner_off(false, Leg::Circle, off * eps, turn * eps.sqrt(), 0.5);
        let got = validate::<f64>(&[lp]);
        assert!(
            matches!(got, Err(ProfileError::TangentialContact { .. })),
            "{off} off, turned {turn}: {got:?}"
        );
    }
}

/// **A crossing near the start of a wide ellipse arc is refused.** The arc
/// sweeps 6.06 radians. A circle's arc leaves its inside by the gap between its
/// ends, and on the way passes it by less than ε near its start: the two cross
/// twice there. No other two segments of the loop meet but at their corners.
#[test]
fn a_crossing_near_the_start_of_a_wide_ellipse_arc_does_not_validate() {
    // The two pass each other by a share of this ε.
    if Tol::witness().eps() != 1e-6 {
        return;
    }
    let (t0, t1) = (-2.5529747824346956, 3.5080413164177173);
    let wide = Ellipse2 {
        centre: p(-1.3550557548382551, -1.6395619299471416),
        principal: UnitVec2::of_angle(2.0191484906295036),
        semi_u: 0.7767057292540259,
        semi_v: 0.23301171877620777,
        sweep: t1 - t0,
    };
    let leaves = Arc2 {
        centre: p(-1.5244838497613127, -2.179026117490635),
        radius: 0.5661746976049092,
        sweep: -0.6725217329869573,
    };
    let lp = RawLoop::new([
        (
            p(-0.958445723290999, -2.165626855507607),
            Segment::Ellipse(wide),
        ),
        (p(-0.9654857754489197, -2.256837456090626), Segment::Line),
        (
            p(-1.0131968492027903, -1.9358401983508133),
            Segment::Arc(leaves),
        ),
        (p(-0.9730327040937345, -2.3073048068740474), Segment::Line),
        (p(-0.7, -2.2), Segment::Line),
    ]);
    for (lane, got) in numeric_lanes(&[lp]) {
        assert!(got.is_err(), "{lane}");
    }
}

/// **A smooth joint whose two bends agree is a joint.** A quarter of an ellipse
/// runs into a circle of its own end radius. The two curves stay in the band of
/// each other for long at any tolerance, and the two legs are on either side of a
/// line across the corner, so the loop validates.
///
/// **A fold whose two bends agree is undecided, and says what helps.** The circle
/// turns back along the ellipse instead. The corner is on both, so the refusal
/// offers neither a tolerance nor a move of the corner. With a circle a tenth
/// smaller the loop validates.
#[test]
fn a_joint_whose_bends_agree_validates_and_a_fold_says_to_change_a_radius() {
    let quarter = -core::f64::consts::FRAC_PI_2;
    let ellipse = (
        p(0.0, 0.5),
        Segment::Ellipse(ellipse((0.0, 0.0), (1.0, 0.5), quarter)),
    );
    let circle = |share: f64, sweep| {
        let radius = 0.25 * share;
        let centre = p(1.0 - radius, 0.0);
        let arc = Arc2 {
            centre,
            radius,
            sweep,
        };
        (radius, (p(1.0, 0.0), Segment::Arc(arc)))
    };
    let on = |share: f64| {
        let (r, circle) = circle(share, quarter);
        RawLoop::new([
            ellipse,
            circle,
            (p(1.0 - r, -r), Segment::Line),
            (p(1.0 - r, -1.0), Segment::Line),
            (p(-1.0, -1.0), Segment::Line),
            (p(-1.0, 0.5), Segment::Line),
        ])
    };
    let back = |share: f64| {
        let (r, circle) = circle(share, -quarter);
        RawLoop::new([
            ellipse,
            circle,
            (p(1.0 - r, r), Segment::Line),
            (p(0.0, 0.0), Segment::Line),
        ])
    };
    for lp in [on(1.0), on(0.9), back(0.9)] {
        for (lane, got) in numeric_lanes(&[lp]) {
            assert!(got.is_ok(), "{lane}: {got:?}");
        }
    }
    for (lane, got) in numeric_lanes(&[back(1.0)]) {
        let Err(refused @ ProfileError::MeetingUndecided { smooth: true, .. }) = got else {
            panic!("{lane}: {got:?}");
        };
        let said = refused.to_string();
        assert!(
            said.contains("by a per cent or more") && said.contains("on one tangent"),
            "{said}"
        );
        for not in ["tighten", "both"] {
            assert!(!said.contains(not), "{said}");
        }
    }
}

/// **However near the two bends are, and at any size, a smooth joint is a joint**:
/// the ellipse's quarter 1 by `q` and the circle of a share of its end radius, from
/// 1 cm to 10 m, and from an end radius of 40 ε, the circle's arc a quarter turn or as
/// short as an arc may be. A circle that runs round to cross the quarter again is
/// refused. One that stops 3 ε short of it is left undecided, and the refusal says that
/// the two come near each other farther along.
///
/// Red where the two legs are halved by one share: a short second leg is then refused.
#[test]
fn a_smooth_joint_of_any_two_bends_validates_unless_its_arcs_cross_again() {
    let quarter = -core::f64::consts::FRAC_PI_2;
    let eps = Tol::witness().eps();
    let joint = |size: f64, q: f64, radius: f64, sweep: f64| {
        let far = 2.0 * size.max(1.0);
        let ellipse = Segment::Ellipse(ellipse((0.0, 0.0), (size, size * q), quarter));
        let centre = p(size - radius, 0.0);
        let arc = Segment::Arc(Arc2 {
            centre,
            radius,
            sweep,
        });
        let out = Vec2::new(sweep.cos(), sweep.sin());
        RawLoop::new([
            (p(0.0, size * q), ellipse),
            (p(size, 0.0), arc),
            (centre + out * radius, Segment::Line),
            (centre + out * (radius + far), Segment::Line),
            (p(far, -4.0 * far), Segment::Line),
            (p(-far, -4.0 * far), Segment::Line),
            (p(-far, size * q), Segment::Line),
        ])
    };
    let sizes = [1e-2, 0.1, 1.0, 10.0].map(|size| (size, true));
    let ends = [40.0, 150.0, 1_000.0, 1e4].map(|zeros| (zeros * eps, false));
    let mut read = 0;
    for (length, whole) in sizes.into_iter().chain(ends) {
        for q in [0.9, 0.5, 0.1, 1e-3] {
            // Of a given size, or of a given radius at its end.
            let size = if whole { length } else { length / (q * q) };
            if size > 1e3 {
                continue;
            }
            for share in [0.5, 0.99, 1.0, 1.001, 1.1] {
                let radius = size * q * q * share;
                for long in [1.0, 0.3, 0.03, 3e-3, 3e-4] {
                    let sweep = quarter * long;
                    // One that bows by less is no arc, and refuses as that.
                    if radius * (1.0 - (0.5 * sweep).cos()) < 10.5 * eps {
                        continue;
                    }
                    read += 1;
                    for (lane, got) in numeric_lanes(&[joint(size, q, radius, sweep)]) {
                        let what = format!("{lane}, {size:e} by {q}, {radius:e} over {sweep}");
                        assert!(got.is_ok(), "{what}: {got:?}");
                    }
                }
            }
        }
    }
    assert!(read > 200, "{read} read");
    // A circle's arc from the same corner, and lines round from its end to the start.
    let round = |sweep: f64| {
        let arc = Arc2 {
            centre: p(0.55, 0.0),
            radius: 0.45,
            sweep,
        };
        let end = p(0.55 + 0.45 * sweep.cos(), 0.45 * sweep.sin());
        let quarter = Segment::Ellipse(ellipse((0.0, 0.0), (1.0, 0.5), quarter));
        let loops = RawLoop::new([
            (p(0.0, 0.5), quarter),
            (p(1.0, 0.0), Segment::Arc(arc)),
            (end, Segment::Line),
            (p(0.6, 1.0), Segment::Line),
        ]);
        (loops, end)
    };
    for (lane, got) in numeric_lanes(&[round(3.0 * quarter - 0.2).0]) {
        let crosses = matches!(
            got,
            Err(ProfileError::NonSimple {
                kind: ContactKind::Crossing,
                ..
            })
        );
        assert!(crosses, "{lane}: {got:?}");
    }
    // How far inside the ellipse the circle's arc ends, to first order.
    let inside = |sweep: f64| {
        let end = round(sweep).1;
        (1.0 - end.x * end.x - 4.0 * end.y * end.y) / (2.0 * end.x).hypot(8.0 * end.y)
    };
    let (mut short, mut past) = (2.0 * quarter, 3.0 * quarter - 0.2);
    for _ in 0..80 {
        let mid = 0.5 * (short + past);
        if inside(mid) > 3.0 * eps {
            short = mid;
        } else {
            past = mid;
        }
    }
    for (lane, got) in numeric_lanes(&[round(short).0]) {
        let Err(refused @ ProfileError::MeetingUndecided { smooth: true, .. }) = got else {
            panic!("{lane}: {got:?}");
        };
        let said = refused.to_string();
        assert!(
            said.ends_with("keep them from meeting again past it"),
            "{said}"
        );
    }
}

/// **An undecided pair elsewhere in a loop with a smooth joint keeps the
/// words of its own.** The quarter arc runs smoothly into a line, and the tip
/// of another line stops three zeros short of it.
#[test]
fn a_smooth_joint_speaks_for_its_own_pair_alone() {
    let short = 3.0 * Tol::witness().eps() / 0.6_f64.hypot(1.6);
    let quarter = ellipse((0.0, 0.0), (1.0, 0.5), -core::f64::consts::FRAC_PI_2);
    let lp = RawLoop::new([
        (p(0.0, 0.5), Segment::Ellipse(quarter)),
        (p(1.0, 0.0), Segment::Line),
        (p(1.0, -1.0), Segment::Line),
        (p(3.0, -1.0), Segment::Line),
        (p(3.0, 1.0), Segment::Line),
        (p(0.6 + 0.6 * short, 0.4 + 1.6 * short), Segment::Line),
        (p(0.0, 2.0), Segment::Line),
    ]);
    for (lane, got) in numeric_lanes(&[lp]) {
        let Err(refused @ ProfileError::MeetingUndecided { smooth: false, .. }) = got else {
            panic!("{lane}: {got:?}");
        };
        let said = refused.to_string();
        assert!(!said.contains("on one tangent"), "{said}");
    }
}

/// **A leg that leaves its corner tangent to the arc touches it there,
/// though the corner stands off the arc**: from up to ε inside, it is never
/// farther in than the corner, so where it comes out is no crossing, however
/// far along. With a line for the leg the loop validates, on an ellipse's
/// arc as on a circle's. A curved one that starts half an ε deep or more can be
/// undecided, and is named no meeting. **Turned out by a little it is the
/// same**: the corner then stands between two crossings that the curves part
/// by less than ε between, so the two are one touch, and it is the corner's.
#[test]
fn a_tangent_leg_from_a_corner_off_its_arc_is_no_crossing() {
    let eps = Tol::witness().eps();
    for round in [true, false] {
        for leg in [Leg::Line, Leg::Circle, Leg::Ellipse] {
            let offs = [-0.9, -0.1, -1e-6, 0.0, 1e-6, 0.1, 0.9].map(|off| (off, 0.0));
            let turned = [-0.5, -0.1].map(|off| (off, 0.3 * eps.sqrt()));
            for (off, turn) in offs.into_iter().chain(turned) {
                let lp = from_a_corner_off(round, leg, off * eps, turn, 0.8);
                for (lane, got) in numeric_lanes(&[lp]) {
                    let what = format!(
                        "{leg:?}, round {round}, {off}ε off, turned {turn:e}, {lane}: {got:?}"
                    );
                    let open = matches!(
                        got,
                        Err(ProfileError::MeetingUndecided { .. } | ProfileError::Escalated { .. })
                    );
                    let deep = !matches!(leg, Leg::Line) && off <= -0.5;
                    assert!(got.is_ok() || (open && deep), "{what}");
                }
            }
        }
    }
}

/// **Where a line comes back over a shallow hollow, the reader names one
/// meeting for the vertex and the crossing, and how they meet was not
/// read**: a meeting at a shared vertex is excused only where it took in
/// nothing else. Parting the two reads the crossing, and so does a tighter
/// tolerance, to which the same hollow is a deeper one. A looser one leaves
/// it in the band. The refusal offers the first two.
#[test]
fn a_joint_the_reader_cannot_say_more_of_is_unread() {
    let eps = Tol::witness().eps();
    let deep = |hollow: f64| numeric_lanes(&[folded(false, Leg::Line, hollow * eps)]);
    // An enclosure of the crossing is as wide as its rounding over the angle, so
    // at a fine band the gap there is left open.
    let undecided_at_a_fine_band = |lane: &str, got: &Result<(), ProfileError>| {
        let open = matches!(got, Err(ProfileError::MeetingUndecided { .. }));
        lane == "Interval" && eps < 1e-10 && open
    };
    for hollow in [12.0, 20.0, 50.0] {
        for (lane, got) in deep(hollow) {
            let what = format!("{hollow}ε, {lane}: {got:?}");
            if undecided_at_a_fine_band(lane, &got) {
                continue;
            }
            let Err(refused @ ProfileError::MeetingUnread { why, .. }) = &got else {
                panic!("{what}");
            };
            assert_eq!(*why, PairUnread::Kind, "{what}");
            let said = refused.to_string();
            assert!(
                said.contains("clearly part") && said.contains("tighten the tolerance"),
                "{said}"
            );
        }
    }
    for (lane, got) in deep(200.0) {
        if undecided_at_a_fine_band(lane, &got) {
            continue;
        }
        assert_eq!(said(&got), Some(Say::Crossing), "{lane}: {got:?}");
    }
    for (lane, got) in deep(2.0) {
        assert!(
            matches!(got, Err(ProfileError::MeetingUndecided { .. })),
            "{lane}: {got:?}"
        );
    }
}
