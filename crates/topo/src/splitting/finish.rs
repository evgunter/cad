//! Finish (ch. 14 §14.8, `splitfinish`): promote each completed null
//! face into TWO section faces (`mfkrh` — ring → face, the cross-shell
//! motion), distribute the now-disconnected components into shells
//! (`movefac`), classify each shell Above/Below, and **carve** the two
//! result bodies — functionally: the operand was never touched (the
//! pipeline runs on a clone), and both results come back as
//! independent [`Body`] values.
//!
//! # Section-face orientation
//!
//! The above body's section face carries **m = −n_SP**, the below
//! body's **m = +n_SP** (derived at [`section_loops`]). Both faces
//! carry the SAME split plane (same origin, same in-plane `u_ref`: the
//! below loop's first chord projected into the plane, or for a loop of
//! one corner — a whole section conic — the first axis of the run
//! plane's normal basis) with opposite normals; the mirror test pins
//! both signs bitwise.
//!
//! That is each face's CHART normal. Its sense is its loop's winding
//! about it, the reading tier 3's check 6 makes: a section's outer
//! boundary winds counter-clockwise (`true`). A section polygon that
//! is a hole in another — the bore's outline inside the cut through a
//! bored block — winds clockwise (`false`), and becomes a ring of the
//! section face of its side that encloses it by the section nesting
//! rule (`section_loops::nest`, applied in `nest_hole_sections`), so a
//! holed section is one face; where nothing decides it, the split
//! refuses typed.
//!
//! The book's "the 'inner' loop should appear in the part Above, and
//! the 'outer' loop in the part Below" is list-position convention
//! chasing; here the roles are the F9 keys, which promotion reads off
//! the join's `CompletedSection` (`above_loop`, `below_loop`), never
//! off the loop list.
//!
//! # Component classification and the degenerate net
//!
//! After `movefac`, a shell is classified by its section faces (seed
//! knowledge, Program 14.12) — mixed above/below section faces in one
//! shell is a typed kernel-bug error; a shell with NO section face
//! (an uncut component) reads its own side (`shell_side`): its
//! vertices' cached sides, then its curved edges'.
//! A shell consisting **only** of section faces bounds no volume. No
//! area section makes one: the join keeps the sections whose loops bound
//! something, and each such loop's turn is read before the sweep
//! ([`section_loops::loop_sense`]). So such a shell is a kernel defect,
//! refused loudly ([`SplitFinishError::DegenerateSide`]).
//!
//! # Each side's half-space
//!
//! Before either side is gated, each is read against the plane
//! (`held_in_half_spaces`): every cell a side holds lies in that side's
//! closed half-space, the postcondition the carry's parted-record rule
//! leans on. A side that fails it refuses
//! ([`SplitFinishError::CellOffItsSide`]).
//!
//! # Slit traces
//!
//! A slit trace ([`super::join::SectionKind::Slit`]) is a tree of edges
//! of the operand lying in the plane whose other side's material wraps
//! round its every end. Its null face parts into two faces at
//! promotion. The strut loop's face, the tree walked round, is a
//! component of its own that neither side keeps: the side that held
//! the edges loses them and their vertices. The slit's face is nested
//! as a ring of the section face of its side containing it
//! (`nest_slit`), so that side carries each edge as two coincident
//! distinct edges of a zero-area ring (`crates/topo/README.md`, tier 3).
//! Each of a slit's two edges is a copy the join minted of the edge it
//! lies over ([`SplitNaming::edge_copies`]), and two copies of one edge
//! on one side, a slit's, a ring's or two pieces', straight or curved, are
//! recorded on that side ([`Sides::minted_contacts`]).
//!
//! # What each side holds
//!
//! Every cell a side holds is accounted for by the split's lineage
//! ([`SplitResult::lineage`]), read through the side's fusions, merges and
//! joins: an image of an operand cell (itself, a copy, a piece), a cell
//! the cut minted in a division (a chord, a crossing), or a section face.
//! A side that holds anything else refuses
//! ([`FinishDesync::CellUnstated`], [`Sides::accounted`]).
//!
//! # Maximal faces (F7)
//!
//! Faces of the operand lying IN the split plane survive as walls of
//! one side (rule (a)), beside that side's section faces, and two
//! section faces of one side can meet along an operand edge lying in
//! the plane (a pinch's tip line). Each side therefore ends with
//! [`Body::merge_coplanar_faces`] ([`end_maximal`]), which ends with
//! the join, so a side has maximal faces, except where a recorded skip
//! leaves a curved run unglued, and maximal edges (`docs/DESIGN.md`),
//! and is an operand any boolean accepts. The merge is not silent: its
//! groups, its skips and its joins are recorded in
//! [`SplitNaming::merge_groups`], [`SplitNaming::merge_skipped`] and
//! [`SplitNaming::edge_joins`].
//!
//! A face-coplanar cut also lands OPERAND edges on the section
//! boundary with their transverse partner faces reassigned to the
//! other product, leaving intrinsic citations that no longer name the
//! edge's adjacent pair. The describe pass restates each one in what
//! the must-carry rule demands over its current pair
//! (`describe_section_boundary`'s smooth arm) — for two flush planes,
//! whose zero second order under-determines the locus, the pair
//! (`OnPair`) — so a coplanar product's boundary descriptions are
//! adjacency-coherent at rest; on a NEAR-flush operand the same
//! restatement meters the edge's incidence on both planes, and a line
//! chord the band cannot decide refuses as the edge's own reading
//! ([`SplitFinishError::EdgeOnFacesEscalated`]).

use geom_core::{Decide, Real, UnitVec3, Vec3};
use slotmap::SecondaryMap;

use super::join::{CompletedSection, LoopStartsFault, SectionKind, loop_points_of};
use super::{KnifeEdge, KnifeEdgeSite, SplitReduction, section_loops};
use crate::CarryRefusal;
use crate::Cell;
use crate::PlaneSide;
use crate::attach::{Named, Rechart};
use crate::body::Body;
use crate::carve::{CarveError, NotOneSolid, carve, single_solid};
use crate::census::stands_on::one_side::ruled;
use crate::containment::{LoopContainment, point_in_loop};
use crate::entity::{EdgeKey, EntityId, FaceKey, ShellKey, SolidKey, VertexKey};
use crate::euler::{EulerOpError, FaceSurface};
use crate::live::{BoundaryMember, proven};
use crate::rows::SplitFinishRead;
use crate::unresolved::Unresolved;
use geom::Surface;
use geom_core::Tol;

/// One side of a split result: a real body, or the typed empty side
/// (the plane missed the material on that side entirely — never an
/// empty `Body` value).
// The size skew against `Empty` is inherent (a Body is ~20 words of
// arena headers) and the value is moved at most once out of `split`;
// boxing would tax every real-result access to slim the rare Empty.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum SplitPart<T: crate::props::AtRestPolicy> {
    /// The side's material, as an independent body, finished
    /// ([`crate::AtRestPolicy::finish`]), as a Boolean's result is
    /// ([`crate::BooleanBody::body`]). A caller wanting the body by value
    /// takes [`crate::FinishedBody::into_body`].
    Body(T::Finished),
    /// No material on this side.
    Empty,
}

impl<T: crate::props::AtRestPolicy> SplitPart<T> {
    /// The body, if this side has material.
    pub fn body(&self) -> Option<&T::Finished> {
        match self {
            Self::Body(b) => Some(b),
            Self::Empty => None,
        }
    }
}

/// One side of the split pipeline's own result, before the side is gated
/// at rest ([`SplitPart`] once it is).
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub(in crate::splitting) enum RawPart<T: Real> {
    /// The side's material, as the pipeline built it.
    Body(Body<T>),
    /// No material on this side.
    Empty,
}

pub(in crate::splitting) use raw::RawSplit;

/// [`RawSplit`] and the one way to make one: its record is the reduce's
/// rows, so its constructor takes them as [`super::ReducedRows`], which
/// only the reduce mints and a [`SplitReduction`] gives up by value, and
/// its record field is private to this module.
mod raw {
    use super::super::ReducedRows;
    use super::{RawPart, SplitNaming};
    use geom_core::Real;

    /// The split pipeline's own result: [`super::SplitResult`] before
    /// its sides are gated at rest (`super::super::split`).
    #[derive(Debug)]
    pub(in crate::splitting) struct RawSplit<T: Real> {
        pub(in crate::splitting) above: RawPart<T>,
        pub(in crate::splitting) below: RawPart<T>,
        pub(in crate::splitting) naming: SplitNaming,
        coincidences: Vec<crate::Coincidence>,
        mints: super::PlaneMints,
    }

    impl<T: Real> RawSplit<T> {
        /// The split's two sides and naming, recording `rows`, and the
        /// edges lying in the plane its cut copied (`copied`).
        pub(in crate::splitting) fn from_reduction(
            rows: ReducedRows,
            (above, below): (RawPart<T>, RawPart<T>),
            naming: SplitNaming,
            copied: Vec<super::CopiedEdge>,
        ) -> Self {
            Self {
                above,
                below,
                naming,
                coincidences: rows.rows,
                mints: super::PlaneMints {
                    copied,
                    one_run: rows.one_run,
                },
            }
        }

        /// Its sides, naming, record and what it minted on the plane.
        pub(in crate::splitting) fn into_parts(
            self,
        ) -> (
            RawPart<T>,
            RawPart<T>,
            SplitNaming,
            Vec<crate::Coincidence>,
            super::PlaneMints,
        ) {
            (
                self.above,
                self.below,
                self.naming,
                self.coincidences,
                self.mints,
            )
        }
    }
}

/// **What the split minted on the plane that its records state**: the
/// edges lying in the plane its cut copied, two of whose copies one side
/// can hold ([`Sides::minted_contacts`]); and the operand vertices
/// decided ON with one run on a side, which a section face can hold.
#[derive(Debug)]
pub(in crate::splitting) struct PlaneMints {
    pub(in crate::splitting) copied: Vec<CopiedEdge>,
    pub(in crate::splitting) one_run: Vec<(VertexKey, geom_core::MarginDiag)>,
}

/// **An edge lying in the plane that the cut copied**
/// ([`SplitNaming::edge_copies`]' root), in the scratch body's keys, with
/// the margin of the decision that put it in the plane, which its
/// `SplitOn` row is decided at: read off its ends as the operand's
/// vertices and whether it is a line, `None` where that decision was
/// not taken ([`super::ReducedRows::edge_margin`]).
#[derive(Clone, Copy, Debug)]
pub(in crate::splitting) struct CopiedEdge {
    pub(in crate::splitting) edge: EdgeKey,
    pub(in crate::splitting) margin: Option<geom_core::MarginDiag>,
}

/// The result of a plane split: both sides, functionally.
#[derive(Debug)]
pub struct SplitResult<T: crate::props::AtRestPolicy> {
    /// The material on the plane normal's side.
    pub above: SplitPart<T>,
    /// The material on the opposite side.
    pub below: SplitPart<T>,
    /// Naming emission (M4 PR 3, NAMING-DESIGN N4): the mint-time
    /// wiring facts the naming layer consumes — never reconstructed
    /// by post-hoc inspection.
    pub naming: SplitNaming,
    /// The coincidences the split decided from values (its pinches, and
    /// the operand edges ON the plane its slits lie over), in the
    /// operand's keys ([`crate::coincidence`]).
    pub coincidences: Vec<crate::Coincidence>,
    /// What each side's gate decided of the cells the cut made on it,
    /// against the side's other pieces ([`crate::MadeRead`]), above then
    /// below, in the side's keys. A side's record cites a row of these by
    /// its place after [`Self::coincidences`], the above side's first.
    pub made: [crate::MadeRead; 2],
}

/// The operand's contact records carried onto the split's two sides
/// ([`Sides::carried_across`]): each side's own list, each record
/// citing the operand's record it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::splitting) struct SplitContacts {
    /// The records the above side holds.
    pub above: crate::ContactRecords,
    /// The records the below side holds.
    pub below: crate::ContactRecords,
}

/// **The split's two sides and its naming, before or after the gate**:
/// what its lineage and its record carry read.
pub(in crate::splitting) struct Sides<'a, T: Real> {
    above: Option<&'a Body<T>>,
    below: Option<&'a Body<T>>,
    naming: &'a SplitNaming,
    /// What the split made of each operand cell, stated once
    /// (`Self::state`).
    lineage: crate::Lineage,
}

impl<T: crate::props::AtRestPolicy> Sides<'_, T> {
    /// **`records`, the operand's, carried onto the two sides** through
    /// [`Self::lineage`] ([`crate::ContactRecords::carried_through`], at
    /// `band` through `region`), each side's records citing the
    /// operand's. A record the cut parts, each cell reaching the cut by a
    /// vertex the split decided on it, is consumed by the carry: it is a
    /// meeting between the two sides across the cut, which no one side's
    /// records state.
    ///
    /// # Errors
    ///
    /// As [`crate::ContactRecords::carried_through`].
    pub(in crate::splitting) fn carried_across(
        &self,
        records: &crate::ContactRecords,
        band: geom_core::Band,
        region: Option<T::RegionLane>,
    ) -> Result<SplitContacts, CarryRefusal> {
        let sides = self.listed();
        let bodies: Vec<&Body<T>> = sides.iter().map(|&(_, b)| b).collect();
        let lists = records.carried_onto(0, &self.lineage, &bodies, band, region)?;
        let mut out = SplitContacts::default();
        for ((side, _), list) in sides.iter().zip(lists) {
            match side {
                PlaneSide::Above => out.above = list,
                _ => out.below = list,
            }
        }
        Ok(out)
    }
}

impl<T: crate::props::AtRestPolicy> Sides<'_, T> {
    /// **The records of what the split minted on the plane** (`mints`),
    /// each on the side that holds it, citing its `SplitOn` row, added to
    /// `rows` where none cited it yet: two copies of one edge on one side
    /// ([`Self::edge_pairs`]) and the one-run ON vertices a side holds
    /// inside a section face ([`Self::one_run_vertices`]).
    ///
    /// # Errors
    ///
    /// [`SplitFinishError::Desync`] and
    /// [`SplitFinishError::ArcNotReadInPlane`] from the edge pairs;
    /// [`SplitFinishError::OnVertexUnplaced`] from the vertices.
    pub(in crate::splitting) fn minted_contacts(
        &self,
        PlaneMints { copied, one_run }: &PlaneMints,
        rows: &mut Vec<crate::Coincidence>,
        band: geom_core::Band,
    ) -> Result<SplitContacts, SplitFinishError> {
        let mut out = self.edge_pairs(copied, rows)?;
        self.one_run_vertices(one_run, rows, band, &mut out)?;
        Ok(out)
    }

    /// **The records of the operand vertices decided ON that a side holds
    /// inside one of its section faces** (`one_run`, each with the margin
    /// that decided it), pushed onto `out`: a vertex whose neighbourhood
    /// leaves one run on a side mints no null edge, so where the side's
    /// section face runs on round it (a pit's apex, with material on both
    /// sides of the plane there) the side touches itself at the vertex.
    /// Each is recorded on its side, a vertex–face record citing its
    /// `SplitOn` row, added to `rows`.
    ///
    /// Only a vertex placed inside a section face, and on its plane
    /// ([`crate::contain::placement_region_first`]), is read here. One placed
    /// on a vertex of a section face it does not bound lands on that
    /// vertex's point key, a structural sharing that needs no record. Every
    /// other placement records nothing, and whether a one-run ON verdict
    /// that only places the cut is a coincidence at all is
    /// `work/borders/a-split-records-an-on-vertex-only-where-it-leaves-two-runs.md`'s
    /// question.
    ///
    /// # Errors
    ///
    /// [`SplitFinishError::OnVertexUnplaced`] where a section face's
    /// containment door refuses the vertex, or its offset from that
    /// face's plane reads in band.
    fn one_run_vertices(
        &self,
        one_run: &[(VertexKey, geom_core::MarginDiag)],
        rows: &mut Vec<crate::Coincidence>,
        band: geom_core::Band,
        out: &mut SplitContacts,
    ) -> Result<(), SplitFinishError> {
        for (side, body) in self.listed() {
            for &(v, margin) in one_run {
                let Some(vertex) = body.get_vertex(v) else {
                    continue;
                };
                let at = body.point_of(v, vertex);
                let bounded = body.faces_of_vertex(v).unwrap_or_default();
                for (face, _) in body.faces() {
                    if !self.naming.holds_section(face) || bounded.contains(&face) {
                        continue;
                    }
                    // `margin` was decided on the cut plane. The face may wear
                    // another: a merge picks the key it keeps and the plane it
                    // keeps apart.
                    let placed = crate::contain::placement_region_first(body, face, at, band)
                        .map_err(|error| SplitFinishError::OnVertexUnplaced {
                            vertex: v,
                            face,
                            error,
                        })?;
                    if placed
                        != crate::contain::CurvedPlacement::Trim(Some(crate::FaceContainment::In))
                    {
                        continue;
                    }
                    // The row is of `v` on the cut plane, so it takes the margin
                    // read there; the face's own plane only says that `v`
                    // stands on this face.
                    let row = super::split_on_row(rows, v, margin);
                    let record = crate::coincidence::decided_vertex_on_face(body, v, face, row)
                        .unwrap_or_else(|| {
                            unreachable!(
                                "vertex {v:?} bounds {face:?}, a face it was read inside, off that \
                             face's boundary"
                            )
                        });
                    match side {
                        PlaneSide::Above => out.above.push(record),
                        _ => out.below.push(record),
                    }
                }
            }
        }
        Ok(())
    }
}

