//! **An edge ends where the way its two faces meet changes** (DESIGN
//! `[topology.conventions]`; `crates/geom-brep/README.md`, C7): the one
//! operation that cuts an edge there, for whichever door gives the edge
//! its description.
//!
//! The door states the whole edge first and then hands it here
//! ([`Construct::part_at_changes`](crate::construction::Construct::part_at_changes)).
//! What comes back is the edge as its creases part it ([`EdgeRun`]):
//! nothing else says that an edge was cut, and a reader that names the
//! pieces reads that.

use core::fmt;

use geom_brep::{Change, ChangeKind, Convexity, EdgeEnd, WedgeEscalation};
use geom_core::{Band, Tol};

use crate::body::Body;
use crate::entity::{EdgeKey, VertexKey};
use crate::euler::EulerOpError;
use crate::wedge_reach::FacePoints;

/// **One edge as the changes along it part it**: its pieces in the
/// carrier's order, with the vertex between each two. Almost every edge is
/// one piece.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeRun {
    first: EdgeKey,
    rest: Vec<(RunTurn, EdgeKey)>,
}

/// The vertex between two pieces of an [`EdgeRun`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunTurn {
    /// The vertex.
    pub vertex: VertexKey,
    /// The crease past it, along the run: before it, the other.
    pub to: Convexity,
}

impl EdgeRun {
    /// An edge that nothing parts.
    #[must_use]
    pub const fn whole(edge: EdgeKey) -> Self {
        Self {
            first: edge,
            rest: Vec::new(),
        }
    }

    /// The first piece, which keeps the key the edge had: the only one
    /// where nothing parts it.
    #[must_use]
    pub const fn first(&self) -> EdgeKey {
        self.first
    }

    /// The pieces, in order.
    pub fn pieces(&self) -> impl DoubleEndedIterator<Item = EdgeKey> + '_ {
        core::iter::once(self.first).chain(self.rest.iter().map(|&(_, edge)| edge))
    }

    /// The vertices between the pieces, in order: one fewer.
    pub fn turns(&self) -> impl DoubleEndedIterator<Item = RunTurn> + '_ {
        self.rest.iter().map(|&(turn, _)| turn)
    }

    /// Whether anything parts it.
    #[must_use]
    pub fn is_parted(&self) -> bool {
        !self.rest.is_empty()
    }
}

/// **An edge that was not parted at every change along it**, and the body
/// it was left in: every cut made before the refusal stands, each a legal
/// split, so a caller may go on with the body.
#[derive(Clone, Debug, PartialEq)]
pub struct PartingStopped {
    /// The edge as the cuts made before the refusal part it: whole, where
    /// the first reading refused.
    pub run: EdgeRun,
    /// Why no more were made.
    pub refusal: Box<PartingRefusal>,
}

/// **Why an edge whose faces change how they meet was not parted there.**
#[derive(Clone, Debug, PartialEq)]
pub enum PartingRefusal {
    /// At a change the faces do not lie flat, so no body has it as a
    /// vertex ([`ChangeKind::Fold`], [`ChangeKind::Pinch`]).
    NotFlat {
        /// The edge, or the piece of it that was read.
        edge: EdgeKey,
        /// How the faces stand at the first such change.
        kind: ChangeKind,
    },
    /// The crease changes sign, and where, how often, or how the faces
    /// stand there, is not decided.
    Undecided {
        /// The edge, or the piece of it that was read.
        edge: EdgeKey,
        /// The reading.
        escalation: WedgeEscalation,
    },
    /// The cut at a decided change refused.
    Split(EulerOpError),
}

/// How many cuts one edge is given. Its sine is a polynomial on each of a
/// few spans, so it has a few zeros on each.
// work-bound: cap — the edge is refused, as `PartingRefusal::Undecided`
const CUTS: usize = 64;

/// How two faces stand where their corner turns, in words.
pub(crate) const fn turned(kind: ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Fold => "fold back on each other",
        ChangeKind::Pinch => "pinch to nothing",
        ChangeKind::Flat => "lie flat",
    }
}

