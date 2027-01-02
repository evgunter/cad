//! **A pick of a pick, and a selection of a pick, read the copy their
//! outermost pick reads** (`Doc::pick_path`): its placement is upstream
//! of the reader, so the reader's keys hash it and the schedule runs it
//! first. An edit that moves the piece re-evaluates the reader, and an
//! evaluation over a prior is the fresh evaluation of the same document.
//!
//! The fixture: a free length `h`; a bolt `h` tall beside a plate,
//! assembled, that assembly assembled again beside a cap, and the whole
//! placed in the world. Every row reads the bolt out of the copy. The
//! last three rows' copy holds the bolt twice ([`two_bolts`]), and what
//! moves is which of the two a name reads.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{fname, insert, len, on_frame, place, square, step, stood};
use crate::p2_split::named_pick;
use editor_core::test_support::cap_role;
use editor_core::{
    Bodies, BodyRead, CancelToken, CapEnd, Dimension, DocEdit, EvalOptions, Evaluation, Formula,
    FreeValue, FreeVar, MeasurePrimitive, Node, Operand, ProfileDoc, RecipeNodeId, UnitSym,
    ValuePayload, VarDecl, VarId, VarName,
};
use geom_core::{Interval, Tol};

pub(crate) fn evaluate(
    doc: &ProfileDoc,
    prior: Option<&Evaluation<f64>>,
    parallel: bool,
) -> Evaluation<f64> {
    editor_core::test_support::evaluate(
        doc,
        prior,
        &CancelToken::new(),
        &EvalOptions {
            parallel,
            ..EvalOptions::default()
        },
        Tol::witness(),
    )
}

/// A block of half-side `half`, `height` deep, centred on its own xy.
pub(crate) fn block(doc: ProfileDoc, half: f64, height: Formula) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, half)],
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: height,
            slide: editor_core::straight(),
        },
    )
}

/// The fixture: `(doc, bolt, the copy, bolt ⊔ plate's output, the
/// bolt's output)`.
pub(crate) fn nested(
    label: &str,
) -> (
    ProfileDoc,
    RecipeNodeId,
    RecipeNodeId,
    editor_core::VarId,
    editor_core::VarId,
) {
    let doc = ProfileDoc::empty_derived(label, Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("h"),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 1.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: None,
            }),
        },
    );
    let h = Formula::named(VarName::from_static("h"), Dimension::Length);
    let (doc, bolt) = block(doc, 0.2, h);
    let (doc, plate) = block(doc, 0.5, len(0.25));
    let (doc, plate) = crate::fixture::slid(doc, bolt, plate, [2.0, 0.0, 0.0]);
    let (doc, pair) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![bolt.into(), plate.into()]),
        },
    );
    let (doc, cap) = block(doc, 0.1, len(0.5));
    let (doc, cap) = crate::fixture::slid(doc, bolt, cap, [-2.0, 0.0, 0.0]);
    let (doc, whole) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![pair.into(), cap.into()]),
        },
    );
    let (doc, copy) = place(doc, whole);
    let pair_out = doc.output(pair, 0).expect("the pair");
    let bolt_out = doc.output(bolt, 0).expect("the bolt");
    (doc, bolt, copy, pair_out, bolt_out)
}

/// `doc` with `h` set to `value`.
pub(crate) fn set_h(doc: ProfileDoc, value: f64) -> ProfileDoc {
    let var = doc.var_named("h").expect("declared");
    step(
        doc,
        DocEdit::SetVarValue {
            var: var.into(),
            value: FreeValue::Continuous(value),
        },
    )
    .0
}

/// `node`'s highest point where it stands.
fn top(ev: &Evaluation<f64>, node: RecipeNodeId) -> f64 {
    assert!(
        ev.node_error(node).is_none(),
        "{node:?} builds: {:?}",
        ev.node_error(node).map(|e| e.kind.to_string())
    );
    crate::intent_s6_c_trace::max_at(ev, node, 2)
}

