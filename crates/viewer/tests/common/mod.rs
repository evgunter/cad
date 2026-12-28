//! Fixtures shared by this crate's suites, **derived from the scene
//! they test** rather than restated beside it.
//!
//! Why this file exists: the plate's dimensions were hand-copied into
//! three suites, so changing `scene::plate_with_hole` would have left
//! two of them testing a box the scene no longer has — green, and
//! measuring nothing. `viewer::scene` exports the plate's identity
//! (`PLATE_EXTENT`, `PLATE_HOLE_RADIUS`) and the plate fixtures here
//! are functions of it, so they cannot drift from the subject.
//!
//! **Whether a helper here carries an oracle is a question about that
//! helper, not about what kind of file reads it**, and it is asked one
//! helper at a time: a blanket sentence over this module is false for
//! whatever is added to it next. Some of what lives here plainly does
//! carry one — the plate helpers are functions of `PLATE_EXTENT`, so a
//! row reading one measures the scene against its own constants;
//! `framed` IS a call to `Camera::framing`; `near` fixes the tolerance
//! a comparison passes at. Others are spelling and nothing more. Three
//! whose signatures do not show it say so in their own docs instead —
//! `near`'s chosen bound, `body_volume`'s choice of WHICH document it
//! reads, and `gallery_ring_at`'s note of the row that checks its work.
//! A suite that keeps its own code instead of sharing says why in its
//! own header.

#![allow(dead_code)] // one instance per binary; no single consumer uses all of it
#![allow(unreachable_pub)]
// why: root Cargo.toml, the `unreachable_pub` stanza
// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

/// The GUI-4 assembly fixture (a gallery-shaped workspace on disk).
pub mod asm;

/// The corpus pick suites' walk: their landings, their single-level
/// reference and their two aims.
pub mod corpus_pick;

/// What a press acts on in a driven window, and which of it is cut.
#[cfg(feature = "app")]
pub mod pressed;

/// Where a drawn copy stands, and what it draws.
pub mod drawn;

use bvh::Aabb;
use pncad::document::{SolvedPoses, solve_document};
use pncad::geom_core::Point3;
use viewer::camera::Camera;

/// **The box named `label` as the graph strip paints it**, which is
/// under a clip that starts right below the strip's header; `None` when
/// no part of it is on screen.
#[cfg(feature = "app")]
pub fn box_in_strip<'d>(
    d: &'d viewer::app::drive::Driver,
    label: &str,
) -> Option<&'d viewer::app::drive::Landed> {
    let header = d.find("Find a node", 0).expect("the strip's header").y;
    d.screen().iter().find(|landed| {
        let under = landed.clip.top() - header;
        landed.text == label && (0.0..20.0).contains(&under) && landed.visible().is_some()
    })
}

/// **The placements of `doc` solved under `session`'s own seam** —
/// each mated part resolved through the session's resolver the way its
/// landed evaluation resolved it (`DocSession::eval_options`), through
/// the kernel's public door. `doc` is the session's landed document, or
/// one derived from it that resolves against the same directory.
pub fn solve(session: &DocSession, doc: &Doc<ProfileProgram>, tol: Tol) -> SolvedPoses {
    solve_document(
        doc,
        &session.eval_options(),
        &pncad::document::CancelToken::new(),
        tol,
    )
}
use viewer::scene::{PLATE_EXTENT, PLATE_HOLE_RADIUS};

/// The spike plate's bounding box, from the scene's own dimensions.
pub fn plate_bounds() -> Aabb {
    let [width, depth, thickness] = PLATE_EXTENT;
    Aabb {
        min_x: 0.0,
        min_y: 0.0,
        min_z: 0.0,
        max_x: width,
        max_y: depth,
        max_z: thickness,
    }
}

/// The plate's nominal solid volume: the block, less the through hole.
pub fn plate_volume() -> f64 {
    let [width, depth, thickness] = PLATE_EXTENT;
    width * depth * thickness
        - std::f64::consts::PI * PLATE_HOLE_RADIUS * PLATE_HOLE_RADIUS * thickness
}

/// The default framing on the plate at `aspect`.
///
/// This IS a call to `Camera::framing`, so a row whose subject is that
/// door cannot take its camera from here and still be checking it.
pub fn framed(aspect: f64) -> Camera {
    Camera::framing(Some(plate_bounds()), aspect).expect("the plate frames")
}

/// The eight corners of a box.
pub fn corners(b: &Aabb) -> Vec<Point3<f64>> {
    let mut out = Vec::new();
    for x in [b.min_x, b.max_x] {
        for y in [b.min_y, b.max_y] {
            for z in [b.min_z, b.max_z] {
                out.push(Point3::new(x, y, z));
            }
        }
    }
    out
}

// --- document fixtures for the panel suites ------------------------
//
// Authored through the ordinary document doors, in the order a user
// would: variables before the expressions that read them, nodes
// before the nodes that consume them. A fixture that reached past
// `apply` would be testing a document the edit vocabulary cannot
// produce.

use pncad::document::{
    Dimension, Doc, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram, RecipeNodeId,
    VarName,
};
use pncad::geom_core::Tol;
use viewer::props::Notation;

// The literal, edit, frame, rectangle and δ doors are `viewer`'s own
// `test_support` (its `test-support` feature, on for these suites through
// the crate's self dev-dependency), so the crate's unit-test modules and
// these suites read ONE definition. A suite says `common::len` as before.
pub use viewer::test_support::*;

/// **The witnessed band a placement axis is decided under** — what
/// `pncad::document::rotate_then_translate` asks the direction door with. Rows
/// whose axis is a literal pass this and unwrap; a row whose SUBJECT
/// is the axis decision reads the refusal instead.
pub fn band() -> pncad::geom_core::Band {
    pncad::geom_core::Band::linear(Tol::witness()).expect("the witnessed band")
}

/// One loop of steps at plain numbers lowered CANONICALLY — what a
/// suite means when it authors a loop without a word about notation.
///
/// The suites that DO care which unit a literal remembers say so by
/// naming the notation (`sketch::path_program` with one of its own),
/// which is the point of the units riding the lowering rather than
/// the op.
pub fn shape(steps: &[pncad::profile::Step<f64>]) -> LoopProgram<Formula> {
    viewer::sketch::path_program(steps, Notation::CANONICAL, &|_, _| None).expect("finite steps")
}

/// A circle of `radius` on `centre`, as [`shape`] lowers it.
pub fn circle_at(centre: [f64; 2], radius: f64) -> LoopProgram<Formula> {
    shape(&[pncad::profile::Step::Circle {
        centre: pncad::geom_core::Point2::from_array(centre),
        radius,
    }])
}

/// A circle split into one arc, as [`shape`] lowers it: its written
/// count is wrong at every value, so it is the edit door's to refuse.
pub fn one_arc_circle() -> LoopProgram<Formula> {
    shape(&[pncad::profile::Step::CircleSplit {
        centre: pncad::geom_core::Point2::origin(),
        radius: 0.01,
        n: 1,
        phase: 0.0,
    }])
}

/// A `width` by `height` rectangle on `centre`, as [`shape`] lowers it.
pub fn rectangle_at(centre: [f64; 2], width: f64, height: f64) -> LoopProgram<Formula> {
    shape(&[pncad::profile::Step::Rectangle {
        centre: pncad::geom_core::Point2::from_array(centre),
        width,
        height,
    }])
}

/// The name of the parametric fixture's driving variable.
pub fn thickness_param() -> VarName {
    VarName::from_static("thickness")
}

/// The variable `doc` names `name` — the id every variable-keyed op
/// and row addresses it by.
pub fn var_of(doc: &Doc<ProfileProgram>, name: &str) -> pncad::document::VarId {
    doc.var_named(name)
        .unwrap_or_else(|| panic!("the document names a variable {name}"))
}

/// The parametric fixture's driving variable, by its id in `doc`.
pub fn thickness_var(doc: &Doc<ProfileProgram>) -> pncad::document::VarId {
    var_of(doc, thickness_param().as_str())
}

