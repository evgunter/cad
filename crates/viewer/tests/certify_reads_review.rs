//! **Reviewer's rows on the certify job's memo**: random edit sequences
//! over a scene whose clearances share nodes, and over the corpus, each
//! step's kept answer held to a run from nothing and to the whole
//! document's own evaluation.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::sync::{Arc, Mutex};

use editor_core::{
    AssertionVerdict, EvalOptions, Evaluation, ResolveFailure, ResolveFault, Stand, ValuePayload,
    VarDecl, VarRef,
};
use pncad::analysis::{ClearanceAnswer, ClearanceMemo, ClearanceOutcome, clearances_at_nominal};
use pncad::document::{
    CancelToken, ClearanceBounds, Dimension, DocEdit, DocRef, Formula, FreeVar, Node, Operand,
    PartResolver, ProfileDoc, ProfileProgram, RecipeNodeId, Speaker, Stop, Stopped, VarName,
};
use pncad::geom_core::{Interval, Tol};
use test_utils::fuzz;
use viewer::test_support::{
    edited, inserted, len, placed, row_of_copies, try_edited, try_inserted,
};

use crate::common::{self, asm};
use crate::corpus;

/// Every version it was ever handed, as the session's store keeps them.
#[derive(Debug, Default)]
struct Shelf {
    versions: Mutex<Vec<(DocRef, ProfileDoc)>>,
}

impl Shelf {
    fn hold(&self, doc: ProfileDoc, tol: Tol) -> DocRef {
        let pin = editor_core::content_pin(&doc, tol).expect("the pin computes");
        let held = DocRef { id: doc.id(), pin };
        self.versions.lock().expect("a lock").push((held, doc));
        held
    }
}

impl PartResolver for Shelf {
    fn resolve(&self, doc_ref: &DocRef, _tol: Tol) -> Result<ProfileDoc, ResolveFailure> {
        self.versions
            .lock()
            .expect("a lock")
            .iter()
            .find(|(held, _)| held == doc_ref)
            .map(|(_, doc)| doc.clone())
            .ok_or_else(|| ResolveFailure {
                fault: ResolveFault::NotHeld,
                message: "not held".into(),
            })
    }
}

fn asserted(doc: &ProfileDoc) -> Vec<RecipeNodeId> {
    doc.ids()
        .iter()
        .copied()
        .filter(|&id| {
            matches!(
                doc.node(id),
                Some(Node::Assertion(editor_core::Claim::Clearance { .. }))
            )
        })
        .collect()
}

/// The clearances as the whole document's own run from nothing has them. It
/// asks what the door asks: no size that builds in a refused blend's place
/// ([`Stop::options`]).
pub(crate) fn whole(
    doc: &ProfileDoc,
    resolver: Option<Arc<dyn PartResolver>>,
    tol: Tol,
) -> Vec<ClearanceAnswer> {
    let opts = EvalOptions {
        resolver,
        remedies: false,
        ..EvalOptions::default()
    };
    let ev: Evaluation<Interval> =
        editor_core::test_support::evaluate(doc, None, &CancelToken::new(), &opts, tol);
    asserted(doc)
        .into_iter()
        .map(|assertion| {
            let answer = match ev.stand(assertion) {
                Ok(Stand::Value(v)) => match &v.payload {
                    ValuePayload::Assertion(AssertionVerdict::Clearance(report)) => {
                        ClearanceOutcome::of(report.verdict(), Speaker::of(doc))
                    }
                    other => panic!("not a clearance: {}", other.kind_name()),
                },
                Ok(Stand::Family(_)) => ClearanceOutcome::over_members(doc, assertion),
                Err(_) => ClearanceOutcome::Unanswered {
                    sentence: ev
                        .node_error(assertion)
                        .expect("a failure has an error")
                        .kind_spoken(doc, &ev),
                },
            };
            ClearanceAnswer { assertion, answer }
        })
        .collect()
}

fn ask(
    doc: &ProfileDoc,
    memo: &mut ClearanceMemo,
    resolver: Option<Arc<dyn PartResolver>>,
    stop: &Stop,
    tol: Tol,
) -> Result<Vec<ClearanceAnswer>, Stopped> {
    clearances_at_nominal(doc, memo, resolver, stop, tol)
}

