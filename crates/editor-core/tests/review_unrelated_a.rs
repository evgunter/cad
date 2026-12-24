//! **Review rows for a memo that brings what was read off its values**
//! (`product::KeptGather`, `eval::Framed::countable`,
//! `eval::Unreached`): random edit sequences, each landing compared
//! whole with one from nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::blocks::block;
use crate::corpus;
use crate::fixture::{self, len};
use editor_core::{
    Advisory, Bodies, CancelToken, ChecksConfig, Coord, DocEdit, DocRef, EvalOptions, EvalOutcome,
    Evaluation, Formula, FreeValue, Label, Node, Operand, PartResolver, ProfileDoc, ProfileProgram,
    RecipeNodeId, ResolveFailure, ResolveFault, Severity, SlotId, Subject, TargetAxis, VarId,
    VarName, evaluate, product_recorded, run_checks_at_rest_on,
};
use geom_core::Tol;
use test_utils::fuzz::Rng;

/// Every version of every part, and a token it cancels when it is next
/// asked for one: a run stopped while a part is entered.
#[derive(Debug, Default)]
struct Versions {
    held: BTreeMap<DocRef, ProfileDoc>,
    trip: std::sync::Mutex<Option<CancelToken>>,
}

impl Versions {
    fn insert(&mut self, doc: ProfileDoc) -> DocRef {
        let doc_ref = DocRef {
            id: doc.id(),
            pin: editor_core::content_pin(&doc, Tol::witness()).unwrap(),
        };
        self.held.insert(doc_ref, doc);
        doc_ref
    }
}

impl PartResolver for Versions {
    fn resolve(&self, doc_ref: &DocRef, _tol: Tol) -> Result<ProfileDoc, ResolveFailure> {
        if let Some(token) = self.trip.lock().unwrap().take() {
            token.cancel();
        }
        self.held
            .get(doc_ref)
            .cloned()
            .ok_or_else(|| ResolveFailure {
                fault: ResolveFault::Unresolved,
                message: "no such version".into(),
            })
    }
}

/// A document to edit, and what its edits may draw on.
struct Subjected {
    name: String,
    doc: ProfileDoc,
    store: Arc<Versions>,
    /// Pins an instance may move between, all of one document.
    pins: Vec<DocRef>,
    /// Unions and assembles, with the members they were written with.
    gathers: Vec<(RecipeNodeId, Vec<Operand>)>,
    /// Reads of one value the product may move between.
    reads: Vec<Operand>,
}

impl Subjected {
    fn of(name: &str, doc: ProfileDoc) -> Self {
        Self {
            name: name.to_owned(),
            doc,
            store: Arc::default(),
            pins: Vec::new(),
            gathers: Vec::new(),
            reads: Vec::new(),
        }
    }

    fn options(&self) -> EvalOptions {
        let store: Arc<dyn PartResolver> = Arc::<Versions>::clone(&self.store);
        EvalOptions {
            resolver: Some(store),
            ..EvalOptions::default()
        }
    }
}

fn cfg() -> ChecksConfig {
    ChecksConfig {
        connectedness: Advisory::Warn,
        unproven_coincidence: Advisory::Warn,
        at_rest: Severity::Warn,
        unused: Advisory::Warn,
    }
}

/// **Everything a landing says**: each node's value, names, records,
/// verdicts and keys, or its refusal and its sentence; the product or
/// why there is none; every finding, said both ways; the door's job.
/// A census says whether it has run yet, which is no part of an answer.
fn landed(doc: &ProfileDoc, ev: &Evaluation<f64>) -> Vec<(String, String)> {
    let tol = Tol::witness();
    let mut said = vec![("outcome".to_owned(), format!("{:?}", ev.outcome))];
    let product = product_recorded(doc, ev, tol);
    said.push(("product".to_owned(), format!("{product:?}")));
    let subject = match &product {
        Ok(product) => Some(Subject::Product(product)),
        Err(e) => {
            said.push(("no product".to_owned(), e.to_string()));
            e.kind().means_no_body().then_some(Subject::EmptyProduct)
        }
    };
    if let Some(subject) = subject {
        match run_checks_at_rest_on(doc, ev, subject, &cfg(), tol) {
            Ok((report, door)) => {
                said.push(("report".to_owned(), format!("{report:?}")));
                for finding in &report.findings {
                    said.push(("finding".to_owned(), finding.to_string()));
                }
                said.push(("door".to_owned(), format!("{door:?}")));
            }
            Err(e) => said.push(("checks".to_owned(), format!("{e:?} {e}"))),
        }
    }
    for id in doc.ids() {
        let what = format!("{id:?}");
        match ev.stand(id) {
            Ok(stand) => said.push((what, format!("{stand:?}"))),
            Err(standing) => said.push((
                what,
                format!(
                    "{standing} {:?}",
                    ev.node_error(id).map(|e| (e.to_string(), format!("{e:?}")))
                ),
            )),
        }
    }
    said.push(("appearance".to_owned(), format!("{:?}", ev.appearance)));
    let logs = std::env::var("REVIEW_LOGS").is_ok();
    for (_, text) in &mut said {
        *text = text.replace("run: true", "run: false");
        if !logs {
            *text = without_log(&without_log(text, "verdicts: "), "marks: ");
        }
    }
    said
}

