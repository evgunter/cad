//! **A coincidence proof is kept while what it read stands**
//! ([`editor_core::coincide::KeptProofs`]): it is the answer the door
//! would give now, and an edit asks again the rows that read what it
//! changed and no others.
//!
//! Each row here proves a document, makes one edit, and says which rows
//! are asked again and that the answers are those of a door with nothing
//! kept. `random_edits_…` does so over sequences of edits, and holds a
//! proof on a cut to the one on the whole document: over the shapes its
//! scenes have, and no others. That a cut holds all that the evaluator
//! says each node of it depends on is asserted in the cut itself, in a
//! debug build.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::num::NonZeroU32;

use crate::blocks::block;
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, fname, insert, len, step};

use editor_core::coincide::{
    self, KeptProofs, NamedCoincidence, Proof, Recourse, Rung, Unreplayed,
};
use editor_core::{
    Bodies, CancelToken, CapEnd, Coord, Dimension, DocEdit, DocRef, EvalOptions, Evaluation,
    Formula, FreeValue, FreeVar, Node, Operand, PartResolver, ProfileDoc, RecipeNodeId,
    ResolveFailure, ResolveFault, RoleSeg, SlotId, Stop, TargetAxis, VarDecl, VarId, VarName,
    witness::WitnessDatum,
};
use geom_core::{Tol, WorkAllowance};

/// A document's rows, each deciding node's in decision order, and those
/// at rest under their first copy's.
type Rows = Vec<(RecipeNodeId, Vec<NamedCoincidence>)>;

fn evaluated(doc: &ProfileDoc, opts: &EvalOptions) -> Evaluation<f64> {
    editor_core::evaluate(doc, None, &CancelToken::new(), opts, Tol::witness())
        .expect("nothing stopped the run")
}

/// The rows of `doc`, evaluated.
fn rows(doc: &ProfileDoc, opts: &EvalOptions) -> Rows {
    let ev = evaluated(doc, opts);
    let decided = ev
        .order
        .iter()
        .filter_map(|&node| Some((node, ev.stand(node).ok()?.coincidences().to_vec())))
        .filter(|(_, rows)| !rows.is_empty());
    let at_rest = crate::coincidence_door::at_rest_rows(doc, &ev)
        .into_iter()
        .map(|(node, row)| (node, vec![row]));
    decided.chain(at_rest).collect()
}

/// One document's rows, and what the door is asked them with.
struct Asked<'a> {
    doc: &'a ProfileDoc,
    rows: Rows,
    opts: EvalOptions,
    stop: Stop,
}

impl<'a> Asked<'a> {
    fn of(doc: &'a ProfileDoc) -> Self {
        Self::with(doc, &EvalOptions::default())
    }

    fn with(doc: &'a ProfileDoc, opts: &EvalOptions) -> Self {
        Self::rows(doc, rows(doc, opts), opts)
    }

    fn rows(doc: &'a ProfileDoc, rows: Rows, opts: &EvalOptions) -> Self {
        Self {
            doc,
            rows,
            opts: opts.clone(),
            stop: Stop::default(),
        }
    }

    /// The first row alone of each of `nodes`.
    fn firsts(doc: &'a ProfileDoc, nodes: &[RecipeNodeId], opts: &EvalOptions) -> Self {
        let mut rows = rows(doc, opts);
        rows.retain(|(node, _)| nodes.contains(node));
        for (_, rows) in &mut rows {
            rows.truncate(1);
        }
        assert_eq!(rows.len(), nodes.len(), "each node decides a row");
        Self::rows(doc, rows, opts)
    }

    fn lent(&self) -> Vec<(RecipeNodeId, &[NamedCoincidence])> {
        self.rows
            .iter()
            .map(|(node, rows)| (*node, &rows[..]))
            .collect()
    }

    fn proved(&self, kept: &KeptProofs) -> Vec<Vec<Proof>> {
        coincide::prove_keeping(
            self.doc,
            &self.lent(),
            self.opts.resolver.as_ref(),
            Tol::witness(),
            &self.stop,
            kept,
        )
        .expect("an uncanceled door")
    }

    /// The places of the rows that nothing kept answers.
    fn unkept(&self, kept: &KeptProofs) -> Vec<(usize, usize)> {
        coincide::proved_already(
            self.doc,
            &self.lent(),
            self.opts.resolver.as_ref(),
            Tol::witness(),
            &self.stop,
            kept,
        )
        .iter()
        .enumerate()
        .flat_map(|(n, proofs)| {
            (proofs.iter().enumerate())
                .filter(|(_, proof)| proof.is_none())
                .map(move |(k, _)| (n, k))
        })
        .collect()
    }

    /// Every row's place.
    fn all(&self) -> Vec<(usize, usize)> {
        (0..self.rows.len())
            .flat_map(|n| (0..self.rows[n].1.len()).map(move |k| (n, k)))
            .collect()
    }
}

/// **The rows of `after` that `before`'s proofs do not answer**, each
/// then proved: what the door says of `after` is what it says with
/// nothing kept, and `before` asked again, as by an undo, asks nothing
/// and is answered as it was.
fn asked_after(before: &Asked<'_>, after: &Asked<'_>) -> Vec<(usize, usize)> {
    let kept = KeptProofs::default();
    let first = before.proved(&kept);
    assert_eq!(before.unkept(&kept), vec![], "every answer is kept");
    let again = after.unkept(&kept);
    let fresh = after.proved(&KeptProofs::default());
    assert_eq!(
        after.proved(&kept),
        fresh,
        "a kept answer is the answer now"
    );
    assert_eq!(before.unkept(&kept), vec![], "an undo proves nothing");
    assert_eq!(before.proved(&kept), first);
    again
}

fn name(name: &'static str) -> VarName {
    VarName::from_static(name)
}

fn named(var: &'static str) -> Formula {
    Formula::named(name(var), Dimension::Length)
}

fn edited(doc: &ProfileDoc, edit: DocEdit<editor_core::ProfileProgram>) -> ProfileDoc {
    step(doc.clone(), edit).0
}

fn set(doc: &ProfileDoc, var: &'static str, value: f64) -> ProfileDoc {
    edited(
        doc,
        DocEdit::SetVarValue {
            var: name(var).into(),
            value: FreeValue::Continuous(value),
        },
    )
}

/// `node`'s length at `slot` written `to`.
fn write(doc: &ProfileDoc, node: RecipeNodeId, slot: SlotId, to: Formula) -> ProfileDoc {
    edited(
        doc,
        DocEdit::SetParam {
            node,
            slot,
            value: to.into(),
            fresh: Vec::new(),
        },
    )
}

/// A copy of `body` in `of`'s space at `by` along its axes, by values
/// alone.
fn by_values(
    doc: ProfileDoc,
    body: RecipeNodeId,
    of: RecipeNodeId,
    by: [Formula; 3],
) -> (ProfileDoc, RecipeNodeId) {
    let values = [
        Coord::slide(TargetAxis::X),
        Coord::slide(TargetAxis::Y),
        Coord::slide(TargetAxis::Z),
    ];
    let placed = editor_core::Placed::of(&doc, Vec::new(), values.into_iter().zip(by).collect());
    let source = fixture::body_read(&doc, body.into());
    let target = Operand::Var(fixture::space(&doc, of));
    insert(
        doc,
        Node::place(
            editor_core::BodyRead::plain(source),
            target,
            placed.bundle(),
        ),
    )
}

/// The cap at `end` of the block `extrude`, read in `body`, a copy of it
/// or itself.
fn cap(doc: &ProfileDoc, body: RecipeNodeId, extrude: RecipeNodeId, end: CapEnd) -> Operand {
    Operand::select(
        body,
        vec![fname(
            extrude,
            editor_core::test_support::cap_role(doc, extrude, end, geom_core::Tol::witness()),
        )],
    )
}

/// A copy of the block `body` resting by one mate on the top of `on`, a
/// copy of a block or the block itself, slid `x` along it.
fn resting(
    doc: ProfileDoc,
    body: RecipeNodeId,
    (on, extrude): (RecipeNodeId, RecipeNodeId),
    x: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let source = editor_core::BodyRead::plain(fixture::body_read(&doc, body.into()));
    let (doc, placed) = insert(doc, fixture::stood(source));
    let mate = fixture::rest(
        cap(&doc, body, body, CapEnd::Start),
        cap(&doc, on, extrude, CapEnd::End),
    );
    let values = [
        (Coord::slide(TargetAxis::X), len(x)),
        (
            Coord::slide(TargetAxis::Y),
            Formula::zero(Dimension::Length),
        ),
        (Coord::SPIN, Formula::zero(Dimension::Angle)),
    ];
    let (doc, _) = fixture::mated(doc, placed, mate, &values);
    (doc, placed)
}

/// The union of `members`.
fn united(doc: ProfileDoc, members: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let members = members.iter().map(|&m| m.into()).collect();
    insert(
        doc,
        Node::Union {
            members: Bodies::spelled(members),
        },
    )
}

/// A block standing on another by its values, and their union.
#[derive(Clone, Copy)]
struct Stack {
    base: RecipeNodeId,
    upper: RecipeNodeId,
    placed: RecipeNodeId,
    union: RecipeNodeId,
}

fn stack(doc: ProfileDoc, depth: Formula, by: [Formula; 3]) -> (ProfileDoc, Stack) {
    let (doc, base) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let doc = write(&doc, base, SlotId::Distance, depth);
    let (doc, upper) = block(doc, (0.25, 0.75), (0.25, 0.75), 0.5);
    let (doc, placed) = by_values(doc, upper, base, by);
    let (doc, union) = united(doc, &[base, placed]);
    let stack = Stack {
        base,
        upper,
        placed,
        union,
    };
    (doc, stack)
}