impl<'a, T: Real> Sides<'a, T> {
    /// **The records of two copies of one edge on one side**
    /// (`copied`, each edge lying in the plane the cut copied): each
    /// side's images of the edge ([`Self::lineage`], read through the
    /// side's fusions, merges and joins), two or more of them on one side
    /// being two runs of that side's material meeting along it; each pair
    /// of them an edge–edge record citing the edge's `SplitOn` row, added
    /// to `rows` where none cited it yet.
    ///
    /// # Errors
    ///
    /// [`FinishDesync::CoincidentMerged`] where a side's merge took one
    /// of two or more images into a face, a touch no record states;
    /// [`FinishDesync::CoincidentOneCell`] where a side's joins made two
    /// of them one edge; [`SplitFinishError::ArcNotReadInPlane`] for an
    /// edge whose decision in the plane was not taken.
    fn edge_pairs(
        &self,
        copied: &[CopiedEdge],
        rows: &mut Vec<crate::Coincidence>,
    ) -> Result<SplitContacts, SplitFinishError> {
        let lineage = &self.lineage;
        let mut out = SplitContacts::default();
        for copy in copied {
            // The cells the lineage holds the edge by: itself and its
            // copies, those a side holds.
            let members: Vec<Cell> = match lineage.fate(Cell::Edge(copy.edge)) {
                crate::lineage::Fate::Held(by) => by.cells().to_vec(),
                _ => Vec::new(),
            };
            for (side, body) in self.listed() {
                let mut held: Vec<Cell> = Vec::new();
                for &m in &members {
                    let at = lineage.joined(m);
                    if !at.held_by(body) {
                        continue;
                    }
                    if held.contains(&at) {
                        let [a, b] = [m, at].map(|c| match c {
                            Cell::Edge(e) => e,
                            _ => copy.edge,
                        });
                        return Err(SplitFinishError::Desync(FinishDesync::CoincidentOneCell {
                            edges: [a, b],
                        }));
                    }
                    held.push(at);
                }
                if held.len() < 2 {
                    continue;
                }
                let mut edges = Vec::with_capacity(held.len());
                for c in held {
                    match c {
                        Cell::Edge(e) => edges.push(e),
                        _ => {
                            return Err(SplitFinishError::Desync(FinishDesync::CoincidentMerged {
                                edge: copy.edge,
                            }));
                        }
                    }
                }
                let margin = copy
                    .margin
                    .ok_or(SplitFinishError::ArcNotReadInPlane { edge: copy.edge })?;
                let row = super::split_on_row(rows, copy.edge, margin);
                for (i, &a) in edges.iter().enumerate() {
                    for &b in &edges[i + 1..] {
                        let record = crate::coincidence::decided_edge_pair(body, [a, b], row)
                            .ok_or(SplitFinishError::Desync(FinishDesync::CoincidentOneCell {
                                edges: [a, b],
                            }))?;
                        match side {
                            PlaneSide::Above => out.above.push(record),
                            _ => out.below.push(record),
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    /// **Every cell each side holds is one the split's lineage accounts
    /// for** ([`Self::lineage`]): an image of a cell of `operand`, the
    /// body the split cut, in its keys, or of a cell the lineage states a
    /// fate of (itself, a copy, a piece, or a cell the cut minted in a
    /// division: a chord, a crossing), read through the side's fusions,
    /// merges and joins; or a section face, or the face a merge kept for
    /// one ([`SplitNaming::holds_section`]). Each cell a side's fusions,
    /// merges and joins killed was held by that side before it ended
    /// maximal, and is one the lineage names before them.
    ///
    /// # Errors
    ///
    /// [`FinishDesync::CellUnstated`] for the first cell a side holds or
    /// held that is none of these.
    pub(in crate::splitting) fn accounted(&self, operand: &Body<T>) -> Result<(), FinishDesync> {
        let lineage = &self.lineage;
        let input = operand
            .vertices()
            .map(|(v, _)| Cell::Vertex(v))
            .chain(operand.edges().map(|(e, _)| Cell::Edge(e)))
            .chain(operand.faces().map(|(f, _)| Cell::Face(f)));
        let named: Vec<Cell> = input.chain(lineage.stated()).collect();
        let images: std::collections::BTreeSet<Cell> =
            named.iter().flat_map(|&c| lineage.images(c)).collect();
        // The same before the sides' fusions, merges and joins: what a
        // side held before it ended maximal.
        let unread: std::collections::BTreeSet<Cell> = named
            .iter()
            .flat_map(|&c| lineage.fate(c).images())
            .collect();
        let section = |cell: Cell| matches!(cell, Cell::Face(f) if self.naming.holds_section(f));
        // Every cell a side's fusions, merges and joins killed was a cell
        // the side held.
        let killed = self
            .naming
            .vertex_fusions
            .rows()
            .iter()
            .map(|&(dead, _)| Cell::Vertex(dead))
            .chain(
                self.naming
                    .edge_joins
                    .iter()
                    .flat_map(|(_, j)| [Cell::Vertex(j.vertex), Cell::Edge(j.gone)]),
            )
            .chain(self.naming.merge_groups.iter().flat_map(|(_, g)| {
                g.absorbed
                    .iter()
                    .map(|&f| Cell::Face(f))
                    .chain(g.killed_edges.iter().map(|&e| Cell::Edge(e)))
                    .chain(g.killed_vertices.iter().map(|&v| Cell::Vertex(v)))
            }));
        for cell in killed {
            if !section(cell) && !unread.contains(&cell) {
                // The side that held it: the one holding what its end
                // became.
                let sides = self.listed();
                let at = lineage.joined(cell);
                let side = sides
                    .iter()
                    .find(|(_, b)| at.held_by(b))
                    .or(sides.first())
                    .map_or(PlaneSide::Above, |&(s, _)| s);
                return Err(FinishDesync::CellUnstated { side, cell });
            }
        }
        for (side, body) in self.listed() {
            let held = body
                .vertices()
                .map(|(v, _)| Cell::Vertex(v))
                .chain(body.edges().map(|(e, _)| Cell::Edge(e)))
                .chain(body.faces().map(|(f, _)| Cell::Face(f)));
            for cell in held {
                if !section(cell) && !images.contains(&cell) {
                    return Err(FinishDesync::CellUnstated { side, cell });
                }
            }
        }
        Ok(())
    }

    /// The sides that hold material, each with its body.
    fn listed(&self) -> Vec<(PlaneSide, &'a Body<T>)> {
        [
            (PlaneSide::Above, self.above),
            (PlaneSide::Below, self.below),
        ]
        .into_iter()
        .filter_map(|(side, body)| body.map(|b| (side, b)))
        .collect()
    }

    /// The split's two sides, `above` and `below`, and its naming, with
    /// the lineage they state.
    pub(in crate::splitting) fn of(
        above: Option<&'a Body<T>>,
        below: Option<&'a Body<T>>,
        naming: &'a SplitNaming,
    ) -> Self {
        Self {
            above,
            below,
            naming,
            lineage: Self::state(above, below, naming),
        }
    }

    /// What the split made of each operand cell
    /// ([`SplitResult::lineage`]).
    pub(in crate::splitting) fn lineage(&self) -> &crate::Lineage {
        &self.lineage
    }

    fn state(
        above: Option<&Body<T>>,
        below: Option<&Body<T>>,
        naming: &SplitNaming,
    ) -> crate::Lineage {
        use crate::lineage::{Descent, Division, Fate, roots};
        let bodies: Vec<&Body<T>> = [above, below].into_iter().flatten().collect();
        let section = |f: FaceKey| naming.holds_section(f);
        let joins: Vec<crate::EdgeJoin> = naming.edge_joins.iter().map(|&(_, j)| j).collect();
        // Each copied vertex, and each root of the edge and face rows, is
        // stated once.
        let stated = |lineage: crate::Lineage, cell: Cell, fate: Fate| {
            lineage
                .with(cell, fate)
                .unwrap_or_else(|e| unreachable!("the split states each cell once: {e:?}"))
        };
        let merged = naming
            .merge_groups
            .iter()
            .flat_map(|(_, g)| g.substitutions());
        let mut lineage = crate::Lineage::new()
            .through_fusions(&naming.vertex_fusions)
            .through_merges(merged)
            .through_joins(&joins)
            .one_cut(naming.on_the_cut());
        // A cell's copies, itself among them, each held by a side as the
        // side's fusions, merges and joins leave it.
        let held = |lineage: &crate::Lineage, cells: Vec<Cell>| -> Vec<Cell> {
            cells
                .into_iter()
                .filter(|&c| {
                    let at = lineage.joined(c);
                    bodies.iter().any(|b| at.held_by(b))
                })
                .collect()
        };
        // Each copied cell is held by its copies that a side holds: a side
        // whose part of its neighbourhood is flat solid holds none.
        let copied =
            |lineage: crate::Lineage, rows: Vec<(Cell, Cell)>, skip: &dyn Fn(Cell) -> bool| {
                let mut lineage = lineage;
                for root in roots(&rows).into_iter().filter(|&r| !skip(r)) {
                    let copies = held(&lineage, Descent::of(root, &rows).cells().collect());
                    // A cell no side holds a copy of is left unstated, so the
                    // carry refuses a record citing it (`CarryRefusal::Unmapped`).
                    if let Some(by) = crate::Holders::of(copies) {
                        lineage = stated(lineage, root, Fate::Held(by));
                    }
                }
                lineage
            };
        let cells = |rows: &[(VertexKey, VertexKey)]| -> Vec<(Cell, Cell)> {
            rows.iter()
                .map(|&(c, o)| (Cell::Vertex(c), Cell::Vertex(o)))
                .collect()
        };
        let edge_rows: Vec<(Cell, Cell)> = naming
            .edge_copies
            .rows()
            .iter()
            .map(|&(c, o)| (Cell::Edge(c), Cell::Edge(o)))
            .collect();
        let pieced = |c: Cell| match c {
            Cell::Edge(e) => naming
                .edge_pieces
                .rows()
                .iter()
                .any(|&(n, f)| n == e || f == e),
            _ => false,
        };
        lineage = copied(lineage, cells(naming.vertex_copies.rows()), &|_| false);
        lineage = copied(lineage, edge_rows.clone(), &pieced);
        for root in roots(naming.edge_pieces.rows()) {
            let (pieces, cuts) = crate::lineage::split_pieces(root, naming.edge_pieces.splits());
            // Each piece and the copies the cut made of it.
            let pieces: Vec<EdgeKey> = pieces
                .into_iter()
                .flat_map(|p| {
                    Descent::of(p, naming.edge_copies.rows())
                        .cells()
                        .collect::<Vec<_>>()
                })
                .collect();
            // Each vertex the cut minted between two pieces and the copies
            // it made of it, as the side holding it has it now: the section
            // edge it is inside of, where the merge took away the pieces
            // that it stood between.
            let minted = cuts
                .into_iter()
                .flat_map(|v| {
                    Descent::of(v, naming.vertex_copies.rows())
                        .cells()
                        .collect::<Vec<_>>()
                })
                .map(Cell::Vertex)
                .collect();
            let minted = held(&lineage, minted);
            lineage = stated(
                lineage,
                Cell::Edge(root),
                Fate::Divided(Division {
                    pieces: pieces.into_iter().map(Cell::Edge).collect(),
                    minted,
                    removed: Vec::new(),
                }),
            );
        }
        let fragments: Vec<(FaceKey, FaceKey)> = naming
            .face_fragments
            .rows()
            .iter()
            .copied()
            .filter(|&(new, from)| !section(new) && !section(from))
            // A fragment the join killed again is no piece: what it held
            // is its holder's, and a row dividing a face off it divides
            // it off that holder.
            .filter(|&(new, _)| naming.face_absorbed.get(new).is_none())
            .map(|(new, from)| (new, naming.face_absorbed.survivor(from)))
            .filter(|&(new, from)| new != from)
            .collect();
        for root in roots(&fragments) {
            let pieces: Vec<FaceKey> = Descent::of(root, &fragments).cells().collect();
            // The section chords the join minted dividing the face or one
            // of its fragments, each a side holds as its joins leave it.
            let minted: Vec<Cell> = naming
                .section_chords
                .rows()
                .iter()
                .filter(|&&(_, face)| naming.face_fragments.root(face) == root)
                .map(|&(chord, _)| Cell::Edge(chord))
                .filter(|&c| {
                    let at = lineage.joined(c);
                    bodies.iter().any(|b| at.held_by(b))
                })
                .collect();
            lineage = stated(
                lineage,
                Cell::Face(root),
                Fate::Divided(Division {
                    pieces: pieces.into_iter().map(Cell::Face).collect(),
                    minted,
                    removed: Vec::new(),
                }),
            );
        }
        lineage
    }
}

impl<T: crate::props::AtRestPolicy> SplitResult<T> {
    /// **What the split made of each operand cell** (D1), in the scratch
    /// keys both sides were carved from, read through each side's
    /// fusions, merges and joins: a vertex on the plane or an edge lying in
    /// it that the cut copied is held by each of its copies a side holds,
    /// itself among them (`SplitNaming::vertex_copies`,
    /// `SplitNaming::edge_copies`); an edge the cut split
    /// (`SplitNaming::edge_pieces`) or a face it divided
    /// (`SplitNaming::face_fragments`, the section faces excluded) is
    /// divided, exhaustively, into its pieces and the cells the cut
    /// minted between them. A face's minted cells are the section chords
    /// the join logged dividing it (`SplitNaming::section_chords`); a copy
    /// is stated by its copy row alone, never as a division's mint, and a
    /// fragment the join killed again (`SplitNaming::face_absorbed`) is no
    /// piece. An edge's minted cells are the vertices the cut minted
    /// between its pieces (`SplitNaming::edge_pieces`) and their copies, as
    /// recorded where each was minted. They do not depend on what became
    /// of the pieces: a side's merge can take away a seam that the cut
    /// crossed, and its joins then take the cut's vertex into the section's
    /// edge, which is the cell the touch there is on. One plane made every
    /// cell the cut minted, so two it minted on a record's two cells meet
    /// where the record puts them.
    #[must_use]
    pub fn lineage(&self) -> crate::Lineage {
        Sides::of(
            self.above.body().map(|b| &**b),
            self.below.body().map(|b| &**b),
            &self.naming,
        )
        .lineage()
        .clone()
    }
}

/// Mint-time naming facts of one split (M4 PR 3). Keys live in the
/// scratch arena both result bodies were carved from — `carve` clones,
/// so a key resolves in whichever side kept the entity (and only
/// there). Rows are historical: entries whose entity survived in
/// neither side (discarded scaffolding) simply resolve nowhere.
#[derive(Debug)]
pub struct SplitNaming {
    /// The section faces each side keeps, with their side, in section
    /// completion order. The join takes its pairs face by face, in the order
    /// the reduction's records first reach the faces, and each face's along
    /// its section, by recorded predicate verdicts: so the position is a
    /// function of the operand's arenas and the verdict vector (N4's
    /// covariance). A section polygon nested as a ring of another
    /// (`section_loops::nest`) has no face of its own and no row; the face
    /// that took it as a ring keeps its own row.
    pub sections: Vec<(FaceKey, PlaneSide)>,
    /// Chord-mef fragment rows: `(new face, divided-from face)` in
    /// mint order, call-time keys ([`crate::chord_join`]'s `ChordJoiner`
    /// log). Section faces appear here too (they are minted by the
    /// same mefs); consumers exclude the keys listed in `sections`.
    pub face_fragments: crate::lineage::FaceDivisions,
    /// The fragments the join killed again, `(killed face, face holding
    /// its region)` ([`crate::chord_join`]'s `ChordJoiner` log): a sliver
    /// its `kef` merged into a neighbour, a hole it made a ring. A face
    /// a fragment row names that a row here killed is no piece of the
    /// face it was divided from.
    pub face_absorbed: crate::lineage::Substitutions<FaceKey>,
    /// Every section chord the join minted, `(chord, face it divided)`,
    /// in mint order, call-time keys: each chord other than a copy of an
    /// edge lying in the plane ([`Self::edge_copies`]). A chord is one or
    /// the other where it is minted, never both.
    pub section_chords: crate::lineage::SectionChords,
    /// The crossing splits, `(split edge, vertex, new edge)` in mint
    /// order, call-time keys ([`crate::Body::split_edge`](crate::construction::Construct::split_edge) keeps the
    /// divided edge's key on the piece from its start), each checked as
    /// it was minted.
    pub edge_pieces: crate::lineage::EdgeSplits,
    /// Null-edge vertex copies `(copy, vertex it copies)` from the
    /// reduction's F9 records, in mint order, each checked as it was
    /// added: each coincident copy with the vertex it was minted at (the
    /// naming layer derives the copy's parentage through the original's
    /// birth record, [`crate::Minted::root`]). Which side holds which is
    /// not fixed — a copy stands for whichever piece its corner's arc
    /// holds — so consumers read a key's side from the body that holds
    /// it.
    pub vertex_copies: crate::lineage::VertexCopies,
    /// Edge copies `(copy, edge it copies)` the join minted, in mint
    /// order, each checked as it was added: each chord the join minted
    /// along an edge lying in the plane, where the edge stood in for the
    /// segment's other chord ([`crate::chord_join`]'s `ChordJoiner`
    /// log). A slit's or a ring's two edges over an edge are both its
    /// copies.
    pub edge_copies: crate::lineage::EdgeCopies,
    /// The joins each side ended with ([`crate::Body::join_edges`](crate::construction::Construct::join_edges)), in
    /// the order made, with the side whose body they were made on: each
    /// row's `vertex` and `gone` edge are dead there, and `kept` holds
    /// them (`docs/DESIGN.md`, maximal edges).
    pub edge_joins: Vec<(PlaneSide, crate::EdgeJoin)>,
    /// Killed edge → the edge it was split from, for each edge a side's
    /// merge or join killed that held a `SplitEdge` record: a kill takes its
    /// edge's birth record with it, and this is the lineage a joined
    /// edge's cover is read through to the operand edges it lies along.
    /// A copy of the records as they stood before the kills, not a list
    /// of mints: a join can kill a child before its parent
    /// ([`crate::provenance::Provenance::SplitEdge`] says why a copy is
    /// as acyclic as the records).
    pub joined_lineage: std::collections::BTreeMap<crate::entity::EdgeKey, crate::entity::EdgeKey>,
    /// Killed vertex → the edge its `SplitEdge` record says it was minted
    /// on, for each vertex a side's merge or join killed that held one: its
    /// copy on the other side can outlive it, and is a crossing of that
    /// edge.
    pub killed_crossings:
        std::collections::BTreeMap<crate::entity::VertexKey, crate::entity::EdgeKey>,
    /// The coplanar merges each side ended with
    /// ([`Body::merge_coplanar_faces`], [`end_maximal`]), in group
    /// order, with the side whose body they were made on: each group's
    /// `absorbed` faces and `killed_edges` are dead there and its
    /// `kept` face holds them. A section face a group absorbed keeps
    /// its row in [`Self::sections`].
    pub merge_groups: Vec<(PlaneSide, crate::merge_faces::MergedGroup)>,
    /// The curved groups each side's merge left unglued as outside its
    /// inventory ([`crate::MergeCoplanarOutcome::skipped`]), with their
    /// side: a run that would close its chart's full period, such as a
    /// two-piece cylinder wall cut across its axis. Those faces stay as
    /// the cut left them, their boundaries re-described ([`end_maximal`]).
    pub merge_skipped: Vec<(PlaneSide, crate::merge_faces::SkippedMerge)>,
    /// Which ring holds which island, in each side as it ends
    /// ([`end_maximal`]): `(ring, island)` for each of the side's plane
    /// pieces ([`Self::plane_pieces`]) whose outer loop lies in a ring of
    /// another, with the innermost such ring, read by the section nesting
    /// rule ([`section_loops::nest`]). A piece in no ring has no row.
    pub islands: Vec<(crate::entity::LoopKey, FaceKey)>,
    /// The fusions of a pinch's cones each side made
    /// ([`super::section_cones`]), `(dead, kept)` in the order their
    /// `kev`s ran, before the side's merges and joins: a dead vertex is
    /// held by the vertex that survives it, a copy as well as an
    /// original ([`Self::vertex_copies`]).
    pub vertex_fusions: crate::lineage::Fusions,
    /// The vertices the split decided on the plane: the operand vertices
    /// it decided ON and the crossings and tangencies it minted there
    /// ([`super::SplitReduction::on_vertices`]), in discovery order.
    pub on_vertices: Vec<crate::entity::VertexKey>,
}

/// A side's faces that hold part of the tool plane
/// ([`SplitNaming::plane_pieces`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanePieces {
    /// The operand faces the side's merges linked to the plane: each
    /// face, other than a section face, that a group holding a section
    /// kept or absorbed, read through [`SplitNaming::face_fragments`] to
    /// the operand face it descends from, and transitively each such
    /// face of a group that shares one.
    pub roots: std::collections::BTreeSet<FaceKey>,
    /// The faces those groups kept.
    pub kept: std::collections::BTreeSet<FaceKey>,
    /// The side's live faces that hold part of the plane: the kept faces,
    /// every section face, and every other piece of a linked operand face
    /// that no merge kept, in the body's face order.
    pub faces: Vec<FaceKey>,
}

impl SplitNaming {
    /// **The split's ON set**: [`Self::on_vertices`] and every copy of
    /// one a null edge made ([`Self::vertex_copies`]), the vertices by
    /// which a cell reaches the cut ([`crate::Lineage::on_the_cut`]).
    #[must_use]
    pub fn on_the_cut(&self) -> std::collections::BTreeSet<crate::entity::VertexKey> {
        self.on_vertices
            .iter()
            .flat_map(|&v| {
                crate::lineage::Descent::of(v, self.vertex_copies.rows())
                    .cells()
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Records one side's joins, with the side's `SplitEdge` records as
    /// they stood before the kills (`split_from`).
    pub(super) fn record_joins(
        &mut self,
        side: PlaneSide,
        split_from: &std::collections::BTreeMap<crate::entity::EdgeKey, crate::entity::EdgeKey>,
        joins: Vec<crate::EdgeJoin>,
    ) {
        crate::lineage::record_killed_lineage(
            &mut self.joined_lineage,
            split_from,
            joins.iter().map(|j| j.gone),
        );
        self.edge_joins.extend(joins.into_iter().map(|j| (side, j)));
    }

    /// Whether `face` is a section face, or the face a merge kept for a
    /// group that holds one: the faces whose boundary the cut drew.
    #[must_use]
    pub fn holds_section(&self, face: FaceKey) -> bool {
        self.minted_by_the_cut(face)
            || self.merge_groups.iter().any(|(_, g)| {
                g.kept == face && g.absorbed.iter().any(|&f| self.minted_by_the_cut(f))
            })
    }

    /// Whether the cut minted `face`'s key. A merge may have left the key
    /// an operand face's plane, so it does not say which plane `face` wears.
    fn minted_by_the_cut(&self, face: FaceKey) -> bool {
        self.sections.iter().any(|&(s, _)| s == face)
    }

    /// `side`'s faces in `body` that hold part of the tool plane, and the
    /// operand faces its merges linked to the plane ([`PlanePieces`]).
    /// The plane links a merge group that holds a section as an operand
    /// face links the groups that share it, so a piece of the plane is a
    /// section face, a face a linked group kept, or a piece of a linked
    /// operand face lying in the plane beside them.
    #[must_use]
    pub fn plane_pieces<T: Real>(&self, side: PlaneSide, body: &Body<T>) -> PlanePieces {
        let section = |f: FaceKey| self.minted_by_the_cut(f);
        let groups: Vec<(bool, FaceKey, std::collections::BTreeSet<FaceKey>)> = self
            .merge_groups
            .iter()
            .filter(|(s, _)| *s == side)
            .map(|(_, g)| {
                let cells = core::iter::once(g.kept).chain(g.absorbed.iter().copied());
                let holds = cells.clone().any(section);
                let roots = cells
                    .filter(|&c| !section(c))
                    .map(|c| self.face_fragments.root(c))
                    .collect();
                (holds, g.kept, roots)
            })
            .collect();
        let mut out = PlanePieces::default();
        let mut linked = vec![false; groups.len()];
        loop {
            let mut grew = false;
            for (i, (holds, kept, roots)) in groups.iter().enumerate() {
                if !linked[i] && (*holds || !roots.is_disjoint(&out.roots)) {
                    linked[i] = true;
                    grew = true;
                    out.kept.insert(*kept);
                    out.roots.extend(roots.iter().copied());
                }
            }
            if !grew {
                break;
            }
        }
        let kept_anywhere = |f: FaceKey| self.merge_groups.iter().any(|(_, g)| g.kept == f);
        out.faces = body
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| {
                out.kept.contains(&f)
                    || section(f)
                    || (!kept_anywhere(f) && out.roots.contains(&self.face_fragments.root(f)))
            })
            .collect();
        out
    }
}

/// Ends `side`'s `body` with maximal faces, except where a recorded skip
/// leaves a curved run unglued, and maximal edges (module docs,
/// *Maximal faces*): [`Body::merge_coplanar_faces`], which ends with the
/// join, its groups, skips and joins recorded in `naming`. A skipped
/// group's faces have their boundaries re-described against the
/// adjacency they keep, as the boolean's output stage re-describes its
/// skipped groups' boundaries.
///
/// # Errors
///
/// [`SplitFinishError::EdgeJoin`] where the merge's join refuses, and
/// [`SplitFinishError::Merge`] for every other refusal of the merge or
/// of the skipped faces' re-description. [`SplitFinishError::Desync`]
/// where the merge names a pending face: a side carved from a finished
/// operand has none.
pub(super) fn end_maximal<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    side: PlaneSide,
    naming: &mut SplitNaming,
    plane: geom::Frame<T>,
    tol: Tol,
) -> Result<(), SplitFinishError> {
    // Taken before the kills, which drop it (`SplitNaming::joined_lineage`).
    let split_from = crate::lineage::split_records(body);
    let crossed: Vec<(crate::entity::VertexKey, crate::entity::EdgeKey)> = body
        .vertices()
        .filter_map(|(v, _)| match body.vertex_provenance_of(v) {
            Some(crate::provenance::Provenance::SplitEdge { edge }) => Some((v, *edge)),
            _ => None,
        })
        .collect();
    let merged = body
        .merge_coplanar_faces(tol)
        .map_err(|error| match error {
            crate::MergeCoplanarError::Join { refusal } => {
                SplitFinishError::EdgeJoin { side, refusal }
            }
            error => SplitFinishError::Merge { side, error },
        })?;
    if !merged.pending.is_empty() {
        return Err(SplitFinishError::Desync(FinishDesync::MergePending {
            side,
        }));
    }
    let skipped_faces = merged.skipped.iter().flat_map(|s| s.faces.iter().copied());
    let boundary = crate::describe::boundary_edges(body, skipped_faces);
    if !boundary.is_empty() {
        let band = geom_core::Band::linear(tol).map_err(SplitFinishError::Band)?;
        crate::describe::describe_edges(
            body,
            boundary.iter().map(|&(_, e)| e),
            &merged.skipped,
            band,
            tol,
        )
        .map_err(|refusal| SplitFinishError::Merge {
            side,
            error: crate::MergeCoplanarError::of_kept_boundary(&boundary, refusal),
        })?;
    }
    // A section loop that meets a wall's wrap edge at one vertex can leave
    // that edge between two faces of the wall. The merge reads the flag to
    // glue across it, and one it leaves comes to rest as an ordinary image.
    body.rest_parted_wrap_edges(tol)?;
    naming.killed_crossings.extend(
        crossed
            .into_iter()
            .filter(|&(v, _)| body.get_vertex(v).is_none()),
    );
    crate::lineage::record_killed_lineage(
        &mut naming.joined_lineage,
        &split_from,
        merged
            .groups
            .iter()
            .flat_map(|g| g.killed_edges.iter().copied()),
    );
    naming
        .merge_groups
        .extend(merged.groups.into_iter().map(|g| (side, g)));
    naming
        .merge_skipped
        .extend(merged.skipped.into_iter().map(|s| (side, s)));
    naming.record_joins(side, &split_from, merged.joins);
    record_islands(body, side, naming, plane, tol)
}

/// Records which ring of `side`'s finished plane pieces holds which
/// other piece ([`SplitNaming::islands`]), by the section nesting rule
/// over the rings and the pieces' outer loops. It decides only where the
/// side holds a ring and two pieces, the one case a ring's part of the
/// plane can border a piece other than its own.
///
/// # Errors
///
/// [`SplitFinishError::NestingContradiction`] where two rings each read
/// as enclosing the other around an island; [`SplitFinishError::Desync`]
/// where a loop does not walk.
fn record_islands<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    side: PlaneSide,
    naming: &mut SplitNaming,
    plane: geom::Frame<T>,
    tol: Tol,
) -> Result<(), SplitFinishError> {
    let pieces = naming.plane_pieces(side, body).faces;
    let mut rings = Vec::new();
    let mut outlines = Vec::with_capacity(pieces.len());
    for &f in &pieces {
        let face = body.get_face(f).ok_or(unresolved(EntityId::Face(f)))?;
        rings.extend(face.rings.iter().map(|&r| (r, r)));
        outlines.push((f, face.outer));
    }
    if rings.is_empty() || pieces.len() < 2 {
        return Ok(());
    }
    let band = geom_core::Band::linear(tol).map_err(SplitFinishError::Band)?;
    let side_plane = section_loops::section_frame(plane, side);
    let nesting =
        section_loops::nest(body, rings, outlines, side_plane, band, None).map_err(|fault| {
            match fault {
                section_loops::NestFault::Torn(key) => {
                    SplitFinishError::Desync(FinishDesync::Unresolved(key))
                }
                section_loops::NestFault::Contradiction(island) => {
                    SplitFinishError::NestingContradiction { hole: island }
                }
            }
        })?;
    for (ring, held) in nesting.regions {
        naming
            .islands
            .extend(held.into_iter().map(|island| (ring, island)));
    }
    Ok(())
}

impl Default for SplitNaming {
    // Each lineage list names itself where it is made (`LineageRows`).
    fn default() -> Self {
        Self {
            sections: Default::default(),
            face_fragments: crate::lineage::FaceDivisions::new(
                crate::lineage::LineageRows::FaceDivisions,
            ),
            face_absorbed: crate::lineage::Substitutions::new(
                crate::lineage::LineageRows::Substitutions,
            ),
            section_chords: crate::lineage::SectionChords::new(),
            edge_pieces: crate::lineage::EdgeSplits::new(
                crate::lineage::LineageRows::EdgeDivisions(None),
            ),
            vertex_copies: crate::lineage::VertexCopies::new(
                crate::lineage::LineageRows::VertexCopies,
            ),
            edge_copies: crate::lineage::EdgeCopies::new(crate::lineage::LineageRows::EdgeCopies),
            edge_joins: Default::default(),
            joined_lineage: Default::default(),
            killed_crossings: Default::default(),
            merge_groups: Default::default(),
            merge_skipped: Default::default(),
            islands: Default::default(),
            vertex_fusions: crate::lineage::Fusions::new(crate::lineage::LineageRows::Fusions),
            on_vertices: Default::default(),
        }
    }
}

/// What [`SplitFinishError::Desync`] found: the scratch body, or the
/// finish's records of it, in a state the steps before it do not leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinishDesync {
    /// A key the finish was reading does not resolve.
    Unresolved(Unresolved),
    /// The coplanar merge a side ends with left pending faces.
    MergePending {
        /// The side whose merge left them.
        side: PlaneSide,
    },
    /// A null edge's record names no copy of the vertex it stands at.
    NullEdgeUncopied {
        /// The vertex.
        vertex: VertexKey,
    },
    /// A completed section's face is bounded by neither of the section's
    /// two loops.
    SectionLoops {
        /// The section's null face.
        face: FaceKey,
    },
    /// A completed section's below loop holds a lone vertex, not a cycle.
    LoopNotACycle {
        /// The section's null face.
        face: FaceKey,
    },
    /// A cut body with a completed section leaves no shell on one side.
    SideEmpty {
        /// The side with no shell.
        side: PlaneSide,
    },
    /// An uncut body's solid holds no shell.
    NoShell {
        /// The solid.
        solid: SolidKey,
    },
    /// The scratch body holds more than one solid: [`super::split`]
    /// files every shell under one before the finish runs.
    SolidsUnmerged {
        /// How many it holds.
        solids: usize,
    },
    /// A side holding two or more copies of an edge lying in the plane
    /// took one of them into a face by its coplanar merge: a copy bounds
    /// a face of the cut and a wall leaving the plane, and one the merge
    /// killed leaves its partner on the merged face's line, a touch no
    /// record states.
    CoincidentMerged {
        /// The copied edge, in the scratch body's keys.
        edge: EdgeKey,
    },
    /// Two copies of an edge lying in the plane are one edge on their
    /// side, read through the side's joins.
    CoincidentOneCell {
        /// The two edges, in the side's keys.
        edges: [EdgeKey; 2],
    },
    /// A side holds, or held before its fusions, merges and joins, a cell
    /// the split's lineage does not account for: no operand cell's fate
    /// names it (held, a copy, a piece, or a cell the cut minted in a
    /// division), read through those fusions, merges and joins, and it is
    /// no section face.
    CellUnstated {
        /// The side holding it; for a cell a side's fusion, merge or join
        /// killed, the side holding what that cell became.
        side: PlaneSide,
        /// The cell, in the side's keys.
        cell: Cell,
    },
}

impl core::fmt::Display for FinishDesync {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unresolved(unresolved) => write!(f, "in the body being split, {unresolved}"),
            Self::MergePending { side } => write!(
                f,
                "the merge of the piece on the {} side of the plane left pending faces",
                side.word()
            ),
            Self::NullEdgeUncopied { vertex } => write!(
                f,
                "a null edge's record names no copy of vertex {vertex}, where it stands"
            ),
            Self::SectionLoops { face } => write!(
                f,
                "cut face {face} is bounded by neither of its section's loops"
            ),
            Self::LoopNotACycle { face } => write!(
                f,
                "the loop under cut face {face} holds a lone vertex where the cut's \
                 outline runs"
            ),
            Self::SideEmpty { side } => write!(
                f,
                "the cut leaves no shell on the {} side of the plane",
                side.word()
            ),
            Self::NoShell { solid } => write!(f, "solid {solid} holds no shell"),
            Self::SolidsUnmerged { solids } => write!(
                f,
                "the body being cut holds {solids} solids where its shells were filed \
                 under one"
            ),
            Self::CoincidentMerged { edge } => write!(
                f,
                "a merge of coplanar faces took into a face one of the copies the cut made of \
                 edge {edge}, which lies in its plane"
            ),
            Self::CoincidentOneCell { edges } => write!(
                f,
                "the cut's coincident edges {edges} are one edge on their side",
                edges = geom_core::prose::List(edges)
            ),
            Self::CellUnstated { side, cell } => write!(
                f,
                "the piece on the {} side of the plane holds {cell}, which the cut's \
                 statement of what it made of each cell does not name",
                side.word()
            ),
        }
    }
}

/// Typed failure of the finish step.
#[derive(Debug, Clone)]
pub enum SplitFinishError {
    /// The body to split holds no solid, so there is nothing to cut. A
    /// caller reaches it by handing [`super::split`] an empty body.
    EmptyOperand,
    /// A component consists only of section faces, so it bounds no
    /// volume (a kernel bug: the join's area certificate refuses every
    /// zero-area section that is no slit trace before the finish runs).
    /// No degenerate body is ever emitted.
    DegenerateSide {
        /// The offending shell (in the discarded scratch body).
        shell: ShellKey,
        /// Which side it claimed.
        side: PlaneSide,
    },
    /// One shell carries both above- and below-section faces (a kernel
    /// bug).
    TornComponent {
        /// The offending shell.
        shell: ShellKey,
    },
    /// A component has no section face and no off-plane vertex or
    /// curved edge to classify by ([`shell_side`]), cut or uncut: a shell
    /// lying wholly in the plane, which bounds no volume, so no finished
    /// operand holds one (a kernel bug).
    UnclassifiableComponent {
        /// The offending shell.
        shell: ShellKey,
    },
    /// The scratch body, or the finish's own records of it, is not what
    /// the finish left there (a kernel bug).
    Desync(FinishDesync),
    /// Carving a side out of the cut body refused ([`crate::carve::carve`];
    /// a kernel bug).
    Carve(CarveError),
    /// A lineage list refused a row the finish appended (a kernel bug).
    /// Each stage of the split carries the list's one refusal in its own
    /// error, as the reduction and the join do.
    LineageRow(crate::lineage::RowRefusal),
    /// An underlying Euler/structural operation refused.
    Euler(EulerOpError),
    /// The run's tolerance could not produce a classification band
    /// (absurd ε) — the section-boundary description pass classifies.
    Band(geom_core::BandError),
    /// Describing a section-boundary edge escalated on the wedge between
    /// its two faces — the dihedral at its witness, or a decision of the
    /// whole-edge fold at a station ([`crate::edge_wedge()`]), each tagged
    /// with the rung that raised it: indeterminate geometry at the
    /// section boundary refuses typed, never guesses a description.
    WedgeEscalated {
        /// The section-boundary edge.
        edge: EdgeKey,
        /// The deciding reading's escalation.
        escalation: geom_brep::WedgeEscalation,
    },
    /// A section-boundary edge's dihedral has no reading at a spline face
    /// it bounds: the face has no image of the edge in its chart, or no
    /// one normal at the edge's witness, as the boolean's seam describer
    /// refuses it ([`crate::EdgeDescribeFailure::Unplaced`],
    /// [`crate::EdgeDescribeFailure::Crease`]).
    Undescribed {
        /// The section-boundary edge.
        edge: EdgeKey,
        /// Why.
        failure: crate::EdgeDescribeFailure,
    },
    /// Whether a section corner at a pinch holds another side of its
    /// loop, read to fuse the pinch's cones on a side
    /// ([`super::section_cones`]), escalated. No input is known to reach
    /// it: two sides of different cones within the band of one line at
    /// the pinch refuse earlier, in the boolean that made the pinch
    /// (`VertexFaceRead::Plane`, `geom_brep::EntersRead::Enters`) or in the reduction
    /// ([`super::SplitReduceError::SectionGermsEscalated`]), or read
    /// decided. Guarded by
    /// `split_through_a_union_pinch::no_tilt_in_the_band_reaches_the_cone_corner_escalation`,
    /// which goes red at a witness.
    ConeCornerEscalated {
        /// The corner's vertex.
        vertex: VertexKey,
        /// The deciding reading's diagnostic.
        source: geom_core::Indeterminate,
    },
    /// A corner of the cut where pieces of the solid touch could not be
    /// read to fuse the pinch's cones ([`super::section_cones`]): a side
    /// of it has no departure read (its edge has no certified curve), or
    /// its face no normal there.
    ConeCornerUnread {
        /// The corner's vertex.
        vertex: VertexKey,
    },
    /// The plane did not cut the operand, every vertex reads on it, and
    /// which side its material lies on escalated: no curved edge's
    /// midpoint reads definitely off the plane and one reads in band.
    WholeBodySideEscalated {
        /// The curved edge whose reading the refusal rests on.
        edge: EdgeKey,
        /// Its diagnostic (`SplitFinishRead::EdgeSide`).
        diag: geom_core::Indeterminate,
    },
    /// A section-boundary edge's line chord, between vertices the split
    /// read on the plane or the operand placed on its faces, reads within
    /// the band of a surface it lies on, and not clearly on it, where the
    /// edge is described or restated in a section chart
    /// ([`crate::merge_faces::edge_on_faces_reading`]).
    EdgeOnFacesEscalated {
        /// The section-boundary edge.
        edge: EdgeKey,
        /// The residual's diagnostic.
        diag: geom_core::Indeterminate,
    },
    /// A section-boundary edge read smooth at its witness and a corner
    /// at a station of the must-carry rule
    /// ([`geom_brep::MustCarryRefusal::Refuted`],
    /// [`geom_brep::MustCarryRefusal::Mixed`]): the readings disagree,
    /// so the split refuses rather than choose a description.
    SmoothJoinRefuted {
        /// The section-boundary edge.
        edge: EdgeKey,
        /// The readings that disagree, where one station reads smooth or
        /// the contact reader disagrees with them; `None` where every
        /// station reads a corner.
        mixed: Option<geom_brep::MixedStations>,
    },
    /// Which way a section loop turns about its chart normal is not
    /// read, so neither is the section face's material side (`unread`),
    /// or (`None`) the loop encloses nothing or carries an edge the
    /// winding does not read (`crate::loop_winding::Unwound`).
    SectionWindingUndecided {
        /// The null face the section loop bounds.
        face: FaceKey,
        /// Why its turn is not read, and how near.
        unread: Option<crate::LoopTurnUnread>,
    },
    /// The plane is tangent to a curved face along the section's
    /// boundary with the two faces' materials OPPOSED: a wedge end the
    /// cut would leave, [`KnifeEdge`]. (A cut piece lies on one side of
    /// the plane, so the end it can reach is the cusp, wedge 0.) A π
    /// seam (materials aligned) cuts. The reduction refuses the same
    /// contact first wherever it reads the wall tangent at an ON vertex
    /// ([`super::SplitReduceError::KnifeEdge`]); this read, of the edge
    /// itself over its stations, is the one left where the two decide
    /// differently.
    KnifeEdge(KnifeEdge),
    /// Two section loops each read as enclosing the other around a hole
    /// or an island: they were decided disjoint, and disjoint loops
    /// cannot (kernel bug, loudly).
    NestingContradiction {
        /// The hole's section face (in the discarded scratch body), or
        /// the island's plane piece (in its side's body).
        hole: FaceKey,
    },
    /// An arc of the operand a slit runs over, read in the plane by its
    /// ends' neighbourhoods, whose carrier the crossing reading did not
    /// read lying in the plane (`Pose::Lies`): a window at an end, or a
    /// touch. The slit's record would cite no decision that puts the arc
    /// there, so the split refuses rather than read the arc's ends for it.
    ArcNotReadInPlane {
        /// The arc (in the operand's keys).
        edge: EdgeKey,
    },
    /// A hole of the section no outline is decided to enclose
    /// ([`super::UnplacedHole`], each hole its section face in the
    /// discarded scratch body).
    UnplacedHole(super::UnplacedHole<FaceKey>),
    /// A slit trace's slit, read definitely, lies in no section region of
    /// its side: no outline holds a vertex of it, or the innermost one
    /// that does has it in a ring (`in_hole`), or it lies on a loop. The slit lies on edges its side's material
    /// wraps round, which a section region of that side covers, so this
    /// is a kernel defect.
    SlitUnplaced {
        /// The slit's face (in the discarded scratch body).
        slit: FaceKey,
        /// Whether a hole held it, or its boundary met it, rather than no
        /// outline holding it.
        in_hole: bool,
    },
    /// Which section face holds a slit trace's slit cannot be read: a
    /// vertex of it read against a loop of its side's section escalated,
    /// or the walk cannot read that loop ([`point_in_loop`]). No input is
    /// known to reach it: a keel end within the band of a bore, the
    /// near case, escalates in the operand's own Boolean first.
    SlitHoming {
        /// The slit's face (in the discarded scratch body).
        slit: FaceKey,
        /// The walk's refusal.
        error: crate::PointInLoopError,
    },
    /// A cell of a side is not read in that side's closed half-space
    /// ([`held_in_half_spaces`]): the side holds material decided across
    /// the plane, or a cell no reading vouches for ([`HalfSpaceReading`])
    /// (a kernel bug: the
    /// sides are sorted by the reduce's verdicts, which put every cell
    /// of a shell on one side). `side` is the side that holds it.
    CellOffItsSide {
        /// The side holding the cell.
        side: PlaneSide,
        /// The cell, in the discarded scratch body's keys.
        cell: EntityId,
        /// What was read of it.
        reading: HalfSpaceReading,
    },
    /// A finished side fails tier 2 ([`crate::validate_closed`]): a
    /// split never returns a body that is not a closed solid. Reached
    /// by a kernel defect: [`super::split`]'s operand is a finished body.
    /// `side` is in the caller's orientation.
    ResultInvalid {
        /// The side whose body failed.
        side: PlaneSide,
        /// The validator's findings.
        errors: Vec<crate::validate::ValidationError>,
    },
    /// A contact record of the operand does not carry onto the sides
    /// through the split's lineage
    /// ([`crate::ContactRecords::carried_through`]).
    Carry {
        /// The carry's refusal.
        refusal: CarryRefusal,
    },
    /// The containment door refused to place an operand vertex decided
    /// ON the plane, with one run on its side, against a section face of
    /// that side ([`Sides::minted_contacts`]).
    OnVertexUnplaced {
        /// The vertex.
        vertex: VertexKey,
        /// The section face.
        face: FaceKey,
        /// The door's refusal.
        error: crate::contain::ContainError,
    },
    /// A side, sorted into its solids, is not a finished body
    /// ([`crate::AtRestPolicy::finish`], the gate the Boolean's result
    /// passes): every finding, each read through its family. `side` is
    /// in the caller's orientation.
    ResultNotAtRest {
        /// The side whose body failed.
        side: PlaneSide,
        /// The finish's findings.
        findings: crate::NotFinished,
    },
    /// A side's gate read a recorded pair of it in the band
    /// ([`crate::NotFinished::census_escalation`]): every finding is
    /// such a reading, and `escalation` is the first. `side` is in the
    /// caller's orientation.
    ResultEscalated {
        /// The side whose gate escalated.
        side: PlaneSide,
        /// The decision, its predicate and margin.
        escalation: crate::CensusEscalation,
        /// Every finding, each an in-band reading.
        findings: crate::NotFinished,
    },
    /// The join a side ends with ([`crate::Body::join_edges`](crate::construction::Construct::join_edges)) refused
    /// on that side's body.
    EdgeJoin {
        /// The side whose join refused.
        side: PlaneSide,
        /// Why the join refused, typed and keyless.
        refusal: crate::JoinRefusal,
    },
    /// The coplanar merge a side ends with ([`end_maximal`]) refused on
    /// that side's body.
    Merge {
        /// The side whose merge refused.
        side: PlaneSide,
        /// Why the merge refused.
        error: crate::MergeCoplanarError,
    },
}

/// What helps where a piece is too small for its volume's sign to be read.
const SMALL_PIECE_RECOURSE: &str = "Recourse: move the split plane so that the piece is larger";

impl SplitFinishError {
    /// **A side its finish refused**: the escalation it is where every
    /// finding reads a recorded pair in the band
    /// ([`Self::ResultEscalated`]), and otherwise every finding
    /// ([`Self::ResultNotAtRest`]).
    pub(super) fn at_rest(side: PlaneSide, findings: crate::NotFinished) -> Self {
        match findings.census_escalation() {
            Some(escalation) => Self::ResultEscalated {
                side,
                escalation,
                findings,
            },
            None => Self::ResultNotAtRest { side, findings },
        }
    }
}

/// **What a side's cell read against its half-space**
/// ([`SplitFinishError::CellOffItsSide`]).
#[derive(Debug, Clone)]
pub enum HalfSpaceReading {
    /// A vertex the reduce placed on the other side.
    Verdict(PlaneSide),
    /// A vertex the reduce recorded no verdict for.
    Unrecorded,
    /// A curved edge's mid-parameter point, its offset decided across
    /// the plane.
    Point(geom_core::MarginDiag),
    /// A curved edge with both ends ON whose middle is not decided on the
    /// side, on a spline whose reach is decided across the plane or a
    /// carrier no reading here places.
    Unvouched,
    /// An edge with no certified carrier to read.
    Uncertified,
    /// A face neither ruled nor a spline wall with a vertex or an edge
    /// decided off the plane, whose reach along the normal is not read
    /// clear of the plane on the side's side, or which has no surface to
    /// read.
    Reach,
}

impl From<CarveError> for SplitFinishError {
    fn from(e: CarveError) -> Self {
        Self::Carve(e)
    }
}

impl From<EulerOpError> for SplitFinishError {
    fn from(e: EulerOpError) -> Self {
        Self::Euler(e.from_driver())
    }
}

/// The finish's refusal for a section-boundary edge whose description
/// on a carrier of kind `carrier` the attachment gate refused, at the
/// describe pass or at a section re-chart: the edge's own reading on its
/// faces where [`crate::merge_faces::edge_on_faces_reading`] finds one,
/// and otherwise the Euler operation's.
fn of_attachment(
    edge: EdgeKey,
    carrier: geom::CurveKind,
    refusal: EulerOpError,
) -> SplitFinishError {
    match crate::merge_faces::edge_on_faces_reading(carrier, &refusal) {
        Some(diag) => SplitFinishError::EdgeOnFacesEscalated { edge, diag },
        None => refusal.into(),
    }
}

/// A section re-chart, each `restated` edge re-described on its own
/// stored carrier and interval ([`Body::rechart_restating`]), its
/// refusal for one of them read as [`of_attachment`] reads it on that
/// edge's carrier.
pub(in crate::splitting) fn rechart_section<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    charts: Vec<Rechart<T>>,
    restated: &[(EdgeKey, geom_brep::EdgeDescriptionSpec<T>)],
    tol: Tol,
) -> Result<(), SplitFinishError> {
    body.rechart_restating(
        crate::policy_lane::KernelSite::SectionRechart,
        charts,
        restated,
        tol,
    )
    .map(drop)
    .map_err(|refusal| {
        let edge = match &refusal {
            EulerOpError::DescriptionUncertified {
                edge: crate::EdgeSubject::Keyed(edge),
                ..
            } => *edge,
            _ => return refusal.into(),
        };
        let carrier = restated
            .iter()
            .any(|(e, _)| *e == edge)
            .then(|| body.edge(edge))
            .flatten()
            .and_then(crate::live::EdgeView::certified)
            .map(|curve| curve.carrier().kind());
        match carrier {
            Some(kind) => of_attachment(edge, kind, refusal),
            None => refusal.into(),
        }
    })
}

impl SplitFinishError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use core::fmt::Display as _;
        use geom_brep::recourse::{defect_ended, read_at};
        match self {
            Self::EmptyOperand => write!(
                f,
                "the body to split holds no solid, so there is nothing to cut. Recourse: \
                 split a body that holds a solid"
            ),
            Self::DegenerateSide { side, .. } => {
                write!(
                    f,
                    "the piece on the {} side of the plane bounds no volume: it holds only \
                     section faces",
                    side.word()
                )?;
                defect_ended(f, at)
            }
            Self::TornComponent { shell } => {
                write!(f, "component {shell} carries section faces of both sides")?;
                defect_ended(f, at)
            }
            Self::UnclassifiableComponent { shell } => {
                write!(
                    f,
                    "component {shell} lies wholly in the plane, so it bounds no volume \
                     and has no side"
                )?;
                defect_ended(f, at)
            }
            Self::Desync(what) => {
                write!(f, "{what}")?;
                defect_ended(f, at)
            }
            Self::Carve(e) => {
                write!(
                    f,
                    "a side could not be carved out of the cut body, where {e}"
                )?;
                defect_ended(f, at)
            }
            Self::LineageRow(row) => {
                write!(f, "{}", row.refused_by("split"))?;
                defect_ended(f, at)
            }
            Self::Euler(e) => write!(f, "an Euler operation refused: {}", read_at(e, at)),
            Self::Band(e) => write!(f, "{e}"),
            Self::WedgeEscalated { escalation, .. } => {
                let diag = escalation.diag();
                let question = match escalation.rung() {
                    geom_brep::WedgeRung::Normal => {
                        "whether a spline face along the cut has one normal there"
                    }
                    geom_brep::WedgeRung::Image => {
                        "where along a spline face's chart the cut lies, which the kernel does \
                         not yet read"
                    }
                    geom_brep::WedgeRung::Span => {
                        "whether a spline face along the cut meets its neighbour the same way \
                         between the points it is read at, which its normal bound does not carry there"
                    }
                    geom_brep::WedgeRung::Arm | geom_brep::WedgeRung::Wedge => {
                        "the angle between two faces along the cut"
                    }
                    geom_brep::WedgeRung::Sign => {
                        "whether two faces along the cut meet at a convex or a concave corner"
                    }
                    geom_brep::WedgeRung::Pairing => {
                        return write!(
                            f,
                            "{}",
                            geom_brep::recourse::undecided_at(
                                &diag,
                                geom_brep::MATERIAL_PAIRING_CLAUSE,
                                at.map(|at| {
                                    geom_brep::MATERIAL_PAIRING.recourse(
                                        geom_brep::recourse::RefusedArm::Undecided(&diag),
                                        at,
                                    )
                                }),
                            )
                        );
                    }
                    geom_brep::WedgeRung::Bend => {
                        "whether two faces touching along the cut curve apart there or share \
                         their curvature"
                    }
                    geom_brep::WedgeRung::End => {
                        "whether two faces touching along the cut close a cusp or a slit"
                    }
                };
                let at_station = escalation
                    .station()
                    .map_or_else(String::new, |i| format!(" at sample {i}"));
                if escalation.rung().is_chart_limit() {
                    // A limit of the kernel's chart reading: no lever of
                    // the cut moves it.
                    return geom_brep::recourse::undecided_at(
                        &diag,
                        format_args!("{question}{at_station}"),
                        at.and_then(|at| escalation.limit_ending(at)),
                    )
                    .fmt(f);
                }
                diag.undecided(
                    format_args!("{question}{at_station}"),
                    diag.lever_ending(super::SPLIT_COINCIDENCE_RECOURSE),
                )
                .fmt(f)
            }
            Self::Undescribed { failure, .. } => write!(
                f,
                "an edge of the cut cannot be described against the two faces it lies \
                 between: {}{}",
                failure.clause(),
                crate::merge_faces::undescribed_ending(None, false, at)
            ),
            Self::ConeCornerEscalated { source, .. } => source
                .undecided(
                    "whether a corner of the cut, where pieces of the solid touch, overlaps \
                     another",
                    source.lever_ending(super::SPLIT_COINCIDENCE_RECOURSE),
                )
                .fmt(f),
            Self::ConeCornerUnread { .. } => write!(
                f,
                "a corner of the cut, where pieces of the solid touch, has a side whose \
                 direction cannot be read, so whether it overlaps another cannot be \
                 decided. {}",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING
            ),
            Self::WholeBodySideEscalated { diag, .. } => diag
                .undecided(
                    "which side of the plane a solid the plane does not cut lies on",
                    diag.lever_ending(super::SPLIT_COINCIDENCE_RECOURSE),
                )
                .fmt(f),
            Self::EdgeOnFacesEscalated { diag, .. } => {
                crate::merge_faces::edge_on_plane_refusal(diag).fmt(f)
            }
            Self::SmoothJoinRefuted {
                mixed: Some(stations),
                ..
            } => write!(
                f,
                "along an edge the cut leaves between two faces, {stations}. {}",
                stations.ending(
                    format_args!("Recourse: {}", super::SPLIT_COINCIDENCE_RECOURSE),
                    geom_core::KERNEL_DEFECT_ENDING,
                )
            ),
            Self::SmoothJoinRefuted { mixed: None, .. } => write!(
                f,
                "two faces along the cut meet smoothly at the middle of their shared edge \
                 but at a corner at every station along it, so the split cannot say what \
                 that edge is. Recourse: {}",
                super::SPLIT_COINCIDENCE_RECOURSE
            ),
            Self::SectionWindingUndecided {
                unread: Some(unread),
                ..
            } => unread
                .written(Some(super::SPLIT_COINCIDENCE_RECOURSE), at)
                .fmt(f),
            Self::SectionWindingUndecided { unread: None, .. } => write!(
                f,
                "which side of a cut face is material cannot be read: its outline has \
                 an edge whose winding the kernel does not read (spiric edges pinched \
                 near a torus's inner equator, or a spline edge whose area it cannot \
                 enclose), or is a single point or not drawn yet. Recourse: {}",
                super::SPLIT_COINCIDENCE_RECOURSE
            ),
            Self::NestingContradiction { hole } => {
                write!(
                    f,
                    "two cut faces each read as enclosing the other around hole {hole}"
                )?;
                defect_ended(f, at)
            }
            Self::UnplacedHole(hole) => write!(
                f,
                "{}. Recourse: {}",
                hole.reason(),
                super::SPLIT_COINCIDENCE_RECOURSE
            ),
            Self::SlitUnplaced {
                slit,
                in_hole: false,
            } => {
                write!(
                    f,
                    "edges lying in the cut, wrapped round at every end by the material \
                     across them, leave a slit {slit} that no cut face encloses"
                )?;
                defect_ended(f, at)
            }
            Self::SlitUnplaced {
                slit,
                in_hole: true,
            } => {
                write!(
                    f,
                    "edges lying in the cut, wrapped round at every end by the material \
                     across them, leave a slit {slit} inside or against a hole of the \
                     cut face around it"
                )?;
                defect_ended(f, at)
            }
            Self::ArcNotReadInPlane { .. } => write!(
                f,
                "an arc lying in the cut, which the material across it wraps, was not read \
                 lying in the plane along its whole span, so the two edges the cut leaves \
                 along it have no decision to record. Recourse: {}",
                super::SPLIT_COINCIDENCE_RECOURSE
            ),
            Self::OnVertexUnplaced { .. } => write!(
                f,
                "a corner of the body lying in the cut, its faces all on one side, could not \
                 be placed against a cut face on its side. Recourse: {}",
                super::SPLIT_COINCIDENCE_RECOURSE
            ),
            Self::SlitHoming { error, .. } => error.render_as(
                f,
                "placing a slit an edge in the cut leaves",
                "which cut face holds a slit an edge in the cut leaves",
                super::SPLIT_COINCIDENCE_RECOURSE,
            ),
            Self::KnifeEdge(k) => write!(f, "{k}"),
            Self::EdgeJoin { side, refusal } => {
                write!(
                    f,
                    "the piece on the {} side of the plane: {}",
                    side.word(),
                    read_at(refusal, at)
                )
            }
            Self::Merge { side, error } => write!(
                f,
                "the piece on the {} side of the plane: {}",
                side.word(),
                read_at(error, at)
            ),
            Self::Carry { refusal } => refusal.write_at_a_door(f),
            Self::ResultEscalated {
                side, escalation, ..
            } => escalation
                .cause
                .undecided(
                    format_args!(
                        "on the {} side of the plane, {}",
                        side.word(),
                        escalation.decision.subject()
                    ),
                    escalation.recourse(),
                )
                .fmt(f),
            Self::ResultNotAtRest { side, findings } => {
                write!(
                    f,
                    "the piece on the {} side of the plane is not a finished body, so no body is \
                     returned: ",
                    side.word()
                )?;
                match findings.as_slice() {
                    // The operand's own sign was read, so what a curved
                    // face's quadrature does not reach is how small the
                    // plane left the piece, and the plane is a lever.
                    [
                        crate::ValidationError::VolumeSignUnresolved {
                            limit: limit @ crate::props::SignLimit::Quadrature,
                            volume,
                            ..
                        },
                    ] => limit.unread_volume(f, *volume, SMALL_PIECE_RECOURSE),
                    _ => write!(f, "{}", read_at(findings, at)),
                }
            }
            Self::CellOffItsSide {
                side,
                cell,
                reading,
            } => {
                write!(
                    f,
                    "the piece on the {} side of the plane holds {cell}, which {}",
                    side.word(),
                    match reading {
                        HalfSpaceReading::Verdict(_) => {
                            "the plane's classification placed on the other side".to_owned()
                        }
                        HalfSpaceReading::Unrecorded => {
                            "the plane's classification never placed".to_owned()
                        }
                        HalfSpaceReading::Point(_) => "reaches across the plane".to_owned(),
                        HalfSpaceReading::Unvouched => {
                            "runs off the plane between two ends on it, along a curve no \
                             reading here places"
                                .to_owned()
                        }
                        HalfSpaceReading::Uncertified => "has no certified curve".to_owned(),
                        HalfSpaceReading::Reach => {
                            "is not read clear of the plane on that side".to_owned()
                        }
                    }
                )?;
                defect_ended(f, at)
            }
            Self::ResultInvalid { side, errors } => match errors.as_slice() {
                [first, ..] => write!(
                    f,
                    "the piece on the {} side of the plane is not a closed solid ({} \
                     finding(s)); the first: {}",
                    side.word(),
                    errors.len(),
                    // reads-at: at_rest — the piece's finding is the at-rest gate's
                    read_at(first, geom_brep::recourse::at_rest(at)),
                ),
                [] => write!(
                    f,
                    "the piece on the {} side of the plane is not a closed solid. {}",
                    side.word(),
                    geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                ),
            },
        }
    }
}