/// `text` without the list that follows each `key`: the verdict logs
/// and the choices marked in them. A door's census logs into whichever
/// reader runs it first, so a reader over a served door logs less than
/// one from nothing: true before the memo carried anything, and filed
/// (`work/borders/a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first.md`).
/// `REVIEW_LOGS` compares them too.
fn without_log(text: &str, key: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(&format!("{key}[")) {
        let from = at + key.len();
        out.push_str(&rest[..from]);
        let mut deep = 0usize;
        let end = rest[from..]
            .char_indices()
            .find_map(|(i, c)| {
                deep = match c {
                    '[' => deep + 1,
                    ']' => deep - 1,
                    _ => deep,
                };
                (deep == 0).then_some(from + i + 1)
            })
            .unwrap();
        rest = &rest[end..];
    }
    out + rest
}

/// Where the two differ, cut to what a person can read.
fn differ(kept: &[(String, String)], fresh: &[(String, String)]) -> Option<String> {
    if kept == fresh {
        return None;
    }
    let mut out = String::new();
    for (a, b) in kept.iter().zip(fresh) {
        if a != b {
            let at =
                a.1.char_indices()
                    .zip(b.1.chars())
                    .find(|((_, x), y)| x != y)
                    .map_or(0, |((i, _), _)| i);
            let near = |s: &str| {
                s.chars()
                    .skip(s[..at.min(s.len())].chars().count().saturating_sub(120))
                    .take(300)
                    .collect::<String>()
            };
            out += &format!(
                "\n{}/{}\n  kept:  {}\n  fresh: {}",
                a.0,
                b.0,
                near(&a.1),
                near(&b.1)
            );
        }
    }
    if kept.len() != fresh.len() {
        out += &format!("\n{} rows and not {}", kept.len(), fresh.len());
    }
    Some(out)
}

