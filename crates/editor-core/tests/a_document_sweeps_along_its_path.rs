//! **A document's sweep builds along its path** (DESIGN
//! `[variables.kinds]`, a path sweep): the path's start frame stands on
//! the profile, its start at the origin, its start tangent along `+z`
//! and its left along `heading`. Each line leg is an extrude, each arc
//! leg a revolve and each corner a pivot about the axis through it,
//! and the body is named per leg.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use editor_core::{
    Evaluation, LoopProgram, Node, NodeErrorKind, NodeResult, PathSweepRefusal, ProfileDoc,
    ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, RoleSeg,
};
use geom_core::Tol;

use crate::corpus;
use crate::fixture::{self, ang, insert, len, len2};

/// The body's volume against `expected`: the measured value within its
/// own quadrature pad and a rounding allowance.
fn assert_volume(label: &str, body: &topo::Body<f64>, expected: f64) {
    let body = topo::test_support::finished(label, body.clone(), Tol::witness());
    let m = topo::mass_properties(
        &body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap_or_else(|e| panic!("{label}: the body does not measure: {e:?}"))
    .enclosure;
    let off = (m.volume - expected).abs();
    assert!(
        off <= m.volume_pad + 1e-9 * expected,
        "{label}: volume {} (pad {}) is not Pappus's {expected}: off by {off}",
        m.volume,
        m.volume_pad
    );
}

/// The body's vertices farthest along `axis` (0, 1, 2 for x, y, z),
/// sorted, each to the nearest thousandth.
fn far_vertices(body: &topo::Body<f64>, axis: usize) -> Vec<[i64; 3]> {
    let at = |p: geom_core::Point3<f64>| [p.x, p.y, p.z];
    let most = body
        .vertex_points()
        .map(|(_, p)| at(p)[axis])
        .fold(f64::NEG_INFINITY, f64::max);
    let mut far: Vec<[i64; 3]> = body
        .vertex_points()
        .map(|(_, p)| at(p))
        .filter(|p| (p[axis] - most).abs() < 1e-9)
        .map(|p| p.map(|c| (c * 1000.0).round() as i64))
        .collect();
    far.sort_unstable();
    far
}

/// **The L and the S of the corpus build where their paths say**: each
/// is Pappus's volume, the L ends on the plane `x = 5` its last leg
/// runs to and the S on the plane `z = 8`, five along `y`.
#[test]
fn the_corpus_l_and_s_build_along_their_paths() {
    let d = corpus::path_sweeps::document();
    let ev = corpus::eval::<f64>(&d.doc);
    assert!(
        corpus::failures(&ev).is_empty(),
        "{:?}",
        corpus::failures(&ev)
    );
    let sweeps: Vec<RecipeNodeId> = ev
        .order
        .iter()
        .copied()
        .filter(|id| matches!(d.doc.node(*id), Some(Node::Sweep { .. })))
        .collect();
    let [l, s] = sweeps[..] else {
        panic!("the document holds two sweeps, not {}", sweeps.len())
    };
    let (l, s) = (corpus::body_of(&ev, l), corpus::body_of(&ev, s));
    // Two legs of two, and a quarter turn of radius 3; one leg of
    // one at each end, and two quarter turns.
    assert_volume("the L", &l, 4.0 + FRAC_PI_2 * 3.0);
    assert_volume("the S", &s, 2.0 + PI * 3.0);
    let corners = |x: [i64; 2], y: [i64; 2], z: [i64; 2]| {
        let mut all = Vec::new();
        for x in x {
            for y in y {
                for z in z {
                    all.push([x, y, z]);
                }
            }
        }
        all.sort_unstable();
        all.dedup();
        all
    };
    assert_eq!(
        far_vertices(&l, 0),
        corners([5000, 5000], [-500, 500], [4500, 5500]),
        "the L's end cap"
    );
    assert_eq!(
        far_vertices(&s, 2),
        corners([5500, 6500], [4500, 5500], [8000, 8000]),
        "the S's end cap"
    );
}

/// **The L is named per leg**: each leg's walls and struts carry its
/// leg, the two joints their rings, and the two plane walls that run
/// on across both joints are named once, by the leg they start on.
#[test]
fn the_corpus_l_is_named_per_leg() {
    let d = corpus::path_sweeps::document();
    let ev = corpus::eval::<f64>(&d.doc);
    let l = d.result.expect("the L is the document's result");
    let names: Vec<Vec<RoleSeg>> = fixture::tables(&ev, l)
        .into_iter()
        .flat_map(|t| t.iter())
        .map(|(n, _)| n.path.as_slice().to_vec())
        .collect();
    let tail = |seg: &dyn Fn(&RoleSeg) -> bool, head: &dyn Fn(&RoleSeg) -> bool| {
        names
            .iter()
            .filter(|p| matches!(p.as_slice(), [h, t] if head(h) && seg(t)))
            .count()
    };
    let wall = |s: &RoleSeg| matches!(s, RoleSeg::Lateral(_));
    let strut = |s: &RoleSeg| matches!(s, RoleSeg::LateralEdge(_));
    let leg = |k: u32| move |s: &RoleSeg| matches!(s, RoleSeg::Leg(j) if *j == k);
    let joint = |k: u32| move |s: &RoleSeg| matches!(s, RoleSeg::LegJoint(j) if *j == k);
    // The square's two sides parallel to the bend's plane are plane on
    // every leg, one face each from leg 0; the two across it are a
    // plane or a cylinder per leg.
    assert_eq!(
        [0, 1, 2].map(|k| tail(&leg(k), &wall)),
        [4, 2, 2],
        "walls per leg"
    );
    assert_eq!(
        [0, 1, 2].map(|k| tail(&leg(k), &strut)),
        [4, 4, 4],
        "struts per leg"
    );
    assert_eq!(
        [1, 2].map(|k| tail(&joint(k), &wall)),
        [2, 2],
        "ring edges per joint: the two walls that meet it"
    );
    assert_eq!(
        [1, 2].map(|k| tail(&joint(k), &strut)),
        [4, 4],
        "ring vertices per joint"
    );
}

/// A free unit-square profile `[x0, x0 + 1] × [−½, ½]`.
fn square(doc: ProfileDoc, x0: f64) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(x0, -0.5), (x0 + 1.0, -0.5), (x0 + 1.0, 0.5), (x0, 0.5)])
                    .unwrap(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// `profile` swept along the path from the origin along `x` whose legs
/// are `steps`, its heading `0`.
fn swept(
    doc: ProfileDoc,
    profile: RecipeNodeId,
    steps: Vec<ProgramStep<editor_core::Formula>>,
) -> (ProfileDoc, RecipeNodeId) {
    let mut chain = vec![
        ProgramStep::At(len2([0.0, 0.0])),
        ProgramStep::Angle(ang(0.0)),
    ];
    chain.extend(steps);
    let (doc, path) = insert(
        doc,
        Node::Path(ProfileProgram {
            loops: vec![LoopProgram::Chain(chain)],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Sweep {
            profile: profile.into(),
            path: path.into(),
            heading: ang(0.0),
        },
    )
}

/// The sweep's result at `f64`.
fn result_of(doc: &ProfileDoc, sweep: RecipeNodeId) -> (Evaluation<f64>, bool) {
    let ev = corpus::eval::<f64>(doc);
    let ok = matches!(ev.nodes.get(&sweep), Some(NodeResult::Ok(_)));
    (ev, ok)
}

/// The refusal the sweep evaluated to.
fn refusal_of(doc: &ProfileDoc, sweep: RecipeNodeId) -> PathSweepRefusal {
    let (ev, _) = result_of(doc, sweep);
    match ev.nodes.get(&sweep) {
        Some(NodeResult::Failed(e)) => match &e.kind {
            NodeErrorKind::PathSweep(refusal) => refusal.clone(),
            other => panic!("the sweep refused, but not as a path sweep: {other:?}"),
        },
        other => panic!("the sweep did not refuse: {other:?}"),
    }
}

/// The path of a line, a quarter-turn corner left, and a line.
fn cornered() -> Vec<ProgramStep<editor_core::Formula>> {
    vec![
        ProgramStep::Line(len(1.0)),
        ProgramStep::Turn(ang(FRAC_PI_2)),
        ProgramStep::Line(len(1.0)),
    ]
}

/// **A corner is a pivot about the axis through it**, a leg of its own:
/// a section wholly outside the bend builds, its wedge Pappus's volume
/// about the corner; a section across the corner's axis refuses with the
/// revolve's own refusal, labelled with the corner's leg.
#[test]
fn a_corner_pivots_the_section_outside_its_bend() {
    let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
    let (doc, outside) = square(doc, -1.25);
    let (doc, sweep) = swept(doc, outside, cornered());
    let (ev, ok) = result_of(&doc, sweep);
    assert!(ok, "the corner builds: {:?}", ev.nodes.get(&sweep));
    // The square's centroid stands 0.75 from the corner's axis.
    assert_volume(
        "the corner",
        &corpus::body_of(&ev, sweep),
        2.0 + FRAC_PI_2 * 0.75,
    );

    let (doc, centred) = square(doc, -0.5);
    let (doc, sweep) = swept(doc, centred, cornered());
    match refusal_of(&doc, sweep) {
        PathSweepRefusal::Build(e) => assert!(
            matches!(
                *e,
                sweep::PathSweepError::Turn {
                    leg: 1,
                    source: sweep::RevolveError::VertexCrossesAxis { .. },
                }
            ),
            "a centred section crosses the corner's axis: {e:?}"
        ),
        other => panic!("a centred section crosses the corner's axis: {other:?}"),
    }
}

/// **A cusp refuses, naming the leg it turns back into**: the path has no
/// side for the section to turn toward there.
#[test]
fn a_cusp_refuses_typed() {
    let doc = ProfileDoc::empty_derived("a_document_sweeps_along_its_path", Tol::witness());
    let (doc, profile) = square(doc, -0.5);
    let (doc, sweep) = swept(
        doc,
        profile,
        vec![
            ProgramStep::Line(len(1.0)),
            ProgramStep::Cusp,
            ProgramStep::TangentArcTo(ProgramTarget::Point(len2([-1.0, 2.0]))),
        ],
    );
    match refusal_of(&doc, sweep) {
        PathSweepRefusal::Cusp { leg: 1 } => {}
        other => panic!("the cusp refuses into leg 1: {other:?}"),
    }
}
