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
use crate::test_support_fixtures::{plane_every_face, prism};
use crate::{Body, Built, CensusContact, EdgeKey, SelfMeetingUnread, ValidationError, VertexKey};

fn tol() -> Tol {
    Tol::witness()
}

/// A conic of the `z = 0` plane: its centre, its semi-axes along `x` and
/// `y`, whether it runs counter-clockwise seen from `+z`, and which way
/// along `x` (`±1`) its parameter 0 stands. A circle where the two axes
/// are one.
#[derive(Clone, Copy, Debug)]
struct Conic {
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
type Arc = (usize, Conic, (f64, f64));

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
fn sheet(outline: &[(f64, f64)], arcs: &[Arc]) -> (Body<f64>, Vec<VertexKey>, Vec<EdgeKey>) {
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
        body,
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
fn tip_on_a_slab(lift: f64) -> Vec<(f64, f64)> {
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
const NOTCH: [(f64, f64); 5] = [(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (3.0, 0.0), (0.0, 4.0)];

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

/// Puts the second vertex on the first's point key.
fn one_key(body: &mut Body<f64>, [keep, gone]: [VertexKey; 2]) {
    let point = body.get_vertex(keep).unwrap().point;
    let orphan = body.get_vertex(gone).unwrap().point;
    body.vertices.get_mut(gone).unwrap().point = point;
    body.points.remove(orphan);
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
/// within the band of it.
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
            if in_gap || (may_refuse && only_undecided(&body)) {
                undecided(&label, &body, &[a, b].map(Cell::Edge), |why| {
                    matches!(
                        why,
                        SelfMeetingUnread::Escalated(_) | SelfMeetingUnread::Unread(_)
                    )
                });
            } else if k.abs() < 1.25 {
                touches(&label, &body, &[touch]);
            } else if k < 0.0 {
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
    one_key(&mut body, [a, b]);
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
                one_key(&mut body, [a, b]);
                touches(&format!("{name}, on one key"), &body, &[]);
            } else if under {
                crosses("under", &body, &[a, b].map(Cell::Vertex));
            } else {
                touches("over", &body, &[CensusContact::VertexVertex { a, b }]);
            }
        }
    }
}

/// **A hole's loop is read as an outline is**: the notch as a hole in a
/// square, once reaching the hole's far side and once through it, read on
/// the square's ring and on the face that covers it.
#[test]
fn a_holes_loop() {
    let holed = |rim: &[(f64, f64)]| {
        let (mut body, _, e) = sheet(&[(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)], &[]);
        let at = body.get_edge(e[0]).unwrap().he_plus;
        let rim: Vec<_> = rim.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect();
        let ops = crate::test_support_fixtures::plant_ring_face(&mut body, at, &rim, tol());
        let corners: Vec<VertexKey> = core::iter::once(ops.strut.vertex)
            .chain(ops.rim.iter().map(|m| m.vertex))
            .collect();
        let edges: Vec<EdgeKey> = ops.rim.iter().map(|m| m.edge).collect();
        (body, ops.kill.ring, corners, edges)
    };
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
/// tangent point of two rims is `sweep`'s `face_face_touch` row.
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
        curve.weights().to_vec(),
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
/// near as it turns there, is read past the crease.
#[test]
fn a_spline_edge_is_read_against_itself() {
    // Its ends change sides: it loops over itself between them.
    let (body, _, e) = splined_sheet::<f64>(
        &SQUARE,
        &[(0, [(0.0, 0.0), (6.0, -3.0), (-2.0, -3.0), (4.0, 0.0)])],
    );
    crosses("the loop", &body, &[Cell::Edge(e[0])]);
    let (body, ..) = splined_sheet::<f64>(
        &SQUARE,
        &[(0, [(0.0, 0.0), (-3.0, -3.0), (7.0, -3.0), (4.0, 0.0)])],
    );
    touches("the bulb", &body, &[]);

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
    touches("the creased tip", &creased(0.1).0, &[]);
    let (body, e) = creased(-0.4);
    crosses("the creased tip crossed", &body, &[Cell::Edge(e[0])]);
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
    touches("short of it", &lobes(1.9).0, &[]);
    let (body, e) = lobes(2.0);
    let in_band = |why: &SelfMeetingUnread| matches!(why, SelfMeetingUnread::Escalated(_));
    undecided("the kiss", &body, &[Cell::Edge(e)], in_band);
    let (body, e) = lobes(2.1);
    crosses("past it", &body, &[Cell::Edge(e)]);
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
    touches("a step past it", &stepped(0.01).0, &[]);
}

/// **A spline side that crosses its loop where it bends to neither side of
/// the line across it is not passed.** Beside such a crossing the two run
/// level too, and the sides read where they do may lie apart
/// (`curve_pair::beside_a_touch`): what refuses then is that the walk does
/// not settle there.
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
    let (words, _) = arm(&splined_sheet::<f64>(&outline, &[(3, poles)]).0);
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
    let (drop, _) = closed_sheet(&[(0.0, 0.0), (4.0, -3.0), (4.0, 3.0), (0.0, 0.0)]);
    touches("the teardrop", &drop, &[]);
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

mod review {
    use super::*;
    use geom_brep::curve_pair::{Span, parts_that_run_on};
    use geom_core::spline::KnotVector;

    fn show(label: &str, body: &Body<f64>) {
        let (words, t) = arm(body);
        println!("{label}: words={words:?} touches={t:?}");
    }
    fn wspline(knots: KnotVector, poles: &[(f64, f64)], w: &[f64]) -> geom::NurbsCurve3<f64> {
        let net = poles.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect();
        geom::NurbsCurve3::new(geom_core::spline::Knots::from(knots).fixture_at(|x| x), net, w.to_vec()).unwrap()
    }
    fn on_square(c: geom::NurbsCurve3<f64>) -> Body<f64> {
        let (mut body, _, e) = sheet(&SQUARE, &[]);
        draw(&mut body, e[0], c);
        body
    }

    #[test]
    fn sliver_knots() {
        let band = Band::linear(tol()).unwrap();
        for d in [0.0, 1e-16, 1e-13, 1e-12, 1e-11, 1e-10, 1e-9, 1e-8] {
            let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5 + d, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
            let c = wspline(k, &[(0.0, 0.0), (0.7, 0.5), (1.5, 0.8), (2.5, 0.8), (3.3, 0.5), (4.0, 0.0)], &[1.0; 6]);
            let cc = Curve3::Nurbs(std::sync::Arc::new(c.clone()));
            println!("near-double knot {d:e}: {:?}", parts_that_run_on(&Span::new(&cc, (0.0, 1.0)), band).is_ok());
            show("   body", &on_square(c));
        }
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let c = wspline(k, &[(0.0, 0.0), (1.0, 0.5), (2.0, 0.8), (3.0, 0.5), (4.0, 0.0)], &[1.0; 5]);
        let cc = Curve3::Nurbs(std::sync::Arc::new(c));
        for d in [1e-16, 1e-13, 1e-12, 1e-11, 1e-10, 1e-9, 1e-8, -1e-13, -1e-11] {
            println!("trim at knot-{d:e}: {:?}", parts_that_run_on(&Span::new(&cc, (0.5 - d, 1.0)), band).is_ok());
        }
    }

    #[test]
    fn specks_add_up() {
        // C0 cubics whose first leg is just over a speck, along +x, and the
        // others just under it, along a direction that turns once round.
        let zero = Band::linear(tol()).unwrap().zero();
        let s = zero / 64.0;
        for (n, over, under) in [(4000usize, 1.01, 0.99), (2000, 1.01, 0.99), (1000, 1.01, 0.99)] {
            let deg = 3usize;
            // Whole path: one long leg in, the specks, one long leg out.
            let mut p = vec![(0.0, 0.0)];
            let (mut x, mut y) = (2.0, -1.0);
            for k in 1..=deg { let u = k as f64 / deg as f64; p.push((x * u, y * u)); }
            // offset loop: v turns through 1.5 turns
            let (mut lox, mut hix, mut loy, mut hiy) = (x, x, y, y);
            for i in 0..n {
                let a = 2.0 * std::f64::consts::PI * 1.4 * (i as f64 + 0.5) / n as f64;
                x += over * s; p.push((x, y));
                for _ in 0..2 { x += under * s * a.cos(); y += under * s * a.sin(); p.push((x, y)); }
                lox = lox.min(x); hix = hix.max(x); loy = loy.min(y); hiy = hiy.max(y);
            }
            let (x0, y0) = (x, y);
            for k in 1..=deg { let u = k as f64 / deg as f64; p.push((x0 + (4.0 - x0) * u, y0 * (1.0 - u))); }
            let m = n + 2;
            let mut kn = vec![0.0; deg + 1];
            for j in 1..m { for _ in 0..deg { kn.push(j as f64); } }
            kn.extend(vec![m as f64; deg + 1]);
            let len = p.len();
            let c = wspline(KnotVector::clamped(kn, deg).unwrap(), &p, &vec![1.0; len]);
            let cc = Curve3::Nurbs(std::sync::Arc::new(c.clone()));
            let r = parts_that_run_on(&Span::new(&cc, (0.0, m as f64)), Band::linear(tol()).unwrap());
            println!("{n}: extent/zero {} x {}  parts {:?}", (hix - lox) / zero, (hiy - loy) / zero, r.map(|p| p.len()));
            // polygon self crossing of the whole
            let q: Vec<_> = p.iter().step_by(3).copied().collect();
            let mut deepest = 0;
            for i in 0..q.len() - 1 { for j in i + 2..q.len() - 1 {
                if seg(q[i], q[i+1], q[j], q[j+1]) { deepest += 1; println!("   cross {i} {j} at ({:.1},{:.1}) zeros", (q[i].0-2.0)/zero, (q[i].1+1.0)/zero); }
            }}
            println!("   crossings {deepest}");
            show("   body", &on_square(c));
        }
    }
    fn seg(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
        let s = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0
    }

    /// y = c (x-x0)^3 + slope (x-x0) + h against the far side y=4
    #[test]
    fn inflection_crossings() {
        let mut tally = std::collections::BTreeMap::new();
        for c in [0.05, 0.2, 0.5, 1.0] {
            for x0 in [2.0, 1.9, 1.37, 2.71, 1.123456] {
                for slope in [0.0, 1e-9, 1e-7, 1e-6, 1e-5, -1e-7, -1e-6, -1e-5, -1e-4] {
                    // The bottom edge from (0,0): use edge 2's side: replace far side by cubic crossing y=0? 
                    // Use the outline: far side edge 2 from (4, y4) to (0, y0), drawn as the cubic; edge 0 the line y=0.
                    let f = |x: f64| c * (x - x0).powi(3) + slope * (x - x0);
                    // Bezier of cubic over x in [1,3.5], linear in x
                    let (xa, xb) = (3.5, 1.0);
                    let g = |t: f64| f(xa + (xb - xa) * t);
                    let (g0, g1, ga, gb) = (g(0.0), g(1.0), g(1.0/3.0), g(2.0/3.0));
                    // interpolate
                    let r1 = 27.0*ga - 8.0*g0 - g1; let r2 = 27.0*gb - g0 - 8.0*g1;
                    let p1 = (2.0*r1 - r2)/18.0; let p2 = (2.0*r2 - r1)/18.0;
                    let px = |k: f64| xa + (xb - xa) * k / 3.0;
                    let poles = [(xa, g0), (px(1.0), p1), (px(2.0), p2), (xb, g1)];
                    // loop: (0,0)->(4,0)->(4,3)->(3.5,g0) ~cubic~> (1,g1)->(-1,g1)->(0,0) . g1<0 crosses.
                    let out = [(0.0,0.0),(4.0,0.0),(4.0,3.0),(xa,g0),(xb,g1),(-1.0,g1)];
                    let (body, _, _) = splined_sheet::<f64>(&out, &[(3, poles)]);
                    let (w, t) = arm(&body);
                    let kind = if w.is_empty() { println!("PASS c={c} x0={x0} slope={slope:e} touches {t:?}"); "PASS".to_string() } else { format!("{:?}", w[0]).chars().take(24).collect() };
                    *tally.entry(kind).or_insert(0) += 1;
                }
            }
        }
        println!("{tally:?}");
    }
}

mod review2 {
    use super::*;
    use geom_core::spline::KnotVector;
    fn wspline(knots: KnotVector, poles: &[(f64, f64)], w: &[f64]) -> geom::NurbsCurve3<f64> {
        let net = poles.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect();
        geom::NurbsCurve3::new(geom_core::spline::Knots::from(knots).fixture_at(|x| x), net, w.to_vec()).unwrap()
    }
    fn verdict(body: &Body<f64>) -> String {
        let (w, t) = arm(body);
        if w.is_empty() { return format!("PASS touches={}", t.len()); }
        match &w[0] {
            ValidationError::LoopCrossesItself { .. } => "crosses".into(),
            o => { let s = format!("{o:?}"); let i = s.find("why").unwrap_or(0); s[i..].chars().take(70).collect() }
        }
    }
    struct R(u64);
    impl R { fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
        fn n(&mut self, k: usize) -> usize { (self.f() * k as f64) as usize } }

    fn cross_sine(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> Option<f64> {
        let s = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0 {
            let (u, v) = ((b.0 - a.0, b.1 - a.1), (d.0 - c.0, d.1 - c.1));
            Some(((u.0 * v.1 - u.1 * v.0) / (u.0.hypot(u.1) * v.0.hypot(v.1))).abs())
        } else { None }
    }

    fn fuzz(seed: u64, count: usize) {
        let mut r = R(seed);
        let mut tally = std::collections::BTreeMap::new();
        for it in 0..count {
            let deg = 2 + r.n(5);
            let inner = r.n(5);
            let mut ks: Vec<f64> = Vec::new();
            while ks.len() < inner {
                let v = 0.05 + 0.9 * r.f();
                let m = match r.n(4) { 0 => deg.min(1 + r.n(deg)), _ => 1 };
                for _ in 0..m { ks.push(v); }
                if r.n(6) == 0 { ks.push(v + 1e-3 * r.f()); }
            }
            ks.sort_by(f64::total_cmp);
            let mut kn = vec![0.0; deg + 1]; kn.extend(&ks); kn.extend(vec![1.0; deg + 1]);
            let n = kn.len() - deg - 1;
            let loc = r.n(3) == 0;
            let mut poles = vec![(0.0, 0.0)];
            for k in 1..n - 1 {
                let base = 4.0 * k as f64 / (n - 1) as f64;
                let amp = if loc { 1.2 } else { 4.0 };
                poles.push((base + amp * (r.f() - 0.5), -2.0 + amp * (r.f() - 0.5)));
            }
            if r.n(4) == 0 && n > 4 { let k = 1 + r.n(n - 3); poles[k + 1] = poles[k]; }
            poles.push((4.0, 0.0));
            let w: Vec<f64> = if r.n(2) == 0 { (0..n).map(|_| (3.0 * (r.f() - 0.5)).exp()).collect() } else { vec![1.0; n] };
            let Ok(kv) = KnotVector::clamped(kn.clone(), deg) else { continue };
            let c = wspline(kv, &poles, &w);
            let m = 1200;
            let pts: Vec<_> = (0..=m).map(|k| { let p = c.eval(k as f64 / m as f64); (p.x, p.y) }).collect();
            let mut all = pts.clone(); all.extend([(4.0, 4.0), (0.0, 4.0), (0.0, 0.0)]);
            let mut best: f64 = -1.0;
            for i in 0..all.len() - 1 { for j in i + 2..all.len() - 1 {
                if let Some(s) = cross_sine(all[i], all[i + 1], all[j], all[j + 1]) { best = best.max(s); }
            } }
            let (mut body, _, e) = sheet(&SQUARE, &[]);
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { draw(&mut body, e[0], c); verdict(&body) }));
            let v = res.unwrap_or_else(|_| "PANIC/unbuilt".into());
            let truth = if best > 0.05 { "X" } else if best >= 0.0 { "x-shallow" } else { "clear" };
            if (truth != "clear" && v.starts_with("PASS")) || (truth == "clear" && !v.starts_with("PASS")) {
                println!("MISMATCH it={it} truth={truth} {best} v={v} deg={deg} kn={ks:?} poles={poles:?} w={w:?}");
            }
            *tally.entry((truth, v)).or_insert(0) += 1;
        }
        println!("{tally:#?}");
    }
    #[test] fn fuzz_a() { fuzz(0x1234_5678_9abc, 250); }
    #[test] fn fuzz_b() { fuzz(0x9e37_79b9_7f4a, 250); }

    /// A cubic y -> x(y) = f(y) from y in [0,1], poles by interpolation.
    fn graph(f: impl Fn(f64) -> f64, lo: f64, hi: f64) -> Poles {
        let g = |t: f64| f(lo + (hi - lo) * t);
        let (g0, g1, ga, gb) = (g(0.0), g(1.0), g(1.0/3.0), g(2.0/3.0));
        let r1 = 27.0*ga - 8.0*g0 - g1; let r2 = 27.0*gb - g0 - 8.0*g1;
        let y = |k: f64| lo + (hi - lo) * k / 3.0;
        [(g0, lo), ((2.0*r1 - r2)/18.0, y(1.0)), ((2.0*r2 - r1)/18.0, y(2.0)), (g1, hi)]
    }

    #[test]
    fn near_a_corner() {
        for bent in [false, true] { for k in [0.5, 2.0] { for d in [1e-5, 5e-5, 1e-4, 2e-4, 5e-4, 1e-3, 1e-2, 0.1] {
            let f = |s: f64| k * s * (s - d);
            let q = |s: f64| 0.1 * s * s * (1.0 - s);
            let out = [(0.0, 0.0), (f(1.0), 1.0), (3.0, 1.0), (0.0, 1.0)];
            let mut first = graph(|s| f(s) + if bent { q(s) } else { 0.0 }, 0.0, 1.0);
            first[0] = (0.0, 0.0);
            let mut back = graph(q, 0.0, 1.0); back.reverse(); back[0] = (0.0, 1.0); back[3] = (0.0, 0.0);
            first[3] = (f(1.0), 1.0);
            let sp: Vec<_> = if bent { vec![(0, first), (3, back)] } else { vec![(0, first)] };
            let (b, ..) = splined_sheet::<f64>(&out, &sp);
            println!("corner bent={bent} k={k} d={d:e} lobe={:e}: {}", k * d * d / 4.0, verdict(&b));
        } } }
    }
    #[test]
    fn touch_then_cross() {
        for c in [0.3, 1.0, 5.0] { for d in [0.0, 1e-5, 1e-4, 3e-4, 1e-3, 2e-3, 3e-3, 5e-3, 1e-2, 0.05, -1e-4, -1e-3, -3e-3] { for x0 in [0.5, 0.47] {
            // x = c (y-y0)^2 (y-y0-d): against the line x=0 from (0,2) to (0,-1)
            let f = |s: f64| c * (s - x0).powi(2) * (s - x0 - d);
            let p = graph(f, 0.0, 1.0);
            let out = [p[0], p[3], (3.0, 1.0), (3.0, 2.0), (0.0, 2.0), (0.0, -1.0), (p[0].0, -1.0)];
            let (b, ..) = splined_sheet::<f64>(&out, &[(0, p)]);
            println!("touch-cross c={c} d={d:e} x0={x0} lobe={:e}: {}", 4.0/27.0*c*d.abs().powi(3), verdict(&b));
        } } }
    }
    #[test]
    fn vanishing_first_derivative() {
        for (l, p) in [
            ("doubled start up", [(0.0, 0.0), (0.0, 0.0), (2.0, 1.0), (4.0, 0.0)]),
            ("doubled start down", [(0.0, 0.0), (0.0, 0.0), (2.0, -1.0), (4.0, 0.0)]),
            ("doubled both", [(0.0, 0.0), (0.0, 0.0), (4.0, 0.0), (4.0, 0.0)]),
        ] {
            let (b, ..) = splined_sheet::<f64>(&SQUARE, &[(0, p)]);
            println!("{l}: {} full={:?}", verdict(&b), crate::validate_geometric(&b, tol()).map(|_| ()).map_err(|e| format!("{e:?}").chars().take(500).collect::<String>()));
            // a pinch: second corner on one key at the start
            let hour = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 0.0), (-3.0, 3.0), (-3.0, -1.0)];
            for twist in [false, true] {
                let mut o = hour; if twist { o.swap(4, 5); }
                let (mut b, v, _) = splined_sheet::<f64>(&o, &[(0, p)]);
                println!("  pinch twist={twist} two keys: {}", verdict(&b));
                one_key(&mut b, [v[0], v[3]]);
                println!("  pinch twist={twist} one key: {}", verdict(&b));
            }
        }
    }
}