/// One random edit of `doc`, or `None` where the door refused the draw.
fn edited(rng: &mut Rng, s: &Subjected, doc: &ProfileDoc, step: usize) -> Option<ProfileDoc> {
    let tol = Tol::witness();
    let ids = doc.ids().to_vec();
    let node = ids[rng.below(ids.len())];
    let vars = doc.var_ids();
    let var = vars[rng.below(vars.len())];
    // A few sizes, so a value often returns to one it had.
    let sizes = [0.5, 0.75, 1.0, 1.25, 0.3];
    let size = sizes[rng.below(sizes.len())];
    let bodies: Vec<VarId> = ids.iter().flat_map(|&id| doc.outputs(id)).collect();
    let body = bodies[rng.below(bodies.len())];
    let edit: DocEdit<ProfileProgram> = match rng.below(17) {
        0..=2 => {
            let slots: Vec<(RecipeNodeId, SlotId)> = ids
                .iter()
                .filter_map(|&id| Some((id, doc.node(id)?.slots())))
                .flat_map(|(id, slots)| slots.into_iter().map(move |slot| (id, slot)))
                .collect();
            let distances: Vec<_> = slots
                .iter()
                .copied()
                .filter(|(_, slot)| *slot == SlotId::Distance)
                .collect();
            let from = if distances.is_empty() || rng.below(3) == 0 {
                &slots
            } else {
                &distances
            };
            let &(node, slot) = from.get(rng.below(from.len().max(1)))?;
            DocEdit::SetParam {
                node,
                slot,
                value: len(size).into(),
                fresh: Vec::new(),
            }
        }
        3 => {
            let named: Vec<VarId> = vars
                .iter()
                .copied()
                .filter(|&v| doc.var_name(v).is_some())
                .collect();
            let &var = named.get(rng.below(named.len().max(1)))?;
            let value = if rng.below(2) == 0 {
                FreeValue::Continuous(size * 0.25)
            } else {
                FreeValue::Count([1, 2, 3, 4][rng.below(4)])
            };
            DocEdit::SetVarValue {
                var: var.into(),
                value,
            }
        }
        4 | 5 => DocEdit::RenameVar {
            var: var.into(),
            name: (rng.below(3) != 0).then(|| VarName::new(&format!("n{}", rng.below(6))).unwrap()),
        },
        6 => DocEdit::SetLabel {
            node,
            label: (rng.below(3) != 0)
                .then(|| Label::new(&format!("label {}", rng.below(5))).unwrap()),
        },
        7 => DocEdit::DeleteNode { id: node },
        8 | 9 if !s.reads.is_empty() => DocEdit::SetProduct {
            product: Some(s.reads[rng.below(s.reads.len())].clone()),
        },
        8..=10 => DocEdit::SetProduct {
            product: match rng.below(8) {
                0 => None,
                1..=4 => Some(Operand::Var(body)),
                _ => {
                    let of = bodies[rng.below(bodies.len())];
                    Some(Operand::pick(Operand::Var(body), vec![of]))
                }
            },
        },
        // A copy of any body in the world or in another body's space,
        // made the product at the next draws that name it.
        11 | 12 => {
            let spaces: Vec<VarId> = std::iter::once(VarId::WORLD)
                .chain(doc.space_of(body))
                .chain(doc.space_of(bodies[rng.below(bodies.len())]))
                .collect();
            let placed = editor_core::Placed::of(
                doc,
                Vec::new(),
                vec![(
                    Coord::slide([TargetAxis::X, TargetAxis::Y][rng.below(2)]),
                    len(size * [0.0, 0.5, 3.0][rng.below(3)]),
                )],
            );
            DocEdit::InsertNode {
                node: Box::new(Node::place(
                    Operand::Var(body),
                    Operand::Var(spaces[rng.below(spaces.len())]),
                    placed.bundle(),
                )),
                fresh: Vec::new(),
            }
        }
        13 => {
            let other = bodies[rng.below(bodies.len())];
            let two =
                || Bodies::spelled(vec![Operand::Var(body).into(), Operand::Var(other).into()]);
            DocEdit::InsertNode {
                node: Box::new(if rng.below(2) == 0 {
                    Node::Union { members: two() }
                } else {
                    Node::Assemble { members: two() }
                }),
                fresh: Vec::new(),
            }
        }
        14 => {
            // The members of a gather in another order.
            let (node, members) = s.gathers.get(rng.below(s.gathers.len().max(1)))?;
            let mut members = members.clone();
            for i in (1..members.len()).rev() {
                members.swap(i, rng.below(i + 1));
            }
            DocEdit::SetMembers {
                node: *node,
                members: Bodies::spelled(members.into_iter().map(Into::into).collect()),
            }
        }
        15 => {
            let instances: Vec<(RecipeNodeId, DocRef)> = ids
                .iter()
                .filter_map(|&id| match doc.node(id) {
                    Some(Node::InstantiatePart { doc_ref, .. }) => Some((id, *doc_ref)),
                    _ => None,
                })
                .collect();
            let &(node, held) = instances.get(rng.below(instances.len().max(1)))?;
            let same: Vec<DocRef> = s.pins.iter().copied().filter(|p| p.id == held.id).collect();
            DocEdit::UpdateReference {
                node,
                new_pin: same.get(rng.below(same.len().max(1)))?.pin,
            }
        }
        _ => {
            let at = 9.0 + 2.0 * f64::from(u32::try_from(step).unwrap());
            return Some(block(doc.clone(), (at, at + 1.0), (9.0, 10.0), size).0);
        }
    };
    doc.apply(&edit, tol).ok().map(|applied| applied.doc)
}

#[derive(Default, Debug)]
struct Tally {
    landings: usize,
    reused: usize,
    recomputed: usize,
    stopped: usize,
    in_a_part: usize,
    bodies: usize,
    findings: usize,
}