geom_brep::ended_by_write!(SplitFinishError);

impl std::error::Error for SplitFinishError {}

/// The finish step (module docs). Consumes the joined scratch body
/// inside `red` and the completed sections; returns both sides.
///
/// # Errors
///
/// [`SplitFinishError`]; the scratch body is discarded on `Err` (the
/// operand was never touched).
pub(super) fn split_finish<T: Decide + crate::props::AtRestPolicy>(
    red: SplitReduction<T>,
    completed: &[CompletedSection],
    joined: super::join::JoinRows,
    solids: Option<&super::OperandSolids>,
    tol: Tol,
) -> Result<RawSplit<T>, SplitFinishError> {
    // **The phase boundary, asserted.** The reduce and join phases
    // hold their scope on this same body through the one guardless
    // pair in `splitting` (`split_scratch`), and nothing about a
    // guardless pair is checked by the compiler — so a close deleted
    // there shows up here, as a body arriving still inside a scope.
    // It is a per-BODY depth and this body is the pipeline's own, so
    // the answer is 0 whatever door the pipeline itself is nested in.
    debug_assert_eq!(
        red.body.open_surgery_scopes(),
        0,
        "split_finish: the reduced body arrived with {} surgery scope(s) still open — an \
         earlier phase opened one and did not close it, and every operator run on this \
         body from here on skips D1's tier-1 postcondition",
        red.body.open_surgery_scopes(),
    );
    // The reassembly is this door's operator sequence: one scope, one
    // tier-1 sweep over the reassembled body before it is carved into
    // the two sides. The guard owns the borrow, so a refusal on the
    // way closes the scope by dropping it.
    let rows = red.coincidences;
    let mut vertex_copies =
        crate::lineage::VertexCopies::new(crate::lineage::LineageRows::VertexCopies);
    for r in &red.null_edges {
        let copy = r.attr.copy_at(r.at_vertex).ok_or(SplitFinishError::Desync(
            FinishDesync::NullEdgeUncopied {
                vertex: r.at_vertex,
            },
        ))?;
        vertex_copies
            .push((copy, r.at_vertex))
            .map_err(SplitFinishError::LineageRow)?;
    }
    let super::join::JoinRows {
        fragments: face_fragments,
        absorbed: face_absorbed,
        copies: edge_copies,
        chords: section_chords,
    } = joined;
    // Each edge the cut copied, read where a copy of it stands: its ends
    // as the operand's vertices, and the decision that put it in the
    // plane. The edge itself may be gone (a spur the join pruned).
    let mut copied = Vec::new();
    for root in crate::lineage::roots(edge_copies.rows()) {
        let Some(at) = crate::lineage::Descent::of(root, edge_copies.rows())
            .cells()
            .find(|&e| red.body.get_edge(e).is_some())
        else {
            return Err(unresolved(EntityId::Edge(root)));
        };
        let ends = red
            .body
            .edge_vertices(at)
            .map(|(a, b)| [a, b].map(|v| vertex_copies.root(v)))
            .ok_or_else(|| unresolved(EntityId::Edge(at)))?;
        let line = crate::census::edge_is_line(&red.body, at);
        copied.push(CopiedEdge {
            edge: root,
            margin: rows.edge_margin(root, ends, line),
        });
    }
    let mut reassembled = red.body;
    let mut body = reassembled.begin_surgery();
    let solid = operand_solid(&body)?;

    // No section polygons: the plane did not cut, so each shell lies on
    // one side (an ON-touching contact mints no null faces).
    if completed.is_empty() {
        body.sweep_and_close();
        // The record is the reduce's, as on the cut path. No fixture
        // reaches a reduce row here: one needs two runs of a side about
        // an ON vertex, which crosses the plane and mints a section
        // (`work/onecopy/an-uncut-split-at-a-shared-non-manifold-vertex-is-unbuilt.md`).
        let sides = match red.whole {
            // The reduce showed every face and edge on that side.
            Some(PlaneSide::Above) => (RawPart::Body(reassembled), RawPart::Empty),
            Some(_) => (RawPart::Empty, RawPart::Body(reassembled)),
            None => {
                let sides = whole_body_side(reassembled, &red.sides, &red.plane, tol)?;
                held_in_half_spaces(&sides, &red.sides, &red.plane, tol)?;
                sides
            }
        };
        return Ok(RawSplit::from_reduction(
            rows,
            sides,
            SplitNaming {
                on_vertices: red.on_vertices.clone(),
                edge_pieces: red.edge_pieces,
                vertex_copies,
                edge_copies,
                ..SplitNaming::default()
            },
            copied,
        ));
    }
    let mut naming = SplitNaming {
        sections: Vec::with_capacity(completed.len() * 2),
        face_fragments,
        face_absorbed,
        section_chords,
        edge_pieces: red.edge_pieces,
        vertex_copies,
        edge_copies,
        edge_joins: Vec::new(),
        joined_lineage: Default::default(),
        killed_crossings: Default::default(),
        merge_groups: Vec::new(),
        merge_skipped: Vec::new(),
        islands: Vec::new(),
        on_vertices: red.on_vertices.clone(),
        vertex_fusions: crate::lineage::Fusions::new(crate::lineage::LineageRows::Fusions),
    };

    let band = geom_core::Band::linear(tol).map_err(SplitFinishError::Band)?;
    // ---- Promotion: each null face → two section faces. ----
    // Which loop is currently the ring is read from the face record
    // (the role keys), not from list position.
    let mut section_side: SecondaryMap<FaceKey, PlaneSide> = SecondaryMap::new();
    let mut slits: Vec<(FaceKey, PlaneSide)> = Vec::new();
    let mut traces: Vec<FaceKey> = Vec::new();
    for section in completed {
        let face = body
            .get_face(section.face)
            .ok_or(unresolved(EntityId::Face(section.face)))?;
        let outer = face.outer;
        let ring = if outer == section.above_loop {
            section.below_loop
        } else if outer == section.below_loop {
            section.above_loop
        } else {
            return Err(SplitFinishError::Desync(FinishDesync::SectionLoops {
                face: section.face,
            }));
        };
        // A slit trace's two loops part into two faces: the strut loop's,
        // a component of its own that neither side keeps, and the slit's,
        // nested below as a ring of the section face containing it.
        if let SectionKind::Slit { strut } = section.kind {
            let promoted = body.mfkrh_minting(ring, FaceSurface::Inherit, tol)?;
            let (trace, slit) = if ring == strut {
                (promoted.face, section.face)
            } else {
                (section.face, promoted.face)
            };
            let slit_side = if strut == section.above_loop {
                PlaneSide::Below
            } else {
                PlaneSide::Above
            };
            traces.push(trace);
            slits.push((slit, slit_side));
            continue;
        }
        // The section face's frame: the split plane's normal and the
        // below loop's chord's part square to it
        // ([`section_loops::chord_frame`]), run back on the side whose
        // outward normal is the plane's negated
        // ([`section_loops::section_normal`]'s sign), its `u_ref` kept.
        let chord =
            below_chord_frame(&body, section, red.plane.normal)?.with_origin(red.plane.origin);
        let normal_of =
            |side: PlaneSide| section_loops::section_normal(red.plane.normal.get(), side);
        let plane_for = |side: PlaneSide| Surface::Plane {
            frame: geom::Frame::of_motion(&match side {
                PlaneSide::Above => chord.reversed(),
                _ => chord,
            }),
        };
        let ring_side = if ring == section.above_loop {
            PlaneSide::Above
        } else {
            PlaneSide::Below
        };
        let other_side = match ring_side {
            PlaneSide::Above => PlaneSide::Below,
            _ => PlaneSide::Above,
        };
        // Each section face's sense is its loop's winding about its
        // chart normal: tier 3's check 6 reading (`planar_loop_winding`),
        // taken before the re-chart and stated with it.
        let ring_sense = section_sense(&body, section.face, ring, normal_of(ring_side), band)?;
        let outer_sense = section_sense(&body, section.face, outer, normal_of(other_side), band)?;
        // Both faces of the null pair move onto their section planes in
        // one re-chart, with the edges the move strands restated
        // (`section_plane_restatements`); the boundary pass below gives
        // each its honest class. An edge between the two moving faces
        // would be listed from both and refuse typed
        // (`DuplicateRedescription`), or, naming neither's chart,
        // `RechartUndescribed`.
        let promoted = body.mfkrh_minting(ring, FaceSurface::Inherit, tol)?;
        let charts = vec![
            Rechart::new(
                plane_for(ring_side),
                promoted.face,
                geom_brep::FaceSense::of_same_sense(ring_sense),
            ),
            Rechart::new(
                plane_for(other_side),
                section.face,
                geom_brep::FaceSense::of_same_sense(outer_sense),
            ),
        ];
        let stranded = body.stranded_by(&charts)?;
        let mut restated = section_plane_restatements(&body, promoted.face, &stranded);
        restated.extend(section_plane_restatements(&body, section.face, &stranded));
        rechart_section(&mut body, charts, &restated, tol)?;
        section_side.insert(promoted.face, ring_side);
        section_side.insert(section.face, other_side);
        naming.sections.push((promoted.face, ring_side));
        naming.sections.push((section.face, other_side));
    }

    // ---- Nesting: a section that is a hole in another becomes its
    // ring, so a holed section is one face. ----
    nest_hole_sections(
        &mut body,
        &mut section_side,
        &mut naming,
        red.plane.frame(),
        solids,
        band,
        tol,
    )?;
    for (slit, side) in slits {
        nest_slit(
            &mut body,
            slit,
            side,
            &naming,
            red.plane.frame(),
            solids,
            tol,
        )?;
    }

    // ---- D6 (M3 PR 6a): honest descriptions on the section boundary,
    // AT MINT TIME — both parent surfaces are known here (the section
    // faces were just promoted; the other side of every boundary edge
    // is an operand face). Definitely-transverse edges get
    // `Intersection`; definitely-smooth ones (a flush ON-face
    // neighbor: the surfaces under-determine the locus) carry a
    // conventional description in an adjacent chart per D2 — kept
    // where the edge already has one, stated in the section chart
    // where it does not; escalations refuse typed. ----
    let section_faces: Vec<FaceKey> = section_side.keys().collect();
    for face in section_faces {
        describe_section_boundary(&mut body, face, band, tol)?;
    }

    // ---- Distribution: movefac every shell of the solid. ----
    let shells: Vec<ShellKey> = body
        .shells_of_solid(solid)
        .ok_or(unresolved(EntityId::Solid(solid)))?
        .to_vec();
    let mut all_shells = Vec::new();
    for shell in shells {
        all_shells.extend(body.movefac(shell)?);
    }

    // ---- Classification + the degenerate net. ----
    let mut binned = ShellSides::default();
    for shell in all_shells {
        let faces = &body
            .get_shell(shell)
            .ok_or(unresolved(EntityId::Shell(shell)))?
            .faces;
        if faces.iter().any(|f| traces.contains(f)) {
            // The tree's vertices hold no other edge: the other side wraps
            // every end of it, and the join cut the null edge there, so the
            // walk round it is a component alone. `carve` keeps it on
            // neither side; a shell holding more would drop material.
            assert!(
                faces.len() == 1,
                "split_finish: the walk round a slit trace's tree shares shell {shell:?} with \
                 {} other face(s)",
                faces.len() - 1
            );
            continue;
        }
        let (side, has_real_face) =
            classify_shell(&body, shell, &section_side, &red.sides, &red.plane, band)?;
        if !has_real_face {
            return Err(SplitFinishError::DegenerateSide { shell, side });
        }
        binned.bin(shell, side);
    }
    let ShellSides {
        above: above_shells,
        below: below_shells,
    } = binned;
    if above_shells.is_empty() || below_shells.is_empty() {
        // With ≥1 completed section both sides must hold material.
        return Err(SplitFinishError::Desync(FinishDesync::SideEmpty {
            side: if above_shells.is_empty() {
                PlaneSide::Above
            } else {
                PlaneSide::Below
            },
        }));
    }

    // ---- Carve the two independent result bodies. ----
    //
    // The scope closes here, over the reassembled body — the state
    // every operator above was checked against. `carve` itself is raw
    // arena deletion and asserted nothing before this unit either.
    body.sweep_and_close();
    let above = carve(&reassembled, solid, &above_shells)?;
    let below = carve(&reassembled, solid, &below_shells)?;
    let parts = (RawPart::Body(above), RawPart::Body(below));
    held_in_half_spaces(&parts, &red.sides, &red.plane, tol)?;
    Ok(RawSplit::from_reduction(rows, parts, naming, copied))
}

