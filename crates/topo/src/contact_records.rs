//! **The contact record a body carries** (D1, CONTACT-DESIGN C3): an
//! unordered pair of the body's own cells whose interiors meet, plus the
//! decisions it cites, kept in one list a citation addresses by
//! position ([`Backing::Carried`]).
//!
//! The record is the pair and nothing else. It carries no operand label
//! (the boolean's reduction keeps its operand-tagged working set,
//! [`crate::ReductionContacts`], and drops the tags at its carry), no
//! stored granularity and no witness. Its kind is the two cells'
//! dimensions ([`ContactKind`]); whether it touches at a point, along a
//! curve or over a patch is read from the two cells' geometry by the
//! census.

use std::collections::BTreeMap;

use geom_core::Real;

use crate::body::Body;
use crate::cell::Cell;
use crate::census::Restated;
use crate::coincidence::{Backing, Cited, Cites, index};
use crate::entity::{EdgeKey, FaceKey, VertexKey};

/// **A contact record's two cells**, in canonical order: the lesser
/// cell first by [`Cell`]'s order (vertex < edge < face, then key), so
/// one pair has one spelling. The two are distinct and neither bounds
/// the other ([`Contact::new`]).
///
/// It names a pair and no point. Two cells that touch at two places are one
/// record, and it excuses no point where their own geometry does not read
/// as a touch: a crossing beside a recorded touch is still a crossing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Contact {
    cells: [Cell; 2],
}

/// Why two cells are not a contact record: what they have in common is
/// structure, not a touch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactPairError {
    /// The two cells are one.
    OneCell(Cell),
    /// One cell bounds the other, in canonical order: a vertex ends the
    /// edge or lies on the face's boundary, or the edge bounds the face.
    Incident([Cell; 2]),
}

/// Why a carry of a record list refused one of its records
/// ([`ContactRecords::carried_through`], [`ContactRecords::rekeyed`]): a record
/// the carry cannot place is refused, never dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarryRefusal {
    /// `cell`, which input record `record` names, has no image the
    /// result holds and the op's lineage states no removal of it: the
    /// lineage does not cover it, or a graft's map has no image of its
    /// kind.
    Unmapped {
        /// The record's index in the input's list.
        record: u32,
        /// The input cell.
        cell: Cell,
    },
    /// Every pair of input record `record`'s images is one cell or
    /// incident in the result, and not two vertices made one.
    Pair {
        /// The record's index in the input's list.
        record: u32,
        /// What the images are instead.
        error: ContactPairError,
    },
    /// The op parted input record `record`'s two cells into different
    /// result bodies, and a cell does not reach the cut by a decision
    /// the op made (no image of it holds a vertex of the op's ON set,
    /// [`crate::Lineage`]'s cut): parted off the cut, a lineage defect.
    /// A record parted on the cut is consumed, a meeting between two
    /// bodies no one body's records state.
    Parted {
        /// The record's index in the input's list.
        record: u32,
    },
    /// Whether input record `record`'s touch is on `cells`, a pair
    /// drawn from a divided cell's images, could not be read: the
    /// census's confirm pass escalated, or has no lane for the pair; or,
    /// for two minted edges, the one reading of the pair names no one
    /// point or run as all of their meeting (they meet at two or more
    /// points, or at one beside a run they share, or the reading did not
    /// settle that what it found is all of it).
    Unread {
        /// The record's index in the input's list.
        record: u32,
        /// The pair of images.
        cells: [Cell; 2],
    },
    /// What the op made of `cell`, a face input record `record` names,
    /// could not be read: whether a cut runs inside the face or along its
    /// boundary turns on whether the cut's edge and another edge between
    /// the same two points run one path, and the census's reading of that
    /// pair escalated or did not settle. The boolean raises it, whose cuts
    /// mint such edges.
    DivisionUnread {
        /// The record's index in the input's list.
        record: u32,
        /// The face, in the keys of the record's own body.
        cell: Cell,
    },
    /// Input record `record`'s two cells do not meet where the op put
    /// them, nor on a cell the op removed, and the op moved neither
    /// whole: a touch the op's lineage says is still there, and the
    /// result says is not. The carry raises it for a record that lands
    /// on no pair of its images nor of its removed members, every pair
    /// read definitely; the boolean's
    /// output stage for a carried vertex pair whose two points it reads
    /// apart.
    Stale {
        /// The record's index in the input's list.
        record: u32,
    },
    /// Two cells the op minted, one on each of input record `record`'s
    /// two cells, meet at a point, and the op cannot back the meeting
    /// (`[topology.records]`): only a cut that made both, or an op that decides the
    /// meeting at its door, can.
    MintedMeeting {
        /// The record's index in the input's list.
        record: u32,
        /// The two minted cells.
        cells: [Cell; 2],
    },
}

impl CarryRefusal {
    /// **What the refused touch does**, as a door that carried it says
    /// it of "a touch its operand records": the predicate of that
    /// sentence, naming no key.
    #[must_use]
    pub const fn of_the_touch(&self) -> &'static str {
        match self {
            Self::Unmapped { .. } => "lies on geometry it lost without removing it",
            Self::Pair { .. } => "lands only on cells that are one or adjacent",
            Self::Parted { .. } => "lands on two bodies, parted off the cut: a lineage defect",
            Self::Unread { .. } => "could not be read where it divided the touch",
            Self::DivisionUnread { .. } => "lies on a face it cut, along a line it could not read",
            Self::Stale { .. } => "no longer touches where it put the touch",
            Self::MintedMeeting { .. } => "meets where it minted cells it cannot back",
        }
    }

    /// The refusal as a door that carried the record states it, with
    /// its recourse.
    ///
    /// # Errors
    ///
    /// The formatter's.
    pub fn write_at_a_door(&self, f: &mut impl core::fmt::Write) -> core::fmt::Result {
        write!(
            f,
            "a touch its operand records {}. {}",
            self.of_the_touch(),
            geom_core::Recourse(Self::RECOURSE)
        )
    }

    /// What follows a carried record's refusal at any door.
    pub const RECOURSE: &'static str = "move the touch, or this operation's geometry off it";

    /// The refused record's index.
    pub(crate) fn record(self) -> u32 {
        match self {
            Self::Unmapped { record, .. }
            | Self::Pair { record, .. }
            | Self::Parted { record }
            | Self::Unread { record, .. }
            | Self::DivisionUnread { record, .. }
            | Self::Stale { record }
            | Self::MintedMeeting { record, .. } => record,
        }
    }

    /// The refusal with the input cell `label` named `named`: a carry
    /// that keyed a record's cell apart by a label names it as it is.
    pub(crate) fn relabelled(mut self, label: Cell, named: Cell) -> Self {
        let name = |c: &mut Cell| {
            if *c == label {
                *c = named;
            }
        };
        match &mut self {
            Self::Unmapped { cell, .. } | Self::DivisionUnread { cell, .. } => name(cell),
            Self::Unread { cells, .. } | Self::MintedMeeting { cells, .. } => {
                cells.iter_mut().for_each(name);
            }
            Self::Pair { .. } | Self::Parted { .. } | Self::Stale { .. } => {}
        }
        self
    }

    /// The refusal with its record index `index`.
    pub(crate) fn renumbered(mut self, index: u32) -> Self {
        match &mut self {
            Self::Unmapped { record, .. }
            | Self::Pair { record, .. }
            | Self::Parted { record }
            | Self::Unread { record, .. }
            | Self::DivisionUnread { record, .. }
            | Self::Stale { record }
            | Self::MintedMeeting { record, .. } => *record = index,
        }
        self
    }
}

/// The pair as a sentence names it.
impl core::fmt::Display for ContactPairError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OneCell(cell) => write!(f, "both cells are {cell}"),
            Self::Incident([a, b]) => write!(f, "{a} bounds {b}"),
        }
    }
}

impl core::fmt::Display for CarryRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unmapped { record, cell } => write!(
                f,
                "record {record}'s cell {cell} has no image the result holds, and the op \
                 states no removal of it"
            ),
            Self::Pair { record, error } => write!(
                f,
                "every pair of record {record}'s images is structure, not a touch ({error})"
            ),
            Self::Parted { record } => write!(
                f,
                "the op parted record {record}'s two cells into different bodies off its cut, \
                 a lineage defect"
            ),
            Self::Unread { record, cells } => write!(
                f,
                "whether record {record}'s touch is on {cells} could not be read",
                cells = geom_core::prose::List(cells)
            ),
            Self::DivisionUnread { record, cell } => write!(
                f,
                "whether the cut through record {record}'s cell {cell} runs inside it or \
                 along its boundary could not be read"
            ),
            Self::Stale { record } => write!(
                f,
                "record {record}'s cells do not meet where the op put them nor on a cell \
                 the op removed, and the op moved neither whole"
            ),
            Self::MintedMeeting { record, cells } => write!(
                f,
                "two cells the op minted on record {record}'s cells meet at a point, \
                 {cells}, and the op cannot back the meeting",
                cells = geom_core::prose::List(cells)
            ),
        }
    }
}

/// **A record's kind, read from its cells' dimensions**: the six pairs
/// a body's cells can make, each in canonical order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactKind {
    /// Two vertices at one point.
    VertexVertex(VertexKey, VertexKey),
    /// A vertex on an edge's interior.
    VertexEdge(VertexKey, EdgeKey),
    /// A vertex on a face's interior.
    VertexFace(VertexKey, FaceKey),
    /// Two edges whose interiors cross or overlap.
    EdgeEdge(EdgeKey, EdgeKey),
    /// An edge whose interior meets a face's.
    EdgeFace(EdgeKey, FaceKey),
    /// Two faces whose interiors meet.
    FaceFace(FaceKey, FaceKey),
}

impl Contact {
    /// The record of `x` and `y`, cells of `body`.
    ///
    /// # Errors
    ///
    /// [`ContactPairError::OneCell`] where the two are one, and
    /// [`ContactPairError::Incident`] where one bounds the other in
    /// `body`. A cell `body` does not hold bounds nothing: whether the
    /// record is live is the census's question, not this one.
    pub fn new<T: Real>(body: &Body<T>, x: Cell, y: Cell) -> Result<Self, ContactPairError> {
        let contact = Self::of(x, y)?;
        if crate::cell::incident(body, contact.cells) {
            return Err(ContactPairError::Incident(contact.cells));
        }
        Ok(contact)
    }

    /// The pair `x`, `y` in canonical order, refusing only one cell: for
    /// a map that keeps incidence (a graft into another arena) and for
    /// the producer that has already read it.
    pub(crate) fn of(x: Cell, y: Cell) -> Result<Self, ContactPairError> {
        match x.cmp(&y) {
            core::cmp::Ordering::Less => Ok(Self { cells: [x, y] }),
            core::cmp::Ordering::Greater => Ok(Self { cells: [y, x] }),
            core::cmp::Ordering::Equal => Err(ContactPairError::OneCell(x)),
        }
    }

