//! **A live profile's program is replaced whole, and a profile piece's
//! name spells the step that drew it** (`DocEdit::SetProgram`; V2 and V3
//! of `crates/profile/README.md`; `names/README.md`, "N1, the profile
//! pieces"; DM7).
//!
//! Every holder of a profile name — a fillet's selection, a derived
//! shell's face, a paint in the appearance store — holds a
//! `ProfileEdgeRef`/`ProfileVertexRef` spelled by the id its step was
//! minted with and the role the piece plays in that step. A reshaping
//! states which old step each new step keeps, by id; a kept step's
//! names keep denoting its pieces wherever the new program draws them,
//! and nothing is rewritten, while a dropped step's names — and a kept
//! step's whose piece the new program no longer draws — keep their
//! spelling, resolve `Vanished`, and are reported stranded.
//! A value edit moves no piece's locator: which loop is outer, which
//! way a loop runs and how many segments a step draws are decisions
//! about geometry, not about what the author made. (It can change which
//! pieces one swept wall holds — the body's runs follow the values, N1
//! "Swept walls over a run" — and then a run wall's name vanishes with
//! an N3 offer.) A reshaping that joins or breaks a run its structure
//! constructs reports the wall and corner names it took, as it reports
//! an undrawn piece's (DM7, "What a reshaping strands").
//!
//! The fixture most rows share is `edit_ruled_carve`'s sunk rod: a
//! block with a rod's section standing on its top edge, whose two
//! cylinder-meets-plane creases are the one straight edge a fillet
//! carves on a prism with transverse caps — so a fillet on ONE
//! profile vertex evaluates, before and after the reshaping, and the
//! wall it lands on is measured on the solid rather than read off a
//! spelling.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/editor-core/src/edit.rs",
    "crates/editor-core/src/node.rs",
    "crates/editor-core/src/program.rs",
    "crates/editor-core/src/eval/anchor.rs",
    "crates/editor-core/src/persist/",
    "crates/editor-core/tests/corpus/",
    "crates/editor-core/tests/fixture/",
    "crates/editor-core/src/test_support.rs",
];

use crate::corpus;
use crate::fixture;

use editor_core::{
    CapEnd, Dimension, DocEdit, EditError, EntityKind, EvalOptions, Formula, FreeVar, LoftRim,
    LoopEntry, LoopProgram, Maintenance, NameRef, Node, NodeErrorKind, PersistError, PieceRole,
    PieceRun, PointArg, ProfileDoc, ProfileEdgeRef, ProfileProgram, ProgramStep, ProgramTarget,
    RecipeNodeId, ResolveError, RoleSeg, SlotId, StableName, StepArg, StepId, StepIdFault, VarName,
    appearance::Attr, appearance::Rgba8, apply, load, save,
};
use fixture::{ang, edge_of, ends, fname, insert, len, len2, minted, point, scl, table, tol};
use sweep::test_support::{ROD_FILLET, ROD_FLAT, ROD_L, rod_chord_at};

// ---------------------------------------------------------------- //
// The fixture: the sunk rod, and the leg the reshaping inserts
// ---------------------------------------------------------------- //

// The rod's loop, its bump and its ids are the corpus document's
// (`reshaped_rod`, the first persisted `SetProgram`): one spelling, so
// the rows here measure the program the corpus replays.
use crate::corpus::reshaped_rod::{
    BUMP, CREASE, CREASE_RESHAPED, bump_ids, lateral_edge, rod_ids, rod_loop,
};

/// The area the bump adds to the section — the triangle
/// `(1, −1), (1.25, −0.5), (1, 0)` — so the reshaped rod's volume is
/// the old one's plus this times the length.
const BUMP_AREA: f64 = 0.125;

/// A document holding the sunk rod, with `creases` (canonical profile
/// vertices) filleted when any are named.
struct Rod {
    doc: ProfileDoc,
    profile: RecipeNodeId,
    rod: RecipeNodeId,
    fillet: Option<RecipeNodeId>,
}

fn rod(label: &str, creases: &[usize]) -> Rod {
    let doc = ProfileDoc::empty_derived(label, tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![rod_loop(false).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, rod) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(ROD_L),
            slide: editor_core::straight(),
        },
    );
    let (doc, fillet) = if creases.is_empty() {
        (doc, None)
    } else {
        let selection = creases
            .iter()
            .map(|&v| lateral_edge(&doc, rod, v))
            .collect();
        let (doc, f) = insert(doc, Node::fillet(rod, len(ROD_FILLET), selection));
        (doc, Some(f))
    };
    Rod {
        doc,
        profile,
        rod,
        fillet,
    }
}

/// The wall at canonical segment `k` of loop `l` of the profile `ext`
/// sweeps, spelled by the piece it is under `doc`'s current values.
fn wall_of(doc: &editor_core::ProfileDoc, ext: RecipeNodeId, l: usize, k: usize) -> StableName {
    fname(ext, RoleSeg::Lateral(fixture::piece(doc, ext, l, k).into()))
}

/// A wall spelled by a step id and a role directly.
fn wall_by(ext: RecipeNodeId, step: StepId, role: PieceRole) -> StableName {
    fname(
        ext,
        RoleSeg::Lateral(
            ProfileEdgeRef::Piece {
                step,
                role,
                member: Vec::new(),
            }
            .into(),
        ),
    )
}

/// The ids a profile node holds, per loop.
fn ids_of(doc: &editor_core::ProfileDoc, profile: RecipeNodeId) -> Vec<Vec<StepId>> {
    match doc.node(profile) {
        Some(Node::Profile(p)) => p.ids.clone(),
        other => panic!("node {} is a profile: {other:?}", profile.0),
    }
}

/// Every id of `doc`'s profile kept, as `SetProgram` spells it.
fn keep_all(doc: &editor_core::ProfileDoc, profile: RecipeNodeId) -> Vec<Vec<Option<StepId>>> {
    match doc.node(profile) {
        Some(Node::Profile(p)) => p.kept_in_place(),
        other => panic!("node {} is a profile: {other:?}", profile.0),
    }
}

fn set_program(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    loops: Vec<LoopEntry<Formula>>,
    ids: Vec<Vec<Option<StepId>>>,
) -> Result<editor_core::Applied<ProfileProgram>, EditError> {
    apply(
        doc,
        &DocEdit::SetProgram {
            node,
            loops,
            ids,
            fresh: Vec::new(),
        },
        tol(),
    )
}

fn accepted(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    loops: Vec<LoopEntry<Formula>>,
    ids: Vec<Vec<Option<StepId>>>,
) -> editor_core::Applied<ProfileProgram> {
    set_program(doc, node, loops, ids).expect("the reshaping is accepted")
}

/// A blend node's selection as the document holds it.
fn selection_of(doc: &editor_core::ProfileDoc, node: RecipeNodeId) -> Vec<StableName> {
    match doc.node(node) {
        Some(Node::Fillet { selection, .. }) => fixture::selected(doc, *selection),
        other => panic!("node {node:?} is a fillet, got {other:?}"),
    }
}

/// A shell opening `face` — the payload carrier the rows that need a
/// face name on a node use.
fn shell_on(doc: ProfileDoc, at: RecipeNodeId, face: StableName) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::shell(at, fixture::len(0.01), crate::fixture::flat(vec![face])),
    )
}

/// An angle measured from `face` of `at` to `at`'s start cap — a
/// carrier of `face`'s name whose value reads only that face's plane and
/// the cap's.
fn measured_on(doc: ProfileDoc, at: RecipeNodeId, face: StableName) -> (ProfileDoc, RecipeNodeId) {
    fixture::measure_node(
        &doc,
        editor_core::MeasurePrimitive::Angle { a: 0, b: 1 },
        vec![
            editor_core::SitedRef::new(at, face),
            editor_core::SitedRef::new(
                at,
                fname(
                    at,
                    editor_core::test_support::cap_role(
                        &doc,
                        at,
                        CapEnd::Start,
                        geom_core::Tol::witness(),
                    ),
                ),
            ),
        ],
    )
}

/// The face a shell opens, as the document holds it.
fn opened_face(doc: &editor_core::ProfileDoc, shell: RecipeNodeId) -> StableName {
    match doc.node(shell) {
        Some(Node::Shell { open, .. }) => {
            let opening = open.opening().expect("the shell is opened");
            fixture::selected(doc, opening.faces)[0].clone()
        }
        other => panic!("a shell, got {other:?}"),
    }
}

fn paint(doc: &editor_core::ProfileDoc, name: &StableName) -> ProfileDoc {
    paint_in(doc, crate::fixture::painted_in(doc, name), name)
}

/// `name` painted in the read `body`.
fn paint_in(
    doc: &editor_core::ProfileDoc,
    body: editor_core::VarId,
    name: &StableName,
) -> ProfileDoc {
    apply(
        doc,
        &DocEdit::SetAppearance {
            body,
            name: name.clone(),
            attr: Attr::Color(Rgba8::opaque(200, 30, 30)),
        },
        tol(),
    )
    .expect("the painted name's node is live")
    .doc
}

fn volume(doc: &editor_core::ProfileDoc, node: RecipeNodeId) -> f64 {
    let ev = fixture::run(doc, &EvalOptions::default());
    let bad = corpus::failures(&ev);
    assert!(
        bad.is_empty(),
        "the document evaluates:\n{}",
        bad.join("\n")
    );
    topo::test_support::pinned_volume(
        "closed-form mass properties",
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&(corpus::body_of(&ev, node))),
            tol(),
        ),
        tol(),
    )
    .volume
}

/// The `(x, y)` both ends of the strut edge `name` stand at, on the
/// evaluated extrude `rod` — a strut runs along `z`, so the two ends
/// share them, and they are the profile vertex the name denotes.
fn strut_at(doc: &editor_core::ProfileDoc, rod: RecipeNodeId, name: &StableName) -> (f64, f64) {
    let ev = fixture::run(doc, &EvalOptions::default());
    let body = corpus::body_of(&ev, rod);
    let [a, b] = ends(&body, edge_of(table(&ev, rod), "strut", name));
    let (pa, pb) = (point(&body, a), point(&body, b));
    assert!(
        (pa.x - pb.x).abs() < 1e-12 && (pa.y - pb.y).abs() < 1e-12,
        "a strut edge runs along z: {pa:?} and {pb:?}"
    );
    (pa.x, pa.y)
}

fn near(got: (f64, f64), want: (f64, f64)) -> bool {
    (got.0 - want.0).abs() < 1e-12 && (got.1 - want.1).abs() < 1e-12
}

/// The sorted `(x, y, z)` corners of the face `name` denotes on the
/// evaluated `node` — what a name DENOTES, read off the solid rather
/// than off a spelling.
fn corners_of(
    doc: &editor_core::ProfileDoc,
    node: RecipeNodeId,
    name: &StableName,
) -> Vec<(f64, f64, f64)> {
    let ev = fixture::run(doc, &EvalOptions::default());
    let body = corpus::body_of(&ev, node);
    let mut out: Vec<(f64, f64, f64)> =
        fixture::face_vertices(&body, fixture::face_of(table(&ev, node), "wall", name))
            .into_iter()
            .map(|v| {
                let p = point(&body, v);
                (p.x, p.y, p.z)
            })
            .collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

fn has_corner3(corners: &[(f64, f64, f64)], want: (f64, f64, f64)) -> bool {
    corners.iter().any(|c| {
        (c.0 - want.0).abs() < 1e-9 && (c.1 - want.1).abs() < 1e-9 && (c.2 - want.2).abs() < 1e-9
    })
}

/// The carrier at `shell` refuses `Vanished` on exactly `name` at the
/// next evaluation — the node is live and its table has no such entry.
fn shell_refuses_vanished(doc: &editor_core::ProfileDoc, shell: RecipeNodeId, name: &StableName) {
    let ev = fixture::run(doc, &EvalOptions::default());
    match crate::fixture::own_failure(&ev, shell) {
        Some(e) => match &e.kind {
            NodeErrorKind::SelectResolve { error, .. } => match error.as_ref() {
                ResolveError::Vanished { name: gone, .. } => assert_eq!(gone, name),
                other => panic!("the name resolves to nothing: got {other:?}"),
            },
            other => panic!("the carrier refuses on its face, got {other:?}"),
        },
        None => panic!(
            "the carrier refuses rather than re-anchoring, got {:?}",
            ev.stand(shell)
        ),
    }
}

// ---------------------------------------------------------------- //
// A reshaping that keeps the step
// ---------------------------------------------------------------- //

/// **A fillet on a crease survives a leg inserted before it, untouched
/// and unreported.** The crease at canonical vertex 4 (the arc's end,
/// the rod's left crease — where the leg to `(−1, 0)` starts) is
/// filleted; a bump is inserted between the corners at `(1, −1)` and
/// `(1, 0)`, two new steps drawing one segment, and every old step is
/// kept. The crease's name spells the leg's step, so the accepted
/// edit reports nothing, the fillet's selection is the one it was
/// authored with, and the evaluated fillet is on the SAME crease: the
/// strut stands at the arc's end `(−xv, 0)`, the fillet's own end arcs
/// compose on the name, and the solid's volume is the old one's plus
/// exactly the bump's prism — the crease now being canonical vertex 5,
/// a position no name spells.
#[test]
fn a_fillet_on_a_crease_survives_a_leg_inserted_before_it() {
    let r = rod("set-program-finding", &[CREASE]);
    let fillet = r.fillet.unwrap();
    let crease = lateral_edge(&r.doc, r.rod, CREASE);
    let before = volume(&r.doc, fillet);
    let xv = rod_chord_at(ROD_FLAT).half;
    assert!(
        near(strut_at(&r.doc, r.rod, &crease), (-xv, 0.0)),
        "the fixture's crease is the arc's end"
    );

    let ids = bump_ids(&r.doc, r.profile);
    let applied = accepted(&r.doc, r.profile, vec![rod_loop(true).into()], ids);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new(),
        "a reshaping that keeps the step has nothing to report"
    );
    assert!(
        applied.record.structural,
        "a reshaped program is structural"
    );
    assert_eq!(
        selection_of(&applied.doc, fillet),
        vec![crease.clone()],
        "the fillet's selection is untouched"
    );
    assert_eq!(
        crease,
        lateral_edge(&applied.doc, r.rod, CREASE_RESHAPED),
        "the crease's canonical vertex moved one along; its name did not"
    );

    // Measured on the solid: the strut stands where it did, the
    // fillet composes on it, and the volume moved by the bump alone.
    assert!(
        near(strut_at(&applied.doc, r.rod, &crease), (-xv, 0.0)),
        "the name denotes the same crease"
    );
    let ev = fixture::run(&applied.doc, &EvalOptions::default());
    let t = table(&ev, fillet);
    let vertex = fixture::vpiece(&applied.doc, r.rod, 0, CREASE_RESHAPED);
    for end in [CapEnd::Start, CapEnd::End] {
        let arc = minted(
            EntityKind::Edge,
            fillet,
            RoleSeg::EndArc {
                vertex: NameRef::new(fixture::cap_vertex(r.rod, end, vertex.clone())),
                edge: NameRef::new(crease.clone()),
            },
        );
        let _ = edge_of(t, "the cut-off arc at the crease", &arc);
    }
    let after = volume(&applied.doc, fillet);
    let want = before + BUMP_AREA * ROD_L;
    assert!(
        (after - want).abs() <= 1e-9 * want,
        "the volume moved by the bump's prism alone: {after} vs {want}"
    );
}

/// **A vertex is named by the piece that STARTS at it.** Two struts on
/// the block's right wall: canonical vertex 1, `(1, −1)`, where the leg
/// to `(1, 0)` starts, and canonical vertex 2, `(1, 0)`, where the leg
/// to `(xv, 0)` starts. The bump is inserted between them and every
/// old step kept: the leg to `(1, 0)` now starts at the bump's point,
/// so its vertex name stands there — the piece moved, and its start
/// with it — while the leg to `(xv, 0)` still starts at `(1, 0)`.
/// Measured on the solid, both before and after, and nothing is
/// reported: no piece was removed.
#[test]
fn a_vertex_is_named_by_the_piece_starting_at_it() {
    let r = rod("set-program-vertex", &[]);
    let one = lateral_edge(&r.doc, r.rod, 1);
    let two = lateral_edge(&r.doc, r.rod, 2);
    assert!(near(strut_at(&r.doc, r.rod, &one), (1.0, -1.0)));
    assert!(near(strut_at(&r.doc, r.rod, &two), (1.0, 0.0)));

    let ids = bump_ids(&r.doc, r.profile);
    let applied = accepted(&r.doc, r.profile, vec![rod_loop(true).into()], ids);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new()
    );
    assert!(near(strut_at(&applied.doc, r.rod, &one), BUMP));
    assert!(near(strut_at(&applied.doc, r.rod, &two), (1.0, 0.0)));
    assert!(
        near(
            strut_at(&applied.doc, r.rod, &lateral_edge(&applied.doc, r.rod, 1)),
            (1.0, -1.0)
        ),
        "the corner `(1, −1)` is where the new leg starts, and is its piece's now"
    );
}

