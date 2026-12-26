//! **What a union's readers leave in the symbolic session** (the review of
//! PR 10874): over a union, a mirror of one and a cut of one; where a
//! counting is run again in one session; on pools of every size; and what
//! the leaves of a drive count.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr
)]

use std::sync::Arc;

use editor_core::eval::evaluate_reads;
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, EvalOptions, Evaluation, Node, Operand, PriorRun, ProfileDoc, RecipeNodeId,
};
use geom_core::sym::{DriveMemo, NodeRecord, apart};
use geom_core::{Interval, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::{self, drive_table, insert, on_table};
use crate::the_gather_reads_the_records_of_what_it_gathers as unit;

type S = Sym<Interval>;

/// The members of the union.
#[derive(Clone, Copy, Debug)]
enum Of {
    Blocks,
    Touching,
    Cylinders,
    /// Two cylinders through one another, whose gate mints a name for each
    /// place at which it cuts their crossing. No name reaches a record or a
    /// body, so no row here says which scope the gate minted in.
    Crossing,
}

const EACH: [Of; 4] = [Of::Blocks, Of::Touching, Of::Cylinders, Of::Crossing];

/// Two unit cylinders, the second `by` along from the first.
fn cylinders(doc: ProfileDoc, by: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, a) = unit::cylinder(doc, [0.0, 0.0]);
    let (doc, b) = unit::cylinder(doc, [0.0, 0.0]);
    let (doc, b) = fixture::slid(doc, a, b, [by, 0.0, 0.0]);
    (doc, a, b)
}

fn assembled(of: Of) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("review-10874", Tol::witness());
    let (doc, a, b) = match of {
        Of::Blocks => {
            let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
            let (doc, b) = block_on(doc, a, (0.0, 2.0), (0.0, 2.0), 3.0, 1.0);
            (doc, a, b)
        }
        Of::Touching => {
            let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
            let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
            (doc, a, b)
        }
        Of::Cylinders => cylinders(doc, 3.0),
        Of::Crossing => cylinders(doc, 0.5),
    };
    insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    )
}

fn two_readers(doc: ProfileDoc, of: RecipeNodeId) -> (ProfileDoc, [RecipeNodeId; 2]) {
    let members = || Bodies::spelled(vec![of.into()]);
    let (doc, u) = insert(doc, Node::Union { members: members() });
    let (doc, i) = insert(doc, Node::Intersect { members: members() });
    (doc, [u, i])
}

/// `of` mirrored across its members' floor.
fn mirrored(doc: ProfileDoc, of: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let plane = fixture::plane_on(&doc, of, [0.0; 3], [0.0, 0.0, -1.0]);
    insert(
        doc,
        Node::Mirror {
            body: Operand::output(of, 0).into(),
            plane,
        },
    )
}

fn asked(
    table: &Arc<DriveMemo>,
    doc: &ProfileDoc,
    reads: &[RecipeNodeId],
    prior: Option<&Evaluation<S>>,
) -> Evaluation<S> {
    on_table(table, || {
        evaluate_reads::<S>(
            doc,
            reads,
            prior.map(|ev| ev as &dyn PriorRun<S>),
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
    })
    .unwrap_or_else(|_| panic!("nothing stops the run"))
    .into_evaluation()
}

fn record(ev: &Evaluation<S>, node: RecipeNodeId) -> Arc<NodeRecord> {
    if let Some(e) = ev.node_error(node) {
        panic!("{node:?}: {}", e.kind);
    }
    Arc::clone(ev.stand(node).expect("it stands").sym())
}

/// Each reader's record in the whole document, and rebuilt over a run in
/// which the other asked, against the one it leaves alone.
fn parted(doc: &ProfileDoc, readers: [RecipeNodeId; 2]) -> Vec<String> {
    let table = drive_table();
    let alone = readers.map(|r| record(&asked(&table, doc, &[r], None), r));
    let whole = on_table(&table, || {
        evaluate::<S>(
            doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
    });
    let mut out = Vec::new();
    let mut hold = |how: &str, ev: &Evaluation<S>, k: usize| {
        let now = record(ev, readers[k]);
        eprintln!(
            "{how} {k}: {:?} against {:?}",
            now.counts(),
            alone[k].counts()
        );
        if now != alone[k] {
            out.push(format!(
                "{how}, reader {k}: {:?} against {:?} alone",
                now.counts(),
                alone[k].counts()
            ));
        }
    };
    (0..2).for_each(|k| hold("whole", &whole, k));
    for first in 0..2 {
        let earlier = asked(&table, doc, &[readers[first]], None);
        let later = asked(&table, doc, &readers, Some(&earlier));
        hold("over the other", &later, 1 - first);
    }
    out
}

fn mirror_of(of: Of) {
    let (doc, door) = assembled(of);
    let (doc, image) = mirrored(doc, door);
    let (doc, readers) = two_readers(doc, image);
    let parted = parted(&doc, readers);
    assert!(parted.is_empty(), "{of:?}: {parted:#?}");
}

#[test]
fn a_mirrored_unions_readers_blocks() {
    mirror_of(Of::Blocks);
}
#[test]
fn a_mirrored_unions_readers_touching() {
    mirror_of(Of::Touching);
}
#[test]
fn a_mirrored_unions_readers_cylinders() {
    mirror_of(Of::Cylinders);
}

/// Two readers of a cut of the union that its tool misses: the cut holds
/// the union's pieces, and a counting of its own over them.
#[test]
fn a_cuts_readers_each_kind() {
    for of in EACH {
        let (doc, door) = assembled(of);
        let (doc, tool) = unit::cylinder(doc, [0.0, 0.0]);
        let (doc, tool) = fixture::slid(doc, door, tool, [0.0, 10.0, 0.0]);
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: Operand::output(door, 0).into(),
                tool: editor_core::BodyRead::plain(Operand::Node(tool)).into(),
            },
        );
        let (doc, readers) = two_readers(doc, cut);
        let parted = parted(&doc, readers);
        assert!(parted.is_empty(), "{of:?}: {parted:#?}");
    }
}