    /// The two cells, in canonical order.
    #[must_use]
    pub const fn cells(self) -> [Cell; 2] {
        self.cells
    }

    /// The record's kind.
    #[must_use]
    pub fn kind(self) -> ContactKind {
        match self.cells {
            [Cell::Vertex(a), Cell::Vertex(b)] => ContactKind::VertexVertex(a, b),
            [Cell::Vertex(v), Cell::Edge(e)] => ContactKind::VertexEdge(v, e),
            [Cell::Vertex(v), Cell::Face(f)] => ContactKind::VertexFace(v, f),
            [Cell::Edge(a), Cell::Edge(b)] => ContactKind::EdgeEdge(a, b),
            [Cell::Edge(e), Cell::Face(f)] => ContactKind::EdgeFace(e, f),
            [Cell::Face(a), Cell::Face(b)] => ContactKind::FaceFace(a, b),
            [Cell::Edge(_) | Cell::Face(_), Cell::Vertex(_)] | [Cell::Face(_), Cell::Edge(_)] => {
                unreachable!("a contact's cells are in canonical order")
            }
        }
    }

    /// Where this record's kind stands in the order `OperandRecords`
    /// states ([`file_by_kind`]).
    pub(crate) fn carry_order(self) -> u8 {
        match self.kind() {
            ContactKind::VertexVertex(..) => 0,
            ContactKind::VertexFace(..) => 1,
            ContactKind::VertexEdge(..) => 2,
            ContactKind::EdgeEdge(..) => 3,
            ContactKind::EdgeFace(..) => 4,
            ContactKind::FaceFace(..) => 5,
        }
    }
}

/// Files `row` into `list`, kept in [`Contact::carry_order`], after the
/// rows of its kind.
pub(crate) fn file_by_kind<R>(list: &mut Vec<R>, row: R, contact: impl Fn(&R) -> Contact) {
    let order = contact(&row).carry_order();
    let at = list.partition_point(|r| contact(r).carry_order() <= order);
    list.insert(at, row);
}

impl ContactKind {
    /// **This record read stale**, as the census names it
    /// ([`crate::StaleDeclaration`]).
    #[must_use]
    pub const fn stale(self) -> crate::StaleDeclaration {
        use crate::StaleDeclaration as Stale;
        match self {
            Self::VertexVertex(a, b) => Stale::VertexVertex { a, b },
            Self::VertexEdge(vertex, edge) => Stale::VertexOnEdge { vertex, edge },
            Self::VertexFace(vertex, face) => Stale::VertexOnFace { vertex, face },
            Self::EdgeEdge(a, b) => Stale::EdgeEdge { a, b },
            Self::EdgeFace(edge, face) => Stale::EdgeFace { edge, face },
            Self::FaceFace(face_a, face_b) => Stale::Patch { face_a, face_b },
        }
    }
}

/// `cell`, or where it is a conventional vertex, its closed edge: a
/// record at that point is a record on the edge's interior.
pub(crate) fn conventional_edge<T: Real>(body: &Body<T>, cell: Cell) -> Cell {
    match cell {
        Cell::Vertex(v) if crate::cell::is_conventional_vertex(body, v) => body
            .get_vertex(v)
            .and_then(|d| d.emanating)
            .and_then(|h| body.get_half_edge(h))
            .map_or(cell, |h| Cell::Edge(h.edge)),
        _ => cell,
    }
}

/// A body that an op cut in, with the members it cut off that are read there.
type CutIn<'b, T> = (&'b Body<T>, Vec<Cell>);

/// **A body's contact records** (`[topology.records]`): one list, deterministic in
/// discovery order and deduplicated, each record citing the decisions
/// that back it. A record's index in [`Self::rows`] is what a
/// [`Backing::Carried`] names.
///
/// `PartialEq` is load-bearing, not a convenience: D9's bit-identical
/// replay promises that a rerun reproduces the RECORDS bit-identically
/// (C4's replay clause), and a replay row that can only compare naming
/// is checking a shadow of that promise. Comparing records compares
/// arena keys, which is exactly right here — replay reruns the same
/// pipeline on the same input, so key identity is part of what
/// determinism means.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContactRecords {
    rows: Vec<Cited<Contact>>,
}

impl ContactRecords {
    /// Every record, in list order.
    #[must_use]
    pub fn rows(&self) -> &[Cited<Contact>] {
        &self.rows
    }

    /// The number of records.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether there is no record.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Adds `record`, or where a record of the same pair is already
    /// here, adds `record`'s citations to it.
    pub(crate) fn push(&mut self, record: Cited<Contact>) {
        match self.rows.iter_mut().find(|r| r.record == record.record) {
            Some(r) => r.cites = r.cites.union(&record.cites),
            None => self.rows.push(record),
        }
    }