impl fmt::Display for PartingRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFlat { kind, .. } => write!(
                f,
                "along an edge the faces turn from a convex corner to a concave one where they {}",
                turned(*kind)
            ),
            Self::Undecided { escalation, .. } => write!(
                f,
                "along an edge the faces turn from a convex corner to a concave one, and how they \
                 lie there is not decided: {}",
                escalation.diag()
            ),
            Self::Split(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for PartingRefusal {}

impl<T: crate::props::AtRestPolicy> Body<T> {
    /// The door [`Construct::part_at_changes`](crate::construction::Construct::part_at_changes)
    /// forwards to; documented there.
    // pcurve-posture: Transfers — every write is `split_edge`'s, which restricts the rows it cuts
    // tier1: survives — every write is `split_edge`'s, which asserts it
    pub(crate) fn part_at_changes(
        &mut self,
        edge: EdgeKey,
        band: Band,
        tol: Tol,
    ) -> Result<EdgeRun, PartingStopped> {
        let search = geom_core::work::Search::open();
        let mut run = EdgeRun::whole(edge);
        // A piece is read over its own length and its own wedge, so it may
        // show a turn that the whole edge left undecided.
        let mut at = 0;
        loop {
            search.round();
            let next = run.pieces().nth(at);
            let Some(piece) = next else { break };
            let mut finer = EdgeRun::whole(piece);
            let cut = self.cut_at_changes(&mut finer, band, tol);
            let stands = !finer.is_parted();
            run.rest.splice(at..at, finer.rest);
            if stands {
                at += 1;
            }
            if let Err(refusal) = cut {
                let refusal = Box::new(refusal);
                return Err(PartingStopped { run, refusal });
            }
            if run.rest.len() > CUTS {
                let escalation = WedgeEscalation::unread_span(band);
                let refusal = Box::new(PartingRefusal::Undecided { edge, escalation });
                return Err(PartingStopped { run, refusal });
            }
        }
        Ok(run)
    }

    /// `run`, a whole edge, cut at every change that one reading of it
    /// shows. On a refusal it holds the cuts that were made.
    fn cut_at_changes(
        &mut self,
        run: &mut EdgeRun,
        band: Band,
        tol: Tol,
    ) -> Result<(), PartingRefusal> {
        let edge = run.first;
        let Some(read) = self.changes_along(edge, band) else {
            return Ok(());
        };
        let mut changes =
            read.map_err(|escalation| PartingRefusal::Undecided { edge, escalation })?;
        if let Some(change) = changes.iter().find(|c| c.kind != ChangeKind::Flat) {
            return Err(PartingRefusal::NotFlat {
                edge,
                kind: change.kind,
            });
        }
        changes.retain(|change| match change.beside {
            Some(end) => self.stands_past(edge, change.t, end, band, tol),
            None => true,
        });
        // The first child of a split keeps the edge's key, so each later
        // change lies on the piece minted last.
        let mut last = edge;
        for change in changes {
            let made = self
                .split_edge(last, change.t, tol)
                .map_err(PartingRefusal::Split)?;
            last = made.new_edge;
            let turn = RunTurn {
                vertex: made.vertex,
                to: change.to,
            };
            run.rest.push((turn, made.new_edge));
        }
        Ok(())
    }

    /// Whether the short piece that a cut of `edge` at `t` leaves beside its
    /// `end` is a crease by itself, tried on a copy. One that is not would
    /// have the finish refuse a body that stands with the edge whole, its
    /// class open.
    fn stands_past(&self, edge: EdgeKey, t: T, end: EdgeEnd, band: Band, tol: Tol) -> bool {
        let mut tried = self.clone();
        let Ok(made) = tried.split_edge(edge, t, tol) else {
            return false;
        };
        let short = match end {
            EdgeEnd::Start => edge,
            EdgeEnd::Finish => made.new_edge,
        };
        matches!(
            crate::edge_wedge::edge_wedge_certified(&tried, short, band),
            Some(geom_brep::WedgeVerdict::Crease { .. })
        )
    }

    /// Every change along `edge` ([`geom_brep::WedgeWalk::changes`]),
    /// levered at its faces' extent; `None` where no reader follows its
    /// crease.
    fn changes_along(
        &self,
        edge: EdgeKey,
        band: Band,
    ) -> Option<Result<Vec<Change<T>>, WedgeEscalation>> {
        let walk = crate::edge_wedge::edge_wedge_walk_certified(self, edge, band)?;
        let points = FacePoints::of(self);
        let reach = points.edge(edge, band)?;
        walk.changes(reach.bounds(), band)
    }
}