/// What the gap `measure` measures.
fn gap(ev: &Evaluation<f64>, measure: RecipeNodeId) -> f64 {
    match ev.value(measure).map(|v| &v.payload) {
        Some(ValuePayload::Measure { value, .. }) => *value,
        _ => panic!(
            "the gap measures: {:?}",
            ev.node_error(measure).map(|e| e.kind.to_string())
        ),
    }
}

/// A placement in the world of the bolt read through a pick of a pick
/// (`copy[pair][bolt]`): `(doc, the placement)`.
fn the_bolt_by_a_pick_of_a_pick(label: &str) -> (ProfileDoc, RecipeNodeId) {
    let (doc, _, copy, pair, bolt) = nested(label);
    insert(
        doc,
        stood(BodyRead::plain(Operand::pick(
            Operand::pick(Operand::Node(copy), vec![pair]),
            vec![bolt],
        ))),
    )
}

/// **A pick of a pick is read again when the piece it reads moves**:
/// the bolt grows, and the placement reading it through a pick of a pick
/// is rebuilt over the prior as it is fresh.
///
/// Red on main, where the placement read no operation
/// (`Doc::read_ports` stopped at a placement that is a pick): its keys
/// held across the edit and the prior's bolt was served.
#[test]
fn a_pick_of_a_pick_is_read_again_when_its_piece_moves() {
    let (doc, reader) = the_bolt_by_a_pick_of_a_pick("pick-of-pick-moves");
    let before = evaluate(&doc, None, false);
    assert!(
        (top(&before, reader) - 1.0).abs() < 1e-9,
        "premise: the bolt stands 1 tall"
    );
    let doc = set_h(doc, 1.5);
    let served = evaluate(&doc, Some(&before), false);
    let fresh = evaluate(&doc, None, false);
    assert!(
        (top(&fresh, reader) - 1.5).abs() < 1e-9,
        "the bolt stands 1.5 tall, fresh"
    );
    assert_eq!(
        top(&served, reader),
        top(&fresh, reader),
        "the placement over the prior is the fresh one"
    );
}

/// **A pick of a pick's placement runs after the copy it reads**: the
/// parallel walk runs a node after the nodes upstream of it, level by
/// level, and the placement is a level past the copy.
///
/// Red on main, where the placement read no operation and stood at the
/// first level beside the bolt, so the parallel walk ran it before the
/// copy was built.
#[test]
fn a_pick_of_a_pick_is_scheduled_after_the_copy_it_reads() {
    let (doc, reader) = the_bolt_by_a_pick_of_a_pick("pick-of-pick-order");
    let serial = evaluate(&doc, None, false);
    let parallel = evaluate(&doc, None, true);
    assert_eq!(
        top(&parallel, reader),
        top(&serial, reader),
        "the parallel walk builds the placement as the serial one does"
    );
}

/// **A selection of a pick is read again when the piece it reads
/// moves**: a gap from the bolt's top, read through a pick of the copy's
/// piece, to a fixed plane above it.
///
/// Red on main, where the selection read no operation: the measure's
/// keys held across the edit and the prior's gap was served.
#[test]
fn a_selection_of_a_pick_is_read_again_when_its_piece_moves() {
    let (doc, bolt, copy, pair, bolt_out) = nested("selection-of-pick-moves");
    let (doc, lid_block) = block(doc, 0.1, len(0.5));
    let (doc, lid) = crate::fixture::in_world(
        doc,
        lid_block,
        &editor_core::test_support::shift([0.0, 0.0, 3.0]),
    );
    let (doc, measure) = crate::fixture::measure_node(
        &doc,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        vec![
            Operand::select(
                Operand::pick(
                    Operand::pick(Operand::Node(copy), vec![pair]),
                    vec![bolt_out],
                ),
                vec![fname(
                    bolt,
                    cap_role(&doc, bolt, CapEnd::End, geom_core::Tol::witness()),
                )],
            ),
            Operand::select(
                Operand::Node(lid),
                vec![fname(
                    lid_block,
                    cap_role(&doc, lid_block, CapEnd::Start, geom_core::Tol::witness()),
                )],
            ),
        ],
    );
    let before = evaluate(&doc, None, false);
    let doc = set_h(doc, 1.5);
    let served = evaluate(&doc, Some(&before), false);
    let fresh = evaluate(&doc, None, false);
    assert!(
        (gap(&before, measure) - gap(&fresh, measure) - 0.5).abs() < 1e-9,
        "premise: the gap closes by the bolt's growth: {} then {}",
        gap(&before, measure),
        gap(&fresh, measure)
    );
    assert_eq!(
        gap(&served, measure),
        gap(&fresh, measure),
        "the gap over the prior is the fresh one"
    );
}