    /// Every record as the cell pair it names, in list order.
    pub fn cell_pairs(&self) -> impl Iterator<Item = (Cell, Cell)> + '_ {
        self.rows.iter().map(|c| {
            let [x, y] = c.cells();
            (x, y)
        })
    }

    /// Every record's kind, in list order.
    pub fn kinds(&self) -> impl Iterator<Item = ContactKind> + '_ {
        self.rows.iter().map(|c| c.kind())
    }

    /// Every vertex–vertex record's two vertices, in list order.
    pub fn vertex_vertex(&self) -> impl Iterator<Item = (VertexKey, VertexKey)> + '_ {
        self.kinds().filter_map(|k| match k {
            ContactKind::VertexVertex(a, b) => Some((a, b)),
            _ => None,
        })
    }

    /// Every vertex–edge record's vertex and edge, in list order.
    pub fn vertex_edge(&self) -> impl Iterator<Item = (VertexKey, EdgeKey)> + '_ {
        self.kinds().filter_map(|k| match k {
            ContactKind::VertexEdge(v, e) => Some((v, e)),
            _ => None,
        })
    }

    /// Every vertex–face record's vertex and face, in list order.
    pub fn vertex_face(&self) -> impl Iterator<Item = (VertexKey, FaceKey)> + '_ {
        self.kinds().filter_map(|k| match k {
            ContactKind::VertexFace(v, f) => Some((v, f)),
            _ => None,
        })
    }

    /// Every edge–edge record's two edges, in list order.
    pub fn edge_edge(&self) -> impl Iterator<Item = (EdgeKey, EdgeKey)> + '_ {
        self.kinds().filter_map(|k| match k {
            ContactKind::EdgeEdge(a, b) => Some((a, b)),
            _ => None,
        })
    }

    /// Every edge–face record's edge and face, in list order.
    pub fn edge_face(&self) -> impl Iterator<Item = (EdgeKey, FaceKey)> + '_ {
        self.kinds().filter_map(|k| match k {
            ContactKind::EdgeFace(e, f) => Some((e, f)),
            _ => None,
        })
    }

    /// Every face–face record's two faces, in list order.
    pub fn face_face(&self) -> impl Iterator<Item = (FaceKey, FaceKey)> + '_ {
        self.kinds().filter_map(|k| match k {
            ContactKind::FaceFace(a, b) => Some((a, b)),
            _ => None,
        })
    }

    /// Every record's citations, in list order.
    pub fn cites(&self) -> impl Iterator<Item = &Cites> + '_ {
        self.rows.iter().map(|c| &c.cites)
    }

    /// Every row of the producing op's own list some record cites
    /// ([`Backing::Decided`]), ascending and once each.
    #[must_use]
    pub fn decided(&self) -> Vec<u32> {
        let mut used: Vec<u32> = self
            .cites()
            .flat_map(Cites::iter)
            .filter_map(|b| match b {
                Backing::Decided(k) => Some(k),
                Backing::Carried { .. } => None,
            })
            .collect();
        used.sort_unstable();
        used.dedup();
        used
    }

    /// **The last row a record cites past `rows`**: the greatest
    /// [`Backing::Decided`]`(k)` with `k >= rows`, where the door that
    /// holds these records returns `rows` rows beside them; `None` where
    /// every citation names one of them. A citation names a row its
    /// door returns, or nothing a reader can resolve.
    #[must_use]
    pub fn cites_past(&self, rows: usize) -> Option<u32> {
        self.decided()
            .last()
            .copied()
            .filter(|&k| usize::try_from(k).map_or(true, |k| k >= rows))
    }

    /// These records with every [`Backing::Decided`] citation renumbered
    /// through `row`, the citation dropped where `row` answers `None`;
    /// carried citations stay.
    ///
    /// # Errors
    ///
    /// The index in [`Self::rows`] of the first record whose citations
    /// all dropped.
    pub fn renumbered(mut self, row: impl Fn(u32) -> Option<u32>) -> Result<Self, usize> {
        for (k, c) in self.rows.iter_mut().enumerate() {
            c.cites = c
                .cites
                .try_map(|b| {
                    Ok::<_, core::convert::Infallible>(match b {
                        Backing::Decided(i) => row(i).map(Backing::Decided),
                        carried @ Backing::Carried { .. } => Some(carried),
                    })
                })
                .unwrap_or_else(|never| match never {})
                .ok_or(k)?;
        }
        Ok(self)
    }

    /// The index in [`Self::rows`] of the record of `x` and `y`, in
    /// either order: what a record carried from this list cites
    /// ([`Backing::Carried`]).
    #[must_use]
    pub fn position(&self, (x, y): (Cell, Cell)) -> Option<u32> {
        let pair = Contact::of(x, y).ok()?;
        self.rows.iter().position(|c| c.record == pair).map(index)
    }

    /// **These records, record `k` citing `cites[k]`** in place of what
    /// it cited: the same pairs in the same order, as a holder that
    /// names each record's backing in its own terms reads them. `None`
    /// where `cites` is not one entry per record.
    #[must_use]
    pub fn citing(&self, cites: &[Cites]) -> Option<Self> {
        (cites.len() == self.rows.len()).then(|| Self {
            rows: self
                .rows
                .iter()
                .zip(cites)
                .map(|(c, cites)| Cited::new(c.record, cites.clone()))
                .collect(),
        })
    }

    /// These records as an op's that carries them from its input
    /// `input` unchanged: each cell kept, each record citing this list's
    /// record ([`Backing::Carried`]) in place of what it cited here.
    #[must_use]
    pub fn carried_from(&self, input: u32) -> Self {
        let rows = self
            .rows
            .iter()
            .enumerate()
            .map(|(k, c)| {
                let record = index(k);
                Cited::new(c.record, Cites::one(Backing::Carried { input, record }))
            })
            .collect();
        Self { rows }
    }

    /// **The one carry** (`[topology.records]`): these records as an op's that made
    /// `result` from its input `input`, through `lineage`, what the op
    /// made of each input cell. Each record citing this list's record
    /// ([`Backing::Carried`]) lands as [`landings`] places it: on its
    /// cells' images by lineage, unread, where the op held both cells
    /// whole (a touch restated on a cell that a join or a merge grew is
    /// read, and lands on the cells that own it), and otherwise on every
    /// pair drawn from its two cells' images whose interiors meet, read by
    /// the census's own record confirm at `band` through `region` (the chart-region
    /// door the census's doors take, [`crate::RegionLane`]; without it a
    /// face–face pair is unread). Nothing else of the result is
    /// searched.
    ///
    /// A conventional vertex has no identity of its own, so an image
    /// landing on one is its closed edge. Two records landing on one
    /// pair are one record citing both.
    ///
    /// A record that lands on no pair, every pair read definitely, is
    /// read against the cells a division names removed, for the touch's
    /// presence whatever its class, and is **consumed** where the touch
    /// is found on them, where the op removed one of its cells whole, or
    /// where the op moved one of them whole; so too a vertex–vertex
    /// record whose two vertices the op made one, and, for an op that
    /// glues cells, one an image of whose one cell is an image of the
    /// other (`[topology.records]`'s strict record-drop rule, structure needing no
    /// record). It is never dropped because no witness
    /// turned up: a removal elsewhere on its cells does not consume it,
    /// and otherwise it refuses. This door has no body holding removed
    /// members, so a division that names one refuses `Unread`
    /// ([`Self::carried_through_removing`] reads them).
    ///
    /// # Errors
    ///
    /// [`CarryRefusal::Unmapped`] for a cell the lineage does not cover;
    /// [`CarryRefusal::Unread`] for a pair drawn from a divided cell
    /// that the confirm cannot read; [`CarryRefusal::MintedMeeting`] for
    /// two cells the op minted on the record's two cells meeting at a
    /// point it cannot back;
    /// [`CarryRefusal::Stale`] for a record that lands nowhere, neither
    /// on a removed member nor on a cell removed whole, and
    /// [`CarryRefusal::Pair`] for one whose
    /// every pair of images is one cell or incident.
    pub fn carried_through<T: crate::props::AtRestPolicy>(
        &self,
        input: u32,
        lineage: &crate::Lineage,
        result: &Body<T>,
        band: geom_core::Band,
        region: Option<T::RegionLane>,
    ) -> Result<Self, CarryRefusal> {
        let [out] =
            <[Self; 1]>::try_from(self.carried_onto(input, lineage, &[result], band, region)?)
                .unwrap_or_else(|_| unreachable!("one side carries one list"));
        Ok(out)
    }

    /// The records at `kept`, their places among these, carried onto `result`
    /// as [`Self::carried_through`] carries them, each cited and refused by
    /// its place here. An op leaves out a touch that its gate reads again
    /// ([`crate::Made`]).
    ///
    /// # Errors
    ///
    /// As [`Self::carried_through`].
    ///
    /// # Panics
    ///
    /// Where `kept` names a place past the last record.
    pub fn carried_through_only<T: crate::props::AtRestPolicy>(
        &self,
        kept: &[usize],
        input: u32,
        lineage: &crate::Lineage,
        result: &Body<T>,
        band: geom_core::Band,
        region: Option<T::RegionLane>,
    ) -> Result<Self, CarryRefusal> {
        let place = |k: u32| index(kept[k as usize]);
        let some: Self = kept.iter().map(|&k| self.rows[k].clone()).collect();
        let carried = some
            .carried_through(input, lineage, result, band, region)
            .map_err(|refusal| {
                let at = place(refusal.record());
                refusal.renumbered(at)
            })?;
        Ok(carried
            .recited(|backing| {
                vec![match backing {
                    Backing::Carried { input, record } => Backing::Carried {
                        input,
                        record: place(record),
                    },
                    decided @ Backing::Decided(_) => decided,
                }]
            })
            .unwrap_or_else(|k| unreachable!("record {k} cites a record, renumbered")))
    }

    /// These records carried onto `result` as [`Self::carried_through`]
    /// carries them, the members each division names removed being
    /// cells of `removed`: the op's input, or a body the op cut it in, each
    /// with the members that are read there. An op can cut in several, and a
    /// cell can keep its key through one cut and be cut in the next, so the
    /// op says which body holds a member as it was removed. There each
    /// record's two cells are read as themselves, a divided one with its
    /// pieces and members too.
    ///
    /// Answered with the pieces in `result` that a record's touch was left
    /// unread on, because a member that the op removed holds it. Each is a piece
    /// of a cell that the op cut, so what touches it is the op's to decide, and
    /// the op has its gate read it ([`crate::Lineage::with_grown`]). A cell that
    /// the op did not change is never among them: it keeps its record, or the
    /// carry refuses.
    ///
    /// For a caller whose gate reads what the op made
    /// ([`crate::AtRestPolicy::finish_made`]), and that alone.
    ///
    /// # Errors
    ///
    /// As [`Self::carried_through`].
    pub fn carried_through_removing<T: crate::props::AtRestPolicy>(
        &self,
        input: u32,
        lineage: &crate::Lineage,
        result: &Body<T>,
        removed: &[CutIn<'_, T>],
        band: geom_core::Band,
        region: Option<T::RegionLane>,
    ) -> Result<(Self, Vec<Cell>), CarryRefusal> {
        let removed = self.removed_in(lineage, removed);
        let (out, unread) =
            self.placed(input, lineage, (&[result], Some(&removed)), (band, region))?;
        let [out] = <[Self; 1]>::try_from(out)
            .unwrap_or_else(|_| unreachable!("one side carries one list"));
        Ok((out, unread))
    }

    /// **The records whose touch rests on what an op cut off, as the op left
    /// the other cell**: for each of `cut_off`, members that `lineage` names
    /// removed, each record of the cell it was a part of whose other cell
    /// touches the member still in `result`. `removed` holds the members, as in
    /// [`Self::carried_through_removing`].
    ///
    /// The carry's own reading of a member ([`Self::carried_through_removing`])
    /// asks what the touch was; this asks what is left of it after the whole
    /// op, which can have taken the other cell away from the member too.
    ///
    /// Answered with each record's place in this list and the member. A pair that
    /// does not read is not among them: the caller, which knows what it put
    /// where the member was, answers for the solids beside that as a whole.
    #[must_use]
    pub fn resting_on<T: crate::props::AtRestPolicy>(
        &self,
        lineage: &crate::Lineage,
        result: &Body<T>,
        (cut_off, removed): (&[Cell], &[CutIn<'_, T>]),
        band: geom_core::Band,
        region: Option<T::RegionLane>,
    ) -> Vec<(u32, Cell)> {
        let part_of = |member: Cell, cell: Cell| {
            let fate = lineage.fate(cell);
            fate.division().is_some_and(|d| d.removed.contains(&member))
        };
        // Each record with a member of one of its cells, and its other cell.
        let mut asked: Vec<(usize, Cell, Cell)> = Vec::new();
        for (k, row) in self.rows.iter().enumerate() {
            let [x, y] = row.cells();
            for (cell, other) in [(x, y), (y, x)] {
                let of = cut_off.iter().filter(|&&m| part_of(m, cell));
                asked.extend(of.map(|&m| (k, m, other)));
            }
        }
        if asked.is_empty() {
            return Vec::new();
        }
        // The result, with each body that holds one of `cut_off` beside it.
        let mut both = result.clone();
        let mut there: BTreeMap<Cell, Cell> = BTreeMap::new();
        for (body, members) in removed {
            let held: Vec<Cell> = (cut_off.iter().copied())
                .filter(|m| members.contains(m))
                .collect();
            if held.is_empty() {
                continue;
            }
            let Ok(keys) = crate::graft_disjoint_all_keyed(&mut both, body) else {
                continue;
            };
            for member in held {
                let at = match member {
                    Cell::Face(f) => keys.face(f).map(Cell::Face),
                    Cell::Edge(e) => keys.edge(e).map(Cell::Edge),
                    Cell::Vertex(v) => keys.vertex(v).map(Cell::Vertex),
                };
                there.extend(at.map(|at| (member, at)));
            }
        }
        let left = |cell: Cell| -> Vec<Cell> {
            let mut left = lineage.images(cell);
            left.retain(|c| c.held_by(result));
            left
        };
        let faces_of = |&(_, member, other): &(usize, Cell, Cell)| {
            let at = there.get(&member).copied();
            left(other)
                .into_iter()
                .filter_map(move |other| match (at, other) {
                    (Some(Cell::Face(a)), Cell::Face(b)) => Some([(a, b), (b, a)]),
                    _ => None,
                })
        };
        let beside = asked.iter().flat_map(faces_of).flatten().collect();
        let confirm = crate::census::RecordConfirm::of(&both, band, region);
        let rests = |&(_, member, other): &(usize, Cell, Cell)| {
            let at = there.get(&member);
            at.is_some_and(|&at| {
                let touch = touch_of(&confirm, at, left(other), &beside);
                matches!(touch, Ok(RowTouch::On))
            })
        };
        let asked = asked.into_iter().filter(rests);
        asked.map(|(k, member, _)| (index(k), member)).collect()
    }

    /// Each of `removed` with these records' cells there: a cell that the op
    /// divided is itself, its pieces that the body holds, and its members that
    /// are read there.
    fn removed_in<'b, T: Real>(
        &self,
        lineage: &crate::Lineage,
        removed: &[(&'b Body<T>, Vec<Cell>)],
    ) -> Vec<RemovedIn<'b, T>> {
        let cells_in = |body: &Body<T>, here: &[Cell]| {
            let divided = self
                .rows
                .iter()
                .flat_map(|row| row.record.cells())
                .filter_map(|cell| {
                    let fate = lineage.fate(cell);
                    let division = fate.division()?;
                    let pieces = division.pieces.iter().filter(|p| p.held_by(body));
                    let members = division.removed.iter().filter(|m| here.contains(m));
                    let mut held = vec![cell];
                    for &c in pieces.chain(members) {
                        if !held.contains(&c) {
                            held.push(c);
                        }
                    }
                    Some((cell, held))
                });
            divided.collect()
        };
        removed
            .iter()
            .map(|(body, members)| RemovedIn {
                body,
                members: Some(members.clone()),
                cells: cells_in(body, members),
            })
            .collect()
    }

    /// These records carried onto `sides`, the bodies an op made from
    /// its input `input`, one list per side, as [`Self::carried_through`]
    /// carries them onto one ([`landings`]).
    ///
    /// # Errors
    ///
    /// As [`landings`]; [`CarryRefusal::MintedMeeting`] for a minted
    /// meeting where the lineage is not one cut's.
    pub(crate) fn carried_onto<T: crate::props::AtRestPolicy>(
        &self,
        input: u32,
        lineage: &crate::Lineage,
        sides: &[&Body<T>],
        band: geom_core::Band,
        region: Option<T::RegionLane>,
    ) -> Result<Vec<Self>, CarryRefusal> {
        let (out, _) = self.placed(input, lineage, (sides, None), (band, region))?;
        Ok(out)
    }

    /// [`Self::carried_onto`], and for the door that names what it `removed`,
    /// the members read there and the cells left unread handed back
    /// ([`Self::carried_through_removing`]).
    fn placed<T: crate::props::AtRestPolicy>(
        &self,
        input: u32,
        lineage: &crate::Lineage,
        (sides, removed): (&[&Body<T>], Option<&[RemovedIn<'_, T>]>),
        (band, region): (geom_core::Band, Option<T::RegionLane>),
    ) -> Result<(Vec<Self>, Vec<Cell>), CarryRefusal> {
        let rows: Vec<[Cell; 2]> = self.rows.iter().map(|r| r.cells()).collect();
        let mut confirms = Confirms::new(sides.len());
        confirms.unread = removed.map(|_| Vec::new());
        let removed = removed.unwrap_or_default();
        let landed = landings(
            &rows,
            lineage,
            (sides, removed),
            &mut confirms,
            band,
            region,
        )?;
        let mut out: Vec<Self> = sides.iter().map(|_| Self::default()).collect();
        for landing in landed {
            let record = index(landing.row);
            if landing.held && lineage.on_the_cut().is_none() {
                continue;
            }
            if landing.minted && lineage.on_the_cut().is_none() {
                return Err(CarryRefusal::MintedMeeting {
                    record,
                    cells: landing.pair.cells(),
                });
            }
            out[landing.side].push(Cited::new(
                landing.pair,
                Cites::one(Backing::Carried { input, record }),
            ));
        }
        Ok((out, confirms.unread.unwrap_or_default()))
    }

    /// These records with every citation mapped through `f`, each to
    /// the citations it stands for.
    ///
    /// # Errors
    ///
    /// The index in [`Self::rows`] of the first record whose citations
    /// all mapped to none.
    pub fn recited(self, mut f: impl FnMut(Backing) -> Vec<Backing>) -> Result<Self, usize> {
        self.try_recited(|b| Ok(f(b)), |k| k)
    }

    /// [`Self::recited`] through a map that can refuse.
    ///
    /// # Errors
    ///
    /// The first refusal of `f`, or `uncited` of the index in
    /// [`Self::rows`] of the first record whose citations all mapped to
    /// none.
    pub fn try_recited<E>(
        mut self,
        f: impl FnMut(Backing) -> Result<Vec<Backing>, E>,
        uncited: impl FnOnce(usize) -> E,
    ) -> Result<Self, E> {
        let mut f = f;
        for (k, c) in self.rows.iter_mut().enumerate() {
            match c.cites.try_map(&mut f)? {
                Some(cites) => c.cites = cites,
                None => return Err(uncited(k)),
            }
        }
        Ok(self)
    }

    /// The same records with every cell re-keyed through `key` into
    /// `body`'s arena (a graft), each pair built as [`Contact::new`]
    /// builds it there and pushed with [`Self::push`]'s merge, so two
    /// records re-keyed onto one pair are one record citing both. Each
    /// keeps its own citations: a graft moves a record, it does not carry
    /// it into an op.
    ///
    /// # Errors
    ///
    /// [`CarryRefusal::Unmapped`] for the first cell `key` has no image
    /// of the same kind for, and [`CarryRefusal::Pair`] for the first
    /// pair whose images are one cell or incident in `body`.
    pub fn rekeyed<T: Real>(
        &self,
        body: &Body<T>,
        key: impl Fn(Cell) -> Option<Cell>,
    ) -> Result<Self, CarryRefusal> {
        let mut out = Self::default();
        for (k, c) in self.rows.iter().enumerate() {
            let record = index(k);
            let image = |c: Cell| match key(c) {
                Some(i) if core::mem::discriminant(&i) == core::mem::discriminant(&c) => Ok(i),
                _ => Err(CarryRefusal::Unmapped { record, cell: c }),
            };
            let [x, y] = c.cells();
            let pair = Contact::new(body, image(x)?, image(y)?)
                .map_err(|error| CarryRefusal::Pair { record, error })?;
            out.push(Cited::new(pair, c.cites.clone()));
        }
        Ok(out)
    }
}

/// **One record's landing** ([`landings`]): the pair of its two cells'
/// images on side `side` whose interiors meet.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Landing<T: Real> {
    /// The record's index among the rows carried.
    pub(crate) row: usize,
    /// The side it landed on.
    pub(crate) side: usize,
    /// The image of each of the record's two cells, in the record's
    /// order.
    pub(crate) at: [Cell; 2],
    /// The pair, in canonical order.
    pub(crate) pair: Contact,
    /// Whether the pair is no two images of the record's cells, but the
    /// cells that own its touch by the end rule ([`landings`]): `at` is then
    /// the pair's cells in its own order, on cells no lineage row names.
    pub(crate) owned: bool,
    /// Whether the two are cells the op minted, one on each of the
    /// record's cells, meeting at a point (`[topology.records]`): only a cut that made
    /// both, or an op that decides the meeting at its door, backs one.
    pub(crate) minted: bool,
    /// Whether the two are each on the bound of a face, and the row lands on
    /// those two faces resting on each other, which holds the touch
    /// ([`landings`]).
    pub(crate) held: bool,
    /// For two minted edges of a minted meeting, the meeting as the one
    /// reading of the pair decided it
    /// ([`crate::census::RecordConfirm::edges_meet`]), its margin the one
    /// the boolean's door cites; `None` for every other landing.
    pub(crate) meeting: Option<crate::census::PointMeeting<T>>,
}

/// Whether the pair `at` that touches is of two planar faces, which then rest
/// on each other over an area. Two curved ones may touch along a line or at a
/// point alone.
fn two_planes<T: Real>(body: &Body<T>, at: [Cell; 2]) -> bool {
    at.iter().all(|cell| match *cell {
        Cell::Face(f) => {
            let surface = body.face(f).map(crate::live::FaceView::surface);
            matches!(surface, Some(Ok(crate::Surface::Plane { .. })))
        }
        Cell::Edge(_) | Cell::Vertex(_) => false,
    })
}

/// Whether `cell`, an edge or a vertex, is on the bound of the face `of`.
fn bounds<T: Real>(body: &Body<T>, cell: Cell, of: Cell) -> bool {
    matches!(
        Contact::new(body, cell, of),
        Err(ContactPairError::Incident(_))
    )
}

/// One image a side holds of a record cell ([`landings`]): the cell a
/// record lands on, a conventional vertex read as its closed edge, the
/// image itself, whether the op minted it, and whether it is a point.
#[derive(Clone, Copy)]
struct Held {
    cell: Cell,
    image: Cell,
    minted: bool,
    point: bool,
}

/// Each side's census confirm, and the removed members' body's, each
/// read at most once.
pub(crate) struct Confirms<'b, T: crate::props::AtRestPolicy> {
    sides: Vec<Option<crate::census::RecordConfirm<'b, T>>>,
    removed: Option<crate::census::RecordConfirm<'b, T>>,
    /// The cells of a side that a landing left unread, the touch being settled
    /// by what the op removed ([`landings`]), where the caller is handed them
    /// ([`ContactRecords::carried_through_removing`]). `None` where it is not,
    /// and such a row refuses.
    unread: Option<Vec<Cell>>,
}

impl<'b, T: crate::props::AtRestPolicy> Confirms<'b, T> {
    /// **Which cells of `body`, side `side`, hold the touch of `pair`**, a
    /// pair of images of a record's cells: `pair` itself, unread, where the
    /// op `grew` neither image or the pair is not an edge's with another edge
    /// or a face, and otherwise as the end rule places it
    /// ([`crate::census::RecordConfirm::restated`], beside `faces`). The one
    /// question that [`landings`] and the boolean's vertex groups
    /// (`ops::carry_rows`) both ask.
    ///
    /// # Errors
    ///
    /// As [`crate::census::RecordConfirm::restated`].
    pub(crate) fn restated(
        &mut self,
        (side, body): (usize, &'b Body<T>),
        grew: bool,
        (pair, faces): (Contact, &crate::census::TouchingFaces),
        read: (geom_core::Band, Option<T::RegionLane>),
    ) -> Result<Restated, crate::ValidationError> {
        // Canonical order: a pair with an edge in it and no vertex.
        let on_an_edge = matches!(pair.cells(), [Cell::Edge(_), _]);
        if !(grew && on_an_edge) {
            return Ok(Restated::Stands);
        }
        self.of(side, body, read).restated(pair, faces)
    }

    /// Side `side`'s confirm, `body`'s.
    fn of(
        &mut self,
        side: usize,
        body: &'b Body<T>,
        (band, region): (geom_core::Band, Option<T::RegionLane>),
    ) -> &crate::census::RecordConfirm<'b, T> {
        self.sides[side].get_or_insert_with(|| crate::census::RecordConfirm::of(body, band, region))
    }
}

impl<T: crate::props::AtRestPolicy> Confirms<'_, T> {
    pub(crate) fn new(sides: usize) -> Self {
        Self {
            sides: (0..sides).map(|_| None).collect(),
            removed: None,
            unread: None,
        }
    }
}

/// **The body a carry reads removed members in** ([`crate::Division`]'s
/// `removed`), and each record cell's cells there: every cell the op
/// made of it, kept or removed. A cell `cells` does not list is itself
/// there (the op's input).
pub(crate) struct RemovedIn<'b, T: Real> {
    pub(crate) body: &'b Body<T>,
    /// The removed members read here, or every one the body holds.
    pub(crate) members: Option<Vec<Cell>>,
    pub(crate) cells: BTreeMap<Cell, Vec<Cell>>,
}

