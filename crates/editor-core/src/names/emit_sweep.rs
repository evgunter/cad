//! Sweep-op name emission (spec D2): a mechanical zip of the sweep
//! emitters' output maps (`Extruded`, `Revolved`, `Lofted`, `PathSwept` — indexed by
//! the profile's canonical positions) with the role vocabulary, each
//! position spelled by the piece it is (`eval::ProfilePieces`,
//! `names/README.md` "N1, the profile pieces"). Rim edges and cap vertices are derived by
//! COMBINATORIAL adjacency between emitted anchors (unique shared
//! edge; endpoint intersection) — exact wiring facts, never geometric
//! matching.

use std::sync::Arc;

use geom_brep::Convexity;
use geom_core::{Decide, Real};
use sweep::{Extruded, Seam};
use topo::{Body, EdgeKey, EdgeRun, FaceKey, VertexKey};

use super::defer::TieRows;
use super::emit::{NamingError, Rim, RimShare, edge_ends, ent, name1, rim_between};
use super::emit_topo::{EdgePieces, Lone, name_edge_pieces};
use super::role::{
    CapEnd, EdgeTurnTo, EntityKind, LoftFacing, LoftRim, MeridianEnd, NameRef, PartEnd, PieceRun,
    ProfileEdgeRef, ProfileVertexRef, RegionRef, RoleSeg,
};
use super::table::{EntityKey, NameTable};
use crate::eval::ProfilePieces;
use crate::node::{RecipeNodeId, SectionId, StrutId};

/// **An OFF-AXIS meridian vertex that stays unresolved.** Not a shape
/// limitation: an off-axis vertex always has a rim, and a meridian edge
/// at it (partial chains are total; the full case omits only on-axis
/// segments, whose endpoints are poles), so the rim ∩ meridian anchor
/// always runs — reaching this means the two share both endpoints or
/// none, i.e. the built topology contradicts the key bundle the sweep
/// minted with it. Poles do not come this way at all: they are looked
/// up in the sweep's `poles` export.
#[track_caller]
fn unresolved(rim: EdgeKey, l: usize, v: usize) -> ! {
    unreachable!(
        "the revolve's off-axis meridian vertex at loop {l}, vertex {v} is unresolved: rim \
         {rim:?} shares exactly one endpoint with no meridian beside it, though the sweep \
         mints the rim and the meridians at an off-axis vertex together"
    )
}

/// **A canonical position with no piece**: the pieces and the swept
/// maps were built from one profile, so a position the one has and the
/// other lacks is the two disagreeing.
#[track_caller]
fn no_piece(l: usize, at: &[usize]) -> ! {
    unreachable!(
        "the swept canonical position {at:?} of loop {l} has no profile piece, though the \
         pieces and the sweep's maps are built from one validated profile"
    )
}

/// The piece canonical segment `k` of loop `l` is.
#[track_caller]
pub(crate) fn edge_at(pieces: &ProfilePieces, l: usize, k: usize) -> ProfileEdgeRef {
    match pieces.edge(l, k) {
        Some(piece) => piece,
        None => no_piece(l, &[k]),
    }
}

/// The region canonical loop `l` bounds from outside.
#[track_caller]
fn region_at(pieces: &ProfilePieces, l: usize) -> RegionRef {
    match pieces.region(l) {
        Some(region) => region,
        None => no_piece(l, &[]),
    }
}

/// The piece canonical vertex `v` of loop `l` is.
#[track_caller]
fn vertex_at(pieces: &ProfilePieces, l: usize, v: usize) -> ProfileVertexRef {
    match pieces.vertex(l, v) {
        Some(piece) => piece,
        None => no_piece(l, &[v]),
    }
}

/// The pieces the run of canonical segments `run` of loop `l` is.
#[track_caller]
fn run_at(pieces: &ProfilePieces, l: usize, run: &[usize]) -> PieceRun {
    match pieces.run(l, run) {
        Some(pieces) => pieces,
        None => no_piece(l, run),
    }
}

/// **The table a sweep's zip fills**, and the rows whose names two
/// entities can share.
///
/// A name over a profile's piece is one entity's, except over a loop that
/// is one closed side of a face, which the kernel draws as two segments:
/// nothing the document says tells one half from the other
/// (`names/README.md`, N1 "a face's own loop"), so what is swept of the two
/// is a tie (N2). Such a loop's rows wait here for each other, and any
/// other loop's are seated at once, so that a name two of its entities
/// would share is the bug that it is ([`super::table::DuplicateName`]).
struct Rows {
    table: NameTable,
    node: RecipeNodeId,
    /// The canonical loops that are one side in two halves.
    halved: Vec<bool>,
    shared: TieRows,
}

impl Rows {
    /// The rows of a sweep of `sections`, of which each has the other's
    /// loops.
    fn new(node: RecipeNodeId, sections: &[ProfilePieces]) -> Self {
        let loops = sections.first().map_or(0, |p| p.edges.len());
        Self {
            table: NameTable::new(),
            node,
            halved: (0..loops)
                .map(|l| sections.iter().any(|p| p.is_halved(l)))
                .collect(),
            shared: TieRows::default(),
        }
    }

    /// Names what no loop is under: the body, or a cap.
    fn whole(&mut self, kind: EntityKind, seg: RoleSeg, key: EntityKey) -> Result<(), NamingError> {
        self.table
            .insert(name1(kind, self.node, seg), ent(0, key))?;
        Ok(())
    }

    /// Names an entity over loop `l`.
    fn seat(
        &mut self,
        l: usize,
        name: super::role::StableName,
        key: EntityKey,
    ) -> Result<(), NamingError> {
        if self.halved.get(l) == Some(&true) {
            self.shared.push(NameRef::new(name), ent(0, key));
        } else {
            self.table.insert(name, ent(0, key))?;
        }
        Ok(())
    }

    /// The table, with every row seated.
    fn seated(mut self) -> Result<NameTable, NamingError> {
        self.shared.flush(&mut self.table)?;
        Ok(self.table)
    }
}

/// **How a loft's per-position roles are spelled**: a wall and a seam
/// by each section they span, by its id, with what the loft's struts give
/// them there, a wall its piece or the point it comes to
/// ([`LoftRim`]) and a seam its vertex (`RoleSeg::LoftWall`, `RoleSeg::LoftSeam`) —
/// every section where the wall is the only one at its position, a
/// degree-1 slab's two sections otherwise; an interior section's ring
/// edge and vertex by the section's id and its own piece; its caps'
/// rims and vertices by the end section's own. One profile and one id
/// per section, first to last.
///
/// Position `k` round a loop is strut `k` of the loft's match, and the
/// wall, rim or ring edge it starts. **Pieces alone name what a strut
/// starts at a vertex of every section it lies on**, since only one strut
/// starts a piece there. Where the strut ends part way along a piece of
/// one of them, several parts can lie on one tuple of pieces, so a part
/// states the two struts it lies between (`RoleSeg::Between`), and what is
/// at the strut states it (`RoleSeg::AtStrut`, `RoleSeg::AtFacing`). A
/// strut is said by its own id where the match lists it, and in a wrapped
/// loft, which lists none, by what faces as it does, so no name reads its
/// place in a list.
struct Sections<'a, T: Real> {
    pieces: &'a [ProfilePieces],
    ids: &'a [SectionId],
    struts: &'a sweep::Struts<T>,
    /// The ids of the struts the match lists, in its order.
    listed: &'a [StrutId],
}

/// What names a strut that ends part way along a side ([`Sections::at`]).
enum At {
    /// Its own id, where the match lists it.
    Listed(StrutId),
    /// The piece of a section whose direction it is at.
    Facing(SectionId, LoftFacing),
}

