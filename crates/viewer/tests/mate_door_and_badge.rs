//! **The mate door and a space of a copy's own, through the session**
//! (ASSEMBLY.md A11 (2)): a committed mate through undo, redo and
//! replay; and **what the at-rest badge reads**: each `⊔`'s census,
//! over a space other than the world, over the document's own bodies,
//! and counted bin for bin as the kernel counts it ([`census`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::asm;
use pncad::document::{
    AssertionRelation, CheckEvidence, CheckId, ChecksConfig, ChecksReport, Doc, DocRef,
    MeasureVerb, Node, ProfileProgram, Stop, content_pin, run_checks,
};
use pncad::geom_core::Tol;
use pncad::workspace::Workspace;
use viewer::session::{AssertedClaim, AssertedSeat, AtRestBadge, DocSession, Landing, SessionOp};
use viewer::test_support::CLEARANCE_SIDE as SIDE;

/// **The kernel's at-rest findings in `report`, counted by evidence**:
/// each overlap, a part's carried ones among them, loud or quiet as the
/// kernel's own `is_loud` reads it, and each pair the census could not
/// look at. Counted off the evidence rather than through
/// `AtRestBadge::of`, so a row holding the session's badge to it pins
/// every bin.
pub(crate) fn census(report: &ChecksReport) -> AtRestBadge {
    let mut counted = AtRestBadge {
        loud: 0,
        quiet: 0,
        could_not_look: 0,
    };
    for finding in report
        .findings
        .iter()
        .filter(|f| f.check == CheckId::AtRest)
    {
        let loud = match &finding.evidence {
            CheckEvidence::Interference { finding } => finding.is_loud(),
            CheckEvidence::CarriedInterference { finding } => finding.finding.is_loud(),
            evidence => {
                assert!(
                    evidence.could_not_look(),
                    "an at-rest finding is an overlap or a pair the census could not look at: \
                     {evidence:?}"
                );
                counted.could_not_look += 1;
                continue;
            }
        };
        if loud {
            counted.loud += 1;
        } else {
            counted.quiet += 1;
        }
    }
    counted
}

/// **The mate door through the session's history**: committing a mate
/// between post_b, in a space of its own, and the shelf writes post_b's
/// bundle and leaves the shelf's as it was; undo
/// restores the document, redo commits it again, and the mate's edit
/// log replays to the same document with no store, and the document
/// saves and loads.
#[test]
fn the_mate_door_commits_through_undo_redo_and_replay() {
    let tol = Tol::witness();
    let bench = asm::bench("r2door", tol);
    let mut session = asm::open_bench(&bench, tol);
    let own = asm::unpin(&mut session, bench.post_b);
    let before = session.doc().clone();
    assert_eq!(before.node_space(bench.post_b), Some(own));
    let shelf_bundle = crate::fixture::bundle(&before, bench.shelf_i);
    let mate = common::commit_mate_in_one_change(
        &mut session,
        asm::seat_op(&bench, bench.post_b, asm::middle_seat_values()),
    );
    assert_eq!(mate.placement, bench.post_b, "the mate places post_b");
    let after = session.doc().clone();
    assert_eq!(
        crate::fixture::bundle(&after, bench.shelf_i),
        shelf_bundle,
        "the shelf's bundle is kept"
    );
    let out = session.perform(SessionOp::Undo);
    assert!(out.refusal.is_none());
    assert!(session.doc().bit_eq(&before), "undo restores the bundle");
    let out = session.perform(SessionOp::Redo);
    assert!(out.refusal.is_none());
    assert!(session.doc().bit_eq(&after), "redo commits it again");
    let h = session.history();
    let edits: Vec<_> = h
        .path()
        .into_iter()
        .flat_map(|id| h.entry(id).edits().to_vec())
        .collect();
    let replayed = edits
        .iter()
        .fold(h.entry(h.root()).doc().clone(), |doc, edit| {
            pncad::document::apply(&doc, edit, tol)
                .expect("the log replays with no store")
                .doc
        });
    assert!(
        replayed.bit_eq(&after),
        "the log replays to the same document"
    );
    let text = pncad::document::save(&after, tol).expect("the document saves");
    let loaded = pncad::document::load(&text, tol).expect("and loads with no store");
    assert!(loaded.bit_eq(&after), "the load is the same document");
}