impl<T: Real> RemovedIn<'_, T> {
    /// Whether the removed cell `member` is read here.
    fn holds(&self, member: Cell) -> bool {
        match &self.members {
            Some(members) => members.contains(&member),
            None => member.held_by(self.body),
        }
    }

    fn of(&self, cell: Cell) -> Vec<Cell> {
        self.cells.get(&cell).cloned().unwrap_or_else(|| vec![cell])
    }
}

/// What a row's touch read as against a member the op removed
/// ([`RemovedMembers::touched`]).
enum RowTouch {
    /// It lies on the member.
    On,
    /// It does not.
    Off,
    /// The member makes no pair with the row's other cell.
    Unasked,
}

/// The bodies a carry reads removed members in, each with the face pairs that
/// the rows say touch there ([`faces_beside`]).
struct RemovedMembers<'r, 'b, T: Real> {
    bodies: Vec<(&'r RemovedIn<'b, T>, crate::census::TouchingFaces)>,
}

impl<'r, 'b, T: crate::props::AtRestPolicy> RemovedMembers<'r, 'b, T> {
    fn of(rows: &[[Cell; 2]], removed: &'r [RemovedIn<'b, T>]) -> Self {
        let beside = |r: &'r RemovedIn<'b, T>| (r, faces_beside(rows, |c| r.of(c)));
        Self {
            bodies: removed.iter().map(beside).collect(),
        }
    }

    /// Each member that the op removed of either of a row's two `cells`, with
    /// the row's other cell.
    fn named(lineage: &crate::Lineage, cells: [Cell; 2]) -> Vec<(Cell, Cell)> {
        let sides = [(cells[0], cells[1]), (cells[1], cells[0])];
        let of = |(cell, other): (Cell, Cell)| {
            let removed = lineage.fate(cell).division().map(|d| d.removed.clone());
            removed.into_iter().flatten().map(move |m| (m, other))
        };
        sides.into_iter().flat_map(of).collect()
    }

    /// **Whether the touch of row `record` lies on `member`**, a removed cell,
    /// read against every cell there of the row's `other` cell. `held` keeps
    /// the confirm of the body last read in.
    ///
    /// # Errors
    ///
    /// Where none holds the touch, [`CarryRefusal::Unread`] for a member that
    /// no body holds, and for a pair that the confirm cannot read.
    fn touched(
        &self,
        record: usize,
        (member, other): (Cell, Cell),
        held: &mut Option<crate::census::RecordConfirm<'b, T>>,
        (band, region): (geom_core::Band, Option<T::RegionLane>),
    ) -> Result<RowTouch, CarryRefusal> {
        let unread = |cells| CarryRefusal::Unread {
            record: index(record),
            cells,
        };
        let mut bodies = self.bodies.iter();
        let Some((removed, beside)) = bodies.find(|(r, _)| r.holds(member)) else {
            return Err(unread([member, other]));
        };
        if !held
            .as_ref()
            .is_some_and(|c| core::ptr::eq(c.body(), removed.body))
        {
            *held = None;
        }
        let confirm = held
            .get_or_insert_with(|| crate::census::RecordConfirm::of(removed.body, band, region));
        touch_of(confirm, member, removed.of(other), beside).map_err(unread)
    }
}