/// A job canceled `after` micros in: it answers either as a whole run
/// does or that it was stopped.
fn canceled_job(
    doc: &ProfileDoc,
    memo: &mut ClearanceMemo,
    resolver: Option<Arc<dyn PartResolver>>,
    after: u64,
    tol: Tol,
) -> bool {
    let token = CancelToken::new();
    let theirs = token.clone();
    let clock = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_micros(after));
        theirs.cancel();
    });
    let stopped = match ask(doc, memo, resolver.clone(), &Stop::canceled_by(&token), tol) {
        Err(Stopped::Canceled) => true,
        Err(other) => panic!("{other:?}"),
        Ok(answers) => {
            assert_eq!(
                answers,
                whole(doc, resolver, tol),
                "a job that beat its token"
            );
            false
        }
    };
    clock.join().expect("the clock");
    stopped
}

fn part(width: f64, tol: Tol) -> ProfileDoc {
    asm::box_part("certify-review-part", width, 0.02, 0.01, tol)
}

struct Scene {
    doc: ProfileDoc,
    shelf: Arc<Shelf>,
    parts: Vec<DocRef>,
}

fn block(
    doc: ProfileDoc,
    at: [f64; 2],
    size: f64,
    h: Formula,
    tol: Tol,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = inserted(&doc, common::rectangle(at, size, size), tol);
    let (doc, body) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: h,
            slide: pncad::document::straight(),
        },
        tol,
    );
    placed(&doc, body, tol)
}

/// Blocks, two instances of a part, a union over a row and one of two
/// blocks, and clearances over them that share their nodes.
fn scene(tol: Tol) -> Scene {
    let shelf = Arc::new(Shelf::default());
    let parts: Vec<DocRef> = [0.02, 0.024, 0.028]
        .into_iter()
        .map(|w| shelf.hold(part(w, tol), tol))
        .collect();
    let opts = EvalOptions {
        resolver: Some(shelf.clone()),
        ..EvalOptions::default()
    };
    let mut doc = ProfileDoc::empty_derived("certify-review", tol);
    let name = |n: &str| VarName::new(n).expect("a name");
    for (n, def) in [
        (
            "gap",
            VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.005)),
        ),
        (
            "tall",
            VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.01)),
        ),
        (
            "half",
            VarDecl::Defined(
                Formula::div(
                    Formula::named(name("tall"), Dimension::Length),
                    viewer::test_support::scl(2.0),
                )
                .expect("a length"),
            ),
        ),
    ] {
        doc = edited(&doc, DocEdit::DeclareVar { name: name(n), def }, tol).0;
    }
    let var = |n: &str| Formula::named(name(n), Dimension::Length);
    let (d, a) = block(doc, [0.0, 0.0], 0.02, var("tall"), tol);
    let (d, b) = block(d, [0.03, 0.0], 0.02, var("half"), tol);
    let (d, c) = block(d, [0.01, 0.01], 0.02, len(0.02), tol);
    let (mut d, _stray) = block(d, [0.0, 0.3], 0.02, var("tall"), tol);
    let i1 = asm::instance_at(&mut d, parts[0], [0.0, 0.06, 0.0], &opts, tol);
    let i2 = asm::instance_at(&mut d, parts[0], [0.03, 0.06, 0.0], &opts, tol);
    let (d, fused) = inserted(
        &d,
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![
                Operand::Node(a).into(),
                Operand::Node(c).into(),
            ]),
        },
        tol,
    );
    let (d, dot) = block(d, [0.0, -0.05], 0.004, var("tall"), tol);
    let (d, row) = row_of_copies(&d, dot, 3, (pncad::document::TargetAxis::X, 0.01), tol);
    let (d, comb) = inserted(
        &d,
        Node::Union {
            members: pncad::document::Bodies::Family(Operand::Node(row).into()),
        },
        tol,
    );
    let mut doc = d;
    for (x, y, bounds) in [
        (a, b, ClearanceBounds::AtLeast(var("gap"))),
        (a, i1, ClearanceBounds::AtLeast(len(0.01))),
        (
            i1,
            i2,
            ClearanceBounds::Within {
                lo: var("gap"),
                hi: len(0.02),
            },
        ),
        (fused, b, ClearanceBounds::AtMost(len(0.004))),
        (comb, a, ClearanceBounds::AtLeast(var("half"))),
        (a, c, ClearanceBounds::AtLeast(len(0.001))),
    ] {
        doc = inserted(
            &doc,
            Node::clearance(Operand::Node(x), Operand::Node(y), bounds),
            tol,
        )
        .0;
    }
    Scene { doc, shelf, parts }
}

