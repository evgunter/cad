//! **Whether two loops meet is one question** (`whether_loops_meet`,
//! `AtRestRead::LoopsMeet`): what its record holds where a hole draws level
//! with a wall that it stands clear of, and a counterexample search, that a
//! box which reads two loops apart has every member read them so and leave the
//! same, and that one which reads a meeting has no member read them apart.
//!
//! The search is on polygons and discs in one plane, at a scale of metres and
//! boxes to a millimetre: a hole beside a notched outline, often drawn level
//! with one of its corners or an edge of the band off it, both moving.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/validate.rs",
    "crates/topo/src/validate/loops_meet_rows.rs",
    "crates/topo/src/census.rs",
    "crates/geom/src/curves/on_carrier.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/geom-core/src/one_line.rs",
    "crates/geom-core/src/tolerance.rs",
];

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point3, Sign, Sym, SymBudget, SymRules, Tol, Vec3,
};
use test_utils::fuzz;

use super::{
    AtRestRead, EdgePair, MeetSegment, RingOuterVerdict, Window, lines_meet,
    ring_outer_contact_about_as, segments_meet, window,
};
use crate::Body;
use crate::entity::LoopKey;
use crate::euler::{MefSite, MevSite};
use crate::test_support_fixtures::{plant_disc_face, plant_ring_face};

/// A length at the nominal, and how fast it moves with the box's parameter.
type At = (f64, f64);

/// A hole.
#[derive(Clone, Debug)]
enum Hole {
    Polygon(Vec<(At, At)>),
    /// A whole circle: its centre and radius.
    Disc((At, At), At),
}

/// The lamina over `outline` with `hole` planted in it, at the parameter `s`,
/// and its outer loop and its hole.
fn holed<T: Decide + crate::props::AtRestPolicy>(
    outline: &[(At, At)],
    hole: &Hole,
    s: T,
) -> (Body<T>, LoopKey, LoopKey) {
    let tol = Tol::witness();
    let len = |(at, speed): At| T::from_f64(at) + T::from_f64(speed) * s;
    let point = |&(x, y): &(At, At)| Point3::new(len(x), len(y), T::zero());
    let outer: Vec<_> = outline.iter().map(point).collect();
    let mut body = Body::<T>::new();
    let seed = (body.mvfs(outer[0], geom_brep::FaceSense::ALONG)).unwrap();
    let site = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let first = body.mev_line(site, outer[1], tol).unwrap();
    let mut last = first;
    for &p in &outer[2..] {
        let (he1, he2) = (last.he_minus, last.he_minus);
        last = body.mev_line(MevSite::Fan { he1, he2 }, p, tol).unwrap();
    }
    let chords = MefSite::Chords {
        he1: last.he_minus,
        he2: first.he_plus,
    };
    let at = body.mef_chord(chords, tol).unwrap().he_plus;
    let r#loop = body.get_half_edge(at).unwrap().parent_loop;
    let face = body.get_loop(r#loop).unwrap().face;
    // The plane is the sketch's, which nothing moves.
    let plane = body.add_surface(geom::Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(T::zero(), T::zero(), T::zero()),
            Vec3::new(T::zero(), T::zero(), T::one()),
            Vec3::new(T::one(), T::zero(), T::zero()),
        ),
    });
    let mut held = Vec::new();
    for (_, f) in &mut body.faces {
        held.push(core::mem::replace(&mut f.surface, plane));
    }
    for old in held {
        body.surfaces.remove(old);
    }
    match hole {
        Hole::Polygon(rim) => {
            let rim: Vec<_> = rim.iter().map(point).collect();
            plant_ring_face(&mut body, at, &rim, tol);
        }
        Hole::Disc(centre, radius) => {
            plant_disc_face(&mut body, at, point(centre), len(*radius), tol);
        }
    }
    let f = body.get_face(face).unwrap();
    let (outer, ring) = (f.outer, f.rings[0]);
    (body, outer, ring)
}

