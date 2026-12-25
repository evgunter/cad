//! **A landing over the memo is the landing from nothing**, over random sequences of edits to a document that holds a
//! cut, a row of copies, an instance of a part and picks of an
//! assembly's pieces, with runs stopped at random (out of budget at a
//! family, cancelled before the first node, cancelled while a part is
//! resolved, cancelled from another thread). Each run is primed by the
//! run before it, stopped or not, as the viewer's seam primes it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};

use crate::blocks::block;
use crate::fixture;
use editor_core::test_support::evaluate;
use editor_core::{
    Advisory, Bodies, CancelToken, ChecksConfig, Coord, DocEdit, DocRef, EvalOptions, Evaluation,
    Formula, KeptResults, Node, Operand, PartResolver, PriorRun, ProfileDoc, RecipeNodeId,
    ResolveFailure, RunOf, RunWatch, Severity, SlotId, Subject, TargetAxis, VarId, evaluate_kept,
    product_recorded, run_checks_at_rest_on,
};
use geom_core::Tol;

/// A small deterministic generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % (n as u64)).unwrap()
    }

    fn pick<'a, X>(&mut self, of: &'a [X]) -> &'a X {
        &of[self.below(of.len())]
    }
}

/// A part store that cancels the armed token when a part is resolved.
struct Cancelling {
    store: fixture::resolver::PartStore,
    armed: Mutex<Option<CancelToken>>,
}

impl std::fmt::Debug for Cancelling {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Cancelling")
    }
}

impl PartResolver for Cancelling {
    fn resolve(&self, doc_ref: &DocRef, tol: Tol) -> Result<ProfileDoc, ResolveFailure> {
        if let Some(cancel) = self.armed.lock().unwrap().take() {
            cancel.cancel();
        }
        self.store.resolve(doc_ref, tol)
    }
}

/// Every check on.
fn cfg() -> ChecksConfig {
    ChecksConfig {
        connectedness: Advisory::Warn,
        unproven_coincidence: Advisory::Warn,
        at_rest: Severity::Warn,
        unused: Advisory::Warn,
    }
}

/// Everything a landing says of `doc`.
fn landed(doc: &ProfileDoc, ev: &Evaluation<f64>) -> String {
    let tol = Tol::witness();
    let product = product_recorded(doc, ev, tol);
    let said = format!("{product:?}");
    let subject = match &product {
        Ok(product) => Subject::Product(product),
        Err(_) => return said,
    };
    let checks = run_checks_at_rest_on(doc, ev, subject, &cfg(), tol).map(|(report, _)| report);
    format!("{said}\n{checks:?}")
}

/// Every node's standing and value, in document order. A door's census
/// says in its `Debug` whether a reader has run it yet, which is no part
/// of the value.
fn stands(doc: &ProfileDoc, ev: &Evaluation<f64>) -> String {
    doc.ids()
        .iter()
        .map(|&id| format!("{id:?}: {:?}\n", ev.stand(id)))
        .collect::<String>()
        .replace("run: true", "run: false")
}

/// The part: two blocks standing apart and a third on the first,
/// assembled, the part's product.
fn part(tol: Tol) -> (fixture::resolver::PartStore, DocRef) {
    let doc = ProfileDoc::empty_derived("memo-sequence-part", tol);
    let (doc, base) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.25);
    let (doc, base) = fixture::insert(doc, fixture::stood(base));
    let (doc, post) = block(doc, (0.25, 0.5), (0.25, 0.5), 0.5);
    let (doc, post) = fixture::slid(doc, base, post, [0.0, 0.0, 0.25]);
    let (doc, both) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![base.into(), post.into()]),
        },
    );
    let doc = fixture::step(
        doc,
        DocEdit::SetProduct {
            product: Some(Operand::Node(both)),
        },
    )
    .0;
    let mut store = fixture::resolver::PartStore::default();
    let r = store.insert(doc, tol);
    (store, r)
}

/// The host, the extrudes an edit deepens, its index, and the reads its
/// product slot is set to.
struct Host {
    doc: ProfileDoc,
    extrudes: Vec<RecipeNodeId>,
    index: VarId,
    products: Vec<Operand>,
}