/// Each section face that is a hole — sense `false`: its loop winds
/// clockwise about its outward normal — becomes a ring of the section
/// face of its side that encloses it by the section nesting rule
/// ([`section_loops::nest`]), and the hole's face dies (`kfmrh`). A
/// section with holes is then one face whose rings are the holes'
/// sections, the encoding tier 3 reads. The hole moves onto that face's
/// chart first, its boundary restated with it, so the ring rides the
/// chart of the face that keeps it.
///
/// A hole joins a face only where it is decided disjoint from every
/// hole that face took before it, in section order: tier 3 compares a
/// ring with its face's outer loop only, so a ring that met another
/// ring would pass it.
///
/// # Errors
///
/// [`SplitFinishError::UnplacedHole`] where the rule places a hole in
/// no outline, or the ring guard turns it away: a hole kept on a face
/// of its own would lie on the face around it, two faces of opposite
/// sense over one area of the plane;
/// [`SplitFinishError::NestingContradiction`]; [`SplitFinishError::Euler`]
/// and [`SplitFinishError::Desync`] from the surgery.
fn nest_hole_sections<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    section_side: &mut SecondaryMap<FaceKey, PlaneSide>,
    naming: &mut SplitNaming,
    plane: geom::Frame<T>,
    solids: Option<&super::OperandSolids>,
    band: geom_core::Band,
    tol: Tol,
) -> Result<(), SplitFinishError> {
    let mut parent_of: SecondaryMap<FaceKey, FaceKey> = SecondaryMap::new();
    for side in [PlaneSide::Above, PlaneSide::Below] {
        let mut outlines = Vec::new();
        let mut holes = Vec::new();
        for face in side_sections(naming, side) {
            let data = body
                .get_face(face)
                .ok_or(unresolved(EntityId::Face(face)))?;
            if data.sense.same_sense() {
                outlines.push((face, data.outer));
            } else {
                holes.push(((face, data.outer), data.outer));
            }
        }
        let side_plane = section_loops::section_frame(plane, side);
        let nesting = section_loops::nest(body, outlines, holes, side_plane, band, solids)
            .map_err(|fault| match fault {
                section_loops::NestFault::Torn(key) => {
                    SplitFinishError::Desync(FinishDesync::Unresolved(key))
                }
                section_loops::NestFault::Contradiction((hole, _)) => {
                    SplitFinishError::NestingContradiction { hole }
                }
            })?;
        if let Some(&(hole, _)) = nesting.unplaced.first() {
            return Err(SplitFinishError::UnplacedHole(super::UnplacedHole {
                hole,
                beside: None,
            }));
        }
        for (parent, holes) in nesting.regions {
            let mut rings: Vec<(FaceKey, crate::entity::LoopKey)> = Vec::new();
            for (hole, hole_loop) in holes {
                for &(ring, r) in &rings {
                    if !section_loops::outlines_disjoint(
                        body,
                        r,
                        hole_loop,
                        side_plane.axis(),
                        band,
                    )
                    .map_err(|section_loops::Torn(key)| {
                        SplitFinishError::Desync(FinishDesync::Unresolved(key))
                    })? {
                        return Err(SplitFinishError::UnplacedHole(super::UnplacedHole {
                            hole,
                            beside: Some(ring),
                        }));
                    }
                }
                rings.push((hole, hole_loop));
                parent_of.insert(hole, parent);
            }
        }
    }
    let nested: Vec<(FaceKey, FaceKey)> = naming
        .sections
        .iter()
        .filter_map(|&(f, _)| parent_of.get(f).map(|&p| (f, p)))
        .collect();
    for (hole, parent) in nested {
        ring_into(body, hole, parent, tol)?;
        section_side.remove(hole);
        naming.sections.retain(|&(f, _)| f != hole);
    }
    Ok(())
}

/// The section faces of `side`, in section order.
fn side_sections(naming: &SplitNaming, side: PlaneSide) -> impl Iterator<Item = FaceKey> + '_ {
    naming
        .sections
        .iter()
        .filter(move |&&(_, s)| s == side)
        .map(|&(f, _)| f)
}

/// Makes the one-loop section face `face` a ring of the section face
/// `parent` (`kfmrh`). It moves onto `parent`'s chart first, its
/// boundary restated with it, so the ring rides the chart of the face
/// that keeps it.
///
/// # Errors
///
/// [`SplitFinishError::Euler`] and [`SplitFinishError::Desync`] from
/// the surgery; the re-chart's ([`rechart_section`]).
fn ring_into<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    parent: FaceKey,
    tol: Tol,
) -> Result<(), SplitFinishError> {
    let chart = body
        .get_face(parent)
        .ok_or(unresolved(EntityId::Face(parent)))?
        .surface;
    let charts = vec![Rechart::shared(chart, face, geom_brep::FaceSense::AGAINST)];
    let stranded = body.stranded_by(&charts)?;
    let restated = section_plane_restatements(body, face, &stranded);
    rechart_section(body, charts, &restated, tol)?;
    body.kfmrh(parent, face)?;
    Ok(())
}

/// Nests the slit trace's face `slit` (one loop, a zero-area slit of
/// `side`'s piece, [`super::join::SectionKind::Slit`]) as a ring of the
/// section face of `side` whose region holds it ([`ring_into`]). Its
/// winding is zero, so its place is read by containment alone: a vertex
/// of the slit is read against the loops of the side's section faces on
/// their own carriers ([`point_in_loop`]).
///
/// A face's region is its outline less its rings, every hole of the
/// section among them ([`nest_hole_sections`]). So the holder is the
/// innermost outline holding the vertex, none of whose rings holds it,
/// among the outlines that may hold the slit at all: those of the slit's
/// own operand solid ([`section_loops::may_hold`]). Those loops are
/// disjoint, so one lies inside another exactly when a vertex of it
/// does. A slit lies on edges its side's material wraps round, so it
/// lies in some region of its own piece's section, clear of every loop.
///
/// # Errors
///
/// - [`SplitFinishError::SlitHoming`] where a reading refuses: in band,
///   or on a loop the walk does not read;
/// - [`SplitFinishError::SlitUnplaced`] where every reading is definite
///   and the vertex lies in no region, or on a loop;
///   [`SplitFinishError::NestingContradiction`] where no one holding
///   outline lies inside the others;
/// - [`SplitFinishError::Euler`] and [`SplitFinishError::Desync`] from
///   the surgery.
fn nest_slit<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    slit: FaceKey,
    side: PlaneSide,
    naming: &SplitNaming,
    plane: geom::Frame<T>,
    solids: Option<&super::OperandSolids>,
    tol: Tol,
) -> Result<(), SplitFinishError> {
    let band = geom_core::Band::linear(tol).map_err(SplitFinishError::Band)?;
    let slit_loop = body
        .get_face(slit)
        .ok_or(unresolved(EntityId::Face(slit)))?
        .outer;
    let at = |l| {
        crate::chord_join::ring_representative(body, l)
            .map_err(|key| SplitFinishError::Desync(FinishDesync::Unresolved(key)))
    };
    let q = at(slit_loop)?;
    let read = |l, p| {
        point_in_loop(body, l, plane, p, band)
            .map_err(|error| SplitFinishError::SlitHoming { slit, error })
    };
    let unplaced = |in_hole| Err(SplitFinishError::SlitUnplaced { slit, in_hole });
    // The outlines whose own rings leave the vertex inside them: every
    // section face of the side is an outline, its holes its rings
    // (`nest_hole_sections`).
    let (mut outlines, mut in_hole) = (Vec::new(), false);
    for face in side_sections(naming, side) {
        let data = body
            .get_face(face)
            .ok_or(unresolved(EntityId::Face(face)))?;
        if !section_loops::may_hold(body, solids, data.outer, slit_loop).map_err(
            |section_loops::Torn(key)| SplitFinishError::Desync(FinishDesync::Unresolved(key)),
        )? {
            continue;
        }
        match read(data.outer, q)? {
            LoopContainment::Out => continue,
            LoopContainment::OnBoundary => return unplaced(false),
            LoopContainment::In => {}
        }
        let mut held = true;
        for &ring in &data.rings {
            match read(ring, q)? {
                LoopContainment::Out => {}
                LoopContainment::In => (held, in_hole) = (false, true),
                LoopContainment::OnBoundary => return unplaced(true),
            }
        }
        if held {
            outlines.push((face, data.outer));
        }
    }
    // Whether loop `inner` lies inside loop `outer`.
    let inside = |inner, outer| -> Result<bool, SplitFinishError> {
        Ok(read(outer, at(inner)?)? == LoopContainment::In)
    };
    let mut innermost = Vec::new();
    for &(face, l) in &outlines {
        let mut all = true;
        for &(other, m) in &outlines {
            if other != face && !inside(l, m)? {
                all = false;
            }
        }
        if all {
            innermost.push(face);
        }
    }
    let parent = match innermost[..] {
        [one] => one,
        [] if outlines.is_empty() => return unplaced(in_hole),
        _ => return Err(SplitFinishError::NestingContradiction { hole: slit }),
    };
    ring_into(body, slit, parent, tol)
}