/// **A leg inserted into a square keeps every other wall's name.** The
/// square `(0,0)–(2,2)` gets a leg to `(3, 1)` between `(2, 0)` and
/// `(2, 2)`; a paint on each of the four walls is held across the edit.
/// Nothing is reported, and every paint's name denotes the wall its
/// step draws now: the leg to `(2, 2)` — shortened to start at
/// `(3, 1)` — keeps its name, and the new leg `(2, 0) → (3, 1)` answers
/// to none of them.
#[test]
fn a_leg_inserted_into_a_square_keeps_every_walls_name() {
    let square = LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    let (doc, profile, ext) = extruded("set-program-square-leg", vec![square.into()]);
    let walls: Vec<StableName> = (0..4).map(|k| wall_of(&doc, ext, 0, k)).collect();
    let mut painted = doc.clone();
    for w in &walls {
        painted = paint(&painted, w);
    }
    let mut ids = keep_all(&painted, profile);
    ids[0].insert(2, None);
    let leg =
        LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (3.0, 1.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    let applied = accepted(&painted, profile, vec![leg.into()], ids);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new()
    );
    let right = corners_of(&applied.doc, ext, &walls[1]);
    assert!(
        has_corner3(&right, (3.0, 1.0, 0.0)) && has_corner3(&right, (2.0, 2.0, 0.0)),
        "the leg to (2, 2) keeps its name and starts at (3, 1) now: {right:?}"
    );
    for (k, w) in walls.iter().enumerate() {
        assert!(
            !has_corner3(&corners_of(&applied.doc, ext, w), (2.0, 0.0, 0.0))
                || !has_corner3(&corners_of(&applied.doc, ext, w), (3.0, 1.0, 0.0)),
            "wall {k}'s name does not answer to the new leg"
        );
    }
    let top = corners_of(&applied.doc, ext, &walls[2]);
    assert!(
        has_corner3(&top, (2.0, 2.0, 0.0)) && has_corner3(&top, (0.0, 2.0, 0.0)),
        "the top keeps its name: {top:?}"
    );
}

/// **The identity edit is accepted, reports nothing, and is
/// structural.** The program the node holds, re-authored from the node
/// ([`Node::authored`]: every argument a reader of the variable it
/// holds), every step kept.
#[test]
fn the_identity_edit_is_accepted_and_reports_nothing() {
    let r = rod("set-program-identity", &[CREASE]);
    let ids = keep_all(&r.doc, r.profile);
    let Some(Node::Profile(held)) = r.doc.node(r.profile).map(|n| n.authored(&r.doc)) else {
        panic!("the rod's profile is a profile")
    };
    let applied = accepted(&r.doc, r.profile, held.loops, ids);
    assert!(applied.maintenance.is_empty(), "{:?}", applied.maintenance);
    assert!(applied.record.structural);
    assert!(applied.doc.bit_eq(&r.doc), "nothing moved");
}

// ---------------------------------------------------------------- //
// A reshaping that drops the step
// ---------------------------------------------------------------- //

/// **A step the reshaping drops strands every name on its pieces, and
/// the name never aliases.** The crease's step — the leg to `(−1, 0)`
/// — is stated as new: the new program still draws that leg, with a
/// freshly minted id, so the old id is gone for good. The fillet's name
/// keeps its spelling, is reported `Strand`, and at the next
/// evaluation the fillet refuses `Vanished` on exactly that name (rung
/// 3 of the N5 ladder), rather than carving whatever the new id's leg
/// is.
#[test]
fn a_dropped_step_strands_the_names_on_its_pieces_and_they_never_alias() {
    let r = rod("set-program-dropped", &[CREASE]);
    let fillet = r.fillet.unwrap();
    let crease = lateral_edge(&r.doc, r.rod, CREASE);
    let old = rod_ids(&r.doc, r.profile);
    let mut ids = bump_ids(&r.doc, r.profile);
    // The leg to (−1, 0) is step 5 of the plain program, 7 of the bumped.
    assert_eq!(ids[0][7], Some(old[5]));
    ids[0][7] = None;
    let applied = accepted(&r.doc, r.profile, vec![rod_loop(true).into()], ids);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        vec![fixture::selection_strand(
            &r.doc,
            fillet,
            r.doc.spoken_name(&crease).steps_respoken(&applied.doc),
            editor_core::Took::Step,
        )],
        "the crease's name strands, its dropped step said by its tag"
    );
    assert_eq!(selection_of(&applied.doc, fillet), vec![crease.clone()]);
    assert_ne!(
        lateral_edge(&applied.doc, r.rod, CREASE_RESHAPED),
        crease,
        "the leg is drawn again, under an id never minted before"
    );

    let ev = fixture::run(&applied.doc, &EvalOptions::default());
    match crate::fixture::own_failure(&ev, fillet) {
        Some(e) => match &e.kind {
            NodeErrorKind::SelectResolve { error, .. } => match error.as_ref() {
                ResolveError::Vanished { name, .. } => assert_eq!(name, &crease),
                other => panic!("the stranded name resolves to nothing: got {other:?}"),
            },
            other => panic!("the fillet refuses on its selection, got {other:?}"),
        },
        None => panic!("the fillet refuses, got {:?}", ev.stand(fillet)),
    }
}

/// `At(0,0), Toward(+x), Fillet(1), Toward(+y), At(2,1)`, then `tail`:
/// a corner fillet whose arrival `at` ends exactly at its tangent point
/// `(2,1)`, so whatever the tail draws first is the first segment after
/// the arc.
fn fillet_then(tail: Vec<ProgramStep<Formula>>) -> LoopProgram<Formula> {
    let head = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::Fillet(len(1.0)),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        },
        ProgramStep::At(len2([2.0, 1.0]).into()),
    ];
    LoopProgram::Chain(head.into_iter().chain(tail).collect())
}

/// **A segment after a fillet is its own step's piece, so dropping that
/// step strands its names.** The `line` up the arrival ray from the
/// fillet's tangent point `(2,1)` to `(2,2)` is the `line`'s leg (N1,
/// "a segment is named by the step that draws it"); the fillet names
/// no run out. The wall is painted, and the `line` is replaced by a
/// fresh one: the paint spelled the dropped step, so it strands (DM7)
/// and resolves to nothing, and the new wall is the new step's.
#[test]
fn a_segment_after_a_fillet_is_its_own_steps_piece() {
    let line_after = || {
        fillet_then(vec![
            ProgramStep::Line(len(1.0)),
            ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 2.0]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])
    };
    let (doc, profile, ext) = extruded("run-out-own-step", vec![line_after().into()]);
    let ids = ids_of(&doc, profile);
    let up = wall_by(ext, ids[0][5], PieceRole::Leg);
    let before = corners_of(&doc, ext, &up);
    assert!(
        has_corner3(&before, (2.0, 1.0, 0.0)) && has_corner3(&before, (2.0, 2.0, 0.0)),
        "the line's leg is the wall (2,1) → (2,2): {before:?}"
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(
        table(&ev, ext)
            .lookup(&wall_by(ext, ids[0][2], PieceRole::RunOut))
            .is_none(),
        "a fillet names no run out"
    );
    let doc = paint(&doc, &up);

    // The line is dropped for a fresh one; the rest is kept.
    let old = ids_of(&doc, profile);
    let keep = vec![
        (0..5)
            .map(|k| Some(old[0][k]))
            .chain([None, Some(old[0][6]), Some(old[0][7])])
            .collect(),
    ];
    let applied = accepted(&doc, profile, vec![line_after().into()], keep);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        vec![Maintenance::StrandedAppearance {
            body: doc.spoken_var(crate::fixture::painted_in(&doc, &up)),
            name: doc.spoken_name(&up).steps_respoken(&applied.doc),
            took: editor_core::Took::Step
        }],
        "the paint on the dropped step's wall strands"
    );
    let ev = fixture::run(&applied.doc, &EvalOptions::default());
    assert!(
        table(&ev, ext).lookup(&up).is_none(),
        "the stranded paint resolves to nothing"
    );
    let new = ids_of(&applied.doc, profile);
    let wall = corners_of(&applied.doc, ext, &wall_by(ext, new[0][5], PieceRole::Leg));
    assert!(
        has_corner3(&wall, (2.0, 1.0, 0.0)) && has_corner3(&wall, (2.0, 2.0, 0.0)),
        "the new line's leg is the wall: {wall:?}"
    );
}

/// A step id `doc`'s mint log does not hold: ordinal 0, which no mint
/// draws.
fn never_minted(doc: &ProfileDoc) -> StepId {
    let step = StepId::new(0, 0);
    assert!(!doc.mint().has_step(step), "no mint draws ordinal 0");
    step
}

/// **A name may spell a step a `SetProgram` dropped, never one the
/// document has not minted.** The dropped id was minted, so a shell on
/// it inserts (and resolves to nothing, as the stranded fillet does
/// above); an id the mint log does not hold is a typo or a name
/// carried from another branch of the document — the insert, rebind and
/// appearance doors refuse it typed, as the load door does.
#[test]
fn a_name_on_a_dropped_step_inserts_and_one_on_a_never_minted_step_refuses() {
    let r = rod("set-program-never-minted", &[]);
    let old = rod_ids(&r.doc, r.profile);
    let mut ids = bump_ids(&r.doc, r.profile);
    ids[0][7] = None;
    let reshaped = accepted(&r.doc, r.profile, vec![rod_loop(true).into()], ids).doc;
    let dropped = wall_by(r.rod, old[5], PieceRole::Leg);
    let (_, shell) = shell_on(reshaped.clone(), r.rod, dropped.clone());
    assert!(shell.0.ordinal() > 0, "a name on a dropped step inserts");

    let next = never_minted(&reshaped);
    let unminted = wall_by(r.rod, next, PieceRole::Leg);
    let never = |edit: DocEdit<ProfileProgram>| match apply(&reshaped, &edit, tol()) {
        Err(EditError::NameStepNeverMinted { name, step }) => {
            assert_eq!((name, step), (reshaped.spoken_name(&unminted), next));
        }
        other => panic!("a never-minted step refuses typed, got {other:?}"),
    };
    never(DocEdit::InsertNode {
        node: Box::new(Node::shell(
            r.rod,
            fixture::len(0.01),
            crate::fixture::flat(vec![unminted.clone()]),
        )),
        fresh: Vec::new(),
    });
    let painted = paint(&reshaped, &dropped);
    never(DocEdit::SetAppearance {
        body: crate::fixture::painted_in(&reshaped, &unminted),
        name: unminted.clone(),
        attr: editor_core::appearance::Attr::Color(editor_core::appearance::Rgba8::opaque(1, 2, 3)),
    });
    assert!(
        apply(
            &painted,
            &DocEdit::Rebind {
                body: None,
                from: dropped.clone(),
                to: unminted.clone(),
            },
            tol(),
        )
        .is_err_and(|e| matches!(e, EditError::NameStepNeverMinted { .. })),
        "a rebind onto a never-minted step refuses typed"
    );
}

/// **A dropped step's names strand in every carrier, in the contract's
/// order**: the payload strands first, in document order, then the
/// store's keys. A shell and a paint on one dropped wall.
#[test]
fn a_reshaping_reports_its_strands_then_its_stranded_keys() {
    let square = LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    let (doc, profile, ext) = extruded("set-program-order", vec![square.clone().into()]);
    let right = wall_of(&doc, ext, 0, 1);
    let (doc, shell) = shell_on(doc, ext, right.clone());
    let doc = paint(&doc, &right);
    let mut ids = keep_all(&doc, profile);
    ids[0][2] = None;
    let applied = accepted(&doc, profile, vec![square.into()], ids);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        vec![
            fixture::selection_strand(
                &doc,
                shell,
                doc.spoken_name(&right).steps_respoken(&applied.doc),
                editor_core::Took::Step,
            ),
            Maintenance::StrandedAppearance {
                body: doc.spoken_var(crate::fixture::painted_in(&doc, &right)),
                name: doc.spoken_name(&right).steps_respoken(&applied.doc),
                took: editor_core::Took::Step
            },
        ]
    );
}

// ---------------------------------------------------------------- //
// The ids' shape, and the doors around them
// ---------------------------------------------------------------- //

/// **Every way a `SetProgram`'s ids can be wrong refuses typed before
/// the program is checked**, and leaves the document as it was: one
/// list too few, a list one id short, an id of another profile, and
/// one id kept twice.
#[test]
fn every_step_id_fault_refuses_typed_before_the_program_is_checked() {
    let square = LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    let (doc, profile, _) = extruded("set-program-faults", vec![square.clone().into()]);
    let (doc, other) = insert(
        doc,
        Node::Profile(fixture::desc(vec![fixture::square(5.0, 5.0, 1.0)])),
    );
    let ids = keep_all(&doc, profile);
    let foreign = ids_of(&doc, other)[0][0];
    let refused = |ids: Vec<Vec<Option<StepId>>>| {
        let err = set_program(&doc, profile, vec![square.clone().into()], ids)
            .expect_err("the ids refuse");
        match err {
            EditError::StepIdsRefused { node, fault } => {
                assert_eq!(node.id(), profile);
                fault
            }
            other => panic!("a step-id refusal, got {other:?}"),
        }
    };
    assert_eq!(
        refused(Vec::new()),
        StepIdFault::LoopCount { loops: 1, given: 0 }
    );
    let mut short = ids.clone();
    short[0].pop();
    assert_eq!(
        refused(short),
        StepIdFault::Shape {
            loop_: 0,
            authored: 5,
            given: 4
        }
    );
    let mut stolen = ids.clone();
    stolen[0][1] = Some(foreign);
    assert_eq!(
        refused(stolen),
        StepIdFault::NotThisProfiles { step: foreign }
    );
    let mut twice = ids.clone();
    twice[0][2] = twice[0][1];
    assert_eq!(
        refused(twice),
        StepIdFault::Repeated {
            step: ids[0][1].unwrap()
        }
    );
}

/// **A program entering the document carries no ids: the insert door
/// mints them, and refuses a program that brings its own.** The minted
/// ids run one per authored step, from the document's mint chain, which
/// each insert extends — so a second, identical profile mints ids of its
/// own — and the mint log holds every one. The same inserts into a fresh
/// document mint the same ids (D9).
#[test]
fn the_insert_door_mints_every_step_and_refuses_ids_of_the_callers() {
    let build = || {
        let doc = ProfileDoc::empty_derived("set-program-mint", tol());
        let square = fixture::desc(vec![fixture::square(0.0, 0.0, 1.0)]);
        let (doc, first) = insert(doc, Node::Profile(square.clone()));
        let (doc, second) = insert(doc, Node::Profile(square.clone()));
        (doc, square, first, second)
    };
    let (doc, square, first, second) = build();
    let (mine, theirs) = (ids_of(&doc, first), ids_of(&doc, second));
    assert_eq!(
        (mine.len(), mine[0].len(), theirs.len(), theirs[0].len()),
        (1, 5, 1, 5),
        "one id per authored step"
    );
    let every: std::collections::BTreeSet<StepId> =
        mine[0].iter().chain(&theirs[0]).copied().collect();
    assert_eq!(
        every.len(),
        10,
        "no id stands for two steps: {mine:?} {theirs:?}"
    );
    assert_eq!(
        doc.mint().steps().collect::<Vec<_>>(),
        every.iter().copied().collect::<Vec<_>>(),
        "the mint log holds exactly the minted ids, ascending"
    );
    let (again, _, first_again, second_again) = build();
    assert_eq!(
        (ids_of(&again, first_again), ids_of(&again, second_again)),
        (mine, theirs),
        "one edit sequence mints one set of ids"
    );
    let mut preminted = square;
    preminted.ids = ids_of(&doc, first);
    let err = apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(preminted)),
            fresh: Vec::new(),
        },
        tol(),
    )
    .expect_err("ids are the door's to mint");
    assert!(
        matches!(
            err,
            EditError::StepIdsRefused {
                fault: StepIdFault::Preminted,
                ..
            }
        ),
        "{err:?}"
    );
}

