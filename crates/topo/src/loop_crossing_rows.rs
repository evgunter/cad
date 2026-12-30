//! **Tier 3 reads a planar face's boundary against itself**
//! ([`crate::loop_crossing`]): one row per place a boundary meets itself,
//! each with both verdicts, and what the at-rest gate does with a touch.
//! A crossing refuses `LoopCrossesItself` at tier 3 whatever the body
//! records; a touch passes tier 3, is handed on, and refuses at the gate
//! unless a record backs it. The one-point-key pinch is the corner arm's
//! (`validate`'s rows).
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use geom::Curve3;
use geom_core::k_stats::{Bracket, CandidateRead};
use geom_core::{Band, Interval, Point3, Size, Tol, Vec3};

use crate::cell::Cell;
use crate::euler::{MefSite, MevSite};
use crate::props::AtRestPolicy;
use crate::rest_facts::{Coincidences, SelfTouch};
use crate::test_support_fixtures::{plane_every_face, prism, share_a_point_key};
use crate::{
    Body, Built, CensusContact, EdgeKey, LoopKey, SelfMeetingUnread, ValidationError, VertexKey,
};

fn tol() -> Tol {
    Tol::witness()
}

/// A conic of the `z = 0` plane: its centre, its semi-axes along `x` and
/// `y`, whether it runs counter-clockwise seen from `+z`, and which way
/// along `x` (`±1`) its parameter 0 stands. A circle where the two axes
/// are one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Conic {
    center: (f64, f64),
    axes: (f64, f64),
    ccw: bool,
    x: f64,
}

impl Conic {
    fn carrier<T: AtRestPolicy>(self) -> Curve3<T> {
        let f = T::from_f64;
        let center = Point3::new(f(self.center.0), f(self.center.1), f(0.0));
        let axis = Vec3::new(f(0.0), f(0.0), f(if self.ccw { 1.0 } else { -1.0 }));
        let u_ref = Vec3::new(f(self.x), f(0.0), f(0.0));
        let (a, b) = self.axes;
        if a.to_bits() == b.to_bits() {
            return Curve3::circle(center, axis, Size::fixture(f(a)), u_ref);
        }
        let axes = (Size::fixture(f(a)), Size::fixture(f(b)));
        Curve3::ellipse(center, axis, axes.0, axes.1, u_ref).unwrap()
    }
}

/// An edge of an outline drawn on an arc: the edge's index, its carrier
/// and its span.
pub(crate) type Arc = (usize, Conic, (f64, f64));

/// The circle of radius `r` about `(0, y)`, its parameter 0 along `x`;
/// `ccw` or clockwise seen from `+z`.
const fn circle(y: f64, r: f64, ccw: bool, x: f64) -> Conic {
    let (center, axes) = ((0.0, y), (r, r));
    Conic {
        center,
        axes,
        ccw,
        x,
    }
}

/// The ellipse of semi-axes `axes` about `(0, y)`, counter-clockwise from
/// `+x`.
const fn ellipse(y: f64, axes: (f64, f64)) -> Conic {
    let (center, ccw, x) = ((0.0, y), true, 1.0);
    Conic {
        center,
        axes,
        ccw,
        x,
    }
}

/// A sheet on the `z = 0` plane: two faces whose loops run around
/// `outline`, each planed through its corners, edge `i` running from
/// `outline[i]` to the next corner, on a chord or on its arc of `arcs`.
pub(crate) fn sheet(
    outline: &[(f64, f64)],
    arcs: &[Arc],
) -> (Body<f64>, Vec<VertexKey>, Vec<EdgeKey>) {
    sheet_at(outline, arcs)
}

/// The two faces around `outline` in `z = 0`, on chords, with no plane
/// yet: the first's loop runs as `outline` does, the other's back.
pub(crate) fn outlined_at<T: AtRestPolicy>(
    outline: &[(f64, f64)],
) -> (Body<T>, Vec<VertexKey>, Vec<EdgeKey>) {
    let f = T::from_f64;
    let corners: Vec<_> = outline.iter().map(|&(x, y)| (f(x), f(y))).collect();
    outlined_through(&corners)
}

