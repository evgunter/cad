//! **`GeomPred::EdgeTurn`** (`docs/SELECT-DESIGN.md` §1, "Which way an
//! edge turns"): an edge is picked by the angle its material fills
//! there, as the finished body keeps it, and an edge the body keeps no
//! answer for refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture::{self, ang, insert, len};
use editor_core::{
    Axis3, Bodies, BodyRead, CancelToken, CurveKind, CurveKindSet, DrawnPiece, EdgeTurn,
    EdgeTurnSet, EntityKind, EvalOptions, Evaluation, Formula, GeomPred, LoftMatch, LoftSection,
    LoftStrut, LoftStrutEnd, LoopProgram, NamePat, Node, Operand, PieceRole, ProfileDoc,
    ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, SelectRefusal,
    Selector, StableName, StationMove, SurfaceKindSet, TurnUnread, all_edges, evaluate,
    select_where,
};
use geom::SurfaceKind;
use geom_core::{Decide, Interval, Tol};
use topo::{AtRestPolicy, FinishedBody as _};

/// The creases, either way.
const SHARP: [EdgeTurn; 2] = [EdgeTurn::Convex, EdgeTurn::Concave];

fn eval<T>(doc: &ProfileDoc) -> Evaluation<T>
where
    T: editor_core::OwnRecord,
{
    evaluate::<T>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing cancels the run")
}

fn doc() -> ProfileDoc {
    ProfileDoc::empty_derived("an-edge-turns-as-its-body-keeps", Tol::witness())
}

fn profile(doc: ProfileDoc, loops: Vec<LoopProgram<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: loops.into_iter().map(Into::into).collect(),
            ids: Vec::new(),
            on: None,
        }),
    )
}

/// `loops` as a profile, extruded 1 m.
fn extruded(loops: Vec<LoopProgram<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = profile(doc(), loops);
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    )
}

/// The `kind`s that `atoms` keep.
fn filtered<T: AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: RecipeNodeId,
    kind: EntityKind,
    atoms: &[GeomPred],
) -> Result<Vec<StableName>, SelectRefusal> {
    select_where(
        ev,
        at,
        &Selector::of(NamePat::of_kind(kind)),
        atoms,
        &doc().var_env::<T>(),
        Tol::witness(),
    )
}

fn turning(turns: impl IntoIterator<Item = EdgeTurn>) -> GeomPred {
    GeomPred::EdgeTurn(EdgeTurnSet::of(turns))
}

/// The edges that turn each way, in [`EdgeTurn::ALL`]'s order, which
/// between them are every edge.
fn sorted<T: AtRestPolicy + Decide>(ev: &Evaluation<T>, at: RecipeNodeId) -> [Vec<StableName>; 3] {
    let ways = EdgeTurn::ALL.map(|t| filtered(ev, at, EntityKind::Edge, &[turning([t])]).unwrap());
    let mut every: Vec<StableName> = ways.iter().flatten().cloned().collect();
    every.sort();
    let mut all = all_edges(ev, at);
    all.sort();
    assert_eq!(every, all, "each edge turns one of the three ways");
    ways
}

/// How many edges turn each way.
fn counts(ev: &Evaluation<f64>, at: RecipeNodeId) -> [usize; 3] {
    sorted(ev, at).map(|way| way.len())
}

/// The one body `at` holds, finished.
fn finished(ev: &Evaluation<f64>, at: RecipeNodeId) -> std::sync::Arc<topo::AtRestBody<f64>> {
    let value = ev.value(at).unwrap_or_else(|| panic!("{:?}", ev.stand(at)));
    let framed = value.payload.output_body(0).unwrap();
    framed.holding().finished(Tol::witness()).unwrap()
}

/// A block with a pocket cut in its top.
fn pocketed() -> (ProfileDoc, RecipeNodeId) {
    let (doc, plate) = block(doc(), (0.0, 3.0), (0.0, 1.0), 0.5);
    let (doc, tool) = block_on(doc, plate, (1.0, 2.0), (0.25, 0.75), 0.2, 1.0);
    insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(plate)),
            tool: Bodies::spelled(vec![tool.into()]),
        },
    )
}