/// What the door says of the pair in the sketch's plane, or in none, and what
/// it leaves.
fn read<T: geom::StoresFoot>(
    (body, outer, ring): &(Body<T>, LoopKey, LoopKey),
    planar: bool,
) -> (RingOuterVerdict, Recorded) {
    let band = Band::linear(Tol::witness()).unwrap();
    let normal = planar.then(|| Vec3::new(T::zero(), T::zero(), T::one()));
    let bracket = Bracket::open();
    let got = ring_outer_contact_about_as(body, *outer, *ring, normal, band);
    (got, bracket.finish())
}

/// The scalar a box replays in, where two points that are one expression are
/// one point.
type Lane = Sym<Interval>;

/// [`read`] over the box `s = 0 ± half`.
fn over(outline: &[(At, At)], hole: &Hole, half: f64) -> (RingOuterVerdict, Recorded) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (got, _) = with_session_rules(budget, SymRules::shipped(), || {
        let s = ParamSymbol::new(test_utils::symbol_id("s"));
        let s = Lane::param(s, Interval::from_bounds(-half, half));
        read(&holed(outline, hole, s), true)
    });
    got
}

/// The record's verdicts, each under its name.
fn answers(record: &Recorded) -> Vec<(geom_core::Predicate, Sign)> {
    let of = |v: &geom_core::k_stats::Verdict| (v.predicate, v.sign);
    record.verdicts.iter().map(of).collect()
}

const fn k(at: f64) -> At {
    (at, 0.0)
}

const fn m(at: f64) -> At {
    (at, 1.0)
}

/// The L `(0,0) (5,0) (5,2) (4,2) (4,3) (0,3)`.
fn an_l() -> Vec<(At, At)> {
    [
        (0.0, 0.0),
        (5.0, 0.0),
        (5.0, 2.0),
        (4.0, 2.0),
        (4.0, 3.0),
        (0.0, 3.0),
    ]
    .map(|(x, y)| (k(x), k(y)))
    .to_vec()
}

/// **A hole that draws level with a wall leaves the answer alone**: a round
/// one whose top draws level with the L's shelf, 3 m from it, so that its
/// circle touches the shelf's line and no part of the shelf; and a square one
/// whose side runs along the line of the L's wall, half a metre short of it.
/// Over boxes to a millimetre the pair is apart, with nothing left undecided,
/// and the record is every member's.
///
/// Red with the arms' readings on the record, and with what they leave
/// undecided kept beside the answer.
#[test]
fn a_hole_level_with_a_wall_leaves_the_answer_alone() {
    let square = [(3.0, 1.0), (4.0, 1.0), (4.0, 1.5), (3.0, 1.5)];
    for hole in [
        Hole::Disc((k(1.0), m(1.6)), k(0.4)),
        Hole::Polygon(square.map(|(x, y)| (m(x), k(y))).to_vec()),
    ] {
        for half in [1e-9, 1e-6, 1e-3] {
            let (said, record) = over(&an_l(), &hole, half);
            assert!(
                matches!(said, RingOuterVerdict::Disjoint) && record.escalations.is_empty(),
                "{hole:?} ±{half:e}: {said:?} {record:?}"
            );
            assert_eq!(
                answers(&record),
                [(AtRestRead::LoopsMeet.erased(), Sign::Negative)]
            );
            for s in [-half, 0.0, half] {
                let (own, left) = read(&holed(&an_l(), &hole, s), true);
                assert!(matches!(own, RingOuterVerdict::Disjoint), "{own:?} at {s}");
                assert_eq!(left.verdicts, record.verdicts, "{hole:?} at {s}");
            }
        }
    }
}

/// **A crossing with no plane to read it in is read in space**: a round
/// hole crosses the L's outer wall between its vertices, and the reading of
/// two spans' meetings finds it with the face's plane withheld, as it does
/// on a curved face. The hole well inside stands apart by the same reading.
#[test]
fn a_crossing_with_no_plane_to_read_it_in_is_read_in_space() {
    let read_at = |x: f64, planar: bool| {
        let hole = Hole::Disc((k(x), k(1.0)), k(0.4));
        read(&holed::<f64>(&an_l(), &hole, 0.0), planar)
    };
    for planar in [true, false] {
        let (met, record) = read_at(5.2, planar);
        assert!(matches!(met, RingOuterVerdict::Contact(_)), "{met:?}");
        assert_eq!(
            answers(&record),
            [(AtRestRead::LoopsMeet.erased(), Sign::Positive)]
        );
        let (apart, record) = read_at(4.0, planar);
        assert!(matches!(apart, RingOuterVerdict::Disjoint), "{apart:?}");
        assert_eq!(
            answers(&record),
            [(AtRestRead::LoopsMeet.erased(), Sign::Negative)]
        );
    }
}