impl<T: Real> Sections<'_, T> {
    /// The canonical side section `i` gives wall `k` of loop `l`, or
    /// `None` where it gives the wall a corner.
    fn side(&self, i: usize, l: usize, k: usize) -> Option<usize> {
        match self.struts.round(l, i).rim(k) {
            sweep::Rim::Side { side, .. } => Some(side),
            sweep::Rim::Point(_) => None,
        }
    }

    /// The section a cap end lies on.
    fn end(&self, end: CapEnd) -> usize {
        match end {
            CapEnd::Start => 0,
            CapEnd::End => self.pieces.len() - 1,
        }
    }

    /// The sections slab `s` of `slabs` spans: every section where it is
    /// the only slab, its two otherwise.
    fn spanned(&self, s: usize, slabs: usize) -> core::ops::Range<usize> {
        if slabs == 1 {
            0..self.pieces.len()
        } else {
            s..s + 2
        }
    }

    /// The vertices strut `k` of loop `l` ends at in the sections `on`,
    /// `None` where it ends part way along a side of one of them.
    fn vertices(
        &self,
        l: usize,
        k: usize,
        on: core::ops::Range<usize>,
    ) -> Option<Vec<(SectionId, ProfileVertexRef)>> {
        on.map(|i| match self.struts.round(l, i).end(k) {
            sweep::StrutEnd::Vertex(v) => Some((self.ids[i], vertex_at(&self.pieces[i], l, v))),
            sweep::StrutEnd::Within { .. } => None,
        })
        .collect()
    }

    /// What strut `k` of loop `l` starts, named by `pieces`: with the
    /// strut it starts at and the one it ends at after them, where either
    /// ends part way along a side of one of the sections `on`.
    #[track_caller]
    fn part(
        &self,
        pieces: RoleSeg,
        (l, k): (usize, usize),
        on: core::ops::Range<usize>,
    ) -> Vec<RoleSeg> {
        let next = (k + 1) % self.struts.walls(l);
        let end = |k: usize| {
            if self.vertices(l, k, on.clone()).is_some() {
                return PartEnd::Vertex;
            }
            match self.at(l, k, on.clone()) {
                At::Listed(id) => PartEnd::Strut(id),
                At::Facing(section, at) => PartEnd::Facing(section, at),
            }
        };
        match (end(k), end(next)) {
            (PartEnd::Vertex, PartEnd::Vertex) => vec![pieces],
            (from, to) => vec![pieces, RoleSeg::Between(from, to)],
        }
    }

    /// What is at strut `k` of loop `l`, which ends part way along a side of
    /// one of the sections `on`: `pieces`, what it starts there, and the
    /// strut.
    #[track_caller]
    fn at_strut(
        &self,
        pieces: RoleSeg,
        (l, k): (usize, usize),
        on: core::ops::Range<usize>,
    ) -> Vec<RoleSeg> {
        let at = match self.at(l, k, on) {
            At::Listed(id) => RoleSeg::AtStrut(id),
            At::Facing(section, at) => RoleSeg::AtFacing(section, at),
        };
        vec![pieces, at]
    }

    /// What names strut `k` of loop `l` across the sections `on`. Struts
    /// that pass through the same points of all of them are one there, and
    /// the last of them speaks for it, whichever is asked of. Of the pieces
    /// that face as a wrapped loft's strut does, the one on the section of
    /// the least id names it.
    #[track_caller]
    fn at(&self, l: usize, k: usize, on: core::ops::Range<usize>) -> At {
        use sweep::FacedBy as By;
        let n = self.struts.walls(l);
        let one = |k: usize| on.clone().all(|i| self.struts.round(l, i).is_corner(k));
        let k = (0..n)
            .map(|step| (k + step) % n)
            .find(|&k| !one(k))
            .unwrap_or_else(|| unreachable!("a loop has a wall in every slab"));
        if let Some(at) = self.struts.listed(l, k) {
            return At::Listed(self.listed[at]);
        }
        let faced = self.struts.faced(l, k).iter();
        let Some(at) = faced.min_by_key(|at| self.ids[at.section]) else {
            unreachable!("a strut ends within a side only where it is listed or faces as a piece")
        };
        let p = &self.pieces[at.section];
        let arc = |side: usize, start: bool| {
            let e = edge_at(p, l, side);
            // The loop is walked in its canonical sense, and the arc named
            // as it is drawn.
            if start == p.reversed[l] {
                LoftFacing::ArcEnd(e)
            } else {
                LoftFacing::ArcStart(e)
            }
        };
        let facing = match at.by {
            By::Side(side) => LoftFacing::Side(edge_at(p, l, side)),
            By::ArcStart(side) => arc(side, true),
            By::ArcEnd(side) => arc(side, false),
            By::Vertex(v) => LoftFacing::Vertex(vertex_at(p, l, v)),
        };
        At::Facing(self.ids[at.section], facing)
    }

    /// What each of the sections `on` gives the wall past strut `k` of
    /// loop `l`.
    #[track_caller]
    fn wall_rims(&self, l: usize, k: usize, on: core::ops::Range<usize>) -> RoleSeg {
        RoleSeg::LoftWall(
            on.map(|i| {
                let p = &self.pieces[i];
                let rim = match self.struts.round(l, i).rim(k) {
                    sweep::Rim::Side { side, .. } => LoftRim::Side(edge_at(p, l, side)),
                    sweep::Rim::Point(sweep::StrutEnd::Vertex(v)) => {
                        LoftRim::Corner(vertex_at(p, l, v))
                    }
                    sweep::Rim::Point(sweep::StrutEnd::Within { side, .. }) => {
                        LoftRim::Within(edge_at(p, l, side))
                    }
                };
                (self.ids[i], rim)
            })
            .collect(),
        )
    }

    /// The wall past strut `k` of loop `l` across slab `s` of `slabs`.
    #[track_caller]
    fn wall(&self, l: usize, k: usize, s: usize, slabs: usize) -> Vec<RoleSeg> {
        let on = self.spanned(s, slabs);
        let rims = self.wall_rims(l, k, on.clone());
        self.part(rims, (l, k), on)
    }

    /// The wall–wall edge at strut `k` of loop `l` across slab `s` of
    /// `slabs`: by the vertices it joins, or at the strut after the wall
    /// it starts.
    #[track_caller]
    fn strut(&self, l: usize, k: usize, s: usize, slabs: usize) -> Vec<RoleSeg> {
        let on = self.spanned(s, slabs);
        if let Some(vertices) = self.vertices(l, k, on.clone()) {
            return vec![RoleSeg::LoftSeam(vertices)];
        }
        let rims = self.wall_rims(l, k, on.clone());
        self.at_strut(rims, (l, k), on)
    }

    /// The edge of interior section `i`'s ring past strut `k` of loop
    /// `l`, `None` where the section gives that wall a corner.
    #[track_caller]
    fn section_edge(&self, i: usize, l: usize, k: usize) -> Option<Vec<RoleSeg>> {
        let side = self.side(i, l, k)?;
        let piece = RoleSeg::LoftSectionEdge(self.ids[i], edge_at(&self.pieces[i], l, side));
        Some(self.part(piece, (l, k), i..i + 1))
    }

    /// The vertex of interior section `i` at strut `k` of loop `l`, said
    /// once for each vertex: by the last of its struts, the one its side
    /// leaves from, and `None` at the others.
    #[track_caller]
    fn section_vertex(&self, i: usize, l: usize, k: usize) -> Option<Vec<RoleSeg>> {
        let side = self.side(i, l, k)?;
        let (id, p) = (self.ids[i], &self.pieces[i]);
        Some(match self.struts.round(l, i).end(k) {
            sweep::StrutEnd::Vertex(v) => {
                vec![RoleSeg::LoftSectionVertex(id, vertex_at(p, l, v))]
            }
            sweep::StrutEnd::Within { .. } => {
                let piece = RoleSeg::LoftSectionEdge(id, edge_at(p, l, side));
                self.at_strut(piece, (l, k), i..i + 1)
            }
        })
    }

    /// The rim past strut `k` of loop `l` at `end`, `None` where the wall
    /// comes to a corner there.
    #[track_caller]
    fn rim(&self, end: CapEnd, l: usize, k: usize) -> Option<Vec<RoleSeg>> {
        let i = self.end(end);
        let side = self.side(i, l, k)?;
        let piece = RoleSeg::RimEdge(end, edge_at(&self.pieces[i], l, side).into());
        Some(self.part(piece, (l, k), i..i + 1))
    }

    /// The cap vertex at `end` at strut `k` of loop `l`, said once for
    /// each vertex, as [`Self::section_vertex`].
    #[track_caller]
    fn cap_vertex(&self, end: CapEnd, l: usize, k: usize) -> Option<Vec<RoleSeg>> {
        let i = self.end(end);
        let side = self.side(i, l, k)?;
        let p = &self.pieces[i];
        Some(match self.struts.round(l, i).end(k) {
            sweep::StrutEnd::Vertex(v) => vec![RoleSeg::CapVertex(end, vertex_at(p, l, v))],
            sweep::StrutEnd::Within { .. } => {
                let piece = RoleSeg::RimEdge(end, edge_at(p, l, side).into());
                self.at_strut(piece, (l, k), i..i + 1)
            }
        })
    }
}