/// The same with no mirror.
#[test]
fn a_unions_readers_each_kind() {
    for of in EACH {
        let (doc, door) = assembled(of);
        let (doc, readers) = two_readers(doc, door);
        let parted = parted(&doc, readers);
        assert!(parted.is_empty(), "{of:?}: {parted:#?}");
    }
}

/// A counting kept in a check, then read outside one: it is derived again,
/// in the session that ran it first.
#[test]
fn a_counting_run_again_in_one_session_leaves_one_record() {
    let mut parted = Vec::new();
    for of in EACH {
        let (doc, door) = assembled(of);
        let table = drive_table();
        let tol = Tol::witness();
        let run = |check_first: bool| {
            on_table(&table, || {
                let ev = evaluate::<S>(
                    &doc,
                    None,
                    &CancelToken::new(),
                    &EvalOptions::default(),
                    tol,
                );
                let census = ev.stand(door).unwrap().carry().census.clone().unwrap();
                if check_first {
                    let _ = apart(|| {
                        geom_core::k_stats::checking(|| census.verdict(&doc, tol).map(|_| ()))
                    });
                }
                let (ok, left) = apart(|| census.verdict(&doc, tol).map(|_| ()));
                ok.expect("it counts");
                left
            })
        };
        let (alone, after) = (run(false), run(true));
        if alone != after {
            parted.push(format!(
                "{of:?}: {:?} against {:?}",
                after.counts(),
                alone.counts()
            ));
        }
    }
    assert!(parted.is_empty(), "{parted:#?}");
}

/// A refused counting is run by each reader in one session.
#[test]
fn a_refused_counting_run_again_leaves_one_record() {
    let mut parted = Vec::new();
    for of in EACH {
        let (doc, door) = assembled(of);
        let tol = Tol::witness();
        on_table(&drive_table(), || {
            let ev = evaluate::<S>(
                &doc,
                None,
                &CancelToken::new(),
                &EvalOptions::default(),
                tol,
            );
            let census = ev.stand(door).unwrap().carry().census.clone().unwrap();
            let census = census.with_a_piece_past_the_box();
            let ask = || {
                apart(|| {
                    census
                        .verdict(&doc, tol)
                        .map(|_| ())
                        .unwrap_err()
                        .to_string()
                })
            };
            let (first, second) = (ask(), ask());
            eprintln!("{of:?}: {} {:?}", first.0, first.1.counts());
            if first != second {
                parted.push(format!("{of:?}"));
            }
        });
    }
    assert!(parted.is_empty(), "{parted:#?}");
}

/// The plate whose bands split the box, and beside it `of` with two
/// readers, of the union or of its mirror. No leaf's box moves them.
fn driven_doc(of: Of, mirror: bool) -> ProfileDoc {
    let (doc, read) = driven_union(of, mirror);
    two_readers(doc, read).0
}

