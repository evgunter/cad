//! **∅ is a body every seat reads by its algebra** (`docs/DESIGN.md`
//! `[topology.conventions]`): the identity of `∪` and `⊔`, absorbing
//! `∩`, `a − ∅ = a` and `∅ − t = ∅`, a split of ∅ is ∅ on both sides
//! and a mirror of ∅ is ∅. Whether something exists is stated by an
//! assertion over `solids(x)`, the count of its solids
//! (`[assertions]`), which holds over a body and is violated, with both
//! numbers, over ∅.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, run};
use crate::fixture::{insert, is_empty};
use editor_core::{
    AssertionRelation, AssertionVerdict, Bodies, Claim, Dimension, Evaluation, Formula,
    MeasurePrimitive, MeasureVerb, Node, NodeErrorKind, Operand, ProfileDoc, RecipeNodeId,
    SplitSide, ValuePayload,
};
use geom_core::Tol;

/// A unit block, a block that encloses it, and the unit block less the
/// enclosing one, which is ∅.
fn with_empty() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("empty-is-a-body", Tol::witness());
    let (doc, small) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, big) = block_on(doc, small, (-1.0, 2.0), (-1.0, 2.0), -1.0, 3.0);
    let (doc, empty) = insert(
        doc,
        Node::Subtract {
            from: small.into(),
            tool: big.into(),
        },
    );
    (doc, small, big, empty)
}

/// The body `id` holds, or a panic naming what it holds instead.
fn body(ev: &Evaluation<f64>, id: RecipeNodeId) -> &topo::Body<f64> {
    match ev.value(id).map(|v| v.payload.one_body()) {
        Some(Some(Some(b))) => b.body(),
        _ => panic!("{id:?} is no body: {:?}", ev.stand(id)),
    }
}

/// **Each body seat reads a spelled ∅ by its algebra**: `∅ ∪ big` and
/// `∅ ⊔ big` are `big`, `∅ ∩ big` is ∅, `big − ∅` is `big`, `∅ − big`
/// is ∅, a mirror of ∅ is ∅, and a split of ∅ is ∅ on both sides. Red
/// if any of them refuses the empty operand, as each seat did.
#[test]
fn each_body_seat_reads_a_spelled_empty_by_its_algebra() {
    let (doc, _, big, empty) = with_empty();
    let pair = || Bodies::spelled(vec![empty.into(), big.into()]);
    let (doc, union) = insert(doc, Node::Union { members: pair() });
    let (doc, assemble) = insert(doc, Node::Assemble { members: pair() });
    let (doc, intersect) = insert(doc, Node::Intersect { members: pair() });
    let (doc, less_empty) = insert(
        doc,
        Node::Subtract {
            from: big.into(),
            tool: empty.into(),
        },
    );
    let (doc, empty_less) = insert(
        doc,
        Node::Subtract {
            from: empty.into(),
            tool: big.into(),
        },
    );
    let plane = editor_core::test_support::plane_on(
        &doc,
        big,
        [0.0, 0.0, 2.0],
        [0.0, 0.0, 1.0],
        Tol::witness(),
    );
    let (doc, mirror) = insert(
        doc,
        Node::Mirror {
            body: empty.into(),
            plane: plane.clone(),
        },
    );
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: empty.into(),
            tool: plane,
        },
    );
    let ev = run(&doc);
    assert!(is_empty(&ev, empty), "the fixture's cut is ∅");
    for (what, id) in [
        ("∅ ∪ big", union),
        ("∅ ⊔ big", assemble),
        ("big − ∅", less_empty),
    ] {
        let b = body(&ev, id);
        assert_eq!(
            (b.solids().count(), b.faces().count()),
            (1, 6),
            "{what} is big's one block"
        );
    }
    for (what, id) in [
        ("∅ ∩ big", intersect),
        ("∅ − big", empty_less),
        ("mirror of ∅", mirror),
    ] {
        assert!(is_empty(&ev, id), "{what} is ∅: {:?}", ev.stand(id));
    }
    assert!(
        matches!(
            ev.value(split).map(|v| &v.payload),
            Some(ValuePayload::Split {
                above: SplitSide::Empty,
                below: SplitSide::Empty,
            })
        ),
        "a split of ∅ is ∅ on both sides: {:?}",
        ev.stand(split)
    );
}

