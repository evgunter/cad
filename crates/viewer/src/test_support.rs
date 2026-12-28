//! **The fixture doors a test in this crate authors a document with** —
//! literals of each dimension, the world xy frame, an axis-aligned
//! rectangle, one edit or insert through the document's own `apply`, the
//! display tolerances the suites index at, and the plate indexed at one.
//!
//! Module kind: **vocabulary** — it names no driver type and no toolkit
//! type; every door is a pure function over document and display
//! values.
//!
//! Behind this crate's `test-support` feature, which only its own self
//! dev-dependency turns on: the unit-test modules reach it as
//! `crate::test_support` and `tests/` as `viewer::test_support` (through
//! `tests/common`'s re-export), so the two read ONE definition.
//!
//! Whether a door carries an oracle is a question about that door, asked
//! in its own docs where the answer is not "no": the δ doors fix what a
//! pick or a draw is measured at.

// Panicking is a fixture's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use editor_core::test_support::evaluate;
#[cfg(test)]
use pncad::document::Owed;
use pncad::document::{
    AuthoredNode, CancelToken, ContentPin, Dimension, Doc, DocEdit, DocRef, DocumentId, EditError,
    EvalOptions, Evaluation, Formula, FreeVar, LoopProgram, Node, NodeErrorKind, PartFault,
    ProfileProgram, RecipeNodeId, VarName, apply,
};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{Step, Target};
#[cfg(test)]
use pncad::profile::{TipState, Verb};

use crate::generation::Generation;
use crate::parts::PartFiles;
use crate::pickindex::{PickIndex, PictureKey};
use crate::scene::DisplayTolerance;

// --- a field's text -------------------------------------------------

/// **The text a literal slot's field shows**, which its keyboard edit
/// opens on: the row's value spelled exactly in the unit the row is
/// written in (`crate::props::FieldNumber::text`), for a row that shows
/// its number rather than a text over it (`crate::props::field_text`
/// answers `None`).
pub fn literal_field_text(row: &crate::props::SlotRow, notation: crate::props::Notation) -> String {
    assert_eq!(
        crate::props::field_text(row, notation),
        None,
        "{:?} shows a text over its number",
        row.slot
    );
    assert!(
        row.value
            .as_ref()
            .ok()
            .and_then(crate::props::Reading::one)
            .is_some(),
        "{:?} is a literal that evaluated to one value",
        row.slot
    );
    crate::props::slot_number(row, notation)
        .expect("its notation names its value")
        .seed()
}

// --- literals -------------------------------------------------------

/// A literal of each dimension, and a point of two lengths —
/// `editor_core::test_support`'s, over the same `Expr` the façade
/// re-exports, so this crate reads the kernel's fixtures rather than a
/// second spelling of them.
pub use editor_core::test_support::{ang, every_body, len, len2, scl, straight_path};

/// **A display frame as a row compares it**, bit for bit: a rigid motion
/// carries no `PartialEq`, and a probe's frame is compared by its bits.
#[must_use]
pub fn held_frame(
    frame: Option<impl core::borrow::Borrow<pncad::geom_core::RigidMotion<f64>>>,
) -> Option<crate::session::ProbeFrame> {
    frame.map(|frame| (*frame.borrow()).into())
}

/// What a shell opens: `names` of the body `of`, flat.
pub fn flat(
    of: pncad::document::RecipeNodeId,
    names: Vec<pncad::prelude::StableName>,
) -> pncad::document::ShellOpen<Formula> {
    let open = pncad::topo::Opening::of_list(names, pncad::topo::OpeningMode::Flat);
    pncad::document::ShellOpen::authored(of, open)
}

/// A length literal that remembers it was WRITTEN in millimetres —
/// `len` lowers canonically and carries no notation, which is what a
/// row about the unit a literal keeps cannot use.
pub fn len_mm(metres: f64) -> Formula {
    Formula::literal_with_unit(metres, Dimension::Length, pncad::prelude::MM.def())
        .expect("a finite length")
}

/// Three length literals — a point, a translation.
pub fn len3(v: [f64; 3]) -> [Formula; 3] {
    [len(v[0]), len(v[1]), len(v[2])]
}

/// The constant zero translation: three lengths no one wrote, so they
/// mint no variables (`[variables.literals]`).
pub fn no_translation() -> [Formula; 3] {
    std::array::from_fn(|_| Formula::zero(Dimension::Length))
}

/// A translation from its three components: each zero is the constant
/// `0` and each other component a literal, so only the components
/// written mint variables (`[variables.literals]`).
pub fn translation(v: [f64; 3]) -> [Formula; 3] {
    v.map(|c| {
        if c == 0.0 {
            Formula::zero(Dimension::Length)
        } else {
            len(c)
        }
    })
}

/// Three dimensionless literals — a normal, a direction, an axis.
pub fn scl3(v: [f64; 3]) -> [Formula; 3] {
    [scl(v[0]), scl(v[1]), scl(v[2])]
}

/// Two dimensionless literals — a direction in a sketch frame.
pub fn scl2(v: [f64; 2]) -> [Formula; 2] {
    [scl(v[0]), scl(v[1])]
}

// --- the document's own edit door -----------------------------------
//
// Authored through `apply`, in the order a user would: a fixture that
// reached past it would be testing a document the edit vocabulary
// cannot produce. The fixtures are part-less — no mate, no group — so
// the reach is the refusing one and is never asked.

/// Apply one edit, answering the new document and any minted id.
///
/// # Panics
///
/// If the document refuses the edit — the fixture is wrong. A row whose
/// PREMISE is that the edit applies calls [`try_edited`] and names that
/// premise in its own `.expect(..)`.
pub fn edited(
    doc: &Doc<ProfileProgram>,
    edit: DocEdit<ProfileProgram>,
    tol: Tol,
) -> (Doc<ProfileProgram>, Option<RecipeNodeId>) {
    try_edited(doc, edit, tol).expect("the fixture's edit applies")
}

/// [`edited`] with the refusal handed back, for a row whose premise is
/// that the edit applies: the row's `.expect(..)` says which premise
/// failed.
///
/// # Errors
///
/// The document's own refusal of the edit, unaltered.
pub fn try_edited(
    doc: &Doc<ProfileProgram>,
    edit: DocEdit<ProfileProgram>,
    tol: Tol,
) -> Result<(Doc<ProfileProgram>, Option<RecipeNodeId>), EditError> {
    let applied = apply(doc, &edit, tol)?;
    Ok((applied.doc, applied.record.minted))
}

/// Insert a node through the document's own door, answering the new
/// document and the minted id.
///
/// # Panics
///
/// If the document refuses the node — the fixture is wrong. A row whose
/// PREMISE is that the document admits the node calls [`try_inserted`]
/// and names that premise in its own `.expect(..)`.
pub fn inserted(
    doc: &Doc<ProfileProgram>,
    node: AuthoredNode,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    try_inserted(doc, node, tol).expect("the fixture's edit applies")
}

/// [`inserted`] with the refusal handed back, for a row whose premise is
/// that the document admits the node: the row's `.expect(..)` says which
/// premise failed.
///
/// # Errors
///
/// The document's own refusal of the insert, unaltered.
pub fn try_inserted(
    doc: &Doc<ProfileProgram>,
    node: AuthoredNode,
    tol: Tol,
) -> Result<(Doc<ProfileProgram>, RecipeNodeId), EditError> {
    let (doc, minted) = try_edited(
        doc,
        DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )?;
    Ok((doc, minted.expect("an insert mints an id")))
}