/// [`outlined_at`] through corners of a scalar.
fn outlined_through<T: AtRestPolicy>(
    outline: &[(T, T)],
) -> (Body<T>, Vec<VertexKey>, Vec<EdgeKey>) {
    let (tol, zero) = (tol(), T::from_f64(0.0));
    let p = |k: usize| Point3::new(outline[k].0, outline[k].1, zero);
    let mut body = Body::<T>::new();
    let seed = body.mvfs(p(0), geom_brep::FaceSense::ALONG).unwrap();
    let r#loop = seed.r#loop;
    let first = body.mev_line(MevSite::Lone { r#loop }, p(1), tol).unwrap();
    let mut prev = first;
    let mut edges = vec![prev.edge];
    let mut corners = vec![seed.vertex, prev.vertex];
    for k in 2..outline.len() {
        let (he1, he2) = (prev.he_minus, prev.he_minus);
        prev = body.mev_line(MevSite::Fan { he1, he2 }, p(k), tol).unwrap();
        edges.push(prev.edge);
        corners.push(prev.vertex);
    }
    let close = body
        .mef_chord(
            MefSite::Chords {
                he1: prev.he_minus,
                he2: first.he_plus,
            },
            tol,
        )
        .unwrap();
    edges.push(close.edge);
    (body, corners, edges)
}

/// [`sheet`] at a scalar.
fn sheet_at<T: AtRestPolicy>(
    outline: &[(f64, f64)],
    arcs: &[Arc],
) -> (Body<T>, Vec<VertexKey>, Vec<EdgeKey>) {
    let f = T::from_f64;
    let corners: Vec<_> = outline.iter().map(|&(x, y)| (f(x), f(y))).collect();
    sheet_through(&corners, arcs)
}

/// [`sheet`] through corners of a scalar.
fn sheet_through<T: AtRestPolicy>(
    outline: &[(T, T)],
    arcs: &[Arc],
) -> (Body<T>, Vec<VertexKey>, Vec<EdgeKey>) {
    let (tol, f) = (tol(), T::from_f64);
    let (mut body, corners, edges) = outlined_through(outline);
    plane_every_face(&mut body, tol);
    for (edge, conic, (param_start, param_end)) in arcs {
        let he = body.get_edge(edges[*edge]).unwrap().he_plus;
        let r#loop = body.get_half_edge(he).unwrap().parent_loop;
        let face = body.get_loop(r#loop).unwrap().face;
        let chart = body.get_face(face).unwrap().surface;
        body.set_edge_curve(
            edges[*edge],
            geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart(chart),
                carrier: geom_brep::StatedCurve::new(conic.carrier()),
                param_start: f(*param_start),
                param_end: f(*param_end),
            },
            tol,
        )
        .unwrap();
    }
    (body, corners, edges)
}

/// The self-meeting arm's words on `body`, and the touches tier 3 hands
/// on, once each.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
fn arm<T: geom_core::Bounds + AtRestPolicy>(
    body: &Body<T>,
) -> (Vec<ValidationError>, Vec<CensusContact>) {
    let mut handed = Coincidences::default();
    let (errors, _) = crate::validate::tier3_local_checks_marked(
        body.into(),
        &mut slotmap::SecondaryMap::new(),
        &mut crate::Tier3Facts::default(),
        &mut handed,
        tol(),
        crate::validate::PlusVCheck::NotMade,
        <T as crate::props::AtRestPolicy>::offset_fit_lane(),
    );
    let words = errors
        .into_iter()
        .filter(|e| {
            matches!(
                e,
                ValidationError::LoopCrossesItself { .. }
                    | ValidationError::LoopSelfMeetingUndecided { .. }
                    | ValidationError::PinchCornerCrossed { .. }
                    | ValidationError::PinchCornerEscalated { .. }
            )
        })
        .collect();
    let touches = handed.into_touches();
    (
        words,
        touches
            .into_iter()
            .map(|SelfTouch { contact, .. }| contact)
            .collect(),
    )
}

/// Each of `body`'s two faces refuses once, and one of them names two
/// parts of `among` (each names the first crossing its own walk meets, and
/// the two walk the boundary opposite ways).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
#[track_caller]
fn crosses<T: geom_core::Bounds + AtRestPolicy>(label: &str, body: &Body<T>, among: &[Cell]) {
    let (words, _) = arm(body);
    assert_eq!(words.len(), 2, "{label}: one refusal per face: {words:?}");
    let mut named = false;
    for word in &words {
        let ValidationError::LoopCrossesItself {
            face,
            r#loop,
            parts,
        } = word
        else {
            panic!("{label}: a crossing: {word:?}");
        };
        assert_eq!(body.get_loop(*r#loop).unwrap().face, *face, "{label}");
        named |= parts.iter().all(|part| among.contains(part));
    }
    assert!(named, "{label}: two of {among:?}: {words:?}");
}

/// Tier 3 passes both faces and hands on exactly `expected`.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
#[track_caller]
fn touches<T: geom_core::Bounds + AtRestPolicy>(
    label: &str,
    body: &Body<T>,
    expected: &[CensusContact],
) {
    let (words, mut found) = arm(body);
    assert_eq!(words, vec![], "{label}: a touch is no refusal");
    let mut expected = expected.to_vec();
    let spell = |c: &CensusContact| format!("{c:?}");
    found.sort_by_key(spell);
    expected.sort_by_key(spell);
    assert_eq!(found, expected, "{label}: the touches handed on");
}

/// A slab with an arm over it whose tip comes down on the slab's top at
/// `(3, 2)`, `lift` above it: the void between is closed by the touch.
pub(crate) fn tip_on_a_slab(lift: f64) -> Vec<(f64, f64)> {
    vec![
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 6.0),
        (2.0, 6.0),
        (3.0, 2.0 + lift),
        (4.0, 5.0),
        (7.0, 5.0),
        (7.0, 2.0),
        (0.0, 2.0),
    ]
}

/// A face cut nearly in two by a notch whose reflex corner reaches its far
/// side at `(3, 0)`: the void touches itself there, the face lying apart
/// to either side.
pub(crate) const NOTCH: [(f64, f64); 5] =
    [(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (3.0, 0.0), (0.0, 4.0)];

/// A face whose notch runs on past its far side, through it at vertices
/// `(4, 0)` and `(2, 0)`.
const THROUGH: [(f64, f64); 7] = [
    (0.0, 0.0),
    (6.0, 0.0),
    (6.0, 4.0),
    (4.0, 0.0),
    (3.0, -1.0),
    (2.0, 0.0),
    (0.0, 4.0),
];

/// **A vertex on an edge's interior**: the arm's tip touches the slab,
/// and a notch its face's far side; a notch running on through that side
/// crosses it.
#[test]
fn a_vertex_on_an_edge() {
    let on = |vertex, edge| CensusContact::VertexOnEdge { vertex, edge };
    let (body, v, e) = sheet(&tip_on_a_slab(0.0), &[]);
    touches("the tip", &body, &[on(v[4], e[7])]);
    let (body, v, e) = sheet(&NOTCH, &[]);
    touches("the notch", &body, &[on(v[3], e[0])]);

    let (body, v, e) = sheet(&THROUGH, &[]);
    let among = [Cell::Vertex(v[3]), Cell::Vertex(v[5]), Cell::Edge(e[0])];
    crosses("the notch run through", &body, &among);
}

/// The candidates of the arm's search named on `body`'s record, each with
/// what its reading came to, and whether an escalation is on it.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
fn named<T: geom_core::Bounds + AtRestPolicy>(body: &Body<T>) -> (Vec<CandidateRead>, bool) {
    let bracket = Bracket::open();
    let _ = arm(body);
    let log = bracket.finish();
    let site = crate::loop_crossing::LOOP_EDGE_PAIRS.site();
    let reads = log
        .marks
        .iter()
        .filter(|m| m.site == site)
        .filter_map(|m| m.candidate().map(|(read, _)| read));
    (reads.collect(), !log.escalations.is_empty())
}

/// **What the search of a loop's edges leaves of a pair.** A tip on a slab
/// stands, on the two faces, for each of its two edges. One past the band's
/// edge leaves nothing, though the boxes hand it on. Over a box that
/// straddles that edge each leaves its escalation, which is the cue to split
/// the leaf, and a name that says it was not decided.
///
/// Red with the undecided pair read clear and dropped with its escalation, or
/// named as one that stands.
#[test]
fn a_loops_pair_is_clear_or_named_for_what_was_read() {
    use CandidateRead::{Stands, Undecided};
    let edge = Band::linear(tol()).unwrap().escalate();
    let (apart, ..) = sheet(&tip_on_a_slab(1.1 * edge), &[]);
    assert_eq!(named(&apart), (vec![], false), "apart");
    let (touching, ..) = sheet(&tip_on_a_slab(0.0), &[]);
    assert_eq!(named(&touching), (vec![Stands; 4], false), "touching");
    let mut straddling: Vec<_> = tip_on_a_slab(0.0)
        .into_iter()
        .map(|(x, y)| (Interval::from_bounds(x, x), Interval::from_bounds(y, y)))
        .collect();
    straddling[4].1 = Interval::from_bounds(2.0 + 0.995 * edge, 2.0 + 1.005 * edge);
    let (straddling, _, edges) = sheet_through(&straddling, &[]);
    assert_eq!(named(&straddling), (vec![Undecided; 4], true), "straddling");
    undecided(
        "straddling",
        &straddling,
        &edges.iter().copied().map(Cell::Edge).collect::<Vec<_>>(),
        |why| matches!(why, SelfMeetingUnread::Escalated(_)),
    );
}

/// **A place left open stands for no later pair.** The tip of a spur, whose
/// side is not read ([`a_side_not_read`]), stands on a corner of the slab
/// under it, on two keys. Whether the two parts cross there is open, for each
/// of the four pairs of edges with the place and on both faces.
///
/// Red where a later pair with the place says only that it was asked, and so
/// answers that it stands.
#[test]
fn a_place_left_open_stands_for_no_later_pair() {
    let mut spur = SPUR.to_vec();
    spur.insert(8, (3.0, 2.0));
    let (reads, escalated) = named(&sheet(&spur, &[]).0);
    let open = reads.iter().filter(|read| !read.answered()).count();
    assert_eq!((open, escalated), (8, false), "{reads:?}");
}

/// **Two vertices at one place on two point keys**: as
/// [`a_vertex_on_an_edge`], the edge split there.
#[test]
fn two_vertices_at_one_place() {
    let mut tip = tip_on_a_slab(0.0);
    tip.insert(8, (3.0, 2.0));
    let (body, v, _) = sheet(&tip, &[]);
    let [a, b] = [v[4], v[8]];
    touches("the tip", &body, &[CensusContact::VertexVertex { a, b }]);

    let mut through = THROUGH.to_vec();
    through.splice(1..1, [(2.0, 0.0), (4.0, 0.0)]);
    let (body, v, _) = sheet(&through, &[]);
    crosses(
        "the notch run through",
        &body,
        &[v[1], v[2], v[5], v[7]].map(Cell::Vertex),
    );
}

/// **Two interiors crossing** always refuse: a spike driven through the
/// far side of its face.
#[test]
fn two_interiors_crossing() {
    let spike = [(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (3.0, -2.0), (0.0, 4.0)];
    let (body, _, e) = sheet(&spike, &[]);
    crosses("the spike", &body, &[e[0], e[2], e[3]].map(Cell::Edge));
}

/// **Two interiors tangent at a point**: two lobes kissing across a void
/// touch, and so do two voids kissing across the face (a rod bridged
/// onto a plate leaves one so); a round bump inside its own face's floor
/// crosses it.
#[test]
fn two_interiors_tangent() {
    let lobes = [
        (-1.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (-4.0, 3.0),
        (-4.0, -3.0),
        (1.0, -3.0),
        (1.0, -1.0),
        (-1.0, -1.0),
        (-2.0, -1.0),
        (-2.0, 1.0),
    ];
    let arcs = [
        (0, circle(1.0, 1.0, true, 1.0), (PI, 2.0 * PI)),
        (6, circle(-1.0, 1.0, true, 1.0), (0.0, PI)),
    ];
    let (body, _, e) = sheet(&lobes, &arcs);
    let [a, b] = crate::census::ordered(e[0], e[6]);
    let contact = CensusContact::EdgeEdgeCross { a, b, side: None };
    touches("the lobes", &body, &[contact]);

    let voids = [
        (-1.0, -1.0),
        (1.0, -1.0),
        (3.0, -1.0),
        (3.0, 1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-3.0, 1.0),
        (-3.0, -1.0),
    ];
    let arcs = [
        (0, circle(-1.0, 1.0, false, -1.0), (0.0, PI)),
        (4, circle(1.0, 1.0, false, 1.0), (0.0, PI)),
    ];
    let (body, _, e) = sheet(&voids, &arcs);
    let [a, b] = crate::census::ordered(e[0], e[4]);
    let contact = CensusContact::EdgeEdgeCross { a, b, side: None };
    touches("the voids", &body, &[contact]);

    let nested = [
        (-3.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (-1.0, 1.0),
        (1.0, 1.0),
        (-3.0, 3.0),
    ];
    let arcs = [(3, circle(1.0, 1.0, true, 1.0), (PI, 2.0 * PI))];
    let (body, _, e) = sheet(&nested, &arcs);
    crosses("the bump", &body, &[e[0], e[3]].map(Cell::Edge));
}

/// **A run two edges share**, on lines and on a circle: an arm's foot
/// flat on the slab touches; a loop running over its own run again the
/// same way crosses.
#[test]
fn a_shared_run() {
    let mut foot = tip_on_a_slab(0.0);
    foot.insert(5, (5.0, 2.0));
    foot[6] = (5.0, 5.0);
    let (body, v, e) = sheet(&foot, &[]);
    let over = |a, b| {
        let [a, b] = crate::census::ordered(a, b);
        CensusContact::EdgeEdgeOverlap { a, b }
    };
    let on = |vertex, edge| CensusContact::VertexOnEdge { vertex, edge };
    touches(
        "the foot",
        &body,
        &[over(e[4], e[8]), on(v[4], e[8]), on(v[5], e[8])],
    );

    let again = [
        (0.0, 0.0),
        (6.0, 0.0),
        (6.0, 4.0),
        (1.0, 3.0),
        (2.0, 0.0),
        (4.0, 0.0),
        (5.0, 3.0),
        (0.0, 5.0),
    ];
    let (body, v, e) = sheet(&again, &[]);
    crosses(
        "the second pass",
        &body,
        &[Cell::Vertex(v[4]), Cell::Edge(e[0]), Cell::Edge(e[4])],
    );

    let c = FRAC_PI_4.cos();
    let saddle = [
        (1.0, 0.0),
        (-1.0, 0.0),
        (-2.0, 0.0),
        (-2.0, 1.0),
        (-c, c),
        (c, c),
        (c, 3.0),
        (-4.0, 3.0),
        (-4.0, -2.0),
        (1.0, -2.0),
    ];
    let arcs = [
        (0, circle(0.0, 1.0, true, 1.0), (0.0, PI)),
        (
            4,
            circle(0.0, 1.0, false, -1.0),
            (FRAC_PI_4, FRAC_PI_4 + FRAC_PI_2),
        ),
    ];
    let (body, v, e) = sheet(&saddle, &arcs);
    touches(
        "the saddle",
        &body,
        &[over(e[0], e[4]), on(v[4], e[0]), on(v[5], e[0])],
    );
}

/// **A run of a line and a spline is one touch, whichever edge the loop has
/// first.** The face is a C that closes on itself about the void over
/// `(0, 0.4)`: its lower jaw's top is the edge from `(0.9, 0.3)` to `(0, 0.3)`,
/// and its upper jaw's foot is a spline that leaves `(0.4, 0.3)` along that
/// edge and turns up past its end. Red where the line alone says how the pair's
/// run is read.
#[test]
fn a_run_of_a_line_and_a_spline_in_either_order() {
    let outline = [
        (0.9, 0.3),
        (0.0, 0.3),
        (0.0, 0.6),
        (0.4, 0.6),
        (0.4, 0.3),
        (1.1, 0.6),
        (1.1, 0.9),
        (-0.5, 0.9),
        (-0.5, -0.3),
        (0.9, -0.3),
    ];
    let path = [outline[4], (1.1, 0.3), outline[5]];
    for first in [0, 4] {
        let at = |k: usize| (k + 10 - first) % 10;
        let mut turned = outline;
        turned.rotate_left(first);
        let (mut body, v, e) = sheet(&turned, &[]);
        let (line, spline) = (e[at(0)], e[at(4)]);
        set_path(&mut body, spline, &path, 0);
        let [a, b] = crate::census::ordered(line, spline);
        let on = |vertex, edge| CensusContact::VertexOnEdge { vertex, edge };
        touches(
            &format!("from corner {first}"),
            &body,
            &[
                CensusContact::EdgeEdgeOverlap { a, b },
                on(v[at(4)], line),
                on(v[at(0)], spline),
            ],
        );
    }
}

/// **A run whose two ends ask for different sides is a crossing.** The loop is
/// a figure of eight whose two passes share the stretch over `(0.4, 0.9)` on
/// `y = 0.3`, run opposite ways: read alone, each end is a touch, one with the
/// void between the passes and the other with the face. So with the passes on
/// lines, with one on a spline, and with either cut into two edges or three
/// along the run, and from whichever corner the loop starts, so that the run
/// goes on through its first and last. The C that closes on itself along the
/// same stretch, cut the same ways, touches. Red where the ends are not read together, and with a
/// cut where the runs that go on from each other are not.
#[test]
fn a_run_whose_ends_ask_for_two_sides_crosses() {
    let eight = [
        vec![(0.0, 0.3), (0.0, 0.0), (0.4, 0.0), (0.4, 0.3)],
        vec![(1.1, 0.3), (1.1, 0.6), (1.5, 0.6), (1.5, -0.5), (0.9, -0.5)],
    ];
    let c = [
        vec![(0.0, 0.3), (0.0, 0.6), (0.4, 0.6), (0.4, 0.3)],
        vec![
            (1.1, 0.3),
            (1.1, 0.9),
            (-0.5, 0.9),
            (-0.5, -0.3),
            (0.9, -0.3),
        ],
    ];
    let cuts = |xs: &[f64]| xs.iter().map(|&x| (x, 0.3)).collect::<Vec<_>>();
    for (on_one, on_other) in [
        (vec![], vec![]),
        (vec![0.7], vec![]),
        (vec![], vec![0.7]),
        (vec![0.7], vec![0.6]),
        (vec![0.7], vec![0.7]),
        (vec![0.8, 0.5], vec![0.6, 0.7]),
    ] {
        for (crossed, [near, far]) in [(true, &eight), (false, &c)] {
            let [one, other] = [cuts(&on_one), cuts(&on_other)];
            let outline = [&[(0.9, 0.3)][..], &one, near, &other, far].concat();
            let n = outline.len();
            let start = one.len() + near.len();
            for (spline, first) in [false, true]
                .into_iter()
                .flat_map(|spline| (0..n).map(move |first| (spline, first)))
            {
                let mut turned = outline.clone();
                turned.rotate_left(first);
                let at = |k: usize| (k + n - first) % n;
                let (mut body, _, e) = sheet(&turned, &[]);
                if spline {
                    // The second pass's first piece, a spline on its chord.
                    let (from, to) = (outline[start], outline[start + 1]);
                    let mid = ((from.0 + to.0) / 2.0, 0.3);
                    set_path(&mut body, e[at(start)], &[from, mid, to], 1);
                }
                let label =
                    format!("{crossed} {on_one:?} {on_other:?} spline {spline} from {first}");
                if crossed {
                    let along = (0..=one.len()).chain(start..=start + other.len());
                    let along: Vec<_> = along.map(|k| Cell::Edge(e[at(k)])).collect();
                    crosses(&label, &body, &along);
                } else {
                    let (words, touched) = arm(&body);
                    assert_eq!(words, vec![], "{label}: a touch is no refusal");
                    assert_ne!(runs(&touched), 0, "{label}: {touched:?}");
                }
            }
        }
    }
}

/// **An edge that runs along another, leaves it and comes back is not
/// passed**, by a reading of some of its runs alone: the upper jaw of a C rests
/// on the lower one by one spline that lifts off it once, and then lifts off
/// again or dips under it. The dip crosses, though each run's outer end is a
/// touch.
#[test]
fn an_edge_that_leaves_a_run_and_comes_back_is_not_passed_over_a_dip() {
    for (turn, dips) in [(0.4, false), (0.2, true)] {
        let path = [
            (0.4, 0.3),
            (0.8, 0.3),
            (1.0, 0.4),
            (1.2, 0.3),
            (1.6, 0.3),
            (1.8, turn),
            (2.0, 0.3),
            (2.6, 0.3),
        ];
        let outline = [
            (3.0, 0.3),
            (0.0, 0.3),
            (0.0, 0.6),
            (0.4, 0.6),
            path[0],
            path[7],
            (3.2, 0.6),
            (3.2, 0.9),
            (-0.5, 0.9),
            (-0.5, -0.3),
            (3.0, -0.3),
        ];
        for raise in [0, 2] {
            let (mut body, _, e) = sheet(&outline, &[]);
            set_path(&mut body, e[4], &path, raise);
            let (words, _) = arm(&body);
            let undecided = |w: &_| matches!(w, ValidationError::LoopSelfMeetingUndecided { .. });
            assert!(
                !(dips && words.is_empty()) && (dips || words.iter().all(undecided)),
                "to {turn}, raised {raise}: {words:?}"
            );
        }
    }
}

/// The runs among `touched`.
fn runs(touched: &[CensusContact]) -> usize {
    let run = |t: &&CensusContact| matches!(t, CensusContact::EdgeEdgeOverlap { .. });
    touched.iter().filter(run).count()
}

/// **Each run of a loop is read for itself.** An upper jaw rests on a lower one
/// by two feet, the void between the passes, and at the left a notch from the
/// top reaches the bottom edge along its whole floor, the face between them.
/// Three touches, and no crossing. Red where all that a loop's runs ask is put
/// together.
#[test]
fn runs_apart_on_one_loop_ask_nothing_of_each_other() {
    let outline = [
        (1.7, 0.3),
        (0.0, 0.3),
        (0.0, 0.6),
        (0.4, 0.6),
        (0.4, 0.3),
        (0.7, 0.3),
        (0.7, 0.6),
        (1.0, 0.6),
        (1.0, 0.3),
        (1.3, 0.3),
        (1.3, 0.9),
        (-1.5, 0.9),
        (-1.5, -0.3),
        (-2.0, -0.3),
        (-2.0, 0.9),
        (-2.5, 0.9),
        (-2.5, -0.3),
        (1.7, -0.3),
    ];
    let (body, _, _) = sheet(&outline, &[]);
    let (words, touched) = arm(&body);
    assert_eq!(words, vec![], "three touches are no refusal");
    assert_eq!(runs(&touched), 3, "{touched:?}");
}

/// **A run straight on through one point that the loop passes twice is asked
/// there like anywhere else**, whether the point is on two keys, on one, or one
/// vertex. Two blocks on a neck squeezed to nothing touch, the face between the
/// passes; so do two jaws, closed as far as the notch behind them, the void
/// between. A loop whose passes change places along the run crosses. Red where
/// one key is taken for the void between, or asks nothing, and where two lines
/// from one vertex are not read.
#[test]
fn a_run_straight_on_through_one_point_passed_twice() {
    let neck = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (2.0, 1.0),
        (3.0, 1.0),
        (3.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (3.0, 2.0),
        (3.0, 1.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let jaws = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (0.0, 2.0),
        (0.0, 1.0),
        (1.0, 1.0),
        (2.0, 1.0),
        (2.0, 1.5),
        (3.0, 1.5),
        (3.0, 0.5),
        (2.0, 0.5),
        (2.0, 1.0),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    let across = [
        (0.0, 1.0),
        (1.0, 1.0),
        (2.0, 1.0),
        (2.0, 2.0),
        (4.0, 2.0),
        (4.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ];
    for (name, outline, pair, crossed) in [
        ("neck", &neck[..], [3, 10], false),
        ("jaws", &jaws[..], [5, 12], false),
        ("across", &across[..], [1, 8], true),
    ] {
        for (at, joined) in [
            ("two keys", None),
            ("one key", Some(share_a_point_key as fn(&mut _, _))),
            ("one vertex", Some(one_vertex)),
        ] {
            let (mut body, v, e) = sheet(outline, &[]);
            if let Some(join) = joined {
                join(&mut body, pair.map(|k| v[k]));
            }
            let label = format!("{name}, {at}");
            if crossed {
                let edges = e.iter().copied().map(Cell::Edge);
                let among: Vec<_> = edges.chain(v.iter().copied().map(Cell::Vertex)).collect();
                crosses(&label, &body, &among);
            } else {
                let (words, touched) = arm(&body);
                assert_eq!(words, vec![], "{label}: a touch is no refusal");
                assert_ne!(runs(&touched), 0, "{label}: {touched:?}");
            }
        }
    }
}

/// Makes the second of `pair` the first, where the two stand at one place.
fn one_vertex(body: &mut Body<f64>, pair: [VertexKey; 2]) {
    share_a_point_key(body, pair);
    for (_, half) in body.half_edges.iter_mut() {
        if half.start == pair[1] {
            half.start = pair[0];
        }
    }
    body.vertices.remove(pair[1]);
}

/// **Runs of two passes of one vertex do not go on from each other.** The loop
/// passes `(1, 2)`, `(0, 2)` and `(0, 3)` twice, each on one vertex. The runs
/// there have the void between them in one place and the face in another, and
/// none crosses: the corners at `(1, 2)` are all that is refused. Red where a run goes on from every other that ends at its
/// vertex.
#[test]
fn runs_of_two_passes_of_one_vertex_are_apart() {
    let outline = [
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
        (0.0, 3.0),
        (3.0, 3.0),
        (3.0, 2.0),
        (1.0, 2.0),
        (1.0, 3.0),
        (0.0, 3.0),
        (0.0, 2.0),
        (2.0, 2.0),
    ];
    let (mut body, v, _) = sheet(&outline, &[]);
    for [a, b] in [[2, 7], [3, 10], [4, 9]] {
        one_vertex(&mut body, [v[a], v[b]]);
    }
    let (words, touched) = arm(&body);
    let pinch = |word: &ValidationError| matches!(word, ValidationError::PinchCornerCrossed { .. });
    assert!(
        words.len() == 2 && words.iter().all(pinch),
        "the pinch on each face, and no run: {words:?}"
    );
    assert_ne!(runs(&touched), 0, "{touched:?}");
}

/// **A run whose ends are each read by half is undecided, on the margin that
/// was in band.** The corners of a loop that touches itself along a run stand
/// up to 0.3 zeros off, so that on one of the two faces one end shows that the void may stand
/// between the passes and leaves the face open, and the other the other way
/// about.
/// *Red* where a run passes on what no two of its ends agree on.
#[test]
fn a_run_with_each_end_half_read_is_undecided() {
    let eps = tol().eps();
    let outline = [
        ((1.0, 0.2931), (0.0, 0.2592)),
        ((0.0, 0.0951), (0.0, 0.0759)),
        ((0.0, 0.0702), (1.0, -0.0039)),
        ((3.0, 0.1878), (1.0, -0.2454)),
        ((3.0, -0.0492), (3.0, -0.0936)),
        ((4.0, -0.0132), (3.0, -0.0738)),
        ((4.0, 0.2370), (1.0, 0.1938)),
        ((2.0, -0.1842), (1.0, 0.2946)),
        ((1.0, -0.0360), (1.0, -0.1719)),
    ]
    .map(|(x, y)| (x.0 + x.1 * eps, y.0 + y.1 * eps));
    let (words, _) = arm(&sheet(&outline, &[]).0);
    assert!(
        matches!(
            words[..],
            [ValidationError::LoopSelfMeetingUndecided {
                why: SelfMeetingUnread::Escalated(_),
                ..
            }]
        ),
        "one face's turn is in band: {words:?}"
    );
}

/// Puts `edge` on the spline of degree `1 + raise` along the straight pieces of
/// `path`, a knot at each corner.
fn set_path(body: &mut Body<f64>, edge: EdgeKey, path: &[(f64, f64)], raise: usize) {
    let last = f64::from(u32::try_from(path.len() - 1).unwrap());
    let mut knots = vec![0.0];
    knots.extend((0..path.len()).map(|k| f64::from(u32::try_from(k).unwrap())));
    knots.push(last);
    let mut net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(knots, 1).unwrap(),
        path.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        vec![1.0; path.len()],
    )
    .unwrap();
    if raise > 0 {
        net = net.elevate_degree(raise).unwrap();
    }
    let he = body.get_edge(edge).unwrap().he_plus;
    let face = body.face_of_half_edge(he).unwrap();
    let spec = geom_brep::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::chart(body.get_face(face).unwrap().surface),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(std::sync::Arc::new(net))),
        param_start: 0.0,
        param_end: last,
    };
    body.set_edge_curve(edge, spec, tol()).unwrap();
}

/// **An edge that runs along another and comes back over it crosses it
/// there.** A spline edge leaves `(0.4, 0.3)` along the edge from `(0.9, 0.3)`
/// to `(0, 0.3)`, which the loop runs the other way, so the run is a touch. It
/// goes on past that edge's end and round below, up over the edge at `x = 0.1`
/// and down again at `0.3`. The loop crosses itself nowhere else. (The void
/// over the edge is tall, so that the loop winds one way on its chords, which
/// give its faces' planes, and on the spline.) The arm reads the spline in the
/// parts that run on, so the crossings are another part's than the run is.
#[test]
fn a_run_and_a_crossing_beside_it() {
    let outline = [
        (0.4, 0.3),
        (0.3, 0.0),
        (0.9, 0.0),
        (0.9, 0.3),
        (0.0, 0.3),
        (0.0, 3.0),
        (0.4, 3.0),
    ];
    let path = [
        outline[0],
        (1.1, 0.3),
        (1.1, -0.5),
        (0.1, -0.5),
        (0.1, 0.4),
        (0.3, 0.4),
        outline[1],
    ];
    for raise in [0, 2] {
        let (mut body, _, e) = sheet(&outline, &[]);
        set_path(&mut body, e[0], &path, raise);
        crosses(
            &format!("beside the run, raised {raise}"),
            &body,
            &[Cell::Edge(e[0]), Cell::Edge(e[3])],
        );
    }
}

/// **Two arcs that run together at both their ends are two runs**, each read
/// for itself: the loop comes to the unit circle from outside at `0`, goes round
/// it to `4` and inside, then from inside at `0.5`, a turn on, back round to `3`
/// and out. It is a spiral, the second arc outside the first over `(3, 4)` and
/// inside it over `(0, 0.5)`, and crosses itself nowhere. Red where the two runs
/// are taken for one.
#[test]
fn two_arcs_that_run_together_at_both_ends_touch() {
    let at = |t: f64| (t.cos(), t.sin());
    let far = 2.0 * PI + 0.5;
    let outline = [
        at(0.0),
        at(4.0),
        (0.0, -0.3),
        at(far),
        at(3.0),
        (-2.0, 1.0),
        (-2.0, 3.0),
        (3.0, 3.0),
        (3.0, 0.0),
    ];
    let arcs = [
        (0, circle(0.0, 1.0, true, 1.0), (0.0, 4.0)),
        (3, circle(0.0, 1.0, false, 1.0), (-far, -3.0)),
    ];
    let (body, ..) = sheet(&outline, &arcs);
    let (words, touched) = arm(&body);
    assert_eq!(words, vec![], "a touch is no refusal");
    assert_ne!(runs(&touched), 0, "{touched:?}");
}

/// **A run beside an end left in band is undecided**: two arcs of the unit
/// circle, the one over `(0, 4)` and the other back from just short of a
/// turn to `3`, touch along `(3, 4)` and at the circle's start. With the
/// second starting five zeros short of there, whether they touch there is
/// undecided. The run does not answer it: another member may cross there. So
/// the two arcs' pair is left open, beside the three of the edges next to
/// that place. Red where the end beside a run is passed over.
#[test]
fn a_run_beside_an_end_in_band() {
    let at = |t: f64| (t.cos(), t.sin());
    for (short, open) in [(0.0, false), (5.0, true)] {
        let far = 2.0 * PI - short * tol().eps();
        let outline = [
            at(0.0),
            at(4.0),
            (0.0, -0.3),
            at(far),
            at(3.0),
            (-2.0, 1.0),
            (-2.0, 3.0),
            (3.0, 3.0),
            (3.0, 0.0),
        ];
        let arcs = [
            (0, circle(0.0, 1.0, true, 1.0), (0.0, 4.0)),
            (3, circle(0.0, 1.0, false, 1.0), (-far, -3.0)),
        ];
        let (body, ..) = sheet(&outline, &arcs);
        let (words, _) = arm(&body);
        let left = named(&body).0.iter().filter(|r| !r.answered()).count();
        if open {
            assert!(only_undecided(&body), "{short} zeros short: {words:?}");
            assert_eq!(left, 8, "{short} zeros short: four pairs, on two faces");
        } else {
            assert_eq!(words, vec![], "a touch is no refusal");
            assert_eq!(left, 0, "each pair is answered");
        }
    }
}

/// **A run along which the two edges tilt** within the band's zero: an
/// arm's foot, `0.4` zeros over the slab's top at one end and as far under it
/// at the other, a millimetre long and a metre. The slab's top runs on past
/// both ends, off the foot's line by zeros. A touch along the run and at
/// both ends, whichever edge the loop reads first. Red where a run is one
/// only of two edges that are one line over their whole lengths: the metre's
/// foot reads undecided, and the millimetre's loses its run.
#[test]
fn a_run_that_tilts() {
    // The run and the foot's two corners on the slab's top, where the loop
    // of ten corners starts at corner `from`.
    let expected = |v: &[VertexKey], e: &[EdgeKey], from: usize| {
        let to = |k: usize| (k + 10 - from) % 10;
        let (foot, top) = (e[to(4)], e[to(8)]);
        let [a, b] = crate::census::ordered(foot, top);
        let on = |vertex| CensusContact::VertexOnEdge { vertex, edge: top };
        [
            CensusContact::EdgeEdgeOverlap { a, b },
            on(v[to(4)]),
            on(v[to(5)]),
        ]
    };
    let off = 0.4 * Band::linear(tol()).unwrap().zero();
    for width in [1e-3, 1.0] {
        let mut foot = tip_on_a_slab(off);
        foot.insert(5, (3.0 + width, 2.0 - off));
        foot[6] = (5.0, 5.0);
        for from in [0, 6] {
            let turned: Vec<_> = (0..10).map(|k| foot[(k + from) % 10]).collect();
            let label = format!("the foot, {width} wide, from corner {from}");
            let (body, v, e) = sheet_at::<f64>(&turned, &[]);
            touches(&label, &body, &expected(&v, &e, from));
            let (body, v, e) = sheet_at::<Interval>(&turned, &[]);
            touches(&label, &body, &expected(&v, &e, from));
        }
    }
}

/// **A run of two edges that each go on past the other's end, definitely
/// tilted over their lengths, refuses by its corners.** Two jaws: the lower
/// one's top ends a thousand zeros inside the upper one's foot, half a zero
/// under it, and the foot rises away at `1e-4`. The meeting reader answers the
/// run by its middle, the census's overlap does not
/// ([`crate::census::line_overlap`]), so the middle is read as a meeting of
/// two half-discs. That adds no crossing: at either end of the run one edge
/// goes on along the other with the same tilt, read over that edge's whole
/// length, so the corner there reads what the half-discs read, asserted by
/// a face that names a corner. The loop itself stands apart, and the refusal
/// is not owed (`work/restfront/a-loop-whose-edges-run-past-each-others-ends-in-band-refuses-as-crossing.md`).
#[test]
fn a_run_past_both_edges_ends_refuses_by_its_corners() {
    let zero = Band::linear(tol()).unwrap().zero();
    let (inner, slope) = (3.0 + 1e3 * zero, 1e-4);
    let jaws = [
        (3.0, 0.0),
        (8.0, 0.0),
        (8.0, 6.0),
        (0.0, 6.0),
        (0.0, 2.0 + 0.5 * zero + slope * inner),
        (inner, 2.0 + 0.5 * zero),
        (4.0, 5.0),
        (7.0, 5.0),
        (7.0, 2.0),
        (3.0, 2.0),
    ];
    for from in [0, 4] {
        let turned: Vec<_> = (0..10).map(|k| jaws[(k + from) % 10]).collect();
        let (body, v, e) = sheet(&turned, &[]);
        let to = |k: usize| (k + 10 - from) % 10;
        let (foot, top) = (Cell::Edge(e[to(4)]), Cell::Edge(e[to(8)]));
        let corners = [Cell::Vertex(v[to(5)]), Cell::Vertex(v[to(9)])];
        crosses("the jaws", &body, &[foot, top, corners[0], corners[1]]);
        let (words, _) = arm(&body);
        assert!(
            words.iter().any(|word| matches!(word,
                ValidationError::LoopCrossesItself { parts, .. }
                    if parts.iter().any(|part| corners.contains(part)))),
            "a corner refuses, from corner {from}: {words:?}"
        );
    }
}

/// **The cone section's shape** refuses: a loop whose corner stands on
/// the middle of a conic edge, inside the face that edge bounds, as the
/// plane × cone split once made. A notch under a half-conic whose reflex
/// corner reaches the conic's top touches it, though one of the notch's
/// sides shares the conic's end; clear of the conic it is no meeting.
/// In band of an edge that shares no end with it, whether a corner meets
/// that edge is undecided and refuses.
#[test]
fn the_cone_sections_loop_through_its_own_vertex() {
    let band = Band::linear(tol()).unwrap();
    let gap = 0.5 * (band.zero() + band.escalate());
    for (label, a, carrier) in [
        ("circle", 1.0, circle(0.0, 1.0, true, 1.0)),
        ("ellipse", 2.0, ellipse(0.0, (2.0, 1.0))),
    ] {
        let lunes = |y: f64| {
            sheet(
                &[(a, 0.0), (-a, 0.0), (0.0, y), (0.5 * a, -4.0), (a, -4.0)],
                &[(0, carrier, (0.0, PI))],
            )
        };
        let (body, v, e) = lunes(1.0);
        let (vertex, edge) = (v[2], e[0]);
        touches(
            label,
            &body,
            &[CensusContact::VertexOnEdge { vertex, edge }],
        );
        touches(label, &lunes(0.5).0, &[]);
        let (body, v, e) = sheet(
            &[
                (-a, 0.0),
                (a, 0.0),
                (a, 3.0),
                (-0.35, 2.0),
                (0.0, -1.0),
                (0.35, 2.0),
                (-a, 3.0),
            ],
            &[(0, carrier, (PI, 2.0 * PI))],
        );
        crosses(label, &body, &[Cell::Vertex(v[4]), Cell::Edge(e[0])]);
    }
    let (body, _, e) = sheet(&tip_on_a_slab(gap), &[]);
    let (words, _) = arm(&body);
    assert_eq!(words.len(), 2, "one per face: {words:?}");
    for word in &words {
        assert!(
            matches!(
                word,
                ValidationError::LoopSelfMeetingUndecided {
                    parts,
                    why: SelfMeetingUnread::Escalated(_),
                    ..
                } if parts.contains(&Cell::Edge(e[7]))
            ),
            "in band of the slab's top: {word:?}"
        );
    }
}

/// **The gate asks for the touch's record, and a record excuses no
/// crossing**: the prism over the arm's tip on its slab passes tier 3,
/// refuses at rest `UnrecordedContact` once per cap while it records
/// nothing, and finishes recording the two. The prism whose notch runs
/// through its far side refuses at tier 3, its meetings recorded or not.
#[test]
fn a_touch_is_the_gates_and_a_crossing_is_tier_3s() {
    let tol = tol();
    let on_caps = |p: &crate::test_support_fixtures::Prism<f64>, v: usize, e: [usize; 2]| {
        [&p.bottom, &p.top].map(|rim| {
            let ends = e.map(|k| rim[k]);
            let edge = p
                .body
                .edges()
                .map(|(k, _)| k)
                .find(|&k| {
                    let (a, b) = p.body.edge_vertices(k).unwrap();
                    ends.contains(&a) && ends.contains(&b)
                })
                .expect("the cap's edge");
            (rim[v], edge)
        })
    };
    let cells =
        |pairs: [(VertexKey, EdgeKey); 2]| pairs.map(|(v, e)| (Cell::Vertex(v), Cell::Edge(e)));

    let p = prism::<f64>(&tip_on_a_slab(0.0), 1.0, tol);
    let meets = on_caps(&p, 4, [7, 8]);
    assert_eq!(crate::validate_geometric(&p.body, tol), Ok(()), "tier 3");
    let refused = crate::finish(Built::of(p.body.clone()), tol).unwrap_err();
    let mut asked: Vec<_> = refused
        .as_slice()
        .iter()
        .map(|e| match e {
            ValidationError::UnrecordedContact {
                contact: CensusContact::VertexOnEdge { vertex, edge },
                ..
            } => (*vertex, *edge),
            other => panic!("only the two touches: {other:?}"),
        })
        .collect();
    asked.sort_unstable();
    let mut expected = meets.to_vec();
    expected.sort_unstable();
    assert_eq!(asked, expected);
    let records = crate::test_support::records(&p.body, cells(meets));
    crate::finish(Built::of(p.body).recording(records), tol).expect("the recorded touch");

    let p = prism::<f64>(&THROUGH, 1.0, tol);
    // Nothing else in tier 3 sees the crossing.
    let crossing = |errors: &[ValidationError]| {
        assert!(
            errors.len() == 2
                && errors
                    .iter()
                    .all(|e| matches!(e, ValidationError::LoopCrossesItself { .. })),
            "one crossing per cap, and nothing else: {errors:?}"
        );
    };
    crossing(&crate::validate_geometric(&p.body, tol).unwrap_err());
    let records = crate::test_support::records(&p.body, cells(on_caps(&p, 3, [0, 1])));
    let recorded = crate::finish(Built::of(p.body).recording(records), tol).unwrap_err();
    crossing(recorded.as_slice());
}

/// **A loop that crosses itself along a stretch it runs twice refuses**: a
/// figure of eight with straight edges, whose two passes run one stretch
/// opposite ways and change sides over it. At either end alone the face or
/// the void lies apart, as where two passes touch, so the two ends are one
/// reading. One pass bends at the stretch's ends, or both do, and one may take
/// the stretch in two edges, whose ends in its middle are no end of it. Two
/// passes that keep their sides, a face with a waist of no width, touch.
#[test]
fn a_loop_that_changes_sides_over_a_shared_run_crosses() {
    let bent = [
        (0.0, 1.0),
        (1.0, 0.0),
        (2.0, 0.0),
        (4.0, -2.0),
        (4.0, 2.0),
        (2.0, 0.0),
        (1.0, 0.0),
        (0.0, -1.0),
    ];
    let straight = [
        (1.0, 1.0),
        (1.0, 0.0),
        (2.0, 0.0),
        (2.0, -2.0),
        (4.0, -2.0),
        (4.0, 0.0),
        (2.0, 0.0),
        (1.0, 0.0),
        (0.0, 0.0),
        (0.0, 1.0),
    ];
    let mut waist = bent;
    (waist[0], waist[7]) = (bent[7], bent[0]);
    // The second pass with a vertex in the stretch's middle.
    let halved = |outline: &[(f64, f64)]| {
        let mut halved = outline.to_vec();
        halved.insert(6, (1.5, 0.0));
        halved
    };
    let (bent_halved, waist_halved) = (halved(&bent), halved(&waist));
    let read = |outline: &[(f64, f64)]| {
        let p = prism::<f64>(outline, 1.0, tol());
        let mut found = crate::validate_geometric(&p.body, tol())
            .err()
            .unwrap_or_default();
        found.retain(|e| {
            matches!(
                e,
                ValidationError::LoopCrossesItself { .. }
                    | ValidationError::LoopSelfMeetingUndecided { .. }
            )
        });
        found
    };
    assert_eq!(read(&waist), vec![], "the waist");
    assert_eq!(read(&waist_halved), vec![], "the waist, one side halved");
    let figures = [
        ("bent", &bent[..]),
        ("straight", &straight),
        ("halved", &bent_halved),
    ];
    let mut other = figures
        .map(|(label, outline)| (label, read(outline)))
        .to_vec();
    other.retain(|(_, found)| {
        !matches!(
            found[..],
            [
                ValidationError::LoopCrossesItself { .. },
                ValidationError::LoopCrossesItself { .. }
            ]
        )
    });
    assert_eq!(other, vec![], "one crossing per cap");
}

/// Two arcs that share the corner `V` near `(1.9, -0.35)` and near one
/// another again at `(0, 1)`, `rise` apart there, and the chord joining
/// their free ends: the ellipse `x²/4 + y² = 1` counter-clockwise past the
/// top, and `other` semi-axes' ellipse (a circle where they are one) back
/// to `V`, its top `rise` over the first's.
fn lune_from_a_corner(other: (f64, f64), rise: f64) -> (Vec<(f64, f64)>, Vec<Arc>) {
    let (a, b) = other;
    let y0 = 1.0 + rise - b;
    // Both at `y`: `4(1 − y²) = a²(1 − (y − y0)²/b²)`, the lower root.
    let k = a * a / (b * b);
    let (p, q, r) = (k - 4.0, -2.0 * k * y0, 4.0 - a * a + k * y0 * y0);
    let y = (-q + (q * q - 4.0 * p * r).sqrt()) / (2.0 * p);
    let x = 2.0 * (1.0 - y * y).sqrt();
    let own = (y.atan2(x / 2.0), 2.07);
    let (from, to) = (2.2, ((y - y0) / b).atan2(x / a));
    let at = |(a, b): (f64, f64), y0: f64, t: f64| (a * t.cos(), y0 + b * t.sin());
    let back = Conic {
        ccw: false,
        ..ellipse(y0, other)
    };
    (
        vec![(x, y), at((2.0, 1.0), 0.0, own.1), at(other, y0, from)],
        vec![
            (0, ellipse(0.0, (2.0, 1.0)), own),
            (2, back, (2.0 * PI - from, 2.0 * PI - to)),
        ],
    )
}

/// A finger whose corner `(2, 0)` stands on a slab's sloped top (edge 4,
/// or, `split`, a corner of its own there, vertex 5), its underside a
/// spline from `(0, 0)` (edge 0).
fn splined_finger(split: bool) -> (Body<f64>, Vec<VertexKey>, Vec<EdgeKey>) {
    let mut outline = vec![
        (0.0, 0.0),
        (2.0, 0.0),
        (3.0, 3.0),
        (6.0, 3.0),
        (6.0, 2.0),
        (-2.0, -2.0),
        (-2.0, -5.0),
        (9.0, -5.0),
        (9.0, 6.0),
        (-1.0, 6.0),
    ];
    if split {
        outline.insert(5, (2.0, 0.0));
    }
    let (mut body, v, e) = sheet(&outline, &[]);
    crate::test_support_fixtures::draw_on_bezier_arc(&mut body, e[0], 0.8, 0.5, tol());
    (body, v, e)
}

/// Both faces refuse once, each undecided on two of `among`, for a reason
/// `why` holds.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
#[track_caller]
fn undecided<T: geom_core::Bounds + AtRestPolicy>(
    label: &str,
    body: &Body<T>,
    among: &[Cell],
    why: impl Fn(&SelfMeetingUnread) -> bool,
) {
    let (words, _) = arm(body);
    assert_eq!(words.len(), 2, "{label}: one refusal per face: {words:?}");
    for word in &words {
        assert!(
            matches!(
                word,
                ValidationError::LoopSelfMeetingUndecided { parts, why: got, .. }
                    if parts.iter().all(|part| among.contains(part)) && why(got)
            ),
            "{label}: undecided on {among:?}: {word:?}"
        );
    }
}

/// What a door that moved `edge` alone reads of the boundary it left
/// ([`crate::edges_apart`]).
fn a_door_reads<T: AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Result<(), crate::edges_apart::HowEdgesMeet> {
    let faces: Vec<_> = body.faces().map(|(f, _)| f).collect();
    let band = Band::linear(tol()).unwrap();
    crate::edges_apart::edges_stand_apart(body, faces, &[edge].into(), band)
        .map_err(|found| found.how)
}

/// A door that moved `edge` serves it.
#[track_caller]
fn a_door_serves<T: AtRestPolicy>(label: &str, body: &Body<T>, edge: EdgeKey) {
    let read = a_door_reads(body, edge);
    assert!(read.is_ok(), "{label}: {read:?}");
}

/// A door that moved `edge` finds it across itself.
#[track_caller]
fn a_door_finds_it_across_itself<T: AtRestPolicy>(label: &str, body: &Body<T>, edge: EdgeKey) {
    let read = a_door_reads(body, edge);
    let itself = crate::edges_apart::Met::Itself(edge);
    let itself = matches!(read, Err(crate::edges_apart::HowEdgesMeet::Meet(met)) if met == itself);
    assert!(itself, "{label}: {read:?}");
}

/// A door that moved `edge` leaves open whether it meets itself, for a
/// reason `why` holds.
#[track_caller]
fn a_door_leaves_it_open(
    label: &str,
    body: &Body<f64>,
    edge: EdgeKey,
    why: impl Fn(&SelfMeetingUnread) -> bool,
) {
    let read = a_door_reads(body, edge);
    let open = matches!(&read, Err(crate::edges_apart::HowEdgesMeet::ItselfUnread(e, got))
        if *e == edge && why(got));
    assert!(open, "{label}: {read:?}");
}

/// Whether every word of the arm on `body` is an undecided meeting, and
/// there is one.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
fn only_undecided<T: geom_core::Bounds + AtRestPolicy>(body: &Body<T>) -> bool {
    let undecided =
        |w: &ValidationError| matches!(w, ValidationError::LoopSelfMeetingUndecided { .. });
    let (words, _) = arm(body);
    !words.is_empty() && words.iter().all(undecided)
}

/// **Two edges from one corner that near each other again far from it**
/// are read there as two that share nothing: in band, whether they meet
/// is undecided and refuses; touching they touch, and past the band they
/// cross or stand apart. At one of the band's own bounds (the zero bound
/// from a quarter of it up, the gap the reader decides being up to four
/// times the rise) the decided answer or a refusal is right, and at
/// `Interval` on a band as fine as its enclosures a crossing may be
/// undecided too; what no answer may be is silent on a place in band. The
/// corner itself is no such place: an arc beside its own neighbour stands
/// within the band of it. The reading of a moved face's boundary
/// ([`crate::edges_apart`]) answers alike.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
fn a_corners_two_arcs_meeting_again<T: geom_core::Bounds + AtRestPolicy>(scalar: &str) {
    let eps = tol().eps();
    let fine = scalar == "Interval" && eps <= test_utils::least_eps();
    // A circle, and an ellipse no circle: the two arms that read a pair of
    // coplanar conics.
    for (name, other) in [("circle", (2.0, 2.0)), ("ellipse", (1.9, 1.7))] {
        let read = |rise: f64, may_refuse: bool| {
            let (outline, arcs) = lune_from_a_corner(other, rise);
            let (body, _, e) = sheet_at::<T>(&outline, &arcs);
            let label = format!("{name} at {scalar}, rise {rise}");
            let [a, b] = [e[0], e[2]];
            let side = None;
            let touch = CensusContact::EdgeEdgeCross { a, b, side };
            let k = rise / eps;
            let in_gap = 1.25 < k.abs() && k.abs() < 9.5;
            let faces: Vec<_> = body.faces().map(|(f, _)| f).collect();
            let band = Band::linear(tol()).unwrap();
            let apart =
                crate::edges_apart::edges_stand_apart(&body, faces, &[a].into(), band).is_ok();
            if in_gap || (may_refuse && only_undecided(&body)) {
                assert!(!apart, "{label}: a moved face's boundary");
                undecided(&label, &body, &[a, b].map(Cell::Edge), |why| {
                    matches!(
                        why,
                        SelfMeetingUnread::Escalated(_) | SelfMeetingUnread::Unread(_)
                    )
                });
                return;
            }
            let clear = k <= -1.25;
            assert_eq!(apart, clear, "{label}: a moved face's boundary");
            if k.abs() < 1.25 {
                touches(&label, &body, &[touch]);
            } else if clear {
                touches(&label, &body, &[]);
            } else {
                crosses(&label, &body, &[a, b].map(Cell::Edge));
            }
        };
        for k in [1.5, 3.0, -1.5, -3.0] {
            read(k * eps, false);
        }
        for k in [0.5, 1.0, 10.0, -10.0] {
            read(k * eps, true);
        }
        read(0.0, false);
        for rise in [0.2 * eps, -12.0 * eps, -1e-3] {
            read(rise, false);
        }
        read(1e-3, fine);
    }
}

#[test]
fn a_corners_two_arcs_meeting_again_at_f64() {
    a_corners_two_arcs_meeting_again::<f64>("f64");
}

#[test]
fn a_corners_two_arcs_meeting_again_at_interval() {
    a_corners_two_arcs_meeting_again::<Interval>("Interval");
}

/// Three arcs in the band of one another but at their corners: `b` along
/// the unit circle over its top, and one from each of its ends to `W`,
/// `lift` over `b`'s inside, each `lobe` more over `b` halfway. The edges
/// are `b`, the one from its left end, and the one from its right.
fn lobes_over_an_arc(lift: f64, [left, right]: [f64; 2]) -> (Vec<(f64, f64)>, Vec<Arc>) {
    let half = 0.5_f64;
    let (p, q) = ((half.sin(), half.cos()), (-half.sin(), half.cos()));
    let w = (0.0, 1.0 + lift);
    // Both run clockwise, `from` at the left.
    let over = |from: (f64, f64), to: (f64, f64), lobe: f64| {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let span = dx.hypot(dy);
        let r = 1.0 / (1.0 + 8.0 * lobe / (span * span));
        let down = (r * r - 0.25 * span * span).sqrt() / span;
        let center = (
            0.5 * (from.0 + to.0) + dy * down,
            0.5 * (from.1 + to.1) - dx * down,
        );
        let at = |x: (f64, f64)| -(x.1 - center.1).atan2(x.0 - center.0);
        let conic = Conic {
            center,
            axes: (r, r),
            ccw: false,
            x: 1.0,
        };
        (conic, (at(from), at(to)))
    };
    let (onto, off) = (over(q, w, left), over(w, p, right));
    let own = (FRAC_PI_2 - half, FRAC_PI_2 + half);
    (
        vec![p, q, w],
        vec![
            (0, circle(0.0, 1.0, true, 1.0), own),
            (1, onto.0, onto.1),
            (2, off.0, off.1),
        ],
    )
}

/// **A corner's stretch does not take in the far end of an edge**: over an
/// arc two others meet in band of its inside, and neither leaves the band
/// of it by as much as an escalation. That place is no corner of the arc's,
/// so whether the boundary meets itself there is undecided; so too where
/// one of the two runs under the arc, a figure of eight whose crossing no
/// reading decides.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
fn a_far_end_in_band<T: geom_core::Bounds + AtRestPolicy>(scalar: &str) {
    let e = 10.0 * tol().eps();
    for (lift, left, right) in [(0.3, 0.5, 1.9), (0.9, 1.9, 1.9), (0.3, -1.9, 1.9)] {
        let (outline, arcs) = lobes_over_an_arc(lift * e, [left * e, right * e]);
        let (body, ..) = sheet_at::<T>(&outline, &arcs);
        let (words, _) = arm(&body);
        assert!(
            only_undecided(&body) && words.len() == 2,
            "{scalar}, lift {lift}, lobes {left} and {right}: {words:?}"
        );
    }
}

#[test]
fn a_far_end_in_band_at_f64() {
    a_far_end_in_band::<f64>("f64");
}

#[test]
fn a_far_end_in_band_at_interval() {
    a_far_end_in_band::<Interval>("Interval");
}

/// **A corner beside a spline** touches what it stands on as one beside a
/// line does: the interior of an edge, and another vertex there. On another
/// vertex of its own point key it is the corner arm's, which passes it.
#[test]
fn a_corner_beside_a_spline() {
    let (body, v, e) = splined_finger(false);
    let (vertex, edge) = (v[1], e[4]);
    let on = CensusContact::VertexOnEdge { vertex, edge };
    touches("on the slab's edge", &body, &[on]);
    let (mut body, v, _) = splined_finger(true);
    let [a, b] = [v[1], v[5]];
    let met = CensusContact::VertexVertex { a, b };
    touches("on its vertex", &body, &[met]);
    share_a_point_key(&mut body, [a, b]);
    touches("on one point key", &body, &[]);
}

/// A slab with an arm over it that ends in a spur, whose tip stands on the
/// slab's top at `(3, 2)` and whose two sides leave it along one line.
const SPUR: [(f64, f64); 9] = [
    (0.0, 0.0),
    (8.0, 0.0),
    (8.0, 6.0),
    (3.0, 6.0),
    (3.0, 2.0),
    (3.0, 5.0),
    (7.0, 5.0),
    (7.0, 2.0),
    (0.0, 2.0),
];

/// **A side not read** refuses `Unsided`: a spur's tip, whose two sides
/// leave along one line.
#[test]
fn a_side_not_read() {
    let unsided = |why: &SelfMeetingUnread| matches!(why, SelfMeetingUnread::Unsided);
    let (body, v, e) = sheet(&SPUR, &[]);
    undecided(
        "the spur",
        &body,
        &[Cell::Vertex(v[4]), Cell::Edge(e[7])],
        unsided,
    );
}

/// A dome, `arc` over the slab's top from `(a, 0)` to `(−a, 0)` with its
/// top at `(0, 1)` (edge 7), and an arm whose tip stands there (vertex 4),
/// its far side leaving the tip along `x` to `to` (edge 4).
fn tip_on_a_dome(a: f64, to: (f64, f64)) -> [(f64, f64); 10] {
    [
        (-3.0, -1.0),
        (5.0, -1.0),
        (5.0, 4.0),
        (1.0, 3.0),
        (0.0, 1.0),
        to,
        (to.0, 0.0),
        (a, 0.0),
        (-a, 0.0),
        (-3.0, 0.0),
    ]
}

/// **A side leaving along the tangent of the edge its corner stands on**
/// is placed by how the two curve apart there, whatever in-band angle it
/// leaves at: the tip touches its dome, on both faces alike. Along the
/// dome's own osculating circle the two curve alike, and how they part is
/// undecided: `Tied`, on the face whose walk meets the tip's other side
/// first; the other reads the two arcs first, and does not decide whether
/// they meet again.
#[test]
fn a_side_along_the_tangent_it_stands_on() {
    let eps = tol().eps();
    let dome = (7, circle(0.0, 1.0, true, 1.0), (0.0, PI));
    for k in [0.0, 0.3, 1.0, 2.0, 3.0, -0.3, -1.0, -2.0, -3.0] {
        let outline = tip_on_a_dome(1.0, (4.0, 1.0 + 4.0 * k * eps));
        let (body, v, e) = sheet(&outline, &[dome]);
        let (vertex, edge) = (v[4], e[7]);
        let on = CensusContact::VertexOnEdge { vertex, edge };
        touches(&format!("tilted {k} ε"), &body, &[on]);
    }

    // The ellipse of semi-axes 2 and 1 curves as the circle of radius 4 at
    // its top, and stands under it past it.
    let to = (4.0 * 0.6_f64.sin(), 4.0 * 0.6_f64.cos() - 3.0);
    let along = circle(-3.0, 4.0, false, -1.0);
    let arcs = [
        (4, along, (FRAC_PI_2, FRAC_PI_2 + 0.6)),
        (7, ellipse(0.0, (2.0, 1.0)), (0.0, PI)),
    ];
    let (body, v, e) = sheet(&tip_on_a_dome(2.0, to), &arcs);
    let among = [Cell::Vertex(v[4]), Cell::Edge(e[7]), Cell::Edge(e[4])];
    undecided("osculating", &body, &among, |_| true);
    let words = arm(&body).0;
    assert!(
        words.iter().any(|word| {
            matches!(
                word,
                ValidationError::LoopSelfMeetingUndecided {
                    why: SelfMeetingUnread::Tied(crate::TieRefused::CurveAlike),
                    ..
                }
            )
        }),
        "osculating: {words:?}"
    );
}

/// **Two sides tangent at one place are told apart one order down**: the tip
/// stands on the dome's own top vertex, its far side leaving along the
/// dome's tangent, straight over the dome (a touch) or on a tighter arc
/// under it (a crossing).
///
/// On one point key the corner arm reads both at first order and says
/// nothing, of the crossing either
/// (`work/restfront/the-corner-slice-arm-is-silent-on-cones-nurbs-faces-and-first-order-ties.md`).
/// Red on that line is the arm reading it: assert the crossing there.
#[test]
fn tangent_sides_at_two_vertices_of_one_place() {
    for (name, to, under) in [
        ("over", (4.0, 1.0), false),
        (
            "under",
            (0.5 * 0.6_f64.sin(), 0.5 + 0.5 * 0.6_f64.cos()),
            true,
        ),
    ] {
        for one in [false, true] {
            let mut outline = tip_on_a_dome(1.0, to).to_vec();
            outline.insert(8, (0.0, 1.0));
            let mut arcs = vec![
                (7, circle(0.0, 1.0, true, 1.0), (0.0, FRAC_PI_2)),
                (8, circle(0.0, 1.0, true, 1.0), (FRAC_PI_2, PI)),
            ];
            if under {
                let tight = circle(0.5, 0.5, false, -1.0);
                arcs.push((4, tight, (FRAC_PI_2, FRAC_PI_2 + 0.6)));
            }
            let (mut body, v, _) = sheet(&outline, &arcs);
            let [a, b] = [v[4], v[8]];
            if one {
                share_a_point_key(&mut body, [a, b]);
                touches(&format!("{name}, on one key"), &body, &[]);
            } else if under {
                crosses("under", &body, &[a, b].map(Cell::Vertex));
            } else {
                touches("over", &body, &[CensusContact::VertexVertex { a, b }]);
            }
        }
    }
}

/// The square of side 18 about the origin with a hole of outline `rim` in
/// one of its two faces, and the face that covers the hole: the hole's loop,
/// its corners and its edges, edge `i` from corner `i`.
pub(crate) fn holed(rim: &[(f64, f64)]) -> (Body<f64>, LoopKey, Vec<VertexKey>, Vec<EdgeKey>) {
    let (mut body, _, e) = sheet(&[(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)], &[]);
    let at = body.get_edge(e[0]).unwrap().he_plus;
    let rim: Vec<_> = rim.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect();
    let ops = crate::test_support_fixtures::plant_ring_face(&mut body, at, &rim, tol());
    let corners: Vec<VertexKey> = core::iter::once(ops.strut.vertex)
        .chain(ops.rim.iter().map(|m| m.vertex))
        .collect();
    let edges: Vec<EdgeKey> = ops.rim.iter().map(|m| m.edge).collect();
    (body, ops.kill.ring, corners, edges)
}

/// **A hole's loop is read as an outline is**: the notch as a hole in a
/// square, once reaching the hole's far side and once through it, read on
/// the square's ring and on the face that covers it.
#[test]
fn a_holes_loop() {
    let (body, _, v, e) = holed(&NOTCH);
    let (vertex, edge) = (v[3], e[0]);
    let on = CensusContact::VertexOnEdge { vertex, edge };
    touches("the hole's notch", &body, &[on]);
    let (body, ring, v, e) = holed(&THROUGH);
    let among = [Cell::Vertex(v[3]), Cell::Vertex(v[5]), Cell::Edge(e[0])];
    crosses("the hole's notch run through", &body, &among);
    let named = |word: &ValidationError| matches!(word, ValidationError::LoopCrossesItself { r#loop, .. } if *r#loop == ring);
    assert!(arm(&body).0.iter().any(named), "the ring's own loop");
}

/// **A census reading a body whole finds each touch tier 3 hands on**, as
/// a door that leaves the touches to its census relies on (a `⊔`'s,
/// `AtRestBody::validate_assembled`; the marks pass before tier 3′'s): a
/// vertex on an edge, two vertices, and a run, of one cap's own loop. The
/// tangent point of two rims is `sweep`'s `a_face_is_one_region` row.
#[test]
fn the_census_finds_each_touch() {
    let mut split = tip_on_a_slab(0.0);
    // The slab's own corner there is no straight joint, which check 11
    // refuses.
    split.splice(8.., [(3.0, 2.0), (0.0, 1.0)]);
    let mut foot = tip_on_a_slab(0.0);
    foot.insert(5, (5.0, 2.0));
    foot[6] = (5.0, 5.0);
    let off = 0.4 * Band::linear(tol()).unwrap().zero();
    let mut tilted = tip_on_a_slab(off);
    tilted.insert(5, (5.0, 2.0 - off));
    tilted[6] = (5.0, 5.0);
    for (label, profile) in [
        ("the tip", tip_on_a_slab(0.0)),
        ("the notch", NOTCH.to_vec()),
        ("two vertices", split),
        ("the foot", foot),
        ("the tilted foot", tilted),
    ] {
        let body = prism::<f64>(&profile, 1.0, tol()).body;
        let (words, touches) = arm(&body);
        assert_eq!(words, vec![], "{label}");
        assert!(touches.len() >= 2, "{label}: one a cap: {touches:?}");
        let found = crate::validate_pseudomanifold(&body, &Default::default(), tol())
            .expect_err("unrecorded touches");
        let found: Vec<_> = found
            .iter()
            .filter_map(|e| match e {
                ValidationError::UnrecordedContact { contact, .. } => Some(contact),
                _ => None,
            })
            .collect();
        for touch in &touches {
            assert!(found.contains(&touch), "{label}: {touch:?} among {found:?}");
        }
    }
}

/// **So it does where the stretch is a spline**: the figure of eight of
/// [`a_loop_that_changes_sides_over_a_shared_run_crosses`] and its waist, the
/// stretch bowed, one spline edge for each pass.
#[test]
fn a_loop_that_changes_sides_over_a_shared_spline_crosses() {
    let there = [(1.0, 0.0), (1.3, 0.2), (1.7, 0.2), (2.0, 0.0)];
    let mut back = there;
    back.reverse();
    let read = |first: f64| {
        let outline = [
            (0.0, first),
            (1.0, 0.0),
            (2.0, 0.0),
            (4.0, -2.0),
            (4.0, 2.0),
            (2.0, 0.0),
            (1.0, 0.0),
            (0.0, -first),
        ];
        splined_sheet::<f64>(&outline, &[(1, there), (5, back)])
    };
    assert_eq!(arm(&read(-1.0).0).0, vec![], "the waist");
    let (body, v, e) = read(1.0);
    let ends = [v[1], v[2], v[5], v[6]].map(Cell::Vertex);
    let among = [&ends[..], &[e[1], e[5]].map(Cell::Edge)].concat();
    crosses("bent", &body, &among);
}

/// **A corner's cusp between two splines that turn far is read on the whole
/// edges**: two of one turn that leave a corner along one ray and part by the
/// eighth power of the way. Each is cut into parts where it has turned, there
/// still in the band of the other, and a part past the cut shares no end with
/// it. The same two crossed on the way are not passed.
#[test]
fn a_cusp_beside_a_cut_on_a_plane() {
    let e = Band::linear(tol()).unwrap().escalate();
    let size = 1e5 * e;
    let at = |k: usize| {
        let turn = 0.3 * k as f64;
        (size * turn.sin(), size * (1.0 - turn.cos()))
    };
    let first: Vec<_> = (0..=8).map(at).collect();
    // The last pole, and the one before it, moved out along the last's radius.
    let (sin, cos) = 2.4_f64.sin_cos();
    let sheet = |last: f64, before: f64| {
        let mut second = first.clone();
        for (k, by) in [(8, last), (7, before)] {
            second[k].0 += by * e * sin;
            second[k].1 -= by * e * cos;
        }
        let (mut body, _, edges) = sheet_at::<f64>(&[at(0), at(8), second[8]], &[]);
        draw(&mut body, edges[0], bezier(&first));
        second.reverse();
        draw(&mut body, edges[2], bezier(&second));
        body
    };
    for last in [12.0, 20.0, 40.0] {
        touches(&format!("{last}"), &sheet(last, 0.0), &[]);
    }
    // Under the first for the first six sevenths of the way, by 14 e at most:
    // the lobe past the crossing is the larger, so the face is not inside out.
    let (words, _) = arm(&sheet(120.0, -100.0));
    assert_eq!(words.len(), 2, "one refusal per face: {words:?}");
}

/// A cubic of the `z = 0` plane over `[0, 1]`, by its poles.
type Poles = [(f64, f64); 4];

/// [`sheet`] with edge `i` of each `(i, poles)` drawn on that cubic, whose
/// first and last poles are the edge's corners.
fn splined_sheet<T: AtRestPolicy>(
    outline: &[(f64, f64)],
    splines: &[(usize, Poles)],
) -> (Body<T>, Vec<VertexKey>, Vec<EdgeKey>) {
    let (mut body, v, e) = sheet_at(outline, &[]);
    for &(edge, poles) in splines {
        draw(&mut body, e[edge], bezier(&poles));
    }
    (body, v, e)
}

/// The Bézier curve of `poles` over `[0, 1]`.
fn bezier<T: AtRestPolicy>(poles: &[(f64, f64)]) -> geom::NurbsCurve3<T> {
    let knots = geom_core::spline::KnotVector::bezier(poles.len() - 1, (0.0, 1.0)).unwrap();
    spline(knots, poles)
}

fn spline<T: AtRestPolicy>(
    knots: geom_core::spline::KnotVector,
    poles: &[(f64, f64)],
) -> geom::NurbsCurve3<T> {
    let f = T::from_f64;
    let net: Vec<_> = (poles.iter())
        .map(|&(x, y)| Point3::new(f(x), f(y), f(0.0)))
        .collect();
    let weights = vec![f(1.0); net.len()];
    let knots = geom_core::spline::Knots::from(knots).fixture_at(f);
    geom::NurbsCurve3::new(knots, net, weights).unwrap()
}

/// Redraws `edge` on `curve`, over its whole domain.
fn draw<T: AtRestPolicy>(body: &mut Body<T>, edge: EdgeKey, curve: geom::NurbsCurve3<T>) {
    let he = body.get_edge(edge).unwrap().he_plus;
    let r#loop = body.get_half_edge(he).unwrap().parent_loop;
    let face = body.get_loop(r#loop).unwrap().face;
    let chart = body.get_face(face).unwrap().surface;
    let Ok(&geom::Surface::Plane { frame }) = body.get_surface(chart) else {
        unreachable!("a planar face")
    };
    let image = curve.control().iter().map(|&p| frame.in_plane(p));
    let image = geom::NurbsCurve2::new(
        curve.knot_values().clone(),
        image.map(|(u, v)| geom_core::Point2::new(u, v)).collect(),
        curve.held_weights().to_vec(),
    )
    .unwrap();
    let (param_start, param_end) = curve.knot_values().domain();
    let spec = geom_brep::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Chart {
            surface: chart,
            image: Some(Box::new(geom_brep::Pcurve::General(std::sync::Arc::new(
                image,
            )))),
            wrap: false,
            declared: None,
        },
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(std::sync::Arc::new(curve))),
        param_start,
        param_end,
    };
    body.set_edge_curve(edge, spec, tol()).unwrap();
}

/// A square of side 4 with its bottom edge (edge 0, from `(0, 0)` to
/// `(4, 0)`) for a spline.
const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];

/// **A spline side is read against the rest of its loop**, a line across
/// from it or a spline: bowed out, or in short of the far side, it meets
/// nothing; bowed in through it, it crosses it. With its top on it the two
/// touch, which the walk does not decide, and which is no crossing: red
/// where the sides are read at the pair the walk names and not where the two
/// run level (`curve_pair::beside_a_touch`).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
// at f64 and Interval, calling the arm at its own bound
fn a_spline_side_against_its_loop<T: geom_core::Bounds + AtRestPolicy>() {
    let in_band = |why: &SelfMeetingUnread| matches!(why, SelfMeetingUnread::Escalated(_));
    let bowed = |y: f64| [(0.0, 0.0), (1.0, y), (3.0, y), (4.0, 0.0)];
    let far = [(4.0, 4.0), (3.0, 4.2), (1.0, 4.2), (0.0, 4.0)];
    for (label, more) in [("a line", None), ("a spline", Some((2, far)))] {
        let read = |y: f64| {
            let splines: Vec<_> = more.into_iter().chain([(0, bowed(y))]).collect();
            splined_sheet::<T>(&SQUARE, &splines)
        };
        for y in [-2.0, 2.0, 5.0] {
            touches(label, &read(y).0, &[]);
        }
        let (body, _, e) = read(6.5);
        crosses(label, &body, &[e[0], e[2]].map(Cell::Edge));
        // Its top on the far side's middle.
        let (body, _, e) = read(if more.is_some() { 4.15 } else { 4.0 } / 0.75);
        undecided(label, &body, &[e[0], e[2]].map(Cell::Edge), in_band);
    }
}

#[test]
fn a_spline_side_against_its_loop_at_f64() {
    a_spline_side_against_its_loop::<f64>();
}

#[test]
fn a_spline_side_against_its_loop_at_interval() {
    a_spline_side_against_its_loop::<Interval>();
}

/// **A spline edge is read against itself**: one that loops over crosses
/// itself, and names the one edge twice; one that turns as far without
/// meeting itself does not. One whose loop comes back to a crease in it, as
/// near as it turns there, is read past the crease. A door that moved the
/// edge reads it alike, here and in the rows below.
#[test]
fn a_spline_edge_is_read_against_itself() {
    // Its ends change sides: it loops over itself between them.
    let (body, _, e) = splined_sheet::<f64>(
        &SQUARE,
        &[(0, [(0.0, 0.0), (6.0, -3.0), (-2.0, -3.0), (4.0, 0.0)])],
    );
    crosses("the loop", &body, &[Cell::Edge(e[0])]);
    a_door_finds_it_across_itself("the loop", &body, e[0]);
    let (body, _, e) = splined_sheet::<f64>(
        &SQUARE,
        &[(0, [(0.0, 0.0), (-3.0, -3.0), (7.0, -3.0), (4.0, 0.0)])],
    );
    touches("the bulb", &body, &[]);
    a_door_serves("the bulb", &body, e[0]);

    // Out along one leg and back along another beside it, a crease at its
    // tip, the two `apart` at the root.
    let creased = |apart: f64| {
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2)
                .unwrap();
        let poles = [
            (0.0, 0.0),
            (2.0 - apart, 0.0),
            (2.0, -3.0),
            (2.0 + apart, 0.0),
            (4.0, 0.0),
        ];
        let (mut body, _, e) = sheet(&SQUARE, &[]);
        draw(&mut body, e[0], spline(knots, &poles));
        (body, e)
    };
    let (body, e) = creased(0.1);
    touches("the creased tip", &body, &[]);
    a_door_serves("the creased tip", &body, e[0]);
    let (body, e) = creased(-0.4);
    crosses("the creased tip crossed", &body, &[Cell::Edge(e[0])]);
    a_door_finds_it_across_itself("the creased tip crossed", &body, e[0]);
    // Where the crease is so narrow the walk may spend its budget beside it
    // before it reaches the crossing: refused either way.
    let (body, _) = creased(-0.1);
    let (words, _) = arm(&body);
    assert_eq!(words.len(), 2, "one refusal per face: {words:?}");
    assert!(
        words.iter().all(|word| matches!(
            word,
            ValidationError::LoopCrossesItself { .. }
                | ValidationError::LoopSelfMeetingUndecided { .. }
        )),
        "the narrow crease crossed: {words:?}"
    );
}

/// **The doors' reading at `Interval`** of a loop and of a bulb is that at
/// `f64`. It is asked here and not through a door, as a moved spline wall is
/// fitted at `f64` alone
/// ([`crate::ReplaceFaceError::ApproxLaneUnsupported`]).
#[test]
fn a_door_reads_an_edge_against_itself_at_interval() {
    let over = |poles| splined_sheet::<Interval>(&SQUARE, &[(0, poles)]);
    let (body, _, e) = over([(0.0, 0.0), (6.0, -3.0), (-2.0, -3.0), (4.0, 0.0)]);
    a_door_finds_it_across_itself("the loop", &body, e[0]);
    let (body, _, e) = over([(0.0, 0.0), (-3.0, -3.0), (7.0, -3.0), (4.0, 0.0)]);
    a_door_serves("the bulb", &body, e[0]);
}

/// **A spline edge touching itself is undecided**: two lobes of one edge
/// kissing at `(2, -2)`, the face to either side of them; drawn past each
/// other they cross, and drawn short of it they meet nowhere. The walk
/// names several pairs along a touch and does not say they are one.
#[test]
fn a_spline_edge_touching_itself() {
    // A lobe's tip is an eighth of the pole to each side of `tip`'s and
    // three quarters of `tip`'s own.
    let lobes = |tip: f64| {
        let pole = (tip - 0.25) / 0.75;
        let left = [(0.0, 0.0), (1.0, -1.0), (pole, -2.0), (1.0, -3.0)];
        let right = left.map(|(x, y)| (4.0 - x, y));
        let around = left.into_iter().chain([(2.0, -6.0)]);
        let poles: Vec<_> = around.chain(right.into_iter().rev()).collect();
        let inner = (1..7).map(|k| f64::from(k) / 7.0);
        let knots = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]);
        let knots = geom_core::spline::KnotVector::clamped(knots.collect(), 2).unwrap();
        let (mut body, _, e) = sheet(&SQUARE, &[]);
        draw(&mut body, e[0], spline(knots, &poles));
        (body, e[0])
    };
    let (body, e) = lobes(1.9);
    touches("short of it", &body, &[]);
    a_door_serves("short of it", &body, e);
    let (body, e) = lobes(2.0);
    let in_band = |why: &SelfMeetingUnread| matches!(why, SelfMeetingUnread::Escalated(_));
    undecided("the kiss", &body, &[Cell::Edge(e)], in_band);
    // A touch is a meeting to a door, where its place is decided.
    let door = a_door_reads(&body, e);
    let itself = crate::edges_apart::Met::Itself(e);
    let refused = match &door {
        Err(crate::edges_apart::HowEdgesMeet::Meet(met)) => *met == itself,
        Err(crate::edges_apart::HowEdgesMeet::ItselfUnread(of, why)) => *of == e && in_band(why),
        _ => false,
    };
    assert!(refused, "the kiss: {door:?}");
    let (body, e) = lobes(2.1);
    crosses("past it", &body, &[Cell::Edge(e)]);
    a_door_finds_it_across_itself("past it", &body, e);
}

/// **A door's refusal of an edge left open against itself stands as it
/// ends**: by the margin that left it open and the tolerance that sizes, or
/// by the door's lever alone.
#[test]
fn an_edge_left_open_against_itself_stands_as_it_ends() {
    use geom_core::ladder::Refusal;
    let band = Band::linear(tol()).unwrap();
    let source = geom_core::Indeterminate {
        margin: geom_core::MarginDiag::value(2.0 * band.zero()),
        band,
        predicate: geom_core::test_support::StandIn::Reading.erased(),
        terminal_sliver: false,
    };
    let short = geom_brep::curve_pair::PartsUnread::ShortPart;
    let lever = "use a smaller offset";
    for (why, stands, ends) in [
        (
            SelfMeetingUnread::Escalated(source),
            Refusal::Margin(source),
            source.ending(lever),
        ),
        (
            SelfMeetingUnread::NoParts(short),
            Refusal::InBand,
            format!("Recourse: {lever}"),
        ),
    ] {
        let refused = crate::ReplaceFaceError::<f64>::MovedEdgeItselfUnread {
            wall: crate::FaceKey::default(),
            face: crate::FaceKey::default(),
            edge: EdgeKey::default(),
            why,
        };
        assert_eq!(refused.refusal(), Ok(stands), "{why:?}");
        let said = refused.render(geom_brep::recourse::Reading::Build);
        assert!(said.ends_with(&ends), "{said}: not {ends}");
    }
}

/// **The cut between two parts of an edge is no meeting of them**, where
/// they are left undecided elsewhere: down one side of a drop and up the
/// other, a crease at its tip and one where each side leaves the drop's
/// neck, `apart` to each side of the middle. The two sides share the cut at
/// the tip, which their reading places before it leaves the neck undecided.
///
/// Red against: the cut taken for a meeting, which is then found.
#[test]
fn a_cut_beside_an_undecided_neck_is_no_meeting() {
    let drop = |apart: f64| {
        let side = [(0.0, 0.0), (1.0, -0.5), (2.0 - apart, -1.0), (1.0, -2.0)];
        let back = side.map(|(x, y)| (4.0 - x, y));
        let around = side.into_iter().chain([(2.0, -3.0)]);
        let poles: Vec<_> = around.chain(back.into_iter().rev()).collect();
        let inner = [0.25, 0.25, 0.5, 0.5, 0.75, 0.75];
        let knots = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]);
        let knots = geom_core::spline::KnotVector::clamped(knots.collect(), 2).unwrap();
        let (mut body, _, e) = sheet(&SQUARE, &[]);
        draw(&mut body, e[0], spline(knots, &poles));
        (body, e[0])
    };
    let (body, e) = drop(0.05);
    touches("the open neck", &body, &[]);
    a_door_serves("the open neck", &body, e);
    let (body, e) = drop(2.0 * Band::linear(tol()).unwrap().zero());
    let in_band = |why: &SelfMeetingUnread| matches!(why, SelfMeetingUnread::Escalated(_));
    a_door_leaves_it_open("the neck in the band", &body, e, in_band);
}

/// **A spline edge that turns twice within the band's escalation is
/// undecided**, and says so: out to a step three zero bands high and back up
/// past it, it meets itself nowhere, and no reading of the pairs says a word.
/// With the step long enough to read, it passes.
///
/// Red against: an edge with no parts read against the others alone.
#[test]
fn a_spline_edge_that_turns_twice_within_the_band() {
    let stepped = |step: f64| {
        // At a speed of one over the step, and of a half over each side.
        let sides = [(0.0, 0.0), (2.0, -1.0), (2.0, -1.0 - step), (4.0, 0.0)];
        let knots = [0.0, 0.0, 4.0, 4.0 + step, 8.0 + step, 8.0 + step];
        let knots = geom_core::spline::KnotVector::clamped(knots.to_vec(), 1).unwrap();
        let (mut body, _, e) = sheet(&SQUARE, &[]);
        draw(&mut body, e[0], spline(knots, &sides));
        (body, e[0])
    };
    let short = |why: &SelfMeetingUnread| {
        *why == SelfMeetingUnread::NoParts(geom_brep::curve_pair::PartsUnread::ShortPart)
    };
    let (body, e) = stepped(3.0 * Band::linear(tol()).unwrap().zero());
    undecided("a step in the band", &body, &[Cell::Edge(e)], short);
    a_door_leaves_it_open("a step in the band", &body, e, short);
    let (body, e) = stepped(0.01);
    touches("a step past it", &body, &[]);
    a_door_serves("a step past it", &body, e);
}

/// **Of two faults a door names the decided one, and of two undecided ones
/// the one a margin left open**, whichever it reads first. The edge steps
/// within the band, so that it is not read against itself, and is read so
/// before it is read against the others; a notch's tip stands beside its
/// first run, in the band or past it.
///
/// Red against: the first fault that is found.
#[test]
fn a_door_names_the_fault_that_says_most() {
    use crate::edges_apart::{HowEdgesMeet, Met};
    let band = Band::linear(tol()).unwrap();
    let stepped = |tip: f64| {
        let outline = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (1.0, tip), (0.0, 3.0)];
        let step = 3.0 * band.zero();
        let sides = [(0.0, 0.0), (2.0, -1.0), (2.0, -1.0 - step), (4.0, 0.0)];
        let knots = [0.0, 0.0, 4.0, 4.0 + step, 8.0 + step, 8.0 + step];
        let knots = geom_core::spline::KnotVector::clamped(knots.to_vec(), 1).unwrap();
        let (mut body, _, e) = sheet(&outline, &[]);
        draw(&mut body, e[0], spline(knots, &sides));
        (a_door_reads(&body, e[0]), e)
    };
    let (read, _) = stepped(1.0);
    let alone = matches!(
        read,
        Err(HowEdgesMeet::ItselfUnread(_, SelfMeetingUnread::NoParts(_)))
    );
    assert!(alone, "the step alone: {read:?}");
    // The first run falls one for every two along.
    let (read, _) = stepped(-0.5 + 4.0 * band.zero());
    let margin = matches!(&read, Err(HowEdgesMeet::Undecided(source))
        if !source.margin.is_invalid());
    assert!(margin, "with a tip in the band: {read:?}");
    let (read, e) = stepped(-0.6);
    let crossed = matches!(read, Err(HowEdgesMeet::Meet(Met::Two([edge, other])))
        if edge == e[0] && [e[2], e[3]].contains(&other));
    assert!(crossed, "with a tip past it: {read:?}");
}

/// **A spline side that crosses its loop where it bends to neither side of
/// the line across it is not passed.** Beside such a crossing the two run
/// level too, and the sides read where they do may lie apart
/// (`curve_pair::beside_a_touch`): what refuses then is that the walk does
/// not settle there. The offset doors' reading of a moved edge
/// ([`crate::replace_face::moved_boundary_holds`]) refuses it too, unread or, at
/// a fine ε, as edges that meet.
#[test]
fn a_spline_side_crossing_at_its_inflection_is_not_passed() {
    // `y = (x − 2)³` over `x` from 3.5 down to 1, its poles by the blossom.
    let (a, b) = (1.5, -1.0);
    let pole = |[u, v, w]: [f64; 3]| (2.0 + (u + v + w) / 3.0, u * v * w);
    let poles = [[a, a, a], [a, a, b], [a, b, b], [b, b, b]].map(pole);
    let outline = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 3.0),
        poles[0],
        poles[3],
        (-1.0, poles[3].1),
    ];
    let (body, _, e) = splined_sheet::<f64>(&outline, &[(3, poles)]);
    // Nor does a door that moved the edge pass it.
    let band = Band::linear(tol()).unwrap();
    let moved = crate::replace_face::moved_boundary_holds(&body, [e[3]], band).unwrap_err();
    assert!(
        matches!(
            moved,
            crate::ReplaceFaceError::MovedEdgesUnread { edge, other, .. }
                | crate::ReplaceFaceError::MovedEdgesMeet { edge, other, .. }
                if (edge, other) == (e[3], e[0])
        ),
        "{moved:?}"
    );
    let (words, _) = arm(&body);
    assert_eq!(words.len(), 2, "one refusal per face: {words:?}");
    assert!(
        words.iter().all(|word| matches!(
            word,
            ValidationError::LoopCrossesItself { .. }
                | ValidationError::LoopSelfMeetingUndecided { .. }
        )),
        "{words:?}"
    );
}