/// **A corner inside a wall's end by two legs of the band is not cleared.**
/// The hole's corner stands 0.9ε off the L's wall and 9.99ε along it from its
/// end: on the wall, within the zero, at a place along it that is in band. Its
/// straight distance from the wall's end is 10.03ε, which reads decided apart,
/// so the two corners' gap does not stand in for the place along the wall.
///
/// Red with an undecided place along an edge taken as a miss
/// (`vertex_on_edge_interior`): then another arm speaks, if any does.
#[test]
fn a_corner_two_legs_of_the_band_inside_a_walls_end_is_refused_at_its_place() {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let corner = (k(4.0 - 0.9 * eps), k(2.0 + 9.99 * eps));
    let hole = Hole::Polygon(vec![corner, (k(3.0), k(2.5)), (k(3.0), k(2.2))]);
    let (said, _) = read(&holed::<f64>(&an_l(), &hole, 0.0), true);
    let RingOuterVerdict::Escalated(source) = said else {
        panic!("{said:?}");
    };
    assert_eq!(
        source.predicate,
        Some(AtRestRead::RingSegmentSide.erased()),
        "{source:?}"
    );
}

/// **Two corners in band from each other are refused at their gap**: the
/// hole's corner stands 5ε from the L's inner one, along the diagonal that
/// parts the two walls there, so each wall's end is the nearest thing to it.
///
/// Red with arm 1's undecided gap let pass: then another arm speaks, if any
/// does.
#[test]
fn two_corners_in_band_from_each_other_are_refused_at_their_gap() {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let off = 5.0 * eps * core::f64::consts::FRAC_1_SQRT_2;
    let corner = (k(4.0 - off), k(2.0 - off));
    let hole = Hole::Polygon(vec![corner, (k(3.0), k(1.5)), (k(3.5), k(1.0))]);
    let (said, _) = read(&holed::<f64>(&an_l(), &hole, 0.0), true);
    let RingOuterVerdict::Escalated(source) = said else {
        panic!("{said:?}");
    };
    assert_eq!(
        source.predicate,
        Some(AtRestRead::RingVertexGap.erased()),
        "{source:?}"
    );
}

/// **An end whose side of the other's line is undecided leaves the segment
/// pair undecided** ([`lines_meet`]), asked of the pair alone: a segment that
/// ends 5ε short of the middle of another, square to it. The arms before it
/// read that end against the other edge too, and refuse this body first.
///
/// Red with an undecided side taken as apart.
#[test]
fn an_end_in_band_of_a_segments_line_leaves_the_pair_undecided() {
    let band = Band::linear(Tol::witness()).unwrap();
    let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let side = |a: Point3<f64>, b| (a, b, geom_core::UnitVec3::squared(b - a));
    let floor = side(at(0.0, 0.0), at(1.0, 0.0));
    let post = side(at(0.5, 5.0 * band.zero()), at(0.5, 1.0));
    let normal = Vec3::new(0.0, 0.0, 1.0);
    for (first, second) in [(floor, post), (post, floor)] {
        let EdgePair::Unsure(source) = lines_meet(first, second, normal, band) else {
            panic!("the pair is decided");
        };
        assert_eq!(source.predicate, Some(AtRestRead::RingMeetSide.erased()));
    }
}