/// A document whose extrude distance is DRIVEN by a document
/// variable — the expression-driven-dimension fixture.
///
/// The extrude is placed. Answers the document, the profile node and
/// the extrude node.
pub fn parametric_plate(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui3-parametric", tol);
    let (doc, _) = edited(
        &doc,
        DocEdit::DeclareVar {
            name: thickness_param(),
            def: pncad::document::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.008)),
        },
        tol,
    );
    let (doc, profile) = square_profile(&doc, 0.04, tol);
    let (doc, extrude) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            // `thickness / 2` — a composed expression over a
            // variable, which is the shape the refusal affordance
            // exists for.
            distance: Formula::div(
                Formula::named(thickness_param(), Dimension::Length),
                scl(2.0),
            )
            .expect("length / scalar is a length"),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, _) = placed(&doc, extrude, tol);
    (doc, profile, extrude)
}

/// A document that FAILS at one node and poisons its descendant.
///
/// The failure is a division by a zero literal in the extrude's
/// distance — an expression that is well-dimensioned at the edit door
/// and non-finite at evaluation, which is exactly the shape GQ2's
/// per-node result exists to report. A placement of it is pinned in the
/// world. Answers the document, the failing extrude and the poisoned
/// placement.
pub fn broken_document(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui3-broken", tol);
    let (doc, profile) = square_profile(&doc, 0.04, tol);
    let (doc, extrude) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: Formula::div(len(0.008), scl(0.0)).expect("length / scalar is a length"),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, moved) = inserted(
        &doc,
        Node::place(
            pncad::document::BodyRead::plain(pncad::document::Operand::from(extrude)),
            pncad::document::Operand::Var(pncad::document::VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    let at = editor_core::test_support::shift([0.01, 0.0, 0.0]);
    let doc = pin(
        &doc,
        moved,
        &at,
        &pncad::document::EvalOptions::default(),
        tol,
    );
    (crate::fixture::assemble_world_copies(doc), extrude, moved)
}

/// **`doc` with `body` placed in the world at `at`** — a placement of
/// it, pinned there over its geometry ([`pin`]) — answering the
/// document and the placement: a copy of `body` standing translated by
/// `at` from where its body stands.
pub fn placed_at(
    doc: &Doc<ProfileProgram>,
    body: RecipeNodeId,
    at: [f64; 3],
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, placement) = inserted(
        doc,
        Node::place(
            pncad::document::BodyRead::plain(pncad::document::Operand::from(body)),
            pncad::document::Operand::Var(pncad::document::VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    let pose = editor_core::test_support::shift(at);
    let doc = pin(
        &doc,
        placement,
        &pose,
        &pncad::document::EvalOptions::default(),
        tol,
    );
    (crate::fixture::assemble_world_copies(doc), placement)
}

/// The gallery ring document as `demo-tour gallery` saved it (the
/// exporter round trip with the dialog and the window taken out).
///
/// It is version-stamped in its name, as `pncad`'s own fixture is: a
/// schema break makes this file unreadable, and the fix is to
/// regenerate it from `demo-tour gallery` and rename, never to teach
/// the loader about an old shape.
///
/// Regenerated for the identity bundle (FORK-REST): the tour stands its
/// ring by `stand`, which writes no mate and the constant `0` on the
/// three slides and three spins, where it wrote an `Axis` mate to the
/// world's x axis turned by the revolve's heading and slid by its axis
/// numbers. The ring's placement holds six values and no mate, so its
/// ids from the placement on moved; the profile and the revolve did
/// not.
///
/// Regenerated for values on the target space's axes (D′2): a spin
/// value names its axis (`spin`, where it was `spin_about`), and the
/// tour's variables now record the display units it authors them in.
/// The placement's id, its constraints' and the copy's moved with the
/// content key; no number moved.
pub const GALLERY_RING: &str = include_str!("../gallery_ring.pncad");

/// **ε is a run parameter, and a saved document records the one it was
/// decided at** — "one process, one ε", which `load` enforces by
/// refusing a file whose recorded ε is not the process's
/// (`PersistError::ToleranceConflict`). The CI matrix sweeps ε, so a
/// committed document fixture is loadable at exactly one of its
/// points and refuses at the others.
///
/// So the fixture is re-stamped with THIS run's ε before it is opened,
/// by the one re-stamp every suite shares
/// (`editor_core::test_support::restamped_at`), whose new ε line comes
/// from `save` itself.
///
/// **What this function does NOT do is check its own work.** The real
/// claim (a re-stamped fixture is byte-for-byte what the exporter
/// writes at this ε) is measured by `doc_io`'s
/// `the_restamped_fixture_is_what_the_serializer_writes_at_this_eps`,
/// which puts the bytes back through `save` rather than through this
/// function's own arithmetic.
pub fn gallery_ring_at(tol: Tol) -> String {
    editor_core::test_support::restamped_at(GALLERY_RING, tol)
}

// --- session helpers for the op-vocabulary suites -------------------
//
// One home for the helpers every `DocSession`-driving suite wants:
// each is a statement about the session contract (one op, one
// committed insert; a node's value is one body), not about any one
// suite's geometry, so a per-suite copy could only drift.

use viewer::session::{DocSession, FaceSelection, SessionOp};

/// **The Boolean tool's commit of `spec`**: the op it offers, carrying
/// the placements its control names
/// ([`viewer::session::DocSession::combine_offer`]).
pub fn named(session: &DocSession, spec: viewer::session::BooleanSpec) -> SessionOp {
    session
        .combine_offer(&spec)
        .op
        .unwrap_or_else(|refusal| panic!("the combine is offered: {refusal}"))
}

/// **The nodes the `⊔` `list` reads, one per entry**, a family that leaves
/// some members out once for each it shows.
pub fn nodes_listed(
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    list: pncad::document::RecipeNodeId,
) -> Vec<pncad::document::RecipeNodeId> {
    let entries = viewer::lists::entries(doc, list).into_iter();
    entries
        .flat_map(|entry| {
            let shown = viewer::lists::shows(doc, list, &entry.reads).expect("a body");
            let times = match entry.reads.left_out() {
                [] => 1,
                _ => viewer::world::members_of(doc, shown.node)
                    .map(|members| (0u32..).zip(members))
                    .expect("a family")
                    .filter(|&(body, _)| shown.covers.covers(body))
                    .count(),
            };
            std::iter::repeat_n(shown.node, times)
        })
        .collect()
}

/// **Perform one authoring op and answer the node it made**
/// (`OpOutcome::made`), holding the session's contract on the rest of
/// the action: every other edit inserts what the node is made of or
/// read through (a `new_space()`, the operands a combine places against
/// its first operand's root, a mirror's image, a `⊔` over a family),
/// takes over what read its input (a source, a `⊔` operand, the product
/// slot) or withdraws a copy, writes a bundle, or declares the index a
/// pattern's placement reads and names what its binder yields, or names the
/// count of the pattern that it repeats.
///
/// This is the op vocabulary's door, and it holds the session's
/// contract. [`inserted`] and [`insert_into`] are the document's door
/// instead: they call `apply` with no session, and check only that the
/// edit applies and mints an id — there is no op, so no outcome to hold
/// to that contract. A fixture that means to exercise the chrome's ops
/// reaches for this one.
pub fn session_insert(session: &mut DocSession, op: SessionOp) -> RecipeNodeId {
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    for edit in &outcome.committed {
        assert!(
            matches!(
                edit,
                DocEdit::InsertNode { .. }
                    | DocEdit::SetParam {
                        slot: pncad::document::SlotId::Operand(
                            pncad::document::OperandSlot::Source
                                | pncad::document::OperandSlot::Space
                                | pncad::document::OperandSlot::Member(_)
                                | pncad::document::OperandSlot::Members
                        ),
                        ..
                    }
                    | DocEdit::SetMembers { .. }
                    | DocEdit::SetProduct { .. }
                    | DocEdit::DeleteNode { .. }
                    | DocEdit::DeclareVar { .. }
                    | DocEdit::SetYields { .. }
                    | DocEdit::DefineVar {
                        def: pncad::document::VarDecl::Index { .. },
                        ..
                    }
                    | DocEdit::SetConstraints { .. }
                    | DocEdit::AddConstraint { .. }
                    | DocEdit::RemoveConstraint { .. }
                    | DocEdit::RemoveConstraints { .. }
            ),
            "every other edit makes, reads or takes over: {edit:?}"
        );
    }
    outcome.made.expect("an authoring op made a node")
}

/// **A boss drawn on `face` and extruded `depth` off it**: `chain` drawn
/// on the face's chart (`SessionOp::DrawOnFace`), then extruded
/// (`SessionOp::AddExtrude`), each its own action ([`session_insert`])
/// and neither landed. Answers the profile and the extrude.
pub fn drawn_boss(
    session: &mut DocSession,
    face: FaceSelection,
    chain: pncad::trace::Chain,
    depth: f64,
) -> (RecipeNodeId, RecipeNodeId) {
    let profile = session_insert(
        session,
        SessionOp::DrawOnFace {
            face,
            traced: Vec::new(),
            chains: vec![chain],
        },
    );
    let boss = session_insert(
        session,
        SessionOp::AddExtrude {
            profile,
            distance: len(depth),
        },
    );
    (profile, boss)
}

/// **Add an instance of the part `id` through the session**, pump the
/// seam, and answer the instance node — [`session_insert`] over
/// `SessionOp::AddInstance`, the step every assembly-authoring suite
/// takes before it has anything to mate or pick.
pub fn instance_in(session: &mut DocSession, id: pncad::document::DocumentId) -> RecipeNodeId {
    let node = session_insert(session, SessionOp::AddInstance { id });
    session.pump();
    node
}

/// **Every mate `doc` holds between two copies**: each mate, by its
/// address, in placement order and bundle order within one — the
/// recipe's own mates, without the values.
pub fn mates_in(doc: &Doc<ProfileProgram>) -> Vec<pncad::document::MateRef> {
    doc.placements()
        .into_iter()
        .flat_map(|placement| {
            crate::fixture::bundle(doc, placement)
                .into_iter()
                .filter(|constraint| constraint.mate().is_some())
                .map(move |constraint| pncad::document::MateRef::new(placement, constraint.id))
        })
        .collect()
}

/// **A mate and its values written into `doc`** through the edit door:
/// `placement`'s bundle written whole as `mate` and `values` naming it
/// (`viewer::test_support::mated`) — what the placement editor's op commits,
/// for a row that authors its document before a session opens it.
/// Answers the mate.
pub fn mate_into(
    doc: &mut Doc<ProfileProgram>,
    placement: RecipeNodeId,
    mate: pncad::document::Mate<Formula>,
    values: Vec<(pncad::document::Coord<pncad::document::Operand>, Formula)>,
    tol: Tol,
) -> pncad::document::MateRef {
    let (next, mate) = viewer::test_support::mated(doc, placement, mate, values, tol);
    *doc = next;
    mate
}

/// **Commit a mate through the session**, pump, and answer the mate it
/// added — the op's last committed edit checked to BE an
/// `AddConstraint` (or the bundle written whole over it with the
/// panel's values), and the mate read back by its address, because
/// that address is what the solve keys a fault by (its placement's).
///
/// A row that authors two mates into ONE evaluation does not pump
/// between them, and so takes [`add_mate`] instead.
///
/// # Panics
///
/// If the op refuses, or commits anything but one new mate.
pub fn commit_mate(session: &mut DocSession, op: SessionOp) -> pncad::document::MateRef {
    let mate = add_mate(session, op);
    session.pump();
    mate
}

/// **The space `op`'s mate reads, where its placement is not placed
/// into it**: an `AddMate`'s `to`, or the first mate of a `SetBundle`
/// whose `to` reads another space.
fn mate_elsewhere(
    doc: &Doc<ProfileProgram>,
    op: &SessionOp,
) -> Option<(RecipeNodeId, pncad::document::VarId)> {
    let off = |placement: RecipeNodeId, to: &pncad::document::Operand| {
        doc.operand_space(to)
            .filter(|&space| doc.node_space(placement) != Some(space))
            .map(|space| (placement, space))
    };
    match op {
        SessionOp::AddMate {
            placement, mate, ..
        } => off(*placement, &mate.to.read),
        SessionOp::SetBundle {
            placement,
            target,
            constraints,
            ..
        } => constraints
            .iter()
            .filter_map(|c| c.mate())
            .find_map(|mate| off(*placement, &mate.to.read))
            .filter(|&(_, space)| *target != viewer::session::PlaceTarget::space(space)),
        _ => None,
    }
}

/// **An `AddMate` reading another space, made in one change with the
/// target it needs**: the placement's editor, its first row set to the
/// space the mate's `to` reads and the mate added, as one `SetBundle`
/// the door judges — "Into <space>" and the mate drafted together.
///
/// # Panics
///
/// Where `op` is no such `AddMate`, or the draft does not propose.
pub fn in_one_change(session: &DocSession, op: SessionOp) -> SessionOp {
    let doc = session.committed_doc();
    let (placement, space) = mate_elsewhere(doc, &op).expect("a mate reading another space");
    let SessionOp::AddMate { mate, values, .. } = op else {
        panic!("an `AddMate`: {op:?}")
    };
    let mut tool =
        viewer::placement::PlacementEditor::edit(doc, placement).expect("a placement's editor");
    tool.set_target(viewer::session::PlaceTarget::space(space));
    tool.add_written(doc, &mate);
    for (coord, by) in values {
        tool.type_value(coord, by);
    }
    let (landed, ev) = session.landed_pair().expect("landed");
    tool.proposal(landed, ev, session.tol())
        .unwrap_or_else(|error| panic!("the mate proposes over its space: {error}"))
        .op()
}

/// **A mate op reading another space, made after the target change it
/// needs**: the placement's "into" row set to that space as a step of its
/// own ([`into_space`]), then `op` answered over it — the panel's "Into
/// <space>" and then the held mate. An `AddMate` is answered as it is (a
/// bundle the evaluation refuses lands, as `AddMate` admits it); a
/// `SetBundle` is re-based on the target its own step set.
///
/// # Panics
///
/// Where `op` reads no other space, or the target change is refused.
pub fn after_into(session: &mut DocSession, op: SessionOp) -> SessionOp {
    let (placement, space) =
        mate_elsewhere(session.committed_doc(), &op).expect("a mate reading another space");
    into_space(session, placement, space);
    match op {
        SessionOp::SetBundle {
            placement,
            base,
            constraints,
            ..
        } => SessionOp::SetBundle {
            placement,
            base: viewer::session::PlacementBase {
                target: pncad::document::Operand::Var(space),
                constraints: base.constraints,
            },
            target: viewer::session::PlaceTarget::space(space),
            constraints,
        },
        op => op,
    }
}

/// [`in_one_change`], performed.
pub fn perform_in_one_change(
    session: &mut DocSession,
    op: SessionOp,
) -> viewer::session::OpOutcome {
    let op = in_one_change(session, op);
    session.perform(op)
}

/// [`after_into`], performed.
pub fn perform_after_into(session: &mut DocSession, op: SessionOp) -> viewer::session::OpOutcome {
    let op = after_into(session, op);
    session.perform(op)
}

/// [`commit_mate`] of [`in_one_change`].
pub fn commit_mate_in_one_change(
    session: &mut DocSession,
    op: SessionOp,
) -> pncad::document::MateRef {
    let op = in_one_change(session, op);
    commit_mate(session, op)
}

/// [`commit_mate`] of [`after_into`].
pub fn commit_mate_after_into(session: &mut DocSession, op: SessionOp) -> pncad::document::MateRef {
    let op = after_into(session, op);
    commit_mate(session, op)
}

/// [`commit_mate`] without the pump.
pub fn add_mate(session: &mut DocSession, op: SessionOp) -> pncad::document::MateRef {
    // A placement's editor writes its bundle whole; a mate is added to it.
    let (SessionOp::AddMate { placement, .. } | SessionOp::SetBundle { placement, .. }) = &op
    else {
        panic!("a mate is added to a bundle by `AddMate` or the editor's `SetBundle`: {op:?}")
    };
    let placement = *placement;
    let mates = |doc: &Doc<ProfileProgram>| -> Vec<_> {
        crate::fixture::bundle(doc, placement)
            .into_iter()
            .filter(|constraint| constraint.mate().is_some())
            .map(|constraint| constraint.id)
            .collect()
    };
    let before = mates(session.committed_doc());
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    // The mate added, its bundle then written whole with the panel's
    // values where it has any, after a re-target where the mate reads
    // another space.
    assert!(
        matches!(
            outcome.committed.last(),
            Some(DocEdit::AddConstraint { .. } | DocEdit::SetConstraints { .. })
        ),
        "the op writes one bundle: {:?}",
        outcome.committed
    );
    let added: Vec<_> = mates(session.committed_doc())
        .into_iter()
        .filter(|id| !before.contains(id))
        .collect();
    let [id] = added[..] else {
        panic!("the op wrote one mate on {placement:?}: {added:?}")
    };
    pncad::document::MateRef::new(placement, id)
}

/// **A rectangle profile through the session**: the chrome's rectangle
/// template, `width` by `height` and centred on the profile's own
/// origin, drawn by `SessionOp::AddProfile` — answering the profile.
pub fn rectangle_in(session: &mut DocSession, width: f64, height: f64) -> RecipeNodeId {
    session_insert(
        session,
        SessionOp::AddProfile {
            loops: vec![rectangle_at([0.0, 0.0], width, height).into()],
        },
    )
}

/// **A box through the session**: [`rectangle_in`], then
/// `SessionOp::AddExtrude` by `depth` — answering the profile and the
/// extrude.
pub fn box_in(
    session: &mut DocSession,
    [width, height, depth]: [f64; 3],
) -> (RecipeNodeId, RecipeNodeId) {
    let profile = rectangle_in(session, width, height);
    let extrude = session_insert(
        session,
        SessionOp::AddExtrude {
            profile,
            distance: len(depth),
        },
    );
    (profile, extrude)
}

/// [`box_in`], answering the extrude — the body a row goes on to
/// combine, blend or measure.
pub fn xy_box_in(session: &mut DocSession, size: [f64; 3]) -> RecipeNodeId {
    box_in(session, size).1
}

/// **The plane a split row cuts `body` along**: the plane `by` metres
/// up from the start cap of the extrude `body` is built from, which is
/// the plane square to `z` at `by` in that extrude's coordinates. A
/// plane read as a caller writes one
/// ([`viewer::session::ToolPlane::Read`]): the cap's plane slid into
/// the body along its normal ([`plane_inside`]).
pub fn cut_across(
    session: &DocSession,
    body: impl Into<pncad::document::Operand>,
    by: f64,
) -> viewer::session::ToolPlane {
    use pncad::document::{Node, Operand};
    let mut on = body.into();
    let doc = session.committed_doc();
    // The extrude the body's start cap was made by: the body's own, or
    // the one a copy or a union's first member reads. A union's cap is
    // read on its first member, in the union's space, where a merge
    // with another member's cap cannot rename it.
    let mut node = match &on {
        Operand::Node(node) | Operand::Output { node, .. } => *node,
        other => panic!("{other:?} names a node"),
    };
    loop {
        let next = match doc.node(node) {
            Some(Node::Place { source, .. }) => source.read,
            Some(Node::Union {
                members: pncad::document::Bodies::Spelled(members),
            }) => {
                on = Operand::Var(members[0].read().read);
                members[0].read().read
            }
            _ => break,
        };
        let Some(read) = doc.operation_of(next) else {
            break;
        };
        node = read;
    }
    let cap = Operand::select(
        on,
        vec![pncad::prelude::StableName {
            kind: pncad::prelude::EntityKind::Face,
            node,
            path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::Start)],
        }],
    );
    plane_inside(cap, by)
}

/// **The plane `depth` metres inside the plane face `face`**, facing
/// into the body: the face's plane turned over, so its normal points
/// inward and a split's `above` side is the body's, then slid along it.
pub fn plane_inside(face: pncad::document::Operand, depth: f64) -> viewer::session::ToolPlane {
    use pncad::document::Operand;
    use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
    let plane = Operand::Pose(Box::new(PoseDef::Plane { face }));
    let inward = Operand::Pose(Box::new(PoseDef::Flip {
        pose: RoleRead::plain(plane),
    }));
    viewer::session::ToolPlane::Read(RoleRead::plain(Operand::Pose(Box::new(PoseDef::Slide {
        pose: RoleRead::plain(inward.clone()),
        along: RoleRead::through(inward, PoseRole::Normal),
        by: len(depth),
    }))))
}

/// **Every row of the session's graph built**: `Ok`, but a
/// `new_space()`'s, which has no result to wear
/// (`viewer::nodes::RowStatus::NoResult`). `what` names the moment.
pub fn assert_every_row_built(session: &DocSession, what: &str) {
    use viewer::nodes::RowStatus;
    let doc = session.graph_doc();
    for row in session.node_rows() {
        let want = if doc
            .node(row.id)
            .is_some_and(pncad::document::Node::is_new_space)
        {
            RowStatus::NoResult
        } else {
            RowStatus::Ok
        };
        assert_eq!(row.status, want, "{what}: {row:?}");
    }
}

/// **One node's row out of a graph render.**
///
/// Panics rather than answering `None`: every id these rows pass is
/// one the document holds, so a missing row is the failure, not a
/// case to handle.
pub fn row_of(rows: &[viewer::nodes::NodeRow], id: RecipeNodeId) -> &viewer::nodes::NodeRow {
    rows.iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("node {id:?} has a row"))
}

/// **A placement's constraints as the Properties pane lists them**
/// ([`viewer::nodes::constraint_rows`]), off the committed document.
pub fn constraints_of(
    session: &viewer::session::DocSession,
    id: RecipeNodeId,
) -> Vec<viewer::nodes::ConstraintRow> {
    let doc = session.committed_doc();
    let node = doc
        .node(id)
        .unwrap_or_else(|| panic!("node {id:?} is in the document"));
    viewer::nodes::constraint_rows(id, node)
}

/// One node's row status out of a graph render ([`row_of`]).
pub fn status_of(rows: &[viewer::nodes::NodeRow], id: RecipeNodeId) -> viewer::nodes::RowStatus {
    row_of(rows, id).status.clone()
}

/// `got` and `want` agree to one part in 10⁹, relatively.
///
/// The 1e-9 is a chosen bound, not a derived one: the closed-form
/// volume rows in the suites that share this helper hold it with
/// margin, and it is kept tight so real drift cannot hide inside it.
pub fn near(got: f64, want: f64) -> bool {
    ((got - want) / want).abs() < 1e-9
}

/// [`evaluated_volume`] of `node` with the seam pumped.
///
/// The evaluation read is the SHOWN document's, so mid-gesture this
/// measures the scratch preview exactly as the viewport does.
pub fn body_volume(session: &mut DocSession, node: RecipeNodeId, tol: Tol) -> f64 {
    session.pump();
    evaluated_volume(
        session.evaluation().expect("the inline seam landed"),
        node,
        tol,
    )
}

/// The story-gallery door: the directory named by
/// `PNCAD_STORY_GALLERY`, when the invoker of the test run set one.
///
/// The contract: when the variable is set, each story suite saves its
/// finished document(s) into the named directory through the session's
/// own save door, so the screenshot recipe in
/// `docs/gui-shots/2026-09-01/README.md` can open them in the live app
/// — `PNCAD_STORY_GALLERY=<dir> cargo test -p viewer --test all
/// story_` is that README's production command. When unset, the suites
/// skip the save; no assertion depends on the variable either way.
pub fn story_gallery_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("PNCAD_STORY_GALLERY").map(std::path::PathBuf::from)
}

