//! **What a proof asks of the whole document** ([`Ask`]), each question
//! written down with its answer as it is asked.
//!
//! A proof is handed a cut ([`super::cut`]), and a few things it needs
//! are not in one: what mates elsewhere say of a pose, and, for the edit
//! an unproven row names, what else reads what the edit would change. The
//! document is private to this module and is asked only through
//! [`Asking`], which records. The door holds the document too, to cut it
//! and to say its questions, and hands it to none of them
//! ([`super::ask::Asker`]). A kept
//! answer stands where every question it asked is answered alike now
//! ([`Whole::still`]).

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use super::stated::{Key, Mates, Stated, Statement};
use super::{Construction, Decided, replay};
use crate::node::RecipeNodeId;
use crate::{ProfileDoc, SlotId, VarId};

/// A question about the whole document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Ask {
    /// Whether the mates make two poses one, and in which sense
    /// ([`Stated::sense`]).
    Sense(Key, Key),
    /// Every pose the mates make one with this one ([`Stated::class`]).
    Class(Key),
    /// The pose variable this one's mates reach ([`Stated::reached`]).
    Reached(Key),
    /// Every statement a mate makes of this one's class
    /// ([`Stated::stating`]).
    Stating(Key),
    /// Whether a node stands on a part ([`replay::stands_on_a_part`]).
    OnAPart(RecipeNodeId),
    /// The one slot reading a variable
    /// ([`crate::Doc::the_slot_reading`]).
    SlotReading(VarId),
    /// How many rows proven read a placement's copy, with a cell in it or
    /// in what is built on it.
    Resting(RecipeNodeId),
}

/// The answer to an [`Ask`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Told {
    Sense(Option<bool>),
    Class(Vec<(Construction, bool)>),
    Reached(Option<VarId>),
    Stating(Vec<Statement>),
    OnAPart(bool),
    SlotReading(Option<(RecipeNodeId, SlotId)>),
    /// `None` where a row that reads the copy is not settled yet, which
    /// is like no other answer ([`Whole::still`]).
    Resting(Option<usize>),
}

impl Told {
    /// How many constructions it holds: a class's are as many as the poses
    /// that the mates make one, a statement's are two, and no other answer
    /// holds a list.
    pub(super) fn size(&self) -> usize {
        match self {
            Self::Class(class) => class.len(),
            Self::Stating(statements) => 2 * statements.len(),
            Self::Sense(_)
            | Self::Reached(_)
            | Self::OnAPart(_)
            | Self::SlotReading(_)
            | Self::Resting(_) => 0,
        }
    }
}

/// The door's rows: each deciding node with its rows, in decision order.
pub(super) type Rows = Vec<(RecipeNodeId, Vec<Decided>)>;

/// **The whole document**, for the questions a cut cannot answer.
pub(super) struct Whole<'d> {
    doc: &'d ProfileDoc,
    stated: Stated,
    rows: &'d Rows,
    /// Whether each row is proven, `None` while it is not settled.
    proven: RefCell<Vec<Vec<Option<bool>>>>,
    /// The nodes that read each node, once asked for.
    readers: OnceCell<BTreeMap<RecipeNodeId, Vec<RecipeNodeId>>>,
    /// The operations each row's cells were taken in through, once asked
    /// for.
    cells: OnceCell<Vec<Vec<Vec<RecipeNodeId>>>>,
    /// [`Ask::OnAPart`]'s answers so far, and [`Ask::SlotReading`]'s: many
    /// rows ask one of each, and each reads much of the document.
    on_a_part: RefCell<BTreeMap<RecipeNodeId, bool>>,
    slot_readings: RefCell<BTreeMap<VarId, Option<(RecipeNodeId, SlotId)>>>,
}

/// **The whole document, its answers recorded**: what a proof is handed
/// beside its cut.
pub(super) struct Asking<'w> {
    whole: &'w Whole<'w>,
    asked: RefCell<Vec<(Ask, Told)>>,
}

impl<'d> Whole<'d> {
    pub(super) fn of(doc: &'d ProfileDoc, rows: &'d Rows, tol: geom_core::Tol) -> Self {
        Self {
            doc,
            stated: Stated::of(doc, tol),
            rows,
            proven: RefCell::new(
                rows.iter()
                    .map(|(_, rows)| vec![None; rows.len()])
                    .collect(),
            ),
            readers: OnceCell::new(),
            cells: OnceCell::new(),
            on_a_part: RefCell::default(),
            slot_readings: RefCell::default(),
        }
    }

    /// Says whether the row at `(n, k)` is proven.
    pub(super) fn settle(&self, (n, k): (usize, usize), proven: bool) {
        self.proven.borrow_mut()[n][k] = Some(proven);
    }