/// **A box turns convex at every edge, and a set of turns is any of
/// them.** Nothing but an edge turns.
#[test]
fn a_box_is_convex_all_round() {
    let (doc, cube) = extruded(vec![LoopProgram::rectangle(0.0, 0.0, 1.0, 1.0).unwrap()]);
    let ev = eval::<f64>(&doc);
    assert_eq!(counts(&ev, cube), [12, 0, 0]);
    let ask = |kind, turns: &[EdgeTurn]| {
        filtered(&ev, cube, kind, &[turning(turns.iter().copied())]).unwrap()
    };
    assert_eq!(ask(EntityKind::Edge, &SHARP).len(), 12);
    assert!(ask(EntityKind::Edge, &[EdgeTurn::Smooth, EdgeTurn::Concave]).is_empty());
    for kind in [EntityKind::Face, EntityKind::Vertex, EntityKind::Body] {
        assert!(ask(kind, &EdgeTurn::ALL).is_empty(), "{kind:?}");
    }
}

/// **A pocket's mouth is convex and the edges inside it are concave**,
/// and a boss's foot is concave where its top is convex.
#[test]
fn a_pocket_and_a_boss_turn_both_ways() {
    let (cut, pocket) = pocketed();
    let ev = eval::<f64>(&cut);
    assert_eq!(counts(&ev, pocket), [12 + 4, 0, 4 + 4]);

    let (doc, plate) = block(doc(), (0.0, 3.0), (0.0, 1.0), 0.5);
    let (doc, boss) = block_on(doc, plate, (1.0, 2.0), (0.25, 0.75), 0.5, 1.0);
    let (doc, joined) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![plate.into(), boss.into()]),
        },
    );
    let ev = eval::<f64>(&doc);
    assert_eq!(counts(&ev, joined), [12 + 4 + 4, 0, 4]);
}

/// **A cylinder's rims are convex and its seams smooth**, though both have
/// a cylinder beside them.
#[test]
fn a_cylinders_seam_is_smooth() {
    let (doc, rod) = extruded(vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap()]);
    let ev = eval::<f64>(&doc);
    let lines = GeomPred::CurveKind(CurveKindSet::just(CurveKind::Line));
    let seams = filtered(&ev, rod, EntityKind::Edge, &[lines]).unwrap();
    let [convex, smooth, concave] = sorted(&ev, rod);
    assert!(!seams.is_empty() && !convex.is_empty());
    assert_eq!((smooth, concave), (seams, vec![]));
}

/// **A fillet's rims are smooth**: it shares a tangent plane with each
/// wall it runs into, and a kind pair cannot tell the two rims it has
/// there from its two ends.
#[test]
fn a_fillets_rims_are_smooth() {
    let (doc, cube) = extruded(vec![LoopProgram::rectangle(0.0, 0.0, 1.0, 1.0).unwrap()]);
    let edge = all_edges(&eval::<f64>(&doc), cube).remove(0);
    let (doc, rolled) = insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::output(cube, 0), vec![edge]),
        },
    );
    let ev = eval::<f64>(&doc);
    assert_eq!(counts(&ev, rolled), [11 + 2, 2, 0]);
    let beside = |k| SurfaceKindSet::just(k);
    let round = GeomPred::AdjacentKinds(beside(SurfaceKind::Plane), beside(SurfaceKind::Cylinder));
    let ask = |atoms: &[GeomPred]| {
        filtered(&ev, rolled, EntityKind::Edge, atoms)
            .unwrap()
            .len()
    };
    assert_eq!(ask(std::slice::from_ref(&round)), 4);
    assert_eq!(ask(&[round, turning(SHARP)]), 2);
}

/// Half the lip between two circles that kiss at the origin, one inside
/// the other: its material thins to nothing at the kiss.
fn lip() -> LoopProgram<Formula> {
    let quarter = std::f64::consts::FRAC_PI_2;
    LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(4.0)]),
        ProgramStep::Angle(ang(-quarter)),
        ProgramStep::Line(len(2.0)),
        ProgramStep::Turn(ang(quarter)),
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point([len(0.0), len(0.0)]),
        }),
        ProgramStep::Cusp,
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Start,
        }),
    ])
}