/// **Whether a touch of `member` with one of `others` is there**, cells of the
/// body that `confirm` reads, `beside` the face pairs that touch in it.
///
/// # Errors
///
/// Where none is, the first pair that the confirm cannot read.
fn touch_of<T: crate::props::AtRestPolicy>(
    confirm: &crate::census::RecordConfirm<'_, T>,
    member: Cell,
    others: Vec<Cell>,
    beside: &crate::census::TouchingFaces,
) -> Result<RowTouch, [Cell; 2]> {
    let body = confirm.body();
    let member = conventional_edge(body, member);
    let mut out = RowTouch::Unasked;
    let mut unsettled = None;
    for o in others {
        let Ok(pair) = Contact::new(body, member, conventional_edge(body, o)) else {
            continue;
        };
        out = RowTouch::Off;
        // The reading body holds the cells as the cut left them, not as the
        // result's sides and senses, so the touch is read for its presence
        // alone.
        let touch = match pair.cells() {
            [Cell::Face(a), Cell::Face(b)] => confirm.faces_touch(a, b),
            _ => confirm.meets(pair, beside),
        };
        match touch {
            Ok(true) => return Ok(RowTouch::On),
            Ok(false) => {}
            Err(_) => unsettled = unsettled.or(Some(pair.cells())),
        }
    }
    unsettled.map_or(Ok(out), Err)
}

/// **A division's minted cells as one reads them**: each read through
/// `read`, those that read as one of the pieces dropped. A minted cell
/// a piece's image also names is that piece, not a cell between the
/// pieces: a chord the output stage's merge took into the fragment it
/// divides, a vertex a join took into the piece's edge. The boolean's
/// two readers of minted cells as the cells between the pieces read
/// through it: `ops::fate_of` states its divisions through it read as
/// they stand, and [`landings`] reads them through it read through the
/// joins. Readers that take a division's cells as a set read `minted`
/// as stated: [`crate::Fate::images`] names every cell a fate names, a
/// piece the same whether stated once or twice, and
/// [`crate::Lineage::with_division`] unions two divisions' rows.
pub(crate) fn minted_read(
    division: &crate::lineage::Division,
    read: impl Fn(Cell) -> Cell,
) -> Vec<Cell> {
    let pieces: Vec<Cell> = division.pieces.iter().map(|&p| read(p)).collect();
    division
        .minted
        .iter()
        .map(|&m| read(m))
        .filter(|m| !pieces.contains(m))
        .collect()
}

/// **The face pairs of a body that `rows` say touch**, `cells` giving the
/// body's cells of a record cell: what each edge–face row is confirmed
/// beside ([`crate::census::RecordConfirm::meets`]), since a rim that ends
/// a tangent line's touch is read off the line its wall and the face touch
/// along.
///
/// A row says it of every two faces among its cells, a row of an edge that
/// the op merged into a face included (a wall's seam). Whether that row was
/// a touch along the edge or at a point need not be told apart: its point is
/// inside both faces now, and two faces that touch there are tangent.
fn faces_beside(
    rows: &[[Cell; 2]],
    cells: impl Fn(Cell) -> Vec<Cell>,
) -> crate::census::TouchingFaces {
    let faces = |c: Cell| {
        cells(c).into_iter().filter_map(|c| match c {
            Cell::Face(f) => Some(f),
            Cell::Vertex(_) | Cell::Edge(_) => None,
        })
    };
    rows.iter()
        .flat_map(|&[a, b]| faces(a).flat_map(move |a| faces(b).map(move |b| (a, b))))
        .flat_map(|(a, b)| [(a, b), (b, a)])
        .collect()
}

