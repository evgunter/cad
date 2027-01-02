//! **A face's boundary loops, as a reader that holds them by name meets
//! them.** What a reader finds that stored one edge of a hole, or that
//! walks a face's loop at each scalar, where the body changes under it:
//!
//! - **the stored edge name** (`editor_core::resolve`): which cuts leave
//!   it one edge, and which leave it none;
//! - **the walk** (`FaceView::cycle_loops`, `Body::loop_cycle`): one
//!   order, one first edge and one ring index at every scalar, and which
//!   of them an edit elsewhere moves;
//! - **the values** (`topo::readback::vertex_point`, the edge's carrier):
//!   in the door's replay, terms in the document's variables;
//! - **the loop written as profile steps** (`profile::path::program`):
//!   the vertices and the centres that the body holds, replayed at each
//!   scalar with every smooth joint declared.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box, symbol_scope};
use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::test_support::{evaluate, var_text};
use editor_core::{
    Bodies, BodyRead, CancelToken, CapEnd, Dimension, Distribution, DocEdit, EntityKind,
    EvalOptions, Evaluation, Formula, FreeValue, FreeVar, LoopEntry, LoopProgram, NameTable, Node,
    Operand, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    Resolution, RoleSeg, RunCtx, StableName, VarDecl, VarName,
};
use geom_core::sym::report::{name_param, render_of};
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sign, Sym, SymRules, Tol,
};
use profile::path::ArcCarrierScalar;
use profile::path::program::{ArcData, ReplayError, Step, Target, replay_guided, replay_recording};
use profile::structure::{CanonicalStructure, ReplayStructure};
use profile::{ArcSweep, ConstructedProfile, SketchPlane};
use topo::{AtRestPolicy, LoopJointKind, LoopRole};

use crate::fixture::{ang, insert, len, revolve_about, slid, step};

/// A free length whose box is `value ± within`.
pub(crate) fn var(
    doc: ProfileDoc,
    name: &'static str,
    value: f64,
    within: f64,
) -> (ProfileDoc, Formula) {
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(FreeVar::continuous_with(
                Dimension::Length,
                value,
                Distribution::Uniform {
                    lo: -within,
                    hi: within,
                },
            )),
        },
    );
    let id = doc.resolve_var(&VarName::from_static(name).into()).unwrap();
    (doc, Formula::var(id, Dimension::Length))
}

pub(crate) fn set(doc: &ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    let var = doc.resolve_var(&VarName::from_static(name).into()).unwrap();
    let value = FreeValue::Continuous(value);
    step(
        doc.clone(),
        DocEdit::SetVarValue {
            var: var.into(),
            value,
        },
    )
    .0
}

pub(crate) fn extruded(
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

pub(crate) fn end_cap(doc: &ProfileDoc, extrude: RecipeNodeId) -> StableName {
    cap(doc, extrude, CapEnd::End)
}

pub(crate) fn cap(doc: &ProfileDoc, sweep: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: sweep,
        path: vec![editor_core::test_support::cap_role(
            doc,
            sweep,
            end,
            geom_core::Tol::witness(),
        )],
    }
}

pub(crate) fn rectangle(
    centre: [Formula; 2],
    width: Formula,
    height: Formula,
) -> LoopProgram<Formula> {
    LoopProgram::Rectangle {
        centre: centre.into(),
        width,
        height,
    }
}

pub(crate) fn circle(centre: [f64; 2], radius: Formula) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: centre.map(len).into(),
        radius,
    }
}

/// The width of a box that every decision of a fixture's build reads
/// one way over.
pub(crate) const NARROW: f64 = 1e-9;

/// The pipe about z, radii `R` = 1 and `r` = 0.6, `d` = 2 long. Its bore's
/// rim is two arcs that share the vertices at x = ±0.6.
pub(crate) fn a_pipe() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("loop-pipe", Tol::witness());
    let (doc, big) = var(doc, "R", 1.0, NARROW);
    let (doc, small) = var(doc, "r", 0.6, NARROW);
    let (doc, d) = var(doc, "d", 2.0, NARROW);
    extruded(
        doc,
        vec![circle([0.0; 2], big).into(), circle([0.0; 2], small).into()],
        d,
    )
}