/// The re-descriptions a section face's re-chart takes: every edge of
/// `face` among those the re-chart strands (`stranded`, from
/// [`Body::stranded_by`]) whose description names the chart the face
/// wears now, stated as an image in that chart, or, for a conventional
/// pair, as the pair it is. The re-chart reads
/// that image as the chart the face moves onto, or, where the edge's
/// other face keeps the chart, as that chart itself
/// ([`Body::rechart_restating`], which restates the carrier and
/// interval). A declared authority travels verbatim. `face` is a face
/// the split made, so a stale one panics ([`proven`]), as a miss on the
/// walk of its loops does ([`crate::live::FaceView::boundary_by_loop`]).
pub(in crate::splitting) fn section_plane_restatements<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    stranded: &[EdgeKey],
) -> Vec<(EdgeKey, geom_brep::EdgeDescriptionSpec<T>)> {
    let view = body.proven_face(face);
    let chart = view.record().surface;
    let mut out: Vec<(EdgeKey, geom_brep::EdgeDescriptionSpec<T>)> = Vec::new();
    for (_, members, _) in view.boundary_by_loop() {
        for member in members {
            // loop-discard: audited — an Empty loop holds no edge, so it has no description to
            // restate; describe_section_boundary, which re-describes the same loops right after,
            // steps over it the same way
            let BoundaryMember::Edge {
                edge: edge_data, ..
            } = member
            else {
                continue;
            };
            let edge = edge_data.key();
            if !stranded.contains(&edge) || out.iter().any(|(e, _)| *e == edge) {
                continue;
            }
            let geom = edge_data.curve();
            let Some(curve) = geom.certified() else {
                continue;
            };
            if !Named::of(geom).keys().any(|k| k == chart) {
                continue;
            }
            // A pair names no chart to restate it in: listed as it
            // stands, its key for this face stands for the chart the
            // face moves onto.
            let description = if matches!(
                curve.description(),
                geom_brep::EdgeDescription::OnPair { .. }
            ) {
                curve.restated_description()
            } else {
                curve.restated_in_chart(chart).description
            };
            out.push((edge, description));
        }
    }
    out
}

/// D6 (M3 PR 6a): describes every boundary edge of one just-promoted
/// section face as the transverse `Intersection` of its two faces'
/// surfaces (read through [`geom_brep::IntersectionDraft`]: witness ON
/// the edge, at its carrier's mid-parameter), through the certified
/// [`crate::wedge_reach::Describing::describe_intersection`] lane. A smooth neighbor stores
/// what its whole wedge, the fold tier 3 reads, demands
/// ([`crate::edge_wedge()`]): where the two surfaces determine the locus
/// (a curved wall at a π seam), the row that their charts share
/// ([`crate::describe::analytic_row`]) or else the intrinsic
/// `TangentIntersection`, and where they do not a conventional
/// description (D2's split — flush ON-faces, whose parallel planes
/// under-determine it).
/// A description of the demanded kind that names the edge's current
/// pair is kept verbatim (a stated image travels exactly — deriving a
/// replacement would trade a statement for a guess); any other is
/// restated, the conventional one as an image in the section chart,
/// which every section-boundary edge lies in to within the band. Either
/// description's residual read in band, an edge at the zero band's
/// edge of the plane, refuses as the edge's own reading
/// ([`SplitFinishError::EdgeOnFacesEscalated`]). The dihedral at the
/// witness is the boolean seam describer's reading
/// ([`crate::pcurves::seam_reading`]), each face read by its kind, a
/// spline face at the edge's image on its own chart: one with no image
/// there or no one normal at the witness refuses
/// ([`SplitFinishError::Undescribed`]).
/// That covers the citation this split itself made stale: on a
/// face-coplanar cut an operand edge lands on the section boundary
/// with its transverse partner reassigned to the OTHER product, so the
/// `Intersection` it honestly carried now names a surface that is not
/// adjacent (and not even present) on this side. A curved wall smooth
/// against the section is judged by its material pairing at every
/// station, as tier 3 judges it: opposed, a wedge end or the lamina, is
/// one the split does not build, and refuses
/// ([`SplitFinishError::KnifeEdge`]).
/// A wedge that is undecided, at the witness or at a station at any rung,
/// is stated as the shared row where its two faces run on to opposite
/// sides of the edge, since the row is certified with no class read.
/// The fold's refusals are this op's: an undecided wedge that is no such
/// row ([`SplitFinishError::WedgeEscalated`]), and a station that reads
/// the edge a corner ([`SplitFinishError::SmoothJoinRefuted`]).
///
/// The body is mid-operation, past the carve; each edge is read after
/// the writes to the edges before it. Its curve is a link
/// ([`crate::live::OPERATORS_KEEP_LINKS`]; a rewritten edge's old curve
/// goes only once orphaned, [`Body::remove_curve_if_orphaned`]): a torn
/// one panics, and is not an edge with no description. `face` is the
/// face the split promoted and every hop of its walk is a link, so its
/// edges are read once, before the writes, which describe edges and move
/// none ([`crate::live::FaceView::edges`]).
pub(in crate::splitting) fn describe_section_boundary<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    band: geom_core::Band,
    tol: Tol,
) -> Result<(), SplitFinishError> {
    let s_self = proven(&body.faces, face, EntityId::Face).surface;
    let edges = body.proven_face(face).edges();
    let mut pass = crate::wedge_reach::Describing::of(body);
    for face_edge in edges {
        let body = &*pass;
        let (he, edge, mate) = (face_edge.half, face_edge.edge, face_edge.mate);
        let other_face = face_edge.across;
        let edge_data = proven(&body.edges, edge, EntityId::Edge).clone();
        let [start, end] = if edge_data.he_plus == he {
            face_edge.ends
        } else {
            [face_edge.ends[1], face_edge.ends[0]]
        };
        let s_other = proven(&body.faces, other_face, EntityId::Face).surface;
        let p0 = body.resolve_vertex_point(start, crate::live::Proven);
        let p1 = body.resolve_vertex_point(end, crate::live::Proven);
        let (surf_self, surf_other) = (
            body.proven_face(face).expect_described(),
            body.proven_face(other_face).expect_described(),
        );
        let existing = body.proven_edge(edge).certified().cloned();
        let draft =
            crate::pcurves::intersection_draft(body, [he, mate], existing.as_ref(), (p0, p1));
        let (carrier, interval) = draft.span();
        let reach_read = pass
            .points()
            .wedge_reach([face, other_face], carrier, interval, band);
        let reach = reach_read.bounds();
        let witness = draft.witness;
        let tangent =
            geom_brep::Station::on(carrier, geom::mid_param(interval.0, interval.1)).tangent();
        let undescribed = |failure| SplitFinishError::Undescribed { edge, failure };
        let seam_face = |h, surface| {
            crate::pcurves::seam_face(body, h, surface, existing.as_ref(), band)
                .ok_or(undescribed(crate::EdgeDescribeFailure::Unplaced))
        };
        let faces = [seam_face(he, surf_self)?, seam_face(mate, surf_other)?];
        let kind = carrier.kind();
        let row = || {
            let walls = [(s_self, surf_self), (s_other, surf_other)];
            crate::describe::analytic_row(walls, carrier, interval, band)
        };
        // An edge whose class is undecided is stated as the row that its two
        // faces' charts share, where they do and the faces run on
        // (`crate::describe::describe_edges`).
        let undecided_row = || {
            existing.as_ref()?;
            crate::edge_wedge::edge_faces_run_on(body, edge, band).then_some(())?;
            row()
        };
        let state_row = |pass: &mut crate::wedge_reach::Describing<'_, T>, row| {
            pass.restate_edge(
                crate::policy_lane::KernelSite::SectionIntersection,
                edge,
                row,
                tol,
            )
            .map_err(|e| of_attachment(edge, kind, e))
        };
        match crate::pcurves::seam_reading(faces, witness, Some(tangent), reach, band) {
            Ok(geom_brep::DihedralClass::Transverse) => {
                let carrier = draft.span().0.kind();
                let drafted = crate::pcurves::seam_intersection(
                    body,
                    draft,
                    [(he, s_self, surf_self), (mate, s_other, surf_other)],
                    band,
                );
                pass.describe_intersection(
                    crate::policy_lane::KernelSite::SectionIntersection,
                    edge,
                    drafted,
                    tol,
                )
                .map_err(|e| of_attachment(edge, carrier, e))?;
            }
            // A curved wall smooth against the section plane is
            // either a π seam or a wedge end, and only the material
            // pairing tells them apart — tier 3's own reading (D1), its
            // fold over the edge's stations. The wedge end is a knife
            // edge the split does not build: this op's refusal.
            // No shared row is asked for: one side is always the section
            // plane, and the row is of two spline walls.
            Ok(geom_brep::DihedralClass::Smooth) => {
                let curve = existing.as_ref().unwrap_or_else(|| {
                    unreachable!(
                        "{edge:?} read smooth at its witness has a certified carrier: \
                             null scaffolding has coincident ends, so its poisoned \
                             chord fails the dihedral's arm gate before this arm"
                    )
                });
                let (verdict, demanded) =
                    crate::edge_wedge::edge_wedge_read(&pass.points(), edge, band).unwrap_or_else(
                        || unreachable!("{edge:?} has a certified carrier and two live faces"),
                    );
                match verdict {
                    geom_brep::WedgeClass::InBand(escalation) => {
                        let Some(row) = undecided_row() else {
                            return Err(SplitFinishError::WedgeEscalated { edge, escalation });
                        };
                        state_row(&mut pass, row)?;
                        continue;
                    }
                    geom_brep::WedgeClass::Mixed(stations) => {
                        return Err(SplitFinishError::SmoothJoinRefuted {
                            edge,
                            mixed: Some(stations),
                        });
                    }
                    geom_brep::WedgeClass::Crease => {
                        return Err(SplitFinishError::SmoothJoinRefuted { edge, mixed: None });
                    }
                    geom_brep::WedgeClass::End { .. } | geom_brep::WedgeClass::Lamina
                        if !matches!(surf_other, Surface::Plane { .. }) =>
                    {
                        return Err(SplitFinishError::KnifeEdge(KnifeEdge {
                            wall: other_face,
                            at: KnifeEdgeSite::Edge(edge),
                        }));
                    }
                    geom_brep::WedgeClass::Seam { .. }
                    | geom_brep::WedgeClass::End { .. }
                    | geom_brep::WedgeClass::Lamina => {}
                }
                // What the join stores is what its wedge demands, and
                // a settled tangency demands a description: only a mixed
                // or in-band class has none (`WedgeWalk::description`),
                // and both returned above. Beside a spline face a seam or
                // a wedge end does not reach here (no span carries its
                // tangency, so it is in band at `WedgeRung::Span`), and a
                // lamina there is stored by its bend, the conventional
                // description outside the tangency certificate's lane
                // (`Settled::tangency`).
                let Ok(demanded) = demanded else {
                    unreachable!("{edge:?}'s settled tangency demands a description")
                };
                // A description of the demanded kind that names
                // the edge's current faces stays verbatim (a stated
                // image travels exactly); anything else — a
                // citation whose partner this split reassigned to
                // the other product, a scaffold, or the other kind
                // — is restated.
                let pair = geom_brep::SurfacePair::new(s_self, s_other);
                let rest = crate::rest_locus([s_self, s_other]);
                let intrinsic = matches!(demanded, geom_brep::MustCarryDescription::Intrinsic(_));
                if intrinsic && let Some(row) = row() {
                    state_row(&mut pass, row)?;
                    continue;
                }
                let coherent = existing.as_ref().is_some_and(|c| match *c.description() {
                    // A wrap edge's two halves bound one face (D1);
                    // this edge bounds two, so a wrap flag on it is
                    // restated.
                    geom_brep::EdgeDescription::Chart(ref ch) if ch.wrap => false,
                    // A conventional form is coherent only where it
                    // rests where the one home says it rests.
                    geom_brep::EdgeDescription::Chart(ref ch) => {
                        !intrinsic && rest == geom_brep::RestLocus::Chart(ch.surface)
                    }
                    geom_brep::EdgeDescription::OnPair { pair: p } => {
                        !intrinsic && rest == geom_brep::RestLocus::Pair(p)
                    }
                    geom_brep::EdgeDescription::TangentIntersection { pair: p, .. } => {
                        intrinsic && p == pair
                    }
                    geom_brep::EdgeDescription::Intersection { .. }
                    | geom_brep::EdgeDescription::Scaffold(_) => false,
                });
                if !coherent {
                    // Every section-boundary edge lies on the
                    // section to within the BAND: on a near-flush
                    // operand it is metered like any description
                    // (D4 ¶3).
                    let description = demanded.restated(curve, rest);
                    let carrier = curve.carrier().kind();
                    pass.restate_edge(
                        crate::policy_lane::KernelSite::SectionSmooth,
                        edge,
                        description,
                        tol,
                    )
                    .map_err(|e| of_attachment(edge, carrier, e))?;
                }
            }
            Err(crate::pcurves::SeamUnread::Lever(escalation)) => {
                let Some(row) = undecided_row() else {
                    return Err(SplitFinishError::WedgeEscalated {
                        edge,
                        escalation: escalation.into(),
                    });
                };
                state_row(&mut pass, row)?;
            }
            Err(crate::pcurves::SeamUnread::Crease(_)) => {
                return Err(undescribed(crate::EdgeDescribeFailure::Crease));
            }
            Err(crate::pcurves::SeamUnread::SmoothAtAFit) => {
                return Err(undescribed(crate::EdgeDescribeFailure::SmoothAtAFit));
            }
        }
    }
    Ok(())
}

/// The record refusal for a key of the scratch body that does not
/// resolve.
fn unresolved(entity: EntityId) -> SplitFinishError {
    SplitFinishError::Desync(FinishDesync::Unresolved(Unresolved::Record(entity)))
}

/// The one solid the finish reads its scratch body as
/// ([`single_solid`]). [`super::split`] files every shell under one
/// solid first, so a body with none is the caller's empty operand, and
/// one with several is a desync.
fn operand_solid<T: Decide>(body: &Body<T>) -> Result<SolidKey, SplitFinishError> {
    single_solid(body).map_err(|NotOneSolid { solids }| match solids {
        0 => SplitFinishError::EmptyOperand,
        solids => SplitFinishError::Desync(FinishDesync::SolidsUnmerged { solids }),
    })
}

/// The un-cut case's two sides, above then below: no section, so each
/// shell lies whole on one side ([`shell_side`]). Where every shell
/// reads one side the whole body lands there; where they differ (two
/// lumps that meet only within the plane, a pinch on it) each side is
/// carved from its own shells, as a cut body's are.
fn whole_body_side<T: Decide>(
    body: Body<T>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    plane: &super::SplitPlane<T>,
    tol: Tol,
) -> Result<(RawPart<T>, RawPart<T>), SplitFinishError> {
    let band = geom_core::Band::linear(tol).map_err(SplitFinishError::Band)?;
    let solid = operand_solid(&body)?;
    let mut binned = ShellSides::default();
    for &shell in body
        .shells_of_solid(solid)
        .ok_or(unresolved(EntityId::Solid(solid)))?
    {
        match shell_side(&body, shell, sides, plane, band)? {
            Some(side) => binned.bin(shell, side),
            // Every vertex and every curved edge ON: a zero-volume
            // shell, which no finished operand holds.
            None => return Err(SplitFinishError::UnclassifiableComponent { shell }),
        }
    }
    let ShellSides { above, below } = binned;
    Ok(match (above.is_empty(), below.is_empty()) {
        // A solid with no shell holds no material to place.
        (true, true) => return Err(SplitFinishError::Desync(FinishDesync::NoShell { solid })),
        (false, true) => (RawPart::Body(body), RawPart::Empty),
        (true, false) => (RawPart::Empty, RawPart::Body(body)),
        (false, false) => (
            RawPart::Body(carve(&body, solid, &above)?),
            RawPart::Body(carve(&body, solid, &below)?),
        ),
    })
}

/// The shells of each side of a split, as the distribution bins them
/// ([`ShellSides::bin`]): the cut path's components and the uncut
/// path's shells alike.
#[derive(Default)]
struct ShellSides {
    above: Vec<ShellKey>,
    below: Vec<ShellKey>,
}

impl ShellSides {
    /// Bins `shell` on `side`: `Above`, or `Below` for every other side.
    fn bin(&mut self, shell: ShellKey, side: PlaneSide) {
        match side {
            PlaneSide::Above => self.above.push(shell),
            _ => self.below.push(shell),
        }
    }
}

/// **The side of a shell no section touches**: every off-plane point of
/// it reads the same side, so the ladder ([`geom_core::ladder::climb`],
/// [`Answering::Any`]) reads its cached vertex verdicts (face and cycle
/// order), then, for a shell whose every vertex is ON, the first curved
/// edge whose mid-parameter point is off the plane (`SplitFinishRead::EdgeSide`):
/// a one-segment cylinder touching the plane along its seam strut has
/// its two vertices there. A curved edge read in band refuses only
/// where no later reading decides a side. `None` where every reading
/// is ON.
///
/// One question, [`SplitFinishRead::ShellSide`], whose answer is the side
/// ([`PlaneSide`]), and [`PlaneSide::On`] where nothing read is off the plane. **The premise**: the plane crosses the
/// shell nowhere, since every crossing is a section's, so a side read at one
/// point is the shell's, and over a box every member's. A curved edge is read
/// only where every vertex is ON, and that a vertex has a verdict at all is
/// asserted: one without would be a point of the shell that nothing read.
///
/// [`Answering::Any`]: geom_core::ladder::Answering::Any
fn shell_side<T: Decide>(
    body: &Body<T>,
    shell: ShellKey,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    plane: &super::SplitPlane<T>,
    band: geom_core::Band,
) -> Result<Option<PlaneSide>, SplitFinishError> {
    use geom_core::k_stats::{Answered, AttemptEnd, ask};
    use geom_core::ladder::{Answering, Climb, Rung, climb};
    enum Reading<T: Decide> {
        Vertex(VertexKey),
        Edge(EdgeKey, geom::Curve3<T>, (T, T)),
    }
    let shell_data = body
        .get_shell(shell)
        .ok_or(unresolved(EntityId::Shell(shell)))?;
    let (mut vertices, mut edges) = (Vec::new(), Vec::new());
    let (mut seen_v, mut seen_e) = (SecondaryMap::new(), SecondaryMap::new());
    for &face in &shell_data.faces {
        let view = body.linked_face(face, EntityId::Shell(shell), "faces");
        for member in view.boundary() {
            let vertex = member.vertex();
            if seen_v.insert(vertex, ()).is_none() {
                vertices.push(Reading::Vertex(vertex));
            }
            // loop-discard: audited — a blind spot, not a covered one — a lone-vertex loop holds
            // the shell's only reading of that vertex, and skipping it can leave a shell whose one
            // off-plane vertex is lone unplaced (refused Corrupt or UnclassifiableComponent, never
            // misplaced); work/onecopy/a-shell-whose-only-off-plane-vertex-is-lone-is-unplaced.md
            let BoundaryMember::Edge { edge, .. } = member else {
                continue;
            };
            let ek = edge.key();
            if seen_e.insert(ek, ()).is_some() {
                continue;
            }
            let Some(curve) = edge.certified() else {
                continue;
            };
            if curve.carrier().is_curved() {
                edges.push(Reading::Edge(ek, curve.carrier().clone(), curve.params()));
            }
        }
    }
    let read = || {
        // any-climb: pin — an_in_band_edge_refuses_typed_only_where_no_edge_decides
        climb(
            Answering::Any,
            vertices.into_iter().chain(edges),
            |reading| match reading {
                Reading::Vertex(v) => match sides.get(v) {
                    Some(&side @ (PlaneSide::Above | PlaneSide::Below)) => Rung::Answers(side),
                    Some(PlaneSide::On) => Rung::Passes,
                    None => {
                        debug_assert!(false, "a vertex of an uncut shell has no verdict");
                        Rung::Passes
                    }
                },
                Reading::Edge(edge, carrier, span) => Rung::decide(
                    SplitFinishRead::EdgeSide,
                    geom_core::Margin::of(edge_mid_offset(&carrier, span, plane)),
                    band,
                    |d| (d.sign != geom_core::Sign::Zero).then(|| PlaneSide::of_sign(d.sign)),
                )
                .map_kept(|diag| (edge, diag)),
            },
        )
    };
    let side = ask(
        SplitFinishRead::ShellSide,
        || {
            match read() {
                Climb::Answered { answer, .. } => Ok(answer),
                Climb::Passed => Ok(PlaneSide::On),
                Climb::Undecided(kept) => Err(kept),
            }
            .map(Answered::<PlaneSide, ()>::bare)
        },
        |&(_, diag)| AttemptEnd::Undecided(diag),
    )
    .map_err(|(edge, diag)| SplitFinishError::WholeBodySideEscalated { edge, diag })?;
    Ok(Some(side.answer).filter(|&side| side != PlaneSide::On))
}

/// The section's frame ([`section_loops::chord_frame`] of the below
/// loop, on the split's plane), standing at the world origin. Two adjacent corners of a
/// loop are distinct certified endpoints, so a chord is nonzero.
fn below_chord_frame<T: Decide>(
    body: &Body<T>,
    section: &CompletedSection,
    normal: UnitVec3<T>,
) -> Result<geom_core::RigidMotion<T>, SplitFinishError> {
    let points = loop_points_of(body, section.below_loop).map_err(|fault| {
        SplitFinishError::Desync(match fault {
            LoopStartsFault::Unresolved(key) => FinishDesync::Unresolved(key),
            LoopStartsFault::LoneVertex { face } => FinishDesync::LoopNotACycle { face },
        })
    })?;
    Ok(section_loops::chord_frame(
        body,
        section.below_loop,
        &points,
        normal,
    ))
}

/// The sense of the section face `face`'s loop `l` will bound, on a
/// chart with outward `normal` ([`section_loops::loop_sense`]).
///
/// # Errors
///
/// [`SplitFinishError::SectionWindingUndecided`].
fn section_sense<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    l: crate::entity::LoopKey,
    normal: Vec3<T>,
    band: geom_core::Band,
) -> Result<bool, SplitFinishError> {
    section_loops::loop_sense(body, l, normal, band).map_err(|fault| match fault {
        section_loops::SenseFault::Undecided(unread) => {
            SplitFinishError::SectionWindingUndecided { face, unread }
        }
    })
}

/// The signed offset from `plane` of `carrier`'s point at the middle of
/// `span`: the one reading of a curved edge's side, by [`shell_side`]
/// and by [`held_in_half_space`].
fn edge_mid_offset<T: Decide>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    plane: &super::SplitPlane<T>,
) -> T {
    let mid = carrier.eval(geom::bracket_mid(span));
    geom::plane_offset(plane.origin, plane.normal.get(), mid)
}