/// [`driven_doc`] with no reader of the union or of its mirror, which it names.
fn driven_union(of: Of, mirror: bool) -> (ProfileDoc, RecipeNodeId) {
    let (doc, _, _) = crate::m10_4_stackup_interval::plate(
        Some(crate::m10_4_stackup_interval::band(0.12)),
        Some(crate::m10_4_stackup_interval::band(0.12)),
    );
    let (doc, a, b) = match of {
        Of::Blocks | Of::Touching => {
            let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
            let (doc, b) = block_on(doc, a, (0.0, 2.0), (0.0, 2.0), 3.0, 1.0);
            (doc, a, b)
        }
        Of::Cylinders => cylinders(doc, 3.0),
        Of::Crossing => cylinders(doc, 0.5),
    };
    let (doc, door) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    if mirror {
        mirrored(doc, door)
    } else {
        (doc, door)
    }
}

fn drive_of(
    doc: &ProfileDoc,
    parallel: bool,
    memo: editor_core::drive::MemoDial,
) -> editor_core::drive::ParamBoxVerdict {
    editor_core::drive::drive(
        doc,
        &editor_core::analysis::analyzed_box(
            doc,
            &editor_core::analysis::AnalysisPolicy::default(),
        ),
        &editor_core::drive::DriveConfig {
            max_leaves: 4,
            parallel,
            memo,
            ..editor_core::drive::DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the document drives")
}

/// How a scope's decisions were answered, symbolic and numeric.
fn answered(counts: geom_core::sym::SymCounts) -> [u64; 2] {
    [counts.symbolic, counts.numeric]
}

/// **A leaf counts the union's gate once per taker, and its counting once
/// per reader** (`docs/predicate-dimension-audit.md` F34): the leaves of a
/// drive over a union with two readers, each of which counts it and takes
/// it, whichever comes first, and over a mirror of the union.
///
/// The gate is counted by hand, as one take of the union on its own
/// decides, and the counting as its verdict on its own does. Each reader's log
/// holds the gate's run of decisions once, and the counting's holds none. The
/// union's record holds the gate and the counting, and the intersect's less
/// than a second gate beside them. And each leaf, no box of which
/// moves the union, decides what the same leaf does with no reader, and what
/// the two readers' records hold. Red where the gate is counted in the
/// counting as well, where no taker enters it, and where a taker enters it
/// twice, which every reader does alike.
#[test]
fn a_drives_leaves_count_a_gate_once_per_taker() {
    use editor_core::drive::MemoDial;
    use geom_core::k_stats::{Bracket, Verdict};
    let leaves = |doc: &ProfileDoc| -> Vec<[u64; 2]> {
        let v = drive_of(doc, false, MemoDial::Nodes);
        let certified = v.certified().iter().map(|c| c.decisions);
        let refused = v.refused().iter().map(|r| r.decisions);
        certified.chain(refused).map(answered).collect()
    };
    let times = |run: &[Verdict], log: &[Verdict]| {
        assert!(!run.is_empty(), "it decides something");
        log.windows(run.len()).filter(|at| *at == run).count()
    };
    for (mirror, intersect_first) in [(false, false), (false, true), (true, false), (true, true)] {
        let (bare, read) = driven_union(Of::Blocks, mirror);
        let members = || Bodies::spelled(vec![read.into()]);
        let (doc, readers) = if intersect_first {
            let (doc, i) = insert(bare.clone(), Node::Intersect { members: members() });
            let (doc, u) = insert(doc, Node::Union { members: members() });
            (doc, [u, i])
        } else {
            two_readers(bare.clone(), read)
        };
        let table = drive_table();
        let tol = Tol::witness();
        let (readers, gate, counting) = on_table(&table, || {
            let opts = EvalOptions::default();
            let ev = evaluate::<S>(&doc, None, &CancelToken::new(), &opts, tol);
            let stand = ev.stand(read).expect("the union stands");
            let editor_core::ValuePayload::Body(body) = &ev.value(read).unwrap().payload else {
                panic!("a union is a body");
            };
            let alone = |work: &dyn Fn()| {
                let log = Bracket::open();
                let ((), left) = apart(work);
                (answered(left.counts()), log.finish().verdicts)
            };
            let gate = alone(&|| assert!(body.holding().finished(tol).is_ok()));
            let census = stand.carry().census.clone().expect("a union has a census");
            let counting = alone(&|| assert!(census.verdict(&doc, tol).is_ok()));
            let readers = readers.map(|n| {
                let stand = ev.stand(n).expect("a reader stands");
                (answered(stand.sym().counts()), stand.verdicts().to_vec())
            });
            (readers, gate, counting)
        });
        assert!(counting.1.is_empty(), "a counting logs no gate");
        // The union finishes nothing but the gate it takes. The intersect takes
        // the union's pieces as well, each finished alone, which decides less
        // than the two together do.
        let held = [0, 1].map(|k| gate.0[k] + counting.0[k]);
        let said = format!(
            "{gate:?} and {counting:?}",
            gate = gate.0,
            counting = counting.0
        );
        let [union, intersect] = &readers;
        assert_eq!(union.0, held, "mirrored {mirror}: {said}");
        for ((least, again), got) in held.into_iter().zip(gate.0).zip(intersect.0) {
            let once = least..least + again;
            assert!(once.contains(&got), "{:?}: {said}", intersect.0);
        }
        for (_, log) in &readers {
            assert_eq!(times(&gate.1, log), 1, "mirrored {mirror}: the gate, once");
        }
        let (with, without) = (leaves(&doc), leaves(&bare));
        assert_eq!((with.len(), without.len()), (4, 4));
        for (with, without) in with.into_iter().zip(without) {
            let held = [0, 1].map(|k| without[k] + union.0[k] + intersect.0[k]);
            assert_eq!(with, held, "mirrored {mirror}");
        }
    }
}

/// **A leaf that builds the mirror itself, and is served its first reader**:
/// the schedule a parallel drive takes where another leaf holds the claim
/// on the mirror and has published the union by the time this leaf reaches
/// it. The next reader then asks the gate first here, and there the union
/// did.
#[test]
fn a_mirrored_unions_readers_over_forced_duplicates() {
    use editor_core::drive::MemoDial;
    let doc = driven_doc(Of::Cylinders, true);
    let seeds: Vec<u64> = (0..6).collect();
    let config = editor_core::drive::DriveConfig {
        max_leaves: 4,
        parallel: false,
        memo: MemoDial::Nodes,
        ..editor_core::drive::DriveConfig::default()
    };
    let bad: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = seeds
            .chunks(2)
            .map(|seeds| {
                let (doc, config) = (&doc, &config);
                scope.spawn(move || {
                    let mut bad = Vec::new();
                    for &seed in seeds {
                        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            editor_core::eval::testing::drive_forcing_some_duplicates(
                                doc,
                                &editor_core::analysis::analyzed_box(
                                    doc,
                                    &editor_core::analysis::AnalysisPolicy::default(),
                                ),
                                config,
                                seed,
                                &editor_core::Stop::default(),
                                Tol::witness(),
                            )
                            .map(|_| ())
                            .expect("it drives")
                        }));
                        if let Err(why) = run {
                            let why = why.downcast_ref::<String>().cloned().unwrap_or_default();
                            bad.push(format!("seed {seed}: {}", &why[..why.len().min(160)]));
                        }
                    }
                    bad
                })
            })
            .collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Six readers of one union at once at a scalar with no session, in pools