/// **One segment's two ends to one side of the other answer past an end that
/// is undecided** ([`lines_meet`]), and leave nothing open: a segment that
/// climbs away from 5ε over the other's line, half a metre short of it. Their
/// spans overlap on either one's axis, so the gap does not answer.
///
/// Red with the undecided side left on the record.
#[test]
fn a_side_left_undecided_is_dropped_where_the_other_segments_ends_part_the_two() {
    let band = Band::linear(Tol::witness()).unwrap();
    let at = |x: f64, y: f64| Point3::new(x, y, 0.0);
    let side = |a: Point3<f64>, b| (a, b, geom_core::UnitVec3::squared(b - a));
    let floor = side(at(0.0, 0.0), at(1.0, 0.0));
    let ramp = side(at(-0.5, 5.0 * band.zero()), at(0.5, 1.0));
    let normal = Vec3::new(0.0, 0.0, 1.0);
    for (first, second) in [(floor, ramp), (ramp, floor)] {
        let bracket = Bracket::open();
        let pair = lines_meet(first, second, normal, band);
        let record = bracket.finish();
        assert!(matches!(pair, EdgePair::Apart), "the two are not apart");
        assert!(record.escalations.is_empty(), "{record:?}");
    }
}

/// **A point 5ε past a straight edge's end leaves its place undecided**
/// ([`window`]), at either end.
///
/// Red with an undecided span taken as past the end.
#[test]
fn a_point_in_band_past_a_straight_edges_end_is_not_past_it() {
    let band = Band::linear(Tol::witness()).unwrap();
    let at = |x: f64| Point3::new(x, 0.0, 0.0);
    let edge = MeetSegment::Line {
        a: at(0.0),
        b: at(1.0),
        dir: geom_core::UnitVec3::squared(at(1.0) - at(0.0)),
    };
    for x in [-5.0 * band.zero(), 1.0 + 5.0 * band.zero()] {
        let Window::Unsure(source) = window(edge, at(x), band) else {
            panic!("the place is decided at {x}");
        };
        assert_eq!(source.predicate, Some(AtRestRead::RingMeetSpan.erased()));
    }
}

/// **Two circles of one radius whose centres stand 5ε apart are not told
/// apart** ([`segments_meet`]), asked of the two alone: they cross, by less
/// than the band says. The vertex arms read such a pair first, and refuse it.
///
/// Red with the centres' undecided distance taken as one circle's.
#[test]
fn two_circles_in_band_of_one_centre_are_not_apart() {
    let band = Band::linear(Tol::witness()).unwrap();
    let whole = |x: f64| {
        let centre = Point3::new(x, 0.0, 0.0);
        let (axis, seam) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let one = geom_core::Size::fixture(1.0);
        let geom::Curve3::Circle(circle) = geom::Curve3::circle(centre, axis, one, seam) else {
            unreachable!("a circle")
        };
        MeetSegment::Arc {
            circle,
            t0: 0.0,
            t1: core::f64::consts::TAU,
        }
    };
    let normal = Vec3::new(0.0, 0.0, 1.0);
    let pair = segments_meet(whole(0.0), whole(5.0 * band.zero()), normal, band);
    assert!(matches!(pair, EdgePair::Unsure(_)), "the pair is decided");
}

/// A pair of edges read over the box `s = 0 ± half` on its own, with whether
/// all that it left undecided is final.
fn pair_over(half: f64, pair: impl FnOnce(Lane) -> EdgePair) -> (EdgePair, bool) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let s = ParamSymbol::new(test_utils::symbol_id("s"));
        let s = Lane::param(s, Interval::from_bounds(-half, half));
        let bracket = Bracket::open();
        let read = pair(s);
        let left = bracket.finish().escalations;
        assert!(!left.is_empty(), "nothing is undecided");
        (read, left.iter().all(|e| e.source.terminal_sliver))
    })
    .0
}