/// **An edge where the material thins to nothing is convex, and one
/// where the gap does is concave**, though the two faces are tangent at
/// each: a prism on a cusped lip, and a slab with the same lip cut
/// through it.
#[test]
fn a_cusp_is_convex_and_a_slit_concave() {
    let upright = GeomPred::CurveKind(CurveKindSet::just(CurveKind::Line));
    let ends = |loops, want: geom_brep::WedgeEnd| {
        let (doc, body) = extruded(loops);
        let ev = eval::<f64>(&doc);
        let held = finished(&ev, body);
        let kept: Vec<_> = held
            .edges()
            .filter_map(|(e, _)| held.edge_class(e))
            .filter(|class| *class == topo::EdgeClass::End(want))
            .collect();
        assert_eq!(kept.len(), 1, "one edge ends in a {}", want.name());
        let [convex, smooth, concave] = EdgeTurn::ALL.map(|t| {
            let atoms = [upright.clone(), turning([t])];
            filtered(&ev, body, EntityKind::Edge, &atoms).unwrap().len()
        });
        [convex, smooth, concave]
    };
    // The lip's three corners, and the lines its straight side runs on.
    assert_eq!(ends(vec![lip()], geom_brep::WedgeEnd::Cusp), [5, 0, 0]);
    let slab = LoopProgram::rectangle(0.0, 2.0, 8.0, 6.0).unwrap();
    assert_eq!(
        ends(vec![slab, lip()], geom_brep::WedgeEnd::Slit),
        [12 + 2, 0, 3]
    );
}

/// **A turned copy and a mirror image turn as the original does.**
#[test]
fn a_moved_body_and_its_mirror_image_turn_the_same() {
    let (doc, pocket) = pocketed();
    let plane = fixture::plane_on(&doc, pocket, [3.0, 0.5, 0.25], [1.0, 0.0, 0.0]);
    let (doc, image) = insert(
        doc,
        Node::Mirror {
            body: pocket.into(),
            plane,
        },
    );
    let (doc, copy) = fixture::in_world(
        doc,
        pocket,
        &editor_core::Frame {
            columns: [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.64, 0.6]],
            translation: [310.3, -120.7, 77.1],
        },
    );
    let ev = eval::<f64>(&doc);
    for at in [pocket, image, copy] {
        assert_eq!(counts(&ev, at), [16, 0, 8]);
    }
}

/// **A value held at a box scalar answers as the same value does at
/// `f64`**, a sweep's and a boolean's.
#[test]
fn a_box_scalar_answers_as_f64_does() {
    let square = LoopProgram::rectangle(0.0, 0.0, 1.0, 1.0).unwrap();
    for (doc, at) in [pocketed(), extruded(vec![square])] {
        assert_eq!(
            sorted(&eval::<Interval>(&doc), at),
            sorted(&eval::<f64>(&doc), at)
        );
    }
}

/// **A box scalar's leaf is finished once for the question**, not once an
/// edge.
#[test]
#[cfg(debug_assertions)]
fn a_box_scalars_leaf_is_finished_once() {
    let (doc, cube) = extruded(vec![LoopProgram::rectangle(0.0, 0.0, 1.0, 1.0).unwrap()]);
    let boxed = eval::<Interval>(&doc);
    let before = topo::finishes_on_this_thread();
    let convex = filtered(
        &boxed,
        cube,
        EntityKind::Edge,
        &[turning([EdgeTurn::Convex])],
    );
    assert_eq!(convex.unwrap().len(), 12);
    assert_eq!(topo::finishes_on_this_thread() - before, 1);
}