/// of one, two and four: each run ends, and is the serial one.
#[test]
fn many_readers_of_one_unions_gate_in_small_pools() {
    let (mut doc, door) = assembled(Of::Cylinders);
    let mut readers = Vec::new();
    for _ in 0..3 {
        let (next, two) = two_readers(doc, door);
        doc = next;
        readers.extend(two);
    }
    let run = |parallel| {
        let ev = evaluate::<Interval>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions {
                parallel,
                ..EvalOptions::default()
            },
            Tol::witness(),
        );
        readers
            .iter()
            .map(|&r| format!("{:?}", ev.stand(r).unwrap().verdicts()))
            .collect::<Vec<_>>()
    };
    let serial = run(false);
    for threads in [1, 2, 4] {
        for _ in 0..3 {
            assert!(
                fixture::on_pool(threads, || run(true)) == serial,
                "{threads}"
            );
        }
    }
}

/// A drive over a union, its leaves on pools of one, two and four: each ends
/// and says what the serial drive says.
#[test]
fn a_drive_over_a_union_ends_in_small_pools() {
    use editor_core::drive::MemoDial;
    let doc = driven_doc(Of::Blocks, false);
    let serial = drive_of(&doc, false, MemoDial::Nodes);
    for threads in [1, 2, 4] {
        let on = fixture::on_pool(threads, || drive_of(&doc, true, MemoDial::Nodes));
        assert_eq!(on.serialize(), serial.serialize(), "{threads}");
        assert_eq!(on.decisions(), serial.decisions(), "{threads}");
    }
}
