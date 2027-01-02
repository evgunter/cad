//! **A clearance seat that reads a pick reads the piece the pick
//! reaches**, at every reader of the seat: the interval sweep, the `f64`
//! rebuild that confirms a pair, and the test whether two seats are one
//! body. Two picks of one copy are two bodies; two reads of one pick are
//! one.
//!
//! The fixture is [`two_bolts`]: one copy holds a bolt 1 tall twice,
//! `p1` standing on z = 0 and `p2` [`RAISED`] above it, and `s` is a
//! source that reads `p1`. A lid stands with its underside at z = 5.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_pick_of_a_pick_reaches_the_copy_it_reads::{RAISED, TwoBolts, block, two_bolts};
use crate::fixture::{fname, insert, len};
use editor_core::clearance::{ClearanceReport, ClearanceVerdict};
use editor_core::{
    AssertionVerdict, CancelToken, CapEnd, ClearanceBounds, EvalOptions, Node, Operand, ProfileDoc,
    RecipeNodeId, ValuePayload,
};
use geom_core::{Interval, Tol};

/// Where the lid's underside stands.
const LID: f64 = 5.0;

/// [`two_bolts`] read by single picks, with the lid: `(the fixture with
/// the lid in its document, the lid, the block it places)`.
fn fixture(label: &str) -> (TwoBolts, RecipeNodeId, RecipeNodeId) {
    let mut at = two_bolts(label, |copy, path| Operand::pick(copy, path.to_vec()));
    let (doc, lid_block) = block(at.doc.clone(), 0.1, len(0.5));
    let (doc, lid) = crate::fixture::in_world(
        doc,
        lid_block,
        &editor_core::test_support::shift([0.0, 0.0, LID]),
    );
    at.doc = doc;
    (at, lid, lid_block)
}

/// The claim `a`–`b` at `bounds` inserted in `doc`, and evaluated at `T`.
fn ask<T>(
    doc: &ProfileDoc,
    (a, b): (Operand, Operand),
    bounds: ClearanceBounds<f64>,
) -> ClearanceReport
where
    T: editor_core::test_support::AnyEvaluate,
{
    let Ok(bounds) = bounds.try_map(|&c| Ok::<_, core::convert::Infallible>(len(c)));
    let (doc, claim) = insert(doc.clone(), Node::clearance(a, b, bounds));
    let ev = editor_core::test_support::evaluate_any::<T>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let value = ev
        .usable(claim)
        .unwrap_or_else(|e| panic!("the claim evaluates: {e:?}"));
    let ValuePayload::Assertion(AssertionVerdict::Clearance(report)) = &value.payload else {
        panic!("a clearance's value is its report");
    };
    (**report).clone()
}

/// The distance of the pair that witnesses a violated lower bound.
fn violated_by(report: &ClearanceReport, what: &str) -> f64 {
    match report.verdict() {
        ClearanceVerdict::Violated(w) => {
            w.pair()
                .unwrap_or_else(|| panic!("{what}: a pair witnesses it: {:?}", w.evidence))
                .distance
        }
        other => panic!("{what}: violated: {other:?}\n{}", report.render()),
    }
}

/// Whether `report` holds, and says why where it does not.
fn holds(report: &ClearanceReport, what: &str) {
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Holds),
        "{what}: holds: {:?}\n{}",
        report.verdict(),
        report.render()
    );
}