/// `body` cut through its whole height by `tool`, a loop extruded about
/// the pipe `at` stands on.
pub(crate) fn cut(
    doc: ProfileDoc,
    at: RecipeNodeId,
    body: RecipeNodeId,
    tool: LoopProgram<Formula>,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, tool) = extruded(doc, vec![tool.into()], len(3.0));
    let (doc, tool) = slid(doc, at, tool, [0.0, 0.0, -0.5]);
    insert(
        doc,
        Node::Subtract {
            from: body.into(),
            tool: tool.into(),
        },
    )
}

/// A box tool centred `(x, y)`, `w` by `h`.
pub(crate) fn slot((x, y): (f64, f64), (w, h): (f64, f64)) -> LoopProgram<Formula> {
    rectangle([len(x), len(y)], len(w), len(h))
}

pub(crate) fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    let opts = EvalOptions::default();
    evaluate(doc, None, &CancelToken::new(), &opts, Tol::witness())
}

pub(crate) fn at_interval(doc: &ProfileDoc) -> Evaluation<Interval> {
    let opts = EvalOptions::default();
    evaluate(doc, None, &CancelToken::new(), &opts, Tol::witness())
}

/// `read` of `doc` evaluated at `Sym<Interval>` over its variables' box.
pub(crate) fn over_the_box<R>(
    doc: &ProfileDoc,
    read: impl FnOnce(&Evaluation<Sym<Interval>>) -> R,
) -> R {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    assert!(!analyzed.params().is_empty(), "the document has a variable");
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let budget = geom_core::SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        read(&evaluate(
            doc,
            None,
            &CancelToken::new(),
            &opts,
            Tol::witness(),
        ))
    })
    .0
}

/// `read` of `doc` evaluated in the door's replay, every variable a symbol.
pub(crate) fn in_the_replay<R>(
    doc: &ProfileDoc,
    read: impl FnOnce(&Evaluation<Sym<f64>>) -> R,
) -> R {
    let symbols = EvalOptions {
        symbols: true,
        ..EvalOptions::default()
    };
    editor_core::coincide::with_replay_session(symbols, |opts| {
        read(&evaluate(
            doc,
            None,
            &CancelToken::new(),
            opts,
            Tol::witness(),
        ))
    })
    .0
}

/// A face's loops: each one's role and, in walk order from its first
/// edge, its edges' names.
pub(crate) type Loops = Vec<(LoopRole, Vec<StableName>)>;

pub(crate) fn table<T: Real + AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> &NameTable {
    if let Some(error) = ev.node_error(node) {
        panic!("refused: {}", error.kind);
    }
    ev.table_at(node).unwrap()
}

pub(crate) fn body<T: AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> &topo::Body<T> {
    if let Some(error) = ev.node_error(node) {
        panic!("refused: {}", error.kind);
    }
    let value = ev.usable(node).unwrap();
    value.payload.output_body(0).unwrap().body()
}

/// The loops of the face `face` names in `table`.
fn walk<T: Real>(body: &topo::Body<T>, table: &NameTable, face: &StableName) -> Loops {
    let Some(Entry::Unique(EntityRef {
        key: EntityKey::Face(face),
        ..
    })) = table.lookup(face)
    else {
        panic!("{face:?} names no face")
    };
    body.face(*face)
        .unwrap()
        .cycle_loops()
        .map(|(l, role)| {
            let topo::LoopBoundary::Cycle { first } = body.get_loop(l.key()).unwrap().boundary
            else {
                unreachable!("a cycle loop")
            };
            let name = |he| {
                let key = EntityKey::Edge(body.get_half_edge(he).unwrap().edge);
                table.name_of(&EntityRef { body: 0, key }).unwrap().clone()
            };
            let edges = body.loop_cycle(first).unwrap().into_iter().map(name);
            (role, edges.collect())
        })
        .collect()
}

pub(crate) fn loops<T: AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
    face: &StableName,
) -> Loops {
    walk(body(ev, node), table(ev, node), face)
}