fn host(part: DocRef, tol: Tol) -> Host {
    let doc = ProfileDoc::empty_derived("memo-sequence-host", tol);
    // A block cut by another: a boolean.
    let (doc, stock) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, stock_w) = fixture::insert(doc, fixture::stood(stock));
    let (doc, tool) = block(doc, (0.5, 1.5), (0.5, 1.5), 0.5);
    let (doc, tool_w) = fixture::slid(doc, stock_w, tool, [0.0, 0.0, 0.75]);
    let (doc, cut) = fixture::insert(
        doc,
        Node::Subtract {
            from: stock_w.into(),
            tool: tool_w.into(),
        },
    );
    // A row of copies of a block: a family.
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, tile) = block(doc, (0.0, 0.5), (3.0, 3.5), 0.5);
    let along = Formula::mul(fixture::scalar_of(i), fixture::len(1.0)).unwrap();
    let (doc, row) = fixture::family_of(doc, tile, vec![(Coord::slide(TargetAxis::X), along)]);
    // An instance of the part, away from the rest, and a block that
    // touches the cut's stock from below.
    let (doc, inst) = fixture::insert(doc, fixture::mated_instance(part));
    let (doc, foot) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.25);
    let (doc, foot_w) = fixture::slid(doc, stock_w, foot, [0.0, 0.0, -0.25]);
    let (doc, far) = block(doc, (6.0, 7.0), (6.0, 7.0), 0.5);
    let (doc, far_w) = fixture::slid(doc, stock_w, far, [0.0, 0.0, 0.0]);
    let (doc, all) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![cut.into(), foot_w.into(), far_w.into()]),
        },
    );
    let (doc, copy) = fixture::insert(doc, fixture::stood(all));
    let piece = |node: RecipeNodeId| doc.output(node, 0).expect("it has a body");
    let products = vec![
        Operand::Node(all),
        Operand::Node(copy),
        Operand::Node(cut),
        Operand::Node(row),
        Operand::Node(inst),
        Operand::Node(far_w),
        Operand::Node(tile),
        Operand::pick(Operand::Node(copy), vec![piece(cut)]),
        Operand::pick(Operand::Node(copy), vec![piece(foot_w)]),
        Operand::pick(Operand::Node(copy), vec![piece(far_w)]),
    ];
    Host {
        doc,
        extrudes: vec![stock, tool, tile, foot, far],
        index: i,
        products,
    }
}

/// `doc` after one random edit, or `doc` where the edit door refuses it.
fn edited(rng: &mut Rng, host: &Host, doc: &ProfileDoc, history: &[ProfileDoc]) -> ProfileDoc {
    let tol = Tol::witness();
    let edit = match rng.below(10) {
        // A depth, from a few, so an earlier value comes back.
        0..=2 => DocEdit::SetParam {
            node: *rng.pick(&host.extrudes),
            slot: SlotId::Distance,
            value: fixture::len(*rng.pick(&[0.5, 0.625, 1.0])).into(),
            fresh: Vec::new(),
        },
        // The row's count.
        3 => fixture::recount_edit(doc, host.index, Formula::count(*rng.pick(&[1, 2, 3]))),
        // What the product slot reads.
        4..=6 => DocEdit::SetProduct {
            product: Some(rng.pick(&host.products).clone()),
        },
        // A label, which no content key reads.
        7 => DocEdit::SetLabel {
            node: *rng.pick(&doc.ids()),
            label: Some(editor_core::Label::new(*rng.pick(&["plate", "rib"])).unwrap()),
        },
        // An earlier document: an undo, of one edit or of many.
        8 => return rng.pick(history).clone(),
        // A block nothing reads, while there are few.
        _ if doc.ids().len() < 40 => {
            return block(doc.clone(), (9.0, 10.0), (9.0, 10.0), 0.5).0;
        }
        _ => return doc.clone(),
    };
    match doc.apply(&edit, tol) {
        Ok(applied) => applied.doc,
        Err(_) => doc.clone(),
    }
}

/// One sequence: `steps` edits, each evaluated over the run before it,
/// some of the runs stopped. Every run that completes lands as the same
/// document lands from nothing.
fn sequence(seed: u64, steps: usize) {
    let tol = Tol::witness();
    let (store, part) = part(tol);
    let plain = fixture::resolver::with_resolver(store.clone());
    let cancelling = Arc::new(Cancelling {
        store,
        armed: Mutex::new(None),
    });
    let host = host(part, tol);
    let mut rng = Rng(seed | 1);
    let mut doc = host.doc.clone();
    let mut history = vec![doc.clone()];
    let mut prior: Option<Box<dyn PriorRun<f64>>> = None;
    let mut stopped = 0usize;
    let mut landings = 0usize;
    for step in 0..steps {
        doc = edited(&mut rng, &host, &doc, &history);
        history.push(doc.clone());
        let cancel = CancelToken::new();
        let mut opts = EvalOptions {
            resolver: Some(cancelling.clone()),
            parallel: rng.below(2) == 0,
            ..EvalOptions::default()
        };
        let mut timer = None;
        match rng.below(8) {
            0 => opts.member_budget = rng.below(4) as u64,
            1 => cancel.cancel(),
            2 => *cancelling.armed.lock().unwrap() = Some(cancel.clone()),
            3 => {
                let (cancel, wait) = (cancel.clone(), rng.below(30_000) as u64);
                timer = Some(std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_micros(wait));
                    cancel.cancel();
                }));
            }
            _ => {}
        }
        let ran = editor_core::evaluate::<f64>(&doc, prior.as_deref(), &cancel, &opts, tol);
        if let Some(timer) = timer {
            timer.join().unwrap();
        }
        *cancelling.armed.lock().unwrap() = None;
        let refused = match &ran {
            Ok(ev) => ev.prior_refused,
            Err(run) => run.prior_refused(),
        };
        assert!(refused.is_none(), "seed {seed}, step {step}");
        if let Ok(ev) = &ran {
            let fresh = evaluate::<f64>(&doc, None, &CancelToken::new(), &plain, tol);
            let from_nothing = landed(&doc, &fresh);
            assert!(
                stands(&doc, ev) == stands(&doc, &fresh),
                "seed {seed}, step {step}: a node stands otherwise over the memo"
            );
            // Twice: the second reads what the first kept.
            for pass in 0..2 {
                assert!(
                    landed(&doc, ev) == from_nothing,
                    "seed {seed}, step {step}, pass {pass}: the landing differs from the one \
                     from nothing\n--- over the memo\n{}\n--- from nothing\n{from_nothing}",
                    landed(&doc, ev),
                );
            }
            landings += 1;
        } else {
            stopped += 1;
        }
        prior = Some(match ran {
            Ok(ev) => Box::new(ev),
            Err(run) => Box::new(run),
        });
    }
    assert!(
        stopped > 0 && landings > 0,
        "seed {seed}: {stopped} stopped, {landings} landed"
    );
}