/// A fresh directory under the OS temp root, named for the caller.
///
/// One home, and it stays one: a temp-directory name carries no oracle
/// — no row can assert anything about it — so there is nothing here
/// for a copy to derive independently, whoever wrote the suite.
pub fn tempdir(label: &str) -> std::path::PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("{label}-{unique}"));
    std::fs::create_dir_all(&dir).expect("the fixture directory is creatable");
    dir
}

// --- the pick seam: the index, the aimed rays, the displayed pick ----
//
// A suite picks against an index built from four values the session
// already holds — the landed document and evaluation, the generation
// that names the run, and the session's ε — plus a δ. The δ is a
// per-suite choice and stays an argument; the other four are not, so
// the call lives here.
//
// This is the PLAIN door, `PickIndex::build`. It is not a second
// spelling of `DocSession::index_inputs`, which packages the same four
// for the MEMOISED path (`PickCache` -> `evalseam::build_index` ->
// `PickIndex::build_with`) and cannot be handed to `build`: the two
// are what `index_memo` exists to compare, so a suite that reached the
// plain door through the memo's packaging would have nothing left to
// check.
//
// The rays are axis-aligned — vertical (`down_at`, `up_at`) or level
// (`along_x`, `along_y`) — and the pick below reads the session's
// display view, which is what makes it the viewport's pick.