mod review3 {
    use super::*;
    use geom_brep::curve_pair::{Span, parts_that_run_on};
    use geom_core::spline::KnotVector;
    fn wspline(knots: KnotVector, poles: &[(f64, f64)]) -> geom::NurbsCurve3<f64> {
        let net = poles.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect::<Vec<_>>();
        let w = vec![1.0; net.len()];
        geom::NurbsCurve3::new(geom_core::spline::Knots::from(knots).fixture_at(|x| x), net, w).unwrap()
    }
    fn verdict(body: &Body<f64>) -> String {
        let (w, t) = arm(body);
        if w.is_empty() { return format!("PASS touches={}", t.len()); }
        match &w[0] {
            ValidationError::LoopCrossesItself { .. } => "crosses".into(),
            o => { let s = format!("{o:?}"); let i = s.find("why").unwrap_or(0); s[i..].chars().take(70).collect() }
        }
    }
    fn tryout(label: &str, c: geom::NurbsCurve3<f64>) {
        let cc = Curve3::Nurbs(std::sync::Arc::new(c.clone()));
        let dom = c.knot_values().domain();
        let parts = parts_that_run_on(&Span::new(&cc, dom), Band::linear(tol()).unwrap()).map(|p| p.len());
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let (mut body, _, e) = sheet(&SQUARE, &[]); draw(&mut body, e[0], c);
            let t0 = std::time::Instant::now();
            let v = verdict(&body);
            (v, Ok::<_, String>(println!("   arm {:?}", t0.elapsed()))) }));
        println!("{label}: parts {parts:?} -> {:?}", res.unwrap_or(("UNBUILT".into(), Ok(()))));
    }
    #[test]
    #[ignore] fn specks_built() {
        let zero = Band::linear(tol()).unwrap().zero();
        let s = zero / 64.0;
        for (n, turns, cap) in [(4000usize, 1.4, 150.0f64), (4000, 1.3, 140.0), (4000, 1.4, 130.0), (3000, 1.4, 140.0), (2000, 1.4, 140.0)] {
            let deg = 3usize;
            let mut p = vec![(0.0, 0.0)];
            let (mut x, mut y) = (2.0, -1.0);
            for k in 1..=deg { let u = k as f64 / deg as f64; p.push((x * u, y * u)); }
            for i in 0..n {
                let mut a = (360.0 * turns * (i as f64 + 0.5) / n as f64) % 360.0;
                if a > cap && a < 180.0 { a = cap; } else if a >= 180.0 && a < 360.0 - cap { a = 360.0 - cap; }
                let a = a.to_radians();
                x += 1.01 * s; p.push((x, y));
                for _ in 0..2 { x += 0.99 * s * a.cos(); y += 0.99 * s * a.sin(); p.push((x, y)); }
            }
            let (x0, y0) = (x, y);
            for k in 1..=deg { let u = k as f64 / deg as f64; p.push((x0 + (4.0 - x0) * u, y0 * (1.0 - u))); }
            let m = n + 2;
            let mut kn = vec![0.0; deg + 1];
            for j in 1..m { for _ in 0..deg { kn.push(j as f64); } }
            kn.extend(vec![m as f64; deg + 1]);
            let q: Vec<_> = p.iter().step_by(3).copied().collect();
            let ss = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
            for i in 0..q.len() - 1 { for j in i + 2..q.len() - 1 {
                let (a, b, c, d) = (q[i], q[i+1], q[j], q[j+1]);
                if ss(a, b, c) * ss(a, b, d) < 0.0 && ss(c, d, a) * ss(c, d, b) < 0.0 {
                    let mid = q[(i + j) / 2];
                    println!("   crossing of pieces {i},{j}; loop reaches {:.1} zeros from it", (mid.0 - a.0).hypot(mid.1 - a.1) / zero);
                }
            } }
            tryout(&format!("specks n={n} turns={turns} cap={cap}"), wspline(KnotVector::clamped(kn, deg).unwrap(), &p));
        }
    }
    #[test]
    fn tiny_loops() {
        let zero = Band::linear(tol()).unwrap().zero();
        let h = std::f64::consts::FRAC_1_SQRT_2;
        for r in [1.0, 3.0, 6.0, 10.0, 15.0, 30.0, 100.0, 1e3, 1e5] { for n in [8usize, 24, 120] {
            let r0 = r * zero;
            let step = r0 * 4.7 / n as f64;
            // center (2,-1); arc from heading 45deg ccw 270 deg; ends' tangents cross below.
            let mut leg = Vec::new(); // distances out from an end of the arc
            let mut d = step; let mut g = step;
            while d < 1.0 { leg.push(d); if d > 3.0 * r0 { g *= 2.0; } d += g; }
            let c = (2.0, -1.0);
            let sweep = 1.5 * std::f64::consts::PI;
            let on = |k: usize| { let a = -std::f64::consts::FRAC_PI_4 + sweep * k as f64 / n as f64; (c.0 + r0 * a.cos(), c.1 + r0 * a.sin()) };
            let (s, e) = (on(0), on(n));
            let mut p: Vec<(f64, f64)> = vec![(0.0, 0.0)];
            // before s: heading (h,h) so points s - d*(h,h)
            p.push((0.5, -1.2));
            p.extend(leg.iter().rev().filter(|&&d| d < 0.7).map(|d| (s.0 - d * h, s.1 - d * h)));
            p.extend((0..=n).map(on));
            p.extend(leg.iter().filter(|&&d| d < 0.7).map(|d| (e.0 + d * h, e.1 - d * h)));
            p.push((3.5, -1.2)); p.push((4.0, 0.0));
            // chordal knots, cubic
            let deg = 3;
            let mut u = vec![0.0]; for w in p.windows(2) { u.push(u[u.len() - 1] + (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)); }
            let mut kn = vec![0.0; deg + 1];
            for j in 1..p.len() - deg { kn.push(u[j..j + deg].iter().sum::<f64>() / deg as f64); }
            let last = u[u.len() - 1]; kn.extend(vec![last; deg + 1]);
            tryout(&format!("alpha r={r}eps n={n}"), wspline(KnotVector::clamped(kn, deg).unwrap(), &p));
        } }
        panic!("shown");
    }
    #[test]
    #[ignore] fn trimmed_beside_a_knot() {
        // The edge's span starts a hair before the middle knot.
        for d in [0.0, 1e-16, 1e-15, 1e-13, 1e-9] {
            let k = KnotVector::clamped(vec![-1.0, -1.0, -1.0, -1.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
            let c = wspline(k, &[(-4.0, 0.0), (-2.0, 0.6), (0.0, 0.0), (2.0, 0.6), (4.0, 0.0)]);
            let start = c.eval(-d); 
            let outline = [(start.x, start.y), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
            let (mut body, _, e) = sheet(&outline, &[]);
            let edge = e[0];
            let he = body.get_edge(edge).unwrap().he_plus;
            let face = body.get_loop(body.get_half_edge(he).unwrap().parent_loop).unwrap().face;
            let chart = body.get_face(face).unwrap().surface;
            let Ok(&geom::Surface::Plane { frame }) = body.get_surface(chart) else { unreachable!() };
            let image = c.control().iter().map(|&p| frame.in_plane(p));
            let image = geom::NurbsCurve2::new(c.knot_values().clone(), image.map(|(u, v)| geom_core::Point2::new(u, v)).collect(), c.weights().to_vec()).unwrap();
            let spec = geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Chart { surface: chart, image: Some(Box::new(geom_brep::Pcurve::General(std::sync::Arc::new(image)))), wrap: false, declared: None },
                carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(std::sync::Arc::new(c))), param_start: -d, param_end: 1.0 };
            body.set_edge_curve(edge, spec, tol()).unwrap();
            println!("trimmed {d:e} before a knot: {} | full {:?}", verdict(&body), crate::validate_geometric(&body, tol()).map(|_| ()).map_err(|e| format!("{e:?}").chars().take(400).collect::<String>()));
        }
    }
    #[test]
    #[ignore] fn split_beside_a_knot() {
        // main's own door: an edge split at a parameter an ulp off a knot.
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let c = wspline(k, &[(0.0, 0.0), (1.0, 0.5), (2.0, 0.8), (3.0, 0.5), (4.0, 0.0)]);
        for at in [0.5, 0.5 - 1e-16, 0.5 + 1.2e-16, 0.5 + 1e-13] {
            let (mut body, _, e) = sheet(&SQUARE, &[]);
            draw(&mut body, e[0], c.clone());
            let r = body.split_edge(e[0], at, tol());
            println!("split at .5{:+e}: {} -> {}", at - 0.5, r.is_ok(), verdict(&body));
        }
    }
}