/// **`SetProgram` aimed at what holds no program refuses typed.**
#[test]
fn a_node_that_holds_no_program_refuses() {
    let r = rod("set-program-non-profile", &[]);
    let ids = keep_all(&r.doc, r.profile);
    assert_eq!(
        set_program(&r.doc, r.rod, vec![rod_loop(false).into()], ids.clone()).err(),
        Some(EditError::SetProgramOnNonProfile {
            node: r.doc.spoken(r.rod)
        })
    );
    assert_eq!(
        set_program(
            &r.doc,
            RecipeNodeId::new(0, 99),
            vec![rod_loop(false).into()],
            ids
        )
        .err(),
        Some(EditError::UnknownNode {
            id: editor_core::SpokenNode::absent(RecipeNodeId::new(0, 99))
        })
    );
}

/// **A new program naming an undeclared parameter refuses the slot
/// door's own arm** — the same `SlotUnknownVarName`, at the same
/// address, that `SetParam` refuses for the same expression written
/// into the same slot. One function, not a mirror.
#[test]
fn a_program_naming_an_undeclared_parameter_refuses_the_slot_doors_own_arm() {
    let (doc, profile, _) = extruded(
        "set-program-param-refs",
        vec![LoopProgram::Chain(square_steps()).into()],
    );
    let nope = Formula::named(VarName::from_static("nope"), Dimension::Length);
    let mut steps = square_steps();
    steps[1] = ProgramStep::LineTo(ProgramTarget::Point([nope.clone(), len(0.0)].into()));
    let slot = SlotId::Profile {
        loop_: 0,
        step: 1,
        arg: PointArg::Target.x(),
    };
    let through_the_slot = apply(
        &doc,
        &DocEdit::SetParam {
            node: profile,
            slot,
            value: nope.into(),
            fresh: Vec::new(),
        },
        tol(),
    )
    .expect_err("an undeclared parameter refuses at the slot door");
    let ids = keep_all(&doc, profile);
    let through_the_program =
        set_program(&doc, profile, vec![LoopProgram::Chain(steps).into()], ids)
            .expect_err("an undeclared parameter refuses at the program door");
    assert!(
        matches!(&through_the_slot, EditError::SlotUnknownVarName { .. }),
        "{through_the_slot:?}"
    );
    assert_eq!(through_the_program, through_the_slot);
}