/// Names every boundary entity of an extrusion (spec D2's extrude
/// vocabulary): caps, laterals, rims, struts, cap vertices, and the
/// output body. A lateral and its two rims are named by its run of
/// pieces (N1, "Swept walls over a run"); a strut and its two cap
/// vertices exist at a run's leading vertex only.
pub(crate) fn name_extrude<T: topo::AtRestPolicy + Decide>(
    node: RecipeNodeId,
    built: &Extruded<T>,
    pieces: &ProfilePieces,
) -> Result<Arc<NameTable>, NamingError> {
    let body = &built.body;
    let mut t = Rows::new(node, core::slice::from_ref(pieces));
    t.whole(EntityKind::Body, RoleSeg::OutputBody, EntityKey::Body)?;
    for r in &built.regions {
        for (end, face) in [(CapEnd::End, r.top), (CapEnd::Start, r.bottom)] {
            let region = region_at(pieces, r.loops.outer);
            t.whole(
                EntityKind::Face,
                RoleSeg::Cap(end, region),
                EntityKey::Face(face),
            )?;
        }
    }
    for (l, walls) in built.walls.iter().enumerate() {
        // A wall's segments are canonical; the vertex the sweep starts
        // each at is `Extruded::start_vertex` (the reversal's one home).
        let n: usize = walls.iter().map(|w| w.segments.len()).sum();
        let vertex = |c: usize| built.start_vertex(n, c);
        for wall in walls {
            let run: &[usize] = &wall.segments;
            let Some(&lead) = run.first() else {
                unreachable!(
                    "extruded wall {:?} of loop {l} sweeps no segment, though the sweep mints \
                     a wall per run of one segment or more",
                    wall.face
                );
            };
            t.seat(
                l,
                name1(
                    EntityKind::Face,
                    node,
                    RoleSeg::Lateral(run_at(pieces, l, run)),
                ),
                EntityKey::Face(wall.face),
            )?;
            t.seat(
                l,
                name1(
                    EntityKind::Edge,
                    node,
                    RoleSeg::LateralEdge(vertex_at(pieces, l, vertex(lead))),
                ),
                EntityKey::Edge(wall.strut),
            )?;
            let strut = edge_ends(body, wall.strut);
            for (end, rim) in [
                (CapEnd::End, wall.top_rim),
                (CapEnd::Start, wall.bottom_rim),
            ] {
                t.seat(
                    l,
                    name1(
                        EntityKind::Edge,
                        node,
                        RoleSeg::RimEdge(end, run_at(pieces, l, run)),
                    ),
                    EntityKey::Edge(rim),
                )?;
                // The run's cap vertex is where its strut meets its rim.
                let rim_ends = edge_ends(body, rim);
                let Some(vtx) = common_vertex(strut, rim_ends) else {
                    unreachable!(
                        "extruded wall {:?}'s rim {rim:?} (ends {rim_ends:?}) shares no single \
                         endpoint with its strut {:?} (ends {strut:?}), though the sweep mints \
                         the strut from the rims' common vertex",
                        wall.face, wall.strut
                    );
                };
                t.seat(
                    l,
                    name1(
                        EntityKind::Vertex,
                        node,
                        RoleSeg::CapVertex(end, vertex_at(pieces, l, vertex(lead))),
                    ),
                    EntityKey::Vertex(vtx),
                )?;
            }
        }
    }
    Ok(Arc::new(super::emit::finish(t.seated()?, body, 0)?))
}

/// Names every boundary entity of a screw sweep: the extrude's
/// vocabulary, with no turn in any name, since each segment draws one
/// wall however many turns there are. The end cap is the one the axis
/// leaves through, whichever the hand. The wall of a segment that is all
/// of its loop is built in parts, each composed after the whole as a
/// loft's sub-arcs are ([`RoleSeg::SubArc`], [`RoleSeg::SubArcJoint`]).
/// An outline's last end draws the edge its first corner does, one turn
/// on, and is named by that corner.
pub(crate) fn name_screw_sweep<T: topo::AtRestPolicy + Decide>(
    node: RecipeNodeId,
    built: &sweep::ScrewSwept<T>,
    pieces: &ProfilePieces,
) -> Result<Arc<NameTable>, NamingError> {
    let body: &Body<T> = &built.body;
    let mut t = Rows::new(node, core::slice::from_ref(pieces));
    t.whole(EntityKind::Body, RoleSeg::OutputBody, EntityKey::Body)?;
    let caps = [(CapEnd::End, built.top), (CapEnd::Start, built.bottom)];
    for (end, face) in caps {
        t.whole(
            EntityKind::Face,
            RoleSeg::Cap(end, region_at(pieces, 0)),
            EntityKey::Face(face),
        )?;
    }
    let rim = |wall: FaceKey, cap: FaceKey| match rim_between(body, wall, cap) {
        Rim::One(e) => e,
        Rim::NotOne(found) => unreachable!(
            "the screw sweep's wall {wall:?} and its cap {cap:?} share {} edge, though the sweep \
             ends each wall at each cap in one",
            match found {
                RimShare::NotAdjacent => "no",
                RimShare::Several => "more than one",
            }
        ),
    };
    // The vertex where `edge`, which runs from cap to cap beside `wall`,
    // meets `cap`.
    let foot = |edge: EdgeKey, wall: FaceKey, cap: FaceKey| {
        let rim = rim(wall, cap);
        let Some(vtx) = common_vertex(edge_ends(body, edge), edge_ends(body, rim)) else {
            unreachable!(
                "the screw sweep's edge {edge:?} shares no single end with the rim {rim:?} of \
                 the wall it bounds, though the sweep runs it from cap to cap"
            )
        };
        vtx
    };
    for (l, walls) in built.walls.iter().enumerate() {
        for (k, parts) in walls.iter().enumerate() {
            let run = || PieceRun::from(edge_at(pieces, l, k));
            for (q, &wall) in parts.iter().enumerate() {
                let part = || RoleSeg::SubArc(sub_arc(q));
                t.seat(
                    l,
                    named(
                        EntityKind::Face,
                        node,
                        cut(vec![RoleSeg::Lateral(run())], part(), parts.len()),
                    ),
                    EntityKey::Face(wall),
                )?;
                for (end, cap) in caps {
                    t.seat(
                        l,
                        named(
                            EntityKind::Edge,
                            node,
                            cut(vec![RoleSeg::RimEdge(end, run())], part(), parts.len()),
                        ),
                        EntityKey::Edge(rim(wall, cap)),
                    )?;
                }
            }
            let (&first, joint) = match (parts.as_slice(), built.joints[l][k]) {
                ([one], None) => (one, None),
                ([one, _], Some(joint)) => (one, Some(joint)),
                (parts, joint) => unreachable!(
                    "segment {k} of loop {l} has {} walls and the joint {joint:?}, though the \
                     sweep draws it as one wall, or as two and the edge between them",
                    parts.len()
                ),
            };
            // Corner `k` is where segment `k` starts.
            let (corner, seam) = (vertex_at(pieces, l, k), built.seams[l][k]);
            t.seat(
                l,
                name1(EntityKind::Edge, node, RoleSeg::LateralEdge(corner.clone())),
                EntityKey::Edge(seam),
            )?;
            for (end, cap) in caps {
                t.seat(
                    l,
                    name1(
                        EntityKind::Vertex,
                        node,
                        RoleSeg::CapVertex(end, corner.clone()),
                    ),
                    EntityKey::Vertex(foot(seam, first, cap)),
                )?;
            }
            let Some(joint) = joint else { continue };
            let part = RoleSeg::SubArcJoint(1);
            t.seat(
                l,
                named(
                    EntityKind::Edge,
                    node,
                    vec![RoleSeg::Lateral(run()), part.clone()],
                ),
                EntityKey::Edge(joint),
            )?;
            for (end, cap) in caps {
                t.seat(
                    l,
                    named(
                        EntityKind::Vertex,
                        node,
                        vec![RoleSeg::RimEdge(end, run()), part.clone()],
                    ),
                    EntityKey::Vertex(foot(joint, first, cap)),
                )?;
            }
        }
    }
    Ok(Arc::new(super::emit::finish(t.seated()?, body, 0)?))
}

/// A path sweep's leg as its name holds it.
fn leg(k: usize) -> u32 {
    u32::try_from(k).unwrap_or_else(|_| unreachable!("a path has fewer than 2³² legs"))
}

/// The first leg slab `slab` sweeps: the leg its walls and struts are
/// named by, and the joint into it.
fn first_leg(slab: &sweep::PathSlab) -> u32 {
    let Some(&k) = slab.legs.first() else {
        unreachable!("a path sweep's slab sweeps one leg or more")
    };
    leg(k)
}