/// Whether `name`, resolved at `node`'s output as a selection is, is one
/// entity.
pub(crate) fn resolves(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    name: &StableName,
) -> bool {
    let at = doc.output(node, 0).unwrap();
    match editor_core::resolve(RunCtx { doc, eval: ev }, at, name).unwrap() {
        Resolution::Resolved(_) => true,
        Resolution::Failed(_) => false,
        other => panic!("{name:?}: {other:?}"),
    }
}

/// **One keyway anywhere along a bore of two arcs leaves neither arc's
/// name an edge**: in the inside of an arc, across a vertex that the two
/// share, or with a wall on it. What is left of the rim is one arc, which
/// the cut joins across the shared vertex that it keeps, and which is
/// named for both. So the arc that no wall touches loses its name too.
#[test]
fn one_keyway_leaves_neither_arc_of_a_bores_rim_its_name() {
    let (doc, pipe) = a_pipe();
    let cap = end_cap(&doc, pipe);
    let rim = loops(&run(&doc), pipe, &cap)[1].1.clone();
    assert_eq!(rim.len(), 2);
    for (what, key) in [
        ("inside an arc", slot((0.0, 0.55), (0.3, 0.5))),
        ("across +x's vertex", slot((0.55, 0.0), (0.5, 0.3))),
        ("across -x's vertex", slot((-0.55, 0.0), (0.5, 0.3))),
        ("a wall on +x's vertex", slot((0.55, 0.15), (0.5, 0.3))),
    ] {
        let (doc, keyed) = cut(doc.clone(), pipe, pipe, key);
        let ev = run(&doc);
        let ring = &loops(&ev, keyed, &cap)[1].1;
        assert_eq!(
            ring.len(),
            4,
            "{what}: three walls and what is left of the rim"
        );
        let left: Vec<_> = ring
            .iter()
            .filter(|name| matches!(name.path.as_slice(), [RoleSeg::Merged(_)]))
            .collect();
        let [left] = left.as_slice() else {
            panic!("{what}: {ring:?}")
        };
        let [RoleSeg::Merged(joined)] = left.path.as_slice() else {
            unreachable!()
        };
        for arc in &rim {
            assert!(joined.contains(arc), "{what}: {joined:?}");
            assert!(!resolves(&doc, &ev, keyed, arc), "{what}: {arc:?}");
        }
    }
}

/// **A cut that takes both shared vertices at once leaves each arc its
/// name, on what is left of it; a second that divides one of them takes
/// that one's name alone.** The table keeps both stretches of the divided
/// arc. A union passes on neither name, though each arc is one edge
/// before it.
#[test]
fn an_arc_keeps_its_name_shortened_and_loses_it_divided() {
    let (doc, pipe) = a_pipe();
    let cap = end_cap(&doc, pipe);
    let rim = loops(&run(&doc), pipe, &cap)[1].1.clone();
    let (doc, across) = cut(doc, pipe, pipe, slot((0.0, 0.0), (1.6, 0.3)));
    let (doc, both) = cut(doc, pipe, across, slot((0.0, 0.55), (0.3, 0.5)));
    let (doc, lug) = extruded(doc, vec![slot((1.1, 0.0), (0.6, 0.4)).into()], len(1.0));
    let (doc, lug) = slid(doc, pipe, lug, [0.0, 0.0, 0.5]);
    let members = Bodies::spelled(vec![across.into(), lug.into()]);
    let (doc, joined) = insert(doc, Node::Union { members });
    let ev = run(&doc);
    let kept = |node| {
        let kept: Vec<_> = rim
            .iter()
            .map(|arc| resolves(&doc, &ev, node, arc))
            .collect();
        kept
    };
    assert_eq!(kept(across), [true, true]);
    assert_eq!(kept(both), [false, true]);
    for arc in &rim {
        let worn = StableName {
            kind: EntityKind::Edge,
            node: joined,
            path: vec![RoleSeg::From {
                read: doc.output(across, 0).unwrap(),
                of: arc.clone().into(),
            }],
        };
        assert_eq!(table(&ev, joined).denotes(&worn), None);
        assert!(!resolves(&doc, &ev, joined, &worn));
    }
}