/// **Each side holds only cells in its own closed half-space**, read
/// before its gate: the postcondition the carry's parted-record rule
/// leans on (a record whose cells reach the cut by an ON vertex is
/// consumed as a meeting across it, which is sound only where no cell
/// lies across). The sides were sorted by the reduce's cached vertex
/// verdicts. This reads each side's vertices against those verdicts
/// again, which catches a shell binned on the wrong side but not a wrong
/// verdict, and measures its curved edges and its unarmed faces against
/// the plane.
///
/// - **A vertex** holds the reduce's verdict ([`SplitReduction::sides`]):
///   ON, or the side's own. Every vertex the finish holds has one: the
///   operand's, the crossings and the null-edge copies.
/// - **An edge** ([`edge_held`]): a line's offset from the plane is
///   affine along it, so its ends bound it. A curved edge's
///   mid-parameter point is read at the run's band, and a sign decided
///   across refuses. Where both its ends are ON, that point decides the
///   whole span: only a conic gets there, and a conic's offset in its
///   angle, `a·cos t + b·sin t + c`, equal at the span's two ends, is
///   symmetric about the span's middle, so the middle is its extreme
///   (a closed conic's one vertex is a tangency, since the reduce cut it
///   at any other meeting). A point read in band then holds the span
///   within the band, which is not across. A spline span between two ON
///   vertices is cut at every crossing too, so it keeps one side inside:
///   its middle decided on this side vouches for it. Where the middle is
///   not, the span lies in the plane (a chord of the section, or an edge
///   of the operand in it), which its net's reach along the normal says,
///   not decided across; one that says otherwise refuses (`Unvouched`), and so does a curved edge of any
///   other carrier with both ends ON. An edge with no certified carrier
///   refuses (`Uncertified`).
/// - **A face**: a face of a ruled kind ([`ruled`]) has an offset affine
///   along each ruling, and every ruling segment of a face ends on its
///   boundary, so its edges bound it. A spline wall the plane cut holds
///   no point of the section inside it: its arcs are its edges, and a
///   section that runs inside it with no crossing on it refused at the
///   reduce ([`super::wall_runs`]). So the wall keeps one side inside, the
///   one a vertex or an edge of it decided off the plane is on, both read
///   above. A wall that the plane bounds all round, a half of an egg's side,
///   has none, and is read by the way it leaves one of those edges
///   ([`leaves_on`]); a wall that no edge says that of refuses (`Reach`).
///   *Not yet*: the wall itself is not measured here, so where the reduce
///   misses a loop inside it nothing else does
///   (`work/sectarms/a-finished-halfs-spline-wall-is-held-by-its-boundary-alone.md`).
///   Any other face is read by its reach along the normal
///   ([`crate::census::face_reach_toward`], an enclosure at the body's
///   scalar), clear on the side's side.
///
/// Each reading is a decision at the run's band on a value the scalar
/// encloses: an `f64` offset carries its own rounding into the margin,
/// and a certifying scalar's interval does the same. A refusal is a cell
/// decided across, or one no reading here vouches for.
///
/// # Errors
///
/// [`SplitFinishError::CellOffItsSide`], naming the first cell, in
/// vertex, edge then face arena order.
fn held_in_half_spaces<T: crate::props::AtRestPolicy>(
    (above, below): &(RawPart<T>, RawPart<T>),
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    plane: &super::SplitPlane<T>,
    tol: Tol,
) -> Result<(), SplitFinishError> {
    let band = geom_core::Band::linear(tol).map_err(SplitFinishError::Band)?;
    for (side, part) in [(PlaneSide::Above, above), (PlaneSide::Below, below)] {
        if let RawPart::Body(body) = part {
            held_in_half_space(body, side, sides, plane, band).map_err(|(cell, reading)| {
                SplitFinishError::CellOffItsSide {
                    side,
                    cell,
                    reading,
                }
            })?;
        }
    }
    Ok(())
}

/// [`held_in_half_spaces`] on one side's body: the first cell it does
/// not hold, with what was read of it.
fn held_in_half_space<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    side: PlaneSide,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    plane: &super::SplitPlane<T>,
    band: geom_core::Band,
) -> Result<(), (EntityId, HalfSpaceReading)> {
    for (vertex, _) in body.vertex_points() {
        match sides.get(vertex) {
            Some(&verdict) if verdict == side.opposite() => {
                return Err((EntityId::Vertex(vertex), HalfSpaceReading::Verdict(verdict)));
            }
            Some(_) => {}
            None => return Err((EntityId::Vertex(vertex), HalfSpaceReading::Unrecorded)),
        }
    }
    // The curved edges whose middle is decided off the plane.
    let mut off_plane = SecondaryMap::new();
    for edge in body.edge_views() {
        let cell = EntityId::Edge(edge.key());
        let curve = edge
            .certified()
            .ok_or((cell, HalfSpaceReading::Uncertified))?;
        let ends_on = body.edge_vertices(edge.key()).is_some_and(|(a, b)| {
            [a, b]
                .into_iter()
                .all(|v| sides.get(v) == Some(&PlaneSide::On))
        });
        let reach = || {
            // cover-reader: refuses — an in-plane spline edge's cover along the plane's normal: a looser box reads it across and refuses the finish
            crate::cover::edge_cover(body, edge.key())
                .ok()
                .map(|cover| cover.range_along(plane.origin, plane.normal.get()))
        };
        let span = (curve.carrier(), curve.params());
        if edge_held(span, ends_on, reach, side, plane, band).map_err(|reading| (cell, reading))? {
            off_plane.insert(edge.key(), ());
        }
    }
    for face in body.face_views() {
        let key = face.key();
        let kind = face
            .surface()
            .map_err(|crate::Pending| (EntityId::Face(key), HalfSpaceReading::Reach))?
            .kind();
        if ruled(kind)
            || (kind == geom::SurfaceKind::Nurbs && bounded_off_plane(face, sides, &off_plane))
        {
            continue;
        }
        let held = (kind == geom::SurfaceKind::Nurbs && leaves_on(body, face, plane, side, band))
            || super::classify::reach_clears_on(body, key, plane, side, band);
        if !held {
            return Err((EntityId::Face(key), HalfSpaceReading::Reach));
        }
    }
    Ok(())
}

/// Whether a vertex of `face`, or one of its edges by its middle
/// (`off_plane`), was decided off the plane; its side is already held to
/// the part's.
fn bounded_off_plane<T: Decide>(
    face: crate::live::FaceView<'_, T>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    off_plane: &SecondaryMap<EdgeKey, ()>,
) -> bool {
    face.boundary().any(|member| {
        matches!(
            sides.get(member.vertex()),
            Some(PlaneSide::Above | PlaneSide::Below)
        ) || matches!(member, BoundaryMember::Edge { edge, .. } if off_plane.contains_key(edge.key()))
    })
}

/// **Whether `face`, a spline wall whose every edge lies in the plane, is on
/// `side` of it**: it leaves an edge there, at the edge's middle, at an angle
/// to the plane decided past the band over the edge's extent. The way it leaves
/// is the face's outward normal crossed with the edge as the face walks it, at
/// the edge's own image on the wall. Every edge is asked, and a wall that
/// leaves two of them to the two sides crosses the plane, so it is on neither.
fn leaves_on<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: crate::live::FaceView<'_, T>,
    plane: &super::SplitPlane<T>,
    side: PlaneSide,
    band: geom_core::Band,
) -> bool {
    let read = |he: crate::HalfEdgeKey, edge: crate::live::EdgeView<'_, T>| {
        let curve = edge.certified()?;
        let (t0, t1) = curve.params();
        let t = geom::mid_param(t0, t1);
        let image = crate::pcurves::pcurve_of(body, he, band).ok()?;
        let image = image.eval(t);
        let (at, along) = curve.carrier().ders1(t);
        let along = if edge.record().he_plus == he {
            along
        } else {
            -along
        };
        let normal = crate::face_normal::spline_outward_normal_on_image(
            body,
            face.key(),
            (image.x, image.y),
            at,
            band,
        )
        .ok()?;
        let into = normal.vec().cross(along);
        let sine = into.dot(plane.normal.get()) / into.norm();
        let extent = geom_brep::edge_extent_inf(curve.carrier(), t0, t1);
        let margin = geom_core::Margin::levered(sine, extent);
        Some(geom_core::k_stats::one_sided(
            SplitFinishRead::WallLeaves,
            margin,
            band,
            "an edge that says no side leaves it to the others, and a wall that none says a side of is not held",
        ))
    };
    let mut says = [false; 2];
    let mut unread = geom_core::k_stats::Wanting::default();
    for member in face.boundary() {
        // loop-discard: audited — a lone vertex has no edge that the wall may leave the plane by, and
        // the vertex pass of `held_in_half_spaces` has asked its side
        let BoundaryMember::Edge { he, edge, .. } = member else {
            continue;
        };
        let Some(leaves) = read(he, edge) else {
            continue;
        };
        unread.note(&leaves);
        // Over a box, a member's edge may say the other side.
        if let Some(sign) = leaves.answers(geom_core::SizedPass::NonZero) {
            says[usize::from(PlaneSide::of_sign(sign) == side)] = true;
        }
    }
    let [across, here] = says;
    if !here && !across {
        let _ = unread.rests();
    }
    here && !across
}

/// [`held_in_half_space`]'s edge arm: whether an edge on `carrier` over
/// `span`, both of whose ends are ON where `ends_on`, holds on `side`;
/// `true` where its middle is decided off the plane there. `reach` is the
/// edge's reach along the plane's normal, asked for only on a spline span
/// between two ON vertices whose middle is not.
fn edge_held<T: Decide>(
    (carrier, span): (&geom::Curve3<T>, (T, T)),
    ends_on: bool,
    reach: impl FnOnce() -> Option<(T, T)>,
    side: PlaneSide,
    plane: &super::SplitPlane<T>,
    band: geom_core::Band,
) -> Result<bool, HalfSpaceReading> {
    let spline = match carrier {
        geom::Curve3::Line(_) => return Ok(false),
        geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..) => false,
        geom::Curve3::Spiric { .. } if ends_on => return Err(HalfSpaceReading::Unvouched),
        geom::Curve3::Spiric { .. } => false,
        geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => true,
    };
    // A point read in band is no evidence of material across: only a
    // decided sign refuses.
    match crate::validate::decide_reported(
        SplitFinishRead::EdgeSide,
        geom_core::Margin::of(edge_mid_offset(carrier, span, plane)),
        band,
    ) {
        Ok(d) if PlaneSide::of_sign(d.sign) == side.opposite() => {
            Err(HalfSpaceReading::Point(d.margin))
        }
        Ok(d) if PlaneSide::of_sign(d.sign) == side => Ok(true),
        _ if spline && ends_on => match super::classify::reach_not_across(reach(), side, band) {
            Ok(true) => Ok(false),
            Ok(false) | Err(_) => Err(HalfSpaceReading::Unvouched),
        },
        _ => Ok(false),
    }
}

/// Classifies one component shell (module docs): section-face seeds,
/// else the uncut shell's own side ([`shell_side`]); returns (side,
/// has-any-non-section-face).
fn classify_shell<T: Decide>(
    body: &Body<T>,
    shell: ShellKey,
    section_side: &SecondaryMap<FaceKey, PlaneSide>,
    sides: &SecondaryMap<VertexKey, PlaneSide>,
    plane: &super::SplitPlane<T>,
    band: geom_core::Band,
) -> Result<(PlaneSide, bool), SplitFinishError> {
    let shell_data = body
        .get_shell(shell)
        .ok_or(unresolved(EntityId::Shell(shell)))?;
    let mut side: Option<PlaneSide> = None;
    let mut has_real_face = false;
    for &face in &shell_data.faces {
        match section_side.get(face) {
            Some(&s) => match side {
                None => side = Some(s),
                Some(prev) if prev != s => {
                    return Err(SplitFinishError::TornComponent { shell });
                }
                Some(_) => {}
            },
            None => has_real_face = true,
        }
    }
    if let Some(s) = side {
        return Ok((s, has_real_face));
    }
    // No section face: an uncut component.
    match shell_side(body, shell, sides, plane, band)? {
        Some(s) => Ok((s, has_real_face)),
        None => Err(SplitFinishError::UnclassifiableComponent { shell }),
    }
}

/// **A torn section curve panics before the description writes**: on a
/// split cube's lower half, a torn curve on the section face's first
/// boundary edge panics naming the link, with the body unchanged. Two
/// reads name that link: the description's own, and
/// the plan of the door that writes it ([`crate::wedge_reach::Describing::restate_edge`]
/// or [`crate::Body::set_edge_curve`](crate::construction::Construct::set_edge_curve)), which every arm that describes
/// the edge reaches before its write. The row holds whichever
/// panics first, so it cannot tell the two apart.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_hop_rows {
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::entity::{EntityId, GeomRef, LoopBoundary};
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    #[test]
    fn a_torn_section_curve_panics_before_any_write() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let cube = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            tol,
        );
        let mut cube = cube;
        crate::test_support_fixtures::describe_as_intersections(&mut cube, tol);
        let cube = crate::test_support::finished("the cube", cube, tol);
        let split = crate::splitting::split(&cube, &plane, tol).unwrap();
        let mut body = crate::Body::clone(split.below.body().unwrap());
        let face = body
            .faces()
            .find(|(_, f)| {
                matches!(
                    body.get_surface(f.surface),
                    Ok(geom::Surface::Plane { frame, .. }) if (frame.origin().z - 0.5).abs() < 1e-12
                )
            })
            .map(|(k, _)| k)
            .unwrap();
        assert!(
            super::describe_section_boundary(&mut body.clone(), face, band, tol).is_ok(),
            "the sound section face's boundary is described"
        );
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the section face's outer loop is a cycle");
        };
        let edge = body.get_half_edge(first).unwrap().edge;
        let curve = body.get_edge(edge).unwrap().curve;
        body.curves.remove(curve);
        let named = format!(
            "{}'s curve names {}",
            EntityId::Edge(edge),
            GeomRef::Curve(curve)
        );
        assert_torn_op_panics(
            "describe_section_boundary",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| super::describe_section_boundary(b, face, band, tol),
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod walk_rows {
    use crate::wedge_reach::POINTS_WALKED;

    /// **A section face's boundary is one pass**: describing an `n`-gon
    /// cap's `n` edges, as the split does a face it promoted, visits the
    /// cap's `n` vertices and its `n` walls' four, once each. A holed
    /// plate's cap is the same to it: one face, of many edges.
    #[test]
    fn a_section_face_is_walked_once() {
        let tol = geom_core::Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        for n in [12_u32, 24] {
            let corner = |k| {
                let (s, c) = (core::f64::consts::TAU * f64::from(k) / f64::from(n)).sin_cos();
                (c, s)
            };
            let profile: Vec<_> = (0..n).map(corner).collect();
            let mut body = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol).body;
            let cap = body
                .face_views()
                .find(|f| f.edges().len() == n as usize)
                .unwrap()
                .key();
            let before = POINTS_WALKED.get();
            super::describe_section_boundary(&mut body, cap, band, tol).unwrap();
            let walked = POINTS_WALKED.get() - before;
            assert_eq!(walked, 5 * n as usize, "a cap of {n} edges");
        }
    }
}