use bvh::test_support::ray;
use pncad::select::Ray;
use viewer::pickindex::{PickIndex, PickIndexError, PictureKey};
use viewer::scene::DisplayTolerance;

/// The pick index for `session`'s landed evaluation at `delta`, or the
/// refusal — a failed or poisoned placement is an ordinary editing state,
/// and a suite whose subject is that refusal reads it here.
pub fn index_at(
    session: &DocSession,
    delta: DisplayTolerance,
) -> Result<PickIndex, PickIndexError> {
    let (doc, eval) = session
        .landed_pair()
        .expect("the inline seam lands its first evaluation");
    let generation = session
        .landed_generation()
        .expect("a landed evaluation has a generation");
    PickIndex::build(
        doc,
        eval,
        PictureKey::of(generation, delta, session.display().picture_shown()),
        session.tol(),
    )
}

/// [`index_at`] for a fixture that indexes by construction: the
/// refusal is the failure.
pub fn index_of(session: &DocSession, delta: DisplayTolerance) -> PickIndex {
    index_at(session, delta).expect("the fixture indexes")
}

/// [`index_of`] at [`plate_delta`] — what a plate-scale suite wants.
pub fn plate_index(session: &DocSession) -> PickIndex {
    index_of(session, plate_delta())
}

/// [`index_of`] at [`corpus_delta`] — what a corpus suite wants.
pub fn corpus_index(session: &DocSession) -> PickIndex {
    index_of(session, corpus_delta())
}