/// `assert(solids(of) relation bound)`: the measure, and the assertion
/// over its output.
fn solids_claim(
    doc: ProfileDoc,
    of: RecipeNodeId,
    relation: AssertionRelation,
    bound: i64,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, measure) = insert(
        doc,
        Node::measure(&MeasurePrimitive::Solids {
            of: Operand::Node(of),
        }),
    );
    let value = crate::fixture::value_of(&doc, measure);
    let (doc, assertion) = insert(
        doc,
        Node::Assertion(Claim::Value {
            value,
            bound: Formula::count(bound),
            relation,
        }),
    );
    (doc, measure, assertion)
}

/// The count `measure` read, and the verdict `assertion` gave.
fn read(
    ev: &Evaluation<f64>,
    measure: RecipeNodeId,
    assertion: RecipeNodeId,
) -> (f64, AssertionVerdict<f64>) {
    let counted = match ev.value(measure).map(|v| &v.payload) {
        Some(ValuePayload::Measure {
            value,
            dim: Dimension::Count,
            ..
        }) => *value,
        _ => panic!("solids is a count: {:?}", ev.stand(measure)),
    };
    let verdict = match ev.value(assertion).map(|v| &v.payload) {
        Some(ValuePayload::Assertion(verdict)) => verdict.clone(),
        _ => panic!("the assertion has a verdict: {:?}", ev.stand(assertion)),
    };
    (counted, verdict)
}

/// **`solids(x) ≥ 1` states that `x` exists**: over a block it counts 1
/// and holds; over ∅ it counts 0 and is violated, with both numbers;
/// over two blocks apart, joined, it counts 2, so `solids(x) = 1` is
/// violated where a part comes apart. Red if the count misreads ∅ (a
/// refusal, or a count other than 0), or the verdict drops a number.
#[test]
fn solids_holds_over_a_body_and_is_violated_over_the_empty_value() {
    let (doc, small, big, empty) = with_empty();
    let (doc, far) = block_on(doc, small, (3.0, 4.0), (0.0, 1.0), 0.0, 1.0);
    let (doc, apart) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![small.into(), far.into()]),
        },
    );
    let (doc, on_body, holds) = solids_claim(doc, big, AssertionRelation::AtLeast, 1);
    let (doc, on_empty, violated) = solids_claim(doc, empty, AssertionRelation::AtLeast, 1);
    let (doc, on_apart, one_piece) = solids_claim(doc, apart, AssertionRelation::Equal, 1);
    let ev = run(&doc);
    assert_eq!(
        read(&ev, on_body, holds),
        (
            1.0,
            AssertionVerdict::Holds {
                measured: 1.0,
                bound: 1.0
            }
        ),
        "a block is one solid, which exists"
    );
    assert_eq!(
        read(&ev, on_empty, violated),
        (
            0.0,
            AssertionVerdict::Violated {
                measured: 0.0,
                bound: 1.0
            }
        ),
        "∅ is no solid, so it does not exist"
    );
    assert_eq!(
        read(&ev, on_apart, one_piece),
        (
            2.0,
            AssertionVerdict::Violated {
                measured: 2.0,
                bound: 1.0
            }
        ),
        "two blocks apart are two solids, not one piece"
    );
}