/// A unit square, as a chain the rows below reshape.
fn square_steps() -> Vec<ProgramStep<Formula>> {
    vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([2.0, 0.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([2.0, 2.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 2.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// A document holding `loops` extruded; `(doc, profile, extrude)`.
fn extruded(
    label: &str,
    loops: Vec<LoopEntry<Formula>>,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(label, tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, ext)
}

// ---------------------------------------------------------------- //
// Persistence and replay identity
// ---------------------------------------------------------------- //

/// The rod document as a LOG: the empty document plus every edit that
/// built it, the reshaping last.
fn rod_log() -> (ProfileDoc, Vec<editor_core::DocEdit<ProfileProgram>>) {
    let empty = ProfileDoc::empty_derived("set-program-log", tol());
    let r = rod("set-program-log", &[CREASE]);
    // The log is the edits `rod` applied, so it mints the same ids.
    let (profile_node, rod_node) = (r.profile, r.rod);
    let edits = [
        DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![rod_loop(false).into()],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: profile_node.into(),
                distance: len(ROD_L),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
        DocEdit::InsertNode {
            node: Box::new(Node::fillet(
                rod_node,
                len(ROD_FILLET),
                vec![lateral_edge(&r.doc, rod_node, CREASE)],
            )),
            fresh: Vec::new(),
        },
        DocEdit::SetProgram {
            node: profile_node,
            loops: vec![rod_loop(true).into()],
            ids: bump_ids(&r.doc, profile_node),
            fresh: Vec::new(),
        },
    ];
    (empty, edits.to_vec())
}

/// **A document a `SetProgram` authored saves, loads and replays
/// identically** — its minting is a function of the log, and the
/// loaded document is bit for bit the applied one.
#[test]
fn a_document_a_set_program_authored_saves_loads_and_replays_identically() {
    let (empty, log) = rod_log();
    let mut applied = empty.clone();
    for entry in &log {
        applied = editor_core::apply_replayed(&applied, entry, tol())
            .expect("the log applies")
            .doc;
    }
    let text = save(&applied, tol()).expect("saves");
    let loaded = load(&text, tol()).expect("loads");
    assert!(
        loaded.bit_eq(&applied),
        "the loaded document is the applied one"
    );
    let replayed = ProfileDoc::replay(empty.id(), &log, tol()).expect("replays");
    assert!(
        replayed.bit_eq(&applied),
        "replay is a function of the log alone"
    );
    assert_eq!(
        save(&loaded, tol()).expect("re-saves"),
        text,
        "the bytes are canonical"
    );
}

/// **The persisted spelling of the edit** — externally tagged, the
/// loops in their own wire form, the ids as plain integers with `null`
/// for a step the door mints — pinned as bytes, since this is the
/// format's compatibility contract. And a file written before profile
/// pieces were named by step ids — a program with no `ids`, or a name
/// spelled `{"loop_index", "segment"}` — refuses `Unreadable` with the
/// regenerate recourse rather than loading into a numbering nothing
/// reads any more.
#[test]
fn the_persisted_spelling_is_pinned_and_an_old_file_refuses_typed() {
    let edit: DocEdit<ProfileProgram> = DocEdit::SetProgram {
        node: RecipeNodeId::new(0, 1),
        loops: vec![LoopProgram::circle(0.0, 0.0, 1.0).unwrap().into()],
        ids: vec![vec![None]],
        fresh: Vec::new(),
    };
    let wire = serde_json::to_string(&edit).expect("serializes");
    assert_eq!(
        wire,
        r#"{"SetProgram":{"node":"0:0000000000000001","loops":[{"Drawn":{"Circle":{"centre":{"Pose2":{"Written":{"at":[{"Quantity":{"value":0.0,"dim":"Length","unit":"m"}},{"Quantity":{"value":0.0,"dim":"Length","unit":"m"}}]}}},"radius":{"Quantity":{"value":1.0,"dim":"Length","unit":"m"}}}}}],"ids":[[null]]}}"#
    );

    let r = rod("set-program-old-file", &[CREASE]);
    let text = save(&r.doc, tol()).expect("saves");
    let unreadable = |text: &str, what: &str| match load(text, tol()) {
        Err(e @ PersistError::Unreadable { .. }) => {
            let PersistError::Unreadable { detail, .. } = &e else {
                unreachable!()
            };
            assert!(detail.contains(what), "{detail}");
            assert!(
                e.to_string().contains(editor_core::REGENERATE_RECOURSE),
                "{e}"
            );
        }
        other => panic!("an old file refuses Unreadable, got {other:?}"),
    };
    // No ids on the program.
    let (header, body) = crate::wire::header_and_body(&text);
    let mut v: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    let program = v["snapshot"]["nodes"][r.profile.0.to_string()]["Profile"]
        .as_object_mut()
        .expect("the profile node");
    assert!(
        program.remove("ids").is_some(),
        "the program carries its ids"
    );
    let no_ids = format!("{header}\n{v}\n");
    unreadable(&no_ids, "ids");
    // A step id spelled as one integer, as a file from before ids were
    // a pair spells it.
    let mut v: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    let step = &mut v["snapshot"]["nodes"][r.profile.0.to_string()]["Profile"]["ids"][0][0];
    assert!(step.is_string(), "a step id is spelled as a string: {step}");
    *step = serde_json::json!(5);
    unreadable(&format!("{header}\n{v}\n"), "an id: its mint ordinal");
    // A positional locator in a name, written compact so the piece is
    // one run of bytes.
    let compact: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    let compact = compact.to_string();
    let piece = serde_json::to_value(fixture::vpiece(&r.doc, r.rod, 0, CREASE))
        .unwrap()
        .to_string();
    assert!(
        compact.contains(&piece),
        "the fillet's selection spells the piece"
    );
    let positional = format!(
        "{header}\n{}\n",
        compact.replace(&piece, r#"{"loop_index":0,"vertex":4}"#)
    );
    unreadable(&positional, "loop_index");
}

/// **Every step-id fault a file can carry refuses typed at the load
/// door**: an id two profiles share, an id one profile holds twice, an
/// id the document's mint log does not hold, a name spelling such a
/// step, a log entry twice, and a file with no mint at all. The document is
/// two squares, one extruded with a shell on a wall; each fault is one
/// field of its saved text changed.
#[test]
fn every_step_id_fault_refuses_typed_at_the_load_door() {
    let square = LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    let (doc, profile, ext) = extruded("load-step-faults", vec![square.into()]);
    let (doc, other) = insert(
        doc,
        Node::Profile(fixture::desc(vec![fixture::square(5.0, 5.0, 1.0)])),
    );
    let wall = wall_of(&doc, ext, 0, 1);
    let (doc, _) = shell_on(doc, ext, wall);
    let stray = never_minted(&doc);
    let text = save(&doc, tol()).expect("saves");
    assert!(load(&text, tol()).is_ok(), "the untouched file loads");
    let (header, body) = crate::wire::header_and_body(&text);
    let body: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    let edited = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut v = body.clone();
        edit(&mut v);
        format!("{header}\n{v}\n")
    };
    let ids = |v: &mut serde_json::Value, node: RecipeNodeId, k: usize, to: editor_core::MintId| {
        v["snapshot"]["nodes"][node.0.to_string()]["Profile"]["ids"][0][k] = to.to_string().into();
    };
    let refused = |text: String| match load(&text, tol()) {
        Err(PersistError::Snapshot(e)) => e,
        other => panic!("a snapshot refusal, got {other:?}"),
    };
    let step_fault = |text: String, node: RecipeNodeId| match refused(text) {
        editor_core::SnapshotError::StepIds { node: at, fault } => {
            assert_eq!(at.id(), node);
            fault
        }
        other => panic!("a step-id refusal, got {other:?}"),
    };
    let mine = ids_of(&doc, profile)[0].clone();
    let theirs = ids_of(&doc, other)[0].clone();

    // Two profiles share an id: the later profile in id order holds
    // the repeat. That pins the load door's current walk (the node map,
    // in id order), not a contract.
    let shared = edited(&|v| ids(v, other, 0, mine[0].0));
    assert_eq!(
        step_fault(shared, profile.max(other)),
        StepIdFault::Repeated { step: mine[0] }
    );
    // One profile holds an id twice.
    let twice = edited(&|v| ids(v, other, 1, theirs[0].0));
    assert_eq!(
        step_fault(twice, other),
        StepIdFault::Repeated { step: theirs[0] }
    );
    // An id the document never minted.
    let beyond = edited(&|v| ids(v, profile, 0, stray.0));
    assert_eq!(
        step_fault(beyond, profile),
        StepIdFault::NotMinted { step: stray }
    );
    // A name spelling a step the document never minted: the shell's
    // wall, re-spelled on a step the mint log does not hold.
    let piece = serde_json::to_value(fixture::piece(&doc, ext, 0, 1))
        .unwrap()
        .to_string();
    let unminted = ProfileEdgeRef::Piece {
        step: stray,
        role: PieceRole::Leg,
        member: Vec::new(),
    };
    let compact = body.to_string();
    assert!(
        compact.contains(&piece),
        "the shell spells the wall's piece"
    );
    let respelled = format!(
        "{header}
{}
",
        compact.replace(&piece, &serde_json::to_value(unminted).unwrap().to_string())
    );
    match refused(respelled) {
        editor_core::SnapshotError::NameStepNotMinted { step, .. } => {
            assert_eq!(step, stray);
        }
        other => panic!("a name on a never-minted step refuses, got {other:?}"),
    }
    // A program id the log does not hold as a step's: its entry
    // retagged a node's, so the log still counts up from one.
    let unlogged = edited(&|v| {
        let log = v["snapshot"]["mint"]["log"]
            .as_array_mut()
            .expect("the file carries its mint log");
        let spelled = serde_json::Value::from(theirs[1].0.to_string());
        for entry in log.iter_mut() {
            if entry["step"] == spelled {
                *entry = serde_json::json!({ "node": spelled.clone() });
            }
        }
    });
    assert_eq!(
        step_fault(unlogged, other),
        StepIdFault::NotMinted { step: theirs[1] }
    );
    // A log entry twice, out of order or missing: a snapshot fault the
    // load door names, not a vocabulary this build lacks.
    let log_of = |v: &serde_json::Value| -> Vec<serde_json::Value> {
        v["snapshot"]["mint"]["log"]
            .as_array()
            .expect("the file carries its mint log")
            .clone()
    };
    let written = log_of(&body);
    let set_log = |log: Vec<serde_json::Value>| {
        edited(&|v| v["snapshot"]["mint"]["log"] = log.clone().into())
    };
    // Aimed at the first node entry and the entry after it: the
    // variables the slots mint are logged too.
    let nodes: Vec<usize> = (0..written.len())
        .filter(|&i| written[i].get("node").is_some())
        .collect();
    let (i, j) = (nodes[0], nodes[0] + 1);
    let mut twice = written.clone();
    twice.insert(i + 1, written[i].clone());
    let mut swapped = written.clone();
    swapped.swap(i, j);
    let mut gap = written.clone();
    gap.remove(j);
    let entry = |at: usize| -> editor_core::mint::Minted {
        serde_json::from_value(written[at].clone()).expect("a log entry")
    };
    for (label, log, names) in [
        ("an entry twice", twice, entry(i)),
        ("two entries out of order", swapped, entry(j)),
        ("an entry missing", gap, entry(j + 1)),
    ] {
        match refused(set_log(log)) {
            refusal @ editor_core::SnapshotError::MintLogOrder { entry } => {
                assert_eq!(entry, names, "{label}");
                // The sentence says what the door checks: the ordinals
                // count up from one, so a gap refuses as a repeat does.
                let said = refusal.to_string();
                assert!(
                    said.contains(&format!("does not count up from one at {names}"))
                        && said.contains("a repeat, a step down or a gap"),
                    "{label}: {said}"
                );
            }
            other => panic!("{label} refuses as a snapshot fault, got {other:?}"),
        }
    }
    // No mint at all.
    let no_mint = edited(&|v| {
        v["snapshot"]
            .as_object_mut()
            .expect("the snapshot")
            .remove("mint")
            .expect("the file carries its mint");
    });
    match load(&no_mint, tol()) {
        Err(PersistError::Unreadable { detail, .. }) => {
            assert!(detail.contains("missing field `mint`"), "{detail}");
        }
        other => panic!("a file without a mint is unreadable, got {other:?}"),
    }
}

/// **A mis-shaped step-id list refuses typed at the load door.** One
/// list per loop and one id per authored step are the shape
/// `check_id_shape` holds; each fault below breaks one of the two in a
/// saved file.
#[test]
fn a_misshapen_step_id_list_refuses_typed_at_the_load_door() {
    let square = LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap();
    let (doc, profile, _) = extruded("load-step-id-shape", vec![square.into()]);
    let text = save(&doc, tol()).expect("saves");
    assert!(load(&text, tol()).is_ok(), "the untouched file loads");
    let (header, body) = crate::wire::header_and_body(&text);
    let body: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    let authored = ids_of(&doc, profile)[0].len();
    let ids_with = |edit: &dyn Fn(&mut Vec<serde_json::Value>)| {
        let mut v = body.clone();
        let ids = v["snapshot"]["nodes"][profile.0.to_string()]["Profile"]["ids"]
            .as_array_mut()
            .expect("the profile spells its step ids");
        edit(ids);
        format!("{header}\n{v}\n")
    };
    let fault = |text: String| match load(&text, tol()) {
        Err(PersistError::Snapshot(editor_core::SnapshotError::StepIds { node, fault })) => {
            assert_eq!(node.id(), profile, "the refusal names the profile");
            fault
        }
        other => panic!("a step-id refusal, got {other:?}"),
    };
    let short = ids_with(&|ids| {
        ids[0].as_array_mut().expect("loop 0's ids").pop();
    });
    assert_eq!(
        fault(short),
        StepIdFault::Shape {
            loop_: 0,
            authored,
            given: authored - 1,
        },
        "a loop one id short"
    );
    let extra = ids_with(&|ids| ids.push(serde_json::Value::Array(Vec::new())));
    assert_eq!(
        fault(extra),
        StepIdFault::LoopCount { loops: 1, given: 2 },
        "an id list with no loop"
    );
}

// ---------------------------------------------------------------- //
// What cannot move a piece's locator: value edits (N1)
// ---------------------------------------------------------------- //

/// `At, Toward(+x), Fillet(r), Toward(+y), FarEndTo(2,2), LineTo(0,2),
/// LineTo(Start)` — the corner-fillet chain whose segment count is a
/// function of its RADIUS. Measured: at `r = 2` both runs of the
/// fillet have a `Zero` fit and emit nothing, so the loop draws THREE
/// segments; at `r = 0.3` they emit and it draws FIVE.
fn filleted_square(r: f64) -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::Fillet(len(r)),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        },
        ProgramStep::FarEndTo(len2([2.0, 2.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 2.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// The corner fillet's radius written through `SetParam`.
fn set_radius(
    doc: &ProfileDoc,
    profile: RecipeNodeId,
    r: f64,
) -> editor_core::Applied<ProfileProgram> {
    apply(
        doc,
        &DocEdit::SetParam {
            node: profile,
            slot: SlotId::Profile {
                loop_: 0,
                step: 2,
                arg: StepArg::Radius,
            },
            value: len(r).into(),
            fresh: Vec::new(),
        },
        tol(),
    )
    .expect("the radius is a legal slot write")
}

/// **A slot edit through a `Zero` fit keeps a live name, and reports
/// nothing.** At `r = 2` the loop draws three segments and canonical
/// wall 2 is the left edge `(0, 2) → (0, 0)`, the close's leg; the
/// radius goes to `0.3` and the loop draws five. The name held on the
/// left edge spells the close's step, so it is the left edge still —
/// where a positional name would have become the right edge — and the
/// slot edit has nothing to report.
#[test]
fn a_slot_edit_through_a_zero_fit_keeps_a_live_name_and_reports_nothing() {
    let (doc, profile, ext) = extruded("set-param-zero-fit", vec![filleted_square(2.0).into()]);
    assert_eq!(fixture::pieces(&doc, profile).edges[0].len(), 3);
    let left = wall_of(&doc, ext, 0, 2);
    let (doc, shell) = measured_on(doc, ext, left.clone());
    let before = corners_of(&doc, ext, &left);
    assert!(
        has_corner3(&before, (0.0, 2.0, 0.0)) && has_corner3(&before, (0.0, 0.0, 0.0)),
        "the held wall is the left edge at r = 2: {before:?}"
    );
    let grown = set_radius(&doc, profile, 0.3);
    assert_eq!(
        crate::fixture::without_anonymous(&grown.maintenance),
        vec![],
        "the slot edit reports nothing"
    );
    assert_eq!(fixture::pieces(&grown.doc, profile).edges[0].len(), 5);
    let ev = fixture::run(&grown.doc, &EvalOptions::default());
    assert!(
        ev.value(shell).is_some(),
        "the measure still evaluates — {:?}",
        corpus::failures(&ev)
    );
    let after = corners_of(&grown.doc, ext, &left);
    assert!(
        has_corner3(&after, (0.0, 2.0, 0.0)) && has_corner3(&after, (0.0, 0.0, 0.0)),
        "the held name is the left edge still: {after:?}"
    );
}

/// The square `(0,0)–(2,2)` with a hole circle about `(1, 1)` whose
/// radius is the document parameter `hole_r`, the square described
/// first; `(doc, profile, extrude)`.
fn square_and_driven_hole(label: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = declared(label, "hole_r", 0.3);
    extrude_of(
        doc,
        vec![
            LoopProgram::Chain(square_steps()).into(),
            LoopProgram::Circle {
                centre: [len(1.0), len(1.0)].into(),
                radius: param_len("hole_r"),
            }
            .into(),
        ],
    )
}

/// A document parameter's value written through the value door.
fn set_value(
    doc: &editor_core::ProfileDoc,
    name: &'static str,
    v: f64,
) -> editor_core::Applied<ProfileProgram> {
    apply(
        doc,
        &DocEdit::SetVarValue {
            var: VarName::from_static(name).into(),
            value: editor_core::FreeValue::Continuous(v),
        },
        tol(),
    )
    .expect("the value lands")
}

fn declared(label: &str, name: &'static str, v: f64) -> ProfileDoc {
    let (doc, _) = fixture::step(
        ProfileDoc::empty_derived(label, tol()),
        DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, v)),
        },
    );
    doc
}

fn param_len(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

/// A profile of `loops` extruded, in `doc`; `(doc, profile, extrude)`.
fn extrude_of(
    doc: ProfileDoc,
    loops: Vec<LoopEntry<Formula>>,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, ext)
}

/// **A value edit moves no name** — the hole grown `0.3 → 0.4` keeps
/// every role and sense, and nothing is reported.
#[test]
fn a_value_edit_moves_no_name() {
    let (doc, _, ext) = square_and_driven_hole("value-keep-hole");
    let top = wall_of(&doc, ext, 0, 2);
    let (doc, shell) = shell_on(doc, ext, top.clone());
    let applied = set_value(&doc, "hole_r", 0.4);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new()
    );
    assert_eq!(opened_face(&applied.doc, shell), top);
    assert_eq!(wall_of(&applied.doc, ext, 0, 2), top);
}

/// **A `circle_split`'s phase edit moves every piece and renames none**
/// (N1, the `circle_split` bullet). A split with `n = 4` about `(1, 1)`
/// at radius `0.5`, phase 0, extruded; a paint on `Piece(0)`'s wall.
/// The phase goes to `π/2` through `SetParam` — one whole arc, so the
/// circle is the same point set — and `Piece(0)` is the arc from
/// vertex 0, now at `π/2`, to vertex 1 at `π`: the arc `Piece(1)` drew
/// before, with nothing reported.
#[test]
fn a_circle_splits_phase_edit_moves_its_pieces_and_renames_none() {
    use std::f64::consts::FRAC_PI_2;
    let (c, r) = (1.0, 0.5);
    let at = |theta: f64| (c + r * theta.cos(), c + r * theta.sin());
    let (doc, profile, ext) = extruded(
        "split-phase-moves-pieces",
        vec![
            LoopProgram::CircleSplit {
                centre: [len(c), len(c)].into(),
                radius: len(r),
                n: 4,
                phase: ang(0.0),
            }
            .into(),
        ],
    );
    let step = ids_of(&doc, profile)[0][0];
    let wall = wall_by(ext, step, PieceRole::Piece(0));
    let start = fixture::ename(
        ext,
        RoleSeg::LateralEdge(editor_core::ProfileVertexRef::Piece {
            step,
            role: PieceRole::Piece(0),
            member: Vec::new(),
        }),
    );
    let doc = paint(&doc, &wall);
    let spans = |doc: &ProfileDoc, from: f64| {
        let corners = corners_of(doc, ext, &wall);
        let hit = [from, from + FRAC_PI_2].into_iter().all(|t| {
            let (x, y) = at(t);
            has_corner3(&corners, (x, y, 0.0)) && has_corner3(&corners, (x, y, 1.0))
        });
        hit.then_some(()).ok_or(corners)
    };
    let starts_at = |doc: &ProfileDoc, t: f64| {
        let (got, want) = (strut_at(doc, ext, &start), at(t));
        let hit = (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9;
        hit.then_some(()).ok_or(got)
    };
    spans(&doc, 0.0).unwrap_or_else(|got| panic!("at phase 0 Piece(0) spans [0, π/2]: {got:?}"));
    starts_at(&doc, 0.0).unwrap_or_else(|got| panic!("at phase 0 Piece(0) starts at 0: {got:?}"));

    let turned = apply(
        &doc,
        &DocEdit::SetParam {
            node: profile,
            slot: SlotId::Profile {
                loop_: 0,
                step: 0,
                arg: StepArg::Phase,
            },
            value: ang(FRAC_PI_2).into(),
            fresh: Vec::new(),
        },
        tol(),
    )
    .expect("the phase is a legal slot write");

    let ev = fixture::run(&turned.doc, &EvalOptions::default());
    assert!(
        corpus::failures(&ev).is_empty(),
        "the turned document evaluates: {:?}",
        corpus::failures(&ev)
    );
    assert!(
        table(&ev, ext).iter().any(|(n, _)| *n == wall),
        "(a) the name on Piece(0) still resolves on the extrude"
    );
    spans(&turned.doc, FRAC_PI_2).unwrap_or_else(|got| {
        panic!("(b) at phase π/2 Piece(0) is the arc [π/2, π], where Piece(1) was: {got:?}")
    });
    starts_at(&turned.doc, FRAC_PI_2).unwrap_or_else(|got| {
        panic!("(b) at phase π/2 Piece(0) starts at vertex 0, angle π/2: {got:?}")
    });
    assert_eq!(
        crate::fixture::without_anonymous(&turned.maintenance),
        vec![],
        "(c) the phase edit reports nothing"
    );
}

/// **A hole that becomes the outer loop moves no name.** `hole_r`
/// `0.3 → 1.5`: the circle now encloses the square (its corners are √2
/// from the centre), so the profile still validates with the ROLES
/// swapped — the circle is canonical loop 0 and the square canonical
/// loop 1, reversed. Nothing is reported, the square's side
/// `(2,2)→(0,2)` (opened) and the circle's first half (painted) keep
/// their names, and each name denotes the wall it denoted before.
#[test]
fn an_outer_and_hole_swap_moves_no_name() {
    let (doc, _, ext) = square_and_driven_hole("value-jump-hole");
    let side = wall_of(&doc, ext, 0, 2);
    let half = wall_of(&doc, ext, 1, 0);
    let (doc, _) = shell_on(doc, ext, side.clone());
    let doc = paint(&doc, &half);
    let applied = set_value(&doc, "hole_r", 1.5);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new(),
        "nothing is reported"
    );
    let (before, after) = (
        fixture::pieces(&doc, fixture::swept(&doc, ext)),
        fixture::pieces(&applied.doc, fixture::swept(&applied.doc, ext)),
    );
    let set = |l: &[ProfileEdgeRef]| l.iter().cloned().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        (set(&after.edges[0]), set(&after.edges[1])),
        (set(&before.edges[1]), set(&before.edges[0])),
        "canonical loop 0 is the circle now and the square is loop 1"
    );
    let now = corners_of(&applied.doc, ext, &side);
    assert!(
        has_corner3(&now, (2.0, 2.0, 0.0)) && has_corner3(&now, (0.0, 2.0, 0.0)),
        "the side's name is still the side (2,2)→(0,2): {now:?}"
    );
    let arc = corners_of(&applied.doc, ext, &half);
    assert!(
        arc.iter()
            .all(|c| ((c.0 - 1.0).hypot(c.1 - 1.0) - 1.5).abs() < 1e-9),
        "the circle's half is on the circle: {arc:?}"
    );
}

/// **A loop whose sense flips moves no name.** A triangle
/// `(0,0) → (2,0) → (1, 1)`, counterclockwise as authored; `SetParam`
/// moves the apex to `(1, −1)` and the same three steps now wind
/// clockwise, so canonical wall `k` is program segment `2 − k`. The
/// base's name spells its step and denotes the base still.
#[test]
fn a_sense_flip_moves_no_name() {
    let triangle = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([2.0, 0.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 1.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, profile, ext) = extruded("value-flip-sense", vec![triangle.into()]);
    let base = wall_of(&doc, ext, 0, 0);
    let (doc, _) = shell_on(doc, ext, base.clone());
    let applied = apply(
        &doc,
        &DocEdit::SetParam {
            node: profile,
            slot: SlotId::Profile {
                loop_: 0,
                step: 2,
                arg: PointArg::Target.y(),
            },
            value: len(-1.0).into(),
            fresh: Vec::new(),
        },
        tol(),
    )
    .expect("the apex moves");
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new()
    );
    assert_eq!(
        wall_of(&applied.doc, ext, 0, 2),
        base,
        "canonically reversed"
    );
    let now = corners_of(&applied.doc, ext, &base);
    assert!(
        has_corner3(&now, (0.0, 0.0, 0.0)) && has_corner3(&now, (2.0, 0.0, 0.0)),
        "the base's name is still the base (0,0)→(2,0): {now:?}"
    );
}

/// **A document parameter passing through a state that does not
/// replay moves no name.** `hole_r` `0.3 → 0.0 → 0.3`: at zero the
/// profile does not replay and the extrude cannot evaluate, but nothing
/// is reported at either edit, the paint on the hole's half keeps its
/// spelling, and back at 0.3 it denotes that half again.
#[test]
fn a_parameter_through_a_state_that_does_not_replay_moves_no_name() {
    let (doc, _, ext) = square_and_driven_hole("value-through-nonreplay");
    let half = wall_of(&doc, ext, 1, 0);
    let doc = paint(&doc, &half);
    let mid = set_value(&doc, "hole_r", 0.0);
    assert_eq!(
        crate::fixture::without_anonymous(&mid.maintenance),
        Vec::new()
    );
    let ev = fixture::run(&mid.doc, &EvalOptions::default());
    assert!(
        ev.value(ext).is_none(),
        "the parked profile does not evaluate"
    );
    let end = set_value(&mid.doc, "hole_r", 0.3);
    assert_eq!(
        crate::fixture::without_anonymous(&end.maintenance),
        Vec::new()
    );
    assert!(crate::fixture::painted(&end.doc, &half).is_some());
    assert!(
        end.doc.bit_eq(&doc),
        "the round trip is the document it left"
    );
    let ev = fixture::run(&end.doc, &EvalOptions::default());
    let table = ev.table_at(ext).expect("the extrude evaluates");
    assert!(
        table.lookup(&half).is_some(),
        "the hole's half is named again"
    );
}

// ---------------------------------------------------------------- //
// Undrawn pieces vanish rather than alias (N1)
// ---------------------------------------------------------------- //

/// **A piece a `Zero` fit leaves undrawn vanishes, and comes back.** At
/// `r = 0.3` the right edge `(2, 0.3) → (2, 2)` is the far end's leg,
/// `{to, Leg}`, and the fillet names no run out; at `r = 2` the run
/// out has no length, the arc ends at `(2, 2)`, the far end draws
/// nothing, and a measure on its leg refuses `Vanished` — nothing else
/// answers to its name. Back at `r = 0.3` the leg is drawn again and
/// the measure on it evaluates.
#[test]
fn a_zero_fit_piece_vanishes_and_comes_back() {
    let (doc, profile, ext) = extruded("vanish-zero-fit", vec![filleted_square(0.3).into()]);
    let ids = ids_of(&doc, profile);
    let far_end = wall_by(ext, ids[0][4], PieceRole::Leg);
    assert_eq!(
        far_end,
        wall_of(&doc, ext, 0, 2),
        "the far end's leg is canonical wall 2"
    );
    let right = corners_of(&doc, ext, &far_end);
    assert!(
        has_corner3(&right, (2.0, 0.3, 0.0)) && has_corner3(&right, (2.0, 2.0, 0.0)),
        "{right:?}"
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(
        table(&ev, ext)
            .lookup(&wall_by(ext, ids[0][2], PieceRole::RunOut))
            .is_none(),
        "a fillet names no run out"
    );
    let (doc, shell) = measured_on(doc, ext, far_end.clone());
    let tight = set_radius(&doc, profile, 2.0);
    assert_eq!(
        crate::fixture::without_anonymous(&tight.maintenance),
        Vec::new()
    );
    shell_refuses_vanished(&tight.doc, shell, &far_end);
    let back = set_radius(&tight.doc, profile, 0.3);
    let ev = fixture::run(&back.doc, &EvalOptions::default());
    assert!(ev.value(shell).is_some(), "{:?}", corpus::failures(&ev));
}

/// **Two pieces on one carrier are one wall named by both.** A `line`
/// leg continued by a fillet's run: the run is a segment of its own
/// after the leg, and the extrude builds one wall over the two, named
/// by the run of both pieces in authored order; neither alone answers.
#[test]
fn two_pieces_on_one_carrier_are_one_wall_named_by_both() {
    let chain = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::Line(len(1.0)),
        ProgramStep::Tangent,
        ProgramStep::Fillet(len(0.3)),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        },
        ProgramStep::FarEndTo(len2([2.0, 2.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 2.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, profile, ext) = extruded("vanish-one-segment", vec![chain.into()]);
    let ids = ids_of(&doc, profile);
    let piece = |step, role| ProfileEdgeRef::Piece {
        step,
        role,
        member: Vec::new(),
    };
    let both = fname(
        ext,
        RoleSeg::Lateral(
            PieceRun::new(vec![
                piece(ids[0][2], PieceRole::Leg),
                piece(ids[0][4], PieceRole::RunIn),
            ])
            .expect("two pieces are a run"),
        ),
    );
    let bottom = corners_of(&doc, ext, &both);
    assert!(
        has_corner3(&bottom, (0.0, 0.0, 0.0)) && has_corner3(&bottom, (1.7, 0.0, 0.0)),
        "the leg and the run in are the whole bottom run to the fillet: {bottom:?}"
    );
    let ev = fixture::run(&doc, &EvalOptions::default());
    for (one, what) in [
        (wall_by(ext, ids[0][2], PieceRole::Leg), "the leg"),
        (wall_by(ext, ids[0][4], PieceRole::RunIn), "the run in"),
    ] {
        assert!(
            table(&ev, ext).lookup(&one).is_none(),
            "{what} alone answers to nothing"
        );
    }
}

/// A square `(0, 0) → (2, 2)` whose corner at `(2, 0)` is sharp, or
/// filleted at radius `0.5` when `filleted`: the bottom leg is a
/// `line(1)` then, which the fillet's run in extends, and the arrival
/// `at` stands at the fillet's tangent point `(2, 0.5)`. Every step the
/// sharp square authors has a step of the same verb in the filleted
/// one, so a reshaping between them keeps all of them
/// ([`sharp_to_filleted`]).
fn corner(filleted: bool) -> LoopProgram<Formula> {
    corner_at(filleted, (0.0, 0.0), 1.0, 0.5)
}

/// [`corner`] scaled by `s` about the origin, then moved to `o`, with
/// the fillet at radius `s * r`.
fn corner_at(filleted: bool, o: (f64, f64), s: f64, r: f64) -> LoopProgram<Formula> {
    let p = |x: f64, y: f64| len2([o.0 + s * x, o.1 + s * y]);
    let toward = |dx: f64, dy: f64| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    let mut steps = vec![ProgramStep::Start(p(0.0, 0.0).into()), toward(1.0, 0.0)];
    if filleted {
        steps.extend([
            ProgramStep::Line(len(s)),
            ProgramStep::Tangent,
            ProgramStep::Fillet(len(s * r)),
            toward(0.0, 1.0),
            ProgramStep::At(p(2.0, r).into()),
            ProgramStep::Line(len(s * (2.0 - r))),
        ]);
    } else {
        steps.extend([
            ProgramStep::Line(len(s * 2.0)),
            toward(0.0, 1.0),
            ProgramStep::Line(len(s * 2.0)),
        ]);
    }
    steps.extend([
        ProgramStep::LineTo(ProgramTarget::Point(p(0.0, 2.0).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    LoopProgram::Chain(steps)
}

/// The keep map from the sharp [`corner_at`] to the filleted one: every
/// old step kept, the `tangent`, the fillet and its arrival `at` new.
fn sharp_to_filleted(old: &[StepId]) -> Vec<Option<StepId>> {
    let o = |k: usize| Some(old[k]);
    vec![o(0), o(1), o(2), None, None, o(3), None, o(4), o(5), o(6)]
}

/// The keep map from the filleted [`corner_at`] to the sharp one: the
/// `tangent`, the fillet and its arrival `at` dropped.
fn filleted_to_sharp(old: &[StepId]) -> Vec<Option<StepId>> {
    [0, 1, 2, 5, 7, 8, 9].map(|k| Some(old[k])).to_vec()
}

/// **An action's strand of a piece a kept step stopped drawing
/// survives while the end program's structure still cannot draw it**
/// (`MaintenanceNet`): a `circle_split` hole's count `4 → 3` strands
/// the paint on its `Piece(3)`; a second reshaping in the same action
/// that puts the count back draws the piece again and takes the strand
/// back, while one that only moves the split's radius keeps it. No
/// value is read: the net asks each program's structure. Broken by a
/// survival test that asks whether the carrier still holds the name
/// (both actions keep the strand), or one that reads values.
#[test]
fn an_actions_piece_strand_survives_until_a_later_reshaping_draws_it_again() {
    let split = |n: u32, r: f64| LoopProgram::CircleSplit {
        centre: [len(1.0), len(1.0)].into(),
        radius: len(r),
        n,
        phase: Formula::zero(Dimension::Angle),
    };
    let square = || LoopProgram::Chain(square_steps());
    let (doc, profile, ext) = extruded("net-redraw", vec![square().into(), split(4, 0.5).into()]);
    let hole = ids_of(&doc, profile)[1][0];
    let doc = paint(&doc, &wall_by(ext, hole, PieceRole::Piece(3)));
    let fewer = accepted(
        &doc,
        profile,
        vec![square().into(), split(3, 0.5).into()],
        keep_all(&doc, profile),
    );
    assert!(
        fewer.maintenance.iter().any(|row| matches!(
            row,
            Maintenance::StrandedAppearance {
                took: editor_core::Took::Piece,
                ..
            }
        )),
        "the count strands the paint on the piece it stops drawing: {:?}",
        fewer.maintenance
    );
    let net = |second: &editor_core::Applied<ProfileProgram>| {
        let mut net = editor_core::MaintenanceNet::new();
        net.push(&fewer);
        net.push(second);
        net.finish(&doc, &second.doc)
            .into_iter()
            .filter(|row| matches!(row, Maintenance::StrandedAppearance { .. }))
            .count()
    };
    let four_again = accepted(
        &fewer.doc,
        profile,
        vec![square().into(), split(4, 0.5).into()],
        keep_all(&fewer.doc, profile),
    );
    assert_eq!(
        net(&four_again),
        0,
        "the count put back draws the piece again"
    );
    let other_radius = accepted(
        &fewer.doc,
        profile,
        vec![square().into(), split(3, 0.4).into()],
        keep_all(&fewer.doc, profile),
    );
    assert_eq!(
        net(&other_radius),
        1,
        "a radius moved by a reshaping leaves the piece undrawable"
    );
}

/// **A fillet inserted before a kept leg trims it and renames nothing**
/// (N1: a fillet inserted between two legs trims both and renames
/// neither). The sharp square's right wall is its second `line`'s leg,
/// and a shell and a paint name it. The reshaping inserts a fillet at
/// the corner and keeps every step: the kept `line` still draws the
/// right wall, now from the fillet's tangent point, so nothing strands
/// and no name is rewritten. Dropping the fillet again reports nothing
/// either, and the shell evaluates on the sharp square it came back to.
/// Opening the trimmed wall itself refuses at the shell door's axial
/// azimuth gate, where the wall meets the fillet's cylinder tangentially
/// (`work/shell/opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth.md`),
/// which is not a naming matter.
#[test]
fn a_fillet_inserted_before_a_kept_leg_renames_nothing() {
    let (doc, profile, ext) = extruded("shadow-by-insert", vec![corner(false).into()]);
    let old = ids_of(&doc, profile)[0].clone();
    let up = wall_by(ext, old[4], PieceRole::Leg);
    let right = corners_of(&doc, ext, &up);
    assert!(
        has_corner3(&right, (2.0, 0.0, 0.0)) && has_corner3(&right, (2.0, 2.0, 0.0)),
        "the second line's leg is the right wall before the fillet: {right:?}"
    );
    let (doc, shell) = shell_on(doc, ext, up.clone());
    let doc = paint(&doc, &up);

    let keep = vec![sharp_to_filleted(&old)];
    let applied = accepted(&doc, profile, vec![corner(true).into()], keep);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new(),
        "the kept leg is still drawn: nothing strands"
    );
    assert_eq!(opened_face(&applied.doc, shell), up, "nothing is rewritten");
    let wall = corners_of(&applied.doc, ext, &up);
    assert!(
        has_corner3(&wall, (2.0, 0.5, 0.0)) && has_corner3(&wall, (2.0, 2.0, 0.0)),
        "the kept leg holds the trimmed right wall: {wall:?}"
    );

    let back = accepted(
        &applied.doc,
        profile,
        vec![corner(false).into()],
        keep_all(&doc, profile),
    );
    assert_eq!(
        crate::fixture::without_anonymous(&back.maintenance),
        Vec::new(),
        "dropping the fillet reports nothing"
    );
    let ev = fixture::run(&back.doc, &EvalOptions::default());
    assert!(ev.value(shell).is_some(), "{:?}", corpus::failures(&ev));
}

/// **A kept step whose piece a reshaping stops drawing strands the
/// names on it, said where the program the edit made holds it.** A
/// square carries a `circle_split` hole of four arcs as loop 1, and a
/// shell and a paint name its `Piece(3)`. The reshaping inserts a
/// second hole as loop 1, keeps the split as loop 2 and cuts its count
/// to three, so the kept step no longer draws the piece (N1, "Undrawn
/// pieces vanish rather than alias"). Both carriers are reported
/// (DM7), the shell's then the paint's, each saying the kept step at
/// loop 2, never at loop 1, which is now the new hole's.
#[test]
fn a_kept_step_whose_piece_a_reshaping_undraws_is_said_at_its_new_row() {
    let split = |c: f64, r: f64, n: u32| LoopProgram::CircleSplit {
        centre: [len(c), len(c)].into(),
        radius: len(r),
        n,
        phase: Formula::zero(Dimension::Angle),
    };
    let square = || LoopProgram::Chain(square_steps());
    let (doc, profile, ext) = extruded(
        "strand-new-row",
        vec![square().into(), split(1.0, 0.5, 4).into()],
    );
    let hole = ids_of(&doc, profile)[1][0];
    let piece = wall_by(ext, hole, PieceRole::Piece(3));
    let (doc, shell) = shell_on(doc, ext, piece.clone());
    let doc = paint(&doc, &piece);
    let mut keep = keep_all(&doc, profile);
    keep.insert(1, vec![None]);
    let applied = accepted(
        &doc,
        profile,
        vec![
            square().into(),
            split(0.25, 0.1, 2).into(),
            split(1.0, 0.5, 3).into(),
        ],
        keep,
    );
    let said = doc.spoken_name(&piece).steps_respoken(&applied.doc);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        vec![
            fixture::selection_strand(&doc, shell, said.clone(), editor_core::Took::Piece),
            Maintenance::StrandedAppearance {
                body: doc.spoken_var(crate::fixture::painted_in(&doc, said.name())),
                name: said,
                took: editor_core::Took::Piece
            },
        ],
        "the piece's names strand: the shell's, then the paint's"
    );
    let new = ids_of(&applied.doc, profile);
    assert_eq!(new[2][0], hole, "the split is kept, as loop 2");
    assert_ne!(
        new[1][0], hole,
        "the split's old loop is the new hole's now"
    );
    for row in &crate::fixture::without_anonymous(&applied.maintenance) {
        let row = row.to_string();
        assert!(
            row.contains("loop 2 step 0 ") && !row.contains("loop 1 step 0 "),
            "a kept step is said where the new program holds it, loop 2, never its old loop 1: \
             {row}"
        );
        assert!(
            row.contains(&editor_core::test_support::said_text(
                &applied.doc.spoken_name(&piece)
            )),
            "the name reads as the new program says it: {row}"
        );
    }
    shell_refuses_vanished(&applied.doc, shell, &piece);
}

/// **A step put into the middle of an outline strands what is after it
/// where the rest cannot follow, and its repair brings it back.** A
/// fillet written after the square's first side opens an arrival that the
/// next side's step cannot take, so the outline draws that first side
/// alone: a shell on the third side strands, and one on the first does
/// not, though the reshaping keeps every step. The rounded corner written
/// whole draws the third side again under its name, and is the edit that
/// takes the first side, for its fillet's run. Red if a
/// program whose steps stop is asked for nothing it draws, or for all of
/// it.
#[test]
fn a_step_that_stops_an_outline_strands_the_pieces_after_it() {
    let (doc, profile, ext) = extruded(
        "strand-mid-outline",
        vec![LoopProgram::Chain(square_steps()).into()],
    );
    let ids = ids_of(&doc, profile)[0].clone();
    let (first, third) = (
        wall_by(ext, ids[1], PieceRole::Leg),
        wall_by(ext, ids[3], PieceRole::Leg),
    );
    let (doc, on_first) = shell_on(doc, ext, first.clone());
    let (doc, on_third) = shell_on(doc, ext, third.clone());

    let mut steps = square_steps();
    steps[1] = ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 0.0]).into()));
    steps.splice(2..2, [ProgramStep::Tangent, ProgramStep::Fillet(len(0.25))]);
    let mut keep = keep_all(&doc, profile);
    keep[0].splice(2..2, [None, None]);
    let stopped = accepted(&doc, profile, vec![LoopProgram::Chain(steps).into()], keep);
    assert_eq!(
        crate::fixture::without_anonymous(&stopped.maintenance),
        vec![fixture::selection_strand(
            &doc,
            on_third,
            doc.spoken_name(&third).steps_respoken(&stopped.doc),
            editor_core::Took::Piece,
        )],
        "the side after the stop strands, and the one before it does not"
    );

    let (tangent, fillet) = {
        let ids = &ids_of(&stopped.doc, profile)[0];
        (ids[2], ids[3])
    };
    let rounded = accepted(
        &stopped.doc,
        profile,
        vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, 0.0]).into())),
                ProgramStep::Tangent,
                ProgramStep::Fillet(len(0.25)),
                ProgramStep::Toward {
                    dx: scl(0.0),
                    dy: scl(1.0),
                },
                ProgramStep::FarEndTo(len2([2.0, 2.0]).into()),
                ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 2.0]).into())),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        vec![vec![
            Some(ids[0]),
            Some(ids[1]),
            Some(tangent),
            Some(fillet),
            None,
            Some(ids[2]),
            Some(ids[3]),
            Some(ids[4]),
        ]],
    );
    assert_eq!(
        crate::fixture::without_anonymous(&rounded.maintenance),
        vec![fixture::selection_strand(
            &doc,
            on_first,
            doc.spoken_name(&first).steps_respoken(&rounded.doc),
            editor_core::Took::Run,
        )],
        "the corner made takes the first side for the fillet's run, and nothing else"
    );
    let corners = corners_of(&rounded.doc, ext, &third);
    assert!(
        has_corner3(&corners, (2.0, 2.0, 0.0)) && has_corner3(&corners, (0.0, 2.0, 0.0)),
        "the third side's name is on the wall it drew: {corners:?}"
    );
}