/// `describe_section_boundary`'s smooth arm, on a section edge whose
/// neighbour's surface is swapped in place for one smooth against the
/// section plane at the edge's midpoint: the verdict of the must-carry
/// rule over the edge decides what the edge stores, or how it refuses.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod smooth_arm_rows {
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{KnifeEdge, KnifeEdgeSite, SplitFinishError};
    use crate::body::Body;
    use crate::entity::{EdgeKey, FaceKey, LoopBoundary};
    use geom::Surface;
    use geom_brep::SurfaceKey;

    struct SectionEdge {
        body: Body<f64>,
        face: FaceKey,
        edge: EdgeKey,
        s_self: SurfaceKey,
        s_other: SurfaceKey,
        mid: Point3<f64>,
        along: Vec3<f64>,
    }

    fn tol() -> Tol {
        Tol::witness()
    }

    /// The lower half of the unit cube split at `z = 0.5`, its section
    /// face, and the first edge of that face's outer loop. The section
    /// plane's normal is `+z`, and the neighbour's sense is set so its
    /// outward normal at the midpoint agrees with the section face's
    /// once its surface curves to `+z` there (a π seam, not a knife
    /// edge).
    fn section_edge() -> SectionEdge {
        let cube = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            tol(),
        );
        let mut cube = cube;
        crate::test_support_fixtures::describe_as_intersections(&mut cube, tol());
        let cube = crate::test_support::finished("the cube", cube, tol());
        let split = crate::splitting::split(&cube, &plane, tol()).unwrap();
        let mut body = crate::Body::clone(split.below.body().unwrap());
        let face = body
            .faces()
            .find(|(_, f)| {
                matches!(
                    body.get_surface(f.surface),
                    Ok(Surface::Plane { frame, .. })
                        if (frame.origin().z - 0.5).abs() < 1e-12 && frame.axis().z.abs() == 1.0
                )
            })
            .map(|(k, _)| k)
            .unwrap();
        let section = body.get_face(face).unwrap();
        let (s_self, sense_self) = (section.surface, section.sense);
        let LoopBoundary::Cycle { first } = body.get_loop(section.outer).unwrap().boundary else {
            panic!("the section face's outer loop is a cycle");
        };
        let edge = body.get_half_edge(first).unwrap().edge;
        let e = body.get_edge(edge).unwrap().clone();
        let mate = if e.he_plus == first {
            e.he_minus
        } else {
            e.he_plus
        };
        let other = body.face_of_half_edge(mate).unwrap();
        let s_other = body.get_face(other).unwrap().surface;
        let Ok(Surface::Plane {
            frame: carrier_frame,
            ..
        }) = body.get_surface(s_self).cloned()
        else {
            panic!("the section face is planar");
        };
        let normal = carrier_frame.axis();
        let outward_up = (normal.z > 0.0) == sense_self.same_sense();
        body.get_face_mut(other).unwrap().sense = geom_brep::FaceSense::of_same_sense(outward_up);
        let curve = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        let (p0, p1) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        let (mid, along) = (curve.mid_point(), (p1 - p0) / p0.distance(p1));
        SectionEdge {
            body,
            face,
            edge,
            s_self,
            s_other,
            mid,
            along,
        }
    }

    /// The unit cylinder under the section plane with axis `axis`
    /// through `mid − z`, so it touches the plane at `mid` and curves
    /// to `+z` there.
    fn cylinder_under(mid: Point3<f64>, axis: Vec3<f64>) -> Surface<f64> {
        cylinder_of_radius_under(mid, axis, 1.0)
    }

    /// [`cylinder_under`] of radius `r`.
    fn cylinder_of_radius_under(mid: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(mid - Vec3::unit_z() * r, axis, Vec3::unit_z()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        }
    }

    /// The section edge with its neighbour a cylinder of radius `r` along
    /// the edge under the plane, its material turned to face the
    /// section's: the two faces' outward normals opposed at the contact.
    fn opposed_wall(r: f64) -> (SectionEdge, FaceKey) {
        let mut edge = section_edge();
        *edge.body.surface_mut(edge.s_other).unwrap() =
            cylinder_of_radius_under(edge.mid, edge.along, r);
        let wall = edge
            .body
            .faces()
            .find(|(k, f)| f.surface == edge.s_other && *k != edge.face)
            .map(|(k, _)| k)
            .unwrap();
        let sense = edge.body.get_face(wall).unwrap().sense;
        edge.body.get_face_mut(wall).unwrap().sense = !sense;
        (edge, wall)
    }

    /// **An opposed curved wall is a knife edge, refused at every
    /// station.** A unit cylinder along the edge whose material faces the
    /// section's: the stations read the tangency with its outward normal
    /// opposed and its bend determinate, a wedge end the split does not
    /// build.
    #[test]
    fn an_opposed_curved_wall_refuses_as_a_knife_edge() {
        let (mut fx, wall) = opposed_wall(1.0);
        let band = Band::linear(tol()).unwrap();
        match super::describe_section_boundary(&mut fx.body, fx.face, band, tol()) {
            Err(SplitFinishError::KnifeEdge(KnifeEdge {
                wall: refused,
                at: KnifeEdgeSite::Edge(at),
            })) => {
                assert_eq!((refused, at), (wall, fx.edge), "the wall and its edge");
            }
            other => panic!("an opposed unit cylinder is a knife edge, got {other:?}"),
        }
    }

    /// **An opposed curved wall whose bend is in band refuses at the
    /// bend.** Against the plane a cylinder of radius `R` along the edge
    /// bends away at `κ_rel = 1/R`, and the bend is metered as the
    /// sagitta `κ_rel·L²/2` over the folded arm `L`, which for so flat a
    /// wall is the faces' extent (`crate::edge_wedge_reach`). Taking
    /// `R = L²/(2·m)`, `m = √(zero·escalate)` the band's geometric mean,
    /// puts the sagitta at `m`, strictly inside `(zero, escalate)` at
    /// every ε. The fold meters a tangency's bend before it reads which
    /// end the faces make, as tier 3 does: the edge refuses
    /// `WedgeEscalated` at the bend rung, not as a knife edge.
    #[test]
    fn an_opposed_wall_whose_bend_is_in_band_refuses_at_the_bend() {
        let band = Band::linear(tol()).unwrap();
        let reach = {
            let fx = section_edge();
            crate::edge_wedge_reach(&fx.body, fx.edge, band)
                .unwrap()
                .below()
                .length()
        };
        let mean = (band.zero() * band.escalate()).sqrt();
        let (mut fx, _) = opposed_wall(reach * reach / (2.0 * mean));
        match super::describe_section_boundary(&mut fx.body, fx.face, band, tol()) {
            Err(SplitFinishError::WedgeEscalated { edge, escalation }) => {
                assert_eq!(edge, fx.edge, "the refusal names the edge");
                assert_eq!(
                    escalation.rung(),
                    geom_brep::WedgeRung::Bend,
                    "the bend is metered first: {escalation:?}"
                );
            }
            other => panic!("an in-band bend refuses at the bend, got {other:?}"),
        }
    }

    /// **A corner at a station off the faces' crossing refuses at its
    /// sign, as tier 3 does.** The neighbour's cylinder runs ACROSS the
    /// edge, tangent to the section plane at the midpoint only: the
    /// witness reads smooth and the stations either side a corner, whose
    /// crease runs along the cylinder's axis, square to the edge. The
    /// edge's own direction reads that corner's sign a definite zero, so
    /// the whole-edge fold escalates at the sign before it compares the
    /// stations, and the split refuses with that rung.
    #[test]
    fn a_corner_at_a_station_off_the_crease_refuses_at_its_sign() {
        let SectionEdge {
            mut body,
            face,
            edge,
            s_other,
            mid,
            along,
            ..
        } = section_edge();
        *body.surface_mut(s_other).unwrap() = cylinder_under(mid, Vec3::unit_z().cross(along));
        let band = Band::linear(tol()).unwrap();
        match super::describe_section_boundary(&mut body, face, band, tol()) {
            Err(SplitFinishError::WedgeEscalated {
                edge: refused,
                escalation,
            }) => {
                assert_eq!(refused, edge, "the refusal names the edge");
                assert_eq!(
                    (escalation.rung(), escalation.diag().predicate),
                    (
                        geom_brep::WedgeRung::Sign,
                        geom_brep::WedgeRead::Sign.erased()
                    ),
                    "the corner's sign, read along an edge square to its crease"
                );
            }
            other => panic!("a corner off the crease refuses at its sign, got {other:?}"),
        }
    }

    /// **A refused material pairing ends as the pairing, offering a
    /// tolerance that decides it.** The neighbour is a cylinder
    /// along the edge, tilted about it so its normal leans `tilt` off the
    /// section's. Its radius is past the faces' reach `ARM` from the edge's
    /// middle, so that is the arm of every reading, and the faces are not
    /// read to run on where the pairing is undecided. In units of `ARM`, in
    /// which the rows below are, the wedge is `w = sin tilt` and the pairing
    /// margin `m = cos tilt`. Each row reads smooth with its pairing refused.
    /// At `K = 1.2` the 45° and 42° leans decide the pairing zero and the
    /// 30° lean leaves it in band; at `K = 10` a lean of `w = 0.0998`
    /// leaves it in band. Where the wedge reads zero at `m/K` (30°) that
    /// is the offer; elsewhere a tolerance just below `m/K` would leave
    /// the wedge in band, so the offer is `w/K`, which decides both.
    #[test]
    fn a_refused_pairing_ends_as_the_pairing_decision() {
        /// The section's unit square, from the middle of a side to a far
        /// corner.
        const ARM: f64 = 1.118_033_988_749_895;
        let deg = |d: f64| d.to_radians().sin();
        let rows = [
            ("45°, decided zero", (0.75, 0.9), deg(45.0), deg(45.0) / 1.2),
            ("42°, decided zero", (0.75, 0.9), deg(42.0), deg(42.0) / 1.2),
            (
                "30°, in band",
                (0.75, 0.9),
                deg(30.0),
                30.0_f64.to_radians().cos() / 1.2,
            ),
            ("K = 10, in band", (0.0999, 0.999), 0.0998, 0.0998 / 10.0),
        ];
        for (label, (zero, escalate), sin, offered) in rows {
            let [zero, escalate, offered] = [zero, escalate, offered].map(|x| ARM * x);
            let band = Band::new(zero, escalate).unwrap();
            let SectionEdge {
                mut body,
                face,
                edge,
                s_other,
                mid,
                along,
                ..
            } = section_edge();
            let cos = (1.0 - sin * sin).sqrt();
            let lean = Vec3::unit_z() * cos + Vec3::unit_z().cross(along) * sin;
            *body.surface_mut(s_other).unwrap() = Surface::Cylinder {
                frame: geom::Frame::new(mid - lean * 4.0, along, lean),
                radius: geom::Radius::fixture(4.0, geom_core::Tol::witness()),
            };
            let refusal = super::describe_section_boundary(&mut body, face, band, tol())
                .expect_err("a refused pairing refuses the split");
            let text = refusal.render(geom_brep::recourse::Reading::Build);
            assert!(
                text.starts_with(concat!(
                    geom_brep::material_pairing_clause!(),
                    " is undecided: "
                )),
                "{label}: the refusal names the pairing, got {text}"
            );
            let (_, ending) = text.split_once(". Recourse: ").expect("one recourse");
            let quoted: f64 = ending
                .strip_prefix(
                    "move the geometry so that edge's faces clearly run farther and none curves \
                     tightly there, or, if this length is intended, tighten the \
                     tolerance below ",
                )
                .and_then(|v| v.strip_suffix(" m"))
                .unwrap_or_else(|| panic!("{label}: the pairing's lever and offer, got {text}"))
                .parse()
                .unwrap();
            assert!(
                (quoted - offered).abs() <= 1e-9 * offered,
                "{label}: offers {quoted:e}, wants {offered:e}"
            );
            match refusal {
                SplitFinishError::WedgeEscalated {
                    edge: refused,
                    escalation,
                } if escalation.rung() == geom_brep::WedgeRung::Pairing => {
                    assert_eq!(refused, edge, "{label}: the refusal names the edge");
                }
                other => panic!("{label}: expected the pairing's refusal, got {other:?}"),
            }
            // The offer is true: just below it, the same pose describes.
            let (k, below) = (escalate / zero, 0.99 * quoted);
            let mut body = section_edge().body;
            *body.surface_mut(s_other).unwrap() = Surface::Cylinder {
                frame: geom::Frame::new(mid - lean * 4.0, along, lean),
                radius: geom::Radius::fixture(4.0, geom_core::Tol::witness()),
            };
            let tighter = Band::new(below, k * below).unwrap();
            if let Err(other) = super::describe_section_boundary(&mut body, face, tighter, tol()) {
                panic!(
                    "{label}: refuses again below the offer: {other_at}",
                    other_at = other.render(geom_brep::recourse::Reading::Build)
                );
            }
        }
    }

    /// **A section edge whose class is undecided is stated as its walls' row
    /// only where its faces run on**: the neighbour's plane laid 3 ε off the
    /// section's about the edge, over the far side of it, is described; laid
    /// over the section itself, a blade, it is refused. Red if the row is
    /// stated without asking which.
    #[test]
    fn an_undecided_section_edge_is_a_row_only_where_its_faces_run_on() {
        let band = Band::linear(tol()).unwrap();
        for runs_on in [true, false] {
            let SectionEdge {
                mut body,
                face,
                edge,
                s_other,
                mid,
                along,
                ..
            } = section_edge();
            let (sin, cos) = (3.0 * band.zero()).sin_cos();
            let lean = Vec3::unit_z() * cos + Vec3::unit_z().cross(along) * sin;
            *body.surface_mut(s_other).unwrap() = Surface::Plane {
                frame: geom::Frame::new(mid, lean, along),
            };
            if !runs_on {
                let other = crate::edge_faces(&body, edge)
                    .into_iter()
                    .find(|&f| f != face)
                    .unwrap();
                let sense = &mut body.get_face_mut(other).unwrap().sense;
                *sense = geom_brep::FaceSense::of_same_sense(!sense.same_sense());
            }
            // The section's other edges are between planes square to it.
            let described = super::describe_section_boundary(&mut body, face, band, tol());
            if runs_on {
                described.unwrap_or_else(|e| panic!("runs on: {e:?}"));
                let curve = body.get_edge(edge).unwrap().curve;
                let curve = body.get_curve_geom(curve).unwrap().certified().unwrap();
                let row = curve.description().shared_row();
                assert!(row.is_some(), "stated as {:?}", curve.description());
            } else {
                match described {
                    Err(SplitFinishError::WedgeEscalated { edge: refused, .. }) => {
                        assert_eq!(refused, edge);
                    }
                    other => panic!("a blade is refused as undecided, got {other:?}"),
                }
            }
        }
    }

    /// **A section edge whose pairing is undecided is stated as its walls'
    /// row where its faces run on**: the lean of
    /// [`a_refused_pairing_ends_as_the_pairing_decision`]'s 30° row, on a
    /// neighbour of radius 1. That radius levers the pairing, and the faces'
    /// whole reach, which is longer, levers whether they run on. Red if a
    /// wedge that its stations leave undecided is refused without asking
    /// whether the edge is a row.
    #[test]
    fn an_undecided_pairing_over_faces_that_run_on_is_a_row() {
        let SectionEdge {
            mut body,
            face,
            edge,
            s_other,
            mid,
            along,
            ..
        } = section_edge();
        let (sin, cos) = 30.0_f64.to_radians().sin_cos();
        let lean = Vec3::unit_z() * cos + Vec3::unit_z().cross(along) * sin;
        *body.surface_mut(s_other).unwrap() = Surface::Cylinder {
            frame: geom::Frame::new(mid - lean, along, lean),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let band = Band::new(0.75, 0.9).unwrap();
        super::describe_section_boundary(&mut body, face, band, tol())
            .unwrap_or_else(|e| panic!("the faces run on: {e:?}"));
        let curve = body.get_edge(edge).unwrap().curve;
        let curve = body.get_curve_geom(curve).unwrap().certified().unwrap();
        let row = curve.description().shared_row();
        assert!(row.is_some(), "stated as {:?}", curve.description());
    }

    /// **A tangency that no longer determines its locus is restated.**
    /// The edge first stores a certified `TangentIntersection` over its
    /// current pair (the neighbour a cylinder ALONG the edge, κ_rel =
    /// 1), then the neighbour's surface becomes the section plane
    /// itself: the citation still names the current pair, but the rule
    /// now answers under-determined, so the edge is restated as the
    /// conventional pair rather than kept.
    #[test]
    fn a_coherent_tangency_on_an_under_determined_edge_is_restated_conventionally() {
        let SectionEdge {
            mut body,
            face,
            edge,
            s_self,
            s_other,
            mid,
            along,
        } = section_edge();
        *body.surface_mut(s_other).unwrap() = cylinder_under(mid, along);
        let curve = body.get_edge(edge).unwrap().curve;
        let mut spec = body
            .get_curve_geom(curve)
            .unwrap()
            .certified()
            .unwrap()
            .restated_spec();
        spec.description = geom_brep::EdgeDescriptionSpec::TangentIntersection {
            pair: geom_brep::SurfacePair::new(s_self, s_other),
            witness: mid,
        };
        body.set_edge_curve(edge, spec, tol())
            .expect("plane against a unit cylinder along the edge certifies tangent");
        let Ok(Surface::Plane {
            frame: carrier_frame,
        }) = body.get_surface(s_self).cloned()
        else {
            panic!("the section face is planar");
        };
        *body.surface_mut(s_other).unwrap() = Surface::Plane {
            frame: carrier_frame,
        };
        let band = Band::linear(tol()).unwrap();
        super::describe_section_boundary(&mut body, face, band, tol())
            .expect("a flush neighbour describes conventionally");
        let curve = body.get_edge(edge).unwrap().curve;
        let stored = body.get_curve_geom(curve).unwrap().certified().unwrap();
        // The neighbour is now a second record of the section's plane,
        // and two records at rest are two surfaces: the edge rests on
        // their pair.
        match stored.description() {
            geom_brep::EdgeDescription::OnPair { pair } => assert_eq!(
                *pair,
                geom_brep::SurfacePair::new(s_self, s_other),
                "restated on the two records' pair"
            ),
            other => panic!("an under-determined edge keeps no tangency, got {other:?}"),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod escalation_endings {
    use geom_core::{Band, Decide, Decided, Indeterminate, MarginDiag, Sign};

    use super::SplitFinishError;
    use crate::entity::{EdgeKey, FaceKey};

    /// **A split's angle, bend and winding escalations end in the
    /// split's lever alone.** None is a size the user chose, so a margin
    /// read in the band offers no tolerance, a straddle no box to
    /// subdivide, and only a poisoned margin adds the note.
    #[test]
    fn split_escalations_end_in_the_lever_alone() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = 3e-9_f64
            .sign_within(band)
            .unwrap_err()
            .named(geom_core::test_support::StandIn::Reading.erased());
        let straddle = geom_core::k_stats::straddle(
            geom_core::test_support::StandIn::Reading,
            Decided {
                sign: Sign::Zero,
                margin: MarginDiag::value(0.5e-9),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
            Decided {
                sign: Sign::Positive,
                margin: MarginDiag::value(3e-8),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
            band,
        )
        .erased();
        let poisoned = Indeterminate {
            margin: MarginDiag::INVALID,
            ..read
        };
        let tail = ". Recourse: move the split plane or the geometry";
        for diag in [read, straddle] {
            for refusal in [
                SplitFinishError::WedgeEscalated {
                    edge: EdgeKey::default(),
                    escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Wedge, diag),
                },
                SplitFinishError::WedgeEscalated {
                    edge: EdgeKey::default(),
                    escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Bend, diag),
                },
                SplitFinishError::WholeBodySideEscalated {
                    edge: EdgeKey::default(),
                    diag,
                },
                SplitFinishError::SectionWindingUndecided {
                    face: FaceKey::default(),
                    unread: Some(crate::LoopTurnUnread::fixture(diag)),
                },
            ] {
                let text = refusal.render(geom_brep::recourse::Reading::Build);
                assert!(
                    text.contains(" is undecided: ") && text.ends_with(tail),
                    "the lever alone, got {text}"
                );
            }
        }
        let text = SplitFinishError::WedgeEscalated {
            edge: EdgeKey::default(),
            escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Wedge, poisoned),
        }
        .render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains(&format!("{tail}; ")),
            "a poisoned margin: the lever and the note, got {text}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod edge_on_faces_rows {
    use geom::CurveKind;
    use geom_brep::{CertCheck, CertifyError};
    use geom_core::{Band, Indeterminate, MarginDiag};

    use super::{SplitFinishError, of_attachment};
    use crate::entity::EdgeKey;
    use crate::euler::EulerOpError;
    use crate::geometry::SurfaceKey;

    /// **A section-boundary line chord's residual read in band is the
    /// input's, and nothing else is.** A line's residual against a
    /// surface it lies on, or its image's against the section chart, read
    /// in band where the edge is described or re-charted, refuses as the
    /// edge's own reading, ending in the lever alone. The same reading on a
    /// circle, an ellipse or a spline, a definite miss, the witness's
    /// residual, an endpoint pin and any other check stay the attachment
    /// gate's refusal.
    #[test]
    fn an_in_band_residual_on_a_line_is_the_edges_reading_and_nothing_else_is() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let edge = EdgeKey::default();
        let surface = SurfaceKey::default();
        let in_band = |predicate| Indeterminate {
            margin: MarginDiag::value(1e-9 * (1.0 + 5e-8)),
            band,
            predicate,
            terminal_sliver: false,
        };
        let escalated = |check, predicate| CertifyError::Escalated {
            check,
            sample: 8,
            cause: in_band(predicate),
        };
        let keyed_or_minted = |error: CertifyError| {
            [crate::EdgeSubject::Keyed(edge), crate::EdgeSubject::Minted]
                .map(|edge| EulerOpError::DescriptionUncertified { edge, error })
        };
        for (check, predicate) in [
            (
                CertCheck::SurfaceResidual { surface },
                geom_brep::CertifyRead::OnSurface1.erased(),
            ),
            (
                CertCheck::ChartResidual,
                geom_brep::EnvelopeRead::MapResidual.erased(),
            ),
        ] {
            for refusal in keyed_or_minted(escalated(check, predicate)) {
                let got = of_attachment(edge, CurveKind::Line, refusal.clone());
                assert!(
                    matches!(
                        got,
                        SplitFinishError::EdgeOnFacesEscalated { diag, .. }
                            if diag == in_band(predicate)
                    ),
                    "{check:?} in band on a line, {refusal:?}: {got:?}"
                );
                assert_eq!(
                    got.render(geom_brep::recourse::Reading::Build),
                    format!(
                        "whether an edge along the cut lies on both faces it bounds is \
                         undecided: {}. Recourse: move the split plane or the geometry so each \
                         edge and vertex that meets the plane lies clearly on it or clearly off \
                         it, and an edge that ends on it leaves it at a clear angle",
                        in_band(predicate).payload()
                    ),
                    "{check:?}: the reading and the lever alone"
                );
                for kind in [CurveKind::Circle, CurveKind::Ellipse, CurveKind::Nurbs] {
                    let got = of_attachment(edge, kind, refusal.clone());
                    assert!(
                        matches!(got, SplitFinishError::Euler(ref e) if *e == refusal),
                        "{check:?} on a {kind:?} stays the gate's: {got:?}"
                    );
                }
            }
        }
        let kernels = [
            CertifyError::ResidualExceeded {
                check: CertCheck::SurfaceResidual { surface },
                sample: 8,
                margin: MarginDiag::value(3e-8),
            },
            CertifyError::ResidualExceeded {
                check: CertCheck::ChartResidual,
                sample: 8,
                margin: MarginDiag::value(3e-8),
            },
            escalated(
                CertCheck::WitnessSurfaceResidual { surface },
                geom_brep::CertifyRead::WitnessOnSurface1.erased(),
            ),
            escalated(
                CertCheck::EndpointEnd,
                geom_brep::CertifyRead::EndpointEnd.erased(),
            ),
            escalated(
                CertCheck::Transversality,
                geom_brep::WedgeRead::Wedge.erased(),
            ),
        ];
        for error in kernels {
            for refusal in keyed_or_minted(error) {
                let got = of_attachment(edge, CurveKind::Line, refusal.clone());
                assert!(
                    matches!(got, SplitFinishError::Euler(ref e) if *e == refusal),
                    "stays the gate's: {got:?}"
                );
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod joined_lineage_rows {
    use std::collections::BTreeMap;

    use slotmap::SlotMap;

    use super::SplitNaming;
    use crate::EdgeJoin;
    use crate::PlaneSide;
    use crate::entity::{EdgeKey, VertexKey};

    /// **A side's joins may kill a split child before its parent.**
    /// Edge `e1` split into `e13`, and `e13` split twice (`e14`, `e15`);
    /// the join kills `e1`, then `e14`, then `e13`, so the row for `e13`
    /// comes after a row that names it as a parent. Each killed edge
    /// that held a record is recorded with its record's parent, and only
    /// those: `e1` held none.
    #[test]
    fn a_child_killed_before_its_parent_is_recorded_with_it() {
        let mut edges: SlotMap<EdgeKey, ()> = SlotMap::with_key();
        let [e1, e13, e14, e15] = [(); 4].map(|()| edges.insert(()));
        let mut vertices: SlotMap<VertexKey, ()> = SlotMap::with_key();
        let mut join = |gone, kept| EdgeJoin {
            vertex: vertices.insert(()),
            gone,
            kept,
            conventional: None,
        };
        let joins = vec![join(e1, e13), join(e14, e15), join(e13, e15)];
        let split_from = BTreeMap::from([(e13, e1), (e14, e13), (e15, e13)]);
        let mut naming = SplitNaming::default();
        naming.record_joins(PlaneSide::Above, &split_from, joins.clone());
        assert_eq!(
            naming.joined_lineage,
            BTreeMap::from([(e14, e13), (e13, e1)]),
            "each killed child, with the edge its record names"
        );
        assert_eq!(
            naming.edge_joins,
            joins
                .into_iter()
                .map(|j| (PlaneSide::Above, j))
                .collect::<Vec<_>>(),
            "every join, with its side"
        );
    }
}

/// `shell_side`'s ladder over the curved edges of a shell whose every
/// vertex reads ON, through both its readers (the uncut split and a cut
/// split's uncut component): an edge read in band refuses typed, and
/// only where no other edge decides the side.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod whole_body_side_rows {
    use geom_core::{Band, Point3, Tol, Vec3};
    use slotmap::SecondaryMap;

    use super::{RawPart, SplitFinishError, classify_shell, whole_body_side};
    use crate::PlaneSide;
    use crate::body::Body;
    use crate::entity::VertexKey;
    use crate::splitting::SplitPlane;
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, split_plane};

    /// A unit-cylinder wall over azimuth `[0, π]` and height `[0, 1]`:
    /// its two arcs' midpoints at `(0, 1, 0)` and `(0, 1, 1)`.
    fn wall<T: geom_core::Decide + crate::props::AtRestPolicy>(tol: Tol) -> Body<T> {
        let mut body = Body::new();
        cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.0, core::f64::consts::PI),
            (0.0, 1.0),
            tol,
        );
        body
    }

    /// Every vertex of `body` read ON the plane.
    pub(super) fn all_on<T: geom_core::Real>(body: &Body<T>) -> SecondaryMap<VertexKey, PlaneSide> {
        body.vertices().map(|(v, _)| (v, PlaneSide::On)).collect()
    }

    /// The plane with unit normal `n` whose offset at `(0, 1, 0)` is
    /// `offset`.
    fn plane(n: Vec3<f64>, offset: f64, tol: Tol) -> SplitPlane<f64> {
        let n = n / n.norm();
        split_plane(Point3::new(0.0, 1.0, 0.0) - n * offset, n, tol)
    }

    /// Every arc read in band: the side escalates, typed. One arc
    /// decided off the plane answers past the other's in-band reading.
    #[test]
    fn an_in_band_edge_refuses_typed_only_where_no_edge_decides() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let in_band = 0.5 * (band.zero() + band.escalate());
        let on = all_on(&wall::<f64>(tol));
        let got = whole_body_side(wall(tol), &on, &plane(Vec3::unit_y(), in_band, tol), tol);
        let Err(SplitFinishError::WholeBodySideEscalated { diag, .. }) = got else {
            panic!("every arc in band escalates the side: {got:?}")
        };
        assert_eq!(
            diag.predicate,
            crate::rows::SplitFinishRead::EdgeSide.erased(),
            "{diag:?}"
        );
        let tilted = plane(Vec3::new(0.0, 1.0, 0.1), in_band, tol);
        match whole_body_side(wall(tol), &on, &tilted, tol) {
            Ok((above, below)) => assert!(
                matches!(above, RawPart::Body(_)) && matches!(below, RawPart::Empty),
                "the decided arc answers Above"
            ),
            Err(e) => panic!("the arc at height 1 decides Above: {e:?}"),
        }
    }

    /// **A lone vertex is a vertex of its shell**: a bare seed, whose one
    /// vertex sits in its face's empty outer loop off the plane, lies on
    /// that vertex's side.
    #[test]
    fn a_shell_whose_one_vertex_is_lone_reads_that_vertexs_side() {
        let tol = Tol::witness();
        let mut body = Body::new();
        let seed = body
            .mvfs(Point3::new(0.0, 1.0, 1.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let mut sides = SecondaryMap::new();
        sides.insert(seed.vertex, PlaneSide::Above);
        match whole_body_side(body, &sides, &plane(Vec3::unit_z(), 0.0, tol), tol) {
            Ok((above, below)) => assert!(
                matches!(above, RawPart::Body(_)) && matches!(below, RawPart::Empty),
                "the lone vertex places its shell Above"
            ),
            Err(e) => panic!("the lone vertex decides Above: {e:?}"),
        }
    }

    /// **An offset that is not finite is a limit, not a side**: a plane
    /// whose origin lies at infinity puts every arc's midpoint `+∞` off
    /// it, which reads no sign ([`geom_core::ladder::decided`]), so the
    /// side refuses on the unreadable margin rather than answering Above.
    #[test]
    fn an_infinite_offset_refuses_on_an_unreadable_margin() {
        let tol = Tol::witness();
        let at_infinity = split_plane(
            Point3::new(0.0, f64::NEG_INFINITY, 0.0),
            Vec3::unit_y(),
            tol,
        );
        let got = whole_body_side(wall(tol), &all_on(&wall::<f64>(tol)), &at_infinity, tol);
        let Err(SplitFinishError::WholeBodySideEscalated { diag, .. }) = got else {
            panic!("an infinite offset escalates the side: {got:?}")
        };
        assert!(diag.margin.is_invalid(), "{diag:?}");
    }

    /// **A cut split's uncut component is placed by its curved edges**
    /// where every vertex reads ON: the wall's vertices lie on the plane
    /// `y = 0` and its arcs' midpoints above it, so the component is
    /// `Above`. Red when the component's fallback reads its vertices
    /// alone, which places nothing here.
    #[test]
    fn an_uncut_component_with_every_vertex_on_reads_its_curved_edges() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body = wall(tol);
        let (shell, _) = body.shells().next().expect("the wall's shell");
        let got = classify_shell(
            &body,
            shell,
            &SecondaryMap::new(),
            &all_on(&body),
            &plane(Vec3::unit_y(), 1.0, tol),
            band,
        );
        assert!(
            matches!(got, Ok((PlaneSide::Above, true))),
            "the arcs place the component Above: {got:?}"
        );
    }

    /// **A shell's side by its arcs records what every member records**: a
    /// wall whose vertices lie on the plane, its two arcs' middles off it to
    /// one side by depths about the band, still or moving.
    #[test]
    fn a_shells_side_records_what_every_member_records() {
        use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
        use geom_core::{Decide, Interval, UnitVec3};
        fn side<T: Decide>(body: &Body<T>, p: T, depths: [Off; 2]) -> Option<Option<PlaneSide>> {
            let [low, high] = depths.map(|d| off(p, d));
            // Its offset at `(0, 1, 0)` is the one and at `(0, 1, 1)` the other.
            let normal = UnitVec3::along(Vec3::new(T::zero(), T::one(), high - low));
            let middle = Point3::new(T::zero(), T::one(), T::zero());
            let plane = SplitPlane {
                origin: middle - normal.get() * low,
                normal,
            };
            let (shell, _) = body.shells().next().unwrap();
            let band = members::band(Tol::witness());
            super::shell_side(body, shell, &all_on(body), &plane, band).ok()
        }
        let tol = Tol::witness();
        let (point, over) = (wall(tol), wall(tol));
        let mut draw = Draw(0x1125_4001);
        let (mut tally, mut said) = (Tally::default(), std::collections::BTreeMap::new());
        for _ in 0..2_000 {
            // Neither reaches past the zero to the other side: the plane does
            // not cross the shell.
            let eps = tol.eps();
            let sign = draw.pick(&[-1.0, 1.0]);
            let depths = [(); 2].map(|()| {
                let by = draw.pick(&[0.0, 0.5, 0.97, 1.03, 5.0, 9.95, 10.05, 30.0, 1e5]);
                (0.0, sign * by * eps, draw.pick(&[0.0, 1.0, -1.0]))
            });
            let half = draw.pick(&[0.01, 0.1, 0.3]) * eps;
            trial(
                &mut tally,
                (half, tol),
                |p| {
                    let got = side::<Interval>(&over, p, depths);
                    *said.entry(format!("{got:?}")).or_insert(0) += 1;
                    got
                },
                |p| side::<f64>(&point, p, depths),
                || format!("{depths:?} ±{half:e}"),
            );
        }
        eprintln!("shell side: {said:?} {tally:?}");
        tally.holds("shell_side", 500);
    }
}

/// The finish's desync and operand arms, each from the state that makes
/// it where a body can be built in it, and each read at a door.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod desync_rows {
    use geom_brep::recourse::{Reading, defect_ending};
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
    use slotmap::SecondaryMap;

    use super::{
        CompletedSection, FinishDesync, SectionKind, SplitFinishError, below_chord_frame,
        classify_shell, whole_body_side,
    };
    use crate::PlaneSide;
    use crate::body::Body;
    use crate::entity::{EntityId, FaceKey, LoopKey, ShellKey, SolidKey, VertexKey};
    use crate::test_support_fixtures::{brick, split_plane};
    use crate::unresolved::Unresolved;

    fn z_plane(tol: Tol) -> crate::SplitPlane<f64> {
        split_plane(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), tol)
    }

    fn uncut(body: Body<f64>, sides: &SecondaryMap<VertexKey, PlaneSide>) -> SplitFinishError {
        let tol = Tol::witness();
        match whole_body_side(body, sides, &z_plane(tol), tol) {
            Err(e) => e,
            Ok(_) => panic!("the body has no side to land on"),
        }
    }

    /// **The operand's solid count is three states**: none is the
    /// caller's empty body, several is a body the split did not flatten,
    /// and one with no shell holds nothing to place.
    #[test]
    fn an_operand_that_is_not_one_solid_refuses_by_its_count() {
        let tol = Tol::witness();
        let none = SecondaryMap::new();
        assert!(
            matches!(uncut(Body::new(), &none), SplitFinishError::EmptyOperand),
            "no solid"
        );
        let mut two = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 0.25), tol);
        crate::test_support_fixtures::cube_into(
            &mut two,
            |x, y, z| Point3::new(x + 3.0, y, z),
            tol,
        );
        assert!(
            matches!(
                uncut(two, &none),
                SplitFinishError::Desync(FinishDesync::SolidsUnmerged { solids: 2 })
            ),
            "two solids"
        );
        let mut hollow = Body::<f64>::new();
        let seed = hollow
            .mvfs(Point3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        hollow.solids[seed.solid].shells.clear();
        assert!(
            matches!(
                uncut(hollow, &none),
                SplitFinishError::Desync(FinishDesync::NoShell { solid }) if solid == seed.solid
            ),
            "a solid with no shell"
        );
    }

    /// **A shell wholly in the plane is one arm on both paths**: the
    /// uncut body's read and the cut body's classification refuse it
    /// alike.
    #[test]
    fn a_shell_in_the_plane_is_unclassifiable_cut_or_uncut() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.5), geom_brep::FaceSense::ALONG)
            .unwrap();
        let mut sides = SecondaryMap::new();
        sides.insert(seed.vertex, PlaneSide::On);
        let cut = classify_shell(
            &body,
            seed.shell,
            &SecondaryMap::new(),
            &sides,
            &z_plane(tol),
            band,
        );
        assert!(
            matches!(
                cut,
                Err(SplitFinishError::UnclassifiableComponent { shell }) if shell == seed.shell
            ),
            "cut: {cut:?}"
        );
        assert!(
            matches!(
                uncut(body, &sides),
                SplitFinishError::UnclassifiableComponent { shell } if shell == seed.shell
            ),
            "uncut"
        );
    }

    /// **A key that does not resolve is named**, and a section loop that
    /// holds a lone vertex is a different state from a torn one.
    #[test]
    fn a_dangling_key_and_a_lone_loop_are_told_apart() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.5), geom_brep::FaceSense::ALONG)
            .unwrap();
        let stale = classify_shell(
            &body,
            ShellKey::default(),
            &SecondaryMap::new(),
            &SecondaryMap::new(),
            &z_plane(tol),
            band,
        );
        assert!(
            matches!(
                stale,
                Err(SplitFinishError::Desync(FinishDesync::Unresolved(
                    Unresolved::Record(EntityId::Shell(_))
                )))
            ),
            "a stale shell: {stale:?}"
        );
        let normal = UnitVec3::new(
            Vec3::unit_z(),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let section = |below_loop| CompletedSection {
            face: seed.face,
            above_loop: seed.r#loop,
            below_loop,
            kind: SectionKind::Area { slit: Vec::new() },
        };
        let lone = below_chord_frame(&body, &section(seed.r#loop), normal);
        assert!(
            matches!(
                lone,
                Err(SplitFinishError::Desync(FinishDesync::LoopNotACycle { face }))
                    if face == seed.face
            ),
            "a lone-vertex loop: {lone:?}"
        );
        let torn = below_chord_frame(&body, &section(LoopKey::default()), normal);
        assert!(
            matches!(
                torn,
                Err(SplitFinishError::Desync(FinishDesync::Unresolved(
                    Unresolved::Record(EntityId::Loop(_))
                )))
            ),
            "a stale loop: {torn:?}"
        );
    }

    /// **Every desync arm says what it found and ends in the defect
    /// ending at a door, and in nothing as a payload.** The arms no body
    /// here can be built into (the merge's pending faces, a null edge's
    /// missing copy, a section face off its loops, a side with no shell)
    /// are read as rendered.
    #[test]
    fn every_desync_arm_names_its_state_and_ends_as_a_defect() {
        let (face, vertex) = (FaceKey::default(), VertexKey::default());
        let arms = [
            (
                FinishDesync::Unresolved(Unresolved::Geometry(EntityId::Vertex(vertex))),
                "the geometry of vertex",
            ),
            (
                FinishDesync::MergePending {
                    side: PlaneSide::Above,
                },
                "pending faces",
            ),
            (
                FinishDesync::NullEdgeUncopied { vertex },
                "no copy of vertex",
            ),
            (
                FinishDesync::SectionLoops { face },
                "neither of its section's loops",
            ),
            (FinishDesync::LoopNotACycle { face }, "a lone vertex"),
            (
                FinishDesync::SideEmpty {
                    side: PlaneSide::Below,
                },
                "no shell on the below side",
            ),
            (
                FinishDesync::NoShell {
                    solid: SolidKey::default(),
                },
                "holds no shell",
            ),
            (FinishDesync::SolidsUnmerged { solids: 3 }, "holds 3 solids"),
        ];
        for (arm, says) in arms {
            let error = SplitFinishError::Desync(arm);
            let payload = error.to_string();
            assert!(payload.contains(says), "{arm:?}: {payload}");
            assert_eq!(payload, arm.to_string(), "{arm:?} is its own sentence");
            let ended = error.render(Reading::Build);
            assert_eq!(
                ended,
                format!("{payload}. {}", defect_ending(Reading::Build)),
                "{arm:?}"
            );
        }
        let empty = SplitFinishError::EmptyOperand.render(Reading::Build);
        assert!(
            empty.contains("Recourse:") && !empty.contains(defect_ending(Reading::Build)),
            "an empty operand is the caller's: {empty}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod parted_on_the_cut {
    use geom_core::{Point3, Tol, Vec3};

    use super::{RawPart, Sides};

    /// **A record the cut parts is consumed only where each cell reaches
    /// the cut** (`crates/topo/README.md`, the carry). Two bricks united
    /// along the line `(1, 1, z)`, their pinch's vertex-pair record, split
    /// by `x = 1`, which puts a brick on each side: carried through the
    /// split's lineage, the record is consumed, its two cells on vertices
    /// the split decided ON. The same carry with the ON set emptied, a
    /// lineage defect, refuses it `Parted`. Red on a carry that consumes
    /// every parted record, or none.
    #[test]
    fn a_parted_record_is_consumed_only_on_the_cut() {
        let tol = Tol::witness();
        let (operand, records) = crate::engine_pair_fixtures::pinched_bricks(tol);
        let plane = crate::test_support::split_plane(
            Point3::new(1.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            tol,
        );
        let (above, below, mut naming, ..) =
            super::super::split_direct(&operand, &plane, None, tol)
                .unwrap()
                .into_parts();
        let body = |p: RawPart<f64>| match p {
            RawPart::Body(b) => b,
            RawPart::Empty => panic!("a brick lies on each side"),
        };
        let (above, below) = (body(above), body(below));
        let band = geom_core::Band::linear(tol).unwrap();
        let carry = |naming: &super::SplitNaming| {
            Sides::of(Some(&above), Some(&below), naming).carried_across(&records, band, None)
        };
        let on = carry(&naming).expect("the record parted on the cut is consumed");
        assert!(
            on.above.is_empty() && on.below.is_empty(),
            "neither side carries the parted record: {on:?}"
        );
        naming.on_vertices.clear();
        assert!(
            matches!(
                carry(&naming),
                Err(crate::CarryRefusal::Parted { record: 0 })
            ),
            "with no vertex on the cut the parted record refuses"
        );
    }
}

/// **Each side holds only cells in its closed half-space**
/// ([`held_in_half_spaces`]), read on each arm.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod half_space_rows {
    use geom_core::{Band, Point3, Tol, Vec3};
    use slotmap::SecondaryMap;

    use super::{HalfSpaceReading, RawPart, SplitFinishError, edge_held, held_in_half_spaces};
    use crate::PlaneSide;
    use crate::body::Body;
    use crate::carve::carve;
    use crate::entity::{EntityId, VertexKey};
    use crate::test_support_fixtures::{
        CylFrame, cube_into, cube_topped_by, cyl_wall_sheet, raised_top, sphere_cap, split_plane,
    };

    /// Each vertex's verdict by its height against `z = 0`, as the
    /// reduce would read it at a clear offset; `on` for every vertex at
    /// `z = 0`.
    fn verdicts(body: &Body<f64>) -> SecondaryMap<VertexKey, PlaneSide> {
        body.vertex_points()
            .map(|(v, p)| {
                let side = match p.z {
                    z if z > 0.0 => PlaneSide::Above,
                    z if z < 0.0 => PlaneSide::Below,
                    _ => PlaneSide::On,
                };
                (v, side)
            })
            .collect()
    }

    fn the_refusal(got: Result<(), SplitFinishError>) -> (PlaneSide, EntityId, HalfSpaceReading) {
        match got {
            Err(SplitFinishError::CellOffItsSide {
                side,
                cell,
                reading,
            }) => (side, cell, reading),
            other => panic!("the side's cell refuses as CellOffItsSide: {other:?}"),
        }
    }

    /// **A face whose gap from the plane lies in the band is not held on its
    /// side.** The unit ball's south cap, its reach's gap above a level plane
    /// less its error between ε and Kε: the postcondition refuses the cap by its
    /// reach, and no escalation is left. Past the band the body holds. Red
    /// where a gap in the band holds a face.
    #[test]
    fn a_gap_in_the_band_does_not_hold_a_face_on_its_side() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (eps, far) = (band.zero(), band.escalate());
        let (body, cap) = sphere_cap(0.3, tol);
        let sides = verdicts(&body);
        for (gap, holds) in [((eps * far).sqrt(), false), (4.0 * far, true)] {
            let (plane, read) = crate::splitting::classify::plane_under(&body, cap, gap, tol);
            assert!((read - gap).abs() < 0.1 * gap, "a gap of {gap:e}: {read:e}");
            let run = geom_core::k_stats::Bracket::open();
            let got = super::held_in_half_space(&body, PlaneSide::Above, &sides, &plane, band);
            let left = run.finish();
            assert!(left.escalations.is_empty(), "{:?}", left.escalations);
            match got {
                Ok(()) => assert!(holds, "a gap of {gap:e} holds"),
                Err((cell, HalfSpaceReading::Reach)) => assert!(
                    !holds && cell == EntityId::Face(cap),
                    "a gap of {gap:e} refuses {cell:?}"
                ),
                other => panic!("a gap of {gap:e}: {other:?}"),
            }
        }
    }

    /// **The mutant: a shell binned on the wrong side.** Two unit cubes
    /// in one solid, one over `z ∈ [1, 2]` and one under `z ∈ [−2, −1]`,
    /// the plane `z = 0` between them. Binned honestly, each side holds;
    /// with the lower cube's shell sent above (the classification's
    /// verdict flipped for that one shell), the above side refuses at a
    /// vertex of it, by the verdict that put it below. Red where the
    /// postcondition is not read: nothing before the side's gate measures
    /// the sorted shells against the plane.
    #[test]
    fn a_shell_sent_to_the_wrong_side_refuses_at_its_vertex() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        cube_into(&mut body, |x, y, z| Point3::new(x, y, z + 1.0), tol);
        cube_into(&mut body, |x, y, z| Point3::new(x, y, z - 2.0), tol);
        let solid = body.merge_all_solids().unwrap().expect("one solid");
        let sides = verdicts(&body);
        let plane = split_plane(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), tol);
        let shells: Vec<_> = body.shells_of_solid(solid).unwrap().to_vec();
        let below_of = |shell| {
            let face = body.get_shell(shell).unwrap().faces[0];
            body.linked_face(face, EntityId::Shell(shell), "faces")
                .boundary()
                .all(|m| sides.get(m.vertex()) == Some(&PlaneSide::Below))
        };
        let (lower, upper): (Vec<_>, Vec<_>) = shells.iter().partition(|&&s| below_of(s));
        assert_eq!((lower.len(), upper.len()), (1, 1), "one cube each side");
        let honest = (
            RawPart::Body(carve(&body, solid, &upper).unwrap()),
            RawPart::Body(carve(&body, solid, &lower).unwrap()),
        );
        assert!(
            held_in_half_spaces(&honest, &sides, &plane, tol).is_ok(),
            "each cube holds on its own side"
        );
        let flipped = (
            RawPart::Body(carve(&body, solid, &shells).unwrap()),
            RawPart::Empty,
        );
        let (side, cell, reading) = the_refusal(held_in_half_spaces(&flipped, &sides, &plane, tol));
        assert_eq!(side, PlaneSide::Above, "the side holding the lower cube");
        let EntityId::Vertex(v) = cell else {
            panic!("a vertex of the lower cube names the refusal: {cell:?}")
        };
        assert_eq!(sides.get(v), Some(&PlaneSide::Below), "{v:?}");
        assert!(
            matches!(reading, HalfSpaceReading::Verdict(PlaneSide::Below)),
            "{reading:?}"
        );
    }

    /// **A vertex the reduce never placed refuses**: the two cubes binned
    /// honestly, with one vertex's verdict dropped, refuse at that vertex
    /// as `Unrecorded`. Red where a vertex with no verdict is passed.
    #[test]
    fn a_vertex_with_no_verdict_refuses_unrecorded() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        cube_into(&mut body, |x, y, z| Point3::new(x, y, z + 1.0), tol);
        let mut sides = verdicts(&body);
        let (dropped, _) = body.vertex_points().nth(3).expect("a cube has 8 vertices");
        sides.remove(dropped);
        let plane = split_plane(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), tol);
        let part = (RawPart::Body(body), RawPart::Empty);
        let (side, cell, reading) = the_refusal(held_in_half_spaces(&part, &sides, &plane, tol));
        assert_eq!(side, PlaneSide::Above);
        assert_eq!(
            cell,
            EntityId::Vertex(dropped),
            "the vertex with no verdict"
        );
        assert!(
            matches!(reading, HalfSpaceReading::Unrecorded),
            "{reading:?}"
        );
    }

    /// **A spline wall with no point of its boundary off the plane is held by
    /// the way it leaves its edges**, and not passed for its kind: the unit
    /// cube under the plane `z = 1`, its top a net on the plane at its edges.
    /// Where the middle rises 1e-3 over the plane it refuses at that face, and
    /// where it dips it holds. One that lies in the plane leaves it at no edge,
    /// and refuses. Red where every spline wall is passed, and where one is
    /// asked to be clear of the plane.
    #[test]
    fn a_spline_wall_with_its_boundary_on_the_plane_is_held_by_the_way_it_leaves() {
        let tol = Tol::witness();
        let plane = split_plane(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), tol);
        for rise in [1e-3, 0.0, -1e-3] {
            let (body, top) = cube_topped_by(raised_top(rise));
            let sides = body
                .vertex_points()
                .map(|(v, p)| {
                    let on = p.z == 1.0;
                    (v, if on { PlaneSide::On } else { PlaneSide::Below })
                })
                .collect();
            let part = (RawPart::Empty, RawPart::Body(body));
            let read = held_in_half_spaces(&part, &sides, &plane, tol);
            if rise < 0.0 {
                assert!(read.is_ok(), "a wall that dips below: {read:?}");
                continue;
            }
            let (side, cell, reading) = the_refusal(read);
            assert_eq!((side, cell), (PlaneSide::Below, EntityId::Face(top)));
            assert!(matches!(reading, HalfSpaceReading::Reach), "{reading:?}");
        }
    }

    /// **A wall that leaves one edge above the plane and another below it is on
    /// neither side**, whichever edge its boundary names first: the cube's top
    /// with its four edges in the plane, up beside one and down beside the edge
    /// across. Red against the first edge that decides.
    #[test]
    fn a_wall_that_leaves_its_edges_both_ways_is_held_by_neither_side() {
        use geom_core::spline::KnotVector;
        let tol = Tol::witness();
        let plane = split_plane(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), tol);
        for rise in [1e-3, -1e-3] {
            let control = (0..12_u32)
                .map(|k| {
                    let (i, j) = (k / 3, k % 3);
                    let z = match (i, j) {
                        (1, 1) => 1.0 + rise,
                        (2, 1) => 1.0 - rise,
                        _ => 1.0,
                    };
                    Point3::new(f64::from(i) / 3.0, f64::from(j) / 2.0, z)
                })
                .collect();
            let bezier = |degree| KnotVector::bezier(degree, (0.0, 1.0)).unwrap();
            let wall = geom::NurbsSurface::new(bezier(3), bezier(2), control, vec![1.0; 12]);
            let (body, top) = cube_topped_by(wall.unwrap());
            let sides = body
                .vertex_points()
                .map(|(v, p)| {
                    let on = p.z == 1.0;
                    (v, if on { PlaneSide::On } else { PlaneSide::Below })
                })
                .collect();
            let part = (RawPart::Empty, RawPart::Body(body));
            let (side, cell, reading) =
                the_refusal(held_in_half_spaces(&part, &sides, &plane, tol));
            assert_eq!((side, cell), (PlaneSide::Below, EntityId::Face(top)));
            assert!(matches!(reading, HalfSpaceReading::Reach), "{reading:?}");
        }
    }

    /// **A curved edge's midpoint read in band refuses nothing; one decided
    /// across refuses.** The half-cylinder wall below the plane `y = h`,
    /// its vertices at `y = 0` honestly `Below`: with its arcs' midpoints
    /// (`y = 1`) in band of the plane the side holds, and with them decided
    /// past it the side refuses at an arc. Red where an in-band midpoint
    /// refuses.
    #[test]
    fn an_arc_read_in_band_holds_and_one_decided_across_refuses() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let at = |offset: f64| {
            let mut body = Body::new();
            cyl_wall_sheet(
                &mut body,
                CylFrame::canonical(1.0),
                (0.0, core::f64::consts::PI),
                (0.0, 1.0),
                tol,
            );
            let sides = body
                .vertex_points()
                .map(|(v, _)| (v, PlaneSide::Below))
                .collect();
            let plane = split_plane(Point3::new(0.0, 1.0 - offset, 0.0), Vec3::unit_y(), tol);
            held_in_half_spaces(&(RawPart::Empty, RawPart::Body(body)), &sides, &plane, tol)
        };
        let in_band = 0.5 * (band.zero() + band.escalate());
        assert!(at(in_band).is_ok(), "an in-band midpoint is not across");
        let (_, cell, reading) = the_refusal(at(2.0 * band.escalate()));
        assert!(matches!(cell, EntityId::Edge(_)), "an arc: {cell:?}");
        assert!(matches!(reading, HalfSpaceReading::Point(_)), "{reading:?}");
    }

    /// **A spline between two ON ends is read by its middle, and by its
    /// whole reach where its middle is on the plane**: a cubic arch above
    /// the plane `y = 0` holds above and reads across below, as a circle
    /// arc there does; an S whose middle is on the plane and whose reach is
    /// not refuses on either side; one that lies in the plane holds on
    /// both, and vouches for neither.
    #[test]
    fn a_spline_with_both_ends_on_is_read_by_its_middle_and_its_reach() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let p = |x, y| Point3::new(x, y, 0.0);
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap();
        let cubic = |a: f64, b: f64| {
            geom::Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    knots.clone(),
                    vec![p(0.0, 0.0), p(1.0, a), p(3.0, b), p(4.0, 0.0)],
                    vec![1.0; 4],
                )
                .unwrap(),
            ))
        };
        let plane = split_plane(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), tol);
        let held = |carrier: &geom::Curve3<f64>, reach: (f64, f64), side| {
            edge_held(
                (carrier, (0.0, 1.0)),
                true,
                || Some(reach),
                side,
                &plane,
                band,
            )
        };
        let arch = (cubic(3.0, 3.0), (0.0, 3.0));
        assert!(matches!(held(&arch.0, arch.1, PlaneSide::Above), Ok(true)));
        assert!(matches!(
            held(&arch.0, arch.1, PlaneSide::Below),
            Err(HalfSpaceReading::Point(_))
        ));
        let (bent, flat) = (
            (cubic(3.0, -3.0), (-3.0, 3.0)),
            (cubic(0.0, 0.0), (0.0, 0.0)),
        );
        for side in [PlaneSide::Above, PlaneSide::Below] {
            let got = held(&bent.0, bent.1, side);
            assert!(
                matches!(got, Err(HalfSpaceReading::Unvouched)),
                "{side:?}: {got:?}"
            );
            let got = held(&flat.0, flat.1, side);
            assert!(matches!(got, Ok(false)), "{side:?}: {got:?}");
        }
        let circle = geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(2.0),
        ));
        let half = (0.0, core::f64::consts::PI);
        assert!(
            edge_held(
                (&circle, half),
                true,
                || None,
                PlaneSide::Above,
                &plane,
                band
            )
            .is_ok(),
            "the arc above holds above"
        );
        assert!(
            matches!(
                edge_held(
                    (&circle, half),
                    true,
                    || None,
                    PlaneSide::Below,
                    &plane,
                    band
                ),
                Err(HalfSpaceReading::Point(_))
            ),
            "the arc above is decided across from below"
        );
    }

    /// **A curved edge is read where its vertices say nothing**: a
    /// half-cylinder wall whose four vertices lie on the plane `y = 0`
    /// and whose two arcs bulge to `y = 1`. It holds above, and below it
    /// refuses at an arc, decided across. Red where an edge is read by
    /// its ends alone.
    #[test]
    fn an_arc_across_the_plane_refuses_where_its_ends_are_on() {
        let tol = Tol::witness();
        let mut body = Body::new();
        cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.0, core::f64::consts::PI),
            (0.0, 1.0),
            tol,
        );
        let sides = body
            .vertex_points()
            .map(|(v, _)| (v, PlaneSide::On))
            .collect();
        let plane = split_plane(Point3::new(0.0, 0.0, 0.0), Vec3::unit_y(), tol);
        let above = (RawPart::Body(body.clone()), RawPart::Empty);
        assert!(
            held_in_half_spaces(&above, &sides, &plane, tol).is_ok(),
            "the wall holds above"
        );
        let below = (RawPart::Empty, RawPart::Body(body));
        let (side, cell, reading) = the_refusal(held_in_half_spaces(&below, &sides, &plane, tol));
        assert_eq!(side, PlaneSide::Below);
        assert!(matches!(cell, EntityId::Edge(_)), "an arc: {cell:?}");
        assert!(matches!(reading, HalfSpaceReading::Point(_)), "{reading:?}");
    }

    /// **A face neither planar nor ruled is read by its reach**: the
    /// unit ball's cap below the rim `z = 0.5` holds below the plane
    /// `z = 0.75`; sent above the rim's own plane, where its vertices and
    /// rim arcs lie, it refuses at the cap, the one cell left to read.
    /// Red where such a face is read by its boundary alone.
    #[test]
    fn a_sphere_face_across_the_plane_refuses_by_its_reach() {
        let tol = Tol::witness();
        let (body, cap) = sphere_cap(0.5, tol);
        let plane = split_plane(Point3::new(0.0, 0.0, 0.75), Vec3::unit_z(), tol);
        let below: SecondaryMap<VertexKey, PlaneSide> = body
            .vertex_points()
            .map(|(v, _)| (v, PlaneSide::Below))
            .collect();
        let part = (RawPart::Empty, RawPart::Body(body.clone()));
        assert!(
            held_in_half_spaces(&part, &below, &plane, tol).is_ok(),
            "the cap holds below"
        );
        // The rim, lifted onto the plane: the cap still bulges below it.
        let rim = split_plane(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), tol);
        let on = body
            .vertex_points()
            .map(|(v, _)| (v, PlaneSide::On))
            .collect();
        let part = (RawPart::Body(body), RawPart::Empty);
        let (side, cell, reading) = the_refusal(held_in_half_spaces(&part, &on, &rim, tol));
        assert_eq!(side, PlaneSide::Above);
        assert_eq!(cell, EntityId::Face(cap), "the cap, past its rim plane");
        assert!(matches!(reading, HalfSpaceReading::Reach), "{reading:?}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod span_ending_rows {
    use geom_brep::recourse::Reading;
    use geom_brep::{SpanCap, WedgeEscalation, WedgeRung};
    use geom_core::{Band, Indeterminate, KERNEL_LIMIT_RECOURSE, MarginDiag, NOT_YET_ENDING};

    use super::SplitFinishError;
    use crate::entity::EdgeKey;

    /// **A wedge whose span's cap ran out ends on the kernel's limit, and one
    /// no bound reads on no way through yet.** Mutant: the spent arm taken
    /// out.
    #[test]
    fn a_spent_span_ends_on_the_kernels_limit() {
        let diag = Indeterminate {
            margin: MarginDiag::value(-0.5),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_brep::WedgeChartRead::Span.erased(),
            terminal_sliver: false,
        };
        for (escalation, ending) in [
            (
                WedgeEscalation::spent(diag, SpanCap::Halvings),
                KERNEL_LIMIT_RECOURSE,
            ),
            (WedgeEscalation::at(WedgeRung::Span, diag), NOT_YET_ENDING),
        ] {
            let edge = EdgeKey::default();
            let text = SplitFinishError::WedgeEscalated { edge, escalation }.render(Reading::Build);
            assert!(text.ends_with(ending), "{text}");
        }
    }
}