/// **A rim that is one closed edge keeps its name past one keyway, and
/// loses it past two**: a pipe revolved whole, whose rims have no vertex
/// that a cut could join them across.
#[test]
fn a_closed_rim_keeps_its_name_past_one_keyway() {
    let doc = ProfileDoc::empty_derived("loop-revolved", Tol::witness());
    let (doc, half) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![slot((0.8, 1.0), (0.4, 2.0)).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, pipe) = insert(
        doc,
        revolve_about(half, (0.0, 0.0), ang(FRAC_PI_2), ang(TAU)),
    );
    let ev = run(&doc);
    let whole = ev
        .usable(pipe)
        .unwrap()
        .payload
        .output_body(0)
        .unwrap()
        .body();
    let names = ev.table(doc.output(pipe, 0).unwrap()).unwrap();
    let cap = names
        .iter()
        .find_map(|(name, entry)| {
            let Entry::Unique(EntityRef {
                key: EntityKey::Face(face),
                ..
            }) = entry
            else {
                return None;
            };
            let pose = topo::readback::face_pose(whole, *face).unwrap();
            let ringed = whole.face(*face).unwrap().cycle_loops().count() == 2;
            (ringed && (pose.origin.y - 2.0).abs() < 1e-9).then(|| name.clone())
        })
        .unwrap();
    let ring = walk(whole, names, &cap)[1].1.clone();
    let [rim] = ring.as_slice() else {
        panic!("one closed edge: {ring:?}")
    };
    for (what, key, stands) in [
        ("at +x", slot((0.55, 1.0), (0.5, 3.0)), true),
        ("at -x", slot((-0.55, 1.0), (0.5, 3.0)), true),
        ("two, by one slot", slot((0.0, 1.0), (1.6, 3.0)), false),
    ] {
        let pipe = || Operand::output(pipe, 0);
        let (doc, tool) = extruded(doc.clone(), vec![key.into()], len(0.3));
        let (doc, tool) = slid(doc, pipe(), tool, [0.0, 0.0, -0.15]);
        let from = BodyRead::plain(pipe());
        let tool = tool.into();
        let (doc, keyed) = insert(doc, Node::Subtract { from, tool });
        let ev = run(&doc);
        assert_eq!(resolves(&doc, &ev, keyed, rim), stands, "{what}");
    }
}

/// **A rib across a hole, flush with the plate's top, makes two rings of
/// one**: each of the two sides that it does not touch keeps its name and
/// is one edge, a side of its own ring, and each that it cuts is a stretch
/// in either ring, under its name with that stretch's two ends, and is
/// denoted by neither. A rib whose top is lower leaves the ring whole.
#[test]
fn a_rib_across_a_hole_leaves_the_sides_it_misses_their_names() {
    let doc = ProfileDoc::empty_derived("loop-plate", Tol::witness());
    let outline = slot((0.0, 0.0), (4.0, 3.0));
    let hole = slot((0.0, 0.0), (2.0, 1.0));
    let (doc, plate) = extruded(doc, vec![outline.into(), hole.into()], len(1.0));
    let sides = loops(&run(&doc), plate, &end_cap(&doc, plate))[1].1.clone();
    assert_eq!(sides.len(), 4);
    for (top, rings) in [(1.0, 2), (0.9, 1)] {
        let (doc, rib) = extruded(
            doc.clone(),
            vec![slot((0.0, 0.0), (0.4, 1.6)).into()],
            len(0.7),
        );
        let (doc, rib) = slid(doc, plate, rib, [0.0, 0.0, top - 0.7]);
        let members = Bodies::spelled(vec![plate.into(), rib.into()]);
        let (doc, both) = insert(doc, Node::Union { members });
        let ev = run(&doc);
        let names = table(&ev, both);
        let from = |name: &StableName| StableName {
            kind: name.kind,
            node: both,
            path: vec![RoleSeg::From {
                read: doc.output(plate, 0).unwrap(),
                of: name.clone().into(),
            }],
        };
        let worn = from(&end_cap(&doc, plate));
        let (face, _) = names
            .iter()
            .find(|(name, _)| {
                **name == worn
                    || matches!(name.path.as_slice(), [RoleSeg::Merged(of)] if of.contains(&worn))
            })
            .unwrap();
        let found = walk(body(&ev, both), names, face);
        assert_eq!(found.len(), 1 + rings, "the rib's top at {top}");
        for (i, side) in sides.iter().enumerate() {
            let side = from(side);
            // Sides 0 and 2 run along x, across the rib.
            let kept = rings == 1 || i % 2 == 1;
            assert_eq!(resolves(&doc, &ev, both, &side), kept);
            assert_eq!(names.denotes(&side).is_some(), kept);
            let holds = |ring: &(LoopRole, Vec<StableName>)| {
                ring.1
                    .iter()
                    .filter(|name| name.path.starts_with(&side.path))
                    .count()
            };
            let held: Vec<_> = found[1..].iter().map(holds).collect();
            if kept {
                assert_eq!(held.iter().sum::<usize>(), 1, "{side:?}");
            } else {
                assert_eq!(held, [1, 1], "{side:?}");
            }
        }
    }
}