/// How far above the first bolt the second stands in [`two_bolts`].
pub(crate) const RAISED: f64 = 2.0;

/// One copy that holds one bolt twice, and a name that reads one of them.
pub(crate) struct TwoBolts {
    pub(crate) doc: ProfileDoc,
    pub(crate) bolt: RecipeNodeId,
    /// The picks of the lower bolt and of the raised one, each named.
    pub(crate) picks: [VarId; 2],
    /// The source `s`, which reads the first of `picks`.
    pub(crate) s: VarId,
}

/// A bolt 1 tall beside a plate, assembled; that assembly assembled with
/// its own copy [`RAISED`] above it, and the whole placed in the world.
/// `pick` spells the bolt out of the copy, through the assembly given and
/// then the bolt.
pub(crate) fn two_bolts(label: &str, pick: fn(Operand, [VarId; 2]) -> Operand) -> TwoBolts {
    let doc = ProfileDoc::empty_derived(label, Tol::witness());
    let (doc, bolt) = block(doc, 0.2, len(1.0));
    let (doc, plate) = block(doc, 0.5, len(0.25));
    let (doc, plate) = crate::fixture::slid(doc, bolt, plate, [2.0, 0.0, 0.0]);
    let assembled = |doc, of: [RecipeNodeId; 2]| {
        let members = Bodies::spelled(of.map(Into::into).to_vec());
        insert(doc, Node::Assemble { members })
    };
    let (doc, pair) = assembled(doc, [bolt, plate]);
    let (doc, raised) = crate::fixture::slid(doc, pair, pair, [0.0, 0.0, RAISED]);
    let (doc, whole) = assembled(doc, [pair, raised]);
    let (doc, copy) = place(doc, whole);
    let out = |node| doc.output(node, 0).expect("a body");
    let [lower, upper] = [pair, raised].map(|via| pick(Operand::Node(copy), [out(via), out(bolt)]));
    let (doc, p1) = named_pick(doc, lower, "p1");
    let (doc, p2) = named_pick(doc, upper, "p2");
    let edit = DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::source(Operand::Var(p1)),
    };
    let doc = step(doc, edit).0;
    let s = doc.var_named("s").expect("declared");
    TwoBolts {
        doc,
        bolt,
        picks: [p1, p2],
        s,
    }
}

/// `doc`, built on `at`'s, with `s` reading the raised bolt's pick.
fn re_pointed(at: &TwoBolts, doc: ProfileDoc) -> ProfileDoc {
    let edit = DocEdit::DefineVar {
        var: at.s.into(),
        def: VarDecl::source(Operand::Var(at.picks[1])),
        fresh: Vec::new(),
    };
    step(doc, edit).0
}

/// **A selection in a name is read again when the name goes from one pick
/// to another**: a gap from the top of the bolt that `s` reads to a fixed
/// plane. The selection, its names and the copy stand across the edit, so
/// the pick's path alone tells the two gaps apart.
#[test]
fn a_selection_is_read_again_when_its_name_goes_to_another_pick() {
    let at = two_bolts("selection-re-pointed", |copy, path| {
        Operand::pick(copy, path.to_vec())
    });
    let (doc, lid_block) = block(at.doc.clone(), 0.1, len(0.5));
    let (doc, lid) = crate::fixture::in_world(
        doc,
        lid_block,
        &editor_core::test_support::shift([0.0, 0.0, 5.0]),
    );
    let (doc, measure) = crate::fixture::measure_node(
        &doc,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        vec![
            Operand::select(
                Operand::Var(at.s),
                vec![fname(
                    at.bolt,
                    cap_role(&doc, at.bolt, CapEnd::End, geom_core::Tol::witness()),
                )],
            ),
            Operand::select(
                Operand::Node(lid),
                vec![fname(
                    lid_block,
                    cap_role(&doc, lid_block, CapEnd::Start, geom_core::Tol::witness()),
                )],
            ),
        ],
    );
    let before = evaluate(&doc, None, false);
    let doc = re_pointed(&at, doc);
    let served = evaluate(&doc, Some(&before), false);
    let fresh = evaluate(&doc, None, false);
    assert!(
        (gap(&before, measure) - gap(&fresh, measure) - RAISED).abs() < 1e-9,
        "premise: the raised bolt's gap is the smaller by its height: {} then {}",
        gap(&before, measure),
        gap(&fresh, measure)
    );
    assert_eq!(
        gap(&served, measure),
        gap(&fresh, measure),
        "the gap over the prior is the fresh one"
    );
}