/// **The raised bolt is confirmed on its own piece**: `p2`'s top is 2
/// below the lid, so `≥ 3` is violated by a pair about 2 apart, as a
/// body seat and as a seat on its top face. `p1`, 4 below, holds `≥ 3`
/// and violates `≥ 5`.
///
/// Red where the `f64` rebuild reads the whole copy at the pick's
/// address: the pair's faces are keys into the piece, and the rebuild
/// measured the lid from the lower bolt, refusing `witness_unverified`.
#[test]
fn a_pick_is_confirmed_on_the_piece_it_reads() {
    let (at, lid, lid_block) = fixture("pick-confirmed-on-its-piece");
    let [p1, p2] = at.picks.map(Operand::Var);
    let top = |pick: Operand| {
        Operand::select(
            pick,
            vec![fname(
                at.bolt,
                editor_core::test_support::cap_role(
                    &at.doc,
                    at.bolt,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                ),
            )],
        )
    };
    let underside = Operand::select(
        Operand::Node(lid),
        vec![fname(
            lid_block,
            editor_core::test_support::cap_role(
                &at.doc,
                lid_block,
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        )],
    );
    let gap = LID - (RAISED + 1.0);
    for (what, seats) in [
        ("p2 whole", (p2.clone(), Operand::Node(lid))),
        ("p2's top", (top(p2), underside.clone())),
    ] {
        let d = violated_by(
            &ask::<Interval>(&at.doc, seats, ClearanceBounds::AtLeast(3.0)),
            what,
        );
        assert!(
            (gap - 1e-9..3.0).contains(&d),
            "{what}: the pair is the raised bolt's, about {gap} apart: {d}"
        );
    }
    holds(
        &ask::<Interval>(
            &at.doc,
            (p1.clone(), Operand::Node(lid)),
            ClearanceBounds::AtLeast(3.0),
        ),
        "p1 ≥ 3",
    );
    let d = violated_by(
        &ask::<Interval>(&at.doc, (top(p1), underside), ClearanceBounds::AtLeast(5.0)),
        "p1's top ≥ 5",
    );
    assert!(
        (LID - 1.0 - 1e-9..5.0).contains(&d),
        "p1's top: the pair is the lower bolt's, about 4 apart: {d}"
    );
}

/// **Two picks of one copy are two bodies, and two reads of one pick are
/// one**: `p1`'s top is 1 below `p2`'s foot, so `≥ 0.5` holds and `≥ 1.5`
/// is violated by a pair about 1 apart. At `f64`, which certifies no
/// clearance, the claim refuses as typed. `s` reads `p1`, so `p1`–`s`
/// is `p1`'s self-clearance, as the lid's with itself is.
///
/// Red where the seats' address leaves the pick out: the two picks were
/// one body, which a debug build panics on in `Sweep::run` ("two sides of
/// one body are read through no motion").
#[test]
fn two_picks_of_one_copy_are_two_bodies() {
    let (at, lid, _) = fixture("two-picks-two-bodies");
    let [p1, p2] = at.picks.map(Operand::Var);
    let apart = (p1.clone(), p2.clone());
    holds(
        &ask::<Interval>(&at.doc, apart.clone(), ClearanceBounds::AtLeast(0.5)),
        "p1–p2 ≥ 0.5",
    );
    let d = violated_by(
        &ask::<Interval>(&at.doc, apart.clone(), ClearanceBounds::AtLeast(1.5)),
        "p1–p2 ≥ 1.5",
    );
    assert!(
        (RAISED - 1.0 - 1e-9..1.5).contains(&d),
        "p1–p2: the pair spans the gap between the bolts, about 1: {d}"
    );
    let at_f64 = ask::<f64>(&at.doc, apart, ClearanceBounds::AtLeast(0.5));
    assert!(
        matches!(
            at_f64.verdict(),
            ClearanceVerdict::Refused(r) if r.name() == "needs_certifying_lane"
        ),
        "p1–p2 at f64: refuses as uncertified: {:?}",
        at_f64.verdict()
    );
    let one = ask::<Interval>(
        &at.doc,
        (p1, Operand::Var(at.s)),
        ClearanceBounds::AtLeast(0.5),
    );
    let lid_itself = ask::<Interval>(
        &at.doc,
        (Operand::Node(lid), Operand::Node(lid)),
        ClearanceBounds::AtLeast(0.5),
    );
    assert_eq!(
        one.verdict().label(),
        lid_itself.verdict().label(),
        "p1–s is one body's self-clearance, as lid–lid: {:?} against {:?}",
        one.verdict(),
        lid_itself.verdict()
    );
    assert!(
        !matches!(one.verdict(), ClearanceVerdict::Refused(_)),
        "p1–s answers: {:?}",
        one.verdict()
    );
}

/// **A pick buried in another pick of its copy violates**: one copy
/// holds a block 1 wide and 1 tall, and a block 0.2 wide and 0.5 tall in
/// its middle, every face of it 0.25 or more from the large one's. Two
/// body seats select their material, so `≥ 0.1` is violated by a point
/// of the small block in the large one.
///
/// Red where the two picks are one body: the clearance is then a
/// self-clearance, whose material is not asked.
#[test]
fn a_pick_buried_in_another_pick_violates() {
    use crate::p2_split::named_pick;
    let doc = ProfileDoc::empty_derived("buried-pick", Tol::witness());
    let (doc, large) = block(doc, 0.5, len(1.0));
    let (doc, small) = block(doc, 0.1, len(0.5));
    let (doc, small) = crate::fixture::slid(doc, large, small, [0.0, 0.0, 0.25]);
    let members = editor_core::Bodies::spelled(vec![large.into(), small.into()]);
    let (doc, whole) = insert(doc, Node::Assemble { members });
    let (doc, copy) = crate::fixture::place(doc, whole);
    let pick = |doc: ProfileDoc, of: RecipeNodeId, name| {
        let out = doc.output(of, 0).expect("a body");
        named_pick(doc, Operand::pick(Operand::Node(copy), vec![out]), name)
    };
    let (doc, outer) = pick(doc, large, "outer");
    let (doc, inner) = pick(doc, small, "inner");
    let report = ask::<Interval>(
        &doc,
        (Operand::Var(inner), Operand::Var(outer)),
        ClearanceBounds::AtLeast(0.1),
    );
    let ClearanceVerdict::Violated(w) = report.verdict() else {
        panic!(
            "the buried pick violates: {:?}\n{}",
            report.verdict(),
            report.render()
        );
    };
    assert!(
        matches!(w.evidence, editor_core::clearance::Evidence::Buried(_)),
        "a point of the inner pick in the outer's material witnesses it: {:?}",
        w.evidence
    );
}
