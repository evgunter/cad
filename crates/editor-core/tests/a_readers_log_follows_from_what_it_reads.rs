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
use geom_core::sym::DriveMemo;
use geom_core::{Interval, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::{drive_table, insert, on_table};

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

/// What a node logged.
#[derive(Clone, Debug, PartialEq)]
struct Left {
    verdicts: Vec<Verdict>,
    escalations: Vec<Escalation>,
    marks: Vec<Mark>,
}

impl Left {
    /// How much it holds, for a failure's words.
    fn said(&self) -> String {
        format!(
            "{} verdicts, {} escalations and {} marks",
            self.verdicts.len(),
            self.escalations.len(),
            self.marks.len()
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