/// A run stopped at a random place: out of a small member budget, by a
/// token set while a part is entered, or by one set at a random time.
fn stopped(
    rng: &mut Rng,
    s: &Subjected,
    doc: &ProfileDoc,
    prior: Option<&Evaluation<f64>>,
    took: Duration,
    tally: &mut Tally,
) -> Evaluation<f64> {
    let tol = Tol::witness();
    let token = CancelToken::new();
    let mut opts = s.options();
    match rng.below(3) {
        0 => {
            opts.member_budget = rng.next_u64() % 12;
            evaluate::<f64>(doc, prior, &token, &opts, tol)
        }
        1 => {
            // Half of them over no memo, where every part is entered.
            let prior = prior.filter(|_| rng.below(2) == 0);
            *s.store.trip.lock().unwrap() = Some(token.clone());
            let ev = evaluate::<f64>(doc, prior, &token, &opts, tol);
            if s.store.trip.lock().unwrap().take().is_none() {
                tally.in_a_part += 1;
            }
            ev
        }
        _ => {
            let after = took.mul_f64(rng.unit());
            let done = AtomicBool::new(false);
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let t = std::time::Instant::now();
                    while t.elapsed() < after && !done.load(Ordering::Relaxed) {
                        std::thread::sleep(Duration::from_micros(50));
                    }
                    token.cancel();
                });
                let ev = evaluate::<f64>(doc, prior, &token, &opts, tol);
                done.store(true, Ordering::Relaxed);
                ev
            })
        }
    }
}

/// **A random sequence of edits, undone, redone and stopped, over one
/// memo**: each completed landing said whole, and compared with the
/// same document's from nothing.
fn wander(rng: &mut Rng, s: &Subjected, steps: usize, tally: &mut Tally) -> Result<(), String> {
    let tol = Tol::witness();
    let opts = s.options();
    let mut history = vec![s.doc.clone()];
    let mut at = 0usize;
    let mut prior: Option<Evaluation<f64>> = None;
    let mut took = Duration::from_millis(5);
    for step in 0..steps {
        match rng.below(6) {
            0 if at > 0 => at -= 1 + rng.below(at),
            1 if at + 1 < history.len() => at += 1,
            _ => {
                let Some(next) = (0..12).find_map(|_| edited(rng, s, &history[at], step)) else {
                    continue;
                };
                history.truncate(at + 1);
                history.push(next);
                at += 1;
            }
        }
        let doc = &history[at];
        if rng.below(5) < 2 {
            let ev = stopped(rng, s, doc, prior.as_ref(), took, tally);
            if ev.outcome != EvalOutcome::Completed {
                tally.stopped += 1;
            }
            prior = Some(ev);
            continue;
        }
        let t = std::time::Instant::now();
        let ev = evaluate::<f64>(doc, prior.as_ref(), &CancelToken::new(), &opts, tol);
        took = t.elapsed().max(Duration::from_millis(1));
        assert_eq!(ev.outcome, EvalOutcome::Completed);
        let fresh = evaluate::<f64>(doc, None, &CancelToken::new(), &opts, tol);
        let said = landed(doc, &fresh);
        tally.landings += 1;
        tally.reused += ev.reused;
        tally.recomputed += ev.recomputed;
        tally.bodies += usize::from(said.iter().any(|(k, _)| k == "report"));
        tally.findings += said.iter().filter(|(k, _)| k == "finding").count();
        // Twice: the second reads what the first kept.
        for turn in ["first", "second"] {
            if let Some(why) = differ(&landed(doc, &ev), &said) {
                return Err(format!("{}, step {step}, {turn} landing:{why}", s.name));
            }
        }
        prior = Some(ev);
    }
    Ok(())
}