/// **A spline edge through one of its own loop's corners** touches it, the
/// face apart to either side, or crosses there; through its own corner it
/// is read the same way, against itself.
#[test]
fn a_spline_edge_through_a_corner() {
    // Down onto the reflex corner `(2, 1)` of a notch in the far side.
    let notched = [
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 4.0),
        (3.0, 4.0),
        (2.0, 1.5),
        (1.0, 4.0),
        (0.0, 4.0),
    ];
    let up_to = |y: f64| [(0.0, 0.0), (1.0, y / 0.75), (3.0, y / 0.75), (4.0, 0.0)];
    let (body, v, e) = splined_sheet::<f64>(&notched, &[(0, up_to(1.5))]);
    let (vertex, edge) = (v[4], e[0]);
    touches(
        "on it",
        &body,
        &[CensusContact::VertexOnEdge { vertex, edge }],
    );
    touches(
        "under it",
        &splined_sheet::<f64>(&notched, &[(0, up_to(1.0))]).0,
        &[],
    );
    let (body, _, e) = splined_sheet::<f64>(&notched, &[(0, up_to(2.0))]);
    crosses("past it", &body, &[e[0], e[3], e[4]].map(Cell::Edge));

    // A quartic through its own start halfway along: round under it, up
    // through it into the square, and down to its stop.
    let (mut body, v, e) = sheet(&SQUARE, &[]);
    let through = [
        (0.0, 0.0),
        (1.0, -4.0),
        (-3.0, -1.0),
        (2.5, 5.5),
        (4.0, 0.0),
    ];
    draw(&mut body, e[0], bezier(&through));
    crosses(
        "its own corner",
        &body,
        &[Cell::Vertex(v[0]), Cell::Edge(e[0])],
    );
}

