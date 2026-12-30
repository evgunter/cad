//! **What each edge of a cut's fused tool is of the tool**
//! (`names/README.md`, "Flush edges"): a cut reads the solids of its tool
//! that touch as one material (`crates/topo/README.md`,
//! `[topo.cut-material]`), so its result's edges are pieces of that
//! material's edges, and each of those is read here against the edges of
//! the tool by where it lies, as a union reads its finished edges against
//! its members'.
//!
//! The key that an edge of the material kept says nothing here: a join
//! runs several of the tool's edges, or one of them and a seam, into an
//! edge that keeps the key of one. Nor does the key of a vertex: the one that
//! two parts' corners became keeps the key of either. So a vertex is read here
//! too, as the tool's corners at its point ([`ToolEdges::at_vertex`]), and one
//! at no corner by the lines that meet there.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Sign};
use topo::{Body, EdgeKey, FaceKey, Operand, ToolVertex, VertexKey};

use super::discriminate::NameRead;
use super::emit::{NamingError, edge_ends, read_held, rims_between, vertex_point};
use super::emit_topo::{
    CarrierArc, Cover, EdgeCarrier, carrier_arc, chord_within, edge_holds_as, joined_along,
    joined_candidates, live_edge_sides, live_vertex_edges, live_vertex_faces,
};
use super::emit_union::corners_of_others;
use super::table::NameTable;

/// The edges of a cut's fused tool, by their keys as operand B of its
/// naming. Of any other boolean, or of a cut that read its tool as it
/// stands, it holds none.
pub(super) struct ToolEdges<'n, T: Decide> {
    tool: &'n Body<T>,
    naming: &'n topo::BooleanNaming,
    /// Each edge of the material that the folds ended with.
    edges: BTreeMap<EdgeKey, MaterialEdge<'n, T>>,
    /// Each vertex of the material that the folds ended with.
    vertices: BTreeMap<VertexKey, MaterialVertex<'n, T>>,
    /// The faces of the solids that were fused.
    fused: BTreeSet<FaceKey>,
    bnd: Band,
}

/// One edge of the material a cut read its tool as.
struct MaterialEdge<'n, T: Decide> {
    /// Its fold's last body, and its key there.
    body: &'n Body<T>,
    edge: EdgeKey,
    /// The tool's faces that the face on each side of it holds, the side
    /// whose loop runs the edge as stored first.
    sides: [Vec<FaceKey>; 2],
}

/// One vertex of the material a cut read its tool as.
struct MaterialVertex<'n, T: Decide> {
    /// Its fold's last body, and its key there.
    body: &'n Body<T>,
    vertex: VertexKey,
    /// Whether the fusing made it: the tool has no vertex of its key.
    made: bool,
    /// The edges of the material there.
    edges: Vec<EdgeKey>,
    /// The tool's faces that each of the material's faces there holds.
    faces: BTreeSet<Vec<FaceKey>>,
}

/// What a vertex of the material is of the tool ([`ToolEdges::at_vertex`]).
pub(super) enum ToolPoint {
    /// These vertices of the tool; one or more, in key order.
    Corners(Vec<VertexKey>),
    /// None of the tool's: a point that uniting the parts made, where these
    /// lines of the tool meet.
    Made(Meeting),
    /// Nothing says: an edge there is one that nothing tells of the tool
    /// ([`Lies::Untold`]), or the uniting dropped an edge there that no part
    /// covers.
    Untold,
}

/// **The lines of a cut's tool that meet at a point its parts make**, as a
/// union of the parts reads its finished vertex (`names/README.md`,
/// "Vertices").
pub(super) struct Meeting {
    /// Each edge of the tool there, with whether the material has it on
    /// either side of the point: before it, along the edge as the tool stores
    /// it, and after it.
    pub(super) rims: BTreeMap<EdgeKey, [bool; 2]>,
    /// Each seam there whose faces bound none of `rims`: the tool's faces on
    /// its two sides, with whether the material has it before the point and
    /// after it along the first side's loop.
    pub(super) seams: BTreeMap<[Vec<FaceKey>; 2], [bool; 2]>,
    /// The tool's faces that each of the material's other faces there holds:
    /// those that bound none of `rims`.
    pub(super) across: Vec<Vec<FaceKey>>,
}