/// **`solids` says what it reads**: its word is `solids`, its output a
/// `Count`, and a reference that is no body is refused at the door,
/// naming what the seat admits, "a body". Red if the seat admits a
/// cell, or the words drift from the kernel's own.
#[test]
fn solids_reads_a_body_and_says_so() {
    assert_eq!(MeasureVerb::Solids.verb(), "solids");
    assert_eq!(MeasureVerb::Solids.admitted(0), "a body");
    let primitive = MeasurePrimitive::Solids { of: 0 };
    assert_eq!(primitive.dim(), Dimension::Count);
    assert_eq!(primitive.refs(), [&0]);

    let (doc, small, _, _) = with_empty();
    let ev = run(&doc);
    let name = crate::fixture::table(&ev, small)
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| name.kind == editor_core::EntityKind::Face)
        .expect("a block has faces");
    let face: Operand = editor_core::SitedRef::new(small, name).into();
    let refused = editor_core::apply(
        &doc,
        &editor_core::DocEdit::InsertNode {
            node: Box::new(Node::measure(&MeasurePrimitive::Solids { of: face })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect_err("a face is no body to count");
    let said = refused.to_string();
    assert!(
        said.contains("a body"),
        "the refusal names what the seat admits: {said}"
    );
}

/// `id`'s refusal, or a panic naming what it holds instead.
fn refusal(ev: &Evaluation<f64>, id: RecipeNodeId) -> &NodeErrorKind {
    crate::blocks::failure(ev, id).unwrap_or_else(|| panic!("{id:?} refuses: {:?}", ev.stand(id)))
}

/// `(solids, faces)` of the body `id` holds.
fn shape(ev: &Evaluation<f64>, id: RecipeNodeId) -> (usize, usize) {
    let b = body(ev, id);
    (b.solids().count(), b.faces().count())
}

/// **∅ in the second place, and every operand ∅, read by the same
/// algebra**: `big ∪ ∅`, `big ⊔ ∅` and `big − (t, ∅)` are what they
/// are without the ∅, `big ∩ ∅` is ∅; `∅ ∪ ∅`, `∅ ∩ ∅`, `∅ ⊔ ∅` and
/// `∅ − ∅` are ∅; `big − (∅, t)` is `big − t`. Red if any seat reads ∅
/// by its place in the list, or an all-∅ operation is anything but ∅
/// (a body of no solids among them).
#[test]
fn the_empty_value_second_and_alone_is_read_by_the_same_algebra() {
    let (doc, small, big, empty) = with_empty();
    // A block that cuts big's +x side.
    let (doc, t) = block_on(doc, small, (1.5, 3.0), (0.0, 1.0), 0.0, 1.0);
    let spelled =
        |reads: &[RecipeNodeId]| Bodies::spelled(reads.iter().map(|&r| r.into()).collect());
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: spelled(&[big, empty]),
        },
    );
    let (doc, assemble) = insert(
        doc,
        Node::Assemble {
            members: spelled(&[big, empty]),
        },
    );
    let (doc, intersect) = insert(
        doc,
        Node::Intersect {
            members: spelled(&[big, empty]),
        },
    );
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: big.into(),
            tool: t.into(),
        },
    );
    let (doc, cut_then_empty) = insert(
        doc,
        Node::Subtract {
            from: big.into(),
            tool: spelled(&[t, empty]),
        },
    );
    let (doc, empty_then_cut) = insert(
        doc,
        Node::Subtract {
            from: big.into(),
            tool: spelled(&[empty, t]),
        },
    );
    let (doc, all_union) = insert(
        doc,
        Node::Union {
            members: spelled(&[empty, empty]),
        },
    );
    let (doc, all_intersect) = insert(
        doc,
        Node::Intersect {
            members: spelled(&[empty, empty]),
        },
    );
    let (doc, all_assemble) = insert(
        doc,
        Node::Assemble {
            members: spelled(&[empty, empty]),
        },
    );
    let (doc, empty_less_empty) = insert(
        doc,
        Node::Subtract {
            from: empty.into(),
            tool: empty.into(),
        },
    );
    let ev = run(&doc);
    assert_eq!(shape(&ev, union), (1, 6), "big ∪ ∅ is big");
    assert_eq!(shape(&ev, assemble), (1, 6), "big ⊔ ∅ is big");
    let notched = shape(&ev, cut);
    assert_eq!(notched.0, 1, "big − t is one notched solid");
    assert_ne!(notched.1, 6, "t cuts big");
    assert_eq!(
        shape(&ev, cut_then_empty),
        notched,
        "big − (t, ∅) is big − t"
    );
    assert_eq!(
        shape(&ev, empty_then_cut),
        notched,
        "big − (∅, t) is big − t"
    );
    for (what, id) in [
        ("big ∩ ∅", intersect),
        ("∅ ∪ ∅", all_union),
        ("∅ ∩ ∅", all_intersect),
        ("∅ ⊔ ∅", all_assemble),
        ("∅ − ∅", empty_less_empty),
    ] {
        assert!(is_empty(&ev, id), "{what} is ∅: {:?}", ev.stand(id));
    }
}

