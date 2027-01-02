//! **A face's loop reads each joint off the body, at every lane**
//! (`topo::face_loop_joints`; FACELOOP U1). Each joint of a planar
//! face's loop is the edge between its two walls: a tangent where the
//! walls lie on one surface record, or where the edge stores a
//! `TangentIntersection` that the fold read beside it does not refute as
//! an end, and otherwise what the fold of its whole wedge decides. Each fixture
//! is read at `f64`, at `Interval`, at `Sym<Interval>` over the box of
//! its variables, and in the door's replay with every variable a symbol
//! (`coincide::with_replay_session`).
//!
//! - **A box's top**: four corners, each read by the fold.
//! - **A pipe's end cap**: two circles of two arcs each; the arcs'
//!   walls lie on one cylinder record, so each joint is a seam by
//!   identity.
//! - **A stadium, extruded**: the sweep states each lateral edge as the
//!   row its two walls share, which says nothing of how they meet, and the
//!   fold reads each drawn tangent joint.
//! - **A box with its four vertical edges filleted, read on its top**:
//!   eight joints, each between a wall and a blend, whose contact edge
//!   the blend stores as a `TangentIntersection`.
//! - **A lune drawn with a cusp**: the kiss stores a tangency where the
//!   fold decides an end, which the read refuses as a cusp.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::names::{EntityKey, Entry};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, CapEnd, Dimension, DocEdit, EntityKind, EvalOptions, Evaluation, Formula, FreeVar,
    LoopEntry, LoopProgram, Node, NodeStanding, ProfileDoc, ProfileProgram, ProgramArcData,
    RecipeNodeId, RoleSeg, StableName, VarDecl, VarName,
};
use geom_core::{Band, Interval, Sym, SymRules, Tol};
use topo::{JointRead, LoopJointKind, LoopRole};

use crate::fixture::{ang, insert, len, step};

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
    loops: Vec<LoopEntry<Formula>>,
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
            slide: editor_core::straight(),
        },
    )
}

/// The name of an extrusion's end cap.
fn end_cap(doc: &editor_core::ProfileDoc, extrude: RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: extrude,
        path: vec![editor_core::test_support::cap_role(
            doc,
            extrude,
            CapEnd::End,
            geom_core::Tol::witness(),
        )],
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
        vec![
            LoopProgram::Rectangle {
                centre: [len(0.0), len(0.0)],
                width: w,
                height: h,
            }
            .into(),
        ],
        d,
    );
    Fixture {
        doc: doc.clone(),
        node,
        face: end_cap(&doc, node),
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
    let (doc, node) = extruded(doc, vec![circle(big).into(), circle(small).into()], d);
    Fixture {
        doc: doc.clone(),
        node,
        face: end_cap(&doc, node),
    }
}

/// A stadium `L` long and `D` wide, each a free length, its four
/// joints drawn tangent, extruded; read on its end cap.
fn a_stadium() -> Fixture {
    use editor_core::{ProgramStep as S, ProgramTarget};
    let doc = ProfileDoc::empty_derived("joint-stadium", Tol::witness());
    let (doc, long) = var(doc, "L", 2.0);
    let (doc, wide) = var(doc, "D", 2.0);
    let chain = LoopProgram::Chain(vec![
        S::Start([len(0.0), len(0.0)]),
        S::Angle(ang(0.0)),
        S::Line(long.clone()),
        S::Tangent,
        S::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point([long.clone(), wide]),
        }),
        S::Tangent,
        S::Line(long),
        S::Tangent,
        S::ArcTo(ProgramArcData::End {
            target: ProgramTarget::StartArriving,
        }),
    ]);
    let (doc, node) = extruded(doc, vec![chain.into()], len(1.0));
    Fixture {
        doc: doc.clone(),
        node,
        face: end_cap(&doc, node),
    }
}

/// The lune between the internally tangent circles `(0, 1)` radius 1
/// and `(0, 2)` radius 2, drawn with a `Cusp` at their kiss, extruded;
/// read on its end cap.
fn a_lune() -> Fixture {
    use editor_core::{ProgramStep as S, ProgramTarget};
    use std::f64::consts::FRAC_PI_2;
    let chain = LoopProgram::Chain(vec![
        S::Start([len(0.0), len(4.0)]),
        S::Angle(ang(-FRAC_PI_2)),
        S::Line(len(2.0)),
        S::Turn(ang(FRAC_PI_2)),
        S::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point([len(0.0), len(0.0)]),
        }),
        S::Cusp,
        S::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Start,
        }),
    ]);
    let doc = ProfileDoc::empty_derived("joint-lune", Tol::witness());
    let (doc, node) = extruded(doc, vec![chain.into()], len(1.0));
    Fixture {
        doc: doc.clone(),
        node,
        face: end_cap(&doc, node),
    }
}

/// [`a_box`] with its four vertical edges filleted at `f`, a free
/// length; read on the box's top as the fillet carries it.
fn a_filleted_box() -> Fixture {
    let Fixture {
        doc,
        node: the_box,
        face: top,
    } = a_box();
    let (doc, radius) = var(doc, "f", 0.2);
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
    let (doc, node) = insert(doc, Node::fillet(the_box, radius, vertical));
    let face = crate::fixture::table(&f64_run(&doc), node)
        .iter()
        .find_map(|(n, _)| (*n == top).then(|| n.clone()))
        .expect("the fillet passes on the box's top");
    Fixture { doc, node, face }
}

/// Where a joint's kind was read, its verdict left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    OneSurface,
    Stored,
    Fold,
    Turn,
}