/// **The at-rest badge checks a `⊔` the product does not read** — the
/// at-rest check reads every `⊔`'s census. Two posts seated at one spot under the shelf
/// fill one volume in the world, and the kernel reports one loud
/// interference. With the shelf placed into a space of its own, the
/// three live in that space beside one world instance, and a `⊔` of the
/// three is authored there; the product has no overlap, the gate checks
/// the `⊔` by itself and reports the posts' overlap there, and the badge
/// counts it rather than report the product clear.
#[test]
fn the_at_rest_badge_checks_a_space_of_its_own() {
    use pncad::document::{CancelToken, EvalOptions, evaluate, load, save};
    let tol = Tol::witness();
    let bench = asm::bench("r2badge", tol);
    let text = std::fs::read_to_string(&bench.asm_path).unwrap();
    let mut doc = load(&text, tol).unwrap();
    let opts = EvalOptions {
        resolver: Some(std::sync::Arc::new(
            pncad::workspace::Workspace::open(&bench.dir).unwrap(),
        )),
        ..EvalOptions::default()
    };
    let seat = |post| {
        crate::fixture::rest(
            common::head(asm::in_part(post, &bench.post_top)),
            common::head(asm::in_part(bench.shelf_i, &bench.shelf_bottom)),
        )
    };
    // The world-side lone instance, far off.
    asm::instance_at(&mut doc, bench.post, [1.0, 0.0, 0.0], &opts, tol);
    // Both posts at ONE spot under the shelf: undeclared interference.
    for post in [bench.post_a, bench.post_b] {
        doc = crate::fixture::mated(doc, post, seat(post), &asm::middle_seat_values()).0;
    }
    let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, tol);
    let loud = |kernel: &Result<ChecksReport, _>| kernel.as_ref().ok().map(|r| census(r).loud);
    let kernel = run_checks(
        &doc,
        &ev,
        &ChecksConfig::default(),
        &pncad::document::Stop::default(),
        tol,
    );
    assert_eq!(
        loud(&kernel),
        Some(1),
        "placed, the two posts interpenetrate in the world: {:?}",
        kernel.err()
    );
    // The shelf into a space of its own, and the posts with it: they
    // read the shelf's underside.
    let (next, space) = crate::fixture::into_new_space(doc, bench.shelf_i);
    doc = next;
    for post in [bench.post_a, bench.post_b] {
        doc = crate::fixture::mated(doc, post, seat(post), &asm::middle_seat_values()).0;
        assert_eq!(
            doc.node_space(post),
            Some(space),
            "the post joins the shelf"
        );
    }
    let three = [bench.shelf_i, bench.post_a, bench.post_b]
        .into_iter()
        .map(|copy| {
            pncad::document::BodyRead::plain(pncad::document::Operand::Var(
                doc.output(copy, 0).expect("a copy"),
            ))
        })
        .collect();
    doc = crate::fixture::insert(
        doc,
        pncad::document::Node::Assemble {
            members: pncad::document::Bodies::spelled(three),
        },
    )
    .0;
    let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, tol);
    let kernel = run_checks(
        &doc,
        &ev,
        &ChecksConfig::default(),
        &pncad::document::Stop::default(),
        tol,
    );
    assert_eq!(
        loud(&kernel),
        Some(1),
        "the at-rest check reads the shelf's `⊔` by itself: {:?}",
        kernel.err()
    );
    std::fs::write(&bench.asm_path, save(&doc, tol).unwrap()).unwrap();
    let session = asm::open_bench(&bench, tol);
    let badge = session.at_rest().cloned();
    assert_eq!(
        badge,
        Some(viewer::session::AtRestBadge {
            loud: 1,
            quiet: 0,
            could_not_look: 0,
        }),
        "the badge counts the space's overlap with the kernel"
    );
}

/// **A plate and a bolt through it, both the document's own bodies**,
/// each placed into the world, so the product is their `⊔` and nothing
/// in the document instantiates a part. The bolt stands inside the
/// plate's footprint and through its thickness, with no face of either
/// on a carrier of the other's: one overlap of their material.
fn plate_and_bolt(tol: Tol) -> Doc<ProfileProgram> {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("plate-and-bolt", tol);
    let (doc, plate_profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, plate) = common::inserted(
        &doc,
        Node::Extrude {
            profile: plate_profile.into(),
            distance: common::len(0.01),
        },
        tol,
    );
    let (doc, bolt_profile) = common::square_profile(&doc, 0.01, tol);
    let (doc, bolt) = common::inserted(
        &doc,
        Node::Extrude {
            profile: bolt_profile.into(),
            distance: common::len(0.04),
        },
        tol,
    );
    let (doc, _) = common::placed_at(&doc, plate, [0.0; 3], tol);
    let (doc, _) = common::placed_at(&doc, bolt, [0.01, 0.01, -0.01], tol);
    assert!(
        !doc.ids()
            .iter()
            .any(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. }))),
        "the premise: the document instantiates no part"
    );
    doc
}