mod review4 {
    use super::*;
    use geom_brep::curve_pair::{Span, parts_that_run_on};
    use geom_core::spline::KnotVector;
    /// A C1 sextic on Bezier pieces: first and last leg of each just over a
    /// speck along +x, the four between just under one along `v`.
    #[test]
    fn specks_c1() {
        let zero = Band::linear(tol()).unwrap().zero();
        let s = zero / 64.0;
        for (n, turns, cap) in [(3000usize, 1.4, 140.0f64), (2000, 1.3, 140.0), (1500, 1.35, 140.0)] {
            let deg = 6usize;
            let mut p = vec![];
            // The way in: straight along +x in one piece each with its last leg 1.01 s; C1 by its parameter length being 1.
            let (x0, y0) = (2.0, -0.2);
            let li = 1.01 * s;
            // in: from (0,0) by a wide net whose last leg is li along +x
            p.extend([(0.0, 0.0), (0.3, -0.1), (0.8, -0.18), (1.2, -0.2), (1.6, -0.2), (x0 - li, y0), (x0, y0)]);
            let (mut x, mut y) = (x0, y0);
            for i in 0..n {
                let mut a = (360.0 * turns * (i as f64 + 0.5) / n as f64) % 360.0;
                if a > cap && a < 180.0 { a = cap; } else if a >= 180.0 && a < 360.0 - cap { a = 360.0 - cap; }
                let a = a.to_radians();
                x += li; p.push((x, y));
                for _ in 0..4 { x += 0.99 * s * a.cos(); y += 0.99 * s * a.sin(); p.push((x, y)); }
                x += li; p.push((x, y));
            }
            let (x1, y1) = (x, y);
            p.extend([(x1 + li, y1), (x1 + 0.4, y1), (x1 + 0.8, y1), (x1 + 1.2, -0.18), (x1 + 1.7, -0.1), (4.0, 0.0)]);
            let m = n + 2;
            let q: Vec<_> = p.iter().step_by(6).copied().collect();
            let ss = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
            for i in 1..q.len() - 2 { for j in i + 2..q.len() - 2 {
                let (a, b, c, d) = (q[i], q[i+1], q[j], q[j+1]);
                if ss(a, b, c) * ss(a, b, d) < 0.0 && ss(c, d, a) * ss(c, d, b) < 0.0 {
                    let far = q[i..j].iter().map(|w| (w.0 - a.0).hypot(w.1 - a.1)).fold(0.0, f64::max);
                    println!("   crossing of pieces {i},{j}; its loop reaches {:.1} zeros from it", far / zero);
                }
            } }
            // Knots of multiplicity deg - 1: drop each junction point.
            let net: Vec<_> = p.iter().enumerate().filter(|&(k, _)| k == 0 || k == p.len() - 1 || k % 6 != 0).map(|(_, &q)| q).collect();
            let mut kn = vec![0.0; deg + 1];
            for j in 1..m { for _ in 0..deg - 1 { kn.push(j as f64); } }
            kn.extend(vec![m as f64; deg + 1]);
            let pts: Vec<_> = net.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect();
            let w = vec![1.0; pts.len()];
            let c = geom::NurbsCurve3::new(geom_core::spline::Knots::from(KnotVector::clamped(kn, deg).unwrap()).fixture_at(|x| x), pts, w).unwrap();
            let cc = Curve3::Nurbs(std::sync::Arc::new(c.clone()));
            println!("n={n}: parts {:?}", parts_that_run_on(&Span::new(&cc, (0.0, m as f64)), Band::linear(tol()).unwrap()).map(|p| p.len()));
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let (mut body, _, e) = sheet(&SQUARE, &[]);
                draw(&mut body, e[0], c);
                format!("{:?} | full {}", arm(&body), format!("{:?}", crate::validate_geometric(&body, tol()).map(|_| ())).chars().take(900).collect::<String>())
            }));
            println!("n={n}: {r:?}");
        }
    }
}

