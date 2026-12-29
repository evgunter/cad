//! **A bridge's meeting of two edges it minted is quiet under a `Gap`
//! over the record's two faces** (`[assertions.quiet]`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_check_carries_the_assertion_that_quiets_it::{checks_of, refuses_at_error};
use crate::blocks::{block, block_on, failure, run};
use crate::fixture::{insert, len, slid, union_over};

use editor_core::{
    AssertionRelation, AssertionVerdict, CheckEvidence, CheckFinding, CheckId, FindingSubject,
    LoopProgram, MeasurePrimitive, NamedCell, NamedCoincidence, Node, Operand, ProfileDoc,
    ProfileProgram, RecipeNodeId, SitedRef, ValuePayload,
};
use geom_core::Tol;
use topo::{DecisionSite, Relation};

/// A rod of radius `r` about `(cx, cy)` on its own xy, `h` up its own
/// z: a construction.
fn rod(doc: ProfileDoc, (cx, cy): (f64, f64), r: f64, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::circle_split(cx, cy, r, 2, 0.0)
                    .expect("a finite circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(h),
            slide: editor_core::straight(),
        },
    )
}

/// `Gap` over `refs` related to `bound` by `relation`: the document
/// after it, and the assertion.
fn gap(
    doc: &ProfileDoc,
    refs: [Operand; 2],
    relation: AssertionRelation,
    bound: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, measure) = crate::fixture::measure_node(
        doc,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        refs.to_vec(),
    );
    let value = crate::fixture::value_of(&doc, measure);
    insert(
        doc,
        Node::Assertion(editor_core::Claim::Value {
            value,
            bound: len(bound),
            relation,
        }),
    )
}

/// The selection reference a row's entity cell is.
fn site(doc: &ProfileDoc, cell: &NamedCell) -> SitedRef {
    let NamedCell::Entity { input, name } = cell else {
        panic!("an entity cell: {cell:?}")
    };
    SitedRef::new(doc.operation_of(*input).expect("a live read"), name.clone())
}

/// `doc`'s checks, after the assertion `holding` is confirmed to hold.
fn checks(doc: &ProfileDoc, holding: Option<RecipeNodeId>) -> editor_core::ChecksReport {
    let ev = run(doc);
    if let Some(assertion) = holding {
        assert!(
            matches!(
                ev.value(assertion).map(|v| &v.payload),
                Some(ValuePayload::Assertion(AssertionVerdict::Holds { .. }))
            ),
            "the premise is an assertion that holds"
        );
    }
    checks_of(doc, &ev)
}

/// The lint's finding over `row`, decided at `node`.
fn finding(
    report: &editor_core::ChecksReport,
    node: RecipeNodeId,
    row: &NamedCoincidence,
) -> CheckFinding {
    let found: Vec<&CheckFinding> = report
        .findings
        .iter()
        .filter(|f| {
            f.check == CheckId::UnprovenCoincidence
                && f.subject == FindingSubject::Node(node)
                && matches!(&f.evidence, CheckEvidence::UnprovenCoincidence { row: r, .. } if **r == *row)
        })
        .collect();
    let [one] = found.as_slice() else {
        panic!("one finding over {row:?}: {found:?}\n{report}")
    };
    (*one).clone()
}

/// **A rod on a plate, then a box over both tops**: the bridge's bottom
/// mints a line on the plate's face and a half circle on the rod's wall,
/// tangent at the touch line's end, and the union decides their meeting
/// at its door (`MintedEdgesMeet`, a `Meet` of the plate's face and the
/// rod's wall). The finding over it is loud and refuses at `Error` with
/// nothing asserted. A `Gap = 0` over the two faces says it, in either
/// order, as it said the same row when the door filed it as a vertex
/// fusion; a `Gap ≥ 0` or `Gap ≤ 0.01` does not.
///
/// *Breaks if* the site has no `Gap` arm, or the union files the meeting
/// elsewhere.
#[test]
fn a_bridges_minted_edges_meeting_is_quiet_under_its_gap() {
    let doc = ProfileDoc::empty_derived("atrest-op-bridge", Tol::witness());
    let (doc, plate) = block(doc, (-2.0, 2.0), (-2.0, 2.0), 1.0);
    let (doc, rod) = rod(doc, (0.0, 2.5), 0.5, 0.5);
    let (doc, rod) = slid(doc, plate, rod, [0.0, 0.0, 0.25]);
    let (doc, bridge) = block_on(doc, plate, (-1.0, 1.0), (1.0, 2.5), 0.6, 1.0);
    let (doc, first) = union_over(doc, &[plate, rod]);
    let (doc, union) = union_over(doc, &[first, bridge]);
    let ev = run(&doc);
    if let Some(e) = failure(&ev, union) {
        panic!("the bridge refused: {e:?}");
    }
    let rows = ev
        .value(union)
        .expect("the union evaluated")
        .coincidences
        .to_vec();
    let meet = rows
        .iter()
        .find(|r| r.site == DecisionSite::MintedEdgesMeet)
        .unwrap_or_else(|| panic!("the bridge's door row: {rows:?}"));
    assert_eq!(meet.relation, Relation::Meet, "a meeting: {meet:?}");
    let [a, b] = meet.cells.as_slice() else {
        panic!("a row of two cells: {meet:?}")
    };
    let (a, b): (Operand, Operand) = (site(&doc, a).into(), site(&doc, b).into());
    let loud = checks(&doc, None);
    let found = finding(&loud, union, meet);
    assert!(found.quiet.is_none(), "nothing asserted: {found}");
    assert!(
        refuses_at_error(&loud, &found),
        "loud, it refuses at Error: {found}"
    );
    for (refs, order) in [
        ([a.clone(), b.clone()], "in the row's order"),
        ([b.clone(), a.clone()], "swapped"),
    ] {
        let (doc, assertion) = gap(&doc, refs, AssertionRelation::Equal, 0.0);
        let report = checks(&doc, Some(assertion));
        let found = finding(&report, union, meet);
        assert_eq!(found.quiet, Some(assertion), "{order}: {report}");
        assert!(
            !refuses_at_error(&report, &found),
            "{order}: quiet refuses nothing"
        );
    }
    for (relation, bound, variant) in [
        (AssertionRelation::AtLeast, 0.0, "≥ 0"),
        (AssertionRelation::AtMost, 0.01, "≤ 0.01"),
    ] {
        let (doc, assertion) = gap(&doc, [a.clone(), b.clone()], relation, bound);
        let report = checks(&doc, Some(assertion));
        assert_eq!(
            finding(&report, union, meet).quiet,
            None,
            "{variant} quiets nothing"
        );
    }
}
