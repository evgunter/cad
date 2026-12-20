//! **A face's loop reads each joint off the body, at every lane**
//! (`topo::face_loop_joints`; FACELOOP U1). Each joint of a planar
//! face's loop is the edge between its two walls: a corner where that
//! edge stores a transverse `Intersection`, a tangent where the walls
//! lie on one surface record or the edge stores a `TangentIntersection`.
//! Neither reads a margin, so each fixture reads alike at `f64`, at
//! `Interval`, at `Sym<Interval>` over the box of its variables, and in
//! the door's replay with every variable a symbol
//! (`coincide::with_replay_session`).
//!
//! - **A box's top**: four corners, each stored.
//! - **A pipe's end cap**: two circles of two arcs each; the arcs'
//!   walls lie on one cylinder record, so each joint is a seam by
//!   identity.
//! - **A stadium, extruded**: the sweep mints each lateral edge at a
//!   drawn tangent joint as a `TangentIntersection`.
//! - **A box with its four vertical edges filleted, read on its top**:
//!   eight joints, each between a wall and a blend, whose contact edge
//!   the blend stores as a `TangentIntersection`. Over a box of width at
//!   `Sym<Interval>` the fillet itself refuses, so that lane is not read
//!   (`work/boxfinish/a-filleted-boxs-contact-edge-escalates-its-tangent-hull-over-a-box-of-width.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::{
    CancelToken, CapEnd, Dimension, DocEdit, EntityKey, EntityKind, Entry, EvalOptions, Evaluation,
    Formula, FreeVar, LoopProgram, Node, NodeResult, ProfileDoc, ProfileProgram, RecipeNodeId,
    RoleSeg, StableName, VarDecl, VarName, evaluate,
};
use geom_core::{Band, Interval, Sym, SymRules, Tol};
use topo::{JointRead, LoopJointKind, LoopRole};

use crate::fixture::{insert, len, step};

/// A free length of tolerance `±1e-9`: an axis of the analyzed box.
fn var(doc: ProfileDoc, name: &'static str, value: f64) -> (ProfileDoc, Formula) {
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(FreeVar::continuous_with(
                Dimension::Length,
                value,
                editor_core::Distribution::Uniform {
                    lo: -1e-9,
                    hi: 1e-9,
                },
            )),
        },
    );
    let id = doc.resolve_var(&VarName::from_static(name).into()).unwrap();
    (doc, Formula::var(id, Dimension::Length))
}

/// `loops` drawn on the document's own xy and extruded `distance`.
fn extruded(
    doc: ProfileDoc,
    loops: Vec<LoopProgram<Formula>>,
    distance: Formula,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance,
        },
    )
}

/// The name of an extrusion's end cap.
fn end_cap(extrude: RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: extrude,
        path: vec![RoleSeg::Cap(CapEnd::End)],
    }
}

/// A fixture: the document, the node whose body is read, and the name
/// the face read has in that node's table.
struct Fixture {
    doc: ProfileDoc,
    node: RecipeNodeId,
    face: StableName,
}

/// A `w × h` box, `d` tall, each a free length; read on its top.
fn a_box() -> Fixture {
    let doc = ProfileDoc::empty_derived("joint-box", Tol::witness());
    let (doc, w) = var(doc, "w", 2.0);
    let (doc, h) = var(doc, "h", 1.5);
    let (doc, d) = var(doc, "d", 1.0);
    let (doc, node) = extruded(
        doc,
        vec![LoopProgram::Rectangle {
            centre: [len(0.0), len(0.0)],
            width: w,
            height: h,
        }],
        d,
    );
    Fixture {
        doc,
        node,
        face: end_cap(node),
    }
}

/// Circles of radii `R` and `r` about one centre, extruded `d`, each a
/// free length; read on its end cap.
fn a_pipe() -> Fixture {
    let doc = ProfileDoc::empty_derived("joint-pipe", Tol::witness());
    let (doc, big) = var(doc, "R", 1.0);
    let (doc, small) = var(doc, "r", 0.6);
    let (doc, d) = var(doc, "d", 2.0);
    let circle = |radius| LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius,
    };
    let (doc, node) = extruded(doc, vec![circle(big), circle(small)], d);
    Fixture {
        doc,
        node,
        face: end_cap(node),
    }
}