/// **A thin skin between two splines of one outline is no meeting**: an
/// arch six metres long, its two sides a tenth of a millimetre apart.
#[test]
fn a_thin_skin_between_two_splines_passes() {
    let gap = 1e-4;
    let outline = [(0.0, 0.0), (6.0, 0.0), (6.0, gap), (0.0, gap)];
    let arch = [(0.0, 0.0), (2.0, 1.0), (4.0, -1.0), (6.0, 0.0)];
    let mut back = arch.map(|(x, y)| (x, y + gap));
    back.reverse();
    let (body, ..) = splined_sheet::<f64>(&outline, &[(0, arch), (2, back)]);
    touches("the skin", &body, &[]);
}

/// A sheet on the `z = 0` plane whose two loops are one closed edge, a cubic
/// on evenly spaced knots from the first pole round to it.
fn closed_sheet(poles: &[(f64, f64)]) -> (Body<f64>, EdgeKey) {
    let mut body = Body::<f64>::new();
    let from = Point3::new(poles[0].0, poles[0].1, 0.0);
    let plane = |up: f64| crate::construction::FaceSurface::New {
        surface: geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::new(0.0, 0.0, up),
                geom_core::Vec3::unit_x(),
            ),
        },
        sense: geom_brep::FaceSense::ALONG,
    };
    let seed = body.mvfs(from, geom_brep::FaceSense::ALONG).unwrap();
    let site = MefSite::Lone {
        r#loop: seed.r#loop,
    };
    let turn = crate::test_support_fixtures::unit_circle_from(from);
    let made = body.mef(site, turn, plane(-1.0), tol()).unwrap();
    body.set_face_surface(seed.face, plane(1.0)).unwrap();
    let inner = poles.len() - 3;
    let knots = [0.0; 4]
        .into_iter()
        .chain((1..inner).map(|k| k as f64 / inner as f64))
        .chain([1.0; 4]);
    let knots = geom_core::spline::KnotVector::clamped(knots.collect(), 3).unwrap();
    draw(&mut body, made.edge, spline(knots, poles));
    let inverted = |e: &ValidationError| matches!(e, ValidationError::LoopRoleInverted { .. });
    let found = crate::validate_geometric(&body, tol()).unwrap_err();
    assert!(!found.iter().any(inverted), "each loop is read: {found:?}");
    (body, made.edge)
}