/// `doc` with the free length `var` at `value`.
fn declared(doc: &ProfileDoc, var: &'static str, value: f64) -> ProfileDoc {
    edited(
        doc,
        DocEdit::DeclareVar {
            name: name(var),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, value)),
        },
    )
}

/// **Two stacks, each at a variable of its own**: `h` and `k` are how
/// deep each lower block is and how high its upper one stands, so each
/// rests whatever they are.
fn stacks() -> (ProfileDoc, Stack, Stack) {
    let doc = ProfileDoc::empty_derived("kept-two-stacks", Tol::witness());
    let doc = declared(&declared(&doc, "h", 1.0), "k", 1.0);
    let doc = declared(&doc, "off", 0.0);
    let (doc, one) = stack(doc, named("h"), [named("off"), len(0.0), named("h")]);
    let (doc, two) = stack(doc, named("k"), [len(0.0), len(0.0), named("k")]);
    (doc, one, two)
}

/// The variable the depth of the block `extrude` is.
fn depth(doc: &ProfileDoc, extrude: RecipeNodeId) -> editor_core::VarId {
    match doc.node(extrude) {
        Some(Node::Extrude { distance, .. }) => *distance,
        other => panic!("a block is an extrude, not {other:?}"),
    }
}

/// The first row asked.
const ONE: (usize, usize) = (0, 0);

/// **An edit asks again the rows that read what it changed, and no
/// others**: the variable one stack stands at, and nothing where the edit
/// is beside them both.
#[test]
fn an_edit_asks_again_the_rows_that_read_it_and_no_others() {
    let opts = EvalOptions::default();
    let (doc, one, two) = stacks();
    let (doc, lone) = block(doc, (5.0, 6.0), (0.0, 1.0), 1.0);
    let both = [one.union, two.union];
    let before = Asked::firsts(&doc, &both, &opts);

    let read = set(&doc, "h", 2.0);
    let after = Asked::firsts(&read, &both, &opts);
    assert_eq!(
        asked_after(&before, &after),
        vec![ONE],
        "what one stack reads"
    );

    let mut beside = write(&doc, lone, SlotId::Distance, len(3.0));
    beside = edited(
        &beside,
        DocEdit::RenameVar {
            var: name("h").into(),
            name: Some(name("height")),
        },
    );
    beside = edited(
        &beside,
        DocEdit::SetLabel {
            node: one.base,
            label: Some(editor_core::Label::new("base").expect("a label")),
        },
    );
    beside = edited(
        &beside,
        DocEdit::SetVarUnit {
            var: name("height").into(),
            unit: crate::edit_refusal_recourse::mm(),
        },
    );
    beside = place(beside, lone);
    let after = Asked::firsts(&beside, &both, &opts);
    assert_eq!(asked_after(&before, &after), vec![], "beside them both");
}

fn place(doc: ProfileDoc, body: RecipeNodeId) -> ProfileDoc {
    fixture::place(doc, body).0
}

/// **A number is compared by its bits**: `0.0` and `-0.0` are equal and
/// are two numbers.
#[test]
fn a_number_is_compared_by_its_bits() {
    let opts = EvalOptions::default();
    let (doc, one, _) = stacks();
    let negative = set(&doc, "off", -0.0);
    assert_eq!(doc, negative, "the premise: the two are equal as values");
    let (before, after) = (
        Asked::firsts(&doc, &[one.union], &opts),
        Asked::firsts(&negative, &[one.union], &opts),
    );
    assert_eq!(asked_after(&before, &after), vec![ONE]);
}

/// **A sketch's witness is among what a proof reads**, the row's own
/// profile's and no other's.
#[test]
fn a_witness_is_what_the_row_that_holds_it_reads() {
    let opts = EvalOptions::default();
    let (doc, one, _) = stacks();
    let (doc, lone) = block(doc, (5.0, 6.0), (0.0, 1.0), 1.0);
    let profile = |of: RecipeNodeId| match doc.node(of) {
        Some(Node::Extrude { profile, .. }) => {
            doc.var(*profile)
                .and_then(|var| var.def().output())
                .expect("a profile's output")
                .0
        }
        other => panic!("a block is an extrude, not {other:?}"),
    };
    let witnessed = |of| {
        edited(
            &doc,
            DocEdit::ReWitness {
                node: profile(of),
                witness: WitnessDatum {
                    schema: 1,
                    bytes: vec![7],
                },
            },
        )
    };
    let before = Asked::firsts(&doc, &[one.union], &opts);
    for (of, again) in [(one.base, vec![ONE]), (lone, vec![])] {
        let doc = witnessed(of);
        let after = Asked::rows(&doc, before.rows.clone(), &opts);
        assert_eq!(asked_after(&before, &after), again);
    }
}

/// **The tolerance a document records is among what a proof reads.**
#[test]
fn a_documents_tolerance_is_what_every_row_reads() {
    let (doc, one, _) = stacks();
    let opts = EvalOptions::default();
    let before = Asked::firsts(&doc, &[one.union], &opts);
    let other = edited(
        &doc,
        DocEdit::SetTolerance {
            eps: doc.epsilon() * 2.0,
        },
    );
    let after = Asked::rows(&other, before.rows.clone(), &opts);
    assert_eq!(asked_after(&before, &after), vec![ONE]);
}

/// **What a proof may spend is among what it is handed**: the member
/// budget and the work allowance. One that ran out under a small budget
/// says nothing of a larger.
#[test]
fn a_proof_under_other_limits_is_another() {
    let (doc, one, _) = stacks();
    let opts = EvalOptions::default();
    let before = Asked::firsts(&doc, &[one.union], &opts);
    let with = |stop| Asked {
        stop,
        ..Asked::rows(&doc, before.rows.clone(), &opts)
    };
    let none = with(Stop {
        member_budget: 0,
        ..Stop::default()
    });
    assert_eq!(asked_after(&none, &before), vec![ONE]);
    let twice = with(Stop {
        allowance: WorkAllowance::times(NonZeroU32::new(2).expect("two")),
        ..Stop::default()
    });
    assert_eq!(asked_after(&before, &twice), vec![ONE]);
}

/// **A canceled proof is not kept**, and one that was answered before
/// the cancel is.
#[test]
fn a_canceled_proof_is_not_kept() {
    let (doc, one, _) = stacks();
    let opts = EvalOptions::default();
    let mut asked = Asked::firsts(&doc, &[one.union], &opts);
    let kept = KeptProofs::default();
    asked.stop.cancel.cancel();
    let stopped = coincide::prove_keeping(
        asked.doc,
        &asked.lent(),
        None,
        Tol::witness(),
        &asked.stop,
        &kept,
    );
    assert!(stopped.is_err(), "the premise: the door was canceled");
    asked.stop = Stop::default();
    assert_eq!(asked.unkept(&kept), vec![ONE]);
}

/// **Whether a variable has a name is read by the edit a finding offers**
/// ([`Recourse::OneVariable`]'s `to_named`), and by nothing else: the name
/// itself is said from the document of now.
#[test]
fn a_name_is_read_where_an_edit_is_offered() {
    let opts = EvalOptions::default();
    let (doc, [a, _, _], union) = flush();
    let offered = |asked: &Asked<'_>| match &asked.proved(&KeptProofs::default())[0][0] {
        Proof::Unproven {
            recourse: Recourse::OneVariable { to, to_named, .. },
            ..
        } => (*to, *to_named),
        other => panic!("the flush tops ask for one variable: {other:?}"),
    };
    let before = Asked::firsts(&doc, &[union], &opts);
    assert!(!offered(&before).1, "neither depth has a name");
    let calls = |called| {
        edited(
            &doc,
            DocEdit::RenameVar {
                var: depth(&doc, a).into(),
                name: Some(name(called)),
            },
        )
    };
    let (depth_named, renamed) = (calls("depth"), calls("height"));
    let named = Asked::firsts(&depth_named, &[union], &opts);
    assert_eq!(offered(&named), (depth(&doc, a), true));
    assert_eq!(asked_after(&before, &named), vec![ONE]);
    let renamed = Asked::firsts(&renamed, &[union], &opts);
    assert_eq!(asked_after(&named, &renamed), vec![], "another name");
}

/// **Two blocks of one height standing on a floor by a mate each, side by
/// side, and their union**, whose first row is their two tops: one plane
/// by two equal numbers. The two blocks' and the floor's extrudes, and
/// the union.
fn flush() -> (ProfileDoc, [RecipeNodeId; 3], RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("kept-flush-tops", Tol::witness());
    let (doc, floor) = block(doc, (-1.0, 3.0), (-1.0, 2.0), 0.5);
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, on_a) = resting(doc, a, (floor, floor), 0.0);
    let (doc, on_b) = resting(doc, b, (floor, floor), 1.0);
    let (doc, union) = united(doc, &[on_a, on_b]);
    (doc, [a, b, floor], union)
}

