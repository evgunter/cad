//! **A node's log follows from what the node reads**, and not from which
//! of its siblings read the same `⊔` first, on which thread, or in which
//! run (`editor_core::product::Census`).
//!
//! A door that assembles pieces (a `⊔`, and a cut or a meet that keeps
//! its operand's pieces) counts them the first time a reader asks, and
//! keeps the answer. Each reader here is held to the log it leaves when
//! it is evaluated alone, with nothing else asking its door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::eval::evaluate_reads;
use editor_core::test_support::evaluate;
use editor_core::{Bodies, CancelToken, EvalOptions, Evaluation, Node, ProfileDoc, RecipeNodeId};
use geom_core::k_stats::{Escalation, Mark, Verdict};
use geom_core::sym::{DriveMemo, NodeRecord};
use geom_core::{Interval, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::{drive_table, insert, on_pool, on_table};

/// Which door the readers read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Door {
    /// `a ⊔ b`.
    Join,
    /// `(a ⊔ b) − t`.
    Cut,
    /// `(a ⊔ b) ∩ t`.
    Meet,
}

const DOORS: [Door; 3] = [Door::Join, Door::Cut, Door::Meet];

/// What a node left: its log, and its record in the symbolic session.
#[derive(Clone, Debug, PartialEq)]
struct Left {
    verdicts: Vec<Verdict>,
    escalations: Vec<Escalation>,
    marks: Vec<Mark>,
    sym: Arc<NodeRecord>,
}

impl Left {
    /// How much it holds, and which record, for a failure's words.
    fn said(&self) -> String {
        format!(
            "{} verdicts, {} escalations, {} marks and {:?}",
            self.verdicts.len(),
            self.escalations.len(),
            self.marks.len(),
            self.sym
        )
    }

    /// Where it first parts from `alone`, in each channel that does.
    fn parts_from(&self, alone: &Self) -> String {
        fn first<R: PartialEq + std::fmt::Debug>(what: &str, now: &[R], alone: &[R]) -> String {
            let at = now.iter().zip(alone).take_while(|(n, a)| n == a).count();
            if at == now.len().max(alone.len()) {
                return String::new();
            }
            format!(
                "; {what} {at}: {:?} against {:?}",
                now.get(at),
                alone.get(at)
            )
        }
        first("verdict", &self.verdicts, &alone.verdicts)
            + &first("escalation", &self.escalations, &alone.escalations)
            + &first("mark", &self.marks, &alone.marks)
    }
}

/// Two blocks standing apart, each in its own frame, joined; `door` over
/// the join; and two readers of it, a union and an intersect of it alone,
/// so that what they log is nearly all the door's.
fn read_twice(door: Door) -> (ProfileDoc, RecipeNodeId, [RecipeNodeId; 2]) {
    let doc = ProfileDoc::empty(
        editor_core::DocumentId::derive("a-readers-log"),
        Tol::witness(),
    );
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.0, 2.0), (0.0, 2.0), 3.0, 1.0);
    let (doc, join) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, door) = match door {
        Door::Join => (doc, join),
        Door::Cut => {
            let (doc, t) = block_on(doc, a, (1.0, 3.0), (-1.0, 3.0), -1.0, 6.0);
            insert(
                doc,
                Node::Subtract {
                    from: join.into(),
                    tool: Bodies::spelled(vec![t.into()]),
                },
            )
        }
        Door::Meet => {
            let (doc, t) = block_on(doc, a, (1.0, 3.0), (-1.0, 3.0), -1.0, 6.0);
            insert(
                doc,
                Node::Intersect {
                    members: Bodies::spelled(vec![join.into(), t.into()]),
                },
            )
        }
    };
    let (doc, alone) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![door.into()]),
        },
    );
    let (doc, met) = insert(
        doc,
        Node::Intersect {
            members: Bodies::spelled(vec![door.into()]),
        },
    );
    (doc, door, [alone, met])
}

/// What `node` left in `ev`.
fn left<T: topo::AtRestPolicy + geom_core::Decide>(ev: &Evaluation<T>, node: RecipeNodeId) -> Left {
    if let Some(e) = ev.node_error(node) {
        panic!("{node:?} builds: {:?}", e.kind);
    }
    let stand = ev.stand(node).expect("the reader stands");
    Left {
        verdicts: stand.verdicts().to_vec(),
        escalations: stand.escalations().to_vec(),
        marks: stand.marks().to_vec(),
        sym: Arc::clone(stand.sym()),
    }
}