/// **Runs over a document's kept results land as from nothing**, over the
/// same random edits: each run begins while the canceled ones before it
/// still go, on threads of their own, and every one that completes is
/// compared, whatever it was handed by a run that others gave up.
fn overlapping(seed: u64, steps: usize) {
    let tol = Tol::witness();
    let (store, part) = part(tol);
    let opts = fixture::resolver::with_resolver(store);
    let host = host(part, tol);
    let mut rng = Rng(seed | 1);
    let mut history = vec![host.doc.clone()];
    let kept = KeptResults::default();
    let (mut whole, mut reused) = (0usize, 0usize);
    let ran = std::thread::scope(|scope| {
        let mut runs = Vec::new();
        for step in 0..steps {
            let doc = edited(&mut rng, &host, &history[step], &history);
            history.push(doc.clone());
            let of = *rng.pick(&[RunOf::Committed, RunOf::Preview, RunOf::Trial]);
            let opts = EvalOptions {
                parallel: rng.below(3) > 0,
                ..opts.clone()
            };
            let cancel = CancelToken::new();
            let (stop, kept) = (cancel.clone(), &kept);
            let ran = doc.clone();
            let run = scope.spawn(move || {
                fixture::on_pool(2, || {
                    evaluate_kept::<f64>(&ran, (kept, of), &stop, &opts, &RunWatch::new(), tol)
                })
            });
            if rng.below(3) > 0 {
                let wait = rng.below(20_000) as u64;
                std::thread::sleep(std::time::Duration::from_micros(wait));
                rng.pick(&[CancelToken::cancel, CancelToken::give_up])(&cancel);
            }
            runs.push((step, doc, run));
        }
        (runs.into_iter())
            .map(|(step, doc, run)| (step, doc, run.join().unwrap()))
            .collect::<Vec<_>>()
    });
    for (step, doc, ran) in ran {
        let Ok(ev) = ran else { continue };
        assert!(ev.prior_refused.is_none());
        let fresh = evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, tol);
        assert!(
            stands(&doc, &ev) == stands(&doc, &fresh),
            "seed {seed}, step {step}: a node stands otherwise over the kept results"
        );
        assert!(
            landed(&doc, &ev) == landed(&doc, &fresh),
            "seed {seed}, step {step}: the landing differs from the one from nothing"
        );
        whole += 1;
        reused += ev.reused;
    }
    assert!(
        whole > 0 && reused > 0,
        "seed {seed}: {whole} whole, {reused} reused"
    );
}

/// Red if a kept result is served under keys that do not say all it was
/// made from.
#[test]
fn overlapping_runs_land_as_from_nothing() {
    overlapping(0x08D1_2E6B_76C8_4D11, 12);
}

/// Red if a kept gather is served for sources it was not made from: this
/// seed asks one within its first steps, where most as short ask none.
#[test]
fn random_edits_and_stops_land_as_from_nothing() {
    sequence(0x08D1_2E6B_76C8_4D11, 12);
}

/// **The host lands something to compare**: its first product gathers,
/// the row is a family, and the instance stands.
#[test]
fn the_host_this_file_drives_evaluates() {
    let tol = Tol::witness();
    let (store, part) = part(tol);
    let opts = fixture::resolver::with_resolver(store);
    let host = host(part, tol);
    let ev = evaluate::<f64>(&host.doc, None, &CancelToken::new(), &opts, tol);
    let mut gathered = 0;
    for product in &host.products {
        let Ok(applied) = host.doc.apply(
            &DocEdit::SetProduct {
                product: Some(product.clone()),
            },
            tol,
        ) else {
            continue;
        };
        let ev = evaluate::<f64>(&applied.doc, Some(&ev), &CancelToken::new(), &opts, tol);
        if product_recorded(&applied.doc, &ev, tol).is_ok() {
            gathered += 1;
        }
    }
    assert!(gathered >= 6, "{gathered} of the product reads gather");
}