/// **Two level edges' refusal rests on the gap between them** ([`lines_meet`]):
/// 5ε apart across, which no box narrows, and along by a gap that is in band
/// over the box and clear at its end, where the two read apart. So the pair is
/// not refused for good.
///
/// Red with the undecided gap dropped by a refusal.
#[test]
fn a_refusal_of_two_level_edges_rests_on_their_gap() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    fn pair<T: Decide>(s: T, eps: f64, band: Band) -> EdgePair {
        let at = |x: f64, y: f64| Point3::new(T::from_f64(x), T::from_f64(y), T::zero());
        let along = Vec3::new(s, T::zero(), T::zero());
        let side = |a: Point3<T>, b| (a, b, geom_core::UnitVec3::squared(b - a));
        let first = side(at(0.0, 0.0), at(1.0, 0.0));
        let start = 1.0 + 6.0 * eps;
        let second = side(
            at(start, 5.0 * eps) + along,
            at(start + 1.0, 5.0 * eps) + along,
        );
        lines_meet(
            first,
            second,
            Vec3::new(T::zero(), T::zero(), T::one()),
            band,
        )
    }
    let half = 5.0 * eps;
    let (over_box, last) = pair_over(half, |s| pair(s, eps, band));
    let EdgePair::Unsure(source) = over_box else {
        panic!("the pair is decided");
    };
    assert_eq!(source.predicate, Some(AtRestRead::RingMeetSide.erased()));
    assert!(source.terminal_sliver, "the side's own: {source:?}");
    assert!(!last, "the gap is not among what is left");
    assert!(matches!(pair(half, eps, band), EdgePair::Apart));
}

/// **Two circles' refusal at their centres rests on their radii too**
/// ([`segments_meet`]): the centres 5ε apart, which no box narrows, and radii
/// whose difference is in band over the box and past it at its end, where the
/// one lies inside the other. So the pair is not refused for good.
///
/// Red with the undecided radii dropped by that refusal.
#[test]
fn a_refusal_at_two_centres_rests_on_the_radii() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    fn pair<T: geom::StoresFoot>(s: T, eps: f64, band: Band) -> EdgePair {
        let (zero, one) = (T::zero(), T::one());
        let up = Vec3::new(zero, zero, one);
        let whole = |x: f64, radius: T| {
            let centre = Point3::new(T::from_f64(x), zero, zero);
            let seam = Vec3::new(one, zero, zero);
            let radius = geom_core::Size::fixture(radius);
            let geom::Curve3::Circle(circle) = geom::Curve3::circle(centre, up, radius, seam)
            else {
                unreachable!("a circle")
            };
            MeetSegment::Arc {
                circle,
                t0: zero,
                t1: T::tau(),
            }
        };
        let less = T::from_f64(1.0 - 10.0 * eps) - s;
        segments_meet(whole(0.0, one), whole(5.0 * eps, less), up, band)
    }
    let half = 8.0 * eps;
    let (over_box, last) = pair_over(half, |s| pair(s, eps, band));
    assert!(
        matches!(over_box, EdgePair::Unsure(_)),
        "the pair is decided"
    );
    assert!(!last, "the radii are not among what is left");
    assert!(matches!(pair(half, eps, band), EdgePair::Apart));
}

/// **A hole that reaches the outline over part of a box is refused there, and
/// not as final**: a square hole's side from a millimetre inside the outline's
/// to on it.
#[test]
fn a_hole_that_reaches_the_outline_at_one_end_is_undecided() {
    let half = 1e-3;
    let square = [(m(half), 1.0), (m(1.0), 1.0), (m(1.0), 2.0), (m(half), 2.0)];
    let hole = Hole::Polygon(square.map(|(x, y)| (x, k(y))).to_vec());
    let (said, record) = over(&an_l(), &hole, half);
    let RingOuterVerdict::Escalated(source) = said else {
        panic!("{said:?}");
    };
    assert!(!source.terminal_sliver && !record.escalations[0].source.terminal_sliver);
    let (end, _) = read(&holed(&an_l(), &hole, -half), true);
    assert!(matches!(end, RingOuterVerdict::Contact(_)), "{end:?}");
}