/// **A `⊔` of the document's own bodies takes the at-rest badge**, and
/// its interference is on it: the census is each `⊔`'s, whatever the
/// document instantiates.
#[test]
fn a_union_of_the_documents_own_bodies_takes_the_at_rest_badge() {
    let tol = Tol::witness();
    let mut session = DocSession::inline(plate_and_bolt(tol), tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);

    assert!(
        session.product_fault().is_none(),
        "the premise: the product gathers: {:?}",
        session.product_fault()
    );
    assert!(
        matches!(session.at_rest(), Some(AtRestBadge { loud, .. }) if *loud > 0),
        "the bolt's overlap with the plate is on the badge: {:?}",
        session.at_rest()
    );
}

/// `xs.len()` blocks, `SIDE` square and 10 mm tall, their left walls at
/// `x` in `xs` and at `y`, each placed into the world once.
fn blocks(mut doc: Doc<ProfileProgram>, xs: &[f64], y: f64, tol: Tol) -> Doc<ProfileProgram> {
    for &x in xs {
        let (with, profile) = common::inserted(&doc, common::rectangle([x, y], SIDE, SIDE), tol);
        let (with, block) = common::inserted(
            &with,
            Node::Extrude {
                profile: profile.into(),
                distance: common::len(0.01),
            },
            tol,
        );
        doc = common::placed(&with, block, tol).0;
    }
    doc
}

/// **The badge is the census's verdict, bin for bin.** A document
/// whose census fills every bin: an instance of a part whose own two
/// blocks overlap (a carried, loud overlap); and four blocks of its own
/// in a row — the first two overlapping 2 mm, quieted by the `Gap` the
/// overlap's own pair offers; the third three ε beside the second,
/// inside the sliver band, a pair the census could not look at; the
/// fourth overlapping the third, loud. The session's badge is
/// [`census`] of the kernel's own run over the landed evaluation.
///
/// Red if the badge drops a bin, moves a finding from one bin to
/// another, or reads anything but the census.
#[test]
fn the_at_rest_badge_counts_each_bin_of_its_census() {
    let tol = Tol::witness();
    let dir = common::tempdir("badge-bins");
    let mut store = Workspace::open(&dir).expect("the empty workspace opens");
    let part = blocks(
        Doc::empty_derived("badge-bins-part", tol),
        &[0.0, SIDE - 0.002],
        0.0,
        tol,
    );
    store
        .save_at(
            &part,
            "part.pncad",
            pncad::workspace::Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            tol,
        )
        .expect("the part stores");
    let mut doc = Doc::empty_derived("badge-bins", tol);
    common::insert_into(
        &mut doc,
        crate::fixture::mated_instance(DocRef {
            id: part.id(),
            pin: content_pin(&part, tol).expect("the pin computes"),
        }),
        tol,
    );
    let second = SIDE - 0.002;
    let third = second + SIDE + 3.0 * tol.eps();
    let doc = blocks(doc, &[0.0, second, third, third + SIDE - 0.002], 0.1, tol);
    let path = store
        .save_at(
            &doc,
            "own.pncad",
            pncad::workspace::Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            tol,
        )
        .expect("the document stores");
    let mut session = DocSession::inline(Doc::empty_derived("badge-bins-boot", tol), tol);
    let outcome = session.perform(SessionOp::Open(path));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();

    let pair = session
        .checks()
        .expect("the registry reports")
        .findings
        .iter()
        .find_map(|f| match &f.evidence {
            CheckEvidence::Interference { finding } if finding.is_loud() => {
                finding.quieting.clone()
            }
            _ => None,
        })
        .expect("the premise: an overlap of the document's own blocks offers its pair");
    let [outer, inner] = pair.references.clone();
    let outcome = session.perform(SessionOp::AddAssertion {
        a: AssertedSeat::Minted(outer),
        b: AssertedSeat::Minted(inner),
        claim: AssertedClaim::Value {
            measure: MeasureVerb::Gap,
            relation: AssertionRelation::AtMost,
            bound: common::len(-0.001),
        },
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(session.pump(), vec![Landing::Landed]);

    let evaluation = session.evaluation_arc().expect("a run landed");
    let report = run_checks(
        session.committed_doc(),
        &**evaluation,
        &ChecksConfig::default(),
        &Stop::default(),
        tol,
    )
    .expect("the registry runs");
    let kernel = census(&report);
    assert!(
        kernel.loud > 0 && kernel.quiet > 0 && kernel.could_not_look > 0,
        "the premise: every bin holds a finding: {kernel:?}\n{report}"
    );
    assert!(
        report
            .findings
            .iter()
            .any(|f| matches!(f.evidence, CheckEvidence::CarriedInterference { .. })),
        "the premise: the part's overlap is carried up: {report}"
    );
    assert_eq!(
        session.at_rest(),
        Some(&kernel),
        "the badge is the census's verdict"
    );
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}