/// **Which slot reads a variable is asked of the whole document**: the
/// edit offered moves the one slot that reads it, so a second reader
/// anywhere, which no cell of the row reads, asks the row again.
#[test]
fn a_second_reader_of_a_variable_asks_again_the_row_that_offers_it() {
    let opts = EvalOptions::default();
    let (doc, [a, b, _], union) = flush();
    let mut doc = block(doc, (8.0, 9.0), (0.0, 1.0), 3.0).0;
    let lone = fixture::newest(&doc);
    for (of, called) in [(a, "a"), (b, "b")] {
        let rename = DocEdit::RenameVar {
            var: depth(&doc, of).into(),
            name: Some(name(called)),
        };
        doc = edited(&doc, rename);
    }
    let before = Asked::firsts(&doc, &[union], &opts);
    let reads = write(&doc, lone, SlotId::Distance, named("b"));
    let after = Asked::firsts(&reads, &[union], &opts);
    assert_eq!(asked_after(&before, &after), vec![ONE]);
}

/// **What rests on a copy is asked of the whole document**: a mate is not
/// tried on a copy that a proven row reads, though the proven row is
/// another union's.
#[test]
fn a_row_proven_on_a_copy_asks_again_the_row_that_would_mate_it() {
    let opts = EvalOptions::default();
    let doc = ProfileDoc::empty_derived("kept-a-stack-at-numbers", Tol::witness());
    let (doc, at_numbers) = stack(doc, len(1.0), [len(0.0), len(0.0), len(1.0)]);
    let (doc, third) = block(doc, (0.25, 0.75), (0.25, 0.75), 0.5);
    let before = Asked::firsts(&doc, &[at_numbers.union], &opts);
    let (doc, on_top) = resting(
        doc.clone(),
        third,
        (at_numbers.placed, at_numbers.upper),
        0.0,
    );
    let (doc, union) = united(doc, &[at_numbers.placed, on_top]);
    let after = Asked::firsts(&doc, &[at_numbers.union, union], &opts);
    assert_eq!(asked_after(&before, &after), vec![(0, 0), (1, 0)]);
}

/// **What the mates state is asked of the whole document**: a third block
/// mated onto the face a corner lies on joins that face's class, though
/// the row reads neither the block nor its mate.
#[test]
fn a_mate_elsewhere_asks_again_the_row_it_states_a_pose_of() {
    let opts = EvalOptions::default();
    let (doc, one, _) = stacks();
    let corner = |doc| {
        let mut asked = Asked::firsts(doc, &[one.union], &opts);
        let ev = evaluated(doc, &opts);
        let rows = &ev.value(one.union).expect("the union").coincidences;
        asked.rows[0].1 = vec![
            rows.iter()
                .find(|row| row.relation == topo::Relation::OnCarrier)
                .expect("a corner on the top")
                .clone(),
        ];
        asked
    };
    let (doc, third) = block(doc, (0.25, 0.75), (0.25, 0.75), 0.5);
    let before = corner(&doc);
    let (doc, _) = resting(doc.clone(), third, (one.base, one.base), 5.0);
    assert_eq!(asked_after(&before, &corner(&doc)), vec![ONE]);
}