fn one_of<T: Copy>(rng: &mut fuzz::Rng, of: &[T]) -> Option<T> {
    (!of.is_empty()).then(|| of[rng.below(of.len())])
}

/// One random edit, `None` where the document refuses it.
fn random_edit(
    doc: &ProfileDoc,
    parts: &[DocRef],
    rng: &mut fuzz::Rng,
    tol: Tol,
) -> Option<(&'static str, ProfileDoc)> {
    let ids: Vec<_> = doc.ids().to_vec();
    let node = one_of(rng, &ids)?;
    let mm = |rng: &mut fuzz::Rng| (rng.below(30) + 1) as f64 * 0.001;
    let (what, edit): (_, DocEdit<ProfileProgram>) = match rng.below(12) {
        0..=2 => {
            let slots = doc.node(node)?.own_slots();
            let slot = slots.get(rng.below(slots.len().max(1))).copied()?;
            (
                "slot",
                DocEdit::SetParam {
                    node,
                    slot,
                    value: len(mm(rng)).into(),
                    fresh: Vec::new(),
                },
            )
        }
        3 | 4 => (
            "variable",
            DocEdit::SetVarValue {
                var: VarRef::Name(VarName::new(["gap", "tall"][rng.below(2)]).expect("a name")),
                value: editor_core::FreeValue::Continuous(mm(rng)),
            },
        ),
        5 => (
            "definition",
            DocEdit::DefineVar {
                var: VarRef::Name(VarName::new("half").expect("a name")),
                def: VarDecl::Defined(
                    Formula::div(
                        Formula::named(VarName::new("tall").expect("a name"), Dimension::Length),
                        viewer::test_support::scl((rng.below(4) + 1) as f64),
                    )
                    .expect("a length"),
                ),
                fresh: Vec::new(),
            },
        ),
        6 => (
            "version",
            DocEdit::UpdateReference {
                node: one_of(
                    rng,
                    &ids.iter()
                        .copied()
                        .filter(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. })))
                        .collect::<Vec<_>>(),
                )?,
                new_pin: one_of(rng, parts)?.pin,
            },
        ),
        7 => ("delete", DocEdit::DeleteNode { id: node }),
        8 => (
            "label",
            DocEdit::SetLabel {
                node,
                label: Some(
                    pncad::document::Label::new(format!("n{}", rng.below(1000))).expect("a label"),
                ),
            },
        ),
        9 => {
            // Delete and add again, in one step.
            let at = one_of(rng, &asserted(doc))?;
            let Some(Node::Assertion(editor_core::Claim::Clearance { a, b, .. })) = doc.node(at)
            else {
                return None;
            };
            let (a, b) = (*a, *b);
            let gone = try_edited(doc, DocEdit::DeleteNode { id: at }, tol).ok()?.0;
            let bound = ClearanceBounds::AtLeast(len(mm(rng)));
            let next = try_inserted(
                &gone,
                Node::clearance(Operand::Var(b), Operand::Var(a), bound),
                tol,
            )
            .ok()?
            .0;
            return Some(("swapped", next));
        }
        _ => {
            // A reorder of a union's members.
            let (at, members) = ids.iter().find_map(|&id| match doc.node(id) {
                Some(Node::Union {
                    members: pncad::document::Bodies::Spelled(m),
                }) => Some((id, m.iter().map(|r| r.read().read).collect::<Vec<_>>())),
                _ => None,
            })?;
            (
                "reorder",
                DocEdit::SetMembers {
                    node: at,
                    members: pncad::document::Bodies::spelled(
                        members
                            .into_iter()
                            .rev()
                            .map(|v| Operand::Var(v).into())
                            .collect(),
                    ),
                },
            )
        }
    };
    Some((what, try_edited(doc, edit, tol).ok()?.0))
}