mod review5 {
    use super::*;
    use geom_brep::curve_pair::{Span, parts_that_run_on};
    use geom_core::spline::KnotVector;
    #[test]
    fn cost_of_many_spans() {
        for n in [50usize, 5000] {
            let p: Vec<(f64, f64)> = (0..n + 3).map(|k| { let u = k as f64 / (n + 2) as f64; (4.0 * u, -0.3 * (std::f64::consts::PI * u).sin() - 0.02 * (40.0 * u).sin() * u * (1.0 - u)) }).map(|(x, y)| (x, if x == 4.0 || x == 0.0 { 0.0 } else { y })).collect();
            let mut kn = vec![0.0; 4]; kn.extend((1..n).map(|k| k as f64)); kn.extend([n as f64; 4]);
            let c = spline::<f64>(KnotVector::clamped(kn, 3).unwrap(), &p);
            let cc = Curve3::Nurbs(std::sync::Arc::new(c.clone()));
            let t = std::time::Instant::now();
            let parts = parts_that_run_on(&Span::new(&cc, (0.0, n as f64)), Band::linear(tol()).unwrap()).map(|p| p.len());
            let tp = t.elapsed();
            if n > 4000 { println!("spans {n}: parts {parts:?} {tp:?}"); continue; }
            let (mut body, _, e) = sheet(&SQUARE, &[]);
            let t = std::time::Instant::now(); draw(&mut body, e[0], c); let td = t.elapsed();
            let t = std::time::Instant::now(); let (w, _) = arm(&body); let ta = t.elapsed();
            println!("spans {n}: parts {parts:?} {tp:?}, draw {td:?}, tier3 {ta:?}, words {:?}", format!("{w:?}").chars().take(230).collect::<String>());
        }
    }
}