/// A resolver that answers every reference alike, whatever it pins: a
/// store that broke its word, which a kept answer does not take.
#[derive(Debug)]
struct Lends(Result<ProfileDoc, (ResolveFault, &'static str)>);

impl PartResolver for Lends {
    fn resolve(&self, _: &DocRef, _: Tol) -> Result<ProfileDoc, ResolveFailure> {
        self.0
            .clone()
            .map_err(|(fault, said)| ResolveFailure::new(fault, said))
    }
}

/// The part: one block, `depth` deep, in its world.
fn part(depth: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("kept-part", Tol::witness());
    let (doc, body) = block(doc, (0.0, 1.0), (0.0, 1.0), depth);
    fixture::assemble_world_copies(place(doc, body))
}

/// **A part is compared as the document that was read**, and not as the
/// reference that names it; and a refusal by the rule that failed and by
/// what the resolver said.
#[test]
fn a_part_is_compared_as_the_document_that_was_read() {
    let mut store = PartStore::new();
    let part_ref = store.insert(part(1.0), Tol::witness());
    let doc = ProfileDoc::empty_derived("kept-host", Tol::witness());
    let (doc, _) = insert(doc, fixture::mated_instance(part_ref));
    let (doc, upper) = insert(doc, fixture::mated_instance(part_ref));
    let opts = with_resolver(store);
    let up = editor_core::test_support::shift([0.0, 0.0, 1.0]);
    let doc = fixture::pin(doc, upper, &up, &opts);
    let doc = fixture::assemble_world_copies(doc);
    let rest = rows(&doc, &opts)
        .into_iter()
        .find(|(_, rows)| rows[0].relation == topo::Relation::SameOpposite)
        .expect("the two copies touch");
    let rests = || vec![rest.clone()];
    let before = Asked::rows(&doc, rests(), &opts);
    assert!(
        matches!(
            &before.proved(&KeptProofs::default())[0][0],
            Proof::Unproven { residual, .. } if residual.replay == Unreplayed::Numeric
        ),
        "the premise: the part is read, and its depth is a number typed twice"
    );
    let by = |answer| EvalOptions {
        resolver: Some(std::sync::Arc::new(Lends(answer))),
        ..EvalOptions::default()
    };
    let asked = |opts: &EvalOptions| Asked::rows(&doc, rests(), opts);
    let same = by(Ok(part(1.0)));
    assert_eq!(
        asked_after(&before, &asked(&same)),
        vec![],
        "the same document"
    );
    let deeper = by(Ok(part(2.0)));
    assert_eq!(asked_after(&before, &asked(&deeper)), vec![ONE], "another");
    let none = EvalOptions::default();
    assert_eq!(
        asked_after(&before, &asked(&none)),
        vec![ONE],
        "no resolver"
    );
    let (gone, moved, renamed) = (
        by(Err((ResolveFault::NotHeld, "gone"))),
        by(Err((ResolveFault::EpsilonSeam, "gone"))),
        by(Err((ResolveFault::NotHeld, "lost"))),
    );
    assert_eq!(asked_after(&before, &asked(&gone)), vec![ONE], "a refusal");
    assert_eq!(asked_after(&asked(&gone), &asked(&gone)), vec![]);
    assert_eq!(asked_after(&asked(&gone), &asked(&moved)), vec![ONE]);
    assert_eq!(asked_after(&asked(&gone), &asked(&renamed)), vec![ONE]);
}

/// **Whether the node that decided a row stands on a part is asked of the
/// whole document**: its cells are on none, and a third member is.
#[test]
fn a_member_on_a_part_asks_again_the_rows_of_its_union() {
    let mut store = PartStore::new();
    let part_ref = store.insert(part(1.0), Tol::witness());
    let opts = with_resolver(store);
    let (doc, one, _) = stacks();
    let before = Asked::firsts(&doc, &[one.union], &opts);
    let target = Operand::Var(fixture::space(&doc, one.base));
    let (doc, instance) = insert(
        doc.clone(),
        Node::instantiate_part(part_ref, target, editor_core::stand().bundle()),
    );
    let far = editor_core::test_support::shift([9.0, 0.0, 0.0]);
    let doc = fixture::pin(doc, instance, &far, &opts);
    let doc = edited(
        &doc,
        DocEdit::SetMembers {
            node: one.union,
            members: Bodies::spelled(vec![one.base.into(), one.placed.into(), instance.into()]),
        },
    );
    let after = Asked::rows(&doc, before.rows.clone(), &opts);
    assert_eq!(asked_after(&before, &after), vec![ONE]);
    assert!(matches!(
        &after.proved(&KeptProofs::default())[0][0],
        Proof::Unproven { residual, .. } if residual.replay == Unreplayed::ThroughAPart
    ));
}

/// **What the copies of a post are made over**: `i` has two values and
/// `j`, the index after it, `inner`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Over {
    /// `None` for a binder of one index.
    inner: Option<i64>,
    /// Which of the two the post's place reads.
    reads: (bool, bool),
}

/// **How the copies are read.**
#[derive(Clone, Copy, Debug)]
enum Read {
    /// Every one of them, in one union with the slab.
    Whole,
    /// One, by its place.
    Member,
    /// Each in a union of its own, in the binder, which yields the unions
    /// where it says so and nothing where not.
    Within { yielded: bool },
}

/// A slab and a post, copied on it over a binder, and what unites them.
struct Posts {
    doc: ProfileDoc,
    slab: RecipeNodeId,
    post: RecipeNodeId,
    copies: RecipeNodeId,
    union: RecipeNodeId,
    /// The binder's indices.
    indices: Vec<VarId>,
}

/// The read of `body` a node in its binder writes: of its own member,
/// where the binder yields it.
fn here(doc: &ProfileDoc, body: RecipeNodeId) -> editor_core::BodyRead<Formula> {
    let yielded = doc.output(body, 0).and_then(|out| doc.yielding(out));
    match yielded {
        Some(_) => fixture::member_here(doc, Operand::Node(body)),
        None => editor_core::BodyRead::plain(Operand::Node(body)),
    }
}

/// `solids(body) = 1`, asserted.
fn asserted(doc: ProfileDoc, body: RecipeNodeId) -> ProfileDoc {
    let of = Operand::source(here(&doc, body));
    let (doc, measure) = insert(
        doc,
        Node::measure(&editor_core::MeasurePrimitive::Solids { of }),
    );
    let value = fixture::value_of(&doc, measure);
    let claim = editor_core::Claim::Value {
        value,
        bound: Formula::count(1),
        relation: editor_core::AssertionRelation::Equal,
    };
    insert(doc, Node::Assertion(claim)).0
}

fn posts(over: Over, read: Read) -> Posts {
    let doc = ProfileDoc::empty_derived("kept-posts-over-a-binder", Tol::witness());
    let doc = declared(&doc, "h", 1.0);
    let (doc, slab) = block(doc, (-1.0, 9.0), (-1.0, 9.0), 1.0);
    let doc = write(&doc, slab, SlotId::Distance, named("h"));
    let (doc, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (mut doc, i) = fixture::index(doc, "i", 2);
    let mut indices = vec![i];
    if let Some(inner) = over.inner {
        let (more, j) = fixture::index_of(doc, "j", Formula::count(inner), Some(i));
        doc = more;
        indices.push(j);
    }
    let by = |index: Option<&VarId>, reads: bool| match index {
        Some(&index) if reads => {
            Formula::mul(fixture::scalar_of(index), len(3.0)).expect("a length")
        }
        _ => len(0.0),
    };
    let at = [
        by(indices.first(), over.reads.0),
        by(indices.get(1), over.reads.1),
        named("h"),
    ];
    let (doc, copies) = by_values(doc, post, slab, at);
    let slab_read = editor_core::BodyRead::plain(Operand::Node(slab));
    let (doc, with) = match read {
        Read::Whole => {
            let all = editor_core::BodyRead::plain(Operand::Node(copies));
            (fixture::yielded(doc, copies), editor_core::Spell::all(all))
        }
        Read::Member => {
            let place = indices.iter().map(|_| Formula::count(0)).collect();
            let one = editor_core::BodyRead::indexed(Operand::Node(copies), place);
            (fixture::yielded(doc, copies), editor_core::Spell::One(one))
        }
        Read::Within { .. } => {
            let one = editor_core::BodyRead::plain(Operand::Node(copies));
            (doc, editor_core::Spell::One(one))
        }
    };
    let members = Bodies::Spelled(vec![editor_core::Spell::One(slab_read), with]);
    let (doc, union) = insert(doc, Node::Union { members });
    let doc = match read {
        Read::Within { yielded: true } => {
            // What is yielded is made of the union, and no row reads it.
            let (doc, moved) = by_values(doc, union, slab, [len(20.0), len(0.0), len(0.0)]);
            fixture::yielded(doc, moved)
        }
        Read::Within { yielded: false } => asserted(doc, union),
        Read::Whole | Read::Member => doc,
    };
    Posts {
        doc,
        slab,
        post,
        copies,
        union,
        indices,
    }
}

/// The rests among `asked`'s rows, `each` of them at each node.
fn rests(asked: &mut Asked<'_>, each: usize) {
    asked.rows.retain_mut(|(_, rows)| {
        rows.retain(|row| row.relation == topo::Relation::SameOpposite);
        rows.truncate(each);
        !rows.is_empty()
    });
}

/// Every way [`posts`] are made and read.
fn every_binder() -> Vec<(Over, Read)> {
    let reads = [
        Read::Whole,
        Read::Member,
        Read::Within { yielded: true },
        Read::Within { yielded: false },
    ];
    let overs = [
        (None, (true, false)),
        (Some(1), (true, false)),
        (Some(1), (false, true)),
        (Some(1), (true, true)),
    ];
    (overs.into_iter())
        .flat_map(|(inner, over)| reads.map(|read| (Over { inner, reads: over }, read)))
        .collect()
}

/// The fast one: a yield that leaves an index of its binder unread, its
/// one rest.
#[test]
fn a_binder_with_an_index_unread_is_cut_whole() {
    let over = Over {
        inner: Some(1),
        reads: (true, false),
    };
    let posts = posts(over, Read::Member);
    let mut asked = Asked::firsts(&posts.doc, &[posts.union], &EvalOptions::default());
    rests(&mut asked, 1);
    assert_eq!(asked.all().len(), 1, "the premise");
    let whole = asked.proved(&KeptProofs::uncut());
    assert!(matches!(whole[0][0], Proof::Structural(_)), "{whole:?}");
    assert_eq!(asked.proved(&KeptProofs::default()), whole);
}

/// **A yield is cut with every index of its binder**, whichever it reads,
/// and what stands in a binder is cut with what lets it stand: the binder
/// yields something, or an assertion stands in it. Read whole, one member
/// by its place, or in the binder itself, a proof says on its cut what it
/// says on the document.
#[test]
fn what_a_binder_makes_is_proved_on_a_cut_as_on_the_document() {
    for (over, read) in every_binder() {
        let posts = posts(over, read);
        let mut asked = Asked::of(&posts.doc);
        rests(&mut asked, 1);
        assert!(!asked.all().is_empty(), "{over:?} {read:?}: the premise");
        let whole = asked.proved(&KeptProofs::uncut());
        assert!(
            (whole.iter().flatten()).all(|proof| matches!(proof, Proof::Structural(_))),
            "{over:?} {read:?}: the premise: {whole:?}"
        );
        assert_eq!(
            asked.proved(&KeptProofs::default()),
            whole,
            "{over:?} {read:?}"
        );
    }
}

/// **A binder's indices are what every row on its yield reads**: one
/// declared after them asks the rows again, though nothing that the yield
/// reads is written otherwise. So does an assertion that lets a binder
/// stand.
#[test]
fn an_index_elsewhere_in_the_binder_asks_again_the_rows_of_its_yield() {
    let over = Over {
        inner: None,
        reads: (true, false),
    };
    let posts = posts(over, Read::Whole);
    let i = posts.indices[0];
    let (more, j) = fixture::index_of(posts.doc.clone(), "j", Formula::count(1), Some(i));
    let mut before = Asked::of(&posts.doc);
    let mut after = Asked::of(&more);
    rests(&mut before, 1);
    rests(&mut after, 1);
    assert_eq!(asked_after(&before, &after), after.all(), "one index more");
    let twice = fixture::recount(more.clone(), j, Formula::count(2));
    let mut last = Asked::of(&twice);
    rests(&mut last, 1);
    assert_eq!(asked_after(&after, &last), last.all(), "its count");
}

/// **A list that leaves a member out is another list** to a row that
/// reads what is made of it: a block standing on the slab, beside the
/// copies, united with the slab and the copies less one. The copy left
/// out, by a number or by a variable, another left out in its place, and
/// that variable set, each ask the row again, and it is proved as on the
/// whole document. The copy put back, nothing is asked. Red if a left-out
/// key is compared by nothing, or its variable is not in the cut.
#[test]
fn a_member_left_out_of_a_list_asks_again_the_rows_of_its_union() {
    let over = Over {
        inner: None,
        reads: (true, false),
    };
    let posts = posts(over, Read::Whole);
    let beside = [len(6.0), len(6.0), named("h")];
    let (doc, stands) = by_values(posts.doc.clone(), posts.post, posts.slab, beside);
    let (doc, outer) = united(doc, &[posts.union, stands]);
    let doc = edited(
        &doc,
        DocEdit::DeclareVar {
            name: name("out"),
            def: VarDecl::Free(FreeVar::Count { value: 0 }),
        },
    );
    let one = |node| editor_core::BodyRead::plain(Operand::Node(node));
    let less = |doc: &ProfileDoc, keys: Vec<Vec<Formula>>| {
        let copies = editor_core::Spell::less(one(posts.copies), keys);
        let members = vec![editor_core::Spell::One(one(posts.slab)), copies];
        let members = Bodies::Spelled(members);
        edited(
            doc,
            DocEdit::SetMembers {
                node: posts.union,
                members,
            },
        )
    };
    let by_a_number = |at| less(&doc, vec![vec![Formula::count(at)]]);
    let by_a_variable = less(
        &doc,
        vec![vec![Formula::named(name("out"), Dimension::Count)]],
    );
    let set = edited(
        &by_a_variable,
        DocEdit::SetVarValue {
            var: name("out").into(),
            value: FreeValue::Count(1),
        },
    );
    let steps = [
        ("left out", &doc, &by_a_number(0)),
        ("the other", &by_a_number(0), &by_a_number(1)),
        ("by a variable", &by_a_number(0), &by_a_variable),
        ("the variable set", &by_a_variable, &set),
    ];
    let asked = |doc| {
        let mut asked = Asked::of(doc);
        asked.rows.retain(|(node, _)| *node == outer);
        rests(&mut asked, 1);
        assert_eq!(asked.all().len(), 1, "the premise: it stands on the slab");
        asked
    };
    for (what, before, after) in steps {
        let (before, after) = (asked(before), asked(after));
        assert_eq!(asked_after(&before, &after), after.all(), "{what}");
        let whole = after.proved(&KeptProofs::uncut());
        assert!(matches!(whole[0][0], Proof::Structural(_)), "{what}");
        assert_eq!(after.proved(&KeptProofs::default()), whole, "{what}");
    }
    // Put back, the list is the one that was proved.
    let kept = KeptProofs::default();
    asked(&doc).proved(&kept);
    let out = by_a_number(0);
    asked(&out).proved(&kept);
    let back = less(&out, Vec::new());
    assert_eq!(asked(&back).unkept(&kept), vec![], "put back");
}

/// A disc of radius a half and one deep in `r`: its profile, the body and
/// its wall.
fn disc(r: &mut crate::corpus::Recorder) -> (RecipeNodeId, editor_core::StableName) {
    let profile = r.insert(Node::Profile(editor_core::ProfileProgram {
        loops: vec![
            editor_core::LoopProgram::Circle {
                centre: fixture::len2([0.0, 0.0]).into(),
                radius: len(0.5),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let raised = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    let step = match r.doc.node(profile) {
        Some(Node::Profile(program)) => program.ids[0][0],
        other => panic!("a profile, not {other:?}"),
    };
    let piece = editor_core::ProfileEdgeRef::Piece {
        step,
        role: editor_core::PieceRole::Piece(0),
        member: Vec::new(),
    };
    (raised, fname(raised, RoleSeg::Lateral(piece.into())))
}

/// A ring turned about its own axis, from `inner` out to `outer` and one
/// deep.
fn ring(r: &mut crate::corpus::Recorder, inner: f64, outer: f64) -> crate::corpus::Revolved {
    use editor_core::{ProgramStep, ProgramTarget};
    let two = |[x, y]: [f64; 2]| [len(x), len(y)];
    let to = |at| ProgramStep::LineTo(ProgramTarget::Point(two(at).into()));
    let steps = vec![
        ProgramStep::Start(two([inner, 0.0]).into()),
        to([outer, 0.0]),
        to([outer, 1.0]),
        to([inner, 1.0]),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    crate::corpus::revolved(r, steps)
}

/// The axis of the wall `wall`, read in `body`.
fn axis_in(body: RecipeNodeId, wall: &editor_core::StableName) -> Operand {
    Operand::Pose(Box::new(editor_core::pose::PoseDef::Axis {
        of: Operand::select(body, vec![wall.clone()]),
    }))
}

/// `on` stated the axis `onto`, its copy slid along it by `up`.
fn on_the_axis(on: Operand, onto: Operand, up: f64) -> editor_core::Placed {
    editor_core::Placed {
        mates: vec![fixture::same(on, onto)],
        values: vec![
            (Coord::slide(TargetAxis::Z), len(up)),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ],
    }
}

/// The proofs of `doc`'s rows, on the whole document and alike on cuts,
/// and whether one is offered a mate where `reached` is what its axis's
/// mates reach.
fn offered_a_mate(doc: &ProfileDoc, reached: editor_core::VarId) -> bool {
    let asked = Asked::of(doc);
    assert!(!asked.all().is_empty(), "the premise");
    let whole = asked.proved(&KeptProofs::uncut());
    let reaches = |axes: coincide::Axes| axes.reached.iter().flatten().any(|&at| at == reached);
    let offered = whole.iter().flatten().any(|proof| {
        matches!(proof, Proof::Unproven { residual, recourse: Recourse::Mate(_) }
            if residual.axes.is_some_and(reaches))
    });
    assert_eq!(asked.proved(&KeptProofs::default()), whole);
    offered
}

/// **A mate elsewhere changes no edit a row is offered**: a ring mated
/// onto the wall of a row's cylinder joins the wall's axis, which the
/// residual says, and the row reads neither the ring nor its mate.
#[test]
fn a_ring_elsewhere_on_a_rows_axis_leaves_the_edit_it_is_offered() {
    use crate::corpus::{Recorder, placed_in};
    let mut r = Recorder::new();
    let ((base, wall), (upper, _)) = (disc(&mut r), disc(&mut r));
    let ring = ring(&mut r, 2.0, 3.0);
    let placed = on_the_axis(ring.axis(), axis_in(base, &wall), 4.0);
    placed_in(&mut r, &Operand::output(base, 0), ring.body(), placed);
    let of_ring = r.doc.output(ring.revolve, 1).expect("an axis");
    let (doc, upper) = by_values(r.doc, upper, base, [len(0.0), len(0.0), len(1.0)]);
    let (doc, _) = united(doc, &[base, upper]);
    assert!(offered_a_mate(&doc, of_ring), "the premise");
}

/// **A mate elsewhere that states an axis of two identity copies says
/// which edit a row is offered**, on a cut as on the document: a post
/// stands on a ring's axis, and a disc on that of its identity copy, with
/// a washer on the disc by its values. A mate onto the post makes the two
/// one, so the disc's axis reaches the ring's. Made and undone, it asks
/// the row again and then nothing; moved along the axis, it states the
/// same, and nothing is asked.
#[test]
fn a_mate_elsewhere_onto_identity_copies_is_what_a_row_is_offered_an_edit_by() {
    use crate::corpus::{Recorder, placed_in};
    let mut r = Recorder::new();
    let (upper, ring) = (ring(&mut r, 0.25, 0.5), ring(&mut r, 2.0, 3.0));
    let ((post, post_wall), (lower, wall)) = (disc(&mut r), disc(&mut r));
    let (other, other_wall) = disc(&mut r);
    let beside = ring.body();
    let on_ring = on_the_axis(axis_in(post, &post_wall), ring.axis(), 2.0);
    let stood = placed_in(&mut r, &beside, Operand::output(post, 0), on_ring);
    let (doc, copy) = fixture::stood_in(r.doc.clone(), stood, ring.revolve);
    r.doc = doc;
    let on_copy = on_the_axis(axis_in(lower, &wall), axis_in(copy, &post_wall), 4.0);
    let lower = placed_in(&mut r, &beside, Operand::output(lower, 0), on_copy);
    let above = [len(0.0), len(5.0), len(0.0)];
    let (doc, upper) = by_values(r.doc.clone(), upper.revolve, ring.revolve, above);
    r.doc = united(doc, &[lower, upper]).0;
    let of_ring = r.doc.output(ring.revolve, 1).expect("an axis");
    let without = r.doc.clone();
    let onto_post = |up| on_the_axis(axis_in(other, &other_wall), axis_in(stood, &post_wall), up);
    let mated = placed_in(&mut r, &beside, Operand::output(other, 0), onto_post(20.0));
    assert!(!offered_a_mate(&without, of_ring), "the premise");
    assert!(offered_a_mate(&r.doc, of_ring), "the premise");
    let (before, after) = (Asked::of(&without), Asked::of(&r.doc));
    assert!(!asked_after(&before, &after).is_empty());
    let slide = r.doc.slots(mated)[0];
    let moved = write(&r.doc, mated, slide, len(30.0));
    assert_eq!(asked_after(&after, &Asked::of(&moved)), vec![]);
}

/// **A traced sweep's proof goes with what its extrude slides by**: a
/// boss traced along a cylinder's wall, slid across the wall by the
/// constant zero, by a variable that holds `0` today, by that variable
/// less itself, and by the constant again, with one store kept.
#[test]
fn a_traced_sweeps_slide_written_and_written_back_is_proved_as_it_stands() {
    use crate::intent_s6_c_trace::{RADIUS, boss_on, boss_steps, cylinder};
    let (doc, standing) = cylinder(RADIUS, None);
    let doc = declared(&doc, "s", 0.0);
    let frame = crate::intent_s6_d_tangency::off_the_wall(&doc, standing);
    let scene = boss_on(doc, standing, frame, boss_steps());
    let (doc, _) = united(scene.doc, &[scene.cylinder, scene.boss]);
    let slid = |by| {
        let slot = SlotId::Slide(editor_core::SketchAxis::Y);
        write(&doc, scene.boss, slot, by)
    };
    let zero = || Formula::zero(Dimension::Length);
    let nothing = Formula::sub(named("s"), named("s")).expect("a length");
    let by_its_drawing = Proof::Structural(Rung::SameConstruction);
    let by_its_heading = Proof::Structural(Rung::MarginIdentity);
    let steps = [
        (slid(zero()), Some(&by_its_drawing), true),
        (slid(named("s")), None, true),
        (slid(nothing), Some(&by_its_heading), true),
        (slid(zero()), Some(&by_its_drawing), false),
        (slid(named("s")), None, false),
    ];
    let kept = KeptProofs::default();
    for (k, (doc, proven, asked)) in steps.iter().enumerate() {
        let now = Asked::of(doc);
        let tangent: Vec<_> = (now.all().into_iter())
            .filter(|&(n, k)| now.rows[n].1[k].relation == topo::Relation::SurfaceTangent)
            .collect();
        let [(node, row)] = tangent[..] else {
            panic!("step {k}: one tangency, not {tangent:?}")
        };
        let unkept = now.unkept(&kept);
        assert_eq!(unkept.contains(&(node, row)), *asked, "step {k}");
        assert!(*asked || unkept.is_empty(), "step {k}: {unkept:?}");
        let said = now.proved(&kept);
        for fresh in [KeptProofs::default(), KeptProofs::uncut()] {
            assert_eq!(said, now.proved(&fresh), "step {k}");
        }
        match (&said[node][row], proven) {
            (Proof::Unproven { recourse, .. }, None) => {
                assert_ne!(*recourse, Recourse::ReadTheAxis, "step {k}");
            }
            (said, Some(proven)) => assert_eq!(said, *proven, "step {k}"),
            (said, None) => panic!("step {k}: {said:?}"),
        }
    }
}

/// **A line along a piece of another profile is cut with that profile**,
/// which the revolve turning about the line does not name: two washers,
/// one on the other, turned about the side of a triangle on their frame.
#[test]
fn a_line_of_another_profile_is_cut_with_the_profile_that_draws_it() {
    use editor_core::{
        DrawnOn, DrawnPiece, LoopProgram, PieceRole, ProfileProgram, pose2::Pose2Def,
    };
    let drawn = |points: &[[f64; 2]], frame: VarId| {
        let mut steps = vec![editor_core::ProgramStep::Start(
            fixture::len2(points[0]).into(),
        )];
        steps.extend(points[1..].iter().map(|&to| {
            editor_core::ProgramStep::LineTo(editor_core::ProgramTarget::Point(
                fixture::len2(to).into(),
            ))
        }));
        steps.push(editor_core::ProgramStep::LineTo(
            editor_core::ProgramTarget::Start,
        ));
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::Var(frame),
                faces: Vec::new(),
            }),
        })
    };
    let doc = ProfileDoc::empty_derived("kept-two-washers", Tol::witness());
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let square = [[2.0, 0.0], [3.0, 0.0], [3.0, 1.0], [2.0, 1.0]];
    let (doc, square) = insert(doc, drawn(&square, frame));
    let (doc, other) = insert(doc, drawn(&[[0.0, 0.0], [0.0, 1.0], [-1.0, 0.5]], frame));
    let step = match doc.node(other) {
        Some(Node::Profile(program)) => program.ids[0][1],
        other => panic!("a profile, not {other:?}"),
    };
    let piece = DrawnPiece {
        step,
        role: PieceRole::Leg,
        member: Vec::new(),
    };
    let (doc, washer) = insert(
        doc,
        Node::Revolve {
            profile: square.into(),
            axis: Pose2Def::along(piece).into(),
            angle: fixture::ang(core::f64::consts::TAU),
        },
    );
    let (doc, upper) = by_values(doc, washer, washer, [len(0.0), len(1.0), len(0.0)]);
    let members = [washer, upper].map(|at| editor_core::BodyRead::plain(Operand::output(at, 0)));
    let members = Bodies::spelled(members.to_vec());
    let (doc, _) = insert(doc, Node::Union { members });
    let mut asked = Asked::of(&doc);
    rests(&mut asked, 1);
    assert!(!asked.all().is_empty(), "the premise");
    let whole = asked.proved(&KeptProofs::uncut());
    assert_eq!(asked.proved(&KeptProofs::default()), whole);
    assert!(
        !matches!(
            &whole[0][0],
            Proof::Unproven { residual, .. } if residual.replay != Unreplayed::Numeric
        ),
        "the premise: {whole:?}"
    );
}

/// A small deterministic generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let next = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        usize::try_from(next % (n as u64)).expect("below n")
    }

    fn pick<'a, X>(&mut self, of: &'a [X]) -> &'a X {
        &of[self.below(of.len())]
    }
}