/// **The one carry's placement** (`[topology.records]`): each of `rows`, a record's two
/// input cells, put on the pairs drawn from its cells' images under
/// `lineage` that a side holds. Where the lineage held both cells
/// whole, and every image holds its cell's geometry where the op
/// handed its input's over ([`crate::Lineage::from_source`]), every such
/// pair that is not structure is a landing, unread but for a restated
/// touch (below): each image is on its cell's carrier and holds its old
/// interior, and the record was read where it was minted. Otherwise the pairs are the ones whose
/// interiors meet, read by the census's own record confirm at `band`
/// through `region`: two minted edges by its one reading of the pair
/// ([`crate::census::RecordConfirm::edges_meet`]), which says whether
/// they meet nowhere, along a run, or at one point, the last a minted
/// meeting ([`Landing::minted`]); every other pair by its confirm of a
/// record of it. The sides hold disjoint keys. A conventional vertex
/// reads as its closed edge.
///
/// **A touch restated on a cell that the op grew** (a join's edge, a merge's
/// face, [`crate::Lineage::grew`]) is the one kind a lineage does not place:
/// the point it was read at is inside the image, but which cell of the
/// image's closure owns the touch is the end rule's
/// (`crates/geom-brep/README.md` C5), and the image's end can be within ε of
/// the other cell all the way from it. An edge's own touch is no exception:
/// both ends of a short edge can be so, which leaves the touch the edge's,
/// until a join takes one of them away. So such a pair with an edge in it, of
/// two edges or an edge and a face, is read ([`Confirms::restated`]):
///
/// - Where its record is stale and other cells hold the touch, the row lands
///   on those ([`Landing::owned`]).
/// - Where an end owns the touch and no cell is confirmed to hold it, the
///   pair is no landing.
/// - Where its record stands, or nothing read says otherwise, a row whose
///   cells were held whole lands as the lineage puts it, and the gate, which
///   reads every record beside the others, answers for it.
///
/// Each pair is read beside the face pairs that `rows` say touch in the
/// same body ([`faces_beside`]), since an edge that ends a line touch is
/// read off the line its own face and the other touch along.
///
/// **Where a piece rests over an area of a face, that rest holds the piece's
/// bound too**: a cell on the bound that meets the face has the piece's own
/// part of it beside it, so the one touch is on record by the two faces, as it
/// is in a body whose touches are read afresh. A cell that the op minted there
/// takes no second record of it. Two faces that touch along a line or at a
/// point alone hold nothing of the piece's bound but there, and a minted cell
/// beside such a touch keeps its record.
///
/// **Where the caller's gate reads what the op made** (it is handed the cells
/// left unread, [`ContactRecords::carried_through_removing`]), a cell that the
/// op minted is new, and what it does to another solid is the gate's to decide.
/// So a pair with one, of two solids, asks this carry only whether the touch
/// went there: one that does not read is no lost touch where the row landed
/// elsewhere, and two of them that meet at a point land nothing. The gate
/// records each, or says that it did not read it.
///
/// A row that lands nowhere, every pair read definitely, is **consumed**
/// where:
///
/// - its touch is found on a member its cells' divisions name removed,
///   even where a pair of kept cells does not read, if the caller is handed
///   those cells to read ([`ContactRecords::carried_through_removing`]),
///   each member against every cell `removed` holds of the other record
///   cell, in `removed`'s body, read for the touch's presence whatever
///   class the census would give it there
///   ([`crate::census::RecordConfirm::faces_touch`]): a reading that rules
///   the touch out before reading where it is refuses `Unread`;
/// - the lineage removed one of its cells whole;
/// - a cell held whole has an image that does not hold
///   its geometry (the touch went with what the op moved; a moved piece
///   of a division consumes nothing);
/// - its two vertices became one vertex (`[topology.records]`'s strict record-drop rule);
/// - for an op that glues cells ([`crate::Lineage::glued`]), every pair
///   of its images is structure, or an image of one record cell is
///   itself an image of the other (the record's edge, now the section
///   the cut ran along it, or the one edge a glue made of two that
///   overlapped: structure needs no record); an image merely incident
///   to the other's consumes nothing.
///
/// A row whose two cells' images are held by different sides only is
/// consumed where each cell reaches the cut by a decision the op made:
/// an image of it holds a vertex of the op's ON set
/// ([`crate::Lineage::on_the_cut`]), so the touch is a meeting between
/// two bodies across the cut, which no body's records state
/// (`crates/topo/README.md`, the carry).
///
/// # Errors
///
/// [`CarryRefusal::Unread`] for a pair the confirm cannot read, a
/// restated touch that an end owns with no cell read to hold it, two
/// minted edges whose meeting names no one point among them, and for
/// a removed member with no `removed` body to read it in; for a
/// row that lands nowhere and is not consumed, [`CarryRefusal::Stale`]
/// where some pair was read, [`CarryRefusal::Pair`] where every pair is
/// one cell or incident, [`CarryRefusal::Parted`] where its two cells'
/// images are held by different sides only and a cell does not reach
/// the cut (a lineage defect), and
/// [`CarryRefusal::Unmapped`] for a cell with no image held anywhere.
pub(crate) fn landings<'b, T: crate::props::AtRestPolicy>(
    rows: &[[Cell; 2]],
    lineage: &crate::Lineage,
    (sides, removed): (&[&'b Body<T>], &[RemovedIn<'b, T>]),
    confirms: &mut Confirms<'b, T>,
    band: geom_core::Band,
    region: Option<T::RegionLane>,
) -> Result<Vec<Landing<T>>, CarryRefusal> {
    let mut out: Vec<Landing<T>> = Vec::new();
    // The face pairs the rows say touch in each side, and in the body the
    // removed members are read in.
    let beside: Vec<_> = sides
        .iter()
        .map(|body| {
            faces_beside(rows, |c| {
                let mut held = lineage.images(c);
                held.retain(|c| c.held_by(body));
                held
            })
        })
        .collect();
    let removed = RemovedMembers::of(rows, removed);
    for (k, &cells) in rows.iter().enumerate() {
        let record = index(k);
        let fates = cells.map(|c| lineage.fate(c));
        // The minted cells read through the joins, those a piece also
        // names dropped ([`minted_read`]).
        let minted: [Vec<Cell>; 2] = [0, 1].map(|i| {
            fates[i]
                .division()
                .map_or_else(Vec::new, |d| minted_read(d, |c| lineage.joined(c)))
        });
        let images = cells.map(|c| lineage.images(c));
        // An image that does not hold its input cell's geometry, where the
        // op handed its input's geometry over: the op moved what the
        // record's touch lay on.
        let moved_cell = [0, 1].map(|i| {
            lineage.source().is_some_and(|source| {
                images[i].iter().any(|&c| {
                    sides
                        .iter()
                        .find(|b| c.held_by(b))
                        .is_some_and(|b| !source.holds_as(cells[i], c, b))
                })
            })
        });
        let moved = moved_cell.contains(&true);
        // A cell held whole that moved took the touch with it; a moved piece of a division is only read.
        let moved_whole = (0..2).any(|i| moved_cell[i] && fates[i].holds_whole());
        // Cells the op held whole, unmoved, hold the touch, and
        // the record was read where it was minted: it lands by lineage.
        let unread = !moved && fates.iter().all(crate::Fate::holds_whole);
        let mut landed = false;
        let mut read = false;
        let mut structure: Option<ContactPairError> = None;
        let mut on_structure = false;
        let mut held_by: [bool; 2] = [false, false];
        let mut held_at: [Vec<(usize, Cell)>; 2] = [Vec::new(), Vec::new()];
        // The pairs of images that did not read, each cell in its record
        // cell's place, those with a cell that the op minted apart: a gate that
        // reads what the op made reads those itself, between two solids.
        let mut kept_unread: Vec<[Cell; 2]> = Vec::new();
        let mut made_unread: Vec<[Cell; 2]> = Vec::new();
        for (s, &body) in sides.iter().enumerate() {
            // Each held image as the cell a record lands on, whether the
            // op minted it, and whether it is a point: read before a
            // conventional vertex becomes its closed edge.
            let held = |i: usize| {
                let mut at: Vec<Held> = Vec::new();
                for &c in images[i].iter().filter(|&&c| c.held_by(body)) {
                    let is_minted = minted[i].contains(&c);
                    let point = matches!(c, Cell::Vertex(_));
                    let image = c;
                    let c = conventional_edge(body, c);
                    match at.iter_mut().find(|h| h.cell == c) {
                        Some(h) => {
                            h.minted |= is_minted;
                            h.point |= point;
                        }
                        None => at.push(Held {
                            cell: c,
                            image,
                            minted: is_minted,
                            point,
                        }),
                    }
                }
                at
            };
            let held = [held(0), held(1)];
            for i in 0..2 {
                held_by[i] |= !held[i].is_empty();
                held_at[i].extend(held[i].iter().map(|h| (s, h.cell)));
            }
            for &Held {
                cell: a,
                image: a_image,
                minted: a_minted,
                point: a_point,
            } in &held[0]
            {
                for &Held {
                    cell: b,
                    image: b_image,
                    minted: b_minted,
                    point: b_point,
                } in &held[1]
                {
                    let pair = match Contact::new(body, a, b) {
                        Ok(pair) => pair,
                        Err(error) => {
                            // An image of one record cell that is itself an
                            // image of the other (the record's edge, now the
                            // section the cut ran along it, or the piece a
                            // glue made of two overlapping edges) holds the
                            // touch as structure, which needs no record
                            // (`[topology.records]`). An image merely incident to an image of
                            // the other cell holds nothing.
                            on_structure |=
                                lineage.glues() && matches!(error, ContactPairError::OneCell(_));
                            structure.get_or_insert(error);
                            continue;
                        }
                    };
                    let unread_pair = || CarryRefusal::Unread {
                        record,
                        cells: pair.cells(),
                    };
                    let both_minted = a_minted && b_minted;
                    let gate_reads = confirms.unread.is_some()
                        && (a_minted || b_minted)
                        && crate::census_cell_solid(body, a) != crate::census_cell_solid(body, b);
                    let mut meeting = None;
                    let grew = !both_minted
                        && (lineage.grew(cells[0], a_image) || lineage.grew(cells[1], b_image));
                    // question-mark: not-a-search — a row lands on every pair of its images, so each has to be placed.
                    match confirms
                        .restated((s, body), grew, (pair, &beside[s]), (band, region))
                        .map_err(|_| unread_pair())?
                    {
                        Restated::Stands => {}
                        Restated::Held(held) => {
                            landed = true;
                            out.extend(held.into_iter().map(|pair| Landing {
                                row: k,
                                side: s,
                                at: pair.cells(),
                                pair,
                                owned: true,
                                minted: false,
                                held: false,
                                meeting: None,
                            }));
                            continue;
                        }
                        Restated::Unheld => {
                            read = true;
                            continue;
                        }
                    }
                    if !unread {
                        read = true;
                        let confirm = confirms.of(s, body, (band, region));
                        match (a, b) {
                            // Two minted edges, a conventional vertex read
                            // as its closed edge among them: the one
                            // reading of the pair says whether they meet,
                            // and whether at one point or along a run.
                            (Cell::Edge(x), Cell::Edge(y)) if both_minted => {
                                use crate::census::{EdgesMeeting, EdgesUnread};
                                let read = match confirm.edges_meet(x, y) {
                                    Ok(read) => read,
                                    Err(EdgesUnread::NotOne | EdgesUnread::Finding(_))
                                        if gate_reads =>
                                    {
                                        made_unread.push([a, b]);
                                        continue;
                                    }
                                    Err(EdgesUnread::NotOne | EdgesUnread::Finding(_)) => {
                                        return Err(unread_pair());
                                    }
                                };
                                match read.meeting {
                                    EdgesMeeting::Nowhere => continue,
                                    // A landing names the pair of edges, so
                                    // it stands for every run they share.
                                    EdgesMeeting::Along {
                                        only_runs: true, ..
                                    } => {}
                                    // A run is structure to land on; what
                                    // is beside it is a minted meeting no
                                    // landing here names.
                                    EdgesMeeting::Along {
                                        only_runs: false, ..
                                    } => {
                                        if gate_reads {
                                            made_unread.push([a, b]);
                                            continue;
                                        }
                                        return Err(unread_pair());
                                    }
                                    EdgesMeeting::Point(met) => meeting = Some(met),
                                }
                            }
                            _ => {
                                match confirm.meets(pair, &beside[s]) {
                                    Ok(true) => {}
                                    Ok(false) => continue,
                                    // What the op removed may settle it, below.
                                    Err(_) if gate_reads => {
                                        made_unread.push([a, b]);
                                        continue;
                                    }
                                    Err(_) => {
                                        kept_unread.push([a, b]);
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    let at_a_point = meeting.is_some() || a_point || b_point;
                    landed = true;
                    // Two cells that the op made, which its gate decides.
                    if both_minted && at_a_point && gate_reads {
                        continue;
                    }
                    out.push(Landing {
                        row: k,
                        side: s,
                        at: [a, b],
                        pair,
                        owned: false,
                        minted: at_a_point && both_minted,
                        held: false,
                        meeting,
                    });
                }
            }
        }
        // Where a piece rests over an area of a face, a cell on the piece's
        // bound that meets that face lies on the rest's own bound: beside the
        // place, the piece is in the face. So the piece's record holds a cell
        // that the op minted there.
        let first = out.partition_point(|l| l.row < k);
        // Two that it minted, one on the bound of each, are held alike; there
        // an op that made both by one cut, or that decides their meeting at its
        // door, says so itself.
        let rests: Vec<[Cell; 2]> = (out[first..].iter())
            .filter(|l| two_planes(sides[l.side], l.at))
            .map(|l| l.at)
            .collect();
        for l in &mut out[first..] {
            let body = sides[l.side];
            let held = |i: usize, by: Cell| {
                l.at[i] == by || (minted[i].contains(&l.at[i]) && bounds(body, l.at[i], by))
            };
            l.held = !rests.contains(&l.at)
                && (rests.iter()).any(|&by| held(0, by[0]) && held(1, by[1]));
        }
        let kept = out.split_off(first);
        let one_side = |l: &Landing<T>| (0..2).any(|i| !minted[i].contains(&l.at[i]));
        out.extend(kept.into_iter().filter(|l| !(l.held && one_side(l))));
        // The touch is on record where it landed, and the gate reads the rest.
        if !landed {
            kept_unread.append(&mut made_unread);
        }
        if kept_unread.is_empty() && (landed || on_structure) {
            continue;
        }
        // The touch read against what the op removed: the members each
        // division names, against every cell of the other record cell,
        // where both record cells have images (a cell with none is
        // unmapped or removed whole, below).
        // One that holds the touch settles it, whatever another leaves unread.
        let mut removed_read = false;
        let mut on_removed = false;
        let mut unread = None;
        let named = RemovedMembers::<T>::named(lineage, cells);
        for at in named.into_iter().filter(|_| held_by == [true, true]) {
            match removed.touched(k, at, &mut confirms.removed, (band, region)) {
                Ok(RowTouch::On) => {
                    on_removed = true;
                    break;
                }
                Ok(RowTouch::Off) => removed_read = true,
                Ok(RowTouch::Unasked) => {}
                Err(refusal) => unread = unread.or(Some(refusal)),
            }
        }
        if on_removed && kept_unread.is_empty() {
            continue;
        }
        if on_removed && let Some(unread) = &mut confirms.unread {
            // Of a cell that the op cut its gate reads the piece: the op
            // changed that cell. One that it did not change keeps its record.
            for i in (0..2).filter(|&i| fates[i].division().is_some()) {
                unread.extend(kept_unread.iter().map(|pair| pair[i]));
            }
            continue;
        }
        if let Some(&[a, b]) = kept_unread.first() {
            let cells = [a.min(b), a.max(b)];
            return Err(CarryRefusal::Unread { record, cells });
        }
        if let Some(refusal) = unread {
            return Err(refusal);
        }
        let whole = fates.iter().any(crate::Fate::removes);
        if read {
            // A touch on a cell the op removed whole, or on one it moved
            // whole, went with it.
            if whole || moved_whole {
                continue;
            }
            return Err(CarryRefusal::Stale { record });
        }
        if let Some(error) = structure {
            let fused = matches!(error, ContactPairError::OneCell(Cell::Vertex(_)))
                && matches!(cells, [Cell::Vertex(_), Cell::Vertex(_)]);
            // Structure needs no record (`[topology.records]`): two vertices made one, or
            // cells an op glued ([`crate::Lineage::glued`]).
            if fused || lineage.glues() {
                continue;
            }
            return Err(CarryRefusal::Pair { record, error });
        }
        if removed_read {
            return Err(CarryRefusal::Stale { record });
        }
        if held_by == [true, true] {
            if held_at.iter().all(|held| {
                held.iter()
                    .any(|&(s, c)| reaches_the_cut(lineage, sides[s], c))
            }) {
                continue;
            }
            return Err(CarryRefusal::Parted { record });
        }
        // A cell no side holds is covered only by its own removal.
        for i in 0..2 {
            if !held_by[i] && !fates[i].removes() {
                return Err(CarryRefusal::Unmapped {
                    record,
                    cell: cells[i],
                });
            }
        }
    }
    Ok(out)
}

/// Whether `cell`, an image `body` holds, reaches the cut by a decision
/// the op made: it is, or is bounded by, a vertex of the op's ON set
/// ([`crate::Lineage::on_the_cut`]). Never, for an op with no cut.
///
/// Consuming a parted record on this is sound because each side of a
/// split holds only cells in its own closed half-space, which the split
/// checks before its gate (`splitting::finish::held_in_half_spaces`).
fn reaches_the_cut<T: Real>(lineage: &crate::Lineage, body: &Body<T>, cell: Cell) -> bool {
    let Some(on) = lineage.on_the_cut() else {
        return false;
    };
    match cell {
        Cell::Vertex(v) => on.contains(&v),
        Cell::Edge(e) => body.get_edge(e).is_some_and(|edge| {
            [edge.he_plus, edge.he_minus]
                .into_iter()
                .filter_map(|he| body.get_half_edge(he))
                .any(|h| on.contains(&h.start))
        }),
        Cell::Face(f) => on.iter().any(|&v| {
            body.get_vertex(v).is_some()
                && body
                    .faces_of_vertex(v)
                    .is_some_and(|faces| faces.contains(&f))
        }),
    }
}

impl Extend<Cited<Contact>> for ContactRecords {
    fn extend<I: IntoIterator<Item = Cited<Contact>>>(&mut self, iter: I) {
        for record in iter {
            self.push(record);
        }
    }
}

impl FromIterator<Cited<Contact>> for ContactRecords {
    fn from_iter<I: IntoIterator<Item = Cited<Contact>>>(iter: I) -> Self {
        let mut out = Self::default();
        out.extend(iter);
        out
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{Cell, Contact, ContactKind, ContactPairError, ContactRecords};
    use crate::CarriedRecord;
    use crate::coincidence::{Backing, Cited, Cites};
    use crate::test_support_fixtures::prism_z;
    use geom_core::Tol;

    fn prism() -> crate::test_support_fixtures::Prism<f64> {
        prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        )
    }

    /// A cell with no cover is not read as apart: the gate's separation
    /// reading ([`crate::census::decided_apart`]) grants only what a
    /// cover proves, so a record on such a cell goes on to the lanes. A
    /// null strut hung at a cube's corner has no carrier, so no cover;
    /// against an edge across the cube it is not apart, where an edge at
    /// that corner is.
    #[test]
    fn a_cell_with_no_cover_is_not_read_as_apart() {
        let tol = geom_core::Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let cube = crate::test_support_fixtures::geometric_cube::<f64>(tol);
        let mut body = cube.body;
        let corner = cube.seed.vertex;
        let he = body.get_vertex(corner).unwrap().emanating.unwrap();
        let strut = body
            .mev_null(
                crate::construction::MevSite::Fan { he1: he, he2: he },
                crate::null::NewVertexSide::Above,
            )
            .unwrap();
        let ends = |e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [a, b]
        };
        let edges: Vec<crate::EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| e != strut.edge)
            .collect();
        let at_corner: Vec<crate::EdgeKey> = edges
            .iter()
            .copied()
            .filter(|&e| ends(e).contains(&corner))
            .collect();
        let beside: Vec<crate::VertexKey> = at_corner.iter().flat_map(|&e| ends(e)).collect();
        // An edge neither at the corner nor at one of its neighbours: a
        // cube has three.
        let far = *edges
            .iter()
            .find(|&&e| {
                ends(e)
                    .iter()
                    .all(|v| !beside.contains(v) && *v != strut.vertex)
            })
            .unwrap();
        let pair = |a, b| Contact::of(Cell::Edge(a), Cell::Edge(b)).unwrap();
        assert!(
            at_corner.iter().any(|&near| crate::census::decided_apart(
                &body,
                pair(near, far),
                band
            )
            .is_some()),
            "two covered edges a side apart are apart, so the reading is not vacuous"
        );
        assert_eq!(
            crate::census::decided_apart(&body, pair(strut.edge, far), band),
            None,
            "an edge with no cover grants nothing"
        );
    }

    /// One pair has one spelling whichever order it is given in, and
    /// its kind reads off the canonical order. Red if the constructor
    /// keeps the given order.
    #[test]
    fn a_pair_is_canonical_in_either_order() {
        let p = prism();
        let (v, f) = (Cell::Vertex(p.top[0]), Cell::Face(p.bottom_face));
        let one = Contact::new(&p.body, v, f).unwrap();
        assert_eq!(one, Contact::new(&p.body, f, v).unwrap());
        assert_eq!(one.cells(), [v, f]);
        assert_eq!(one.kind(), ContactKind::VertexFace(p.top[0], p.bottom_face));
    }

    /// A cell with itself, or a vertex of the face it is paired with,
    /// is structure. Red if either is built.
    #[test]
    fn one_cell_and_an_incident_pair_refuse() {
        let p = prism();
        let v = Cell::Vertex(p.bottom[0]);
        assert_eq!(
            Contact::new(&p.body, v, v),
            Err(ContactPairError::OneCell(v))
        );
        let f = Cell::Face(p.bottom_face);
        assert_eq!(
            Contact::new(&p.body, f, v),
            Err(ContactPairError::Incident([v, f]))
        );
    }

    /// A pair pushed twice is one record citing both; a carried list
    /// cites each record by its index. Red if the second push appends,
    /// or a carried record cites another's index.
    #[test]
    fn a_pair_pushed_twice_is_one_record_and_positions_are_indices() {
        let p = prism();
        let (a, b) = (Cell::Vertex(p.top[0]), Cell::Face(p.bottom_face));
        let (c, d) = (Cell::Vertex(p.top[1]), Cell::Face(p.bottom_face));
        let mut records = ContactRecords::default();
        records.push(Cited::new(
            Contact::new(&p.body, a, b).unwrap(),
            Cites::decided(0),
        ));
        records.push(Cited::new(
            Contact::new(&p.body, c, d).unwrap(),
            Cites::decided(1),
        ));
        records.push(Cited::new(
            Contact::new(&p.body, b, a).unwrap(),
            Cites::decided(2),
        ));
        assert_eq!(records.len(), 2);
        assert_eq!(records.position((d, c)), Some(1));
        let cited: Vec<Vec<Backing>> = records
            .carried_from(1)
            .cites()
            .map(|c| c.iter().collect())
            .collect();
        assert_eq!(
            cited,
            [0, 1]
                .map(|record| {
                    vec![Backing::Carried {
                        input: crate::Operand::B.input(),
                        record,
                    }]
                })
                .to_vec()
        );
        assert_eq!(
            records.rows()[0].cites.iter().collect::<Vec<_>>(),
            [Backing::Decided(0), Backing::Decided(2)]
        );
    }

    /// An operand's edge–face and face–face records re-enter an op as
    /// its own, each with its index, in the carry's kind order. Red if
    /// either kind is dropped, filed under the other's index, or out of
    /// kind order.
    #[test]
    fn curve_and_patch_records_carry_back_in_with_their_indices() {
        let p = prism();
        let edge = p
            .body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                p.body
                    .edge_vertices(e)
                    .is_some_and(|(v, w)| p.top.contains(&v) && p.top.contains(&w))
            })
            .unwrap();
        let mut records = ContactRecords::default();
        for (k, (x, y)) in [
            (Cell::Vertex(p.top[0]), Cell::Face(p.bottom_face)),
            (Cell::Face(p.top_face), Cell::Face(p.bottom_face)),
            (Cell::Edge(edge), Cell::Face(p.bottom_face)),
        ]
        .into_iter()
        .enumerate()
        {
            records.push(Cited::new(
                Contact::new(&p.body, x, y).unwrap(),
                Cites::decided(u32::try_from(k).unwrap()),
            ));
        }
        let carried = records.carried();
        let filed = |k: usize, x, y| CarriedRecord {
            contact: Contact::new(&p.body, x, y).unwrap(),
            record: u32::try_from(k).unwrap(),
        };
        assert_eq!(
            carried.rows(),
            [
                filed(0, Cell::Vertex(p.top[0]), Cell::Face(p.bottom_face)),
                filed(2, Cell::Edge(edge), Cell::Face(p.bottom_face)),
                filed(1, Cell::Face(p.bottom_face), Cell::Face(p.top_face)),
            ],
            "each record with its index, in the carry's kind order"
        );
    }

    /// **Structure consumes a glued record only where an image of one
    /// record cell is an image of the other.** A bookkeeping vertex–face
    /// record (the prism's top corner against its bottom, no touch)
    /// through glued hand lineages that keep the corner and divide the
    /// bottom. The corner's strut, incident to the corner, as a piece of
    /// the division or a cell minted in it: no structure holds the
    /// touch, and the record refuses `Stale`. Red where any incident pair
    /// consumes, piece or minted. The corner itself minted in the
    /// division: the record's vertex is now one of its cells, and the
    /// record is consumed. Red where structure never consumes.
    #[test]
    fn structure_consumes_only_on_an_image_of_the_other_cell() {
        use crate::props::AtRestPolicy;
        let p = prism();
        let corner = Cell::Vertex(p.top[0]);
        let strut = p
            .body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                p.body.edge_vertices(e).is_some_and(|(a, b)| {
                    [a, b] == [p.bottom[0], p.top[0]] || [a, b] == [p.top[0], p.bottom[0]]
                })
            })
            .expect("the corner's strut");
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let carry_into = |pieces: Vec<Cell>, minted: Vec<Cell>| {
            let lineage = crate::Lineage::new()
                .glued()
                .with(
                    Cell::Face(p.bottom_face),
                    crate::Fate::Divided(crate::Division {
                        pieces,
                        minted,
                        removed: vec![],
                    }),
                )
                .unwrap();
            super::landings(
                &[[corner, Cell::Face(p.bottom_face)]],
                &lineage,
                (&[&p.body], &[]),
                &mut super::Confirms::new(1),
                band,
                <f64 as AtRestPolicy>::region_lane(),
            )
            .map(|landed| landed.len())
        };
        let carry = |minted: Cell| carry_into(vec![Cell::Face(p.bottom_face)], vec![minted]);
        assert_eq!(
            carry_into(vec![Cell::Face(p.bottom_face), Cell::Edge(strut)], vec![]),
            Err(super::CarryRefusal::Stale { record: 0 }),
            "a piece incident to the corner holds nothing"
        );
        assert_eq!(
            carry(Cell::Edge(strut)),
            Err(super::CarryRefusal::Stale { record: 0 }),
            "a minted cell incident to the corner holds nothing"
        );
        assert_eq!(
            carry(corner),
            Ok(0),
            "the corner, minted in the bottom's division, is structure"
        );
    }

    /// **A crossing beside a run is read with the run, and neither hides the
    /// other.** Two triangles in one plane, one side of each a span of one
    /// self-crossing cubic: the two sides share a run and cross beside it.
    /// The pair reads as a run that is not all of their meeting; a record of
    /// it still has the run's two wedges read; and a record of the two faces,
    /// carried through a division of each into its spline side, refuses to
    /// land on the pair as on a run, for the crossing is a minted meeting no
    /// record backs. Cut so that the crossing's two parameters lie on neither
    /// side, the pair reads as a run alone, and the record lands. Red where
    /// the crossing is dropped after the run, and where a run with a crossing
    /// beside it is read as no one point and its wedges go unread.
    #[test]
    fn a_crossing_beside_a_run_hides_neither() {
        use crate::census::{EdgesMeeting, RecordConfirm, confirm_only};
        use crate::props::AtRestPolicy;
        use crate::validate::ValidationError;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let region = <f64 as AtRestPolicy>::region_lane;
        for (spans, alone) in [([(0.0, 0.6), (0.4, 1.0)], false), ([(0.2, 0.7); 2], true)] {
            let (body, [a, b], faces) =
                crate::merge_faces::winding_arm_tests::two_sides_on_a_looped_cubic(spans, tol);
            let read = RecordConfirm::of(&body, band, region()).edges_meet(a, b);
            assert!(
                matches!(
                    read.unwrap().meeting,
                    EdgesMeeting::Along { only_runs: said, .. } if said == alone
                ),
                "{spans:?}: a run, all of the meeting: {alone}"
            );

            let one_record = |x, y| -> ContactRecords {
                let pair = Contact::new(&body, x, y).unwrap();
                [Cited::new(pair, Cites::decided(0))].into_iter().collect()
            };
            let sides = one_record(Cell::Edge(a), Cell::Edge(b));
            let said = confirm_only(&body, &sides, band, region()).refused;
            assert!(
                matches!(
                    said[..],
                    [ValidationError::CoincidentWedgesOverlap { .. }
                        | ValidationError::CoincidentWedgesOverlapUndecided { .. }]
                ),
                "{spans:?}: the run's wedges are read: {said:?}"
            );

            let into = |side| {
                crate::Fate::Divided(crate::Division {
                    pieces: vec![],
                    minted: vec![Cell::Edge(side)],
                    removed: vec![],
                })
            };
            let lineage = crate::Lineage::new()
                .with(Cell::Face(faces[0]), into(a))
                .unwrap()
                .with(Cell::Face(faces[1]), into(b))
                .unwrap();
            let carried = one_record(Cell::Face(faces[0]), Cell::Face(faces[1])).carried_through(
                0,
                &lineage,
                &body,
                band,
                region(),
            );
            let refused = super::CarryRefusal::Unread {
                record: 0,
                cells: Contact::new(&body, Cell::Edge(a), Cell::Edge(b))
                    .unwrap()
                    .cells(),
            };
            assert_eq!(
                carried.map(|r| r.len()),
                if alone { Ok(1) } else { Err(refused) },
                "{spans:?}: the crossing is not lost"
            );
        }
    }

    /// **Two minted edges meeting at a point are a minted meeting; two
    /// along one line are not.** A unit cube with a second brick grafted
    /// in. Each record cell is a face divided into one minted edge: the
    /// cube's top edge on `x = 1`, and the brick's bottom edge on
    /// `y = 0.5` (crossing it at `(1, 0.5, 1)`) or on `x = 1` (along it
    /// over `y ∈ [0.5, 1]`). With no cut in the lineage, the crossing
    /// refuses `MintedMeeting`; red where only a pair holding a vertex
    /// counts as meeting at a point. The overlap lands; red where every
    /// minted edge pair counts.
    #[test]
    fn two_minted_edges_crossing_are_a_minted_meeting_and_two_along_a_line_are_not() {
        use crate::props::AtRestPolicy;
        use crate::test_support_fixtures::brick;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let point = |body: &crate::Body<f64>, v| {
            let d = body.get_vertex(v).unwrap();
            *body.get_point(d.point).unwrap()
        };
        // The edge from `p` to `q`, either way round, and one of its faces
        // other than `not`.
        let edge = |body: &crate::Body<f64>, p: [f64; 3], q: [f64; 3]| {
            let at = |v, c: [f64; 3]| {
                let x = point(body, v);
                (x.x - c[0]).abs() + (x.y - c[1]).abs() + (x.z - c[2]).abs() < 1e-12
            };
            body.edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    body.edge_vertices(e)
                        .is_some_and(|(a, b)| (at(a, p) && at(b, q)) || (at(a, q) && at(b, p)))
                })
                .unwrap()
        };
        let face_of = |body: &crate::Body<f64>, e| {
            body.face_of_half_edge(body.get_edge(e).unwrap().he_plus)
                .unwrap()
        };
        let carry = |other: (f64, f64), (p, q): ([f64; 3], [f64; 3])| {
            let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            let second = brick::<f64>(other, (0.5, 1.5), (1.0, 2.0), tol);
            crate::graft::graft_solids_minted(&mut body, &second).unwrap();
            let ea = edge(&body, [1.0, 0.0, 1.0], [1.0, 1.0, 1.0]);
            let eb = edge(&body, p, q);
            let [fa, fb] = [ea, eb].map(|e| Cell::Face(face_of(&body, e)));
            let divided = |e| {
                crate::Fate::Divided(crate::Division {
                    pieces: vec![],
                    minted: vec![Cell::Edge(e)],
                    removed: vec![],
                })
            };
            let lineage = crate::Lineage::new()
                .with(fa, divided(ea))
                .unwrap()
                .with(fb, divided(eb))
                .unwrap();
            let records: ContactRecords = core::iter::once(Cited::new(
                Contact::new(&body, fa, fb).unwrap(),
                Cites::decided(0),
            ))
            .collect();
            let pair = Contact::new(&body, Cell::Edge(ea), Cell::Edge(eb)).unwrap();
            records
                .carried_onto(
                    0,
                    &lineage,
                    &[&body],
                    band,
                    <f64 as AtRestPolicy>::region_lane(),
                )
                .map(|lists| lists.iter().map(ContactRecords::len).collect::<Vec<_>>())
                .map_err(|refusal| (refusal, pair.cells()))
        };
        let crossing = carry((0.5, 1.5), ([0.5, 0.5, 1.0], [1.5, 0.5, 1.0]));
        assert!(
            matches!(
                crossing,
                Err((super::CarryRefusal::MintedMeeting { record: 0, cells }, pair)) if cells == pair
            ),
            "two minted edges crossing at a point, no cut: {crossing:?}"
        );
        assert_eq!(
            carry((1.0, 2.0), ([1.0, 0.5, 1.0], [1.0, 1.5, 1.0])),
            Ok(vec![1]),
            "two minted edges along one line land"
        );
    }
}