/// **A loop of one closed edge is read against itself**: a teardrop meets
/// itself at its vertex alone, and a figure of eight crosses itself.
#[test]
fn a_closed_spline_edge() {
    let (drop, e) = closed_sheet(&[(0.0, 0.0), (4.0, -3.0), (4.0, 3.0), (0.0, 0.0)]);
    touches("the teardrop", &drop, &[]);
    a_door_serves("the teardrop", &drop, e);
    let eight = [
        (0.0, 0.0),
        (2.0, -2.0),
        (6.0, 2.0),
        (6.0, -2.0),
        (2.0, 2.0),
        (0.0, 0.0),
    ];
    let (body, e) = closed_sheet(&eight);
    crosses("the eight", &body, &[Cell::Edge(e)]);
    a_door_finds_it_across_itself("the eight", &body, e);
}

/// **An outline drawn all in splines passes**, as a letter's is: a wavy
/// stroke a few hundredths wide, thirty-two cubics round it, every corner
/// smooth but the two at its ends.
#[test]
fn a_stroke_of_many_splines_passes() {
    use core::f64::consts::TAU;
    const N: usize = 32;
    let at = |t: f64| {
        let (x, w) = (t.cos(), 0.03 * t.sin());
        (x - w * (2.0 * x).cos(), 0.5 * (3.0 * x).sin() + w)
    };
    let h = TAU / N as f64;
    let node = |i: usize| (i % N) as f64 * h;
    let corners: Vec<_> = (0..N).map(|i| at(node(i))).collect();
    let way = |t: f64| {
        let ((x0, y0), (x1, y1)) = (at(t - 1e-5), at(t + 1e-5));
        ((x1 - x0) / 2e-5, (y1 - y0) / 2e-5)
    };
    let splines: Vec<_> = (0..N)
        .map(|i| {
            let ((p, dp), (q, dq)) = (
                (corners[i], way(node(i))),
                (corners[(i + 1) % N], way(node(i + 1))),
            );
            let third = h / 3.0;
            let poles = [
                p,
                (p.0 + dp.0 * third, p.1 + dp.1 * third),
                (q.0 - dq.0 * third, q.1 - dq.1 * third),
                q,
            ];
            (i, poles)
        })
        .collect();
    let (body, ..) = splined_sheet::<f64>(&corners, &splines);
    touches("the stroke", &body, &[]);
}