/// **What the random edits are made to**: a stack at a variable, one at
/// two numbers, two blocks flush on a floor, and two instances of a part
/// resting on each other in the world, with a block that nothing reads.
struct Scene {
    doc: ProfileDoc,
    /// Every block's extrude.
    blocks: Vec<RecipeNodeId>,
    /// Every profile.
    profiles: Vec<RecipeNodeId>,
    stacks: [Stack; 2],
    instance: RecipeNodeId,
}

fn scene(part: DocRef) -> Scene {
    let doc = ProfileDoc::empty_derived("kept-random-edits", Tol::witness());
    let doc = declared(&declared(&doc, "h", 1.0), "off", 0.0);
    let (doc, one) = stack(doc, named("h"), [named("off"), len(0.0), named("h")]);
    let (doc, two) = stack(doc, len(1.0), [len(0.0), len(0.0), len(1.0)]);
    let (doc, floor) = block(doc, (-1.0, 3.0), (-1.0, 2.0), 0.5);
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, on_a) = resting(doc, a, (floor, floor), 0.0);
    let (doc, on_b) = resting(doc, b, (floor, floor), 1.0);
    let (doc, _) = united(doc, &[on_a, on_b]);
    let (doc, lone) = block(doc, (0.25, 0.75), (0.25, 0.75), 0.5);
    let (doc, _) = insert(doc, fixture::mated_instance(part));
    let (doc, upper) = insert(doc, fixture::mated_instance(part));
    let up = editor_core::test_support::shift([0.0, 0.0, 1.0]);
    let doc = fixture::pin(doc, upper, &up, &EvalOptions::default());
    let doc = fixture::assemble_world_copies(doc);
    // An instance in the first stack's space, for its union to take in.
    let target = Operand::Var(fixture::space(&doc, one.base));
    let (doc, instance) = insert(
        doc,
        Node::instantiate_part(part, target, editor_core::stand().bundle()),
    );
    let far = editor_core::test_support::shift([9.0, 0.0, 0.0]);
    let doc = fixture::pin(doc, instance, &far, &EvalOptions::default());
    let profiles = doc
        .ids()
        .into_iter()
        .filter(|&id| matches!(doc.node(id), Some(Node::Profile(_))))
        .collect();
    Scene {
        blocks: vec![one.base, two.base, a, b, floor, lone],
        stacks: [one, two],
        profiles,
        instance,
        doc,
    }
}