/// **A reshaping from a parked program strands a piece a kept step
/// stops drawing.** The sharp square carries a `circle_split` hole
/// whose radius is the document parameter `hole_r`, and a shell on the
/// hole's `Piece(3)`. Parked at `hole_r = 0` — a legal at-rest state —
/// the old program does not replay, so there is no drawn set to
/// compare against. A reshaping then cuts the hole's count to 3: the
/// new program does not draw `Piece(3)`, and the report names the
/// shell exactly as it does from the replaying state (`hole_r = 0.3`),
/// where the shell resolves `Vanished`.
#[test]
fn a_reshaping_from_a_parked_program_strands_a_piece_it_stops_drawing() {
    let doc = declared("shadow-from-parked", "hole_r", 0.3);
    let hole = |n: u32| LoopProgram::CircleSplit {
        centre: [len(1.0), len(1.0)].into(),
        radius: param_len("hole_r"),
        n,
        phase: Formula::zero(Dimension::Angle),
    };
    let (doc, profile, ext) = extrude_of(doc, vec![corner(false).into(), hole(4).into()]);
    let piece = wall_by(ext, ids_of(&doc, profile)[1][0], PieceRole::Piece(3));
    let (doc, shell) = shell_on(doc, ext, piece.clone());
    let strand = |after: &ProfileDoc| {
        vec![fixture::selection_strand(
            &doc,
            shell,
            doc.spoken_name(&piece).steps_respoken(after),
            editor_core::Took::Piece,
        )]
    };

    let replaying = accepted(
        &doc,
        profile,
        vec![corner(false).into(), hole(3).into()],
        keep_all(&doc, profile),
    );
    assert_eq!(
        crate::fixture::without_anonymous(&replaying.maintenance),
        strand(&replaying.doc),
        "from the replaying state the piece's shell strands"
    );
    shell_refuses_vanished(&replaying.doc, shell, &piece);
    let parked = set_value(&doc, "hole_r", 0.0).doc;
    assert!(
        fixture::run(&parked, &EvalOptions::default())
            .value(ext)
            .is_none(),
        "the parked profile does not replay"
    );
    let applied = accepted(
        &parked,
        profile,
        vec![corner(false).into(), hole(3).into()],
        keep_all(&parked, profile),
    );
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        strand(&applied.doc),
        "from the parked state the same shell strands"
    );
}