/// **An assemble of ∅ alone is ∅, and every reader downstream reads it
/// as ∅**: `big ∪ (∅ ⊔ ∅)` and `big − (∅ ⊔ ∅)` are `big`, `(∅ ⊔ ∅) ⊔
/// ∅` is ∅, a split of it is ∅ on both sides, and `solids` of it is 0.
/// Red if the assemble grafts nothing into a body of no solids, which a
/// union, a subtract, a further assemble and a split each refused.
#[test]
fn an_assemble_of_the_empty_value_alone_is_the_empty_value_downstream() {
    let (doc, _, big, empty) = with_empty();
    let spelled =
        |reads: &[RecipeNodeId]| Bodies::spelled(reads.iter().map(|&r| r.into()).collect());
    let (doc, both) = insert(
        doc,
        Node::Assemble {
            members: spelled(&[empty, empty]),
        },
    );
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: spelled(&[big, both]),
        },
    );
    let (doc, less) = insert(
        doc,
        Node::Subtract {
            from: big.into(),
            tool: both.into(),
        },
    );
    let (doc, again) = insert(
        doc,
        Node::Assemble {
            members: spelled(&[both, empty]),
        },
    );
    let plane = editor_core::test_support::plane_on(
        &doc,
        big,
        [0.0, 0.0, 0.5],
        [0.0, 0.0, 1.0],
        Tol::witness(),
    );
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: both.into(),
            tool: plane,
        },
    );
    let (doc, count, _) = solids_claim(doc, both, AssertionRelation::AtLeast, 1);
    let ev = run(&doc);
    assert!(is_empty(&ev, both), "∅ ⊔ ∅ is ∅: {:?}", ev.stand(both));
    assert_eq!(shape(&ev, union), (1, 6), "big ∪ (∅ ⊔ ∅) is big");
    assert_eq!(shape(&ev, less), (1, 6), "big − (∅ ⊔ ∅) is big");
    assert!(
        is_empty(&ev, again),
        "(∅ ⊔ ∅) ⊔ ∅ is ∅: {:?}",
        ev.stand(again)
    );
    assert!(
        matches!(
            ev.value(split).map(|v| &v.payload),
            Some(ValuePayload::Split {
                above: SplitSide::Empty,
                below: SplitSide::Empty
            })
        ),
        "a split of ∅ ⊔ ∅ is ∅ on both sides: {:?}",
        ev.stand(split)
    );
    assert!(
        matches!(
            ev.value(count).map(|v| &v.payload),
            Some(ValuePayload::Measure { value, .. }) if *value == 0.0
        ),
        "∅ ⊔ ∅ holds no solid: {:?}",
        ev.stand(count)
    );
}

/// **An assemble of a family every member of which is ∅ is ∅**, read
/// whole or spliced, and so is one over a family of no members. Red if
/// a family that grafts nothing makes a body of no solids.
#[test]
fn an_assemble_of_a_family_that_holds_no_body_is_the_empty_value() {
    let (doc, _, cut) = crate::g_family_of_booleans::cut_row(|doc, _, row| {
        let tool = crate::fixture::member_here(&doc, Operand::Node(row));
        (doc, tool)
    });
    let whole = || Bodies::Family(editor_core::BodyRead::plain(Operand::Node(cut)));
    let (doc, assemble) = insert(doc, Node::Assemble { members: whole() });
    let (doc, spliced) = insert(
        doc,
        Node::Assemble {
            members: Bodies::Spelled(vec![editor_core::Spell::all(editor_core::BodyRead::plain(
                Operand::Node(cut),
            ))]),
        },
    );
    // A family of no members: a row over an index of count 0.
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, none) = crate::fixture::row(doc, b, ("j", 0), editor_core::TargetAxis::X, 2.0);
    let (doc, of_none) = insert(
        doc,
        Node::Assemble {
            members: Bodies::Family(editor_core::BodyRead::plain(Operand::Node(none))),
        },
    );
    let ev = run(&doc);
    for (what, id) in [
        ("whole", assemble),
        ("spliced", spliced),
        ("empty-domain", of_none),
    ] {
        assert!(
            is_empty(&ev, id),
            "the {what} assemble is ∅: {:?}",
            ev.stand(id)
        );
    }
}