/// Red where a kept node outlives what it read, whatever the edits.
#[test]
fn random_edits_answer_as_a_run_from_nothing() {
    let tol = Tol::witness();
    let mut rng = fuzz::start("certify-review-edits");
    let mut tally = std::collections::BTreeMap::<String, u32>::new();
    for _ in 0..fuzz::scaled(2) {
        let Scene { doc, shelf, parts } = scene(tol);
        let mut history = vec![doc];
        let mut at = 0;
        let memo = &mut ClearanceMemo::new();
        let mut trail = Vec::new();
        for _ in 0..30 {
            match rng.below(10) {
                0..=1 if at > 0 => {
                    at -= 1;
                    trail.push("undo");
                }
                2 if at + 1 < history.len() => {
                    at += 1;
                    trail.push("redo");
                }
                _ => {
                    if let Some((what, next)) = random_edit(&history[at], &parts, &mut rng, tol) {
                        history.truncate(at + 1);
                        history.push(next);
                        at += 1;
                        trail.push(what);
                    } else {
                        continue;
                    }
                }
            }
            *tally
                .entry((*trail.last().expect("a step")).to_owned())
                .or_default() += 1;
            let doc = &history[at];
            let store = || Some(shelf.clone() as Arc<dyn PartResolver>);
            for _ in 0..rng.below(3) {
                let after = rng.below(6000) as u64;
                let what = canceled_job(doc, memo, store(), after, tol);
                *tally.entry(format!("canceled {what}")).or_default() += 1;
            }
            // Every other step answers only after a second edit.
            if rng.below(4) == 0 {
                continue;
            }
            let kept = ask(doc, memo, store(), &Stop::default(), tol).expect("it finishes");
            let fresh = ask(
                doc,
                &mut ClearanceMemo::new(),
                store(),
                &Stop::default(),
                tol,
            )
            .expect("it finishes");
            let all = whole(doc, store(), tol);
            assert_eq!(kept, fresh, "kept against fresh after {trail:?}");
            assert_eq!(
                fresh, all,
                "fresh against the whole document after {trail:?}"
            );
            for a in &kept {
                let kind = format!("{:?}", a.answer);
                let kind = kind.split([' ', '(', '{']).next().unwrap_or("").to_owned();
                *tally.entry(kind).or_default() += 1;
            }
        }
    }
    eprintln!("tally {tally:?}");
}

/// **After a part's file has moved, an undone delete answers as before
/// it**: two clearances, the one that reads the parts deleted, a job run,
/// and undone. Each job's parts are the ones the picture's run read, as
/// the session asks it, so the job in between, which read no part and
/// kept none, changes nothing.
///
/// Red where the job resolves the parts from the store: it no longer
/// holds the version pinned, and the last answer is `Unanswered`.
#[test]
fn an_undone_delete_answers_as_before_it() {
    let tol = Tol::witness();
    let mut store = crate::fixture::resolver::PartStore::new();
    let held = store.insert(part(0.02, tol), tol);
    let opts = crate::fixture::resolver::with_resolver(store.clone());
    let mut doc = ProfileDoc::empty_derived("certify-review-undo", tol);
    let i1 = asm::instance_at(&mut doc, held, [0.0, 0.0, 0.0], &opts, tol);
    let i2 = asm::instance_at(&mut doc, held, [0.03, 0.0, 0.0], &opts, tol);
    let (doc, a) = block(doc, [0.0, 0.3], 0.02, len(0.01), tol);
    let (doc, b) = block(doc, [0.03, 0.3], 0.02, len(0.01), tol);
    let bound = || ClearanceBounds::AtLeast(len(0.005));
    let (doc, _) = inserted(
        &doc,
        Node::clearance(Operand::Node(a), Operand::Node(b), bound()),
        tol,
    );
    let (doc, on_parts) = inserted(
        &doc,
        Node::clearance(Operand::Node(i1), Operand::Node(i2), bound()),
        tol,
    );
    let memo = &mut ClearanceMemo::new();
    // The picture's run of `doc`, each from the last, and the job beside it.
    let mut landed: Option<Evaluation<f64>> = None;
    let mut lands = |doc: &ProfileDoc, store: &crate::fixture::resolver::PartStore| {
        let opts = crate::fixture::resolver::with_resolver(store.clone());
        let run = editor_core::test_support::evaluate(
            doc,
            landed.as_ref(),
            &CancelToken::new(),
            &opts,
            tol,
        );
        let parts = run.parts_as_read();
        landed = Some(run);
        ask(doc, memo, parts, &Stop::default(), tol).expect("runs")
    };
    let first = lands(&doc, &store);
    assert!(
        first.iter().all(|a| a.answer == ClearanceOutcome::Holds),
        "{first:?}"
    );
    store.insert(part(0.028, tol), tol);
    assert_eq!(lands(&doc, &store), first, "the file moved");
    let gone = edited(&doc, DocEdit::DeleteNode { id: on_parts }, tol).0;
    assert_eq!(lands(&gone, &store).len(), 1, "the delete");
    assert_eq!(lands(&doc, &store), first, "and its undo");
}

