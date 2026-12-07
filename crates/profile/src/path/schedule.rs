//! **The walk's schedule** (names README N1, "One namer: the walk's
//! schedule"): per written step, what the value-free walk
//! ([`super::shape::chain_shape`]) decides that step fills and settles.
//!
//! A step fills the pieces scheduled at it, each owned by the step and
//! role that name it ([`Piece`]). Most pieces are filled by their own
//! step; three are filled later, still owned by their authoring step:
//!
//! - a fillet's run in and arc, at the step that resolves its corner;
//! - an `arc_onto`'s leg, at the director that names its end tangent;
//! - a fused verb's run in, arc and authored arrival arc, at the step
//!   that binds that arrival.
//!
//! A step also settles the joint where each piece it fills starts, and a
//! closing step the seam, the joint where the first piece starts. A seam
//! fillet's close retrims the first piece's start.
//!
//! Each item names its window ([`Scheduled::window`]): the steps from
//! the first whose values it binds through the step that settles it,
//! across which a refusal it raises is filed by its recourse
//! (`PathError::deferred`).
//!
//! The schedule lists every piece the structure can draw, whatever the
//! values; at some values the replay draws one of them as nothing (a
//! run that fits `Zero`).

use crate::structure::Piece;

/// What one [`Scheduled`] of a step's schedule does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Settles {
    /// Fills `piece`: its segment is emitted here.
    Fill(Piece),
    /// Settles the joint where `at` starts, against the piece before it
    /// (the last, for the first in a loop: the seam). `continues` where
    /// the step order constructs `at` onto that piece's carrier
    /// ([`super::shape::ChainShape`]).
    Joint {
        /// The piece that starts at the joint.
        at: Piece,
        /// Whether `at` continues the piece before it by construction.
        continues: bool,
    },
    /// Retrims the first piece's start to a seam fillet's arc end.
    Retrim(Piece),
}

/// **One item of a step's schedule**: what it settles, and its window.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Scheduled {
    /// What the item does.
    pub settles: Settles,
    /// The written steps a refusal the item raises is filed across,
    /// ascending: the binders since the last fill (a deferred fill's
    /// owner among them) through the settling step. A seam and a retrim
    /// add the first piece's window. It is not every step the item's
    /// value depends on: the pen carries what steps before the window
    /// left, so a run in's length also hangs on the legs before it.
    pub window: Vec<usize>,
    /// Whether the item fills a piece that leaves the arc of a fillet a
    /// binder resolved, nothing filled between: that fillet's straight
    /// arrival is bound and undrawn, so the chain's head trails the
    /// bound point by its run out, and the piece runs from the head. A
    /// run in that trails is drawn even where its own fit is `Zero`,
    /// wherever that run out is `Positive`. `false` for every item but
    /// a fill.
    pub trails: bool,
}

/// **A chain's schedule**: per written step, in program order, the
/// items it fills and settles, in the order it does them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Schedule {
    steps: Vec<Vec<Scheduled>>,
}

impl Schedule {
    /// Opens the next written step, doing nothing yet.
    pub(super) fn open(&mut self) {
        self.steps.push(Vec::new());
    }

    /// Appends `item` to step `step`'s schedule.
    pub(super) fn push(&mut self, step: usize, item: Scheduled) {
        self.steps[step].push(item);
    }

    /// A two-piece loop's one interior joint marked as continuing its
    /// carrier; the seam is not yet settled.
    ///
    /// # Panics
    ///
    /// If the schedule settles any other number of joints: the walk
    /// asks this only of a loop of two pieces, before its close.
    pub(super) fn continue_the_one_joint(&mut self) {
        let mut joints =
            self.steps
                .iter_mut()
                .flatten()
                .filter_map(|item| match &mut item.settles {
                    Settles::Joint { continues, .. } => Some(continues),
                    _ => None,
                });
        let (Some(continues), None) = (joints.next(), joints.next()) else {
            unreachable!("a loop of two pieces settles one joint before its seam")
        };
        *continues = true;
    }

    /// How many written steps the schedule covers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether it covers no step.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Step `step`'s items, in the order it does them.
    ///
    /// # Panics
    ///
    /// If `step` is past the schedule.
    #[must_use]
    pub fn step(&self, step: usize) -> &[Scheduled] {
        &self.steps[step]
    }

    /// Every item, with the step that does it, in program order.
    pub fn items(&self) -> impl Iterator<Item = (usize, &Scheduled)> + '_ {
        self.steps
            .iter()
            .enumerate()
            .flat_map(|(i, items)| items.iter().map(move |item| (i, item)))
    }

    /// Every piece, with the step that fills it, in the order the chain
    /// emits their segments.
    pub fn fills(&self) -> impl Iterator<Item = (usize, Piece)> + '_ {
        self.items().filter_map(|(i, item)| match item.settles {
            Settles::Fill(piece) => Some((i, piece)),
            _ => None,
        })
    }

    /// The pieces, in the order the chain emits their segments.
    #[must_use]
    pub fn pieces(&self) -> Vec<Piece> {
        self.fills().map(|(_, piece)| piece).collect()
    }

    /// Per step, the half-open range of [`Self::pieces`] it fills.
    #[must_use]
    pub fn spans(&self) -> Vec<core::ops::Range<usize>> {
        let mut at = 0;
        self.steps
            .iter()
            .map(|items| {
                let start = at;
                at += items
                    .iter()
                    .filter(|item| matches!(item.settles, Settles::Fill(_)))
                    .count();
                start..at
            })
            .collect()
    }

    /// Per piece, whether it continues the carrier of the piece before
    /// it by construction: a piece with no joint scheduled (an open
    /// chain's first) does not.
    #[must_use]
    pub fn continues(&self) -> Vec<bool> {
        let joints: std::collections::HashMap<Piece, bool> = self
            .items()
            .filter_map(|(_, item)| match item.settles {
                Settles::Joint { at, continues } => Some((at, continues)),
                _ => None,
            })
            .collect();
        self.fills()
            .map(|(_, piece)| joints.get(&piece).copied().unwrap_or(false))
            .collect()
    }
}