    /// `ask` run with what it asks recorded: its answer, and each
    /// question with its own.
    pub(super) fn recorded<R>(&self, ask: impl FnOnce(&Asking<'_>) -> R) -> (R, Vec<(Ask, Told)>) {
        let asking = Asking {
            whole: self,
            asked: RefCell::default(),
        };
        let answer = ask(&asking);
        (answer, asking.asked.into_inner())
    }

    /// **Whether every question of `asked` is answered as it was**. A
    /// count over rows not all settled is no answer yet.
    pub(super) fn still(&self, asked: &[(Ask, Told)]) -> bool {
        asked
            .iter()
            .all(|(ask, told)| !matches!(told, Told::Resting(None)) && self.answer(ask) == *told)
    }

    fn answer(&self, ask: &Ask) -> Told {
        match ask {
            Ask::Sense(a, b) => Told::Sense(self.stated.sense(a, b)),
            Ask::Class(key) => Told::Class(self.stated.class(key)),
            Ask::Reached(key) => Told::Reached(self.stated.reached(key)),
            Ask::Stating(key) => Told::Stating(self.stated.stating(key)),
            Ask::OnAPart(node) => Told::OnAPart(
                *(self.on_a_part.borrow_mut().entry(*node))
                    .or_insert_with(|| replay::stands_on_a_part(self.doc, *node)),
            ),
            Ask::SlotReading(var) => Told::SlotReading(
                *(self.slot_readings.borrow_mut().entry(*var))
                    .or_insert_with(|| self.doc.the_slot_reading(*var)),
            ),
            Ask::Resting(placement) => Told::Resting(self.resting(*placement)),
        }
    }

    /// [`Ask::Resting`]'s answer.
    fn resting(&self, placement: RecipeNodeId) -> Option<usize> {
        let readers = self.readers.get_or_init(|| {
            let mut readers: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>> = BTreeMap::new();
            for node in self.doc.ids() {
                for read in self.doc.upstream(node) {
                    readers.entry(read).or_default().push(node);
                }
            }
            readers
        });
        let below: BTreeSet<RecipeNodeId> = super::edit::closed([placement], |at| {
            readers.get(&at).cloned().unwrap_or_default()
        });
        let cells = self.cells.get_or_init(|| {
            let of = |row| replay::cells_of(self.doc, row);
            self.rows
                .iter()
                .map(|(_, rows)| rows.iter().map(of).collect())
                .collect()
        });
        let proven = self.proven.borrow();
        let mut resting = 0;
        for (cells, proven) in cells.iter().zip(proven.iter()) {
            for (cells, proven) in cells.iter().zip(proven) {
                if *proven == Some(false) || !cells.iter().any(|node| below.contains(node)) {
                    continue;
                }
                (*proven)?;
                resting += 1;
            }
        }
        Some(resting)
    }
}

impl Asking<'_> {
    fn ask(&self, ask: Ask) -> Told {
        if let Some((_, told)) = self.asked.borrow().iter().find(|(held, _)| *held == ask) {
            return told.clone();
        }
        let told = self.whole.answer(&ask);
        self.asked.borrow_mut().push((ask, told.clone()));
        told
    }

    /// [`Ask::Stating`].
    pub(super) fn stating(&self, key: &Key) -> Vec<Statement> {
        match self.ask(Ask::Stating(key.clone())) {
            Told::Stating(statements) => statements,
            _ => Vec::new(),
        }
    }

    /// [`Ask::OnAPart`].
    pub(super) fn on_a_part(&self, node: RecipeNodeId) -> bool {
        self.ask(Ask::OnAPart(node)) == Told::OnAPart(true)
    }

    /// [`Ask::SlotReading`].
    pub(super) fn slot_reading(&self, var: VarId) -> Option<(RecipeNodeId, SlotId)> {
        match self.ask(Ask::SlotReading(var)) {
            Told::SlotReading(slot) => slot,
            _ => None,
        }
    }

    /// [`Ask::Resting`], of a check whose every row is settled.
    pub(super) fn resting(&self, placement: RecipeNodeId) -> usize {
        match self.ask(Ask::Resting(placement)) {
            Told::Resting(Some(resting)) => resting,
            _ => unreachable!("an edit is looked for once every row is settled"),
        }
    }
}

impl Mates for Asking<'_> {
    fn sense(&self, a: &Key, b: &Key) -> Option<bool> {
        match self.ask(Ask::Sense(a.clone(), b.clone())) {
            Told::Sense(sense) => sense,
            _ => None,
        }
    }

    fn class(&self, key: &Key) -> Vec<(Construction, bool)> {
        match self.ask(Ask::Class(key.clone())) {
            Told::Class(class) => class,
            _ => Vec::new(),
        }
    }

    fn reached(&self, key: &Key) -> Option<VarId> {
        match self.ask(Ask::Reached(key.clone())) {
            Told::Reached(reached) => reached,
            _ => None,
        }
    }
}