/// Names every boundary entity of a path sweep: the extrude's
/// vocabulary, each wall, strut and joint composed with its leg
/// ([`RoleSeg::Leg`], [`RoleSeg::LegJoint`]). The caps, their rims and
/// their vertices are an extrude's. On each slab, each run's wall is
/// `[Lateral(run), Leg(k)]` and its strut `[LateralEdge(v), Leg(k)]`,
/// `k` the slab's first leg and `v` the run's leading vertex; at the
/// joint into slab `k`, the ring edge between two walls is
/// `[Lateral(run), LegJoint(k)]` and the ring vertex between two
/// struts `[LateralEdge(v), LegJoint(k)]`. A plane wall that runs on
/// across a joint is one face, named by the first leg it is built on,
/// and has no ring edge there.
pub(crate) fn name_path_sweep<T: topo::AtRestPolicy + Decide>(
    node: RecipeNodeId,
    built: &sweep::PathSwept<T>,
    pieces: &ProfilePieces,
) -> Result<Arc<NameTable>, NamingError> {
    let body = &built.body;
    let mut t = Rows::new(node, core::slice::from_ref(pieces));
    t.whole(EntityKind::Body, RoleSeg::OutputBody, EntityKey::Body)?;
    for r in &built.regions {
        for (end, face) in [(CapEnd::End, r.end_cap), (CapEnd::Start, r.start_cap)] {
            let region = region_at(pieces, r.loops.outer);
            t.whole(
                EntityKind::Face,
                RoleSeg::Cap(end, region),
                EntityKey::Face(face),
            )?;
        }
    }
    // Where a strut meets a rim or the next slab's strut.
    let meet = |strut: EdgeKey, other: EdgeKey| {
        let (a, b) = (edge_ends(body, strut), edge_ends(body, other));
        common_vertex(a, b).unwrap_or_else(|| {
            unreachable!(
                "path sweep strut {strut:?} (ends {a:?}) shares no single endpoint with edge \
                 {other:?} (ends {b:?}), though the sweep mints each strut from the ring \
                 vertex its rims and the next strut start at"
            )
        })
    };
    let mut walls: Vec<FaceKey> = Vec::new();
    for (s, slab) in built.slabs.iter().enumerate() {
        let k = first_leg(slab);
        let next = built.slabs.get(s + 1);
        for (l, runs) in slab.walls.iter().enumerate() {
            for (r, wall) in runs.iter().enumerate() {
                let run: &[usize] = &wall.segments;
                let Some(&lead) = run.first() else {
                    unreachable!(
                        "path-swept wall {:?} of loop {l} sweeps no segment, though the sweep \
                         mints a wall per run of one segment or more",
                        wall.face
                    );
                };
                let lateral = || RoleSeg::Lateral(run_at(pieces, l, run));
                let strut = || RoleSeg::LateralEdge(vertex_at(pieces, l, lead));
                if !walls.contains(&wall.face) {
                    walls.push(wall.face);
                    t.seat(
                        l,
                        named(EntityKind::Face, node, vec![lateral(), RoleSeg::Leg(k)]),
                        EntityKey::Face(wall.face),
                    )?;
                }
                t.seat(
                    l,
                    named(EntityKind::Edge, node, vec![strut(), RoleSeg::Leg(k)]),
                    EntityKey::Edge(wall.strut),
                )?;
                if s == 0 {
                    let rim = built.start_rims[l][r];
                    t.seat(
                        l,
                        name1(
                            EntityKind::Edge,
                            node,
                            RoleSeg::RimEdge(CapEnd::Start, run_at(pieces, l, run)),
                        ),
                        EntityKey::Edge(rim),
                    )?;
                    t.seat(
                        l,
                        name1(
                            EntityKind::Vertex,
                            node,
                            RoleSeg::CapVertex(CapEnd::Start, vertex_at(pieces, l, lead)),
                        ),
                        EntityKey::Vertex(meet(wall.strut, rim)),
                    )?;
                }
                let far = slab.far_rims[l][r];
                match next {
                    None => {
                        let Some(rim) = far else {
                            unreachable!(
                                "path-swept wall {:?} of loop {l} on the last slab has no end \
                                 rim, though the last slab's every wall meets the end cap",
                                wall.face
                            );
                        };
                        t.seat(
                            l,
                            name1(
                                EntityKind::Edge,
                                node,
                                RoleSeg::RimEdge(CapEnd::End, run_at(pieces, l, run)),
                            ),
                            EntityKey::Edge(rim),
                        )?;
                        t.seat(
                            l,
                            name1(
                                EntityKind::Vertex,
                                node,
                                RoleSeg::CapVertex(CapEnd::End, vertex_at(pieces, l, lead)),
                            ),
                            EntityKey::Vertex(meet(wall.strut, rim)),
                        )?;
                    }
                    Some(after) => {
                        let joint = RoleSeg::LegJoint(first_leg(after));
                        if let Some(ring) = far {
                            t.seat(
                                l,
                                named(EntityKind::Edge, node, vec![lateral(), joint.clone()]),
                                EntityKey::Edge(ring),
                            )?;
                        }
                        t.seat(
                            l,
                            named(EntityKind::Vertex, node, vec![strut(), joint]),
                            EntityKey::Vertex(meet(wall.strut, after.walls[l][r].strut)),
                        )?;
                    }
                }
            }
        }
    }
    Ok(Arc::new(super::emit::finish(t.seated()?, body, 0)?))
}

/// Names every boundary entity of a loft body (M6-3): caps, walls,
/// rims, seams, cap vertices, interior sections' rings and vertices,
/// output body, by the combinatorial zip below — per segment one wall
/// per sub-arc per slab, the first slab meeting the start cap and the
/// last the end cap, and adjacent slabs' walls each other, along the side
/// that section gives them, and at a vertex alone where it gives them a
/// corner — with a wall and a seam named
/// by the pieces its match pairs, one per section it spans (`sections`
/// and their `ids`, first to last), and by the strut where one of the
/// `listed` ids tells it apart ([`Sections`]). A segment the loft cuts at its
/// sub-arc joints names each piece after the whole, `SubArc(q)`, and
/// each joint `SubArcJoint(q)`.
pub(crate) fn name_loft<T: topo::AtRestPolicy + Decide>(
    node: RecipeNodeId,
    built: &sweep::Lofted<T>,
    sections: &[ProfilePieces],
    ids: &[SectionId],
    listed: &[StrutId],
) -> Result<Arc<NameTable>, NamingError> {
    name_loft_topology(
        node,
        &Sections {
            pieces: sections,
            ids,
            struts: &built.struts,
            listed,
        },
        &built.body,
        LoftKeys {
            end_cap: built.top,
            start_cap: built.bottom,
            side_faces: &built.side_faces,
            lateral_edges: &built.seam_edges,
            joint_edges: &built.joint_edges,
            rim_edges: &built.rim_edges,
        },
    )
}

/// The keys a loft's zip reads ([`sweep::Lofted`]'s).
struct LoftKeys<'a> {
    end_cap: FaceKey,
    start_cap: FaceKey,
    /// `[loop][segment][sub-arc][slab]`.
    side_faces: &'a [Vec<Vec<Vec<Option<FaceKey>>>>],
    /// `[loop][vertex][slab]`.
    lateral_edges: &'a [Vec<Vec<Seam>>],
    /// `[loop][segment][joint][slab]`, joint `i` between sub-arcs `i`
    /// and `i + 1`.
    joint_edges: &'a [Vec<Vec<Vec<Seam>>>],
    /// `[loop][segment][sub-arc][section]`, over the sections slabs meet
    /// at.
    rim_edges: &'a [Vec<Vec<Vec<Option<EdgeRun>>>>],
}

/// **The edges of a loft that its walls' turns part** ([`EdgeRun`]), each
/// with the name it has whole. The vertex where one turns is named after
/// the edge, by the crease past it ([`RoleSeg::Turn`]); the pieces, once
/// every vertex has its name, as the pieces of any edge are, by their ends
/// (`emit_topo::name_edge_pieces`). An edge nothing parts keeps its name.
#[derive(Default)]
struct Runs<'a>(Vec<(super::role::StableName, &'a EdgeRun)>);

impl<'a> Runs<'a> {
    /// Names `run`'s one edge over loop `l` `name`, or the vertices it turns at after
    /// it, its pieces to come ([`Self::pieces`]).
    fn name(
        &mut self,
        t: &mut Rows,
        l: usize,
        name: super::role::StableName,
        run: &'a EdgeRun,
    ) -> Result<(), NamingError> {
        if !run.is_parted() {
            return t.seat(l, name, EntityKey::Edge(run.first()));
        }
        for to in [Convexity::Convex, Convexity::Concave] {
            let mut path = name.path.clone();
            path.push(RoleSeg::Turn(match to {
                Convexity::Convex => EdgeTurnTo::Convex,
                Convexity::Concave => EdgeTurnTo::Concave,
            }));
            let at: Vec<_> = run
                .turns()
                .filter(|turn| turn.to == to)
                .map(|turn| EntityKey::Vertex(turn.vertex))
                .collect();
            let vertex = named(EntityKind::Vertex, name.node, path);
            // Two turns the same way along one edge have nothing to tell
            // them apart (N2, a tie).
            match at.as_slice() {
                [] => {}
                [one] => t.seat(l, vertex, *one)?,
                _ => {
                    for one in at {
                        t.shared.push(NameRef::new(vertex.clone()), ent(0, one));
                    }
                }
            }
        }
        self.0.push((name, run));
        Ok(())
    }