/// **A spiric side is read against the rest of its loop**: the way back
/// from a torus section's arc runs inside it, or out through it.
#[test]
fn a_spiric_side_is_read_against_the_rest_of_its_loop() {
    let cap = |via: &[(f64, f64)]| {
        let (offset, span) = (1.0, (0.2, 1.2));
        crate::test_support_fixtures::spiric_cap_by_way_of(3.0, 1.0, offset, span, via, tol())
    };
    let (inside, ..) = cap(&[(3.0, 0.5), (3.5, 0.4)]);
    touches("inside", &inside, &[]);
    let (through, arc, way) = cap(&[(3.0, 0.5), (4.2, 0.6)]);
    let mut parts = [arc, way[1]].map(Cell::Edge);
    parts.sort_unstable();
    // The sheet's two faces share one chart, so one of them is inside out
    // and is not read.
    let (words, _) = arm(&through);
    assert!(
        matches!(words[..], [ValidationError::LoopCrossesItself { parts: got, .. }] if got == parts),
        "through: {words:?}"
    );
}

/// **A tip that lies along an edge refuses at its outer corners**: the arm's
/// tip on the slab's top cut into three vertices, the two arcs between them in
/// the zero of the top from end to end. Each arc meets the top once, named at
/// its own end, so the middle vertex may go unnamed. Its corner has both sides
/// in the zero. The corners either side of it are named, and each has one: no
/// reading tells which side of the top it lies, and neither face passes.
#[test]
fn a_tip_along_an_edge_refuses_by_its_outer_corners() {
    let zero = Band::linear(tol()).unwrap().zero();
    for long in [1e4, 30.0].map(|n| n * zero) {
        let r = long * long / (4.0 * zero);
        let (half, down) = ((long / 2.0 / r).asin(), -FRAC_PI_2);
        // An arc from `x - long/2` to `x + long/2`, bulging half the zero over
        // the top, or under it.
        let arc = |edge, x: f64, over: f64| {
            let conic = Conic {
                center: (x, 2.0 - over * r * half.cos()),
                axes: (r, r),
                ccw: over < 0.0,
                x: 1.0,
            };
            (edge, conic, (down - half, down + half))
        };
        for (first, second) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let mut outline = tip_on_a_slab(0.0);
            outline.splice(4..5, [(3.0 - long, 2.0), (3.0, 2.0), (3.0 + long, 2.0)]);
            let arcs = [
                arc(4, 3.0 - long / 2.0, first),
                arc(5, 3.0 + long / 2.0, second),
            ];
            let (body, ..) = sheet(&outline, &arcs);
            let what = format!("arcs {long:e} long, bulging {first} and {second}");
            assert!(only_undecided(&body), "{what}: {:?}", arm(&body));
        }
    }
}