impl<T: Decide> MaterialEdge<'_, T> {
    /// Whether its two faces hold faces `f` and `g`, one each: as they
    /// stand, and the other way round.
    fn holds(&self, (f, g): (FaceKey, FaceKey)) -> (bool, bool) {
        let [x, y] = &self.sides;
        (
            x.contains(&f) && y.contains(&g),
            x.contains(&g) && y.contains(&f),
        )
    }
}

/// An edge of the tool that an edge of its material lies along.
#[derive(Clone, Copy)]
pub(super) struct Lain {
    pub(super) edge: EdgeKey,
    /// Whether the two are stored running the same way.
    pub(super) same_way: bool,
}

/// What an edge of the material lies along ([`ToolEdges::lies`]).
pub(super) enum Lies<'e> {
    /// Within this one edge of the tool: a piece of it.
    Within(Lain),
    /// Along these, over a length each, and within no one of them alone;
    /// along none, it is a seam from end to end. `sides` are the tool's
    /// faces beside it, the side whose loop runs it as stored first.
    Along {
        edges: Vec<Lain>,
        sides: &'e [Vec<FaceKey>; 2],
    },
    /// Nothing says: it is no edge the folds are recorded to have ended
    /// with, or it is on a carrier that places no point, and more than one
    /// edge of the tool may be the one it lies along.
    Untold,
}

/// One edge of the material that lies along rims of the tool
/// ([`ToolEdges::kept_of`]).
pub(super) struct Kept<T: Decide> {
    /// The rims that it lies along.
    pub(super) rims: Vec<EdgeKey>,
    /// Its own stretch.
    pub(super) stretch: CarrierArc<T>,
}

impl<'n, T: Decide> ToolEdges<'n, T> {
    /// Those of the cut whose naming is `naming`, `folds` having fused its
    /// tool, `tool`.
    ///
    /// # Errors
    ///
    /// [`NamingError::HoldingsUnread`] where the kernel could not read what
    /// a face of the material holds.
    pub(super) fn of(
        folds: &'n [topo::ToolFold<T>],
        naming: &'n topo::BooleanNaming,
        tool: &'n Body<T>,
        bnd: Band,
    ) -> Result<Self, NamingError> {
        let (mut edges, mut fused) = (BTreeMap::new(), BTreeSet::new());
        let mut vertices = BTreeMap::new();
        for fold in folds {
            let Some(last) = fold.steps.last() else {
                unreachable!("a tool that was fused was fused in a step")
            };
            let mut held = BTreeMap::new();
            for (f, holds) in last.holdings.faces() {
                let faces: Vec<FaceKey> = read_held(Some(holds), Some(f))?
                    .into_iter()
                    .flatten()
                    .map(|&(_, f)| f)
                    .collect();
                fused.extend(faces.iter().copied());
                held.insert(f, faces);
            }
            let keys: BTreeMap<EdgeKey, EdgeKey> = fold.edges.iter().copied().collect();
            for &(vertex, of) in &fold.vertices {
                let (key, made) = match of {
                    ToolVertex::Own(key) => (key, false),
                    ToolVertex::Made(key) => (key, true),
                };
                let live = "its fold lists it as a vertex of the body it ended with";
                let star = live_vertex_edges(&last.body, vertex, live);
                let around = live_vertex_faces(&last.body, vertex, live);
                let at = MaterialVertex {
                    body: &last.body,
                    vertex,
                    made,
                    edges: star.iter().map(|&e| keyed(&keys, e)).collect(),
                    faces: around
                        .iter()
                        .map(|f| held.get(f).cloned().unwrap_or_default())
                        .collect(),
                };
                vertices.insert(key, at);
            }
            for &(edge, key) in &fold.edges {
                let (f, g) = live_edge_sides(
                    &last.body,
                    edge,
                    "its fold lists it as an edge of the body it ended with",
                );
                let side = |f: FaceKey| held.get(&f).cloned().unwrap_or_default();
                let made = MaterialEdge {
                    body: &last.body,
                    edge,
                    sides: [side(f), side(g)],
                };
                edges.insert(key, made);
            }
        }
        Ok(Self {
            tool,
            naming,
            edges,
            vertices,
            fused,
            bnd,
        })
    }

