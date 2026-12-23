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
use geom_core::{Band, Point3, Size, Tol, Vec3};

use crate::cell::Cell;
use crate::euler::{MefSite, MevSite};
use crate::rest_facts::{Coincidences, SelfTouch};
use crate::test_support_fixtures::{plane_every_face, prism};
use crate::{Body, Built, CensusContact, EdgeKey, SelfMeetingUnread, ValidationError, VertexKey};

fn tol() -> Tol {
    Tol::witness()
}

/// An edge of an outline drawn on an arc: the edge's index, its carrier
/// and its span.
type Arc = (usize, Curve3<f64>, (f64, f64));

/// The half-turned circle of radius `r` about `(0, y)`, its parameter 0
/// along `x`; `ccw` or clockwise seen from `+z`.
fn circle(y: f64, r: f64, ccw: bool, x: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, y, 0.0),
        if ccw { Vec3::unit_z() } else { -Vec3::unit_z() },
        Size::fixture(r),
        Vec3::new(x, 0.0, 0.0),
    )
}

/// A sheet on the `z = 0` plane: two faces whose loops run around
/// `outline`, each planed through its corners, edge `i` running from
/// `outline[i]` to the next corner, on a chord or on its arc of `arcs`.
fn sheet(outline: &[(f64, f64)], arcs: &[Arc]) -> (Body<f64>, Vec<VertexKey>, Vec<EdgeKey>) {
    let tol = tol();
    let p = |k: usize| Point3::new(outline[k].0, outline[k].1, 0.0);
    let mut body = Body::<f64>::new();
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
    plane_every_face(&mut body, tol);
    for (edge, carrier, (param_start, param_end)) in arcs {
        let he = body.get_edge(edges[*edge]).unwrap().he_plus;
        let r#loop = body.get_half_edge(he).unwrap().parent_loop;
        let face = body.get_loop(r#loop).unwrap().face;
        let chart = body.get_face(face).unwrap().surface;
        body.set_edge_curve(
            edges[*edge],
            geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart(chart),
                carrier: carrier.clone(),
                param_start: *param_start,
                param_end: *param_end,
            },
            tol,
        )
        .unwrap();
    }
    (body, corners, edges)
}

/// The self-meeting arm's words on `body`, and the touches tier 3 hands
/// on, once each.
fn arm(body: &Body<f64>) -> (Vec<ValidationError>, Vec<CensusContact>) {
    let mut handed = Coincidences::default();
    let (errors, _) = crate::validate::tier3_local_checks_marked(
        body,
        &mut slotmap::SecondaryMap::new(),
        &mut crate::Tier3Facts::default(),
        &mut handed,
        tol(),
        crate::validate::PlusVCheck::Through(Some(crate::props::QuadLane::certified())),
        <f64 as crate::props::AtRestPolicy>::offset_fit_lane(),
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
    let touches = handed.into_parts().1;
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
#[track_caller]
fn crosses(label: &str, body: &Body<f64>, among: &[Cell]) {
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
#[track_caller]
fn touches(label: &str, body: &Body<f64>, expected: &[CensusContact]) {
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
    let ellipse = Curve3::ellipse(
        Point3::origin(),
        Vec3::unit_z(),
        Size::fixture(2.0),
        Size::fixture(1.0),
        Vec3::unit_x(),
    )
    .unwrap();
    for (label, a, carrier) in [
        ("circle", 1.0, circle(0.0, 1.0, true, 1.0)),
        ("ellipse", 2.0, ellipse),
    ] {
        let lunes = |y: f64| {
            sheet(
                &[(a, 0.0), (-a, 0.0), (0.0, y), (0.5 * a, -4.0), (a, -4.0)],
                &[(0, carrier.clone(), (0.0, PI))],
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
            &[(0, carrier.clone(), (PI, 2.0 * PI))],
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