/// `doc` after one random edit, or as it was where the edit door refuses
/// it.
fn randomly(rng: &mut Rng, scene: &Scene, doc: &ProfileDoc, history: &[ProfileDoc]) -> ProfileDoc {
    let depth = |rng: &mut Rng| match doc.node(*rng.pick(&scene.blocks)) {
        Some(Node::Extrude { distance, .. }) => *distance,
        other => panic!("a block is an extrude, not {other:?}"),
    };
    let edit = match rng.below(12) {
        0 | 1 => DocEdit::SetVarValue {
            var: name(rng.pick(&["h", "off"])).into(),
            value: FreeValue::Continuous(*rng.pick(&[0.0, -0.0, 0.125, 1.0, 1.5])),
        },
        2 | 3 => DocEdit::SetParam {
            node: *rng.pick(&scene.blocks),
            slot: SlotId::Distance,
            value: rng.pick(&[len(1.0), len(0.5), named("h")]).clone().into(),
            fresh: Vec::new(),
        },
        4 | 5 => DocEdit::RenameVar {
            var: depth(rng).into(),
            name: rng.pick(&[None, Some(name("p")), Some(name("q"))]).clone(),
        },
        6 => {
            let stack = rng.pick(&scene.stacks);
            let mut members = vec![stack.base.into(), stack.placed.into()];
            if rng.below(2) == 0 {
                members.push(scene.instance.into());
            }
            if rng.below(3) == 0 {
                members.swap(0, 1);
            }
            DocEdit::SetMembers {
                node: stack.union,
                members: Bodies::spelled(members),
            }
        }
        7 => DocEdit::ReWitness {
            node: *rng.pick(&scene.profiles),
            witness: WitnessDatum {
                schema: 1,
                bytes: vec![*rng.pick(&[1, 2])],
            },
        },
        // A third block resting on a stack, by a mate of its own.
        8 if doc.ids().len() < scene.doc.ids().len() + 4 => {
            let lone = *scene.blocks.last().expect("a block");
            let on = *rng.pick(&scene.stacks);
            let on = *rng.pick(&[(on.base, on.base), (on.placed, on.upper)]);
            return resting(doc.clone(), lone, on, *rng.pick(&[0.0, 5.0])).0;
        }
        9 => DocEdit::SetLabel {
            node: *rng.pick(&scene.blocks),
            label: Some(editor_core::Label::new("a block").expect("a label")),
        },
        // An earlier document: an undo, of one edit or of many.
        _ => return rng.pick(history).clone(),
    };
    doc.apply(&edit, Tol::witness())
        .map_or_else(|_| doc.clone(), |applied| applied.doc)
}

/// **`steps` random edits from `seed`, the door keeping its answers
/// against a door with nothing kept**: alike at every step, over the rows
/// `keep` leaves of each document, under a resolver and a budget that
/// change too.
fn sequence(seed: u64, steps: usize, keep: impl Fn(&mut Rows)) {
    let mut store = PartStore::new();
    let part_ref = store.insert(part(1.0), Tol::witness());
    let held = with_resolver(store);
    let lent = |answer| EvalOptions {
        resolver: Some(std::sync::Arc::new(Lends(answer))),
        ..EvalOptions::default()
    };
    let lent = [
        held.clone(),
        held.clone(),
        lent(Ok(part(2.0))),
        lent(Err((ResolveFault::NotHeld, "gone"))),
    ];
    let scene = scene(part_ref);
    let mut rng = Rng(seed | 1);
    let mut doc = scene.doc.clone();
    let mut history = vec![doc.clone()];
    let kept = KeptProofs::default();
    let (mut asked, mut again) = (0, 0);
    for step in 0..steps {
        let mut rows = rows(&doc, &held);
        keep(&mut rows);
        let opts = rng.pick(&lent);
        let mut now = Asked::rows(&doc, rows, opts);
        now.stop.member_budget = *rng.pick(&[1, 65_536, 65_536, 65_536]);
        asked += now.all().len();
        again += now.unkept(&kept).len();
        assert_eq!(
            now.proved(&kept),
            now.proved(&KeptProofs::default()),
            "seed {seed:#x}, step {step}: a kept answer is not the answer now"
        );
        assert_eq!(now.unkept(&kept), vec![], "seed {seed:#x}, step {step}");
        assert_eq!(
            now.proved(&kept),
            now.proved(&KeptProofs::uncut()),
            "seed {seed:#x}, step {step}: a proof on a cut of this scene says otherwise than on \
             the scene"
        );
        doc = randomly(&mut rng, &scene, &doc, &history);
        history.push(doc.clone());
    }
    assert!(
        0 < again && again < asked,
        "seed {seed:#x}: {again} of {asked} rows were asked again"
    );
}

/// The fast one: one stack's first row, whose variables and another's a
/// few random edits move and move back.
#[test]
fn a_few_random_edits_keep_only_the_answer_the_door_would_give() {
    let opts = EvalOptions::default();
    let (mut doc, one, _) = stacks();
    let mut history = vec![doc.clone()];
    let rows = Asked::firsts(&doc, &[one.union], &opts).rows;
    let kept = KeptProofs::default();
    let (mut asked, mut again) = (0, 0);
    let mut rng = Rng(0x5EED);
    for step in 0..3 {
        let now = Asked::rows(&doc, rows.clone(), &opts);
        asked += now.all().len();
        again += now.unkept(&kept).len();
        let fresh = now.proved(&KeptProofs::default());
        assert_eq!(now.proved(&kept), fresh, "step {step}");
        doc = match rng.below(4) {
            0 => rng.pick(&history).clone(),
            1 => set(&doc, "off", *rng.pick(&[0.0, -0.0, 0.125])),
            2 => set(&doc, "h", *rng.pick(&[1.0, 1.5])),
            _ => set(&doc, "k", *rng.pick(&[1.0, 1.5])),
        };
        history.push(doc.clone());
    }
    assert!(0 < again && again < asked, "{again} of {asked}");
}