/// Booleans, two nodes of equal content, a pick over an assembly of two
/// bodies of one shape, a row of copies and a row of unions over it.
fn bodies() -> Subjected {
    let doc = ProfileDoc::empty_derived("review-bodies", Tol::witness());
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, near) = fixture::slid(doc, a, b, [0.5, 0.25, 0.25]);
    let (doc, far) = fixture::slid(doc, a, b, [3.0, 0.0, 0.0]);
    let (doc, fused) = fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![a.into(), near.into()]),
        },
    );
    let (doc, both) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), near.into(), far.into()]),
        },
    );
    let (doc, copy) = fixture::insert(doc, fixture::stood(both));
    let (doc, _) = fixture::insert(doc, fixture::stood(fused));
    let along = Formula::mul(fixture::scalar_of(i), len(0.9)).unwrap();
    let (doc, _) = fixture::family_of(doc, a, vec![(Coord::slide(TargetAxis::X), along)]);
    // A split read by its two sides, a counted body with a claim over
    // it, and a clearance.
    let (doc, split) = fixture::insert(
        doc,
        Node::Split {
            target: a.into(),
            tool: fixture::start_cap_at(a, len(0.125)),
        },
    );
    let halves = doc.outputs(split);
    let (doc, _) = fixture::insert(doc, fixture::stood(Operand::Var(halves[0])));
    let (doc, count) = fixture::measure_node(
        &doc,
        editor_core::MeasurePrimitive::Solids { of: 0 },
        vec![Operand::Node(both)],
    );
    let counted = Formula::var(doc.output(count, 0).unwrap(), editor_core::Dimension::Count);
    let (doc, _) = fixture::insert(
        doc,
        Node::Assertion(editor_core::Claim::Value {
            value: counted,
            bound: Formula::count(3),
            relation: editor_core::AssertionRelation::AtLeast,
        }),
    );
    let (doc, _) = fixture::insert(
        doc,
        Node::clearance(a, far, editor_core::ClearanceBounds::AtLeast(len(1.0))),
    );
    // The copy's three pieces, two of one shape, and the copy whole.
    let mut reads: Vec<Operand> = [a, near, far]
        .map(|piece| Operand::pick(Operand::Node(copy), vec![doc.output(piece, 0).unwrap()]))
        .into();
    let product = Some(reads[0].clone());
    reads.push(Operand::Node(copy));
    let doc = fixture::step(doc, DocEdit::SetProduct { product }).0;
    Subjected {
        gathers: vec![
            (fused, vec![a.into(), near.into()]),
            (both, vec![a.into(), near.into(), far.into()]),
        ],
        reads,
        ..Subjected::of("bodies", doc)
    }
}

/// Two versions of a leaf part, one of whose copies overlap, inside two
/// versions of a middle part, instantiated twice beside a leaf.
fn parts() -> Subjected {
    let tol = Tol::witness();
    let mut store = Versions::default();
    let leaf_1 =
        fixture::assemble_world_copies(crate::intent_part_census_seam::overlapping("review-leaf"));
    let (leaf_2, _) = block(leaf_1.clone(), (9.0, 9.5), (9.0, 9.5), 0.5);
    let leaf_3 = {
        let (doc, extra) = block(leaf_1.clone(), (4.0, 4.5), (4.0, 4.5), 0.5);
        let (doc, _) = fixture::insert(doc, fixture::stood(extra));
        fixture::assemble_world_copies(doc)
    };
    let leaves = [leaf_1, leaf_2, leaf_3].map(|doc| store.insert(doc));
    let middle = ProfileDoc::empty_derived("review-middle", tol);
    let middles: Vec<DocRef> = leaves
        .iter()
        .map(|&leaf| {
            let (doc, _) = fixture::insert(middle.clone(), fixture::mated_instance(leaf));
            let (doc, own) = block(doc, (6.0, 7.0), (0.0, 1.0), 0.5);
            let (doc, _) = fixture::insert(doc, fixture::stood(own));
            store.insert(fixture::assemble_world_copies(doc))
        })
        .collect();
    let doc = ProfileDoc::empty_derived("review-assembly", tol);
    let (doc, _) = fixture::insert(doc, fixture::mated_instance(middles[0]));
    let (doc, second) = fixture::insert(doc, fixture::mated_instance(middles[1]));
    let (doc, _) = fixture::insert(doc, fixture::mated_instance(leaves[0]));
    let (doc, i) = fixture::index(doc, "i", 2);
    let along = Formula::mul(fixture::scalar_of(i), len(20.0)).unwrap();
    let (doc, _) = fixture::family_of(doc, second, vec![(Coord::slide(TargetAxis::Y), along)]);
    let doc = fixture::assemble_world_copies(doc);
    let pins = store.held.keys().copied().collect();
    Subjected {
        store: Arc::new(store),
        pins,
        ..Subjected::of("parts", doc)
    }
}