// --- the nodes a fixture sketches with ------------------------------

/// A spoken node built by hand, for a row a test builds without a
/// document — `editor_core::test_support`'s.
pub use editor_core::test_support::spoken;

/// An axis-aligned rectangular loop, `w` by `h`, its lower-left
/// corner at `origin` in the plane's own coordinates, counter-clockwise
/// from that corner — the loop [`rectangle`] draws, for a
/// `SessionOp::AddProfile` that takes loops rather than a node.
///
/// # Panics
///
/// Unless `w` and `h` are both positive: a non-positive side would
/// turn the winding or collapse the loop, and "lower-left,
/// counter-clockwise" would stop being true of what it returns.
pub fn rectangle_loop(origin: [f64; 2], w: f64, h: f64) -> LoopProgram<Formula> {
    assert!(
        w > 0.0 && h > 0.0,
        "a rectangle has positive sides: {w} x {h}"
    );
    let [x0, y0] = origin;
    LoopProgram::polygon([(x0, y0), (x0 + w, y0), (x0 + w, y0 + h), (x0, y0 + h)])
        .expect("finite corners")
}

/// [`rectangle_loop`] as a chain ([`pncad::trace::Chain`]), the loop
/// vocabulary `SessionOp::DrawOnFace` takes: `w` by `h`, its lower-left
/// corner at `origin`, counter-clockwise from that corner, closed.
pub fn rectangle_chain(origin: [f64; 2], w: f64, h: f64) -> pncad::trace::Chain {
    let [x0, y0] = origin;
    let point = |x: f64, y: f64| pncad::document::ProgramTarget::Point([len(x), len(y)]);
    pncad::trace::Chain::start(len(x0), len(y0))
        .line_to(point(x0 + w, y0))
        .line_to(point(x0 + w, y0 + h))
        .line_to(point(x0, y0 + h))
        .line_to(pncad::document::ProgramTarget::Start)
}

/// An axis-aligned rectangular profile node's payload:
/// [`rectangle_loop`] drawn on its own plane. `square` is this with two
/// equal sides at the plane origin, and a fixture whose block sits
/// elsewhere moves `origin`.
pub fn rectangle(origin: [f64; 2], w: f64, h: f64) -> AuthoredNode {
    Node::Profile(ProfileProgram {
        loops: vec![rectangle_loop(origin, w, h).into()],
        ids: Vec::new(),
        on: None,
    })
}

/// A square profile node's payload, `side` metres on a side, at the
/// plane origin.
pub fn square(side: f64) -> AuthoredNode {
    rectangle([0.0, 0.0], side, side)
}

// --- documents built from the doors above ---------------------------

/// **A document holding one declared variable and nothing else** —
/// the fixture both panel suites build their parameter rows on.
///
/// `label` is the document's derived name, so two fixtures in one
/// binary cannot share an identity. No oracle: it is the spelling of
/// `Doc::empty_derived` plus one `DeclareVar`, and what each row
/// asserts is about the `value` it handed in.
pub fn declared(label: &str, name: &VarName, value: FreeVar, tol: Tol) -> Doc<ProfileProgram> {
    let doc: Doc<ProfileProgram> = Doc::empty_derived(label, tol);
    edited(
        &doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: pncad::document::VarDecl::Free(value),
        },
        tol,
    )
    .0
}

/// **`doc`'s node ids without the world** ([`Doc::ids`] less
/// `RecipeNodeId::WORLD`): the nodes an author made, in id order.
pub fn authored_ids(doc: &Doc<ProfileProgram>) -> Vec<RecipeNodeId> {
    doc.ids()
        .into_iter()
        .filter(|&id| id != RecipeNodeId::WORLD)
        .collect()
}

/// **`doc` with `body` placed in the world** at the identity (A10): a
/// placement of it, standing where its body stands ([`pinned`]),
/// answering the document and the placement.
pub fn placed(
    doc: &Doc<ProfileProgram>,
    body: RecipeNodeId,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    placed_read(doc, pncad::document::Operand::from(body), tol)
}