/// `run` as one replay: at a symbolic scalar in a session of its own on
/// `table`, so that no run counts on another's mints.
fn replay<R>(table: Option<&Arc<DriveMemo>>, run: impl FnOnce() -> R) -> R {
    match table {
        Some(table) => on_table(table, run),
        None => run(),
    }
}

/// `reads` and what they read, evaluated over `prior` in one replay.
fn asked<T: editor_core::eval::OwnRecord>(
    table: Option<&Arc<DriveMemo>>,
    doc: &ProfileDoc,
    reads: &[RecipeNodeId],
    prior: Option<&Evaluation<T>>,
) -> Evaluation<T> {
    replay(table, || {
        evaluate_reads::<T>(
            doc,
            reads,
            prior.map(|ev| ev as &dyn editor_core::PriorRun<T>),
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
    })
    .unwrap_or_else(|_| panic!("nothing stops the run"))
    .into_evaluation()
}

/// Each reader of `door`, however it is reached, holds what it holds
/// when it is evaluated alone.
fn each_reader_logs_what_it_logs_alone<T: editor_core::eval::OwnRecord>(
    lane: &str,
    table: Option<&Arc<DriveMemo>>,
) -> Vec<String> {
    let mut parted = Vec::new();
    for door in DOORS {
        let (doc, at, readers) = read_twice(door);
        let alone = readers.map(|r| left(&asked::<T>(table, &doc, &[r], None), r));
        let mut hold = |how: &str, ev: &Evaluation<T>, reader: usize| {
            let now = left(ev, readers[reader]);
            if now != alone[reader] {
                parted.push(format!(
                    "{lane}, {door:?}, {how}, reader {reader}: {} against {} alone{}",
                    now.said(),
                    alone[reader].said(),
                    now.parts_from(&alone[reader]),
                ));
            }
        };
        let run = |parallel| {
            let opts = EvalOptions {
                parallel,
                ..EvalOptions::default()
            };
            replay(table, || {
                evaluate::<T>(&doc, None, &CancelToken::new(), &opts, Tol::witness())
            })
        };
        let ev = run(false);
        assert!(
            ev.stand(at).unwrap().carry().census.is_some(),
            "{door:?} counts"
        );
        (0..2).for_each(|r| hold("one after another", &ev, r));
        // A symbolic session keeps its walks on one thread.
        if table.is_none() {
            let ev = run(true);
            (0..2).for_each(|r| hold("side by side", &ev, r));
        }
        for first in 0..2 {
            let earlier = asked::<T>(table, &doc, &[readers[first]], None);
            let later = asked::<T>(table, &doc, &readers, Some(&earlier));
            hold("rebuilt over an earlier run", &later, 1 - first);
        }
    }
    parted
}

#[test]
fn at_f64() {
    let parted = each_reader_logs_what_it_logs_alone::<f64>("f64", None);
    assert!(parted.is_empty(), "{parted:#?}");
}

#[test]
fn at_interval() {
    let parted = each_reader_logs_what_it_logs_alone::<Interval>("Interval", None);
    assert!(parted.is_empty(), "{parted:#?}");
}

#[test]
fn at_sym() {
    let parted = each_reader_logs_what_it_logs_alone::<Sym<Interval>>("Sym", Some(&drive_table()));
    assert!(parted.is_empty(), "{parted:#?}");
}

/// **Readers that race each log the counting once**: eight threads ask one
/// door's counting at one moment, each with a log of its own, and one asks
/// after them. Nothing is kept yet when they start, so those that overlap
/// each run the counting, and the rest are replayed to. Each holds the log
/// that a lone reader holds.
///
/// Whether two do overlap is the machine's to say. A door is counted for
/// the first time once, so the row tries new doors until two of its
/// readers ran the counting, by the gathers each thread ran, and stops at
/// fifty. A run in which none overlapped shows what readers one after
/// another hold, and is green.
///
/// Red where the counting is logged by those that run it alone: the one
/// that asks after them logs nothing. Red where a reader that ran it is
/// replayed to as well: it then holds the counting twice.
#[test]
fn readers_that_race_each_hold_the_counting_once() {
    fn race<T: editor_core::eval::OwnRecord>(lane: &str) {
        const READERS: usize = 8;
        for door in DOORS {
            let (doc, at, _) = read_twice(door);
            let counted = || {
                let ev = asked::<T>(None, &doc, &[at], None);
                let census = ev.stand(at).unwrap().carry().census.clone();
                census.expect("the door counts")
            };
            let ask = |census: &editor_core::product::Census<T>| {
                let gathers = editor_core::gathers_on_this_thread();
                let log = geom_core::k_stats::Bracket::open();
                census.verdict(&doc, Tol::witness()).expect("it gathers");
                (
                    log.finish(),
                    editor_core::gathers_on_this_thread() - gathers,
                )
            };
            let (alone, _) = ask(&counted());
            assert!(!alone.marks.is_empty(), "{lane}, {door:?}: it logs");
            for _ in 0..50 {
                let census = counted();
                let start = std::sync::Barrier::new(READERS);
                let asked: Vec<_> = std::thread::scope(|scope| {
                    let readers: Vec<_> = (0..READERS)
                        .map(|_| {
                            scope.spawn(|| {
                                start.wait();
                                ask(&census)
                            })
                        })
                        .collect();
                    readers.into_iter().map(|r| r.join().unwrap()).collect()
                });
                let after = ask(&census);
                assert_eq!(after.1, 0, "{lane}, {door:?}: it is kept");
                for (k, (log, _)) in asked.iter().chain([&after]).enumerate() {
                    assert_eq!(log, &alone, "{lane}, {door:?}: reader {k}");
                }
                if asked.iter().filter(|(_, gathers)| *gathers > 0).count() > 1 {
                    break;
                }
            }
        }
    }
    race::<f64>("f64");
    race::<Interval>("Interval");
}

/// **Two cuts of one assembly each hold what they hold evaluated alone**,
/// one after another and in a pool of two, ten runs of ten.
///
/// Red where the counting is logged by those that run it alone: one after
/// another the second cut then lacks it, and in the pool a cut lacks it or
/// not by whether the two overlap.
#[test]
fn two_cuts_of_one_assembly_hold_their_logs_in_a_pool_of_two() {
    let (doc, _, _) = read_twice(Door::Join);
    let join = *doc
        .ids()
        .iter()
        .find(|&&id| matches!(doc.node(id), Some(Node::Assemble { .. })))
        .expect("the document assembles");
    let mut doc = doc;
    let mut cuts = Vec::new();
    for x in [0.5, 1.0] {
        let (next, tool) = block_on(doc, join, (x, x + 0.25), (0.5, 1.0), -1.0, 6.0);
        let (next, cut) = insert(
            next,
            Node::Subtract {
                from: join.into(),
                tool: Bodies::spelled(vec![tool.into()]),
            },
        );
        doc = next;
        cuts.push(cut);
    }
    let run = |parallel| {
        let opts = EvalOptions {
            parallel,
            ..EvalOptions::default()
        };
        let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        cuts.iter().map(|&cut| left(&ev, cut)).collect::<Vec<_>>()
    };
    let alone: Vec<_> = (cuts.iter())
        .map(|&cut| left(&asked::<f64>(None, &doc, &[cut], None), cut))
        .collect();
    let hold = |how: &str, ran: &[Left]| {
        for (k, (now, alone)) in ran.iter().zip(&alone).enumerate() {
            assert!(
                now == alone,
                "{how}, cut {k}: {} against {} alone{}",
                now.said(),
                alone.said(),
                now.parts_from(alone)
            );
        }
    };
    for _ in 0..10 {
        hold("in a pool of two", &on_pool(2, || run(true)));
    }
    hold("one after another", &run(false));
}

/// **A second landing of one evaluation logs what the first did**: the
/// product of a body no door assembled is gathered once and kept on the
/// value, and each landing's log holds what gathering it decided.
///
/// Red where the kept gather is handed on without its decisions: the
/// second landing then logs none.
#[test]
fn a_kept_gather_is_logged_at_every_landing() {
    fn lands_alike<T: editor_core::eval::OwnRecord>(lane: &str) {
        let tol = Tol::witness();
        let doc = ProfileDoc::empty(editor_core::DocumentId::derive("landed-twice"), tol);
        let (doc, body) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
        let (doc, copy) = insert(
            doc,
            crate::fixture::stood(editor_core::BodyRead::plain(body)),
        );
        let doc = crate::fixture::step(
            doc,
            editor_core::DocEdit::SetProduct {
                product: Some(copy.into()),
            },
        )
        .0;
        let opts = EvalOptions::default();
        let ev = evaluate::<T>(&doc, None, &CancelToken::new(), &opts, tol);
        let landing = || {
            let log = geom_core::k_stats::Bracket::open();
            editor_core::product_recorded(&doc, &ev, tol).expect("the product gathers");
            log.finish()
        };
        let first = landing();
        assert!(!first.verdicts.is_empty(), "{lane}: the gather decides");
        assert_eq!(landing(), first, "{lane}: the second landing's log");
    }
    lands_alike::<f64>("f64");
    lands_alike::<Interval>("Interval");
}

/// Two blocks that touch only at the middle of a box: the lower one's top
/// is at `1 + h`, `h` in `±half`, and the upper one stands at `1`. A union
/// of them, and two readers of it.
fn touching_in_band(half: f64) -> (ProfileDoc, RecipeNodeId, [RecipeNodeId; 2]) {
    use editor_core::{
        Dimension, Distribution, DocEdit, Formula, FreeVar, UnitSym, VarDecl, VarName,
    };
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(editor_core::DocumentId::derive("touching-in-band"), tol);
    let (doc, _) = crate::fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("h"),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 1.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -half,
                    hi: half,
                }),
            }),
        },
    );
    let (doc, profile) = insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![vec![
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 2.0),
            (0.0, 2.0),
        ]])),
    );
    let (doc, a) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: Formula::named(VarName::from_static("h"), Dimension::Length),
        },
    );
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, door) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let members = || Bodies::spelled(vec![door.into()]);
    let (doc, joined) = insert(doc, Node::Union { members: members() });
    let (doc, met) = insert(doc, Node::Intersect { members: members() });
    (doc, door, [joined, met])
}