/// **A downstream read of a split's empty half reads ∅**: a plane that
/// misses the block above it leaves the half above ∅, so `big ∪ above`
/// is `big`, `solids(above)` is 0 and `solids(below)` is 1. Red if a
/// half's ∅ refuses at a body seat, or is counted as a solid.
#[test]
fn a_split_half_that_is_the_empty_value_is_read_as_it() {
    let (doc, small, big, _) = with_empty();
    let plane = editor_core::test_support::plane_on(
        &doc,
        small,
        [0.0, 0.0, 2.0],
        [0.0, 0.0, 1.0],
        Tol::witness(),
    );
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: small.into(),
            tool: plane,
        },
    );
    let above = Operand::output(split, 0);
    let below = Operand::output(split, 1);
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![
                big.into(),
                editor_core::BodyRead::plain(above.clone()),
            ]),
        },
    );
    let count = |doc, of: Operand| insert(doc, Node::measure(&MeasurePrimitive::Solids { of }));
    let (doc, on_above) = count(doc, above);
    let (doc, on_below) = count(doc, below);
    let ev = run(&doc);
    assert_eq!(shape(&ev, union), (1, 6), "big ∪ (the empty half) is big");
    let counted = |id| match ev.value(id).map(|v| &v.payload) {
        Some(ValuePayload::Measure { value, .. }) => *value,
        _ => panic!("solids is a count: {:?}", ev.stand(id)),
    };
    assert_eq!(
        (counted(on_above), counted(on_below)),
        (0.0, 1.0),
        "the half above holds nothing, the half below the block"
    );
}

/// **An intersect with a member that holds pieces is ∅ beside ∅**,
/// either way round, and `pieces − ∅` keeps both pieces. Red if a
/// member's pieces are distributed over before the ∅ is met, or a
/// subtract's ∅ tool cuts a piece.
#[test]
fn an_intersect_with_pieces_beside_the_empty_value_is_the_empty_value() {
    let (doc, small, _, empty) = with_empty();
    let (doc, far) = block_on(doc, small, (3.0, 4.0), (0.0, 1.0), 0.0, 1.0);
    let spelled =
        |reads: &[RecipeNodeId]| Bodies::spelled(reads.iter().map(|&r| r.into()).collect());
    let (doc, pieces) = insert(
        doc,
        Node::Assemble {
            members: spelled(&[small, far]),
        },
    );
    let (doc, after) = insert(
        doc,
        Node::Intersect {
            members: spelled(&[pieces, empty]),
        },
    );
    let (doc, before) = insert(
        doc,
        Node::Intersect {
            members: spelled(&[empty, pieces]),
        },
    );
    let (doc, kept) = insert(
        doc,
        Node::Subtract {
            from: pieces.into(),
            tool: empty.into(),
        },
    );
    let ev = run(&doc);
    for (what, id) in [("pieces ∩ ∅", after), ("∅ ∩ pieces", before)] {
        assert!(is_empty(&ev, id), "{what} is ∅: {:?}", ev.stand(id));
    }
    assert_eq!(shape(&ev, kept), (2, 12), "pieces − ∅ is both pieces");
}