/// **A plain run with a prior keeps a verdict over a part its resolver no
/// longer holds**: a violated clearance over two instances, then the
/// part's file written over. The prior's part and its `f64` rebuild both
/// carry, so the verdict stands; from nothing, the instances refuse.
///
/// Red where the rebuild starts from nothing beside a kept part: it has
/// no part to build, and the verdict is not kept.
#[test]
fn a_whole_run_keeps_a_verdict_over_a_part_whose_file_moved() {
    let tol = Tol::witness();
    let mut store = crate::fixture::resolver::PartStore::new();
    let held = store.insert(part(0.02, tol), tol);
    let opts = crate::fixture::resolver::with_resolver(store.clone());
    let mut doc = ProfileDoc::empty_derived("certify-review-prior", tol);
    let i1 = asm::instance_at(&mut doc, held, [0.0, 0.0, 0.0], &opts, tol);
    let i2 = asm::instance_at(&mut doc, held, [0.022, 0.0, 0.0], &opts, tol);
    let (doc, stated) = inserted(
        &doc,
        Node::clearance(
            Operand::Node(i1),
            Operand::Node(i2),
            ClearanceBounds::AtLeast(len(0.005)),
        ),
        tol,
    );
    let run = |prior: Option<&Evaluation<Interval>>, opts: &EvalOptions| {
        editor_core::test_support::evaluate::<Interval>(&doc, prior, &CancelToken::new(), opts, tol)
    };
    let violated = |ev: &Evaluation<Interval>| {
        matches!(
            ev.stand(stated),
            Ok(Stand::Value(v)) if matches!(
                &v.payload,
                ValuePayload::Assertion(AssertionVerdict::Clearance(report))
                    if matches!(
                        ClearanceOutcome::of(report.verdict(), Speaker::of(&doc)),
                        ClearanceOutcome::Violated(_)
                    )
            )
        )
    };
    let first = run(None, &opts);
    assert!(violated(&first), "2 mm apart: {:?}", first.stand(stated));
    store.insert(part(0.028, tol), tol);
    let moved = crate::fixture::resolver::with_resolver(store.clone());
    let kept = run(Some(&first), &moved);
    assert!(violated(&kept), "kept: {:?}", kept.stand(stated));
    assert_eq!(kept.recomputed, 0, "and nothing ran");
    assert!(
        run(None, &moved).node_error(stated).is_some(),
        "from nothing the part is not held"
    );
}

/// The corpus's own documents, a clearance between bodies added to each,
/// through its bump and back and through random slot edits.
#[test]
fn the_corpus_answers_as_a_run_from_nothing() {
    let tol = Tol::witness();
    let mut rng = fuzz::start("certify-review-corpus");
    for d in corpus::documents() {
        let started = std::time::Instant::now();
        let mut doc = d.doc.clone();
        let ids: Vec<_> = doc.ids().to_vec();
        let mut added = 0;
        for i in (0..ids.len()).rev() {
            for j in (0..=i).rev() {
                if added >= 3 {
                    break;
                }
                let node = Node::clearance(
                    Operand::Node(ids[i]),
                    Operand::Node(ids[j]),
                    ClearanceBounds::AtLeast(len(0.001)),
                );
                if let Ok((next, _)) = try_inserted(&doc, node, tol) {
                    doc = next;
                    added += 1;
                    break;
                }
            }
        }
        let memo = &mut ClearanceMemo::new();
        let mut steps = vec![doc.clone()];
        if let Ok((next, _)) = try_edited(&doc, d.bump.clone(), tol) {
            steps.push(next);
            steps.push(doc.clone());
        }
        for _ in 0..4 {
            if let Some((_, next)) = random_edit(steps.last().expect("one"), &[], &mut rng, tol) {
                steps.push(next);
            }
        }
        let mut kinds = Vec::new();
        for (n, doc) in steps.iter().enumerate() {
            let kept = ask(doc, memo, None, &Stop::default(), tol).expect("it finishes");
            assert_eq!(kept, whole(doc, None, tol), "{}: step {n}", d.name);
            kinds.extend(kept.iter().map(|a| {
                format!("{:?}", a.answer)
                    .chars()
                    .take(10)
                    .collect::<String>()
            }));
        }
        eprintln!(
            "corpus {} nodes {} added {added} steps {} {:?} {kinds:?}",
            d.name,
            d.len(),
            steps.len(),
            started.elapsed()
        );
    }
}

