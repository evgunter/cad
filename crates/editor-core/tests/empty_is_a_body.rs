//! **∅ is a body every seat reads by its algebra** (`docs/DESIGN.md`
//! `[topology.conventions]`): the identity of `∪` and `⊔`, absorbing
//! `∩`, `a − ∅ = a` and `∅ − t = ∅`, a split of ∅ is ∅ on both sides
//! and a mirror of ∅ is ∅. Whether something exists is stated by an
//! assertion over `solids(x)`, the count of its solids
//! (`[assertions]`), which holds over a body and is violated, with both
//! numbers, over ∅.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on, run};
use crate::fixture::insert;
use editor_core::{
    AssertionRelation, AssertionVerdict, Bodies, BooleanValue, Claim, Dimension, Evaluation,
    Formula, MeasurePrimitive, MeasureVerb, Node, Operand, ProfileDoc, RecipeNodeId, SplitSide,
    ValuePayload,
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

/// Whether `id` evaluated to the empty value.
fn is_empty(ev: &Evaluation<f64>, id: RecipeNodeId) -> bool {
    matches!(
        ev.value(id).map(|v| &v.payload),
        Some(ValuePayload::Boolean(BooleanValue::Empty))
    )
}

/// The body `id` holds, or a panic naming what it holds instead.
fn body(ev: &Evaluation<f64>, id: RecipeNodeId) -> &topo::Body<f64> {
    match ev.value(id).map(|v| v.payload.one_body()) {
        Some(Some(Some(b))) => b.body(),
        _ => panic!("{id:?} is no body: {:?}", ev.result(id)),
    }
}

/// **Each body seat reads a spelled ∅ by its algebra**: `∅ ∪ big` and
/// `big ⊔ ∅` are `big`, `big ∩ ∅` is ∅, `big − ∅` is `big`, `∅ − big`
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
        assert!(is_empty(&ev, id), "{what} is ∅: {:?}", ev.result(id));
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
        ev.result(split)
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
        }) => *value,
        _ => panic!("solids is a count: {:?}", ev.result(measure)),
    };
    let verdict = match ev.value(assertion).map(|v| &v.payload) {
        Some(ValuePayload::Assertion(verdict)) => verdict.clone(),
        _ => panic!("the assertion has a verdict: {:?}", ev.result(assertion)),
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
    assert_eq!(MeasureVerb::Solids.admitted(), "a body");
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