    /// Names every piece, in a table that holds each one's ends.
    fn pieces<T: Decide>(self, t: &mut NameTable, body: &Body<T>) -> Result<(), NamingError> {
        let mut pieces = EdgePieces::default();
        for (name, run) in &self.0 {
            let edges: Vec<EdgeKey> = run.pieces().collect();
            let base = NameRef::new(name.clone());
            name_edge_pieces(&mut pieces, t, false, &base, (body, 0), &edges, Lone::Whole);
        }
        let mut ties = TieRows::default();
        pieces.mint(t, &mut ties)?;
        ties.flush(t)?;
        Ok(())
    }
}

/// `seg` alone for a segment of one sub-arc, and `seg` then `part` for
/// one that is built in parts.
fn cut(mut seg: Vec<RoleSeg>, part: RoleSeg, pieces: usize) -> Vec<RoleSeg> {
    if pieces > 1 {
        seg.push(part);
    }
    seg
}

/// The name of `kind` minted by `node` at `path`.
fn named(kind: EntityKind, node: RecipeNodeId, path: Vec<RoleSeg>) -> super::role::StableName {
    super::role::StableName { kind, node, path }
}

/// A sub-arc index as its name holds it.
fn sub_arc(q: usize) -> u32 {
    u32::try_from(q).unwrap_or_else(|_| unreachable!("a segment has fewer than 2³² sub-arcs"))
}

/// The loft's zip: two caps, per-(loop, segment, sub-arc, slab) walls,
/// per-(loop, vertex, slab) seam edges and per-(loop, segment, joint,
/// slab) joint seams, each sub-arc's first and last walls meeting the
/// caps, and adjacent slabs' walls each other, along the one rim they
/// have there (a wall that comes to a corner has none), adjacent slabs'
/// seams at one interior vertex.
fn name_loft_topology<T: Decide>(
    node: RecipeNodeId,
    swept: &Sections<'_, T>,
    body: &Body<T>,
    keys: LoftKeys<'_>,
) -> Result<Arc<NameTable>, NamingError> {
    let LoftKeys {
        end_cap,
        start_cap,
        side_faces,
        lateral_edges,
        joint_edges,
        rim_edges,
    } = keys;
    let mut t = Rows::new(node, swept.pieces);
    let mut runs = Runs::default();
    t.whole(EntityKind::Body, RoleSeg::OutputBody, EntityKey::Body)?;
    for (end, face) in [(CapEnd::End, end_cap), (CapEnd::Start, start_cap)] {
        t.whole(
            EntityKind::Face,
            RoleSeg::Cap(end, region_at(&swept.pieces[swept.end(end)], 0)),
            EntityKey::Face(face),
        )?;
    }
    // The rim of loop `l`, segment `k`'s sub-arc `q` on the section below
    // slab `b`, or the end cap's past the last. A segment held flat
    // through every slab, the same line in every section, has the one
    // edge the two caps hold on all of them.
    let rim_at = |l: usize, k: usize, q: usize, b: usize| {
        let Some(rim) = rim_edges[l][k][q].get(b).and_then(Option::as_ref) else {
            unreachable!(
                "loop {l}'s segment {k} has no rim at slab boundary {b}, though the section there \
                 gives it a side"
            )
        };
        rim
    };

    // Walls, cap rims and interior rims, indexed by the emitter's
    // canonical (loop, segment, slab) maps and named by the pieces at
    // those positions, each sub-arc's after its segment's. A slab where
    // the piece has no wall names nothing: its rim is the one below or
    // above it.
    for (l, segs) in side_faces.iter().enumerate() {
        for (k, subs) in segs.iter().enumerate() {
            let pieces = subs.len();
            for (q, walls) in subs.iter().enumerate() {
                let part = RoleSeg::SubArc(sub_arc(q));
                for (s, wall) in walls.iter().enumerate() {
                    let Some(wall) = *wall else { continue };
                    t.seat(
                        l,
                        named(
                            EntityKind::Face,
                            node,
                            cut(swept.wall(l, k, s, walls.len()), part.clone(), pieces),
                        ),
                        EntityKey::Face(wall),
                    )?;
                }
                if let Some(rim) = swept.rim(CapEnd::Start, l, k) {
                    let name = named(EntityKind::Edge, node, cut(rim, part.clone(), pieces));
                    runs.name(&mut t, l, name, rim_at(l, k, q, 0))?;
                }
                if walls.iter().any(Option::is_some)
                    && let Some(rim) = swept.rim(CapEnd::End, l, k)
                {
                    let name = named(EntityKind::Edge, node, cut(rim, part.clone(), pieces));
                    runs.name(&mut t, l, name, rim_at(l, k, q, walls.len()))?;
                }
                // Two walls of consecutive slabs, or of slabs with only
                // wall-less slabs between them, meet along the rim of the
                // first section above the lower one.
                let held: Vec<usize> = (0..walls.len()).filter(|&s| walls[s].is_some()).collect();
                for &s in held.iter().rev().skip(1) {
                    // Both walls come to one corner of that section, and
                    // meet there alone.
                    let Some(edge) = swept.section_edge(s + 1, l, k) else {
                        continue;
                    };
                    let name = named(EntityKind::Edge, node, cut(edge, part.clone(), pieces));
                    runs.name(&mut t, l, name, rim_at(l, k, q, s + 1))?;
                }
            }
        }
    }

    // Struts, cap vertices and interior vertices. Strut `j` joins the
    // walls `j − 1` and `j`. Its vertex at each section is walked up its
    // struts ([`walk_corner`]), from the start rim that leaves its first
    // vertex.
    for (l, struts) in lateral_edges.iter().enumerate() {
        for (j, slabs) in struts.iter().enumerate() {
            for (s, strut) in slabs.iter().enumerate() {
                let Some(strut) = strut.own() else { continue };
                let name = named(EntityKind::Edge, node, swept.strut(l, j, s, slabs.len()));
                runs.name(&mut t, l, name, strut)?;
            }
            let from = swept.struts.round(l, 0).leaving(j);
            let rim = rim_at(l, from, 0, 0).first();
            for (vtx, at) in walk_corner(body, &runs_along(&lateral_edges[l], slabs), rim) {
                let role = match at {
                    Section::Start => swept.cap_vertex(CapEnd::Start, l, j),
                    Section::Interior(s) => swept.section_vertex(s, l, j),
                    Section::End => swept.cap_vertex(CapEnd::End, l, j),
                };
                let Some(role) = role else { continue };
                t.seat(
                    l,
                    named(EntityKind::Vertex, node, role),
                    EntityKey::Vertex(vtx),
                )?;
            }
        }
    }

    // Joint seams, their cap vertices and interior vertices: joint `i`
    // of segment `k` is the seam where sub-arc `i + 1` starts, named
    // `SubArcJoint(i + 1)` after the segment's wall, rim or section
    // edge, and walked up from the start rim of sub-arc `i + 1`. In a
    // section that gives the wall a corner, the joint ends at that
    // corner's vertex, which its strut names.
    for (l, segs) in joint_edges.iter().enumerate() {
        for (k, joints) in segs.iter().enumerate() {
            for (i, slabs) in joints.iter().enumerate() {
                let part = RoleSeg::SubArcJoint(sub_arc(i + 1));
                for (s, strut) in slabs.iter().enumerate() {
                    let Some(strut) = strut.own() else { continue };
                    let path = cut(swept.wall(l, k, s, slabs.len()), part.clone(), 2);
                    runs.name(&mut t, l, named(EntityKind::Edge, node, path), strut)?;
                }
                let from = swept.struts.round(l, 0).leaving(k);
                let first = if from == k { i + 1 } else { 0 };
                let rim = rim_at(l, from, first, 0).first();
                for (vtx, at) in walk_corner(body, &runs_along(&lateral_edges[l], slabs), rim) {
                    let head = match at {
                        Section::Start => swept.rim(CapEnd::Start, l, k),
                        Section::Interior(s) => swept.section_edge(s, l, k),
                        Section::End => swept.rim(CapEnd::End, l, k),
                    };
                    let Some(head) = head else { continue };
                    t.seat(
                        l,
                        named(EntityKind::Vertex, node, cut(head, part.clone(), 2)),
                        EntityKey::Vertex(vtx),
                    )?;
                }
            }
        }
    }

    let mut t = t.seated()?;
    runs.pieces(&mut t, body)?;

    Ok(Arc::new(super::emit::finish(t, body, 0)?))
}

/// The edge that `seams` runs along in each slab, its own or a strut's of
/// its loop's `struts`; `None` where it is pinned.
fn runs_along<'a>(struts: &'a [Vec<Seam>], seams: &'a [Seam]) -> Vec<Option<&'a EdgeRun>> {
    (seams.iter().enumerate())
        .map(|(s, seam)| match seam {
            Seam::Edge(run) => Some(run),
            Seam::Shared(strut) => struts[*strut][s].own(),
            Seam::Pinned => None,
        })
        .collect()
}

/// Where along the stack [`walk_corner`] found a vertex.
enum Section {
    /// The start cap.
    Start,
    /// Interior section `s`.
    Interior(usize),
    /// The end cap.
    End,
}