fn dial(var: &str, or: usize) -> usize {
    std::env::var(var).map_or(or, |v| v.parse().unwrap())
}

fn sweep(subjects: &[Subjected], runs: usize, steps: usize) {
    let base = dial("REVIEW_SEED", 1);
    let runs = dial("REVIEW_RUNS", runs);
    let steps = dial("REVIEW_STEPS", steps);
    let mut wrong = Vec::new();
    for s in subjects {
        let mut tally = Tally::default();
        for run in 0..runs {
            let seed = (base + run) as u64;
            let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9));
            if let Err(why) = wander(&mut rng, s, steps, &mut tally) {
                wrong.push(format!("seed {seed}: {why}"));
            }
        }
        println!("{}: {tally:?}", s.name);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// **No sequence of edits lands otherwise over its memo than from
/// nothing**, over booleans, picks, families and equal nodes.
#[test]
fn a_wandering_body_document_lands_as_from_nothing() {
    sweep(&[bodies()], 3, 14);
}

/// **Nor over parts inside parts whose pins move.**
#[test]
fn a_wandering_assembly_lands_as_from_nothing() {
    sweep(&[parts()], 2, 14);
}

/// **Nor over the corpus**, its documents dealt by `REVIEW_PART` of
/// `REVIEW_OF`.
#[test]
#[ignore = "slow: the corpus, by hand"]
fn a_wandering_corpus_lands_as_from_nothing() {
    let (part, of) = (dial("REVIEW_PART", 0), dial("REVIEW_OF", 1));
    let subjects: Vec<Subjected> = corpus::documents()
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % of == part)
        .map(|(_, d)| Subjected::of(d.name, d.doc))
        .collect();
    sweep(&subjects, 1, 12);
}

/// **What stopped runs leave is let go**: a hundred runs, each of a
/// document with a block of its own that the next deletes, all stopped
/// at the row after it; then one completes. Red if a deleted node's
/// result outlives the next completed run. How many are held just
/// before it is printed, not judged.
#[test]
fn what_stopped_runs_leave_is_let_go_when_one_completes() {
    let tol = Tol::witness();
    let base = ProfileDoc::empty_derived("review-growth", tol);
    let (base, i) = fixture::index(base, "i", 5);
    let (base, plate) = block(base, (0.0, 0.5), (0.0, 0.5), 0.5);
    let row = |doc: ProfileDoc| {
        let along = Formula::mul(fixture::scalar_of(i), len(1.0)).unwrap();
        fixture::family_of(doc, plate, vec![(Coord::slide(TargetAxis::X), along)]).0
    };
    let run = |doc: &ProfileDoc, prior: Option<&Evaluation<f64>>, member_budget| {
        let opts = EvalOptions {
            member_budget,
            ..EvalOptions::default()
        };
        evaluate::<f64>(doc, prior, &CancelToken::new(), &opts, tol)
    };
    let mut prior = run(&row(base.clone()), None, u64::MAX);
    let mut held = Vec::new();
    let mut before = base.clone();
    for k in 0..100 {
        // A block no other run's document holds: each is inserted at a
        // longer history and deleted by the next.
        let (doc, body) = block(before, (2.0, 3.0), (2.0, 3.0), 0.5 + 0.01 * f64::from(k));
        let ev = run(&row(doc.clone()), Some(&prior), 1);
        assert!(matches!(ev.outcome, EvalOutcome::Exhausted { .. }));
        held.push(Arc::downgrade(
            &ev.value(body).expect("it was built").verdicts,
        ));
        let profile = *doc.ids().iter().rev().nth(1).unwrap();
        before = doc
            .apply(&DocEdit::DeleteNode { id: body }, tol)
            .unwrap()
            .doc;
        if let Ok(applied) = before.apply(&DocEdit::DeleteNode { id: profile }, tol) {
            before = applied.doc;
        }
        prior = ev;
    }
    let alive = |held: &[std::sync::Weak<_>]| held.iter().filter(|w| w.strong_count() > 0).count();
    println!("held by the last stopped run: {} of 100", alive(&held));
    let done = run(&row(before), Some(&prior), u64::MAX);
    assert_eq!(done.outcome, EvalOutcome::Completed);
    drop(prior);
    assert_eq!(
        alive(&held),
        0,
        "a deleted node's result outlives a completed run"
    );
}