/// [`placed`] of any body read — an operation's port, an instance's
/// copy. The product is then the world's copies
/// ([`editor_core::test_support::assemble_world_copies`]).
pub fn placed_read(
    doc: &Doc<ProfileProgram>,
    read: pncad::document::Operand,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, placement) = inserted(
        doc,
        Node::place(
            pncad::document::BodyRead::plain(read),
            pncad::document::Operand::Var(pncad::document::VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    (
        editor_core::test_support::assemble_world_copies(doc, tol),
        placement,
    )
}

/// The copy `placement` defines, standing where its body stands in the
/// space it is placed into ([`pncad::document::stand`]): the identity
/// bundle, no mate and the constant `0` on every freedom, which reads
/// nothing of the copy.
pub fn pinned(doc: &Doc<ProfileProgram>, placement: RecipeNodeId, tol: Tol) -> Doc<ProfileProgram> {
    constrained(doc, placement, pncad::document::stand(), tol)
}

/// **`body`'s copy placed against `target`'s own geometry at `at`**
/// ([`editor_core::test_support::placed_against_in`]), its mate and
/// values written, evaluated under `opts` — a document whose bodies read a store
/// (an instance's part) is placed under the options that reach it.
/// Answers the document and the placement.
///
/// # Panics
///
/// If the door refuses: a fixture's bug.
pub fn against_in(
    doc: &Doc<ProfileProgram>,
    target: pncad::document::Operand,
    body: pncad::document::Operand,
    at: &pncad::geom_core::RigidMotion<f64>,
    opts: &EvalOptions,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let placed = editor_core::test_support::placed_against_in(doc, opts, &target, &body, at, tol);
    let space = doc
        .operand_space(&target)
        .expect("the target is in a space");
    inserted(
        doc,
        Node::place(
            pncad::document::BodyRead::plain(body),
            pncad::document::Operand::Var(space),
            placed.bundle(),
        ),
        tol,
    )
}

/// **`mate` added to `placement`'s bundle and `values` written over
/// it**, as the placement editor's op writes them ([`DocEdit::AddConstraint`],
/// which drops the values whose freedoms the mate fixes and writes `0`
/// on each it leaves unset, then [`valued`]), the
/// placement re-targeted into the space the mate's `to` reads first.
/// Answers the document and the mate's address.
///
/// # Panics
///
/// If the door refuses: a fixture's bug.
pub fn mated(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    mate: pncad::document::Mate<Formula>,
    values: Vec<(pncad::document::Coord<pncad::document::Operand>, Formula)>,
    tol: Tol,
) -> (Doc<ProfileProgram>, pncad::document::MateRef) {
    // A mate into another space re-targets the copy here, an explicit
    // fixture move, never the gesture's.
    let doc = retargeted(doc, placement, doc.operand_space(&mate.to.read), tol);
    let applied = apply(
        &doc,
        &DocEdit::AddConstraint {
            placement,
            mate: Box::new(mate),
            fresh: Vec::new(),
        },
        tol,
    )
    .unwrap_or_else(|refusal: EditError| panic!("the mate is admitted: {refusal}"));
    let id = applied.record.minted_constraints[0];
    let doc = if values.is_empty() {
        applied.doc
    } else {
        let held = crate::session::held_bundle(&applied.doc, placement);
        written(&applied.doc, placement, valued(held, values), tol)
    };
    (doc, pncad::document::MateRef::new(placement, id))
}

/// What a placing door answers, written onto `placement` whole
/// ([`editor_core::Placed::write`]), the placement first re-targeted
/// into the space the mate's `to` reads where that is not its target.
fn constrained(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    placed: editor_core::Placed,
    tol: Tol,
) -> Doc<ProfileProgram> {
    written(doc, placement, placed.bundle(), tol)
}

/// `placement` re-targeted into `space` where that is not its target:
/// the identity first, which reads nothing, so no mate of the bundle it
/// held strands the re-target.
fn retargeted(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    space: Option<pncad::document::VarId>,
    tol: Tol,
) -> Doc<ProfileProgram> {
    let Some(space) = space.filter(|&space| doc.node_space(placement) != Some(space)) else {
        return doc.clone();
    };
    let edits = [
        pncad::document::stand().write(placement),
        DocEdit::SetParam {
            node: placement,
            slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Space),
            value: pncad::document::Operand::Var(space).into(),
            fresh: Vec::new(),
        },
    ];
    edits.into_iter().fold(doc.clone(), |doc, edit| {
        apply(&doc, &edit, tol)
            .unwrap_or_else(|refusal: EditError| panic!("the placement re-targets: {refusal}"))
            .doc
    })
}

/// `constraints` written onto `placement` whole, re-targeted first into
/// the space the bundle's first mate's `to` reads ([`retargeted`]).
fn written(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    constraints: Vec<pncad::document::Constraint<Formula>>,
    tol: Tol,
) -> Doc<ProfileProgram> {
    let space = constraints
        .iter()
        .find_map(|c| c.mate())
        .and_then(|mate| doc.operand_space(&mate.to.read));
    let doc = retargeted(doc, placement, space, tol);
    let edits = [DocEdit::SetConstraints {
        placement,
        constraints,
        fresh: Vec::new(),
    }];
    edits.into_iter().fold(doc, |doc, edit| {
        apply(&doc, &edit, tol)
            .unwrap_or_else(|refusal: EditError| {
                panic!("the placement's constraints are admitted: {refusal}")
            })
            .doc
    })
}

/// **The copy `placement` defines, pinned to the world at `pose`**:
/// its own coordinates moved to `pose` by values on the world's axes
/// ([`editor_core::test_support::moves_at`], a quarter turn written
/// `turn/4`), which read nothing of the copy, so a copy whose body
/// does not evaluate is pinned all the same and poisoned through its
/// body, as the product reads it. `opts` is unread: the pin evaluates
/// nothing.
pub fn pin(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    pose: &pncad::geom_core::RigidMotion<f64>,
    _opts: &EvalOptions,
    tol: Tol,
) -> Doc<ProfileProgram> {
    let placed = editor_core::Placed::unmated(editor_core::test_support::moves_at(pose));
    constrained(doc, placement, placed, tol)
}

/// The `&mut` spelling of `inserted`: insert a node in place and
/// answer the minted id, for a fixture that threads one document
/// through a sequence of edits rather than rebinding at each one.
/// Same call and same refusal behaviour — only the caller differs.
pub fn insert_into(doc: &mut Doc<ProfileProgram>, node: AuthoredNode, tol: Tol) -> RecipeNodeId {
    let (applied, id) = inserted(doc, node, tol);
    *doc = applied;
    id
}

/// The `&mut` spelling of `edited`, for an edit whose minted id (if
/// any) the caller does not want.
pub fn edit_into(doc: &mut Doc<ProfileProgram>, edit: DocEdit<ProfileProgram>, tol: Tol) {
    let (applied, _) = edited(doc, edit, tol);
    *doc = applied;
}

/// **A square profile inserted**, answering the document and the
/// profile's id.
pub fn square_profile(
    doc: &Doc<ProfileProgram>,
    side: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    inserted(doc, square(side), tol)
}

/// The clearance scene's blocks' side, in x and y ([`two_blocks_apart`]).
pub const CLEARANCE_SIDE: f64 = 0.02;
/// Their height.
pub const CLEARANCE_HEIGHT: f64 = 0.01;
/// The gap between their facing walls, along x.
pub const STEP_GAP: f64 = 0.01;

/// **Two blocks side by side, [`STEP_GAP`] apart along x**, each a
/// [`CLEARANCE_SIDE`] square extruded [`CLEARANCE_HEIGHT`], labelled
/// `left` and `right`, and each placed into the world at the identity
/// ([`placed`]) — two parts as they stand, the scene a clearance row
/// is about. Answers the document, each block's extrude, and each
/// block's world placement.
pub fn two_blocks_apart(tol: Tol) -> (Doc<ProfileProgram>, [RecipeNodeId; 2], [RecipeNodeId; 2]) {
    let mut doc = Doc::empty_derived("two-blocks-apart", tol);
    let mut blocks = [RecipeNodeId::WORLD; 2];
    let mut copies = [RecipeNodeId::WORLD; 2];
    for (i, (x, label)) in [(0.0, "left"), (CLEARANCE_SIDE + STEP_GAP, "right")]
        .into_iter()
        .enumerate()
    {
        let (with, profile) = inserted(
            &doc,
            rectangle([x, 0.0], CLEARANCE_SIDE, CLEARANCE_SIDE),
            tol,
        );
        let (with, block) = inserted(
            &with,
            Node::Extrude {
                profile: profile.into(),
                distance: len(CLEARANCE_HEIGHT),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (with, _) = edited(
            &with,
            DocEdit::SetLabel {
                node: block,
                label: Some(pncad::document::Label::new(label).expect("a label")),
            },
            tol,
        );
        let (with, copy) = placed(&with, block, tol);
        doc = with;
        blocks[i] = block;
        copies[i] = copy;
    }
    (doc, blocks, copies)
}

/// **A straight tube placed and mated in an elbow's own space**, the
/// elbow unplaced and nothing in the world: a quarter-turn hollow tube
/// labelled `HollowTube 1`, a straight one labelled `HollowTube 2`, and
/// an unlabelled placement standing the second on the first's end,
/// mated to the elbow's own geometry ([`against_in`]). Answers the
/// document, the two bodies and the placement.
pub fn tube_on_an_elbow(tol: Tol) -> (Doc<ProfileProgram>, [RecipeNodeId; 2], RecipeNodeId) {
    const BEND: f64 = 0.03;
    const OUTER: f64 = 0.008;
    const BORE: f64 = 0.006;
    let labelled = |doc: &Doc<ProfileProgram>, node, label| {
        let label = Some(pncad::document::Label::new(label).expect("a label"));
        edited(doc, DocEdit::SetLabel { node, label }, tol).0
    };
    let (doc, elbow) = inserted(
        &Doc::empty_derived("tube-on-an-elbow", tol),
        Node::HollowTube {
            major_radius: len(BEND),
            window: pncad::document::TubeWindow::Arc {
                t0: ang(0.0),
                t1: ang(core::f64::consts::FRAC_PI_2),
            },
            minor_radius: len(OUTER),
            wall: len(OUTER - BORE),
        },
        tol,
    );
    let doc = labelled(&doc, elbow, "HollowTube 1");
    let (doc, ring) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: [OUTER, BORE]
                .map(|r| {
                    LoopProgram::circle(0.0, 0.0, r)
                        .expect("a finite circle")
                        .into()
                })
                .into(),
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let (doc, tube) = inserted(
        &doc,
        Node::Extrude {
            profile: ring.into(),
            distance: len(0.05),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let doc = labelled(&doc, tube, "HollowTube 2");
    let on_the_end = editor_core::test_support::pose(
        [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
        [BEND, 0.0, 0.0],
    );
    let (doc, copy) = against_in(
        &doc,
        elbow.into(),
        tube.into(),
        &on_the_end,
        &EvalOptions::default(),
        tol,
    );
    (doc, [elbow, tube], copy)
}

/// The mating scene's bodies' centres, along x ([`two_mating_bodies`]).
pub const MATING_AT: [f64; 2] = [0.0, 0.05];
/// Their heights, the left's and the right's.
pub const MATING_HEIGHT: [f64; 2] = [0.02, 0.03];
/// A tube's bore and outer radii ([`tube_section`]).
pub const TUBE_RADII: [f64; 2] = [0.008, 0.01];

/// The loop of a circle of `radius` on `centre`.
fn circle_loop(centre: [f64; 2], radius: f64) -> LoopProgram<Formula> {
    crate::sketch::path_program(
        &[Step::Circle {
            centre: Point2::from_array(centre),
            radius,
        }],
        crate::props::Notation::CANONICAL,
        &|_, _| None,
    )
    .expect("finite steps")
}

/// A tube's section on `centre`: two circles ([`TUBE_RADII`]).
pub fn tube_section(centre: [f64; 2]) -> AuthoredNode {
    let [bore, outer] = TUBE_RADII;
    Node::Profile(ProfileProgram {
        loops: vec![
            circle_loop(centre, outer).into(),
            circle_loop(centre, bore).into(),
        ],
        ids: Vec::new(),
        on: None,
    })
}

/// A square block's section on `centre`, `side` on a side.
pub fn block_section(centre: [f64; 2], side: f64) -> AuthoredNode {
    rectangle(centre.map(|at| at - side / 2.0), side, side)
}

/// **Two bodies to mate, each `section` of its centre** ([`MATING_AT`],
/// along x) **extruded up** ([`MATING_HEIGHT`]) and placed into the
/// world where it stands. Answers the document, each body's extrude and
/// each copy, left then right.
pub fn two_mating_bodies(
    section: [&dyn Fn([f64; 2]) -> AuthoredNode; 2],
    tol: Tol,
) -> (Doc<ProfileProgram>, [RecipeNodeId; 2], [RecipeNodeId; 2]) {
    let mut doc = Doc::empty_derived("two-mating-bodies", tol);
    let mut bodies = [RecipeNodeId::WORLD; 2];
    let mut copies = [RecipeNodeId::WORLD; 2];
    for i in 0..2 {
        let (with, profile) = inserted(&doc, section[i]([MATING_AT[i], 0.0]), tol);
        let (with, body) = inserted(
            &with,
            Node::Extrude {
                profile: profile.into(),
                distance: len(MATING_HEIGHT[i]),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (with, copy) = placed(&with, body, tol);
        doc = with;
        bodies[i] = body;
        copies[i] = copy;
    }
    (doc, bodies, copies)
}

/// The boss-on-a-face scene's block: 40 × 20 × 10 mm, centred on the
/// world xy frame and extruded up ([`boss_on_block`]).
pub const BOSS_BLOCK: [f64; 3] = [0.04, 0.02, 0.01];
/// The scene's boss: a disc of this radius on the block's top cap…
pub const BOSS_RADIUS: f64 = 0.005;
/// …extruded this far up.
pub const BOSS_HEIGHT: f64 = 0.004;

/// **A block and a boss standing on its top cap**, answering the
/// document, the block and the boss — FLUSH with each other at that cap
/// by construction, which is the whole point of the scene.
///
/// Each body is a construction in its own coordinates, placed in the
/// world: the block where it stands, the boss at the block's depth up
/// the world's `z`, slid there by its values. `tests/creation_ops.rs`'s
/// boss row authors a boss on a block through the op vocabulary
/// ([`crate::session::SessionOp::DrawOnFace`], then the extrude and the
/// combine), because the gestures are what that row is about; this is
/// the scene alone, each body placed. Its union's volume is `boss_on_block_union_volume`.
pub fn boss_on_block(label: &str, tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let [width, height, depth] = BOSS_BLOCK;
    let (doc, section) = inserted(
        &Doc::empty_derived(label, tol),
        rectangle([-width / 2.0, -height / 2.0], width, height),
        tol,
    );
    let (doc, block) = inserted(
        &doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(depth),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, disc) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::circle(0.0, 0.0, BOSS_RADIUS)
                    .expect("a finite circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let (doc, boss) = inserted(
        &doc,
        Node::Extrude {
            profile: disc.into(),
            distance: len(BOSS_HEIGHT),
            slide: pncad::document::straight(),
        },
        tol,
    );
    // Both bodies are the world (A10), block first.
    let (doc, _) = placed(&doc, block, tol);
    let on_top = editor_core::test_support::shift([0.0, 0.0, depth]);
    let boss_read = pncad::document::Operand::from(boss);
    let at = editor_core::Placed::unmated(editor_core::test_support::moves_at(&on_top));
    let (doc, _) = inserted(
        &doc,
        Node::place(
            pncad::document::BodyRead::plain(boss_read),
            pncad::document::Operand::Var(pncad::document::VarId::WORLD),
            at.bundle(),
        ),
        tol,
    );
    (doc, block, boss)
}

/// **`doc` with `node` inserted, evaluated from scratch** — what the
/// kernel answers for a node, for a row comparing a session door's
/// verdict with the kernel's own. Answers the evaluation and the id.
pub fn evaluated_insert(
    doc: &Doc<ProfileProgram>,
    node: AuthoredNode,
    tol: Tol,
) -> (Evaluation<f64>, RecipeNodeId) {
    let (_, eval, id) = inserted_and_evaluated(doc, node, tol);
    (eval, id)
}

/// [`evaluated_insert`] with the document the evaluation was taken of,
/// for a row that speaks the evaluation's ids.
pub fn inserted_and_evaluated(
    doc: &Doc<ProfileProgram>,
    node: AuthoredNode,
    tol: Tol,
) -> (Doc<ProfileProgram>, Evaluation<f64>, RecipeNodeId) {
    let (doc, id) = inserted(doc, node, tol);
    let eval = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    (doc, eval, id)
}

/// **The volume of `node`'s single body in `eval`** — an extrude's, a
/// blend's or a boolean's. A node with no value panics with its own
/// recorded error, not just the absence of a value. It is read at
/// `topo`'s pinned resolution (1024·ε of mean boundary displacement),
/// the one the viewer suites' volume pins are stated at.
pub fn evaluated_volume(eval: &Evaluation<f64>, node: RecipeNodeId, tol: Tol) -> f64 {
    let value = eval
        .value(node)
        .unwrap_or_else(|| panic!("the node evaluated: {:?}", eval.node_error(node)));
    let body = value
        .payload
        .one_body()
        .flatten()
        .unwrap_or_else(|| panic!("expected a body, got {:?}", value.payload));
    pncad::topo::mass_properties(
        &pncad::topo::finish(pncad::topo::Built::of(body.body().clone()), tol)
            .expect("the measured body passes tier 3"),
        tol,
        pncad::topo::test_support::pinned_resolution(tol),
    )
    .expect("mass properties")
    .met()
    .expect("the pinned resolution is met")
    .volume
}

// --- a part reference the evaluation refused ------------------------

/// The file a unit-test fixture names a part by: an instance row's,
/// and [`part_refused`]'s scan.
pub const PART_FILE: &str = "post.pncad";

/// **An instance whose reference refused with `fault`**, as the
/// evaluation carries it, and one scan of the directory that names the
/// part [`PART_FILE`].
pub fn part_refused(fault: PartFault) -> (NodeErrorKind, PartFiles) {
    let doc_ref = DocRef {
        id: DocumentId::derive("refused-part"),
        pin: ContentPin::of_bytes(b"refused-part v1"),
    };
    let files = PartFiles::Scanned([(doc_ref.id, PART_FILE.to_owned())].into());
    (NodeErrorKind::Part { doc_ref, fault }, files)
}

// --- the display tolerances the suites index at ---------------------

/// The display tolerance the plate-scale suites run the display
/// pipeline at, 2*10^-4 m — whatever they hand it to: an index build,
/// a pick cache sync, a fit request.
///
/// Two bounds pull opposite ways on it — coarser is cheaper to run,
/// finer resolves more of a curved face — and this value is where the
/// suites that share it settled. A suite whose fixture is a different
/// size chooses its own; `tests/common`'s `asm::delta` is the assembly
/// fixture's.
pub fn plate_delta() -> DisplayTolerance {
    DisplayTolerance::new(2.0e-4).expect("a positive delta")
}

/// **The spike plate, evaluated and indexed at [`plate_delta`]**, with
/// the world placement whose copy it draws — the picture a unit row
/// marks, loads or names edges in, keyed by that placement.
///
/// Evaluated through the kernel door rather than through a session: the
/// rows that read it are vocabularies and a session is a driver
/// (`crates/viewer/README.md`, Module boundaries), and the index only
/// ever wanted the evaluation.
pub fn plate_indexed(tol: Tol) -> (Evaluation<f64>, PickIndex, RecipeNodeId) {
    let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate authors");
    let eval = evaluate(
        &doc,
        None,
        &CancelToken::default(),
        &EvalOptions::default(),
        tol,
    );
    let index = PickIndex::build(
        &doc,
        &eval,
        PictureKey::of(
            Generation::FIRST,
            plate_delta(),
            crate::world::Shown::none(),
        ),
        tol,
    )
    .expect("the plate indexes");
    let [placement] = doc.placements()[..] else {
        panic!("the plate is placed once")
    };
    (eval, index, placement)
}

/// What the index of the plate ([`plate_indexed`]) is asked of a seam with.
pub fn plate_index_request(tol: Tol) -> crate::evalseam::IndexRequest {
    let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate authors");
    let (eval, index, _) = plate_indexed(tol);
    crate::evalseam::IndexRequest {
        key: index.key(),
        doc: std::sync::Arc::new(doc),
        evaluation: std::sync::Arc::new(eval),
        tol,
        last: crate::pickindex::LastDrawn::default(),
        since: None,
    }
}

/// **An index seam that refuses the whole index on demand**: it answers
/// what `inner` answers, except that while its switch is on every build
/// is [`crate::pickindex::PickIndexError::DrawnTwice`]. A refusal of the
/// index as a whole is a fault of the index itself, which no document
/// produces, so a row about one injects it here.
pub struct RefusingIndexer<S> {
    inner: S,
    refusing: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl<S> RefusingIndexer<S> {
    /// A seam over `inner` that refuses from the start, and the switch.
    pub fn new(inner: S) -> (Self, std::sync::Arc<std::sync::atomic::AtomicBool>) {
        let refusing = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        (
            Self {
                inner,
                refusing: std::sync::Arc::clone(&refusing),
            },
            refusing,
        )
    }
}

impl<S: crate::evalseam::IndexService> crate::evalseam::IndexService for RefusingIndexer<S> {
    fn submit(&mut self, request: crate::evalseam::IndexRequest) {
        self.inner.submit(request);
    }

    fn poll(&mut self) -> Option<crate::evalseam::IndexDone> {
        let mut done = self.inner.poll()?;
        if self.refusing.load(std::sync::atomic::Ordering::Relaxed) {
            done.index = Err(crate::pickindex::PickIndexError::DrawnTwice {
                node: RecipeNodeId::new(0, 3),
                body: 0,
            });
        }
        Some(done)
    }

    fn busy(&self) -> bool {
        self.inner.busy()
    }

    fn builds(&self, run: crate::generation::Generation) -> bool {
        self.inner.builds(run)
    }
}

/// **The naming layer's refusal for a drawn edge of `node`'s output
/// `body`** — what a part whose table could not name that edge holds in
/// its slot. The edge's own key is not the index's to know, so it is
/// the default one.
pub fn unnamed_edge(node: RecipeNodeId, body: u32) -> pncad::select::UnnamedEntity {
    pncad::select::UnnamedEntity {
        node,
        entity: editor_core::names::EntityRef {
            body,
            key: editor_core::names::EntityKey::Edge(pncad::topo::EdgeKey::default()),
        },
    }
}

/// The display tolerance the corpus suites hand the pick seam,
/// 2*10^-3 m.
///
/// An order coarser than [`plate_delta`], for a reason those suites do
/// not share: the corpus holds documents whose tessellation at the
/// application's own δ is large enough that a suite walking all of
/// them pays for every facet.
pub fn corpus_delta() -> DisplayTolerance {
    DisplayTolerance::new(2.0e-3).expect("a positive delta")
}

/// The display tolerance the GUI-2 suites index the gallery ring at,
/// 2*10^-3 m — a cost choice: those rows are about the selection walk,
/// not the facet count.
pub fn ring_delta() -> DisplayTolerance {
    DisplayTolerance::new(2.0e-3).expect("a positive delta")
}

/// **Two legs of a path from `(x, y)`**: `start`, a leg along `+x`, then
/// one along `+y`, ending at `(x + 0.01, y + 0.01)` on a leg end that
/// arrives heading `+y` — the chain the path-preview rows leave
/// unfinished or cut short.
pub fn two_legs(x: f64, y: f64) -> Vec<Step<f64>> {
    vec![
        Step::Start(Point2::new(x, y)),
        Step::LineTo(Target::Point(Point2::new(x + 0.01, y))),
        Step::LineTo(Target::Point(Point2::new(x + 0.01, y + 0.01))),
    ]
}

/// **A chain of straight sides with a fillet after each**: every side
/// `(x, y, theta)` runs through `(x, y)` along `theta`, and the first
/// starts the chain at its point.
///
/// # Panics
///
/// If a step of it does not follow the one before.
#[cfg(test)]
pub fn filleted_sides(radius: f64, sides: &[(f64, f64, f64)]) -> Vec<Step<f64>> {
    let mut steps = Vec::with_capacity(3 * sides.len());
    for &(x, y, theta) in sides {
        let point = Point2::new(x, y);
        steps.push(if steps.is_empty() {
            Step::Start(point)
        } else {
            Step::At(point)
        });
        steps.extend([Step::Angle(theta), Step::Fillet { radius }]);
    }
    let forms: Vec<_> = steps.iter().map(Step::form).collect();
    let ends = pncad::profile::chain_so_far(&forms)
        .1
        .map(|fault| fault.step);
    assert_eq!(ends, Some(steps.len()), "every step follows: {steps:?}");
    steps
}

/// **A straight leg to a point**, `line_to (x, y)`.
#[cfg(test)]
pub fn line_to(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(Point2::new(x, y)))
}

/// **A step no leg end takes**: an `at`, which is ill-typed after a
/// leg — the refused step the walk-back rows put after a chain.
#[cfg(test)]
pub fn ill_typed() -> Step<f64> {
    Step::At(Point2::new(0.1, 0.1))
}

/// **A last leg onto the start of a square**, from `(0, 0)`: every
/// leg of it by `line_to`, the last targeting `(0, 0)` by value.
#[cfg(test)]
pub fn square_onto_the_start() -> Vec<Step<f64>> {
    let mut steps = two_legs(0.0, 0.0);
    steps.extend([line_to(0.0, 0.01), line_to(0.0, 0.0)]);
    steps
}

/// **A 10 mm square chain from the origin, closed on its start**:
/// `start`, three `line_to` legs and a `line_to` the start — a closed
/// path loop the editor's rows are exercised on.
#[cfg(test)]
pub fn square_path() -> Vec<Step<f64>> {
    let mut steps = two_legs(0.0, 0.0);
    steps.extend([line_to(0.0, 0.01), Step::LineTo(Target::Start)]);
    steps
}

/// The vertices of [`square_onto_the_start`], and of every square the
/// rows below draw from `(0, 0)`.
#[cfg(test)]
pub fn square_vertices() -> Vec<[f64; 2]> {
    vec![[0.0, 0.0], [0.01, 0.0], [0.01, 0.01], [0.0, 0.01]]
}

/// **An unfinished chain that a straight close back to its start could
/// not finish**, and what the preview draws of it.
#[cfg(test)]
pub struct RefusedClose {
    /// The chain, every step of which replays.
    pub steps: Vec<Step<f64>>,
    /// The drawn loop's own vertices.
    pub vertices: Vec<[f64; 2]>,
    /// Whether the author's own last leg closes the drawn loop.
    pub closes: bool,
    /// Where the drawing ends, and the way the chain goes on there.
    pub tip: ([f64; 2], [f64; 2]),
}

/// **Every shape of close refused on its geometry**, from `(0, 0)`: a
/// last leg onto the start point, whose close would have no length, of a
/// chain that leaves its start by a leg (a triangle and a square) and of
/// one that writes a heading first; and a last leg with the start behind
/// it on its own line, whose close would run back along it.
#[cfg(test)]
pub fn geometry_refused_closes() -> Vec<RefusedClose> {
    let onto_the_start = |steps, vertices| RefusedClose {
        steps,
        vertices,
        closes: true,
        tip: ([0.0, 0.0], [1.0, 0.0]),
    };
    vec![
        onto_the_start(
            [two_legs(0.0, 0.0), vec![line_to(0.0, 0.0)]].concat(),
            vec![[0.0, 0.0], [0.01, 0.0], [0.01, 0.01]],
        ),
        onto_the_start(square_onto_the_start(), square_vertices()),
        onto_the_start(
            vec![
                Step::Start(Point2::new(0.0, 0.0)),
                Step::Angle(0.0),
                Step::Line(0.01),
                line_to(0.01, 0.01),
                line_to(0.0, 0.01),
                line_to(0.0, 0.0),
            ],
            square_vertices(),
        ),
        RefusedClose {
            steps: vec![
                Step::Start(Point2::new(0.0, 0.0)),
                line_to(0.005, 0.01),
                line_to(0.005, 0.0),
                line_to(0.01, 0.0),
            ],
            vertices: vec![[0.0, 0.0], [0.005, 0.01], [0.005, 0.0], [0.01, 0.0]],
            closes: false,
            tip: ([0.01, 0.0], [1.0, 0.0]),
        },
    ]
}

/// **Chains whose `line_to Start` is refused as tangent and whose
/// close the lattice spells another way**, from `(0, 0)`, each with
/// the vertex a refused step after it is crossed at:
///
/// - a close that would run straight on from the last leg
///   (`.tangent()` and `line_to Start`): back along a leg to `(0.01, 0)`, and
///   half way back toward the start from [`two_legs`];
/// - a close that would arrive continuing the entry's first side
///   (`line_to` the start declared tangent): [`two_legs`], then a leg
///   to `(-0.01, 0)`;
/// - a close that would do both (`.tangent()` and `line_to` the start
///   declared tangent): round a rectangle back to `(-0.01, 0)` on the line of
///   the first side, heading along it.
#[cfg(test)]
pub fn tangent_closes() -> Vec<(Vec<Step<f64>>, [f64; 2])> {
    let from_legs = |x, y| {
        let mut steps = two_legs(0.0, 0.0);
        steps.push(line_to(x, y));
        (steps, [x, y])
    };
    vec![
        (
            vec![
                Step::Start(Point2::new(0.0, 0.0)),
                line_to(0.01, 0.01),
                line_to(0.02, 0.0),
                line_to(0.01, 0.0),
            ],
            [0.01, 0.0],
        ),
        from_legs(0.005, 0.005),
        from_legs(-0.01, 0.0),
        (
            vec![
                Step::Start(Point2::new(0.0, 0.0)),
                line_to(0.01, 0.0),
                line_to(0.01, 0.01),
                line_to(-0.02, 0.01),
                line_to(-0.02, 0.0),
                line_to(-0.01, 0.0),
            ],
            [-0.01, 0.0],
        ),
    ]
}

/// **A fused entry and a chain after it**: `arc_fillet` about
/// `(0, -1)` from the start `(0, 0)`, its line arrival anchored at
/// `(0.01, 0.003)` by an `at` — which binds no start — then legs up and
/// across, and `last`.
#[cfg(test)]
pub fn fused_entry_then(last: Step<f64>) -> Vec<Step<f64>> {
    use pncad::profile::{ArcData, ArcSweep};
    vec![
        Step::ArcFillet {
            spec: ArcData::Center {
                c: Point2::new(0.0, -1.0),
                winding: ArcSweep::Cw,
                target: Target::Point(Point2::new(0.0, 0.0)),
            },
            radius: 0.001,
        },
        Step::At(Point2::new(0.01, 0.003)),
        line_to(0.01, 0.01),
        line_to(0.005, 0.01),
        last,
    ]
}

/// **Every tip state a straight close cannot be aimed from** — one an
/// unfinished chain can end on that no leg back to the start leaves
/// freely — read off the lattice table over the kernel's census of states
/// (`profile::test_support`): no `line_to` leaves it, or the one that
/// does runs only along a direction already bound. `Closed` refuses
/// `line_to` too, and is finished.
#[cfg(test)]
pub fn tips_no_close_is_aimed_from() -> Vec<TipState> {
    ::profile::test_support::every_state()
        .into_iter()
        .filter(|&state| {
            state != TipState::Closed
                && (matches!(state, TipState::DirectedPlain | TipState::DirectedIncoming)
                    || crate::sketch::admits_at(Some(state), Verb::LineTo).is_err())
        })
        .collect()
}

/// **A row of `count` copies of `body`** (D10 `[repetition]`): a fresh
/// index `k = index(count)` and one placement of `body` in its own space
/// slid `scalar(k)·pitch` along `axis` ([`pncad::pattern::linear_pattern`]).
/// Answers the document and the family's placement.
pub fn row_of_copies(
    doc: &Doc<ProfileProgram>,
    body: impl Into<pncad::document::Operand>,
    count: i64,
    (axis, pitch): (pncad::document::TargetAxis, f64),
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let index = crate::combine::fresh_index(doc);
    let declared = pncad::document::apply(
        doc,
        &pncad::pattern::index_decl(index.clone(), Formula::count(count), None),
        tol,
    )
    .expect("an index declares")
    .doc;
    let body = body.into();
    let space = declared
        .operand_space(&body)
        .unwrap_or(pncad::document::VarId::WORLD);
    let row = pncad::pattern::linear_pattern(
        &index,
        pncad::document::BodyRead::plain(body),
        pncad::document::Operand::Var(space),
        &[(pncad::pattern::RowDirection::Axis(axis), len(pitch))],
        None,
    )
    .expect("a length pitch");
    let (doc, row) = inserted(&declared, row, tol);
    // The index's binder yields the row (D10 `[repetition]`).
    let binder = doc.var_named(index.as_str()).expect("the index");
    let copy = doc.output(row, 0).expect("a placement defines its copy");
    let doc = pncad::document::apply(&doc, &pncad::pattern::yields_edit(binder, &[copy]), tol)
        .expect("the binder yields the row")
        .doc;
    (doc, row)
}

/// **`held` with `values` written over it**: each
/// value of `held` on a freedom `values` sets takes that number, keeping
/// its id; a freedom `values` sets that `held` holds no value on is
/// appended, for the door to refuse as the bundle's own
/// ([`pncad::document::MateFault::Overconstrained`]).
fn valued(
    held: Vec<pncad::document::Constraint<Formula>>,
    values: Vec<(pncad::document::Coord<pncad::document::Operand>, Formula)>,
) -> Vec<pncad::document::Constraint<Formula>> {
    use pncad::document::{Constraint, ConstraintId, Value};
    let mut values = values;
    let mut bundle: Vec<Constraint<Formula>> = held
        .into_iter()
        .map(|c| {
            let set = c
                .value()
                .and_then(|v| values.iter().position(|(coord, _)| *coord == v.coord));
            match set {
                Some(at) => {
                    let (coord, by) = values.remove(at);
                    Constraint::of_value(c.id, Value { coord, by })
                }
                None => c,
            }
        })
        .collect();
    bundle.extend((1..).zip(values).map(|(i, (coord, by))| {
        Constraint::of_value(ConstraintId::placeholder(i), Value { coord, by })
    }));
    bundle
}

/// **The product fault's commits** — the label and op of each act the
/// landed run's gather refusal offers ([`crate::recourse::offers`]),
/// read off `current`, a session's run while it is the committed
/// document's (`DocSession::whole_run`); one still being tried is left out
/// (`DocSession::tried_out`). Empty with no fault, and with no current
/// run.
pub fn product_commits(
    current: Option<crate::session::Current<'_>>,
) -> Vec<crate::recourse::Commit> {
    use crate::recourse::{Failure, Offer, offers};
    let Some(ran) = current.and_then(crate::session::Current::gather_refusal) else {
        return Vec::new();
    };
    offers(Failure::Run(ran))
        .drawn
        .into_iter()
        .filter_map(|offer| match offer {
            Offer::Commit(commit) => Some(*commit),
            Offer::Checking(_) => None,
            other => panic!("a product fault offers commits alone: {other:?}"),
        })
        .collect()
}

/// **What each of `current`'s check findings offers**, drawn, in report
/// order: a session's run while it is the committed document's
/// (`DocSession::whole_run`); `None` with no current run, or nothing
/// checked.
pub fn finding_offers(
    current: Option<crate::session::Current<'_>>,
) -> Option<Vec<Vec<crate::recourse::Offer>>> {
    use crate::recourse::{Failure, offers};
    let current = current?;
    current.checks()?;
    Some(
        current
            .findings()
            .map(|ran| offers(Failure::Run(ran)).drawn)
            .collect(),
    )
}

/// **The commits a refused batch offers** ([`crate::recourse::offers`]),
/// drawn, in order; a lead or words among them is the test's failure.
pub fn refusal_commits(refusal: &crate::session::Refusal) -> Vec<crate::recourse::Commit> {
    use crate::recourse::{Failure, Offer, offers};
    offers(Failure::Refused(refusal))
        .drawn
        .into_iter()
        .map(|offer| match offer {
            Offer::Commit(commit) => *commit,
            other => panic!("the refusal offers commits alone: {other:?}"),
        })
        .collect()
}

/// **Row `row` of the placement editor's mates, its seats on one line**:
/// each seat by its role (`on axis`) with what it holds, or that nothing
/// is picked, in the seated tools' line (`seats::picks_line`) — the
/// addresses the panel hangs on its swatches, for a row about what a
/// seat holds.
pub fn mate_line(
    editor: &crate::placement::PlacementEditor,
    row: usize,
    by: pncad::document::Speaker<'_>,
) -> pncad::document::Sentence {
    use crate::placement::SeatHolds;
    let two_seats = editor
        .rows()
        .get(row)
        .is_some_and(|mate| crate::placement::MateSeat::of(mate.kind()).len() == 2);
    crate::seats::picks_line(editor.seats(row, by).into_iter().map(|seat| {
        let role = match seat.word.filter(|_| two_seats) {
            Some(word) => format!("{} {word}", seat.side.name()),
            None => seat.side.name().to_owned(),
        };
        let held = match seat.holds {
            SeatHolds::Nothing(_) => None,
            SeatHolds::This(said, _) => Some(said),
        };
        (role, held)
    }))
}

/// The ends of a drawn plane's circle, and the foot and the tip of its
/// normal.
pub type DrawnPlane = (
    Vec<pncad::geom_core::Point3<f64>>,
    [pncad::geom_core::Point3<f64>; 2],
);

/// **A plane as it is drawn**: the ends of its circle's sides, and the foot
/// and the tip of its normal, whose arrowhead's four legs run back from the
/// tip. Of several planes, the last. `None` where `legs` is empty.
///
/// # Panics
///
/// Where the legs are not a plane's.
pub fn drawn_plane(legs: &[[f32; 3]]) -> Option<DrawnPlane> {
    let ends = |of: &[[f32; 3]]| -> Vec<_> {
        of.iter()
            .map(|&[x, y, z]| pncad::geom_core::Point3::new(x.into(), y.into(), z.into()))
            .collect()
    };
    let [rest @ .., _, _, _, _, _, _, _, _, _, _] = legs else {
        assert!(legs.is_empty(), "no plane: {legs:?}");
        return None;
    };
    let (head, normal) = legs[rest.len()..].split_at(8);
    assert!(
        head.chunks(2).all(|leg| leg[0] == normal[1]),
        "an arrowhead at the normal's tip: {normal:?} {head:?}"
    );
    // The circle's sides, each from the end of the one before.
    let sides = rest.chunks(2).rev();
    let joined = sides
        .clone()
        .zip(sides.skip(1))
        .take_while(|(side, before)| side[0] == before[1])
        .count();
    let circle = ends(&rest[rest.len().saturating_sub(2 * (joined + 1))..]);
    let normal = ends(normal);
    Some((circle, [normal[0], normal[1]]))
}

/// **An evaluation seam whose run is seen a state at a time, and can be
/// held where a node begins**: what a slow operation looks like, on any
/// machine at any speed.
///
/// A run is worked out when it is asked for, on one thread, so node after
/// node in the document's order; its states are kept, and a poll hands out
/// the newest, or the next one ([`Self::by_steps`]). While a node is held,
/// none after the one in which it runs is; a cancel then stops the run
/// before it.
#[cfg(test)]
#[derive(Clone, Default)]
pub struct PacedEvaluator(std::sync::Arc<std::sync::Mutex<Paced>>);

#[cfg(test)]
#[derive(Default)]
struct Paced {
    hold: Option<RecipeNodeId>,
    asked: Option<crate::evalseam::EvalRequest>,
    states: std::collections::VecDeque<crate::evalseam::EvalSeen>,
    stopped: bool,
    /// The held node, once the state in which it runs has been handed out.
    stands_at: Option<RecipeNodeId>,
    quiet: bool,
    by_steps: bool,
    /// Whether the held node, once it has begun, is finished by a run that
    /// another replaces, as an operation that nothing can stop is.
    finishes: bool,
    /// The last word of each run replaced, not handed out yet.
    replaced: std::collections::VecDeque<crate::evalseam::EvalSeen>,
}

#[cfg(test)]
impl Paced {
    /// The request's run from what is kept, stopped where the held node
    /// begins if `stop`. What one that is not stopped works out is kept once
    /// its last word is taken ([`Self::keeps`]).
    fn run(&mut self, stop: bool) {
        let Some(mut request) = self.asked.clone() else {
            return;
        };
        if !stop {
            request.kept.0 = request.kept.0.forked();
        }
        let state = |word| crate::evalseam::EvalSeen {
            generation: request.generation,
            doc: std::sync::Arc::clone(&request.doc),
            word,
            older: Vec::new(),
        };
        let (cancel, hold) = (pncad::document::CancelToken::new(), self.hold);
        let finishes = self.finishes;
        let states = std::sync::Mutex::new(Vec::new());
        let tell = |run: &pncad::document::Underway<f64>| {
            let word = crate::evalseam::Word::OnTheWay(run.clone());
            states.lock().expect("unpoisoned").push(state(word));
            let next = hold.and_then(|node| run.owed(node));
            let stops = match next {
                Some(Owed::Running) => true,
                Some(Owed::Queued) => !finishes,
                _ => false,
            };
            // From another thread: a cancel wakes who waits in the run, which
            // goes no further until this returns.
            if stop && stops && !cancel.is_canceled() {
                let stops = cancel.clone();
                std::thread::spawn(move || stops.cancel());
                while !cancel.is_canceled() {
                    std::thread::yield_now();
                }
            }
        };
        let watch = pncad::document::RunWatch::telling(&tell);
        let one = rayon::ThreadPoolBuilder::new().num_threads(1).build();
        let ran = one
            .expect("a pool of one thread")
            .install(|| crate::evalseam::run_once(&request, &cancel, &watch));
        self.stands_at = None;
        self.states = states.into_inner().expect("unpoisoned").into();
        (self.states).push_back(state(crate::evalseam::Word::Last(ran)));
    }

    /// The newest state of the run in hand, or the next.
    fn state(&mut self) -> Option<crate::evalseam::EvalSeen> {
        let paced = self;
        if paced.quiet || (paced.stands_at.is_some() && paced.stands_at == paced.hold) {
            return None;
        }
        let mut next = paced.states.pop_front()?;
        loop {
            paced.stands_at = match &next.word {
                crate::evalseam::Word::OnTheWay(run) if run.halted().is_none() => {
                    paced.hold.filter(|&node| runs(run, node))
                }
                _ => None,
            };
            if paced.by_steps || paced.stands_at.is_some() {
                break;
            }
            match paced.states.pop_front() {
                Some(later) => next = later,
                None => break,
            }
        }
        if paced.states.is_empty() {
            paced.keeps();
        }
        Some(next)
    }

    /// The run in hand is over: what it worked out is there for the next.
    fn keeps(&mut self) {
        if let Some(request) = self.asked.take()
            && !self.stopped
        {
            let (cancel, watch) = (
                pncad::document::CancelToken::new(),
                pncad::document::RunWatch::new(),
            );
            drop(crate::evalseam::run_once(&request, &cancel, &watch));
        }
    }
}

/// Whether `node` is being worked out in `run`.
#[cfg(test)]
fn runs(run: &pncad::document::Underway<f64>, node: RecipeNodeId) -> bool {
    run.owed(node) == Some(Owed::Running)
}

#[cfg(test)]
impl PacedEvaluator {
    /// One that hands out every state of a run, one a poll.
    pub fn by_steps() -> Self {
        let paced = Self::default();
        paced.0.lock().expect("unpoisoned").by_steps = true;
        paced
    }

    /// Hold every run where `node` begins; `None` lets them go on.
    pub fn hold(&self, node: Option<RecipeNodeId>) {
        self.0.lock().expect("unpoisoned").hold = node;
    }

    /// The held node, once it has begun, is finished by a run that another
    /// replaces.
    pub fn finishes(&self) {
        self.0.lock().expect("unpoisoned").finishes = true;
    }

    /// Whether the run in hand has come to the held node.
    pub fn stands(&self) -> bool {
        let paced = self.0.lock().expect("unpoisoned");
        paced.stands_at.is_some() && paced.stands_at == paced.hold
    }

    /// Hand nothing out while `quiet`: a run of which nothing has been seen.
    pub fn keep_quiet(&self, quiet: bool) {
        self.0.lock().expect("unpoisoned").quiet = quiet;
    }
}

#[cfg(test)]
impl crate::evalseam::EvalService for PacedEvaluator {
    fn submit(&mut self, request: crate::evalseam::EvalRequest) {
        let mut paced = self.0.lock().expect("unpoisoned");
        // The run that this one replaces is stopped where it is held.
        if paced.asked.is_some() && !paced.stopped {
            paced.run(true);
            if paced.finishes {
                let last = paced.states.pop_back();
                paced.replaced.extend(last);
            }
        }
        paced.asked = Some(request);
        paced.stopped = false;
        paced.run(false);
    }

    fn cancel(&mut self) {
        let mut paced = self.0.lock().expect("unpoisoned");
        if paced.asked.is_some() {
            paced.run(true);
            paced.stopped = true;
            let last = paced.states.pop_back();
            paced.states = last.into_iter().collect();
        }
    }

    fn poll(&mut self) -> Option<crate::evalseam::EvalSeen> {
        let mut paced = self.0.lock().expect("unpoisoned");
        if paced.asked.is_none() {
            paced.replaced.clear();
            return None;
        }
        let Some(mut seen) = paced.state() else {
            return paced.replaced.pop_front();
        };
        if !seen.is_last() {
            seen.older = std::mem::take(&mut paced.replaced).into();
        }
        Some(seen)
    }

    fn busy(&self) -> bool {
        self.0.lock().expect("unpoisoned").asked.is_some()
    }
}