/// **A reshaping's values strand nothing, as the same values written
/// by a slot edit strand nothing; its count strands the pieces it
/// stops drawing** (REFERENCES.md DM7: structure, values erased).
/// [`filleted_square`] at `r = 0.3` with a shell on the far end's leg,
/// rewritten whole at `r = 2` with every step kept: the run out's
/// `Zero` fit leaves that leg undrawn, which is a value, and neither
/// door reports the shell. A `circle_split` hole's count `4 → 3`, keep-all,
/// reports the paint on its `Piece(3)` only; the count is no slot, so
/// `SetProgram` is its one door. Broken by a strand report that reads
/// the values (the radius case reports), or that erases the count.
#[test]
fn a_reshapings_values_strand_nothing_and_its_count_strands_its_pieces() {
    let (doc, profile, ext) = extruded("values-strand", vec![filleted_square(0.3).into()]);
    let far_end = wall_by(ext, ids_of(&doc, profile)[0][4], PieceRole::Leg);
    let (doc, _shell) = shell_on(doc, ext, far_end);
    let via_program = accepted(
        &doc,
        profile,
        vec![filleted_square(2.0).into()],
        keep_all(&doc, profile),
    );
    let via_slot = set_radius(&doc, profile, 2.0);
    assert!(
        crate::fixture::same_as_written(&via_program.doc, &via_slot.doc),
        "the two edits land the same document, up to the variables each mints"
    );
    assert_eq!(
        crate::fixture::without_anonymous(&via_program.maintenance),
        vec![],
        "the reshaping strands nothing its values alone leave undrawn"
    );
    assert_eq!(
        crate::fixture::without_anonymous(&via_slot.maintenance),
        vec![],
        "the slot edit reports nothing"
    );
    let back = accepted(
        &via_program.doc,
        profile,
        vec![filleted_square(0.3).into()],
        keep_all(&via_program.doc, profile),
    );
    assert_eq!(
        crate::fixture::without_anonymous(&back.maintenance),
        vec![],
        "redrawing the run reports nothing"
    );

    let split = |n: u32| LoopProgram::CircleSplit {
        centre: [len(1.0), len(1.0)].into(),
        radius: len(0.5),
        n,
        phase: Formula::zero(Dimension::Angle),
    };
    let (doc, profile, ext) = extruded(
        "values-strand-split",
        vec![LoopProgram::Chain(square_steps()).into(), split(4).into()],
    );
    let hole = ids_of(&doc, profile)[1][0];
    let doc = (0..4).fold(doc, |doc, k| {
        paint(&doc, &wall_by(ext, hole, PieceRole::Piece(k)))
    });
    let fewer = accepted(
        &doc,
        profile,
        vec![LoopProgram::Chain(square_steps()).into(), split(3).into()],
        keep_all(&doc, profile),
    );
    assert_eq!(
        crate::fixture::without_anonymous(&fewer.maintenance),
        vec![Maintenance::StrandedAppearance {
            body: doc.spoken_var(crate::fixture::painted_in(
                &doc,
                &wall_by(ext, hole, PieceRole::Piece(3))
            )),
            name: doc.spoken_name(&wall_by(ext, hole, PieceRole::Piece(3))),
            took: editor_core::Took::Piece
        }],
        "the count strands the piece it stops drawing, and only it"
    );
    assert!(
        apply(
            &doc,
            &DocEdit::SetStructuralParam {
                node: profile,
                slot: SlotId::VDegree,
                expr: Formula::count(3),
                fresh: Vec::new(),
            },
            tol(),
        )
        .is_err(),
        "a circle_split's count is no slot of the profile"
    );
}

/// The roles each authored step of `entry` can draw (`profile::RoleList`),
/// a split's pieces up to its count: the only roles a name on that
/// step can denote, so the only ones the sweep below hangs.
fn drawable_roles<S: editor_core::Slot>(entry: &LoopEntry<S>) -> Vec<Vec<PieceRole>> {
    let LoopEntry::Drawn(lp) = entry else {
        panic!("the sweep authors no block")
    };
    match lp {
        LoopProgram::Chain(steps) => steps
            .iter()
            .map(|step| match step {
                ProgramStep::Start(_)
                | ProgramStep::At(_)
                | ProgramStep::Toward { .. }
                | ProgramStep::Tangent => vec![],
                ProgramStep::Line(_) | ProgramStep::LineTo(_) | ProgramStep::FarEndTo(_) => {
                    vec![PieceRole::Leg]
                }
                ProgramStep::Fillet(_) => vec![PieceRole::RunIn, PieceRole::Arc],
                other => panic!("the sweep authors no {other:?}"),
            })
            .collect(),
        LoopProgram::CircleSplit { n, .. } => vec![(0..*n).map(PieceRole::Piece).collect()],
        LoopProgram::Circle { .. } => panic!("the sweep authors no circle"),
        LoopProgram::Ellipse { .. } => panic!("the sweep authors no ellipse"),
        LoopProgram::Rectangle { .. } => panic!("the sweep authors no rectangle"),
    }
}

/// The sweep a reshaping's report is measured through.
#[derive(Clone, Copy, Debug)]
enum Through {
    /// A unit extrude: walls `Lateral`, struts `LateralEdge`.
    Extrude,
    /// A quarter turn about the profile's `y` axis, which its left
    /// side lies on: walls `Band`, rims `BandRim`, and the meridians,
    /// axis edge and poles of a partial revolve.
    Revolve,
}

impl Through {
    fn node(self, profile: RecipeNodeId) -> editor_core::AuthoredNode {
        match self {
            Self::Extrude => Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
            Self::Revolve => Node::Revolve {
                profile: profile.into(),
                axis: editor_core::Pose2Def::moved(
                    editor_core::SketchAxis::X,
                    [len(0.0), len(0.0)],
                    Formula::turn_over(4).expect("a quarter turn"),
                )
                .into(),
                angle: ang(std::f64::consts::FRAC_PI_2),
            },
        }
    }

    /// The wall over `piece` alone, and the edge at its start.
    fn wall_and_strut(self, node: RecipeNodeId, piece: ProfileEdgeRef) -> [StableName; 2] {
        let vertex = piece
            .start()
            .expect("a drawn piece starts at its own vertex");
        match self {
            Self::Extrude => [
                fname(node, RoleSeg::Lateral(piece.into())),
                fixture::ename(node, RoleSeg::LateralEdge(vertex)),
            ],
            Self::Revolve => [
                fname(node, RoleSeg::Band(piece.into())),
                fixture::ename(node, RoleSeg::BandRim(vertex)),
            ],
        }
    }
}

/// Every face and edge name `ext`'s evaluation in `doc` publishes, plus
/// the wall and strut over every role each step of `profile` can draw,
/// as `through` names them — drawn under the current values or not.
fn held_candidates(
    doc: &ProfileDoc,
    profile: RecipeNodeId,
    ext: RecipeNodeId,
    through: Through,
) -> Vec<StableName> {
    let mut out = std::collections::BTreeSet::new();
    let ev = fixture::run(doc, &EvalOptions::default());
    for (n, _) in table(&ev, ext).iter() {
        if n.node == ext && matches!(n.kind, EntityKind::Face | EntityKind::Edge) {
            out.insert(n.clone());
        }
    }
    let Some(Node::Profile(p)) = doc.node(profile) else {
        panic!("node {} is a profile", profile.0)
    };
    for (lp, ids) in p.loops.iter().zip(&p.ids) {
        for (roles, &step) in drawable_roles(lp).iter().zip(ids) {
            for &role in roles {
                out.extend(through.wall_and_strut(
                    ext,
                    ProfileEdgeRef::Piece {
                        step,
                        role,
                        member: Vec::new(),
                    },
                ));
            }
        }
    }
    out.into_iter().collect()
}

/// Every name in `names` hung on a carrier: a face painted in `ext`'s
/// body, the edges in one fillet node's selection.
fn hang(doc: ProfileDoc, ext: RecipeNodeId, names: &[StableName]) -> ProfileDoc {
    let body = doc.output(ext, 0).expect("the sweep's body");
    let doc = names
        .iter()
        .filter(|n| n.kind == EntityKind::Face)
        .fold(doc, |doc, n| paint_in(&doc, body, n));
    let edges: Vec<StableName> = names
        .iter()
        .filter(|n| n.kind == EntityKind::Edge)
        .cloned()
        .collect();
    if edges.is_empty() {
        return doc;
    }
    insert(doc, Node::fillet(body, len(0.01), edges)).0
}

/// One loop's ids, every step kept where it is.
fn as_is(ids: &[StepId]) -> Vec<Option<StepId>> {
    ids.iter().copied().map(Some).collect()
}

/// A reshaping's keep map, built from the document it reshapes.
type KeepMap = dyn Fn(&ProfileDoc, RecipeNodeId) -> Vec<Vec<Option<StepId>>>;

/// What [`report_matches_resolution`] counted: the names the
/// reshaping reported, what it said each lost, and the held names it
/// left `Vanished` by a value alone and rightly did not report.
#[derive(Debug, Clone)]
struct Report {
    reported: usize,
    took: Vec<editor_core::Took>,
    by_value: usize,
}

/// A reshaping's report measured against resolution, under DM7's rule
/// that a report is what the programs' STRUCTURE takes, never what a
/// value leaves undrawn. `old`, extruded, sits beside a bystander
/// profile; every candidate name of both ([`held_candidates`]) is
/// hung; the profile is reshaped to `new` with the keep map `keep`
/// builds. Every reported name is on a step the edit drops, or resolved
/// before and does not after, and none is on the bystander. Every held
/// name that is gone (on a dropped step, or resolved before and not
/// after) is reported, unless a value took it: every piece it spans is
/// one the new partition holds ([`ProfileProgram::partition`]) and
/// the new program does not draw at the document's values
/// ([`ProfileProgram::pieces`], the replay's own answer). Nothing that
/// still resolves is reported.
fn report_matches_resolution(
    label: &str,
    old: Vec<LoopEntry<Formula>>,
    new: Vec<LoopEntry<Formula>>,
    keep: &KeepMap,
) -> Report {
    report_through(label, Through::Extrude, old, new, keep)
}