/// **A seam's vertices, walked up its struts**: at the start cap the
/// first strut's common vertex with `start_rim` (the start rim of the
/// wall the seam starts), or, where slab 0 pins it, that rim's start;
/// each strut then reaches the next section's vertex, and a slab that
/// pins it keeps it. `slabs` is the edge it runs along in each, whichever
/// strut's that is, and `None` where it is pinned. A vertex is reported at
/// the first section that holds it.
fn walk_corner<T: Decide>(
    body: &Body<T>,
    slabs: &[Option<&EdgeRun>],
    start_rim: EdgeKey,
) -> Vec<(VertexKey, Section)> {
    let first = match slabs.first().and_then(|run| run.map(EdgeRun::first)) {
        Some(strut) => {
            let (s0, s1) = edge_ends(body, strut);
            let (r0, r1) = edge_ends(body, start_rim);
            let Some(vtx) = common_vertex((s0, s1), (r0, r1)) else {
                unreachable!(
                    "loft strut {strut:?} (ends {:?}) and rim {start_rim:?} (ends {:?}) share \
                     no single endpoint, though the loft mints the strut between its walls' \
                     rims",
                    (s0, s1),
                    (r0, r1)
                );
            };
            vtx
        }
        None => edge_ends(body, start_rim).0,
    };
    let mut out = vec![(first, Section::Start)];
    let mut at = first;
    for (s, strut) in slabs.iter().enumerate() {
        let Some(strut) = strut else { continue };
        for piece in strut.pieces() {
            let (a, b) = edge_ends(body, piece);
            at = if a == at {
                b
            } else if b == at {
                a
            } else {
                unreachable!(
                    "loft strut piece {piece:?} (ends {:?}) does not leave the vertex {at:?} \
                     below it, though the loft mints each slab's strut from the last one's far \
                     end, and parts it from there up",
                    (a, b)
                )
            };
        }
        let section = if s + 1 == slabs.len() {
            Section::End
        } else {
            Section::Interior(s + 1)
        };
        out.push((at, section));
    }
    out
}

/// Names every boundary entity of a revolution (spec D2: the M2
/// band/pole/seam taxonomy, read off the `Revolved` maps). A wall, its
/// π twin and its meridians are named by the wall's run of pieces (N1,
/// "Swept walls over a run"); an on-axis run's one axis edge likewise.
///
/// Vertex resolution: a partial revolve's off-axis meridian vertices
/// are the two ends of the rim there, each the one it shares with a
/// meridian of that chain (a station has no rim and no entity); a full
/// wire's are
/// the two ends of each half-period rim, the seam one shared with an
/// angle-0 meridian beside it. On-axis (pole) vertices are LOOKED UP in
/// the sweep's `poles` export — a construction record, since the
/// builders know each pole by the operator that minted it. A pole
/// absent from the export is a vertex the sweep deleted (the full
/// case's omitted axis run, a plane disc's centre), so nothing is named
/// for it; had one been wrongly omitted, `check_total` would catch the
/// unnamed body vertex.
pub(crate) fn name_revolve<T: topo::AtRestPolicy + Decide>(
    node: RecipeNodeId,
    built: &sweep::Revolved<T>,
    pieces: &ProfilePieces,
) -> Result<Arc<NameTable>, NamingError> {
    let body = &built.body;
    let mut t = Rows::new(node, core::slice::from_ref(pieces));
    t.whole(EntityKind::Body, RoleSeg::OutputBody, EntityKey::Body)?;
    let pv = |l: usize, v: usize| vertex_at(pieces, l, v);
    let insert_face = |t: &mut Rows, l: usize, seg: RoleSeg, f| {
        t.seat(l, name1(EntityKind::Face, node, seg), EntityKey::Face(f))
    };
    let insert_edge = |t: &mut Rows, l: usize, seg: RoleSeg, e| {
        t.seat(l, name1(EntityKind::Edge, node, seg), EntityKey::Edge(e))
    };
    let insert_vertex = |t: &mut Rows, l: usize, seg: RoleSeg, v| {
        t.seat(
            l,
            name1(EntityKind::Vertex, node, seg),
            EntityKey::Vertex(v),
        )
    };

    // Each wall's run, as its pieces and its first canonical segment
    // (where the per-segment maps hold the run's one meridian and twin).
    let mut runs: Vec<Vec<(usize, PieceRun)>> = Vec::with_capacity(built.bands.len());
    for (l, bands) in built.bands.iter().enumerate() {
        let mut lr = Vec::with_capacity(bands.len());
        for band in bands {
            let Some(&first) = band.segments.first() else {
                unreachable!(
                    "revolved wall {:?} of loop {l} sweeps no segment, though the sweep mints \
                     a wall per run of one segment or more",
                    band.face
                );
            };
            let run = run_at(pieces, l, &band.segments);
            insert_face(&mut t, l, RoleSeg::Band(run.clone()), band.face)?;
            lr.push((first, run));
        }
        runs.push(lr);
    }
    for (l, vs) in built.rims.iter().enumerate() {
        for (v, rim) in vs.iter().enumerate() {
            if let Some(e) = rim {
                insert_edge(&mut t, l, RoleSeg::BandRim(pv(l, v)), *e)?;
            }
        }
    }

    match &built.kind {
        sweep::RevolvedKind::Partial {
            caps,
            start_meridians,
            end_meridians,
            ..
        } => {
            // A region's half-turn caps are one face where it meets the
            // axis, its axis edges inside it and a meridian joined across
            // a pole one edge in both chains
            // (`sweep::RevolvedKind::Partial`): each is named once, by its
            // start role.
            for (r, cap) in built.regions.iter().zip(caps) {
                let role = |end| RoleSeg::RevolveCap(end, region_at(pieces, r.loops.outer));
                t.whole(
                    EntityKind::Face,
                    role(MeridianEnd::Start),
                    EntityKey::Face(cap.start),
                )?;
                if cap.end != cap.start {
                    t.whole(
                        EntityKind::Face,
                        role(MeridianEnd::End),
                        EntityKey::Face(cap.end),
                    )?;
                }
            }
            let walls = built.walls();
            for (l, (ss, es)) in start_meridians.iter().zip(end_meridians).enumerate() {
                // Each run's one meridian (or axis edge) is held at
                // every segment of the run: name it once, by the run.
                let n = ss.len();
                let mut named = vec![false; n];
                for s in 0..n {
                    if named[s] {
                        continue;
                    }
                    // An axis edge inside a half turn's one cap is no
                    // edge: nothing to name, and no run to group it in.
                    let Some(start) = ss[s] else {
                        named[s] = true;
                        continue;
                    };
                    let held: Vec<usize> = (0..n).filter(|&k| ss[k] == Some(start)).collect();
                    let run = run_at(pieces, l, &held);
                    for &k in &held {
                        named[k] = true;
                    }
                    if walls[l][s].is_none() {
                        // The shared axis edge of an on-axis run.
                        insert_edge(&mut t, l, RoleSeg::AxisEdge(run.clone()), start)?;
                        continue;
                    }
                    insert_edge(
                        &mut t,
                        l,
                        RoleSeg::Meridian(MeridianEnd::Start, run.clone()),
                        start,
                    )?;
                    if let Some(end) = es[s].filter(|&end| end != start) {
                        insert_edge(&mut t, l, RoleSeg::Meridian(MeridianEnd::End, run), end)?;
                    }
                }
                let rims = &built.rims[l];
                for v in 0..rims.len() {
                    if let Some(p) = built.poles[l][v] {
                        // Pole: the same physical vertex in both chains.
                        insert_vertex(&mut t, l, RoleSeg::Pole(pv(l, v)), p)?;
                    } else if let Some(rim) = rims[v] {
                        // Off-axis: the rim's two ends, each the one a
                        // meridian of its chain beside it shares.
                        let ends = edge_ends(body, rim);
                        let beside = |chain: &[Option<EdgeKey>]| -> VertexKey {
                            let mut shared = [chain[(v + n - 1) % n], chain[v]]
                                .into_iter()
                                .flatten()
                                .filter_map(|m| common_vertex(ends, edge_ends(body, m)));
                            let Some(vertex) = shared.next() else {
                                unresolved(rim, l, v)
                            };
                            vertex
                        };
                        insert_vertex(
                            &mut t,
                            l,
                            RoleSeg::MeridianVertex(MeridianEnd::Start, pv(l, v)),
                            beside(ss),
                        )?;
                        insert_vertex(
                            &mut t,
                            l,
                            RoleSeg::MeridianVertex(MeridianEnd::End, pv(l, v)),
                            beside(es),
                        )?;
                    }
                }
            }
        }
        sweep::RevolvedKind::Full { meridians, .. } => {
            for (l, lr) in runs.iter().enumerate() {
                for (first, run) in lr {
                    if let Some(e) = meridians[l][*first] {
                        insert_edge(
                            &mut t,
                            l,
                            RoleSeg::Meridian(MeridianEnd::Seam, run.clone()),
                            e,
                        )?;
                    }
                }
            }
            // Every rim is a full-period self-loop whose (doubled)
            // endpoint IS the meridian vertex; a wire's tip on the axis
            // is its pole. A station has no rim and no entity.
            for l in 0..built.rims.len() {
                for (v, r) in built.rims[l].iter().enumerate() {
                    if let Some(p) = built.poles[l][v] {
                        insert_vertex(&mut t, l, RoleSeg::Pole(pv(l, v)), p)?;
                        continue;
                    }
                    let Some(e) = r else { continue };
                    let (a, b) = edge_ends(body, *e);
                    if a != b {
                        unreachable!(
                            "full revolve rim {e:?} at loop {l}, vertex {v} runs from {a:?} to \
                             {b:?}, though a full-period rim off the axis is minted as a \
                             self-loop"
                        );
                    }
                    insert_vertex(
                        &mut t,
                        l,
                        RoleSeg::MeridianVertex(MeridianEnd::Seam, pv(l, v)),
                        a,
                    )?;
                }
            }
        }
    }

    Ok(Arc::new(super::emit::finish(t.seated()?, body, 0)?))
}