/// **Inside a binder, `solids(xs[k])` counts each member in turn**
/// (`{k in xs: assert(solids(xs[k]) = 1)}`, `docs/DESIGN.md`
/// `[assertions]`): over a row whose member 1 is cut away, the counts
/// are 1, 0, 1, and the claim holds, is violated with both numbers, and
/// holds. Red if a member read is refused at a count's seat, or an ∅
/// member is counted as anything but 0.
#[test]
fn solids_of_a_member_counts_each_member_inside_a_binder() {
    let (doc, _, cut) = crate::g_family_of_booleans::cut_row(|doc, _, row| {
        (
            doc,
            editor_core::BodyRead::indexed(row, vec![Formula::count(1)]),
        )
    });
    let member = crate::fixture::member_here(&doc, Operand::Node(cut));
    let (doc, measure) = insert(
        doc,
        Node::measure(&MeasurePrimitive::Solids {
            of: Operand::source(member),
        }),
    );
    let value = crate::fixture::value_of(&doc, measure);
    let (doc, assertion) = insert(
        doc,
        Node::Assertion(Claim::Value {
            value,
            bound: Formula::count(1),
            relation: AssertionRelation::Equal,
        }),
    );
    let ev = run(&doc);
    let members = |id: RecipeNodeId| match ev.stand(id) {
        Ok(editor_core::Stand::Family(family)) => family
            .members
            .members
            .iter()
            .map(|(_, v)| v.payload.clone())
            .collect::<Vec<_>>(),
        other => panic!("{id:?} is a member per member: {other:?}"),
    };
    let counts: Vec<f64> = members(measure)
        .into_iter()
        .map(|p| match p {
            ValuePayload::Measure {
                value,
                dim: Dimension::Count,
                ..
            } => value,
            other => panic!("a count: {other:?}"),
        })
        .collect();
    assert_eq!(counts, [1.0, 0.0, 1.0], "member 1 is ∅, the rest one block");
    let verdicts: Vec<AssertionVerdict<f64>> = members(assertion)
        .into_iter()
        .map(|p| match p {
            ValuePayload::Assertion(v) => v,
            other => panic!("a verdict: {other:?}"),
        })
        .collect();
    assert_eq!(
        verdicts,
        [
            AssertionVerdict::Holds {
                measured: 1.0,
                bound: 1.0
            },
            AssertionVerdict::Violated {
                measured: 0.0,
                bound: 1.0
            },
            AssertionVerdict::Holds {
                measured: 1.0,
                bound: 1.0
            },
        ],
        "each member's claim is its own"
    );
}

/// **A clearance read off ∅ refuses as a read of its cells does**
/// (`EmptyOperand`, naming the ∅ node), in either seat: ∅ has no point
/// to be clear of. Red if the seat refuses in another word (the
/// interrogator's "no bodies"), or reads ∅ as clear.
#[test]
fn a_clearance_off_the_empty_value_refuses_empty_operand() {
    let (doc, small, _, empty) = with_empty();
    let (doc, far) = block_on(doc, small, (3.0, 4.0), (0.0, 1.0), 0.0, 1.0);
    let bounds = || editor_core::ClearanceBounds::AtLeast(crate::fixture::len(0.1));
    let (doc, first) = insert(doc, Node::clearance(empty, far, bounds()));
    let (doc, second) = insert(doc, Node::clearance(far, empty, bounds()));
    let ev = run(&doc);
    for id in [first, second] {
        assert!(
            matches!(refusal(&ev, id), NodeErrorKind::EmptyOperand { input } if *input == empty),
            "a clearance off ∅ refuses EmptyOperand: {:?}",
            ev.stand(id)
        );
    }
}

/// **A member that is ∅ keeps its place**: in `small ∪ ∅ ∪ adj ∪ adj2`,
/// three blocks in a row each touching the next, the rows judged
/// between them name places 0 and 2, and 2 and 3, and each fold step's
/// rows the place of the member it folds in, 2 or 3, as spelled. Red if
/// a place counts only the members that hold a body (`adj` at 1).
#[test]
fn a_member_that_is_the_empty_value_keeps_every_place_after_it() {
    let (doc, small, _, empty) = with_empty();
    let (doc, adj) = block_on(doc, small, (1.0, 2.0), (0.0, 1.0), 0.0, 1.0);
    let (doc, adj2) = block_on(doc, small, (2.0, 3.0), (0.0, 1.0), 0.0, 1.0);
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![small.into(), empty.into(), adj.into(), adj2.into()]),
        },
    );
    let ev = run(&doc);
    assert_eq!(body(&ev, union).solids().count(), 1, "the row is one solid");
    let rows = &ev
        .value(union)
        .expect("the union holds a value")
        .coincidences;
    let mut pairs: Vec<[u32; 2]> = rows
        .iter()
        .filter_map(|r| match r.origin {
            editor_core::RowOrigin::Judged { pair } => Some(pair),
            _ => None,
        })
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    assert_eq!(
        pairs,
        [[0, 2], [2, 3]],
        "each judged pair at its places as spelled"
    );
    for r in rows.iter() {
        if let editor_core::RowOrigin::Fold { step } = r.origin {
            assert!(
                step == 2 || step == 3,
                "a fold step folds in place 2 or 3: {step}"
            );
        }
    }
}