/// A loop's role and each of its joints' kind and read.
type Loops = Vec<(LoopRole, Vec<(LoopJointKind, Read)>)>;

/// Why a fixture's face has no joints read.
#[derive(Debug, PartialEq)]
enum Refused {
    /// The node does not build: its refusal, spelled.
    Node(String),
    /// The read refuses.
    Joint(topo::LoopJointRefusal),
}

/// The fixture's face read joint by joint in `ev`.
fn joints<T: geom_core::Decide + topo::AtRestPolicy>(
    ev: &Evaluation<T>,
    f: &Fixture,
) -> Result<Loops, Refused> {
    let value = match ev.usable(f.node) {
        Ok(v) => v,
        Err(NodeStanding::Failed { .. } | NodeStanding::Poisoned { .. }) => {
            return Err(Refused::Node(format!("{:?}", ev.node_error(f.node))));
        }
        other => panic!("the node builds or refuses: {other:?}"),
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
    let loops = topo::face_loop_joints(body, face, band).map_err(Refused::Joint)?;
    Ok(loops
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
                        JointRead::Turn => Read::Turn,
                    };
                    (j.kind, read)
                })
                .collect();
            (l.role, joints)
        })
        .collect())
}

fn at_f64(f: &Fixture) -> Result<Loops, Refused> {
    let ev: Evaluation<f64> = evaluate(
        &f.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    joints(&ev, f)
}

fn at_interval(f: &Fixture) -> Result<Loops, Refused> {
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
fn over_the_box(f: &Fixture) -> Result<Loops, Refused> {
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
fn in_the_replay(f: &Fixture) -> Result<Loops, Refused> {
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

const CORNER_FOLDED: (LoopJointKind, Read) = (LoopJointKind::Corner, Read::Fold);
const TANGENT_FOLDED: (LoopJointKind, Read) = (LoopJointKind::Tangent, Read::Fold);
const TANGENT_STORED: (LoopJointKind, Read) = (LoopJointKind::Tangent, Read::Stored);
const TANGENT_BY_IDENTITY: (LoopJointKind, Read) = (LoopJointKind::Tangent, Read::OneSurface);

fn box_top() -> Result<Loops, Refused> {
    Ok(vec![(LoopRole::Outer, all(4, CORNER_FOLDED))])
}

fn pipe_cap() -> Result<Loops, Refused> {
    Ok(vec![
        (LoopRole::Outer, all(2, TANGENT_BY_IDENTITY)),
        (LoopRole::Ring(0), all(2, TANGENT_BY_IDENTITY)),
    ])
}

fn stadium_cap() -> Result<Loops, Refused> {
    Ok(vec![(LoopRole::Outer, all(4, TANGENT_FOLDED))])
}

fn filleted_top() -> Result<Loops, Refused> {
    Ok(vec![(LoopRole::Outer, all(8, TANGENT_STORED))])
}

#[test]
fn a_boxs_top_reads_four_corners_by_the_fold_at_f64_and_interval() {
    let f = a_box();
    assert_eq!(at_f64(&f), box_top(), "f64");
    assert_eq!(at_interval(&f), box_top(), "Interval");
}

#[test]
fn a_boxs_top_reads_four_corners_by_the_fold_over_its_box_and_in_the_replay() {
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
fn a_stadiums_drawn_tangent_joints_read_by_the_fold_at_f64_interval_and_in_the_replay() {
    let f = a_stadium();
    assert_eq!(at_f64(&f), stadium_cap(), "f64");
    assert_eq!(at_interval(&f), stadium_cap(), "Interval");
    assert_eq!(in_the_replay(&f), stadium_cap(), "the replay");
}

#[test]
fn a_stadiums_drawn_tangent_joints_read_by_the_fold_over_its_box() {
    assert_eq!(
        over_the_box(&a_stadium()),
        stadium_cap(),
        "Sym<Interval> over the box of L and D"
    );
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

#[test]
fn a_filleted_boxs_top_reads_eight_stored_tangents_over_its_box() {
    assert_eq!(
        over_the_box(&a_filleted_box()),
        filleted_top(),
        "Sym<Interval> over the box of its sides, height and radius"
    );
}

/// **A drawn cusp reads a cusp**: the lune's walls are tangent cylinders on
/// the ruling they share, and the fold decides an end there, so the read
/// answers a cusp and no tangent, at every lane; the lune's other two
/// joints are corners.
#[test]
fn a_lunes_drawn_cusp_reads_a_cusp_at_f64_interval_and_in_the_replay() {
    let f = a_lune();
    for (lane, read) in [
        ("f64", at_f64(&f)),
        ("Interval", at_interval(&f)),
        ("the replay", in_the_replay(&f)),
    ] {
        let loops = read.unwrap_or_else(|e| panic!("{lane}: every joint reads: {e:?}"));
        let [(LoopRole::Outer, joints)] = loops.as_slice() else {
            panic!("{lane}: the lune has one loop: {loops:?}")
        };
        let kinds = |k| joints.iter().filter(|(kind, _)| *kind == k).count();
        assert_eq!(
            (
                kinds(LoopJointKind::Corner),
                kinds(LoopJointKind::Cusp),
                kinds(LoopJointKind::Tangent)
            ),
            (2, 1, 0),
            "{lane}: {joints:?}"
        );
        assert!(
            joints.contains(&(LoopJointKind::Cusp, Read::Fold)),
            "{lane}: the fold decides the end: {joints:?}"
        );
    }
}