/// The unique vertex two endpoint pairs share (`None` when disjoint
/// or when both endpoints coincide — callers treat as an emission
/// inconsistency).
pub(crate) fn common_vertex(
    a: (VertexKey, VertexKey),
    b: (VertexKey, VertexKey),
) -> Option<VertexKey> {
    let hit0 = a.0 == b.0 || a.0 == b.1;
    let hit1 = a.1 == b.0 || a.1 == b.1;
    match (hit0, hit1) {
        (true, false) => Some(a.0),
        (false, true) => Some(a.1),
        _ => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::TAU;

    use geom_core::{Arc2, Point2, Tol};
    use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};

    use super::*;
    use crate::eval::ProfilePieces;

    /// A one-segment circle about `(cx, 0)` of radius `r` (D1's full
    /// turn), its vertex at carrier angle 0.
    fn circle(cx: f64, r: f64) -> ProfileLoop<f64> {
        RawLoop::new([(
            Point2::new(cx + r, 0.0),
            Segment::Arc(Arc2 {
                centre: Point2::new(cx, 0.0),
                radius: r,
                sweep: TAU,
            }),
        )])
    }

    fn node() -> RecipeNodeId {
        RecipeNodeId::new(0, test_utils::refusal::tagged(1))
    }

    /// **A full revolve's axis cavities are named like its outer
    /// shell**: a profile meeting the axis in two or three runs, with
    /// square, round and pointed notches and a hole beside them,
    /// revolves to a body whose every cavity wall, meridian, rim and
    /// pole is named by the profile piece that sweeps it, and the
    /// table is total over the body (`check_total`), poles at both
    /// ends of each gap included.
    #[test]
    fn a_full_revolves_axis_cavities_are_named() {
        let axis = sweep::RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: geom_core::Vec2::new(0.0, 1.0),
        };
        let p = Point2::new;
        let column = [p(0.0, 0.0), p(2.0, 0.0), p(2.0, 5.0), p(0.0, 5.0)];
        let square = [p(0.0, 4.0), p(0.5, 4.0), p(0.5, 3.0), p(0.0, 3.0)];
        let pointed = [p(0.0, 2.0), p(0.5, 2.0), p(0.0, 1.0)];
        let hole = ProfileLoop::polygon([p(1.0, 1.0), p(1.5, 1.0), p(1.5, 2.0), p(1.0, 2.0)]);
        let round = RawLoop::new(
            [p(0.0, 0.0), p(2.0, 0.0), p(2.0, 3.0), p(0.0, 3.0)]
                .map(|q| (q, Segment::Line))
                .into_iter()
                .chain([
                    (
                        p(0.0, 2.0),
                        Segment::Arc(Arc2 {
                            centre: p(0.0, 1.5),
                            radius: 0.5,
                            sweep: -core::f64::consts::PI,
                        }),
                    ),
                    (p(0.0, 1.0), Segment::Line),
                ]),
        );
        let three_runs: Vec<Point2<f64>> = column
            .iter()
            .chain(&square)
            .chain(&pointed)
            .copied()
            .collect();
        // (what, loops, segments per loop, cavities)
        let cases = [
            (
                "three runs",
                vec![ProfileLoop::polygon(three_runs)],
                vec![11],
                2,
            ),
            ("round notch", vec![round], vec![6], 1),
            (
                "a hole beside a gap",
                vec![
                    ProfileLoop::polygon(column.iter().chain(&square).copied()),
                    hole,
                ],
                vec![8, 4],
                2,
            ),
        ];
        for (what, loops, counts, cavities) in cases {
            let profile = Profile::new(SketchPlane::<f64>::xy(), loops)
                .validate(Tol::witness())
                .unwrap_or_else(|e| panic!("{what}: the profile validates: {e:?}"));
            let built = sweep::revolve(&profile, axis, sweep::Revolution::Full, Tol::witness())
                .unwrap_or_else(|e| panic!("{what}: the profile revolves: {e:?}"));
            assert_eq!(built.cavities.len(), cavities, "{what}");
            let pieces = ProfilePieces::numbered(&counts);
            let table = name_revolve(node(), &built, &pieces)
                .unwrap_or_else(|e| panic!("{what}: the revolve is named: {e:?}"));
            if what == "three runs" {
                three_runs_walls_are_named_by_their_pieces(&built, &table, &pieces);
            }
        }
    }

    /// Each wall of the three-run column, cavity walls included, is the
    /// surface its own profile piece sweeps: read through the NAME and
    /// checked against the piece's geometry, so two walls' names
    /// swapped is red.
    fn three_runs_walls_are_named_by_their_pieces(
        built: &sweep::Revolved<f64>,
        table: &NameTable,
        pieces: &ProfilePieces,
    ) {
        use geom::Surface;
        // (piece, the swept surface): a plane at height y, a cylinder
        // of radius r, or a cone.
        enum Wall {
            Plane(f64),
            Cylinder(f64),
            Cone,
        }
        let walls = [
            (0, Wall::Plane(0.0)),
            (1, Wall::Cylinder(2.0)),
            (2, Wall::Plane(5.0)),
            (4, Wall::Plane(4.0)),
            (5, Wall::Cylinder(0.5)),
            (6, Wall::Plane(3.0)),
            (8, Wall::Plane(2.0)),
            (9, Wall::Cone),
        ];
        for (k, want) in walls {
            let name = name1(
                EntityKind::Face,
                node(),
                RoleSeg::Band(run_at(pieces, 0, &[k])),
            );
            let entry = table
                .lookup(&name)
                .unwrap_or_else(|| panic!("piece {k}'s wall is named"));
            let Some(face) = entry.entities()[0].key.face() else {
                panic!("piece {k}'s wall name holds a face")
            };
            let fits = match (want, built.body.face_surface(face).unwrap()) {
                (
                    Wall::Plane(y),
                    Surface::Plane {
                        frame: plane_frame, ..
                    },
                ) => {
                    let origin = plane_frame.origin();
                    (origin.y - y).abs() < 1e-12
                }
                (Wall::Cylinder(r), Surface::Cylinder { radius, .. }) => {
                    (radius.get() - r).abs() < 1e-12
                }
                (Wall::Cone, Surface::Cone(_)) => true,
                _ => false,
            };
            assert!(
                fits,
                "piece {k}'s wall name holds the surface piece {k} sweeps"
            );
        }
    }

    /// **A one-segment loop's revolve and loft are named whole**: the
    /// one meridian chain of a part turn is one self-loop at the loop's
    /// one vertex (`name_revolve` reads the rim end that self-loop
    /// shares, through `common_vertex`), so each wedge cap's copy of
    /// that vertex is named; the full turn and the loft
    /// name their one wall, its wrap edge and its vertices. Every table
    /// is total over its body (`check_total`).
    #[test]
    fn a_one_segment_loop_revolves_and_lofts_to_named_bodies() {
        let profile = Profile::new(SketchPlane::<f64>::xy(), vec![circle(3.0, 0.5)])
            .validate(Tol::witness())
            .unwrap();
        let axis = sweep::RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: geom_core::Vec2::new(0.0, 1.0),
        };
        let pieces = ProfilePieces::numbered(&[1]);
        for turn in [
            sweep::Revolution::Partial(1.25),
            sweep::Revolution::Partial(-1.25),
            sweep::Revolution::Full,
        ] {
            let built = sweep::revolve(&profile, axis, turn, Tol::witness()).unwrap();
            name_revolve(node(), &built, &pieces)
                .unwrap_or_else(|e| panic!("{turn:?}: the revolve is named: {e:?}"));
        }
        let section = vec![circle(0.0, 1.0)];
        let lofted = sweep::loft_body::<f64>(
            &[section.clone(), section],
            &sweep::test_support::stacked_at(&[0.0, 2.0]),
            &sweep::LoftMatch::InOrder,
            1,
            Tol::witness(),
        )
        .unwrap();
        name_loft(
            node(),
            &lofted,
            &[pieces.clone(), pieces],
            &[SectionId::new(1, 1), SectionId::new(2, 2)],
            &[],
        )
        .unwrap_or_else(|e| panic!("the loft is named: {e:?}"));
    }

    /// **A one-segment loop swept along a screw is two walls, parts of its
    /// one piece**: on each cap its corner is where the circle starts, its
    /// far side from the axis, and the joint between the parts is its near
    /// side, half way round. Each stands on its own cap, so a joint named
    /// at the corner, or on the other cap, is red.
    #[test]
    fn a_one_segment_loop_swept_along_a_screw_is_named_in_two_parts() {
        let (mid, r, rise) = (5.0e-3, 0.5e-3, 0.5e-3);
        let profile = Profile::new(SketchPlane::<f64>::xy(), vec![circle(mid, r)])
            .validate(Tol::witness())
            .expect("it validates");
        let section = sweep::ScrewSection::Beside {
            profile: &profile,
            axis: sweep::RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: geom_core::Vec2::new(0.0, 1.0),
            },
        };
        let built = sweep::screw_sweep(
            section,
            4.0 * rise,
            sweep::ScrewExtent::Turns(0.25),
            Tol::witness(),
        )
        .expect("a wire");
        let pieces = ProfilePieces::numbered(&[1]);
        let table = name_screw_sweep(node(), &built, &pieces).expect("it is named");
        let key = |kind, path: Vec<RoleSeg>| match table.lookup(&named(kind, node(), path.clone()))
        {
            Some(super::super::Entry::Unique(at)) => at.key,
            other => panic!("{path:?}: {other:?}"),
        };
        let run = || PieceRun::from(edge_at(&pieces, 0, 0));
        let stands = |key| {
            let EntityKey::Vertex(v) = key else {
                panic!("a vertex, not {key:?}")
            };
            let p = topo::readback::vertex_point(&built.body, v).expect("live");
            (p.x.hypot(p.z), p.y)
        };
        for (end, height) in [(CapEnd::Start, 0.0), (CapEnd::End, rise)] {
            let corner = vec![RoleSeg::CapVertex(end, vertex_at(&pieces, 0, 0))];
            let joint = vec![RoleSeg::RimEdge(end, run()), RoleSeg::SubArcJoint(1)];
            for (path, far) in [(corner, mid + r), (joint, mid - r)] {
                let (out, up) = stands(key(EntityKind::Vertex, path.clone()));
                assert!(
                    (out - far).abs() < 1e-9 && (up - height).abs() < 1e-9,
                    "{path:?} at {out}, {up} for {far}, {height}"
                );
            }
        }
        let wall = |q| {
            key(
                EntityKind::Face,
                vec![RoleSeg::Lateral(run()), RoleSeg::SubArc(q)],
            )
        };
        assert_ne!(wall(0), wall(1), "two walls");
    }

    /// **A loft with pinned corners is named whole**: a corner pinned in
    /// a slab has no strut there and is named at the first section that
    /// holds it, and a segment held at both ends with no wall in any slab
    /// is the edge both caps hold, named as its start rim. The wedge (a
    /// square turned about its edge), one corner pinned, and a hinge in
    /// one slab of three; every table total over its body.
    #[test]
    fn a_loft_with_pinned_corners_is_named_whole() {
        use geom_core::{Affine3, Vec3};
        use sweep::test_support::{pinned_square as square, rigid_places, turn_about as turn};
        let tol = Tol::witness();
        let places = |ms: &[Affine3<f64>]| rigid_places(ms, tol);
        for (what, ms) in [
            (
                "wedge",
                vec![
                    Affine3::identity(),
                    turn([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.5),
                ],
            ),
            (
                "one corner",
                vec![
                    Affine3::identity(),
                    turn([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], 0.5),
                ],
            ),
            (
                "hinge in one slab",
                vec![
                    Affine3::identity(),
                    turn([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], -0.3),
                    Affine3::translation(Vec3::new(0.0, 0.0, 2.0)),
                ],
            ),
        ] {
            let k = ms.len();
            let lofted = sweep::loft_body::<f64>(
                &vec![square(); k],
                &places(&ms),
                &sweep::LoftMatch::InOrder,
                1,
                tol,
            )
            .unwrap_or_else(|e| panic!("{what}: the loft builds: {e}"));
            let pieces = ProfilePieces::numbered(&[4]);
            let ids: Vec<SectionId> = (1..=k)
                .map(|i| SectionId::new(i as u32, i as u64))
                .collect();
            name_loft(node(), &lofted, &vec![pieces; k], &ids, &[])
                .unwrap_or_else(|e| panic!("{what}: the loft is named: {e:?}"));
        }
    }

    /// **A loft whose walls come to corners is named whole** (`finish`
    /// refuses an entity with no name and a name on two): a rectangle to
    /// a circle, whose every vertex has two struts, a half disc to a
    /// triangle, whose half circle's two pieces and the joint between them
    /// end at one corner, and three sections of which the middle gives
    /// corners to the walls on both sides of it.
    #[test]
    fn a_loft_whose_walls_come_to_corners_is_named_whole() {
        use profile::RawLoop;
        use sweep::test_support::{rectangle_to_circle, stacked_at, vertex_struts};
        let tol = Tol::witness();
        let ids = |k: usize| -> Vec<SectionId> {
            (1..=k)
                .map(|i| SectionId::new(i as u32, i as u64))
                .collect()
        };
        let listed: Vec<StrutId> = (0..8).map(|i| StrutId::new(i, u64::from(i))).collect();
        let named = |what: &str, lofted: &sweep::Lofted<f64>, sides: &[usize]| {
            let pieces: Vec<ProfilePieces> = sides
                .iter()
                .map(|&n| ProfilePieces::numbered(&[n]))
                .collect();
            name_loft(node(), lofted, &pieces, &ids(sides.len()), &listed)
                .unwrap_or_else(|e| panic!("{what}: the loft is named: {e:?}"))
        };
        let (sections, places, struts) = rectangle_to_circle(4.0, 6.0);
        let hull = sweep::loft_body::<f64>(&sections, &places, &struts, 1, tol)
            .unwrap_or_else(|e| panic!("the hull builds: {e}"));
        let table = named("rectangle to circle", &hull, &[4, 4]);
        let pieces = ProfilePieces::numbered(&[4]);
        let [below, above] = [ids(2)[0], ids(2)[1]];
        let triangle = name1(
            EntityKind::Face,
            node(),
            RoleSeg::LoftWall(vec![
                (below, LoftRim::Side(edge_at(&pieces, 0, 0))),
                (above, LoftRim::Corner(vertex_at(&pieces, 0, 3))),
            ]),
        );
        assert_eq!(
            table.lookup(&triangle),
            Some(&crate::names::Entry::Unique(ent(
                0,
                EntityKey::Face(hull.side_faces[0][1][0][0].expect("the first side's wall")),
            ))),
            "the wall over the rectangle's first side comes to the circle's south"
        );
        let triangle = |s: f64| {
            vec![profile::ProfileLoop::polygon(
                [(s, 0.0), (-0.5 * s, s), (-0.5 * s, -s)]
                    .map(|(x, y)| geom_core::Point2::new(x, y)),
            )]
        };
        let dee = vec![profile::test_support::bulge_loop(vec![
            (geom_core::Point2::new(0.0, -2.0), 1.0),
            (geom_core::Point2::new(0.0, 2.0), 0.0),
        ])];
        let to_one = sweep::loft_body::<f64>(
            &[dee, triangle(1.0)],
            &stacked_at(&[0.0, 3.0]),
            &vertex_struts(&[&[(2, &[0, 1, 1, 2]), (3, &[0, 0, 1, 2])]]),
            1,
            tol,
        )
        .unwrap_or_else(|e| panic!("the half disc to a triangle builds: {e}"));
        named("half disc to a triangle", &to_one, &[2, 3]);
        let (alternate, turned): (&[usize], &[usize]) = (&[0, 1, 1, 2, 2, 3], &[2, 2, 3, 3, 4, 4]);
        let two = sweep::loft_body::<f64>(
            &[triangle(2.0), triangle(-2.0), triangle(2.0)],
            &stacked_at(&[0.0, 2.0, 4.0]),
            &vertex_struts(&[&[(3, alternate), (3, turned), (3, alternate)]]),
            1,
            tol,
        )
        .unwrap_or_else(|e| panic!("the two slabs build: {e}"));
        named("corners between two slabs", &two, &[3, 3, 3]);
    }
}