/// **A query for no turn at all refuses**, whatever it is asked of.
#[test]
fn asking_for_no_turn_refuses() {
    let (doc, cube) = extruded(vec![LoopProgram::rectangle(0.0, 0.0, 1.0, 1.0).unwrap()]);
    let ev = eval::<f64>(&doc);
    for kind in [EntityKind::Edge, EntityKind::Face] {
        let asked = filtered(&ev, cube, kind, &[turning([])]);
        assert!(
            matches!(asked, Err(SelectRefusal::NoTurnAsked)),
            "{asked:?}"
        );
    }
}

/// A square lofted to a triangle, the square's near side to the triangle's
/// near corner, and that corner's far neighbour `by` nearer than the wall
/// that narrows to the corner runs. The strut from the square's second
/// corner is convex, and at the triangle its walls lean the other way by
/// about `by`.
fn a_strut_past_flat(by: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, foot) = profile(
        doc(),
        vec![LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap()],
    );
    let (doc, head) = profile(
        doc,
        vec![LoopProgram::polygon([(0.5, 1.0), (1.5, 1.0 - by), (1.5, 2.0)]).unwrap()],
    );
    let corner = |section: RecipeNodeId, k: usize| {
        let Some(Node::Profile(program)) = doc.node(section) else {
            panic!("a profile");
        };
        LoftStrutEnd::Vertex {
            piece: DrawnPiece {
                step: program.ids[0][k + 1],
                role: PieceRole::Leg,
                member: Vec::new(),
            },
        }
    };
    let struts = [(0, 0), (1, 0), (2, 1), (3, 2)].map(|(a, b)| LoftStrut {
        ends: vec![corner(foot, a), corner(head, b)],
        id: None,
    });
    insert(
        doc,
        Node::Loft {
            first: foot.into(),
            then: vec![LoftSection {
                id: None,
                profile: head.into(),
                station: vec![StationMove::Slide {
                    along: Axis3::Z,
                    by: len(1.0),
                }],
            }],
            matching: LoftMatch::Struts(struts.to_vec()),
            v_degree: Formula::count(1),
            first_id: None,
        },
    )
}

/// **An edge the body was accepted with no class for refuses, naming it**,
/// even under a set of every turn, and kinds asked for ahead of the turn
/// leave it out only where they are not its own: a strut whose faces lean, at its head, the other way by more
/// than the band and by too little to be decided past it.
#[test]
fn an_edge_with_no_class_refuses() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let (doc, loft) = a_strut_past_flat(3.0 * zero);
    let ev = eval::<f64>(&doc);
    let held = finished(&ev, loft);
    let table = ev.table_at(loft).unwrap();
    let unclassed: Vec<StableName> = all_edges(&ev, loft)
        .into_iter()
        .filter(|name| {
            let Some(editor_core::names::Entry::Unique(found)) = table.lookup(name) else {
                panic!("one edge");
            };
            let editor_core::names::EntityKey::Edge(e) = found.key else {
                panic!("an edge");
            };
            held.edge_class(e).is_none()
        })
        .collect();
    assert_eq!(unclassed.len(), 1, "the strut: {unclassed:?}");
    for turns in [&EdgeTurn::ALL[..], &SHARP] {
        match filtered(
            &ev,
            loft,
            EntityKind::Edge,
            &[turning(turns.iter().copied())],
        ) {
            Err(SelectRefusal::TurnUnread {
                name,
                others,
                error: TurnUnread::Unclassed,
            }) => {
                assert!(unclassed.contains(&name), "{name:?}");
                assert_eq!(others, unclassed.len() - 1);
            }
            other => panic!("expected TurnUnread, got {other:?}"),
        }
    }
    let [cap, wall] = [SurfaceKind::Plane, SurfaceKind::Nurbs].map(SurfaceKindSet::just);
    let seams = [GeomPred::AdjacentKinds(wall, wall), turning(SHARP)];
    assert!(matches!(
        filtered(&ev, loft, EntityKind::Edge, &seams),
        Err(SelectRefusal::TurnUnread { others: 0, .. })
    ));
    let rims = [GeomPred::AdjacentKinds(cap, wall), turning(SHARP)];
    let rims = filtered(&ev, loft, EntityKind::Edge, &rims).unwrap();
    assert_eq!(rims.len(), 7, "each cap's rims");
}