/// A document, the node whose body is read, and the face read there.
#[derive(Clone)]
pub(crate) struct Fixture {
    pub(crate) doc: ProfileDoc,
    pub(crate) node: RecipeNodeId,
    pub(crate) face: StableName,
}

fn pipe() -> Fixture {
    let (doc, node) = a_pipe();
    let face = end_cap(&doc, node);
    Fixture { doc, node, face }
}

/// The pipe with one keyway inside the arc y > 0, its place and its sides
/// variables.
pub(crate) fn keyed_pipe() -> Fixture {
    let (doc, pipe) = a_pipe();
    let (doc, x) = var(doc, "kx", 0.0, NARROW);
    let (doc, y) = var(doc, "ky", 0.55, NARROW);
    let (doc, w) = var(doc, "kw", 0.3, NARROW);
    let (doc, h) = var(doc, "kh", 0.5, NARROW);
    let (doc, node) = cut(doc, pipe, pipe, rectangle([x, y], w, h));
    let face = end_cap(&doc, pipe);
    Fixture { doc, node, face }
}

/// A box, 2 by 1.5 by 1, its four upright edges filleted at 0.2, each
/// variable's box `within` wide either way.
pub(crate) fn filleted_box(within: f64) -> Fixture {
    let doc = ProfileDoc::empty_derived("loop-box", Tol::witness());
    let (doc, w) = var(doc, "w", 2.0, within);
    let (doc, h) = var(doc, "h", 1.5, within);
    let (doc, d) = var(doc, "d", 1.0, within);
    let (doc, b) = extruded(doc, vec![rectangle([len(0.0), len(0.0)], w, h).into()], d);
    let (doc, f) = var(doc, "f", 0.2, within);
    let uprights = table(&run(&doc), b)
        .iter()
        .filter(|(name, _)| matches!(name.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .map(|(name, _)| name.clone())
        .collect();
    let (doc, node) = insert(doc, Node::fillet(b, f, uprights));
    let face = end_cap(&doc, b);
    Fixture { doc, node, face }
}

/// Two straights `L` = 2 long, `D` = 2 apart, joined by half circles.
fn stadium(within: f64) -> Fixture {
    let doc = ProfileDoc::empty_derived("loop-stadium", Tol::witness());
    let (doc, long) = var(doc, "L", 2.0, within);
    let (doc, wide) = var(doc, "D", 2.0, within);
    let end = |target| ProgramStep::ArcTo(ProgramArcData::End { target });
    let chain = vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Angle(ang(0.0)),
        ProgramStep::Line(long.clone()),
        ProgramStep::Tangent,
        end(ProgramTarget::Point([long.clone(), wide].into())),
        ProgramStep::Tangent,
        ProgramStep::Line(long),
        ProgramStep::Tangent,
        end(ProgramTarget::StartArriving),
    ];
    let (doc, node) = extruded(doc, vec![LoopProgram::Chain(chain).into()], len(1.0));
    let face = end_cap(&doc, node);
    Fixture { doc, node, face }
}

/// One side of a loop as the body holds it: its ends, its circle's centre,
/// radius and winding seen against +z where it is an arc, and the joint
/// that it leaves.
struct Side<T: Real> {
    start: Point3<T>,
    end: Point3<T>,
    arc: Option<(Point3<T>, T, ArcSweep)>,
    joint: LoopJointKind,
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn sides<T: AtRestPolicy + Decide>(ev: &Evaluation<T>, f: &Fixture, at: usize) -> Vec<Side<T>> {
    let names = table(ev, f.node);
    let body = body(ev, f.node);
    let Some(Entry::Unique(EntityRef {
        key: EntityKey::Face(face),
        ..
    })) = names.lookup(&f.face)
    else {
        panic!("no face")
    };
    let read = &topo::face_loop_joints(body, *face, band()).unwrap()[at];
    let point = |vertex| topo::readback::vertex_point(body, vertex).unwrap();
    let next = read.joints.iter().cycle().skip(1);
    read.joints
        .iter()
        .zip(next)
        .map(|(joint, next)| {
            let arc = match body
                .edge(joint.leaving)
                .unwrap()
                .certified()
                .unwrap()
                .carrier()
            {
                topo::Curve3::Line(_) => None,
                topo::Curve3::Circle(circle) => {
                    let pose = topo::readback::edge_pose(body, joint.leaving).unwrap();
                    let plus = body.get_edge(joint.leaving).unwrap().he_plus;
                    let along = body.get_half_edge(plus).unwrap().parent_loop == read.r#loop;
                    let up = pose.axis.z.sign_within(band()).unwrap().sign == Sign::Positive;
                    let winding = if up == along {
                        ArcSweep::Ccw
                    } else {
                        ArcSweep::Cw
                    };
                    Some((pose.origin, circle.radius(), winding))
                }
                other => panic!("{:?}", other.kind()),
            };
            let (start, end) = (point(joint.vertex), point(next.vertex));
            Side {
                start,
                end,
                arc,
                joint: joint.kind,
            }
        })
        .collect()
}

/// Twice the area that a loop at `f64` runs round, seen against +z: over
/// zero where it runs counterclockwise.
fn turned(sides: &[Side<f64>]) -> f64 {
    sides
        .iter()
        .map(|side| {
            let (a, b) = (side.start, side.end);
            let Some((c, r, winding)) = side.arc else {
                return a.x * b.y - a.y * b.x;
            };
            let angle = |p: Point3<f64>| (p.y - c.y).atan2(p.x - c.x);
            let swept = match winding {
                ArcSweep::Ccw => (angle(b) - angle(a)).rem_euclid(TAU),
                ArcSweep::Cw => -(angle(a) - angle(b)).rem_euclid(TAU),
            };
            r * r * swept + c.x * (b.y - a.y) - c.y * (b.x - a.x)
        })
        .sum()
}

/// **One walk at every scalar and at every value**: a face's loops come in
/// one order, each from one first edge round one way, by its edges' names,
/// at `f64`, at `Interval`, over the variables' box and in the replay, and
/// where a variable moves with no change in what meets what. The outline
/// runs counterclockwise about the face's outward normal, and a hole
/// clockwise.
fn walks_alike(f: &Fixture, moved: &[(&'static str, f64)]) {
    let ev = run(&f.doc);
    let base = loops(&ev, f.node, &f.face);
    for (i, (role, _)) in base.iter().enumerate() {
        let outer = *role == LoopRole::Outer;
        assert_eq!(turned(&sides(&ev, f, i)) > 0.0, outer, "{role:?}");
    }
    assert_eq!(loops(&at_interval(&f.doc), f.node, &f.face), base);
    let boxed = over_the_box(&f.doc, |ev| loops(ev, f.node, &f.face));
    assert_eq!(boxed, base);
    let replayed = in_the_replay(&f.doc, |ev| loops(ev, f.node, &f.face));
    assert_eq!(replayed, base);
    for &(name, value) in moved {
        let ev = run(&set(&f.doc, name, value));
        assert_eq!(loops(&ev, f.node, &f.face), base, "{name} = {value}");
    }
}

#[test]
fn a_pipes_cap_walks_alike_at_every_scalar() {
    walks_alike(&pipe(), &[("r", 0.4), ("R", 1.5), ("d", 0.5)]);
}

/// The box lane of this one needs more than a test thread's default stack.
///
/// Pinned red at the least ε, where the box lane refuses the keyway's cut
/// on an undecided join of two germs:
/// `work/faceloop/a-keyed-pipes-cap-is-refused-over-the-box-at-the-least-eps.md`.
#[test]
fn a_keyed_pipes_cap_walks_alike_at_every_scalar() {
    let deep = std::thread::Builder::new().stack_size(64 << 20);
    let run = deep.spawn(|| {
        test_utils::pinned_red::row(
            Tol::witness().eps(),
            &[test_utils::least_eps()],
            "the keyed pipe's cap over the box",
            &[
                "refused: the Boolean op refused",
                "how the sections' ends pair up where the two solids meet is undecided",
            ],
            || walks_alike(&keyed_pipe(), &[("r", 0.45), ("kw", 0.1), ("kx", 0.05)]),
        );
    });
    run.unwrap().join().unwrap();
}

#[test]
fn a_filleted_boxs_top_walks_alike_at_every_scalar() {
    let moved = [("w", 1.0), ("h", 3.0), ("f", 0.05)];
    walks_alike(&filleted_box(NARROW), &moved);
}

#[test]
fn a_stadiums_cap_walks_alike_at_every_scalar() {
    walks_alike(&stadium(NARROW), &[("L", 0.5), ("D", 0.7)]);
}

/// **A hole's place among its face's rings is no name for it**: a hole
/// drilled before the keyway moves the keyed bore from the first ring to
/// the second, and one drilled after leaves it. Its own walk is the same.
#[test]
fn a_ring_moves_in_its_faces_order_where_a_hole_is_put_in_before_it() {
    let (doc, pipe) = a_pipe();
    let cap = end_cap(&doc, pipe);
    let hole = || circle([0.0, -0.8], len(0.1));
    let key = || slot((0.0, 0.55), (0.3, 0.5));
    let (doc, keyed) = cut(doc, pipe, pipe, key());
    let (doc, after) = cut(doc, pipe, keyed, hole());
    let (doc, drilled) = cut(doc, pipe, pipe, hole());
    let (doc, before) = cut(doc, pipe, drilled, key());
    let ev = run(&doc);
    let read = |node| loops(&ev, node, &cap);
    let sizes = |node| -> Vec<usize> { read(node)[1..].iter().map(|(_, l)| l.len()).collect() };
    assert_eq!(sizes(after), [4, 2]);
    assert_eq!(sizes(before), [2, 4]);
    assert_eq!(read(after)[1].1, read(keyed)[1].1);
}

/// **In the replay each point and radius is a term in the document's
/// variables**: a rim's radius and vertex in `r`, and a point where the
/// keyway's wall meets the bore in the wall's place and the radius.
#[test]
fn a_loops_points_and_radii_are_terms_in_the_documents_variables() {
    let f = keyed_pipe();
    let scope = symbol_scope(f.doc.id(), None);
    for (id, _) in f.doc.free_vars() {
        let name = format!("<{}>", var_text(&f.doc.spoken_var(id)));
        name_param(ParamSymbol::new(id.0.digest() ^ scope), &name);
    }
    in_the_replay(&f.doc, |ev| {
        let reads = |x: Sym<f64>, names: &[&str]| {
            let term = render_of(x.node()).unwrap();
            for name in names {
                assert!(term.contains(&format!("<{name}>")), "no {name} in {term}");
            }
        };
        let ring = sides(ev, &f, 1);
        let (_, radius, _) = ring.iter().find_map(|side| side.arc).unwrap();
        reads(radius, &["r"]);
        let ends = ring.iter().filter(|side| side.arc.is_some());
        for arc in ends {
            for met in [arc.start, arc.end] {
                reads(met.x, &["r", "kx", "kw"]);
                reads(met.z, &["d"]);
            }
        }
    });
}

/// How an arc that leaves a smooth joint is written.
#[derive(Clone, Copy, Debug)]
enum Written {
    /// `arc_to(Center { c, winding, p })`, about the centre the body holds.
    Center,
    /// `arc_to(End { p })`, its centre derived from the arriving tangent.
    End,
}

/// `sides` as profile steps from its second side on, each smooth joint
/// declared, the closing one by `StartArriving`. No heading is bound at the
/// first step, so an arc there is about its centre.
fn steps<T: Real>(sides: &[Side<T>], written: Written) -> Vec<Step<T>> {
    let flat = |p: Point3<T>| Point2::new(p.x, p.y);
    let n = sides.len();
    let first = &sides[1];
    let mut out = vec![Step::Start(flat(first.start))];
    for i in 0..n {
        let side = &sides[(1 + i) % n];
        assert_eq!(side.joint, LoopJointKind::Tangent);
        if i > 0 {
            out.push(Step::Tangent);
        }
        let target = if i + 1 < n {
            Target::Point(flat(side.end))
        } else {
            Target::StartArriving
        };
        out.push(match (side.arc, written) {
            (None, _) => Step::LineTo(target),
            (Some(_), Written::End) if i > 0 => Step::ArcTo(ArcData::End { target }),
            (Some((c, _, winding)), _) => Step::ArcTo(ArcData::Center {
                c: flat(c),
                winding,
                target,
            }),
        });
    }
    out
}

/// `f`'s outline as steps at `ev`'s scalar, replayed and validated under
/// the structure that `f64` recorded, as the evaluator does.
fn rewritten<T: ArcCarrierScalar + AtRestPolicy>(
    ev: &Evaluation<T>,
    f: &Fixture,
    written: Written,
    (replayed, canonical): &(ReplayStructure, CanonicalStructure),
) -> Result<(), ReplayError<T>> {
    let steps = steps(&sides(ev, f, 0), written);
    let loop_ = replay_guided(&steps, replayed, Tol::witness())?;
    let profile = ConstructedProfile::new(SketchPlane::xy(), vec![loop_]);
    let valid = profile.validate_guided(Tol::witness(), canonical);
    assert!(valid.is_ok(), "{written:?}: {:?}", valid.err());
    Ok(())
}

fn recorded(f: &Fixture, written: Written) -> (ReplayStructure, CanonicalStructure) {
    let steps = steps(&sides(&run(&f.doc), f, 0), written);
    let (loop_, replayed) = replay_recording(&steps, Tol::witness()).unwrap();
    let profile = ConstructedProfile::new(SketchPlane::xy(), vec![loop_]);
    let (_, canonical) = profile.validate_recording(Tol::witness()).unwrap();
    (replayed, canonical)
}

/// **The body's own vertices and centres, written back as profile steps,
/// pass every check at every scalar**, whichever way an arc is written, and
/// with a side a thousandth as long as the fillet beside it.
#[test]
fn a_smooth_loop_written_as_steps_passes_at_every_scalar() {
    let boxed = filleted_box(NARROW);
    let short = Fixture {
        doc: set(&boxed.doc, "f", 0.7499),
        ..boxed.clone()
    };
    for f in [stadium(NARROW), boxed, short] {
        for written in [Written::Center, Written::End] {
            let at = recorded(&f, written);
            rewritten(&at_interval(&f.doc), &f, written, &at).unwrap();
            in_the_replay(&f.doc, |ev| rewritten(ev, &f, written, &at).unwrap());
            over_the_box(&f.doc, |ev| rewritten(ev, &f, written, &at).unwrap());
        }
    }
}

/// **Over a wider box an arc written by its end alone refuses where the
/// same arc about its centre passes.** Each `End` derives its centre and
/// its leaving tangent from the arc before, so a loop's doubt grows arc by
/// arc, and past four the closing joint is undecided.
#[test]
fn over_a_wide_box_an_arc_about_its_centre_passes_where_its_end_alone_refuses() {
    let f = filleted_box(1e-3);
    for (written, passes) in [(Written::Center, true), (Written::End, false)] {
        let at = recorded(&f, written);
        let read = over_the_box(&f.doc, |ev| {
            rewritten(ev, &f, written, &at).map_err(|e| e.to_string())
        });
        assert_eq!(read.is_ok(), passes, "{written:?}: {read:?}");
        if let Err(refusal) = read {
            assert!(
                refusal.contains("seam arrival turns is undecided"),
                "{refusal}"
            );
        }
    }
}