    /// The faces edge `r` of the tool lies between.
    fn faces(&self, r: EdgeKey) -> (FaceKey, FaceKey) {
        live_edge_sides(
            self.tool,
            r,
            "it is read off the tool's own rims or its table",
        )
    }

    /// Whether edge `r` of the tool bounds a solid that was fused, so that
    /// the material has it only where [`Self::keeps`] says.
    pub(super) fn is_fused(&self, r: EdgeKey) -> bool {
        !self.fused.is_empty() && {
            let (f, g) = self.faces(r);
            self.fused.contains(&f) || self.fused.contains(&g)
        }
    }

    /// Whether the fusing left `key`, an edge of operand B's clone, for
    /// [`Self::lies`] to say what it is of the tool.
    pub(super) fn holds(&self, key: EdgeKey) -> bool {
        self.edges.contains_key(&key)
            || self.naming.made_by_fusing(Operand::B, key)
            || (self.tool.get_edge(key).is_some() && self.is_fused(key))
    }

    /// **What `key`, an edge of operand B's clone, lies along of the
    /// tool**: the edges of the tool on its carrier between a face that one
    /// side of it holds and a face that the other does
    /// ([`joined_candidates`], [`joined_along`]). `None` where the cut read
    /// the edge as the tool's own ([`Self::holds`]).
    ///
    /// # Errors
    ///
    /// As [`joined_along`].
    pub(super) fn lies(&self, key: EdgeKey) -> Result<Option<Lies<'_>>, NamingError> {
        Ok(self.lies_with(key, false)?.map(|(lies, _)| lies))
    }

    /// [`Self::lies`], with the edges of the tool that it says; and, where
    /// `all`, also those that `key` overlaps over a length beside one that it
    /// lies within.
    ///
    /// # Errors
    ///
    /// As [`joined_along`].
    fn lies_with(
        &self,
        key: EdgeKey,
        all: bool,
    ) -> Result<Option<(Lies<'_>, Vec<Lain>)>, NamingError> {
        if !self.holds(key) {
            return Ok(None);
        }
        let Some(m) = self.edges.get(&key) else {
            return Ok(Some((Lies::Untold, Vec::new())));
        };
        let within = |l: Lain| Ok(Some((Lies::Within(l), vec![l])));
        let sources = m.sides.each_ref().map(|s| {
            let of_tool = s.iter().map(|&f| ((), f));
            of_tool.collect::<Vec<_>>()
        });
        let line = super::emit_topo::is_straight(m.body, m.edge);
        let candidates = joined_candidates(&sources[0], &sources[1], |()| Ok(self.tool), line)?;
        let candidates: Vec<(EdgeKey, CarrierArc<T>)> =
            candidates.into_iter().map(|(((), r), a)| (r, a)).collect();
        // Between a face of the tool and another, each the one its side
        // holds, all of the edge is an edge of both: the one they share.
        if let ([[_], [_]], [(r, _)]) = (m.sides.each_ref().map(Vec::as_slice), &candidates[..]) {
            return within(self.lain(m, *r, key)?);
        }
        let along = |edges| Lies::Along {
            edges,
            sides: &m.sides,
        };
        if let EdgeCarrier::Unread = EdgeCarrier::of_edge(m.body, m.edge)? {
            return match candidates.as_slice() {
                [] => Ok(Some((along(Vec::new()), Vec::new()))),
                [(r, _)] if self.told(key) == Some(*r) => within(self.lain(m, *r, key)?),
                _ => Ok(Some((Lies::Untold, Vec::new()))),
            };
        }
        let cover = joined_along(m.body, m.edge, candidates, self.bnd)?;
        let each = |rs: Vec<EdgeKey>| -> Result<Vec<Lain>, NamingError> {
            rs.into_iter().map(|r| self.lain(m, r, key)).collect()
        };
        let inside = each(cover.within)?;
        let overlapped = if all || inside.is_empty() {
            each(cover.along)?
        } else {
            Vec::new()
        };
        let said: Vec<Lain> = inside.iter().chain(&overlapped).copied().collect();
        let lies = match inside[..] {
            [l] => Lies::Within(l),
            [] => along(overlapped),
            _ => along(inside),
        };
        Ok(Some((lies, said)))
    }

    /// The edge of the tool that the kernel's record tells `key` as.
    fn told(&self, key: EdgeKey) -> Option<EdgeKey> {
        self.naming.operand_edge(Operand::B, key).of()
    }

    /// Edge `r` of the tool, which edge `m` of the material, of key `key`,
    /// lies along: they run one way where their loops run their faces on the
    /// same sides. Where a side of `m` holds both faces of `r`, that says
    /// nothing, and the two are read along their carrier.
    fn lain(&self, m: &MaterialEdge<'_, T>, r: EdgeKey, key: EdgeKey) -> Result<Lain, NamingError> {
        let same_way = match m.holds(self.faces(r)) {
            (true, false) => true,
            (false, true) => false,
            _ if self.told(key) == Some(r) => true,
            _ => {
                let (tool, made) = (
                    EdgeCarrier::of_edge(self.tool, r)?,
                    EdgeCarrier::of_edge(m.body, m.edge)?,
                );
                made.runs_with_as(&tool, NameRead::OnMemberEdge, self.bnd)?
                    .ok_or(NamingError::Emission { what: UNPLACED_WAY })?
            }
        };
        Ok(Lain { edge: r, same_way })
    }

    /// The edges of the material whose two faces hold the two faces of
    /// edge `r` of the tool.
    fn beside(&self, r: EdgeKey) -> impl Iterator<Item = (EdgeKey, &MaterialEdge<'n, T>)> {
        let faces = self.faces(r);
        self.edges
            .iter()
            .filter(move |(_, m)| m.holds(faces) != (false, false))
            .map(|(&k, m)| (k, m))
    }

    /// Whether the material still has edge `r` of the tool along `chord`,
    /// an edge of `body` that lies within `r`.
    ///
    /// # Errors
    ///
    /// As [`chord_within`].
    pub(super) fn keeps(
        &self,
        body: &Body<T>,
        chord: EdgeKey,
        r: EdgeKey,
    ) -> Result<bool, NamingError> {
        if !self.is_fused(r) {
            return Ok(true);
        }
        for (_, m) in self.beside(r) {
            if chord_within(body, chord, m.body, m.edge, self.bnd)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The edges of the material that lie along one of `rims`, edges of the
    /// tool, each with the rims it lies along and its own stretch.
    ///
    /// # Errors
    ///
    /// As [`joined_along`].
    pub(super) fn kept_of(
        &self,
        rims: &[(EdgeKey, CarrierArc<T>)],
    ) -> Result<Vec<Kept<T>>, NamingError> {
        let mut by_edge: BTreeMap<EdgeKey, Vec<(EdgeKey, CarrierArc<T>)>> = BTreeMap::new();
        for (r, arc) in rims {
            for (k, _) in self.beside(*r) {
                by_edge.entry(k).or_default().push((*r, arc.clone()));
            }
        }
        let mut out = Vec::new();
        for (k, rims) in by_edge {
            let m = &self.edges[&k];
            let Cover {
                mut within, along, ..
            } = joined_along(m.body, m.edge, rims, self.bnd)?;
            within.extend(along);
            if !within.is_empty() {
                out.push(Kept {
                    rims: within,
                    stretch: carrier_arc(m.body, m.edge),
                });
            }
        }
        Ok(out)
    }

    /// **How `e`, an edge of the cut's result `body` split off an edge of
    /// the material that lies along `lain`, lies along those itself**.
    ///
    /// # Errors
    ///
    /// As [`joined_along`].
    pub(super) fn cover(
        &self,
        (body, e): (&Body<T>, EdgeKey),
        lain: &[Lain],
    ) -> Result<Cover<EdgeKey>, NamingError> {
        let rims = lain.iter().map(|l| l.edge);
        joined_along(
            body,
            e,
            rims.map(|r| (r, carrier_arc(self.tool, r))),
            self.bnd,
        )
    }

    /// The tool's faces that the material's faces at `key`, a vertex of
    /// operand B's clone that the fusing made, hold; `None` for any other.
    pub(super) fn made_faces(&self, key: VertexKey) -> Option<BTreeSet<FaceKey>> {
        let at = self.vertices.get(&key).filter(|at| at.made)?;
        Some(at.faces.iter().flatten().copied().collect())
    }

    /// **What `key`, a vertex of operand B's clone, is of the tool**
    /// (`names/README.md`, "Vertices"): the tool's corners at its point, or
    /// the lines of the tool that meet there. `table` is the tool's own.
    /// `None` where no fold ended with the vertex, so that it is the tool's
    /// own.
    ///
    /// # Errors
    ///
    /// As [`Self::corners`] and [`Self::meeting`].
    pub(super) fn at_vertex(
        &self,
        key: VertexKey,
        table: &NameTable,
    ) -> Result<Option<ToolPoint>, NamingError> {
        let Some(at) = self.vertices.get(&key) else {
            return Ok(None);
        };
        let corners = self.corners(key, at, table)?;
        Ok(Some(if corners.is_empty() {
            self.meeting(at)?.map_or(ToolPoint::Untold, ToolPoint::Made)
        } else {
            ToolPoint::Corners(corners)
        }))
    }

    /// The tool's corners that `key`, a vertex of operand B's clone, is
    /// ([`Self::at_vertex`]); none where no fold ended with it.
    ///
    /// # Errors
    ///
    /// As [`Self::corners`].
    pub(super) fn corners_at(
        &self,
        key: VertexKey,
        table: &NameTable,
    ) -> Result<Vec<VertexKey>, NamingError> {
        match self.vertices.get(&key) {
            Some(at) => self.corners(key, at, table),
            None => Ok(Vec::new()),
        }
    }

    /// The tool's vertices at the point of `at`, the material's vertex of key
    /// `key`, on a face that a face there holds, in key order; none of them a
    /// conventional vertex, which has no identity of its own.
    ///
    /// # Errors
    ///
    /// [`NamingError::Escalated`] where one's point is undecided against the
    /// vertex's; [`NamingError::Emission`] where one solid of the tool has
    /// several there and none is `key` ([`PINCHED`]).
    fn corners(
        &self,
        key: VertexKey,
        at: &MaterialVertex<'_, T>,
        table: &NameTable,
    ) -> Result<Vec<VertexKey>, NamingError> {
        let p = vertex_point(at.body, at.vertex);
        let mut here = BTreeMap::new();
        for &f in at.faces.iter().flatten() {
            for he in super::emit::face_half_edges(self.tool, f) {
                let Some(half) = self.tool.get_half_edge(he) else {
                    unreachable!("face {f:?} of a cut's tool lists half-edge {he:?}, which dangles")
                };
                let w = half.start;
                let of = super::emit::ent(0, super::table::EntityKey::Vertex(w));
                if here.contains_key(&w)
                    || super::emit::is_named_conventional(self.tool, w, table.name_of(&of))
                {
                    continue;
                }
                let gap = Margin::of((vertex_point(self.tool, w) - p).norm());
                // question-mark: not-a-search — every corner of the tool at the point joins its name.
                let is_at = decide(NameRead::OnMemberEdge, gap, self.bnd)
                    .map_err(NamingError::escalated)?;
                if is_at == Sign::Zero {
                    here.insert(w, self.tool.solid_of_face(f));
                }
            }
        }
        // The material can touch itself at the point, and have a vertex there
        // per cone: a corner is then of those that it is read at, as at a
        // union.
        if let Some(on) = at.body.get_vertex(at.vertex).map(|v| v.point) {
            let round: Vec<(VertexKey, BTreeSet<FaceKey>)> = self
                .vertices
                .values()
                .filter(|u| {
                    core::ptr::eq(u.body, at.body)
                        && u.body.get_vertex(u.vertex).map(|v| v.point) == Some(on)
                })
                .map(|u| (u.vertex, u.faces.iter().flatten().copied().collect()))
                .collect();
            if round.len() > 1 {
                let corners = here.keys().map(|&w| {
                    let live = "it is read off a face of the tool";
                    (w, live_vertex_faces(self.tool, w, live))
                });
                let others = corners_of_others(at.vertex, &round, corners);
                here.retain(|w, _| !others.contains(w));
            }
        }
        // A solid pinched to nothing at the point has a vertex there per
        // cone, and position tells none of them from another.
        let mut by_solid: BTreeMap<_, Vec<VertexKey>> = BTreeMap::new();
        for (w, solid) in here {
            by_solid.entry(solid).or_default().push(w);
        }
        let mut out = Vec::new();
        for (_, of) in by_solid {
            if of.len() == 1 {
                out.extend(of);
            } else if !at.made && of.contains(&key) {
                out.push(key);
            } else {
                return Err(NamingError::Emission { what: PINCHED });
            }
        }
        out.sort_unstable();
        Ok(out)
    }

    /// **The lines of the tool that meet at `at`**, a vertex of the
    /// material: the tool's edges that the material's edges there lie along
    /// ([`Self::lies`]), and each seam there whose faces bound none of those.
    ///
    /// The material has an edge of the tool on just the sides of the vertex
    /// on which it lies outside every other of the tool's solids. On the
    /// others it lies in one's closed body, inside it or on its face, where
    /// the uniting took the edge. A seam likewise. An edge that ran between
    /// two faces that a face here holds as one is no such edge: the uniting
    /// dropped it where nothing covers it, so that it is gone says nothing.
    ///
    /// `None` where an edge there is one that nothing tells of the tool, or
    /// where a line is gone on a side and that says nothing.
    ///
    /// # Errors
    ///
    /// As [`Self::lies`], [`Self::at`] and [`Self::dropped_at`].
    fn meeting(&self, at: &MaterialVertex<'_, T>) -> Result<Option<Meeting>, NamingError> {
        let p = vertex_point(at.body, at.vertex);
        let mut rims: BTreeMap<EdgeKey, [bool; 2]> = BTreeMap::new();
        let mut loose = Vec::new();
        // The lines are those that the material's edges there are pieces of.
        // Whether each has a side is read of every edge there that runs along
        // it, since one can end past a line that it lies on beside another.
        let mut beside = Vec::new();
        for &e in &at.edges {
            let (lies, all) = match self.lies_with(e, true)? {
                Some((Lies::Untold, _)) | None => return Ok(None),
                Some(read) => read,
            };
            let named = match lies {
                Lies::Within(l) => vec![l],
                Lies::Along { edges, .. } => self.at(&edges, p)?,
                Lies::Untold => return Ok(None),
            };
            let m = &self.edges[&e];
            let (start, end) = edge_ends(m.body, m.edge);
            // Before the vertex and after it, along the edge as it is stored.
            let has = [end == at.vertex, start == at.vertex];
            if named.is_empty() {
                loose.push((&m.sides, has));
            }
            for l in named {
                add(rims.entry(l.edge).or_default(), has, l.same_way);
            }
            for l in self.at(&all, p)? {
                beside.push((l, has));
            }
        }
        for (l, has) in beside {
            if let Some(on) = rims.get_mut(&l.edge) {
                add(on, has, l.same_way);
            }
        }
        let gone = |has: &[bool; 2]| *has != [true; 2];
        for r in self.dropped_at(at, p)? {
            if rims.get(&r).is_none_or(gone) {
                return Ok(None);
            }
        }
        let bounded: BTreeSet<FaceKey> = rims
            .keys()
            .flat_map(|&r| <[FaceKey; 2]>::from(self.faces(r)))
            .collect();
        let bounds = |held: &Vec<FaceKey>| held.iter().any(|f| bounded.contains(f));
        let mut seams = BTreeMap::new();
        for (sides, has) in loose {
            if sides.iter().any(bounds) {
                continue;
            }
            let [x, y] = sides.clone();
            let as_stored = x <= y;
            let line = if as_stored { [x, y] } else { [y, x] };
            add(seams.entry(line).or_default(), has, as_stored);
        }
        let merged = |[x, y]: &[Vec<FaceKey>; 2]| {
            let holds =
                |held: &Vec<FaceKey>, side: &[FaceKey]| side.iter().any(|f| held.contains(f));
            at.faces.iter().any(|held| holds(held, x) && holds(held, y))
        };
        if seams.iter().any(|(sides, has)| gone(has) && merged(sides)) {
            return Ok(None);
        }
        let across = at.faces.iter().filter(|held| !bounds(held));
        Ok(Some(Meeting {
            rims,
            seams,
            across: across.cloned().collect(),
        }))
    }

    /// **The tool's edges through `p` between two faces that one face at `at`
    /// holds**, or between such a face and itself: the uniting can have made
    /// one face of the two, and dropped the edge.
    ///
    /// # Errors
    ///
    /// As [`edge_holds_as`].
    fn dropped_at(
        &self,
        at: &MaterialVertex<'_, T>,
        p: Point3<T>,
    ) -> Result<BTreeSet<EdgeKey>, NamingError> {
        let mut out = BTreeSet::new();
        for held in &at.faces {
            for (i, &f) in held.iter().enumerate() {
                for r in held[i..]
                    .iter()
                    .flat_map(|&g| rims_between(self.tool, f, g))
                {
                    let unread = matches!(EdgeCarrier::of_edge(self.tool, r)?, EdgeCarrier::Unread);
                    if unread || edge_holds_as(self.tool, r, p, NameRead::OnMemberEdge, self.bnd)? {
                        out.insert(r);
                    }
                }
            }
        }
        Ok(out)
    }

    /// Those of `lain` that hold point `p`: a vertex there can be named by
    /// every edge classified at it, so one that `lain` holds further along
    /// is not to be among them.
    ///
    /// # Errors
    ///
    /// As [`edge_holds_as`].
    pub(super) fn at(&self, lain: &[Lain], p: Point3<T>) -> Result<Vec<Lain>, NamingError> {
        let mut out = Vec::new();
        for &l in lain {
            if edge_holds_as(self.tool, l.edge, p, NameRead::OnMemberEdge, self.bnd)? {
                out.push(l);
            }
        }
        Ok(out)
    }
}

/// Adds to `on`, whether a line has a piece before a point and after it, the
/// piece `has`, stored running the line's way or against it.
fn add(on: &mut [bool; 2], has: [bool; 2], same_way: bool) {
    for (i, has) in has.into_iter().enumerate() {
        on[if same_way { i } else { 1 - i }] |= has;
    }
}

/// The key as operand B of `e`, an edge of the body a fold ended with.
fn keyed(keys: &BTreeMap<EdgeKey, EdgeKey>, e: EdgeKey) -> EdgeKey {
    let Some(&key) = keys.get(&e) else {
        unreachable!("edge {e:?} of a fold's last body is not in the fold's list of its edges")
    };
    key
}

/// A solid of a cut's tool has several vertices at one point, and the vertex
/// that uniting the tool left there is none of them.
const PINCHED: &str = "a solid of a cut's tool is pinched at a point where another touches it, and \
                       which of its vertices there the cut's is, is not read";

/// An edge of a cut's fused tool lies along an edge of the tool by its
/// cover, and off its line by the reading of which way the two run.
const UNPLACED_WAY: &str = "an edge of a cut's fused tool lies along one of the tool's edges, and \
                            which way the two run is not read";
