//! **An assertion's bound shape is written by its own door**
//! (`DocEdit::SetBoundShape`): a value claim takes the shape's relation,
//! and a clearance is rewritten in the shape keeping the ends both
//! shapes hold, an end it gains written at contact and an end it drops
//! reported where it read a variable that outlives it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::{
    AssertionRelation, BoundEnd, BoundShape, BoundShapeFault, Claim, ClearanceBounds, Dimension,
    DocEdit, EditError, Formula, FreeVar, Maintenance, Node, ProfileDoc, RecipeNodeId, SitedRef,
    SlotId, VarDecl, VarId, VarName, apply,
};
use geom_core::Tol;

use fixture::{Recorder, len};

/// A block, `gap` declared, and a clearance between two of the block's
/// facing walls in `bounds`.
fn clearance(bounds: ClearanceBounds<Formula>) -> (ProfileDoc, RecipeNodeId) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("gap"),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.1)),
    });
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let a = crate::m10_5_clearance_interval::extruded(&mut r, &square, 1.0);
    let wall = |seg: u32| SitedRef::new(a, fixture::fname(a, fixture::wall(&r.doc, a, seg)));
    let (one, three) = (wall(1), wall(3));
    let assertion = r.insert(Node::clearance(one, three, bounds));
    (r.doc, assertion)
}

fn gap() -> Formula {
    Formula::named(VarName::from_static("gap"), Dimension::Length)
}

/// The variable each end of `node`'s band reads, low to high.
fn ends(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<(BoundEnd, VarId)> {
    doc.node(node)
        .expect("live")
        .slots()
        .into_iter()
        .map(|slot| {
            let SlotId::ClearanceBound(end) = slot else {
                panic!("a clearance's slots are its bounds: {slot:?}")
            };
            (end, *doc.node(node).unwrap().expr(slot).unwrap())
        })
        .collect()
}

fn shaped(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    shape: BoundShape,
) -> Result<editor_core::Applied<editor_core::ProfileProgram>, EditError> {
    apply(doc, &DocEdit::SetBoundShape { node, shape }, Tol::witness())
}

/// Red if a kept end moves to another variable, a gained end is not
/// written at the constant `0`, or the change reports anything.
#[test]
fn a_shape_keeps_the_ends_it_can_and_writes_a_gained_one_at_contact() {
    let (doc, node) = clearance(ClearanceBounds::AtLeast(len(0.2)));
    let [(BoundEnd::Low, low)] = ends(&doc, node)[..] else {
        panic!("at least holds a low end")
    };
    let band = shaped(&doc, node, BoundShape::Within).expect("a clearance takes a band");
    let [(BoundEnd::Low, kept), (BoundEnd::High, high)] = ends(&band.doc, node)[..] else {
        panic!("a band holds both ends")
    };
    assert_eq!(kept, low, "the low end keeps its variable");
    let gained = band.doc.var(high).and_then(|v| v.def().defined());
    assert!(
        gained.is_some_and(editor_core::Expr::is_zero),
        "the gained high end reads contact: {gained:?}"
    );
    assert!(band.maintenance.is_empty(), "{:?}", band.maintenance);

    let exact = shaped(&band.doc, node, BoundShape::Equal).expect("a band narrows to `=`");
    let Some(Node::Assertion(Claim::Clearance {
        bounds: ClearanceBounds::Equal(at),
        ..
    })) = exact.doc.node(node)
    else {
        panic!("the claim is `= c`")
    };
    assert_eq!(*at, low, "`= c` keeps the low end");
}

/// Red if the end a shape drops is dropped in silence when it read a
/// named variable, or if it is reported when the variable is anonymous
/// with nothing named under it.
#[test]
fn a_dropped_end_that_read_a_named_variable_is_reported() {
    let (doc, node) = clearance(ClearanceBounds::Within {
        lo: gap(),
        hi: len(0.5),
    });
    let above = shaped(&doc, node, BoundShape::AtMost).expect("a band widens to `≤`");
    let gap = doc.var_named("gap").expect("declared");
    let dropped: Vec<_> = above
        .maintenance
        .iter()
        .filter_map(|row| match row {
            Maintenance::BoundDropped {
                assertion,
                end,
                reads,
            } => Some((
                assertion.id(),
                *end,
                reads.iter().map(|v| v.id()).collect::<Vec<_>>(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(dropped, vec![(node, BoundEnd::Low, vec![gap])]);
    assert!(
        above.doc.var(gap).is_some(),
        "the named variable outlives the end"
    );
    assert!(
        above
            .maintenance
            .iter()
            .all(|row| !row.to_string().is_empty()),
        "every row says itself"
    );

    let plain = clearance(ClearanceBounds::Within {
        lo: len(0.1),
        hi: len(0.5),
    });
    let below = shaped(&plain.0, plain.1, BoundShape::AtLeast).expect("a band widens to `≥`");
    assert!(
        below
            .maintenance
            .iter()
            .all(|row| !matches!(row, Maintenance::BoundDropped { .. })),
        "a number dropped reads nothing that outlives it: {:?}",
        below.maintenance
    );
}

/// Red if a value claim's relation is not written, or a band over a
/// value, or a shape on a node that is no assertion, is accepted.
#[test]
fn a_value_claim_takes_a_relation_and_refuses_a_band() {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("x"),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.1)),
    });
    let node = r.insert(Node::Assertion(Claim::Value {
        value: Formula::named(VarName::from_static("x"), Dimension::Length),
        bound: len(0.2),
        relation: AssertionRelation::AtLeast,
    }));
    let at_most = shaped(&r.doc, node, BoundShape::AtMost).expect("a value takes `≤`");
    let Some(Node::Assertion(Claim::Value { relation, .. })) = at_most.doc.node(node) else {
        panic!("still a value claim")
    };
    assert_eq!(*relation, AssertionRelation::AtMost);
    match shaped(&r.doc, node, BoundShape::Within) {
        Err(EditError::BoundShape {
            fault: BoundShapeFault::BandOverValue,
            ..
        }) => {}
        other => panic!("a band over a value refuses: {other:?}"),
    }
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let block = crate::m10_5_clearance_interval::extruded(&mut r, &square, 1.0);
    match shaped(&r.doc, block, BoundShape::AtLeast) {
        Err(EditError::BoundShape {
            fault: BoundShapeFault::NotAnAssertion,
            ..
        }) => {}
        other => panic!("an extrude bounds nothing: {other:?}"),
    }
}