/// **A counting that refuses is every reader's refusal**: over a box in
/// which the two members may touch or not, the union's own value stands
/// and its counting refuses. Nothing is kept, and each reader refuses with
/// the words, the log and the symbolic record that it has evaluated alone,
/// whichever asked first.
#[test]
fn a_counting_that_refuses_is_every_readers() {
    fn hold<T: editor_core::eval::OwnRecord>(lane: &str, table: Option<&Arc<DriveMemo>>) {
        let tol = Tol::witness();
        let (doc, door, readers) = touching_in_band(20.0 * tol.eps());
        let opts = EvalOptions {
            param_box: Some(Arc::new(editor_core::ParamBox::of(
                &editor_core::analyzed_box(&doc, &editor_core::AnalysisPolicy::default()),
            ))),
            ..EvalOptions::default()
        };
        let run = |reads: &[RecipeNodeId]| {
            replay(table, || {
                evaluate_reads::<T>(&doc, reads, None, &CancelToken::new(), &opts, tol)
            })
            .unwrap_or_else(|_| panic!("nothing stops the run"))
            .into_evaluation()
        };
        let refused = |ev: &Evaluation<T>, node| {
            let e = ev.node_error(node).expect("the reader refuses");
            (
                e.kind.to_string(),
                Left {
                    verdicts: e.verdicts.to_vec(),
                    escalations: e.escalations.to_vec(),
                    marks: e.marks.to_vec(),
                    sym: Arc::clone(&e.sym),
                },
            )
        };
        let both = run(&readers);
        let census = both.stand(door).expect("the union stands").carry();
        let census = census.census.clone().expect("the union counts");
        assert!(
            replay(table, || census.verdict(&doc, tol).is_err()),
            "{lane}: premise: its counting refuses"
        );
        for reader in readers {
            assert_eq!(
                refused(&both, reader),
                refused(&run(&[reader]), reader),
                "{lane}: {reader:?}"
            );
        }
    }
    hold::<Interval>("Interval", None);
    hold::<Sym<Interval>>("Sym", Some(&drive_table()));
}