/// A ray straight down through `(x, y)` from height `z` —
/// `editor_core::test_support`'s, re-exported rather than re-written, as
/// the mate heads below are: `editor-core`'s pick suites aim the same
/// ray.
pub use editor_core::test_support::down_from;

/// [`down_from`] at one metre up — above anything the plate- and
/// assembly-scale fixtures build. A suite whose fixture reaches higher,
/// or which wants the origin closer, passes its own height.
pub fn down_at(x: f64, y: f64) -> Ray {
    down_from(x, y, 1.0)
}

/// A ray straight up through `(x, y)` from one metre below — under
/// anything those fixtures build, for the underside faces a downward
/// ray never reaches.
pub fn up_at(x: f64, y: f64) -> Ray {
    ray([x, y, -1.0], [0.0, 0.0, 1.0])
}

/// **The face `ray` meets, picked the way the viewport picks it** —
/// through `index` against `session`'s landed evaluation and its
/// display view, so a hidden instance is not picked and a probed one is
/// picked where it is drawn. (`PickIndex::face_at` is the same pick
/// under no display view; the name says which one a row reads.)
///
/// # Panics
///
/// If the session has no landed evaluation, the pick refuses, or the
/// ray meets no face: a row aims its ray at a face it means to pick.
pub fn displayed_face_at(session: &DocSession, index: &PickIndex, ray: &Ray) -> FaceSelection {
    let (_, eval) = session.landed_pair().expect("landed");
    index
        .face_at_for(eval, ray, &session.display_view())
        .expect("the pick answers")
        .expect("the ray hits")
}

/// A level ray along x through `(y, z)`, travelling toward `sense`'s
/// sign (`1.0` or `-1.0`) from one metre back on the far side of
/// `x = 0` — for the walls a vertical ray never reaches, on the same
/// plate- and assembly-scale fixtures as [`down_at`].
///
/// # Panics
///
/// Unless `sense` is `1.0` or `-1.0`.
pub fn along_x(sense: f64, y: f64, z: f64) -> Ray {
    level([1.0, 0.0], sense, [-sense, y, z])
}

/// [`along_x`] one axis over: a level ray along y through `(x, z)`.
///
/// # Panics
///
/// Unless `sense` is `1.0` or `-1.0`.
pub fn along_y(sense: f64, x: f64, z: f64) -> Ray {
    level([0.0, 1.0], sense, [x, -sense, z])
}

/// The one body both level rays share: `axis` scaled by `sense`, from
/// `origin`.
fn level(axis: [f64; 2], sense: f64, origin: [f64; 3]) -> Ray {
    assert!(
        sense == 1.0 || sense == -1.0,
        "a level ray's sense is 1 or -1: {sense}"
    );
    ray(origin, [sense * axis[0], sense * axis[1], 0.0])
}

// The mate-head helpers are `crate::fixture`'s, re-exported rather than
// re-written: `tests/fixture/` is editor-core's tree, symlinked into
// this one and mounted by this binary's root, so a second body here
// would be a second definition of one fixture claim — and
// `pncad::document::SitedFace` IS `editor_core::SitedFace`, the façade
// re-exporting the kernel's type rather than wrapping it. A suite says
// `common::head` as before.
pub use crate::fixture::{head, head_at};

/// **The drawn copies**, in document order: the placements whose copy
/// the picture draws ([`viewer::world::drawn_nodes`]).
pub fn drawn_copies(doc: &Doc<ProfileProgram>) -> Vec<RecipeNodeId> {
    let placements = doc.placements();
    viewer::world::drawn_nodes(doc, &viewer::world::RunStanding::healthy())
        .into_iter()
        .filter(|node| placements.contains(node))
        .collect()
}

/// **What the world places** (A10): for each drawn copy, in document
/// order, the node defining the body it places.
pub fn world(doc: &Doc<ProfileProgram>) -> Vec<RecipeNodeId> {
    drawn_copies(doc)
        .into_iter()
        .map(|placement| {
            viewer::world::copy_source(doc, placement, 0)
                .map_or(placement, |source| source.operation)
        })
        .collect()
}

/// **The one world placement of `body`**: the node its drawn copy is
/// picked on (A10) — an instance itself, which is a placement. A new
/// body lands unplaced, so a row that wants a copy adds it to the
/// product ([`world_copy_in`]), or, building a document, places one by
/// hand ([`world_copy`]); a row that wants whatever the body is drawn
/// under asks [`drawn_node`].
///
/// # Panics
///
/// Unless exactly one world placement places `body`.
pub fn copy_of(doc: &Doc<ProfileProgram>, body: RecipeNodeId) -> RecipeNodeId {
    // An instance is a placement: its copies are drawn on it.
    if matches!(doc.node(body), Some(Node::InstantiatePart { .. })) {
        return body;
    }
    let [copy] = world_placements(doc, body)[..] else {
        panic!("{body:?} is placed into the world once")
    };
    copy
}

/// **The placements of `body` into the world**, in document order: the
/// copies of it ([`Doc::placements_of`](pncad::document::Doc::placements_of)) whose copy stands
/// there ([`viewer::world::world_copy`]).
pub fn world_placements(doc: &Doc<ProfileProgram>, body: RecipeNodeId) -> Vec<RecipeNodeId> {
    doc.placements_of(body)
        .into_iter()
        .filter(|&copy| viewer::world::world_copy(doc, copy).is_some())
        .collect()
}

/// **`body`'s one world copy, placed by hand where nothing copies it**:
/// a `Place` into the world by the identity bundle, the product left as
/// it was, unless `doc` holds one already — a document a row builds,
/// not a person's path, which is the product door's ([`world_copy_in`]).
/// Answers the document and the copy.
pub fn world_copy(
    doc: &Doc<ProfileProgram>,
    body: RecipeNodeId,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    match world_placements(doc, body)[..] {
        [] if !matches!(doc.node(body), Some(Node::InstantiatePart { .. })) => {
            inserted(doc, world_place(pncad::document::Operand::Node(body)), tol)
        }
        _ => (doc.clone(), copy_of(doc, body)),
    }
}

/// **The viewer's Place of `body` where it stands, named `name` where it
/// asks for one** ([`viewer::world::place_asks`], the placement editor's
/// rule): where `body`'s one source is anonymous and already read, this
/// placement makes it shared, and the person types `name` (VR2).
pub fn place_named(
    doc: &Doc<ProfileProgram>,
    body: impl Into<pncad::document::Operand>,
    name: &'static str,
) -> SessionOp {
    let body = body.into();
    let mut op = SessionOp::place_where_it_stands(doc, body.clone()).expect("a body in a space");
    if let (SessionOp::Place { name: asked, .. }, viewer::world::PlaceAsks::Name(_)) =
        (&mut op, viewer::world::place_asks(doc, &body))
    {
        *asked = Some(pncad::document::VarName::from_static(name));
    }
    op
}