/// [`report_matches_resolution`], `old` swept `through`.
fn report_through(
    label: &str,
    through: Through,
    old: Vec<LoopEntry<Formula>>,
    new: Vec<LoopEntry<Formula>>,
    keep: &KeepMap,
) -> Report {
    let doc = ProfileDoc::empty_derived(label, tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: old,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(doc, through.node(profile));
    let (doc, _, bystander) =
        extrude_of(doc, vec![corner_at(false, (10.0, 10.0), 1.0, 0.5).into()]);
    let held = held_candidates(&doc, profile, ext, through);
    let bystanders = held_candidates(
        &doc,
        fixture::swept(&doc, bystander),
        bystander,
        Through::Extrude,
    );
    let ids = keep(&doc, profile);
    let kept: std::collections::BTreeSet<StepId> =
        ids.iter().flatten().flatten().copied().collect();
    let dropped: Vec<String> = ids_of(&doc, profile)
        .into_iter()
        .flatten()
        .filter(|s| !kept.contains(s))
        .map(|s| format!("{s:?}"))
        .collect();
    let on_dropped = |n: &StableName| {
        let spelled = format!("{n:?}");
        dropped.iter().any(|s| spelled.contains(s.as_str()))
    };
    let doc = hang(hang(doc, ext, &held), bystander, &bystanders);
    let resolves = |doc: &ProfileDoc| -> std::collections::BTreeSet<StableName> {
        let ev = fixture::run(doc, &EvalOptions::default());
        table(&ev, ext).iter().map(|(n, _)| n.clone()).collect()
    };
    let before = resolves(&doc);
    let Some(Node::Profile(old_program)) = doc.node(profile) else {
        panic!("{label}: the profile is a profile")
    };
    let old_partition = old_program
        .partition()
        .unwrap_or_else(|e| panic!("{label}: the old program walks: {e}"));
    let applied = set_program(&doc, profile, new, ids)
        .unwrap_or_else(|e| panic!("{label}: the reshaping is accepted: {e:?}"));
    let after = resolves(&applied.doc);
    let Some(Node::Profile(program)) = applied.doc.node(profile) else {
        panic!("{label}: the profile is still a profile")
    };
    let drawn: std::collections::BTreeSet<ProfileEdgeRef> = program
        .pieces(&applied.doc.var_env::<f64>(), tol())
        .unwrap_or_else(|e| panic!("{label}: the new program replays at its values: {e}"))
        .edges
        .into_iter()
        .flatten()
        .collect();
    let new_partition = program
        .partition()
        .unwrap_or_else(|e| panic!("{label}: the new program walks: {e}"));
    let by_value: std::collections::BTreeSet<String> = new_partition
        .possible_pieces()
        .iter()
        .filter(|p| !drawn.contains(p))
        .map(|p| format!("{p:?}"))
        .collect();
    // Every piece either structure spells, as a name spells it.
    let known: std::collections::BTreeSet<String> = old_partition
        .possible_pieces()
        .iter()
        .chain(new_partition.possible_pieces())
        .map(|p| format!("{p:?}"))
        .collect();
    // A name a value took: every piece it spans is one the new
    // structure can draw and the values do not.
    let undrawn_by_value = |n: &StableName| {
        let spelled = format!("{n:?}");
        let mut spans = known
            .iter()
            .filter(|p| spelled.contains(p.as_str()))
            .peekable();
        spans.peek().is_some() && spans.all(|p| by_value.contains(p))
    };
    // Beside its strands, a reshaping retires the anonymous variables
    // the arguments it rewrote were written in, which names nothing.
    let mut took = Vec::new();
    let reported: std::collections::BTreeSet<StableName> = applied
        .maintenance
        .iter()
        .filter_map(|m| match m {
            Maintenance::Strand { name, took: t, .. }
            | Maintenance::StrandedSelection { name, took: t, .. }
            | Maintenance::StrandedAppearance { name, took: t, .. } => {
                took.push(*t);
                Some(name.name().clone())
            }
            Maintenance::AnonymousVarRemoved { var, .. } => {
                assert!(
                    var.name().is_none(),
                    "{label}: an anonymous variable: {var:?}"
                );
                None
            }
            other => panic!("{label}: a reshaping reports only strands, got {other:?}"),
        })
        .collect();
    for n in &reported {
        assert_eq!(
            n.node, ext,
            "{label}: nothing on the bystander is reported: {n:?}"
        );
        assert!(
            !after.contains(n),
            "{label}: a reported name resolves after: {n:?}"
        );
        assert!(
            on_dropped(n) || before.contains(n),
            "{label}: a reported name on a kept step resolved before: {n:?}"
        );
    }
    let mut left = 0;
    for n in &held {
        let gone = on_dropped(n) || (before.contains(n) && !after.contains(n));
        if gone && !reported.contains(n) && !on_dropped(n) && undrawn_by_value(n) {
            left += 1;
            continue;
        }
        assert_eq!(
            reported.contains(n),
            gone,
            "{label}: a held name is reported exactly when the edit took its referent: {n:?}"
        );
    }
    Report {
        reported: reported.len(),
        took,
        by_value: left,
    }
}

/// **Inserting a fillet after a kept leg joins the leg's wall into a
/// run, and the reshaping reports the leg's own wall name** (DM7):
/// the fillet's run in continues the sharp square's bottom leg, so the
/// sweep names the bottom wall by the run of both, and the held
/// `Lateral([leg])`, which stops resolving, is reported `Took::Run`
/// while the leg is still drawn. Over four radii and scales on one
/// loop, either loop of two, a loop authored clockwise, and a revolve
/// whose bottom band and meridians the run in joins. A door that reads
/// only which pieces are drawn reports nothing for the leg's wall.
#[test]
fn a_fillet_inserted_after_a_kept_leg_reports_the_legs_wall() {
    type Case = (
        String,
        Through,
        Vec<LoopEntry<Formula>>,
        Vec<LoopEntry<Formula>>,
        Box<KeepMap>,
    );
    let outer = |f| corner_at(f, (-5.0, -5.0), 6.0, 0.5);
    let hole = |f| corner_at(f, (0.0, 0.0), 1.0, 0.5);
    let mut cases: Vec<Case> = [(1.0, 0.5), (1.0, 0.2), (1.0, 0.8), (2.0, 0.5)]
        .into_iter()
        .map(|(s, r)| -> Case {
            (
                format!("insert s={s} r={r}"),
                Through::Extrude,
                vec![corner_at(false, (0.0, 0.0), s, r).into()],
                vec![corner_at(true, (0.0, 0.0), s, r).into()],
                Box::new(|d, p| vec![sharp_to_filleted(&ids_of(d, p)[0])]),
            )
        })
        .collect();
    cases.push((
        "two loops, hole filleted".to_owned(),
        Through::Extrude,
        vec![outer(false).into(), hole(false).into()],
        vec![outer(false).into(), hole(true).into()],
        Box::new(|d, p| {
            let ids = ids_of(d, p);
            vec![as_is(&ids[0]), sharp_to_filleted(&ids[1])]
        }),
    ));
    cases.push((
        "two loops, outer filleted".to_owned(),
        Through::Extrude,
        vec![outer(false).into(), hole(false).into()],
        vec![outer(true).into(), hole(false).into()],
        Box::new(|d, p| {
            let ids = ids_of(d, p);
            vec![sharp_to_filleted(&ids[0]), as_is(&ids[1])]
        }),
    ));
    cases.push((
        "clockwise".to_owned(),
        Through::Extrude,
        vec![corner_cw(false).into()],
        vec![corner_cw(true).into()],
        Box::new(|d, p| vec![sharp_to_filleted(&ids_of(d, p)[0])]),
    ));
    cases.push((
        "revolved about the left side".to_owned(),
        Through::Revolve,
        vec![corner(false).into()],
        vec![corner(true).into()],
        Box::new(|d, p| vec![sharp_to_filleted(&ids_of(d, p)[0])]),
    ));
    for (label, through, old, new, keep) in cases {
        let n = report_through(&label, through, old, new, &*keep);
        assert!(
            n.took.contains(&editor_core::Took::Run),
            "{label}: the leg's wall, its run joined, is reported: {n:?}"
        );
    }
}

/// **An action that breaks a run and joins it again strands nothing**
/// (`MaintenanceNet`): every name the bottom's run and legs can spell is
/// held; a director for the `tangent` between the legs strands the run's
/// wall, rims and the rest the run held, and the `tangent` back strands the
/// legs' walls and the corner's strut, which denoted something only
/// between the two edits. A net judged against the end document alone
/// keeps those; judged against the start too, it keeps none, while the
/// break alone keeps its strands.
#[test]
fn an_action_that_breaks_a_run_and_joins_it_again_strands_nothing() {
    let strands = |rows: &[Maintenance]| {
        rows.iter()
            .filter(|row| {
                matches!(
                    row,
                    Maintenance::Strand { .. }
                        | Maintenance::StrandedSelection { .. }
                        | Maintenance::StrandedAppearance { .. }
                )
            })
            .count()
    };
    let (doc, profile, ext) = extruded("net-run-round-trip", vec![stationed(false).into()]);
    let held = held_candidates(&doc, profile, ext, Through::Extrude);
    let doc = hang(doc, ext, &held);
    let o = ids_of(&doc, profile)[0].clone();
    let broken = set_program(
        &doc,
        profile,
        vec![stationed(true).into()],
        vec![but_the_joint(&o)],
    )
    .expect("a director stands for the `tangent`");
    let b = ids_of(&broken.doc, profile)[0].clone();
    let joined = set_program(
        &broken.doc,
        profile,
        vec![stationed(false).into()],
        vec![but_the_joint(&b)],
    )
    .expect("the `tangent` stands for the director");
    assert!(
        strands(&broken.maintenance) > 0 && strands(&joined.maintenance) > 0,
        "each edit alone strands names: {:?} then {:?}",
        broken.maintenance,
        joined.maintenance
    );
    let mut net = editor_core::MaintenanceNet::new();
    net.push(&broken);
    let alone = net.clone().finish(&doc, &broken.doc);
    assert_eq!(
        strands(&alone),
        strands(&broken.maintenance),
        "the break alone keeps every strand it reported"
    );
    net.push(&joined);
    let both = net.finish(&doc, &joined.doc);
    assert_eq!(
        strands(&both),
        0,
        "the round trip strands nothing: {both:?}"
    );
}

/// [`corner`] authored clockwise: [`corner_at`]'s steps mirrored in the
/// diagonal, so its left side is drawn first and the fillet sits at
/// its top-left corner.
fn corner_cw(filleted: bool) -> LoopProgram<Formula> {
    let LoopProgram::Chain(steps) = corner(filleted) else {
        unreachable!("a corner is a chain")
    };
    let flip = |p: &editor_core::Operand| {
        let [x, y] = p.written_point().expect("a corner writes its points");
        [y.clone(), x.clone()]
    };
    LoopProgram::Chain(
        steps
            .into_iter()
            .map(|step| match step {
                ProgramStep::Start(p) => ProgramStep::Start(flip(&p).into()),
                ProgramStep::At(p) => ProgramStep::At(flip(&p).into()),
                ProgramStep::Toward { dx, dy } => ProgramStep::Toward { dx: dy, dy: dx },
                ProgramStep::LineTo(ProgramTarget::Point(p)) => {
                    ProgramStep::LineTo(ProgramTarget::Point(flip(&p).into()))
                }
                other => other,
            })
            .collect(),
    )
}

/// A unit-high box whose bottom side is two legs, `1` then `2` long,
/// with the second carrying on from the first by `tangent`, or turned off
/// it by a director (`bent`): one bottom wall over a run, or two walls with
/// a corner between them.
fn stationed(bent: bool) -> LoopProgram<Formula> {
    let toward = |dx: f64, dy: f64| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    let mut steps = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        toward(1.0, 0.0),
        ProgramStep::Line(len(1.0)),
    ];
    steps.push(if bent {
        toward(1.0, 0.2)
    } else {
        ProgramStep::Tangent
    });
    steps.extend([
        ProgramStep::Line(len(2.0)),
        toward(0.0, 1.0),
        ProgramStep::Line(len(2.0)),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 2.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    LoopProgram::Chain(steps)
}

/// The keep map between the two [`stationed`] boxes, either way: every
/// step kept but the one at the joint of the bottom's legs, which is the
/// `tangent` in one and the director in the other.
fn but_the_joint(old: &[StepId]) -> Vec<Option<StepId>> {
    old.iter()
        .enumerate()
        .map(|(at, &id)| (at != 3).then_some(id))
        .collect()
}

/// **A reshaping that joins two walls into a run, or breaks a run in
/// two, reports what it took, whole** (DM7): every piece stays drawn,
/// so only the partition's runs and corners move. Breaking the
/// bottom's run (a director for the `tangent` between its legs) takes the
/// run's wall and rims; joining it (the `tangent` back) takes each leg's
/// own wall and rims, `Took::Run`, and the strut and cap vertices at
/// the corner that became a station, `Took::Corner`. The struts a break
/// adds and the corners either keeps are not reported. Through an
/// extrude, and a revolve about the left side, where the bottom's walls
/// are bands, its rims meridians and its strut a latitude rim. (The
/// bottom laid on the axis instead puts a vertex on it or off it by the
/// reshaping's values, which resolution diagnoses and no report says.)
#[test]
fn a_reshaping_that_joins_or_breaks_a_run_reports_it_whole() {
    let keep = |d: &ProfileDoc, p: RecipeNodeId| vec![but_the_joint(&ids_of(d, p)[0])];
    for through in [Through::Extrude, Through::Revolve] {
        let n = report_through(
            &format!("{through:?}: broken"),
            through,
            vec![stationed(false).into()],
            vec![stationed(true).into()],
            &keep,
        );
        assert!(
            n.took.contains(&editor_core::Took::Run)
                && n.took.iter().all(|t| *t == editor_core::Took::Run),
            "{through:?}: a broken run reports its wall and rims, and nothing else: {n:?}"
        );
        let n = report_through(
            &format!("{through:?}: joined"),
            through,
            vec![stationed(true).into()],
            vec![stationed(false).into()],
            &keep,
        );
        for took in [editor_core::Took::Run, editor_core::Took::Corner] {
            assert!(
                n.took.contains(&took),
                "{through:?}: a join reports {took:?}: {n:?}"
            );
        }
    }
}

/// The corner fillet moved to the top-right corner, its incoming leg a
/// `line(rise)` up the right side; `rise = 1.5` puts the run in at a
/// `Zero` fit.
fn fillet_moved(rise: f64) -> (Vec<LoopEntry<Formula>>, Vec<LoopEntry<Formula>>) {
    (
        vec![corner(true).into()],
        vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                ProgramStep::LineTo(ProgramTarget::Point(len2([2.0, 0.0]).into())),
                ProgramStep::Toward {
                    dx: scl(0.0),
                    dy: scl(1.0),
                },
                ProgramStep::Line(len(rise)),
                ProgramStep::Tangent,
                ProgramStep::Fillet(len(0.5)),
                ProgramStep::Toward {
                    dx: scl(-1.0),
                    dy: scl(0.0),
                },
                ProgramStep::At(len2([1.5, 2.0]).into()),
                ProgramStep::Line(len(1.5)),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
    )
}

fn fillet_moved_keep(d: &ProfileDoc, p: RecipeNodeId) -> Vec<Vec<Option<StepId>>> {
    let o = &ids_of(d, p)[0];
    let k = |i: usize| Some(o[i]);
    vec![vec![
        k(0),
        None,
        k(5),
        None,
        k(3),
        k(4),
        None,
        k(6),
        k(7),
        k(9),
    ]]
}

/// **A fillet moved to another corner reports exactly what it takes**,
/// whether its moved run in fits `Zero` (rise 1.5) or `Positive` (rise
/// 1.0). Before the move the bottom wall is the run of the dropped leg
/// and the fillet's run in, so its name rests on a dropped step and is
/// reported. The run in's own name never resolved, and the moved
/// fillet's structure still draws a run in, so the door, which compares
/// structure, does not report it: a door that read which pieces the
/// values draw reported `Lateral([run in])` at rise 1.5, a name that
/// never resolved.
#[test]
fn a_fillet_moved_off_a_corner_reports_exactly_what_it_takes() {
    for rise in [1.5, 1.0] {
        let (old, new) = fillet_moved(rise);
        let n = report_matches_resolution(
            &format!("fillet moved, rise {rise}"),
            old,
            new,
            &fillet_moved_keep,
        );
        assert!(
            n.reported > 0,
            "rise {rise}: the dropped leg's wall is reported: {n:?}"
        );
    }
}

/// **A reshaping reports exactly the held names whose referent it
/// takes**, measured against resolution rather than against the
/// door's own reading ([`report_matches_resolution`]), over the
/// reshapings that move what is drawn: the fillet dropped before a
/// kept leg at several radii and scales; one inserted off the director
/// with the bottom leg dropped, whose run in replaces it and which
/// trims the kept right leg; value-only rewrites through and out of a `Zero` fit; a two-loop profile's loops swapped; a split
/// hole's count up and down; a run's midpoint moved; and the identity.
/// Inserting a fillet after a kept leg is its own row
/// ([`a_fillet_inserted_after_a_kept_leg_reports_the_legs_wall`]);
/// moving one to another corner is its own row
/// ([`a_fillet_moved_off_a_corner_reports_exactly_what_it_takes`]).
/// The rows that leave a kept piece undrawn must report it, so a door
/// that reported only dropped steps is red here.
#[test]
fn a_reshaping_reports_exactly_the_held_names_whose_referent_it_takes() {
    let mut counts = Vec::new();
    let mut row = |label: &str,
                   old: Vec<LoopEntry<Formula>>,
                   new: Vec<LoopEntry<Formula>>,
                   keep: &KeepMap| {
        counts.push((
            label.to_owned(),
            report_matches_resolution(label, old, new, keep),
        ));
    };
    for (s, r) in [(1.0, 0.5), (1.0, 0.2), (1.0, 0.8), (2.0, 0.5)] {
        row(
            &format!("remove s={s} r={r}"),
            vec![corner_at(true, (0.0, 0.0), s, r).into()],
            vec![corner_at(false, (0.0, 0.0), s, r).into()],
            &|d, p| vec![filleted_to_sharp(&ids_of(d, p)[0])],
        );
    }
    for (a, b) in [
        (0.3, 2.0),
        (2.0, 0.3),
        (0.3, 0.5),
        (0.5, 1.0),
        (1.0, 2.0),
        (1.9, 2.0),
        (2.0, 1.9),
    ] {
        row(
            &format!("value {a}->{b}"),
            vec![filleted_square(a).into()],
            vec![filleted_square(b).into()],
            &keep_all,
        );
    }
    let outer = |f| corner_at(f, (-5.0, -5.0), 6.0, 0.5);
    let hole = |f| corner_at(f, (0.0, 0.0), 1.0, 0.5);
    row(
        "two loops swapped",
        vec![outer(false).into(), hole(false).into()],
        vec![hole(false).into(), outer(false).into()],
        &|d, p| {
            let ids = ids_of(d, p);
            vec![as_is(&ids[1]), as_is(&ids[0])]
        },
    );
    let split = |n: u32| LoopProgram::CircleSplit {
        centre: [len(0.0), len(0.0)].into(),
        radius: len(1.0),
        n,
        phase: Formula::zero(Dimension::Angle),
    };
    row(
        "split 4->3",
        vec![outer(false).into(), split(4).into()],
        vec![outer(false).into(), split(3).into()],
        &keep_all,
    );
    row(
        "split 3->4",
        vec![outer(false).into(), split(3).into()],
        vec![outer(false).into(), split(4).into()],
        &keep_all,
    );
    let bent = |y: f64| {
        LoopProgram::Chain(vec![
            ProgramStep::Start(len2([0.0, 0.0]).into()),
            ProgramStep::LineTo(ProgramTarget::Point(len2([1.0, y]).into())),
            ProgramStep::LineTo(ProgramTarget::Point(len2([2.0, 0.0]).into())),
            ProgramStep::LineTo(ProgramTarget::Point(len2([2.0, 2.0]).into())),
            ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 2.0]).into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ])
    };
    row(
        "bent moved",
        vec![bent(-0.3).into()],
        vec![bent(-0.6).into()],
        &keep_all,
    );
    row(
        "identity",
        vec![corner(true).into()],
        vec![corner(true).into()],
        &keep_all,
    );
    // The fillet inserted where the bottom leg is dropped: its run in is
    // the whole bottom side, and the kept right leg, trimmed, keeps its
    // name. No kept piece's wall joins a run.
    let toward = |dx: f64, dy: f64| ProgramStep::Toward {
        dx: scl(dx),
        dy: scl(dy),
    };
    row(
        "insert off the director, the bottom leg dropped",
        vec![corner(false).into()],
        vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                toward(1.0, 0.0),
                ProgramStep::Fillet(len(0.5)),
                toward(0.0, 1.0),
                ProgramStep::At(len2([2.0, 0.5]).into()),
                ProgramStep::Line(len(1.5)),
                ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 2.0]).into())),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        &|d, p| {
            let o = &ids_of(d, p)[0];
            let k = |i: usize| Some(o[i]);
            vec![vec![k(0), k(1), None, k(3), None, k(4), k(5), k(6)]]
        },
    );
    let counted = |label: &str| {
        counts
            .iter()
            .find(|(l, _)| l == label)
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| panic!("row {label} ran"))
    };
    // A kept piece the new structure cannot draw is reported on this
    // row, so a door blind to undrawn kept pieces cannot pass by
    // reporting nothing.
    assert!(
        counted("split 4->3").reported > 0,
        "split 4->3: the reshaping reports a kept piece its structure stops drawing"
    );
    // These rows' new values leave a run undrawn, a `Zero` fit: a held
    // name goes `Vanished` and is not reported, so a door that read
    // the values cannot pass here.
    for label in ["value 0.3->2", "value 1->2"] {
        let n = counted(label);
        assert_eq!(n.reported, 0, "{label}: a value reports nothing");
        assert!(
            n.by_value > 0,
            "{label}: a held name is left undrawn by the value: {n:?}"
        );
    }
}

// ---------------------------------------------------------------- //
// Every sweep of a profile names by its pieces
// ---------------------------------------------------------------- //