/// **A refusal is final only where nothing else was left open**: a disc whose
/// top stands 5ε under the outline's upper side at every member, over a step
/// in the lower side whose top moves through the disc's lowest point. With a
/// step that stays clear the refusal is final, since no box narrows the upper
/// side's reading. With the one that moves it is on the upper side still, and
/// not final: a member whose step cuts the disc reads a meeting.
///
/// Red with the first pair's own finality told to the caller.
#[test]
fn a_refusal_beside_another_open_pair_is_not_final() {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let (r, half) = (0.4, 1e-3);
    let top = 3.0 - 5.0 * eps;
    let hole = Hole::Disc((k(1.5), k(top - r)), k(r));
    for (step, last) in [(k(1.0), true), (m(top - 2.0 * r), false)] {
        let outline = [
            (k(5.0), k(3.0)),
            (k(0.0), k(3.0)),
            (k(0.0), k(0.0)),
            (k(1.0), k(0.0)),
            (k(1.0), step),
            (k(2.0), step),
            (k(2.0), k(0.0)),
            (k(5.0), k(0.0)),
        ];
        let (said, record) = over(&outline, &hole, half);
        let RingOuterVerdict::Escalated(source) = said else {
            panic!("{said:?}");
        };
        assert_eq!(source.predicate, Some(AtRestRead::RingMeetReach.erased()));
        assert!(source.in_band(), "the upper side's: {source:?}");
        assert_eq!(source.terminal_sliver, last, "{source:?}");
        assert_eq!(record.escalations.len(), 1, "{record:?}");
        assert_eq!(record.escalations[0].source.terminal_sliver, last);
        let (end, _) = read(&holed(&outline, &hole, half), true);
        assert_eq!(
            matches!(end, RingOuterVerdict::Contact(_)),
            !last,
            "{end:?}"
        );
    }
}