/// **A placement of a name is built again when the name goes from one
/// pick of a pick to another**: the outer picks' own steps are both the
/// bolt, so the inner pick's step alone tells the two apart.
///
/// Red if `eval::wire::pose::key_words` leaves the inner pick's step out.
#[test]
fn a_placement_is_built_again_when_its_name_goes_to_another_pick_of_a_pick() {
    let at = two_bolts("placement-re-pointed", |copy, [via, bolt]| {
        Operand::pick(Operand::pick(copy, vec![via]), vec![bolt])
    });
    let (doc, reader) = insert(at.doc.clone(), stood(BodyRead::plain(Operand::Var(at.s))));
    let before = evaluate(&doc, None, false);
    let doc = re_pointed(&at, doc);
    let served = evaluate(&doc, Some(&before), false);
    let fresh = evaluate(&doc, None, false);
    assert!(
        (top(&fresh, reader) - top(&before, reader) - RAISED).abs() < 1e-9,
        "premise: the raised bolt stands higher: {} then {}",
        top(&before, reader),
        top(&fresh, reader)
    );
    assert_eq!(
        top(&served, reader),
        top(&fresh, reader),
        "the placement over the prior is the fresh one"
    );
}

/// `doc` evaluated at `Interval`, whose lane decides a clearance.
fn at_interval(doc: &ProfileDoc, prior: Option<&Evaluation<Interval>>) -> Evaluation<Interval> {
    editor_core::test_support::evaluate(
        doc,
        prior,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

/// **A clearance of a name is asked again when the name goes from one
/// pick to another**: the bolt that `s` reads is to be 3 clear of a slab
/// below, which the lower bolt (2 above it) is not and the raised one (4
/// above it) is. A clearance's seat is no body seat
/// (`Node::body_reads`). Red if `eval::wire::pose::key_words` leaves the
/// path of a pick read whole out.
#[test]
fn a_clearance_is_asked_again_when_its_name_goes_to_another_pick() {
    let at = two_bolts("clearance-re-pointed", |copy, path| {
        Operand::pick(copy, path.to_vec())
    });
    let (doc, slab) = block(at.doc.clone(), 0.1, len(0.5));
    let below = editor_core::test_support::shift([0.0, 0.0, -2.5]);
    let (doc, slab) = crate::fixture::in_world(doc, slab, &below);
    let bounds = editor_core::ClearanceBounds::AtLeast(len(3.0));
    let (doc, claim) = insert(
        doc,
        Node::clearance(Operand::Var(at.s), Operand::Node(slab), bounds),
    );
    let holds = |ev: &Evaluation<Interval>| match ev.value(claim).map(|v| &v.payload) {
        Some(ValuePayload::Assertion(verdict)) => verdict.holds() == Some(true),
        _ => panic!("the clearance answers: {:?}", ev.stand(claim)),
    };
    let before = at_interval(&doc, None);
    let doc = re_pointed(&at, doc);
    let served = at_interval(&doc, Some(&before));
    let fresh = at_interval(&doc, None);
    assert!(!holds(&before), "premise: the lower bolt is nearer than 3");
    assert!(holds(&fresh), "premise: the raised bolt is 3 clear");
    assert!(
        holds(&served),
        "the clearance over the prior is the fresh one"
    );
}