/// A stadium, its four joints drawn tangent, extruded; read on its
/// end cap.
fn a_stadium() -> Fixture {
    use geom_core::Point2;
    use profile::{Open, Start};
    let t = Tol::witness();
    let steps = Open
        .at(Point2::new(0.0, 0.0))
        .angle(0.0, t)
        .unwrap()
        .line(2.0, t)
        .unwrap()
        .tangent()
        .tangent_arc_to(Point2::new(2.0, 2.0), t)
        .unwrap()
        .tangent()
        .line(2.0, t)
        .unwrap()
        .tangent()
        .tangent_arc_to(Start.arrives_tangent(), t)
        .unwrap()
        .program;
    let doc = ProfileDoc::empty_derived("joint-stadium", t);
    let (doc, node) = extruded(
        doc,
        vec![LoopProgram::from_recorded(&steps).unwrap()],
        len(1.0),
    );
    Fixture {
        doc,
        node,
        face: end_cap(node),
    }
}

/// [`a_box`] with its four vertical edges filleted at `0.2`; read on
/// the box's top as the fillet carries it.
fn a_filleted_box() -> Fixture {
    let Fixture {
        doc,
        node: the_box,
        face: top,
    } = a_box();
    let f64_run = |doc: &ProfileDoc| -> Evaluation<f64> {
        evaluate(
            doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
    };
    let vertical: Vec<StableName> = crate::fixture::table(&f64_run(&doc), the_box)
        .iter()
        .filter(|(n, _)| matches!(n.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .map(|(n, _)| n.clone())
        .collect();
    assert_eq!(vertical.len(), 4, "the box's vertical edges: {vertical:?}");
    let (doc, node) = insert(doc, Node::fillet(the_box, len(0.2), vertical));
    let face = crate::fixture::table(&f64_run(&doc), node)
        .iter()
        .find_map(|(n, _)| match n.path.as_slice() {
            [RoleSeg::From { of, .. }] if *of.name() == top => Some(n.clone()),
            _ => None,
        })
        .expect("the fillet carries the box's top");
    Fixture { doc, node, face }
}

/// Where a joint's kind was read, its verdict left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    OneSurface,
    Stored,
    Fold,
}

/// A loop's role and each of its joints' kind and read.
type Loops = Vec<(LoopRole, Vec<(LoopJointKind, Read)>)>;

/// The fixture's face read joint by joint in `ev`.
fn joints<T: geom_core::Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, f: &Fixture) -> Loops {
    let value = match ev.result(f.node) {
        Some(NodeResult::Ok(v)) => v,
        other => panic!("the node builds: {other:?}"),
    };
    let body = value.payload.output_body(0).unwrap().body();
    let face = match ev.table_at(f.node).and_then(|t| t.lookup(&f.face)) {
        Some(Entry::Unique(r)) => match r.key {
            EntityKey::Face(face) => face,
            other => panic!("{:?} names {other:?}", f.face),
        },
        other => panic!("{:?} is not uniquely named: {other:?}", f.face),
    };
    let band = Band::linear(Tol::witness()).unwrap();
    topo::face_loop_joints(body, face, band)
        .unwrap_or_else(|e| panic!("the face's joints read: {e}"))
        .into_iter()
        .map(|l| {
            let joints = l
                .joints
                .iter()
                .map(|j| {
                    let read = match j.read {
                        JointRead::OneSurface => Read::OneSurface,
                        JointRead::Stored => Read::Stored,
                        JointRead::Fold(_) => Read::Fold,
                    };
                    (j.kind, read)
                })
                .collect();
            (l.role, joints)
        })
        .collect()
}

fn at_f64(f: &Fixture) -> Loops {
    let ev: Evaluation<f64> = evaluate(
        &f.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    joints(&ev, f)
}

fn at_interval(f: &Fixture) -> Loops {
    let ev: Evaluation<Interval> = evaluate(
        &f.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    joints(&ev, f)
}

/// At `Sym<Interval>` over the analyzed box of the fixture's variables.
fn over_the_box(f: &Fixture) -> Loops {
    let analyzed = analyzed_box(&f.doc, &AnalysisPolicy::default());
    assert!(
        !analyzed.params().is_empty(),
        "the fixture has a box of width to read over"
    );
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let budget = geom_core::SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let ev: Evaluation<Sym<Interval>> =
            evaluate(&f.doc, None, &CancelToken::new(), &opts, Tol::witness());
        joints(&ev, f)
    })
    .0
}

/// In the door's replay: `Sym<f64>`, every variable a symbol.
fn in_the_replay(f: &Fixture) -> Loops {
    let symbols = EvalOptions {
        symbols: true,
        ..EvalOptions::default()
    };
    editor_core::coincide::with_replay_session(symbols, |o| {
        let ev: Evaluation<Sym<f64>> =
            evaluate(&f.doc, None, &CancelToken::new(), o, Tol::witness());
        joints(&ev, f)
    })
    .0
}

/// `n` joints of one kind and read.
fn all(n: usize, joint: (LoopJointKind, Read)) -> Vec<(LoopJointKind, Read)> {
    vec![joint; n]
}

const CORNER_STORED: (LoopJointKind, Read) = (LoopJointKind::Corner, Read::Stored);
const TANGENT_STORED: (LoopJointKind, Read) = (LoopJointKind::Tangent, Read::Stored);
const TANGENT_BY_IDENTITY: (LoopJointKind, Read) = (LoopJointKind::Tangent, Read::OneSurface);

fn box_top() -> Loops {
    vec![(LoopRole::Outer, all(4, CORNER_STORED))]
}

fn pipe_cap() -> Loops {
    vec![
        (LoopRole::Outer, all(2, TANGENT_BY_IDENTITY)),
        (LoopRole::Ring(0), all(2, TANGENT_BY_IDENTITY)),
    ]
}

fn stadium_cap() -> Loops {
    vec![(LoopRole::Outer, all(4, TANGENT_STORED))]
}

fn filleted_top() -> Loops {
    vec![(LoopRole::Outer, all(8, TANGENT_STORED))]
}

#[test]
fn a_boxs_top_reads_four_stored_corners_at_f64_and_interval() {
    let f = a_box();
    assert_eq!(at_f64(&f), box_top(), "f64");
    assert_eq!(at_interval(&f), box_top(), "Interval");
}

#[test]
fn a_boxs_top_reads_four_stored_corners_over_its_box_and_in_the_replay() {
    let f = a_box();
    assert_eq!(over_the_box(&f), box_top(), "Sym<Interval> over the box");
    assert_eq!(in_the_replay(&f), box_top(), "the replay");
}

#[test]
fn a_pipes_end_cap_reads_each_joint_a_seam_by_identity_at_f64_and_interval() {
    let f = a_pipe();
    assert_eq!(at_f64(&f), pipe_cap(), "f64");
    assert_eq!(at_interval(&f), pipe_cap(), "Interval");
}

#[test]
fn a_pipes_end_cap_reads_each_joint_a_seam_by_identity_over_its_box_and_in_the_replay() {
    let f = a_pipe();
    assert_eq!(over_the_box(&f), pipe_cap(), "Sym<Interval> over the box");
    assert_eq!(in_the_replay(&f), pipe_cap(), "the replay");
}

#[test]
fn a_stadiums_drawn_tangent_joints_read_stored_at_f64_interval_and_in_the_replay() {
    let f = a_stadium();
    assert_eq!(at_f64(&f), stadium_cap(), "f64");
    assert_eq!(at_interval(&f), stadium_cap(), "Interval");
    assert_eq!(in_the_replay(&f), stadium_cap(), "the replay");
}

#[test]
fn a_filleted_boxs_top_reads_eight_stored_tangents_at_f64_and_interval() {
    let f = a_filleted_box();
    assert_eq!(at_f64(&f), filleted_top(), "f64");
    assert_eq!(at_interval(&f), filleted_top(), "Interval");
}

#[test]
fn a_filleted_boxs_top_reads_eight_stored_tangents_in_the_replay() {
    let f = a_filleted_box();
    assert_eq!(in_the_replay(&f), filleted_top(), "the replay");
}