/// **A moved body's bar is the lower of its own gate's and its
/// source's.**
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod a_moves_bar_rows {
    use crate::Bar;
    use crate::test_support_fixtures::brick;
    use crate::{BooleanResult, union};
    use geom_core::Tol;

    /// A kiss of two cubes names tier 3′. The same kiss named tier 3
    /// stands in for an image whose gate held a record on its citation,
    /// and a lone cube for one handed no record: `at_the_bar_of` reads
    /// the two bars and whether the image holds a record. Red where the
    /// image takes its source's bar whatever its own gate read: the
    /// first reads tier 3′.
    #[test]
    fn an_image_is_named_at_the_lower_of_its_own_bar_and_its_sources() {
        let tol = Tol::witness();
        let cube = |lo: f64| {
            crate::finish(
                crate::Built::of(brick::<f64>(
                    (lo, lo + 1.0),
                    (lo, lo + 1.0),
                    (lo, lo + 1.0),
                    tol,
                )),
                tol,
            )
            .unwrap()
        };
        let (a, b) = (cube(0.0), cube(1.0));
        let BooleanResult::Body(kiss) = union(&a, &b, tol).unwrap() else {
            panic!("the kiss is empty");
        };
        let (prime, bare) = (crate::AtRestBody::clone(&kiss.body), a.clone());
        let held = prime.clone().named_tier_3_for_tests();
        assert_eq!((prime.bar(), bare.bar()), (Bar::Tier3Prime, Bar::Tier3));
        assert!(!prime.records().is_empty() && bare.records().is_empty());
        assert_eq!(
            held.clone().at_the_bar_of(&prime).bar(),
            Bar::Tier3,
            "an image whose gate held a record on its citation is not raised by its source"
        );
        assert_eq!(
            prime.clone().at_the_bar_of(&held).bar(),
            Bar::Tier3,
            "an image is not named above its source"
        );
        assert_eq!(
            prime.clone().at_the_bar_of(&prime).bar(),
            Bar::Tier3Prime,
            "both read tier 3′"
        );
        assert_eq!(
            bare.clone().at_the_bar_of(&prime).bar(),
            Bar::Tier3Prime,
            "an image handed no record read nothing lower than its source"
        );
    }
}