/// **A box answers two loops as every member of it does**, over drawn
/// outlines and holes, often level with a corner or an edge of the band off
/// it. A box that reads the pair apart has each of nine members read it
/// apart and leave the box's record. A box that reads a meeting has no
/// member read the pair apart, and a member that reads the meeting too
/// leaves the box's record. A box that is refused for good has no member
/// answer. Red where a box certifies over a member that
/// answers otherwise, and where the pair's record is a fact of the member
/// and not of the box.
#[test]
fn a_box_answers_two_loops_as_every_member_does() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut rng = fuzz::start("loops-meet");
    let (mut apart, mut met, mut aside, mut refused) = (0, 0, 0, 0);
    for _ in 0..fuzz::scaled(100) {
        let speed = |rng: &mut fuzz::Rng| [0.0, 0.0, 1.0, -1.0][rng.below(4)];
        // A notched outline, its notch cut from a corner or from a side, and
        // some corners off the axes.
        let (w, h) = (rng.range(2.0, 5.0), rng.range(2.0, 5.0));
        let (a, b) = (rng.range(0.3, 0.9) * w, rng.range(0.3, 0.9) * h);
        let (va, vb) = (speed(&mut rng), speed(&mut rng));
        let lean = if rng.below(3) == 0 {
            rng.range(-0.2, 0.2)
        } else {
            0.0
        };
        let outline: Vec<(At, At)> = if rng.below(2) == 0 {
            vec![
                (k(0.0), k(0.0)),
                (k(w), k(0.0)),
                (k(w), (b, vb)),
                ((a, va), (b + lean, vb)),
                ((a + lean, va), k(h)),
                (k(0.0), k(h)),
            ]
        } else {
            let c = a * rng.range(0.2, 0.8);
            vec![
                (k(0.0), k(0.0)),
                (k(w), k(0.0)),
                (k(w), k(h)),
                ((a, va), k(h)),
                ((a, va), (b, vb)),
                ((c + lean * 0.2, va), (b, vb)),
                ((c, va), k(h)),
                (k(0.0), k(h)),
            ]
        };
        // A place, often level with a corner or about a band off it.
        let near = |rng: &mut fuzz::Rng, x: bool, over: f64| -> At {
            let off = [0.0, 0.5, 1.0, 5.0, 10.0, 11.0, 100.0][rng.below(7)]
                * eps
                * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let (cx, cy) = outline[rng.below(outline.len())];
            let (at, v) = if x { cx } else { cy };
            match rng.below(3) {
                0 => (rng.range(0.0, over), speed(rng)),
                1 => (at + off, v),
                _ => (at + off, speed(rng)),
            }
        };
        let half = [3.0 * eps, 100.0 * eps, 1e-6, 1e-3][rng.below(4)];
        let hole = if rng.below(2) == 0 {
            // One side or the centre level with a corner.
            let r = rng.log_uniform(0.02, 1.5);
            let edge = near(&mut rng, true, w);
            let side = [-1.0, 0.0, 1.0][rng.below(3)];
            let y = near(&mut rng, false, h);
            let up = [-1.0, 0.0, 1.0][rng.below(3)];
            Hole::Disc(((edge.0 + side * r, edge.1), (y.0 + up * r, y.1)), k(r))
        } else {
            let (x0, y0) = (near(&mut rng, true, w), near(&mut rng, false, h));
            // The far sides are drawn level too, or a short way on.
            let far = |rng: &mut fuzz::Rng, near_side: At, x: bool, over: f64| -> At {
                if rng.below(2) == 0 {
                    return near(rng, x, over);
                }
                let step = rng.log_uniform(0.02, 1.0) * [-1.0, 1.0][rng.below(2)];
                (near_side.0 + step, near_side.1)
            };
            let (x1, y1) = (far(&mut rng, x0, true, w), far(&mut rng, y0, false, h));
            let wide = |p: At, q: At| (p.0 - q.0).abs() > 0.01 + 2.0 * half;
            if !wide(x0, x1) || !wide(y0, y1) {
                continue;
            }
            let mut rim = vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
            rim.truncate(3 + rng.below(2));
            Hole::Polygon(rim)
        };
        // The fixture's strut runs from a corner of the outline's last side to
        // the hole's first, and needs a length.
        let (hx, hy) = match &hole {
            Hole::Polygon(rim) => (rim[0].0.0, rim[0].1.0),
            Hole::Disc((x, y), radius) => (x.0 + radius.0, y.0),
        };
        let clear = |&((x, _), (y, _)): &(At, At)| (x - hx).hypot(y - hy) > 0.01 + 4.0 * half;
        if ![0, outline.len() - 1].iter().all(|&i| clear(&outline[i])) {
            continue;
        }
        let (said, record) = over(&outline, &hole, half);
        let answer = |v: &RingOuterVerdict| match v {
            RingOuterVerdict::Disjoint => Some(false),
            RingOuterVerdict::Contact(_) => Some(true),
            RingOuterVerdict::Escalated(_) | RingOuterVerdict::Unread(_) => None,
        };
        let Some(meets) = answer(&said) else {
            // A final refusal says that no narrower box answers.
            let last = |v: &RingOuterVerdict| matches!(v, RingOuterVerdict::Escalated(e) if e.terminal_sliver);
            if last(&said) {
                refused += 1;
                for i in -4..=4 {
                    let s = half * f64::from(i) / 4.0;
                    let (own, _) = read(&holed(&outline, &hole, s), true);
                    assert_eq!(
                        answer(&own),
                        None,
                        "{outline:?} {hole:?} over ±{half:e} is refused for good, and at {s:e} \
                         {own:?} — {}",
                        fuzz::replay()
                    );
                }
            }
            continue;
        };
        assert!(record.escalations.is_empty(), "{record:?}");
        apart += usize::from(!meets);
        met += usize::from(meets);
        aside += usize::from(half > 1e-7);
        for i in -4..=4 {
            let s = half * f64::from(i) / 4.0;
            let (own, left) = read(&holed(&outline, &hole, s), true);
            // A meeting at the band's very edge may round past it at a member,
            // which then refuses too: never apart. Where the member answers,
            // it answers alike and leaves the box's record.
            let holds = match answer(&own) {
                Some(own) => own == meets && left.verdicts == record.verdicts,
                None => meets,
            };
            assert!(
                holds,
                "{outline:?} {hole:?} over ±{half:e} says {said:?}, and at {s:e} {own:?} with \
                 {left:?} — {}",
                fuzz::replay()
            );
        }
    }
    eprintln!(
        "loops-meet: {apart} apart, {met} met, {aside} over a box wider than 1e-7, {refused} refused \
         for good"
    );
}