/// One random edit of [`posts`], about the binder: an index declared,
/// recounted or deleted, what the binder yields, what the slab and the
/// union are, and an assertion beside them.
fn about_the_binder(rng: &mut Rng, posts: &Posts, doc: &ProfileDoc) -> ProfileDoc {
    let one = |node| editor_core::BodyRead::plain(Operand::Node(node));
    let indices: Vec<VarId> = doc.binder_indices(posts.indices[0]);
    // The binder went with its one index: back to the first document.
    let Some(&last) = indices.last() else {
        return posts.doc.clone();
    };
    let edit = match rng.below(9) {
        0 | 1 if indices.len() < 3 => DocEdit::DeclareVar {
            name: name(["j", "k"][indices.len() - 1]),
            def: VarDecl::Index {
                count: Formula::count(*rng.pick(&[1, 2])),
                after: Some(Formula::var(last, Dimension::Count)),
            },
        },
        0..=2 => fixture::recount_edit(doc, last, Formula::count(*rng.pick(&[0, 1, 2]))),
        3 => DocEdit::DeleteVar { var: last.into() },
        4 => {
            let all = doc.outputs(posts.copies);
            let yields = rng.pick(&[&all[..], &[]]).iter().map(|&y| y.into());
            DocEdit::SetYields {
                binder: posts.indices[0].into(),
                yields: yields.collect(),
            }
        }
        5 => {
            let place: Vec<Formula> = indices.iter().map(|_| Formula::count(0)).collect();
            let with = [
                editor_core::Spell::all(one(posts.copies)),
                editor_core::Spell::less(one(posts.copies), vec![place.clone()]),
                editor_core::Spell::One(editor_core::BodyRead::indexed(
                    Operand::Node(posts.copies),
                    place,
                )),
                editor_core::Spell::One(one(posts.copies)),
            ];
            let with = rng.pick(&with).clone();
            DocEdit::SetMembers {
                node: posts.union,
                members: Bodies::Spelled(vec![editor_core::Spell::One(one(posts.slab)), with]),
            }
        }
        6 => return set(doc, "h", *rng.pick(&[1.0, 1.5])),
        7 => {
            let held = doc.ids().into_iter();
            let assertion = held
                .filter(|&at| matches!(doc.node(at), Some(Node::Assertion(_))))
                .last();
            match assertion {
                Some(id) => DocEdit::DeleteNode { id },
                None => return asserted(doc.clone(), posts.copies),
            }
        }
        // A block resting by a mate on the top of one copy, read by name.
        _ => {
            let place = indices.iter().map(|_| Formula::count(0)).collect();
            let on = match here(doc, posts.copies) {
                own if own.at.is_empty() => own,
                own => editor_core::BodyRead::indexed(own.read, place),
            };
            let top = fname(
                posts.post,
                editor_core::test_support::cap_role(
                    doc,
                    posts.post,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                ),
            );
            let source = editor_core::BodyRead::plain(Operand::Node(posts.post));
            let Ok(placed) = doc.apply(
                &DocEdit::InsertNode {
                    node: Box::new(fixture::stood(source)),
                    fresh: Vec::new(),
                },
                Tol::witness(),
            ) else {
                return doc.clone();
            };
            let body = placed.record.minted.expect("a node was inserted");
            let mate = fixture::rest(
                cap(doc, posts.post, posts.post, CapEnd::Start),
                Operand::select(on, vec![top]),
            );
            let zero = |dim| Formula::zero(dim);
            let values = [
                (Coord::slide(TargetAxis::X), zero(Dimension::Length)),
                (Coord::slide(TargetAxis::Y), zero(Dimension::Length)),
                (Coord::SPIN, zero(Dimension::Angle)),
            ];
            return fixture::mated(placed.doc, body, mate, &values).0;
        }
    };
    doc.apply(&edit, Tol::witness())
        .map_or_else(|_| doc.clone(), |applied| applied.doc)
}

/// **`steps` random edits about a binder**, from `seed`, over the shapes
/// that [`every_binder`] and [`about_the_binder`] make: each document's
/// rests asked of a door that keeps its answers, of one with nothing kept
/// and of one that cuts nothing: alike at every step. How many were asked
/// again, and how many there were.
fn about_binders(seed: u64, steps: usize) -> (usize, usize) {
    let mut rng = Rng(seed | 1);
    let (over, read) = *rng.pick(&every_binder());
    let posts = posts(over, read);
    let mut doc = posts.doc.clone();
    let mut history = vec![doc.clone()];
    let kept = KeptProofs::default();
    let (mut asked, mut again) = (0, 0);
    for step in 0..steps {
        let mut now = Asked::of(&doc);
        rests(&mut now, 2);
        asked += now.all().len();
        again += now.unkept(&kept).len();
        let says = now.proved(&KeptProofs::default());
        let at = format!("seed {seed:#x}, {over:?} {read:?}, step {step}");
        assert_eq!(now.proved(&kept), says, "{at}: kept, and proved now");
        let whole = now.proved(&KeptProofs::uncut());
        assert_eq!(says, whole, "{at}: on a cut, and on the document");
        doc = match rng.below(5) {
            0 => rng.pick(&history).clone(),
            _ => about_the_binder(&mut rng, &posts, &doc),
        };
        history.push(doc.clone());
    }
    (again, asked)
}

/// The short one: a few edits of a few scenes.
#[test]
fn random_edits_about_a_binder_keep_only_the_answer_the_door_would_give() {
    let (again, asked) = (1..=4)
        .map(|seed| about_binders(seed * 0x9E37_79B9, 5))
        .fold((0, 0), |(a, b), (c, d)| (a + c, b + d));
    assert!(0 < again && again < asked, "{again} of {asked}");
}

/// The long one.
#[test]
#[ignore = "minutes: many scenes, each proved three times at every step"]
fn long_random_edits_about_a_binder_keep_only_the_answer_the_door_would_give() {
    for seed in 1..=60 {
        let (again, asked) = about_binders(seed * 0x9E37_79B9, 12);
        println!("seed {seed}: {again} of {asked} asked again");
    }
}

/// The short one: the rests alone, for a few steps.
#[test]
fn random_edits_keep_only_the_answer_the_door_would_give() {
    sequence(0x5EED, 6, |rows| {
        rows.retain_mut(|(_, rows)| {
            rows.retain(|row| row.relation == topo::Relation::SameOpposite);
            !rows.is_empty()
        });
        rows.truncate(1);
    });
}

/// The long one: every row, over several sequences.
#[test]
#[ignore = "minutes: every row of the scene proved from nothing at every step"]
fn long_random_edits_keep_only_the_answer_the_door_would_give() {
    for seed in [0x11, 0xC0FF_EE00, 0x1234_5678_9ABC, 0xDEAD_BEEF_0001] {
        sequence(seed, 30, |_| {});
    }
}

/// **Every corpus document's own edit**, asked of a door that keeps the
/// answers of the document before it, and the undo.
#[test]
#[ignore = "minutes: every coincidence of the corpus proved from nothing twice"]
fn every_corpus_documents_edit_keeps_only_the_answer_the_door_would_give() {
    for cd in crate::corpus::documents() {
        let Ok(after) = cd.doc.apply(&cd.bump, Tol::witness()) else {
            continue;
        };
        let (before, after) = (Asked::of(&cd.doc), Asked::of(&after.doc));
        for asked in [&before, &after] {
            assert_eq!(
                asked.proved(&KeptProofs::default()),
                asked.proved(&KeptProofs::uncut()),
                "{}: a proof on a cut says otherwise than on the document",
                cd.name
            );
        }
        let again = asked_after(&before, &after).len();
        println!("{}: {again} of {} asked again", cd.name, after.all().len());
    }
}

/// Review rows for PR 10773 (reviewer B): what the lane's own rows hold
/// fixed and a session does not.
mod review_10773_b {
    use super::*;
    use std::time::{Duration, Instant};

    fn the_scene() -> (Scene, EvalOptions) {
        let mut store = PartStore::new();
        let part_ref = store.insert(part(1.0), Tol::witness());
        let held = with_resolver(store);
        (scene(part_ref), held)
    }