/// A part's file written over by hand: the clearance row still answers
/// for the version pinned, the picture beside it still builds, and each
/// instance's row says the file has moved.
#[test]
fn a_changed_part_file_is_said_and_the_kept_answer_is_the_pictures() {
    use viewer::nodes::{Certified, Readout};
    use viewer::session::{AssertedClaim, AssertedSeat, SessionOp};
    let tol = Tol::witness();
    let bench = asm::bench("certify-review-moved", tol);
    let mut session = asm::open_bench(&bench, tol);
    let answer = |session: &viewer::session::DocSession| {
        session
            .node_rows()
            .into_iter()
            .find_map(|row| match row.readout {
                Some(Readout::Clearance(cleared)) => Some(cleared.answer),
                _ => None,
            })
    };
    let require = |session: &mut viewer::session::DocSession| {
        let done = session.perform(SessionOp::AddAssertion {
            a: AssertedSeat::Body(bench.post_a.into()),
            b: AssertedSeat::Body(bench.post_b.into()),
            claim: AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.001))),
        });
        assert!(done.refusal.is_none(), "{:?}", done.refusal);
        session.pump();
    };
    // One session requires it before the file moves, one after.
    let mut late = asm::open_bench(&bench, tol);
    require(&mut session);
    let before = answer(&session).expect("a row");
    assert_eq!(before, Certified::Answered(ClearanceOutcome::Holds));
    asm::drop_store(&bench);
    let file = pncad::workspace::Workspace::open(&bench.dir)
        .expect("scans")
        .documents()
        .get(&bench.post.id)
        .expect("the post")
        .clone();
    let text = std::fs::read_to_string(&file).expect("reads");
    let loaded = pncad::document::load(&text, tol).expect("loads");
    let (changed, _) = common::square_profile(&loaded, 0.005, tol);
    std::fs::write(&file, pncad::document::save(&changed, tol).expect("saves")).expect("writes");
    for s in [&mut session, &mut late] {
        let done = s.perform(SessionOp::Reevaluate);
        assert!(done.refusal.is_none(), "{:?}", done.refusal);
        s.pump();
        let standings: Vec<_> = s
            .node_rows()
            .into_iter()
            .filter_map(|r| r.standing)
            .collect();
        assert!(
            standings.contains(&viewer::parts::Standing::Behind),
            "{standings:?}"
        );
    }
    assert_eq!(answer(&session), Some(before.clone()), "kept");
    // The same requirement added to the same document after the move, over
    // the same drawn instances.
    require(&mut late);
    assert_eq!(answer(&late), Some(before), "added after the move");
}

/// **A node that failed runs again at every job**: a clearance on a body
/// that does not build, beside one that does, and an edit neither reads.
/// The failed node is evaluated twice, once at the certifying scalar and
/// once on the rebuild, and nothing else is.
#[test]
fn an_unread_edit_costs_a_failed_cone_its_failed_node() {
    use pncad::document::{EvalCounters, SlotId};
    let tol = Tol::witness();
    let doc = ProfileDoc::empty_derived("certify-review-failed", tol);
    let (doc, a) = block(doc, [0.0, 0.0], 0.02, len(0.01), tol);
    let (doc, b) = block(doc, [0.03, 0.0], 0.02, len(0.01), tol);
    let (doc, bad) = block(
        doc,
        [0.06, 0.0],
        0.02,
        Formula::div(len(0.01), viewer::test_support::scl(0.0)).expect("a length"),
        tol,
    );
    let (doc, profile) = inserted(&doc, common::rectangle([0.0, 0.3], 0.02, 0.02), tol);
    let stray = Node::Extrude {
        profile: profile.into(),
        distance: len(0.01),
        slide: pncad::document::straight(),
    };
    let (mut doc, stray) = inserted(&doc, stray, tol);
    for x in [b, bad] {
        let bound = ClearanceBounds::AtLeast(len(0.005));
        doc = inserted(
            &doc,
            Node::clearance(Operand::Node(a), Operand::Node(x), bound),
            tol,
        )
        .0;
    }
    let memo = &mut ClearanceMemo::new();
    let _ = ask(&doc, memo, None, &Stop::default(), tol).expect("runs");
    let edit = DocEdit::SetParam {
        node: stray,
        slot: SlotId::Distance,
        value: len(0.02).into(),
        fresh: Vec::new(),
    };
    let doc = edited(&doc, edit, tol).0;
    let before = EvalCounters::on_this_thread();
    let _ = ask(&doc, memo, None, &Stop::default(), tol).expect("runs");
    let run = EvalCounters::on_this_thread().since(before).nodes_run;
    assert_eq!(run, 2, "the failed node, at both scalars");
}