/// **Two sweeps of one profile name a wall by the same piece**, each
/// under its own node, and both keep it across a jump that swaps the
/// outer loop.
#[test]
fn both_sweeps_of_a_profile_name_by_its_pieces() {
    let doc = declared("value-two-sweeps", "p", 0.15);
    let radius = Formula::mul(param_len("p"), scl(2.0)).unwrap();
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(square_steps()).into(),
                LoopProgram::Circle {
                    centre: [len(1.0), len(1.0)].into(),
                    radius,
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, a) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, b) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let piece = fixture::piece(&doc, profile, 0, 2);
    assert_eq!(
        wall_of(&doc, a, 0, 2),
        fname(a, RoleSeg::Lateral(piece.clone().into()))
    );
    assert_eq!(
        wall_of(&doc, b, 0, 2),
        fname(b, RoleSeg::Lateral(piece.clone().into()))
    );
    let applied = set_value(&doc, "p", 0.75);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new()
    );
    for ext in [a, b] {
        let side = corners_of(
            &applied.doc,
            ext,
            &fname(ext, RoleSeg::Lateral(piece.clone().into())),
        );
        assert!(
            has_corner3(&side, (2.0, 2.0, 0.0)) && has_corner3(&side, (0.0, 2.0, 0.0)),
            "{side:?}"
        );
    }
}

/// Two squares, the second a unit up the first's own z, lofted;
/// `(doc, sec0, sec1, loft)`.
fn lofted(
    label: &str,
    lower: LoopProgram<Formula>,
    upper: LoopProgram<Formula>,
) -> (ProfileDoc, [RecipeNodeId; 3]) {
    let doc = ProfileDoc::empty_derived(label, tol());
    let (doc, sec0) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![lower.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, sec1) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![upper.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, loft) = insert(
        doc,
        Node::Loft {
            first: sec0.into(),
            then: vec![editor_core::LoftSection {
                id: None,
                profile: sec1.into(),
                station: vec![editor_core::StationMove::Slide {
                    along: editor_core::Axis3::Z,
                    by: len(1.0),
                }],
            }],
            matching: editor_core::LoftMatch::InOrder,
            v_degree: Formula::count(1),
            first_id: None,
        },
    );
    (doc, [sec0, sec1, loft])
}

fn square_of(s: f64) -> LoopProgram<Formula> {
    LoopProgram::polygon([
        (0.0, 0.0),
        (2.0 * s, 0.0),
        (2.0 * s, 2.0 * s),
        (0.0, 2.0 * s),
    ])
    .unwrap()
}

/// A loft wall at canonical segment `k`, spelled by each section's
/// piece there.
fn loft_wall(
    doc: &ProfileDoc,
    loft: RecipeNodeId,
    secs: [RecipeNodeId; 2],
    k: usize,
) -> StableName {
    fname(
        loft,
        RoleSeg::LoftWall(
            secs.iter()
                .zip(fixture::section_ids(doc, loft))
                .map(|(&s, sid)| (sid, LoftRim::Side(fixture::piece(doc, s, 0, k))))
                .collect(),
        ),
    )
}

/// A loft seam at canonical vertex `k`, spelled by each section's
/// vertex there.
fn loft_seam(
    doc: &ProfileDoc,
    loft: RecipeNodeId,
    secs: [RecipeNodeId; 2],
    k: usize,
) -> StableName {
    fixture::ename(
        loft,
        RoleSeg::LoftSeam(
            secs.iter()
                .zip(fixture::section_ids(doc, loft))
                .map(|(&s, sid)| (sid, fixture::vpiece(doc, s, 0, k)))
                .collect(),
        ),
    )
}

/// **A loft names a wall by the pieces its skin paired, one per
/// section, and a seam by the vertices it paired**; its caps' rims are
/// each end section's own pieces.
#[test]
fn a_loft_names_its_walls_and_seams_by_every_sections_piece() {
    let (doc, [sec0, sec1, loft]) = lofted("loft-pieces", square_of(1.0), square_of(1.5));
    let ev = fixture::run(&doc, &EvalOptions::default());
    let t = table(&ev, loft);
    for k in 0..4 {
        let _ = fixture::face_of(t, "loft wall", &loft_wall(&doc, loft, [sec0, sec1], k));
        let seam = loft_seam(&doc, loft, [sec0, sec1], k);
        let _ = edge_of(t, "loft seam", &seam);
        let bottom = fixture::rim_edge(loft, CapEnd::Start, fixture::piece(&doc, sec0, 0, k));
        let top = fixture::rim_edge(loft, CapEnd::End, fixture::piece(&doc, sec1, 0, k));
        let _ = edge_of(t, "bottom rim", &bottom);
        let _ = edge_of(t, "top rim", &top);
    }
}

/// **A reshaping of a later section that keeps the pairing moves no
/// loft name; one that changes the pairing makes the old wall vanish.**
/// Each section gets a leg inserted — the lower before its wall 1, the
/// upper before its wall 2 — every old step kept, so both still skin
/// with five walls each. Wall 0 pairs the same two pieces and keeps its
/// name; the old wall 1 paired the lower's leg to `(2, 2)` with the
/// upper's leg to `(3, 3)`, which the skin now puts at different
/// positions, so no wall pairs them and the old wall's name (a paint
/// key here: a loft's walls are not planar carriers a shell could
/// stand on) denotes nothing rather than following `k` to the new
/// pairing.
#[test]
fn a_loft_wall_whose_pairing_changes_vanishes() {
    let (doc, [sec0, sec1, loft]) = lofted("loft-pairing", square_of(1.0), square_of(1.5));
    let kept = loft_wall(&doc, loft, [sec0, sec1], 0);
    let moved = loft_wall(&doc, loft, [sec0, sec1], 1);
    let doc = paint(&paint(&doc, &kept), &moved);
    let leg_at = |s: f64, at: usize, pt: (f64, f64)| {
        let mut v = vec![
            (0.0, 0.0),
            (2.0 * s, 0.0),
            (2.0 * s, 2.0 * s),
            (0.0, 2.0 * s),
        ];
        v.insert(at, pt);
        LoopProgram::polygon(v).unwrap()
    };
    let mut ids0 = keep_all(&doc, sec0);
    ids0[0].insert(2, None);
    let doc = accepted(&doc, sec0, vec![leg_at(1.0, 2, (3.0, 1.0)).into()], ids0).doc;
    let mut ids1 = keep_all(&doc, sec1);
    ids1[0].insert(3, None);
    let applied = accepted(&doc, sec1, vec![leg_at(1.5, 3, (1.5, 4.0)).into()], ids1);
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance),
        Vec::new(),
        "no step was dropped"
    );
    let ev = fixture::run(&applied.doc, &EvalOptions::default());
    assert!(ev.value(loft).is_some(), "{:?}", corpus::failures(&ev));
    assert!(
        crate::fixture::painted(&applied.doc, &kept).is_some()
            && crate::fixture::painted(&applied.doc, &moved).is_some(),
        "both painted names keep their spelling"
    );
    let table = ev.table_at(loft).expect("the loft evaluates");
    assert!(table.lookup(&kept).is_some(), "wall 0 pairs what it paired");
    assert!(
        table.lookup(&moved).is_none(),
        "no wall pairs the old wall 1's pieces, so its name denotes nothing"
    );
}

/// Every name a two-section loft of squares mints that spells a piece
/// of `sec1`, grouped by the canonical segment `k` whose piece it
/// spells: the wall, the seam at the vertex that piece starts at, and
/// the top rim.
fn upper_section_names(
    doc: &ProfileDoc,
    [sec0, sec1, loft]: [RecipeNodeId; 3],
) -> Vec<[StableName; 3]> {
    (0..4)
        .map(|k| {
            [
                loft_wall(doc, loft, [sec0, sec1], k),
                loft_seam(doc, loft, [sec0, sec1], k),
                fixture::rim_edge(loft, CapEnd::End, fixture::piece(doc, sec1, 0, k)),
            ]
        })
        .collect()
}

/// **A loft's names follow every section's steps, the later ones
/// included.** A wall or seam is one locator per section, so a
/// `SetProgram` on the upper section moves a name exactly where it
/// moves that section's locator: reshaping it with every step kept
/// moves none, and the loft re-skins with every name live; dropping a
/// step strands exactly the names spelling it, each reported DM7, and
/// those alone denote nothing afterwards. The dropped step is stated
/// as new, so the section still draws four segments and the loft still
/// skins.
///
/// The walls are carried as paint keys and the edges in a blend's
/// selection, so both DM7 arms are read: the store's and the payload's.
#[test]
fn a_later_sections_reshaping_moves_a_loft_name_only_where_it_drops_a_step() {
    let (doc, secs) = lofted("loft-later-section", square_of(1.0), square_of(1.5));
    let [_, sec1, loft] = secs;
    let names = upper_section_names(&doc, secs);
    let doc = names.iter().fold(doc, |d, [wall, _, _]| paint(&d, wall));
    let edges = names
        .iter()
        .flat_map(|[_, seam, rim]| [seam.clone(), rim.clone()]);
    let (doc, blend) = insert(doc, Node::fillet(loft, len(0.05), edges.collect()));
    let report = |n: &StableName, after: &ProfileDoc| {
        if n.kind == EntityKind::Face {
            Maintenance::StrandedAppearance {
                body: doc.spoken_var(crate::fixture::painted_in(&doc, n)),
                name: doc.spoken_name(n).steps_respoken(after),
                took: editor_core::Took::Step,
            }
        } else {
            fixture::selection_strand(
                &doc,
                blend,
                doc.spoken_name(n).steps_respoken(after),
                editor_core::Took::Step,
            )
        }
    };
    let live = |doc: &ProfileDoc| {
        let ev = fixture::run(doc, &EvalOptions::default());
        let table = ev
            .table_at(loft)
            .unwrap_or_else(|| panic!("the loft evaluates: {:?}", corpus::failures(&ev)))
            .clone();
        move |n: &StableName| table.lookup(n).is_some()
    };

    // Every step kept, every point moved: no name moves.
    let kept = accepted(
        &doc,
        sec1,
        vec![square_of(1.25).into()],
        keep_all(&doc, sec1),
    );
    assert_eq!(
        crate::fixture::without_anonymous(&kept.maintenance),
        Vec::new(),
        "no step was dropped"
    );
    let is_live = live(&kept.doc);
    for n in names.iter().flatten() {
        assert!(is_live(n), "{n:?} still denotes its entity");
    }

    // The step drawing the upper section's segment 1 dropped.
    let dropped = match fixture::piece(&doc, sec1, 0, 1) {
        ProfileEdgeRef::Piece { step, .. } | ProfileEdgeRef::Edge { step, .. } => step,
        other => panic!("a polygon's segment is a step's piece: {other:?}"),
    };
    let mut ids = keep_all(&doc, sec1);
    let at = ids[0]
        .iter()
        .position(|id| *id == Some(dropped))
        .expect("the section holds the step");
    ids[0][at] = None;
    let applied = accepted(&doc, sec1, vec![square_of(1.5).into()], ids);
    let is_live = live(&applied.doc);
    for (k, group) in names.iter().enumerate() {
        for n in group {
            let reported = crate::fixture::without_anonymous(&applied.maintenance)
                .contains(&report(n, &applied.doc));
            assert_eq!(
                reported,
                k == 1,
                "{n:?} is reported exactly when it spells the step"
            );
            assert_eq!(
                is_live(n),
                k != 1,
                "{n:?} denotes nothing exactly when stranded"
            );
        }
    }
    assert_eq!(
        crate::fixture::without_anonymous(&applied.maintenance).len(),
        3,
        "{:?}",
        crate::fixture::without_anonymous(&applied.maintenance)
    );
}

/// The extrude's refusal and the profile's value under `doc`: the
/// profile evaluates to no loops, and the extrude of it refuses
/// `EmptyProfile` at its own door.
fn the_empty_region_and_its_extrude(
    doc: &ProfileDoc,
    profile: RecipeNodeId,
    extrude: RecipeNodeId,
    what: &str,
) {
    let ev = fixture::run(doc, &EvalOptions::default());
    assert!(
        matches!(
            ev.value(profile).map(|v| &v.payload),
            Some(editor_core::ValuePayload::Profile(p)) if p.validated.regions().is_empty()
        ),
        "{what}: the profile evaluates to no loops: {:?}",
        ev.node_error(profile)
    );
    let refused = ev.node_error(extrude).map(|e| &e.kind);
    assert!(
        matches!(
            refused,
            Some(NodeErrorKind::Extrude(sweep::ExtrudeError::EmptyProfile))
        ),
        "{what}: the extrude refuses at its own door: {refused:?}"
    );
    let words = ev.node_error(extrude).map(|e| e.kind.to_string());
    assert!(
        words
            .as_deref()
            .is_some_and(|w| w.contains("profile has no loops — nothing to sweep")),
        "{what}: in EmptyProfile's words: {words:?}"
    );
}

/// **A profile with no loops is a document state**: inserted, and
/// reached by a `SetProgram` that drops every loop, it is admitted and
/// evaluates to the empty region; what sweeps it refuses at its own
/// door; and a log holding both saves, loads and replays identically.
#[test]
fn a_profile_with_no_loops_is_admitted_evaluates_and_round_trips() {
    let empty = ProfileDoc::empty_derived("no-loops", tol());
    let inserted = DocEdit::InsertNode {
        node: Box::new(Node::Profile(ProfileProgram {
            loops: Vec::new(),
            ids: Vec::new(),
            on: None,
        })),
        fresh: Vec::new(),
    };
    let (doc, bare) = insert(
        empty.clone(),
        Node::Profile(ProfileProgram {
            loops: Vec::new(),
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, bare_extrude) = insert(
        doc,
        Node::Extrude {
            profile: bare.into(),
            distance: len(ROD_L),
            slide: editor_core::straight(),
        },
    );
    the_empty_region_and_its_extrude(&doc, bare, bare_extrude, "inserted");

    // The rod, emptied by `SetProgram`.
    let (doc, rod_profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![rod_loop(false).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, rod_extrude) = insert(
        doc,
        Node::Extrude {
            profile: rod_profile.into(),
            distance: len(ROD_L),
            slide: editor_core::straight(),
        },
    );
    let emptied = DocEdit::SetProgram {
        node: rod_profile,
        loops: Vec::new(),
        ids: Vec::new(),
        fresh: Vec::new(),
    };
    let doc = apply(&doc, &emptied, tol())
        .expect("a SetProgram that drops every loop is admitted")
        .doc;
    assert!(ids_of(&doc, rod_profile).is_empty(), "no loop, no ids");
    the_empty_region_and_its_extrude(&doc, rod_profile, rod_extrude, "emptied");

    // The same document as a log: it replays, and the document saves
    // and loads.
    let log = vec![
        inserted,
        DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: bare.into(),
                distance: len(ROD_L),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
        DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![rod_loop(false).into()],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: rod_profile.into(),
                distance: len(ROD_L),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
        emptied,
    ];
    let replayed = ProfileDoc::replay(empty.id(), &log, tol()).expect("replays");
    assert!(
        replayed.bit_eq(&doc),
        "the log replays to the applied document"
    );
    let text = save(&doc, tol()).expect("saves");
    let loaded = load(&text, tol()).expect("loads");
    assert!(
        loaded.bit_eq(&doc),
        "the loaded document is the applied one"
    );
    the_empty_region_and_its_extrude(&loaded, bare, bare_extrude, "loaded, inserted");
    the_empty_region_and_its_extrude(&loaded, rod_profile, rod_extrude, "loaded, emptied");
}

/// **A program of no loops carries every id it has**, minted or not:
/// it has no step to carry one. So it names no piece rather than
/// refusing `Unminted`, which a program of loops with no id list still
/// does; and the insert door mints it (the row above inserts one).
#[test]
fn a_program_of_no_loops_carries_its_ids_and_names_no_piece() {
    let stored = |doc: &ProfileDoc, node: RecipeNodeId| match doc.node(node) {
        Some(Node::Profile(p)) => p.clone(),
        other => panic!("node {} is a profile: {other:?}", node.0),
    };
    let r = rod("no-loops-pieces", &[]);
    let (doc, bare) = insert(
        r.doc,
        Node::Profile(ProfileProgram {
            loops: Vec::new(),
            ids: Vec::new(),
            on: None,
        }),
    );
    let env = doc.var_env::<f64>();
    let empty = stored(&doc, bare);
    assert!(empty.carries_step_ids(), "no loops, no step without an id");
    let pieces = empty.pieces(&env, tol()).expect("no loops names no piece");
    assert!(
        pieces.edges.is_empty() && pieces.vertices.is_empty(),
        "{pieces:?}"
    );
    let mut unminted = stored(&doc, r.profile);
    unminted.ids.clear();
    assert!(!unminted.carries_step_ids(), "loops with no id list");
    assert!(
        matches!(
            unminted.pieces(&env, tol()),
            Err(editor_core::ProgramRefusal::Unminted)
        ),
        "a program of loops with no id list is unminted"
    );
}
