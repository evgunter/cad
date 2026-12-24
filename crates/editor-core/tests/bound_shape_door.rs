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

use fixture::{Recorder, len, scl};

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

/// `gap * 2`: a formula, so its end holds an anonymous variable over
/// `gap`.
fn twice_gap() -> Formula {
    Formula::mul(gap(), scl(2.0)).expect("a length times a scalar")
}

/// The formula `var` was written as.
fn written(doc: &ProfileDoc, var: VarId) -> Formula {
    Formula::from(doc.written(&editor_core::Expr::var(var, Dimension::Length)))
}

/// The ends each `BoundDropped` row of `applied` names, with what it
/// read.
fn dropped(
    applied: &editor_core::Applied<editor_core::ProfileProgram>,
) -> Vec<(RecipeNodeId, BoundEnd, Vec<VarId>)> {
    applied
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
        .collect()
}

/// The variable each end of `node`'s band reads, low to high.
fn ends(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<(BoundEnd, VarId)> {
    doc.node(node)
        .expect("live")
        .own_slots()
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

/// **Keeping the high end keeps its variable**: a band made `≤` holds
/// the very variable its high end held, defined as it was, and the
/// document shares no anonymous variable between two readers (VR2).
///
/// Red if the high end is re-minted, written at contact, or reads the
/// low end's variable.
#[test]
fn a_band_made_at_most_keeps_the_high_end_it_had() {
    let (doc, node) = clearance(ClearanceBounds::Within {
        lo: len(0.1),
        hi: twice_gap(),
    });
    let [_, (BoundEnd::High, high)] = ends(&doc, node)[..] else {
        panic!("a band holds both ends")
    };
    let above = shaped(&doc, node, BoundShape::AtMost).expect("a band widens to `≤`");
    assert_eq!(ends(&above.doc, node), vec![(BoundEnd::High, high)]);
    assert_eq!(
        above.doc.var(high).map(|v| v.def().clone()),
        doc.var(high).map(|v| v.def().clone()),
        "the kept end is defined as it was"
    );
    assert_eq!(written(&above.doc, high), written(&doc, high));
    assert!(above.doc.shared_unnamed_vars().is_empty());
}

/// **An end that read `gap` through a formula is reported naming
/// `gap`**: the dropped end's anonymous variable is followed to the
/// named one it reads.
///
/// Red if the report stops at the anonymous holder, which outlives
/// nothing, and so says nothing.
#[test]
fn a_dropped_end_that_read_gap_through_a_formula_names_gap() {
    let (doc, node) = clearance(ClearanceBounds::Within {
        lo: twice_gap(),
        hi: len(0.5),
    });
    let gap = doc.var_named("gap").expect("declared");
    let above = shaped(&doc, node, BoundShape::AtMost).expect("a band widens to `≤`");
    assert_eq!(dropped(&above), vec![(node, BoundEnd::Low, vec![gap])]);
    assert!(above.doc.var(gap).is_some());
}

/// **`= c` is both ends at `c`** (the ruling on PR 8454): `= c` made
/// `≥` or `≤` keeps `c` at the end that shape holds; `≥ c` or `≤ c`
/// made `=` keeps `c`; a band made `=` keeps its low end and reports
/// the high one dropped; `= c` made a band is `[c, c]`, the high end a
/// copy of `c`'s formula, since no two slots read one anonymous
/// variable.
///
/// Red if any of those gains an end at contact instead, or the band's
/// two ends share an anonymous variable.
#[test]
fn equal_is_both_ends_at_its_bound() {
    let (doc, node) = clearance(ClearanceBounds::Equal(twice_gap()));
    let [(BoundEnd::Low, c)] = ends(&doc, node)[..] else {
        panic!("`=` holds its bound at the low slot")
    };
    for (shape, end) in [
        (BoundShape::AtLeast, BoundEnd::Low),
        (BoundShape::AtMost, BoundEnd::High),
    ] {
        let one = shaped(&doc, node, shape).expect("`=` widens to one side");
        assert_eq!(ends(&one.doc, node), vec![(end, c)], "{shape:?} keeps c");
        assert!(dropped(&one).is_empty(), "{shape:?}: {:?}", one.maintenance);
        let back = shaped(&one.doc, node, BoundShape::Equal).expect("one side narrows to `=`");
        assert_eq!(
            ends(&back.doc, node),
            vec![(BoundEnd::Low, c)],
            "{shape:?} then `=` keeps c"
        );
    }

    let band = shaped(&doc, node, BoundShape::Within).expect("`=` opens to a band");
    let [(BoundEnd::Low, lo), (BoundEnd::High, hi)] = ends(&band.doc, node)[..] else {
        panic!("a band holds both ends")
    };
    assert_eq!(lo, c, "the low end keeps c");
    assert_ne!(hi, c, "the high end reads a copy, not c's own variable");
    assert_eq!(
        written(&band.doc, hi),
        written(&doc, c),
        "the high end reads c again"
    );
    assert!(band.doc.shared_unnamed_vars().is_empty());
    assert!(dropped(&band).is_empty(), "{:?}", band.maintenance);

    let named = clearance(ClearanceBounds::Equal(gap()));
    let named_gap = named.0.var_named("gap").expect("declared");
    let both = shaped(&named.0, named.1, BoundShape::Within).expect("`= gap` opens to a band");
    assert_eq!(
        ends(&both.doc, named.1),
        vec![(BoundEnd::Low, named_gap), (BoundEnd::High, named_gap)],
        "a named bound is read at both ends as itself"
    );

    let (wide, at) = clearance(ClearanceBounds::Within {
        lo: len(0.1),
        hi: gap(),
    });
    let [(BoundEnd::Low, low), _] = ends(&wide, at)[..] else {
        panic!("a band holds both ends")
    };
    let wide_gap = wide.var_named("gap").expect("declared");
    let exact = shaped(&wide, at, BoundShape::Equal).expect("a band narrows to `=`");
    assert_eq!(ends(&exact.doc, at), vec![(BoundEnd::Low, low)]);
    assert_eq!(dropped(&exact), vec![(at, BoundEnd::High, vec![wide_gap])]);
}

/// **The shape a claim already has is refused**, as a label it already
/// has is: a log's shape edit always moved a shape.
///
/// Red if the same shape is recorded as an edit.
#[test]
fn the_shape_a_claim_has_is_refused() {
    let (doc, node) = clearance(ClearanceBounds::AtLeast(len(0.2)));
    match shaped(&doc, node, BoundShape::AtLeast) {
        Err(
            refusal @ EditError::BoundShape {
                fault:
                    BoundShapeFault::Unchanged {
                        shape: BoundShape::AtLeast,
                    },
                ..
            },
        ) => assert!(
            refusal.to_string().contains("already at least"),
            "{refusal}"
        ),
        other => panic!("the same shape refuses: {other:?}"),
    }
}