/// **A `Place` of `read` into the world by the identity bundle** — the
/// placement a person writes by hand, which no gesture writes for them.
pub fn world_place(read: pncad::document::Operand) -> pncad::document::AuthoredNode {
    Node::place(
        pncad::document::BodyRead::plain(read),
        pncad::document::Operand::Var(pncad::document::VarId::WORLD),
        pncad::document::stand().bundle(),
    )
}

/// **`body` added to the product in a session**, as a person adds it:
/// a landed session over the session's document, `body` taken through
/// the one door ([`SessionOp::AddToProduct`]) — which places it into
/// the world by the identity bundle and adds that copy, or moves a
/// placement nothing reads into the world — unless the world holds a
/// copy of it already. Answers the session and the world copy.
///
/// # Panics
///
/// If the door refuses.
pub fn world_copy_in(
    session: &DocSession,
    body: RecipeNodeId,
    tol: Tol,
) -> (DocSession, RecipeNodeId) {
    let mut session = inline_without_door(session.committed_doc().clone(), tol);
    session.pump();
    let doc = session.committed_doc();
    let placed = matches!(doc.node(body), Some(Node::InstantiatePart { .. }))
        || !world_placements(doc, body).is_empty();
    if !placed {
        let outcome = session.perform(SessionOp::AddToProduct {
            node: body,
            body: None,
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
    }
    let doc = session.committed_doc();
    // A placement nothing read is moved into the world, not copied.
    let copy = match viewer::world::world_copy(doc, body) {
        Some(_) => body,
        None => copy_of(doc, body),
    };
    (session, copy)
}

/// [`world_copy`] in a session: a landed session over the document
/// holding `body`'s world copy placed by hand, the product left as it
/// was, and the copy — for a row about a document holding that shape,
/// which the product door would not write (it moves a placement nothing
/// reads rather than copying it).
pub fn world_copy_by_hand_in(
    session: &DocSession,
    body: RecipeNodeId,
    tol: Tol,
) -> (DocSession, RecipeNodeId) {
    let (doc, copy) = world_copy(session.committed_doc(), body, tol);
    let mut session = inline_without_door(doc, tol);
    session.pump();
    (session, copy)
}

/// **The node `node`'s body is drawn under**: its one world placement
/// when the world places it once ([`copy_of`]), `node` itself
/// otherwise — so a row can aim at a profile or an unplaced node the way
/// it aims at a placed body.
///
/// # Panics
///
/// Where several placements copy `node`: the row has to say which.
pub fn drawn_node(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> RecipeNodeId {
    match world_placements(doc, node)[..] {
        [] => node,
        [copy] => copy,
        _ => panic!("{node:?} is copied more than once: say which copy"),
    }
}

/// **A door seam that answers nothing**: it drops every job, so a
/// landing's checks report reads the coincidence door pending for
/// good. For the rows that never read the coincidence door's findings
/// (some read the other residents', which do not pend), which would
/// otherwise pay the door's replay at every landing.
pub struct NoDoor;

impl viewer::evalseam::DoorService for NoDoor {
    fn submit(&mut self, _request: viewer::evalseam::DoorRequest) {}

    fn cancel(&mut self) {}

    fn poll(&mut self) -> Option<viewer::evalseam::DoorDone> {
        None
    }

    fn busy(&self) -> bool {
        false
    }
}

/// **The act pressed last had been tried, and its run worked out nothing
/// again**: the trial and the press stage one document, node for node.
///
/// # Panics
///
/// Where the landed run worked something out.
pub fn assert_tried_before(session: &DocSession, act: &str) {
    let ran = session.evaluation().expect("landed").recomputed;
    assert_eq!(ran, 0, "{act}: its trial made what it needs");
}

/// [`DocSession::inline`] with [`NoDoor`].
pub fn inline_without_door(
    doc: pncad::document::Doc<pncad::document::ProfileProgram>,
    tol: pncad::geom_core::Tol,
) -> viewer::session::DocSession {
    viewer::session::DocSession::inline(doc, tol).with_door(Box::new(NoDoor))
}

/// **One member of the family `family`, read alone** — the part door's
/// node ([`viewer::combine::part_node`]).
pub fn member_read(
    doc: &Doc<ProfileProgram>,
    family: RecipeNodeId,
    at: i64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let node =
        viewer::combine::part_node(doc, family, viewer::session::PartSelectSpec::Instance(at))
            .expect("the family is in a space");
    inserted(doc, node, tol)
}

/// **The index the family `family` is evaluated once per value of.**
pub fn family_index(doc: &Doc<ProfileProgram>, family: RecipeNodeId) -> pncad::document::VarId {
    let reach = doc.node_reach(family);
    let &[index] = reach.chain().expect("a family") else {
        panic!("a family of one index");
    };
    index
}

/// **The family `family`'s count, as written.**
pub fn family_count(doc: &Doc<ProfileProgram>, family: RecipeNodeId) -> Formula {
    let index = family_index(doc, family);
    let count = &doc
        .var(index)
        .and_then(|var| var.def().index())
        .expect("an index")
        .count;
    doc.written(count)
}

/// **The op that gives the family `family` `count` members**: the
/// index's count, written through the variable door.
pub fn recount_op(session: &DocSession, family: RecipeNodeId, count: i64) -> SessionOp {
    SessionOp::SetVariable {
        var: family_index(session.committed_doc(), family),
        value: viewer::props::SlotValue::Count(count),
    }
}

/// **The placement editor's bundle for `tool`**, its active row chosen as
/// `choice` says, derived against `session`'s landed pair.
///
/// # Panics
///
/// With nothing landed.
pub fn proposed(
    session: &DocSession,
    tool: &viewer::placement::PlacementEditor,
    choice: viewer::placement::PlacementChoice,
) -> Result<viewer::placement::PlacementProposal, viewer::placement::PlacementError> {
    let (doc, ev) = session.landed_pair().expect("landed");
    tool.clone()
        .chosen(choice)?
        .proposal(doc, ev, session.tol())
}

/// **A bundle whose copy would not stand**: `tool`'s plane rest with each
/// of its flat faces read as a point, which a flat face has none of. The
/// editor proposes no such bundle, so it is written here.
///
/// # Panics
///
/// Where `tool`'s one mate is no plane mate of two faces.
pub fn points_off_flat_faces(
    session: &DocSession,
    tool: &viewer::placement::PlacementEditor,
) -> SessionOp {
    use pncad::document::pose::PoseDef;
    use pncad::document::{
        Constraint, ConstraintKind, Coord, Formula, Operand, TargetAxis, Value, VarKind,
    };
    let rest = viewer::placement::PlacementChoice {
        kind: VarKind::Plane,
        flip: true,
        values: Vec::new(),
    };
    let rest = proposed(session, tool, rest).expect("the rest proposes");
    let SessionOp::SetBundle {
        placement,
        base,
        target,
        constraints,
    } = rest.op()
    else {
        panic!("the editor writes a bundle")
    };
    let as_point = |read: &mut Operand| {
        let Operand::Pose(def) = &*read else {
            panic!("a face's plane: {read:?}")
        };
        let PoseDef::Plane { face } = &**def else {
            panic!("a face's plane: {def:?}")
        };
        *read = Operand::Pose(Box::new(PoseDef::Point { of: face.clone() }));
    };
    let mut mate = constraints
        .iter()
        .find_map(|c| c.mate().cloned())
        .expect("the rest's mate");
    as_point(&mut mate.on.read);
    as_point(&mut mate.to.read);
    mate.sensed = None;
    let spins = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z].map(|axis| {
        ConstraintKind::Value(Value {
            coord: Coord::Spin(Some(axis)),
            by: Formula::literal(0.0, pncad::document::Dimension::Angle).expect("zero radians"),
        })
    });
    SessionOp::SetBundle {
        placement,
        base,
        target,
        constraints: Constraint::numbered(std::iter::once(ConstraintKind::Mate(mate)).chain(spins)),
    }
}

/// **The Place tool opened by a graph pick on `node`**, nothing open
/// before ([`viewer::placement::PlacementEditor::pick_node`]): the editor,
/// or what it said instead.
#[allow(clippy::result_large_err)]
pub fn graph_picked(
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    node: RecipeNodeId,
) -> Result<viewer::placement::PlacementEditor, viewer::placement::PlacementEvent> {
    let mut tool = viewer::placement::PlacementEditor::new();
    match tool.pick_node(doc, node) {
        None => Ok(tool),
        Some(event) => Err(event),
    }
}

/// **The Place tool opened by a pick in the picture**, nothing open
/// before ([`viewer::placement::PlacementEditor::pick`]): the editor, or
/// what it said instead.
#[allow(clippy::result_large_err)]
pub fn view_picked(
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    pick: impl Into<viewer::placement::MatePick>,
) -> Result<viewer::placement::PlacementEditor, viewer::placement::PlacementEvent> {
    let mut tool = viewer::placement::PlacementEditor::new();
    match tool.pick(doc, pick) {
        None => Ok(tool),
        Some(event) => Err(event),
    }
}

/// **The Place tool on `half` of `split`**: the split picked whole in
/// the graph, then its half chosen
/// ([`viewer::placement::PlacementEditor::choose_half`]).
#[allow(clippy::result_large_err)]
pub fn half_picked(
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    split: RecipeNodeId,
    half: pncad::select::SplitHalf,
) -> Result<viewer::placement::PlacementEditor, viewer::placement::PlacementEvent> {
    let mut tool = graph_picked(doc, split)?;
    assert!(
        tool.awaiting_half()
            .is_some_and(|waits| waits.id() == split),
        "a split picked whole waits for its half"
    );
    match tool.choose_half(doc, half) {
        None => Ok(tool),
        Some(event) => Err(event),
    }
}

/// **The Place tool, through the doors a person's clicks take**: the
/// placement editor opened on `node` by a graph pick
/// ([`viewer::placement::PlacementEditor::pick_node`]), a split's half
/// chosen where `body` names one — on a body picked as
/// itself, its Place performed and the editor opened on the placement
/// it made — each of `values` typed on its value row as one change (the
/// fields a person commits before the picture answers are offered
/// together), and that change offered to the session's door as the
/// panel offers it ([`viewer::placement::PlacementEditor::offer`],
/// `DocSession::bundle_door`): the `SetBundle` it answers, not yet
/// performed. Pumps first: the editor derives its bundle against the
/// landed pair.
///
/// # Panics
///
/// Where the door does not open, the Place refuses, or the door
/// refuses the change.
pub fn placed_with(
    session: &mut DocSession,
    node: RecipeNodeId,
    values: &[(pncad::document::Coord<pncad::document::Operand>, Formula)],
) -> SessionOp {
    placed_at_with(session, node, None, values)
}

/// [`placed_with`] of the output `body` of `node` a viewport pick hit —
/// a split's half.
// The door answers the session's own `Refusal`, whatever its width.
#[allow(clippy::result_large_err)]
pub fn placed_at_with(
    session: &mut DocSession,
    node: RecipeNodeId,
    body: Option<u32>,
    values: &[(pncad::document::Coord<pncad::document::Operand>, Formula)],
) -> SessionOp {
    through_the_place_tool(session, node, body, values, None, None)
}

/// [`placed_with`] with the editor's first row set to `into` in the same
/// change as the values: the copy placed into another body's space,
/// standing on its axes by those values — what a combine with that body
/// needs, since a combine moves no copy. `name` is what the person types
/// where the Place asks for one: a body placed a second time shares its
/// source by name (VARIABLES VR4).
pub fn placed_into_with(
    session: &mut DocSession,
    node: RecipeNodeId,
    values: &[(pncad::document::Coord<pncad::document::Operand>, Formula)],
    into: pncad::document::VarId,
    name: Option<&'static str>,
) -> SessionOp {
    through_the_place_tool(session, node, None, values, Some(into), name)
}

/// [`moved_to`] into `into`'s axes ([`placed_into_with`]).
pub fn moved_in_space(
    session: &mut DocSession,
    node: RecipeNodeId,
    by: [f64; 3],
    into: pncad::document::VarId,
) -> RecipeNodeId {
    let op = placed_into_with(session, node, &slides(by), into, None);
    let SessionOp::SetBundle { placement, .. } = &op else {
        panic!("the editor writes a bundle: {op:?}")
    };
    let placement = *placement;
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    placement
}

/// The Place tool's change, its target set to `into` where given, a
/// Place that asks for a name answered `name`.
// The door answers the session's own `Refusal`, whatever its width.
#[allow(clippy::result_large_err)]
fn through_the_place_tool(
    session: &mut DocSession,
    node: RecipeNodeId,
    body: Option<u32>,
    values: &[(pncad::document::Coord<pncad::document::Operand>, Formula)],
    into: Option<pncad::document::VarId>,
    name: Option<&'static str>,
) -> SessionOp {
    session.pump();
    let tol = session.tol();
    let (doc, _) = session.landed_pair().expect("landed");
    let mut tool = viewer::placement::PlacementEditor::new();
    if let Some(event) = tool.pick_node(doc, node) {
        panic!("the Place tool opens on {node:?}: {event}");
    }
    if let Some(body) = body {
        let half = pncad::select::SplitHalf::ALL
            .into_iter()
            .find(|half| u32::from(half.port()) == body)
            .unwrap_or_else(|| panic!("body {body} of {node:?} is a split's half"));
        if let Some(event) = tool.choose_half(doc, half) {
            panic!("the Place tool opens on {node:?}'s half {body}: {event}");
        }
    }
    let place = match tool.take_place(doc) {
        Some(place) => Some(place),
        None => match (tool.asking(), name) {
            (None, _) => None,
            (Some(viewer::placement::PlaceAsk::Name { .. }), Some(name)) => Some(
                tool.place_named(pncad::document::VarName::from_static(name))
                    .expect("the asked Place, named"),
            ),
            (Some(ask), _) => panic!("the Place of {node:?} asks first: {ask:?}"),
        },
    };
    if let Some(place) = place {
        let placement = placed_by(session, place);
        tool.placed(session.committed_doc(), placement);
    }
    let (doc, ev) = session.landed_pair().expect("landed");
    if let Some(into) = into {
        tool.set_target(viewer::session::PlaceTarget::space(into));
    }
    for (coord, by) in values {
        tool.type_value(coord.clone(), by.clone());
    }
    let mut refused = None;
    let op = tool.offer(doc, ev, tol, |op| {
        let verdict = session.bundle_door(op);
        if let Err(refusal) = &verdict {
            refused = Some(refusal.to_string());
        }
        verdict
    });
    op.unwrap_or_else(|| {
        panic!(
            "the door takes the change: {}",
            refused.unwrap_or_else(|| format!("{:?}", tool.pending()))
        )
    })
}

/// **The three slides the Place tool types**, each zero the constant
/// `0` ([`translation`]).
pub fn slides(by: [f64; 3]) -> Vec<(pncad::document::Coord<pncad::document::Operand>, Formula)> {
    pncad::document::TargetAxis::ALL
        .into_iter()
        .zip(translation(by))
        .map(|(axis, by)| (pncad::document::Coord::slide(axis), by))
        .collect()
}

/// **`node` moved by the Place tool to the slides `by`**, its other values
/// as the door loads them, and the placement it wrote: the copy a Place
/// made of a body, or the copy whose placement it edited.
pub fn moved_to(session: &mut DocSession, node: RecipeNodeId, by: [f64; 3]) -> RecipeNodeId {
    let op = placed_with(session, node, &slides(by));
    let SessionOp::SetBundle { placement, .. } = &op else {
        panic!("the editor writes a bundle: {op:?}")
    };
    let placement = *placement;
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    placement
}

/// **`placement` re-targeted into `space` through its editor's first
/// row**, one change, performed (not pumped after) — what a person does before
/// a combine reads the copy in another space, since a combine moves no
/// copy.
///
/// # Panics
///
/// Where the door refuses the change.
// The door answers the session's own `Refusal`, whatever its width.
#[allow(clippy::result_large_err)]
pub fn into_space(
    session: &mut DocSession,
    placement: RecipeNodeId,
    space: pncad::document::VarId,
) {
    session.pump();
    let mut tool = viewer::placement::PlacementEditor::edit(session.committed_doc(), placement)
        .expect("a placement's editor");
    tool.set_target(viewer::session::PlaceTarget::space(space));
    let (doc, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(doc, ev, session.tol(), |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("the target change passes: {:?}", tool.pending()));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
}

/// **Place `body` and open the placement editor on what it made**, as a
/// pick on the body as itself does: the Place performed and pumped, and
/// the editor on the placement, no mate row. Answers the editor and the
/// placement.
///
/// # Panics
///
/// Where the Place refuses.
pub fn place_and_edit(
    session: &mut DocSession,
    body: pncad::document::Operand,
) -> (viewer::placement::PlacementEditor, RecipeNodeId) {
    let op =
        SessionOp::place_where_it_stands(session.committed_doc(), body).expect("a body in a space");
    let placement = placed_by(session, op);
    let mut tool = viewer::placement::PlacementEditor::new();
    tool.placed(session.committed_doc(), placement);
    (tool, placement)
}

/// **The editor's target set to the space its first live row's `to`
/// reads, where that is not the target**, as one change of the draft
/// made with the rest of it ([`viewer::placement::PlacementEditor::set_target`]),
/// as the panel's "Into <space>" makes it.
pub fn into_to_space(session: &DocSession, tool: &mut viewer::placement::PlacementEditor) {
    let (doc, ev) = session.landed_pair().expect("landed");
    let &(_, space) = tool
        .off_target(doc, ev)
        .first()
        .expect("a live row reads another space than the target");
    tool.set_target(viewer::session::PlaceTarget::space(space));
}

/// **`op`, a `SessionOp::Place`, performed and pumped**: the placement
/// it made.
///
/// # Panics
///
/// Where the Place refuses.
pub fn placed_by(session: &mut DocSession, op: SessionOp) -> RecipeNodeId {
    assert!(matches!(op, SessionOp::Place { .. }), "a Place: {op:?}");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    outcome.made.expect("a Place makes its placement")
}

/// **The `⊔` the product slot of `session`'s committed document reads**:
/// the node defining the slot's variable.
pub fn product_assemble(session: &DocSession) -> RecipeNodeId {
    let doc = session.committed_doc();
    let product = doc.product().expect("the document has a product");
    let node = doc
        .operation_of(product)
        .expect("an operation defines the product");
    assert!(
        matches!(doc.node(node), Some(Node::Assemble { .. })),
        "the product is a ⊔"
    );
    node
}

/// **The picture stood as the open re-pick tool stands it**, by the
/// rule the application's batch follows each frame
/// (`Tools::standing`): before the node the tool is aimed at while one
/// is open, at the document's end otherwise. A pick on the session's
/// index then names what the person sees.
pub fn stand_as_the_tool_does(session: &mut DocSession, tools: &viewer::tools::Tools) {
    if let Some(stand) = tools.standing(session.committed_doc(), session.display().before()) {
        let stood = session.perform(stand);
        assert!(stood.refusal.is_none(), "{:?}", stood.refusal);
    }
}

/// **The committed document saves and opens again bit for bit**: what a
/// re-pick wrote is a document like any other.
pub fn saves_and_reloads_bit_for_bit(session: &mut DocSession, label: &str) {
    let path = tempdir(label).join("saved.pncad");
    let saved = session.perform(SessionOp::Save(path.clone()));
    assert!(saved.refusal.is_none(), "save: {:?}", saved.refusal);
    let authored = session.committed_doc().clone();
    let opened = session.perform(SessionOp::Open(path));
    assert!(opened.refusal.is_none(), "open: {:?}", opened.refusal);
    assert!(
        session.committed_doc().bit_eq(&authored),
        "the reloaded document is the written one, bit for bit"
    );
}

/// **A vertical straight edge of `node`**, as a viewport pick on it
/// selects it, read off the landed evaluation.
pub fn vertical_edge(session: &DocSession, node: RecipeNodeId) -> viewer::session::EdgeSelection {
    let eval = session.evaluation().expect("the inline seam landed");
    let name = pncad::select::all_edges(eval, node)
        .into_iter()
        .find(|name| {
            pncad::select::edge_carrier_kind(eval, node, name)
                .is_ok_and(|k| k == pncad::select::CurveKind::Line)
                && pncad::select::edge_frame(eval, node, name)
                    .is_ok_and(|pose| pose.axis.x == 0.0 && pose.axis.y == 0.0)
        })
        .expect("the block has a vertical edge");
    viewer::session::EdgeSelection {
        name,
        node,
        body: 0,
    }
}

/// **The selected profile revolved through the chrome** about `line`:
/// Revolve pressed, and the line clicked where the picture draws it, a
/// piece at its middle and an axis at its end, past the outline a side
/// along it would be picked on.
#[cfg(feature = "app")]
pub fn revolve_about(d: &mut viewer::app::drive::Driver, line: &viewer::axispick::ProfileLine) {
    d.click("Revolve…", 0).expect("Revolve is offered");
    d.settle().expect("settles");
    let viewer::session::Selection::Node(profile) = *d.session().selection() else {
        panic!("a profile is selected: {}", d.dump())
    };
    let lines = d.session().axis_lines(profile, None).expect("it evaluates");
    let (doc, evaluation) = d.session().landed_pair().expect("landed");
    let display = d.session().display_view();
    let places = viewer::sketch::profile_lines(doc, evaluation, profile, &display, 1e-3);
    let at = (lines.iter())
        .position(|offered| offered.line == *line)
        .unwrap_or_else(|| panic!("{line:?} is offered: {lines:?}"));
    let [tail, .., head] = places[0][at][..] else {
        panic!("{line:?} is drawn")
    };
    let along = match line {
        viewer::axispick::ProfileLine::Along(_) => 0.5,
        viewer::axispick::ProfileLine::Axis(_) => 0.98,
    };
    let at = d.at_point(tail + (head - tail) * along).expect("in view");
    d.click_at(
        at,
        eframe::egui::PointerButton::Primary,
        eframe::egui::Modifiers::NONE,
        1,
    )
    .expect("clicked");
    d.settle().expect("settles");
}

/// [`revolve_about`] the first straight side the selected profile can turn
/// about.
#[cfg(feature = "app")]
pub fn revolve_about_a_side(d: &mut viewer::app::drive::Driver) {
    let viewer::session::Selection::Node(profile) = *d.session().selection() else {
        panic!("a profile is selected: {}", d.dump())
    };
    let lines = d.session().axis_lines(profile, None).expect("it evaluates");
    let side = (lines.iter())
        .find(|line| {
            line.refused.is_none() && matches!(line.line, viewer::axispick::ProfileLine::Along(_))
        })
        .unwrap_or_else(|| panic!("a side to turn about: {lines:?}"));
    revolve_about(d, &side.line);
}

/// **How many times the product's value holds each body**, by node and
/// place ([`viewer::world::made_of`]): going on from each node that
/// `through` admits, one in two placed lists is there twice.
pub fn times_in_the_product(
    doc: &Doc<ProfileProgram>,
    through: impl Fn(RecipeNodeId) -> bool,
) -> std::collections::BTreeMap<(RecipeNodeId, u32), usize> {
    let mut times = std::collections::BTreeMap::new();
    let entries = viewer::lists::of_the_product(doc).into_iter();
    let mut next: Vec<viewer::world::ReadBody> = entries
        .filter_map(|entry| viewer::lists::shows(doc, RecipeNodeId::WORLD, &entry.reads))
        .collect();
    while let Some(read) = next.pop() {
        let count = viewer::world::members_of(doc, read.node).map_or(1, |members| members.len());
        let bodies = 0..u32::try_from(2 * count).expect("a small family");
        for body in bodies.filter(|&body| read.covers.covers(body)) {
            *times.entry((read.node, body)).or_default() += 1;
        }
        if through(read.node) {
            next.extend(viewer::world::made_of(doc, read.node));
        }
    }
    times
}

/// **What one poll said of each run**, apart: `seen`, and after it what
/// earlier runs finished beside it.
pub fn apart(mut seen: viewer::evalseam::EvalSeen) -> Vec<viewer::evalseam::EvalSeen> {
    let older = std::mem::take(&mut seen.older);
    std::iter::once(seen).chain(older).collect()
}

/// `faces` opened flat, as `Node::shell` and `SessionOp::AddShell` take
/// them: closed where there are none.
pub fn flat(
    faces: Vec<pncad::prelude::StableName>,
) -> Option<pncad::topo::Opening<pncad::topo::OpenFaces<pncad::prelude::StableName>>> {
    pncad::topo::Opening::of_list(faces, pncad::topo::OpeningMode::Flat)
}