    /// **A row is answered alike whatever is asked beside it, and in
    /// whatever order**, from a store filled by other askings of the same
    /// document: each node's rows alone and then all, all and then each
    /// alone, the nodes in the other order, and each node's first row.
    #[test]
    fn review_a_row_is_answered_alike_in_whatever_company() {
        let (scene, held) = the_scene();
        let doc = &scene.doc;
        let all = rows(doc, &held);
        let whole = Asked::rows(doc, all.clone(), &held);
        let t0 = Instant::now();
        let fresh = whole.proved(&KeptProofs::default());
        println!(
            "{} nodes, {} rows, fresh in {:?}",
            all.len(),
            whole.all().len(),
            t0.elapsed()
        );
        let alike = |asked: &Asked<'_>, kept: &KeptProofs, what: &str| {
            assert_eq!(
                asked.proved(kept),
                asked.proved(&KeptProofs::default()),
                "{what}"
            );
        };
        // Each node alone first, then all of them.
        let kept = KeptProofs::default();
        for (n, set) in all.iter().enumerate() {
            let alone = Asked::rows(doc, vec![set.clone()], &held);
            alike(
                &alone,
                &kept,
                &format!("node {n} alone, into a filling store"),
            );
        }
        assert_eq!(whole.proved(&kept), fresh, "all, after each alone");
        // All first, then each alone, then the other order, then firsts.
        let kept = KeptProofs::default();
        assert_eq!(whole.proved(&kept), fresh);
        for (n, set) in all.iter().enumerate() {
            let alone = Asked::rows(doc, vec![set.clone()], &held);
            alike(&alone, &kept, &format!("node {n} alone, after all"));
        }
        let mut other = all.clone();
        other.reverse();
        alike(&Asked::rows(doc, other, &held), &kept, "the other order");
        let mut firsts = all.clone();
        for (_, rows) in &mut firsts {
            rows.truncate(1);
        }
        alike(&Asked::rows(doc, firsts, &held), &kept, "each node's first");
        assert_eq!(whole.proved(&kept), fresh, "and all again");
    }

    /// **A door canceled at any moment keeps only answers the door would
    /// give**: the same store is asked again and again, each asking
    /// canceled a slice of time in, until one runs to its end; and what it
    /// then says is what a door with nothing kept says.
    #[test]
    fn review_a_door_canceled_over_and_over_keeps_only_its_own_answers() {
        let (scene, held) = the_scene();
        let asked = Asked::with(&scene.doc, &held);
        let t0 = Instant::now();
        let fresh = asked.proved(&KeptProofs::default());
        let whole = t0.elapsed();
        // Each slice a little longer than the last, so that a question
        // longer than the first is reached in the end.
        for slices in [16u32, 6] {
            let kept = KeptProofs::default();
            let slice = whole / slices;
            let mut canceled = 0u32;
            let said = loop {
                let stop = Stop::default();
                let token = stop.cancel.clone();
                let after = slice + slice * canceled / 3 + Duration::from_micros(137);
                let hand = std::thread::spawn(move || {
                    std::thread::sleep(after);
                    token.cancel();
                });
                let said = coincide::prove_keeping(
                    asked.doc,
                    &asked.lent(),
                    asked.opts.resolver.as_ref(),
                    Tol::witness(),
                    &stop,
                    &kept,
                );
                hand.join().expect("the canceling hand");
                match said {
                    Ok(said) => break said,
                    Err(_) => canceled += 1,
                }
                assert!(canceled < 200, "it gets nowhere in slices from {slice:?}");
            };
            println!("slices of {slice:?}: canceled {canceled} times");
            assert_eq!(said, fresh, "after {canceled} cancels, slices of {slice:?}");
            assert_eq!(asked.proved(&kept), fresh, "and asked again");
            assert_eq!(asked.unkept(&kept), vec![]);
        }
    }

    /// **Two workers on one store, each at a document of its own**: the
    /// check worker reads the store for the document of now while the
    /// door's still proves the one before. Each is answered as a door with
    /// nothing kept answers it.
    #[test]
    fn review_two_workers_on_one_store_each_get_their_own_documents_answers() {
        let (scene, held) = the_scene();
        let before = scene.doc.clone();
        let after = set(&before, "h", 1.5);
        let beside = set(&before, "off", 0.125);
        let kept = KeptProofs::default();
        let fresh = |doc: &ProfileDoc| Asked::with(doc, &held).proved(&KeptProofs::default());
        let want = [fresh(&before), fresh(&after), fresh(&beside)];
        let docs = [before, after, beside];
        let turn = |worker: usize, turn: usize, kept: &KeptProofs| {
            let at = (worker + turn) % 3;
            let asked = Asked::with(&docs[at], &held);
            assert_eq!(
                asked.proved(kept),
                want[at],
                "worker {worker}, turn {turn}, document {at}"
            );
            asked.unkept(kept)
        };
        // One after another, each finds its answers kept.
        let in_turn = KeptProofs::default();
        for worker in 0..3 {
            for at in 0..3 {
                assert_eq!(turn(worker, at, &in_turn), vec![], "in turn");
            }
        }
        // Side by side: the answers are each document's own. FAILS AT
        // HEAD on the second assertion: what a worker has just proved is
        // not found kept.
        std::thread::scope(|scope| {
            for worker in 0..3usize {
                let (turn, kept) = (&turn, &kept);
                scope.spawn(move || {
                    for at in 0..3usize {
                        let unkept = turn(worker, at, kept);
                        assert_eq!(unkept, vec![], "worker {worker}, turn {at}");
                    }
                });
            }
        });
    }

    /// **A revolve about a line of another profile drawn on the same
    /// frame** (`a_line_of_a_profile_on_the_same_frame_is_in_its_coordinates`):
    /// the evaluator reads that other profile (`Doc::upstream`), so the
    /// cut a proof is handed must hold it, and a proof on the cut says
    /// what one on the whole document says.
    ///
    /// FAILS AT HEAD (`33b386d74b7`): the cut leaves the other profile
    /// out, the revolve refuses in the replay, and every row is left
    /// `Refused` where the document leaves it `Numeric`.
    #[test]
    fn review_a_revolve_about_another_profiles_line_is_proved_on_its_cut_as_on_the_document() {
        use crate::fixture::{ang, len2};
        use editor_core::{
            DrawnOn, DrawnPiece, LoopProgram, PieceRole, Pose2Def, ProfileProgram, ProgramStep,
            ProgramTarget, VarId,
        };
        let doc = ProfileDoc::empty_derived("review-10773-b-line", Tol::witness());
        let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
        let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
        let frame = doc.output(datum, 0).expect("a datum defines its frame");
        let drawn = |points: &[[f64; 2]]| {
            let steps = (points.iter().enumerate())
                .map(|(k, &p)| match k {
                    0 => ProgramStep::Start(len2(p).into()),
                    _ => ProgramStep::LineTo(ProgramTarget::Point(len2(p).into())),
                })
                .chain([ProgramStep::LineTo(ProgramTarget::Start)])
                .collect();
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(steps).into()],
                ids: Vec::new(),
                on: Some(DrawnOn {
                    frame: Operand::Var(frame),
                    faces: Vec::new(),
                }),
            })
        };
        let (doc, inner) = insert(
            doc,
            drawn(&[[2.0, 0.0], [3.0, 0.0], [3.0, 1.0], [2.0, 1.0]]),
        );
        let (doc, outer) = insert(
            doc,
            drawn(&[[3.0, 0.0], [4.0, 0.0], [4.0, 1.0], [3.0, 1.0]]),
        );
        let (doc, other) = insert(doc, drawn(&[[0.0, 0.0], [0.0, 1.0], [-1.0, 0.5]]));
        let side = match doc.node(other) {
            Some(Node::Profile(program)) => DrawnPiece {
                step: program.ids[0][1],
                role: PieceRole::Leg,
                member: Vec::new(),
            },
            other => panic!("a profile: {other:?}"),
        };
        let about = |profile: RecipeNodeId| Node::Revolve {
            profile: profile.into(),
            axis: Pose2Def::along(side.clone()).into(),
            angle: ang(core::f64::consts::TAU),
        };
        let (doc, a) = insert(doc, about(inner));
        let (doc, b) = insert(doc, about(outer));
        assert!(
            doc.upstream(a).contains(&other),
            "the premise: it reads the other"
        );
        // The washer with the washer around it, and with a block whose
        // sides are in the planes of its caps.
        let body = |doc: &ProfileDoc, node| doc.output(node, 0).expect("a body").into();
        let rings = Bodies::spelled(vec![body(&doc, a), body(&doc, b)]);
        let (rings, ring_union) = insert(doc.clone(), Node::Union { members: rings });
        let square = drawn(&[[2.25, 0.0], [2.75, 0.0], [2.75, 1.0], [2.25, 1.0]]);
        let (blocked, square) = insert(doc.clone(), square);
        let raised = Node::Extrude {
            profile: square.into(),
            distance: len(0.25),
            slide: editor_core::straight(),
        };
        let (blocked, block) = insert(blocked, raised);
        let both = Bodies::spelled(vec![body(&blocked, a), body(&blocked, block)]);
        let (blocked, block_union) = insert(blocked, Node::Union { members: both });
        let proven = |proofs: &[Vec<Proof>]| {
            let all = proofs.iter().flatten();
            all.filter(|proof| matches!(proof, Proof::Structural(_)))
                .count()
        };
        let mut rows = 0;
        for (what, doc, union) in [
            ("two washers", &rings, ring_union),
            ("a washer and a block", &blocked, block_union),
        ] {
            let ev = evaluated(doc, &EvalOptions::default());
            let failure = fixture::own_failure(&ev, union).map(|e| format!("{:?}", e.kind));
            let asked = Asked::of(doc);
            rows += asked.all().len();
            let on_cut = asked.proved(&KeptProofs::default());
            let on_doc = asked.proved(&KeptProofs::uncut());
            println!(
                "{what}: {} rows (the union: {failure:?}); proven on the cut {}, on the document {}",
                asked.all().len(),
                proven(&on_cut),
                proven(&on_doc)
            );
            for (cut, whole) in on_cut.iter().flatten().zip(on_doc.iter().flatten()) {
                if cut != whole {
                    println!("  on the cut: {cut:?}\n  on the document: {whole:?}");
                }
            }
            assert_eq!(
                on_cut, on_doc,
                "{what}: a proof on a cut says otherwise than on the document"
            );
        }
        assert!(rows > 0, "the premise: some coincidence is decided");
    }
}
