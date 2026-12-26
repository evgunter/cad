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
//! edge that keeps the key of one.
//!
//! A vertex that the fusing made is read here too, by the tool's edges that
//! the material has there and which side of the vertex it has each on
//! ([`ToolEdges::crossing`]).

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Decide, Point3};
use topo::{Body, EdgeKey, FaceKey, Operand, ToolVertex, VertexKey};

use super::discriminate::NameRead;
use super::emit::{NamingError, edge_ends, lost_held, read_held, vertex_point};
use super::emit_topo::{
    CarrierArc, Cover, EdgeCarrier, carrier_arc, chord_within, edge_holds_as, joined_along,
    joined_candidates, live_edge_sides, live_vertex_edges, live_vertex_faces,
};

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
    /// Whether it is none of the tool's.
    made: bool,
    /// The edges of the material there.
    edges: Vec<EdgeKey>,
    /// The tool's faces that the material's faces there hold.
    faces: BTreeSet<FaceKey>,
}

/// **The edges of a cut's tool that cross at a vertex of its material**
/// ([`ToolEdges::crossing`]), each with whether the material has it on each
/// side of the vertex: before it, along the edge as the tool stores it, and
/// after it.
pub(super) type Crossing = BTreeMap<EdgeKey, [bool; 2]>;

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
pub(super) struct On {
    pub(super) edge: EdgeKey,
    /// Whether the two are stored running the same way.
    pub(super) same_way: bool,
}

/// What an edge of the material lies along ([`ToolEdges::lies`]).
pub(super) enum Lies<'e> {
    /// Within this one edge of the tool: a piece of it.
    Within(On),
    /// Along these, over a length each, and within no one of them alone;
    /// along none, it is a seam from end to end. `sides` are the tool's
    /// faces beside it, the side whose loop runs it as stored first.
    Along {
        on: Vec<On>,
        sides: &'e [Vec<FaceKey>; 2],
    },
    /// Nothing says: it is no edge the folds are recorded to have ended
    /// with, or it is on a carrier that places no point, and more than one
    /// edge of the tool may be the one it lies along.
    Untold,
}

/// The edges of the tool that an edge of the material lies along, with its
/// own stretch ([`ToolEdges::kept_of`]).
type Kept<T> = (Vec<EdgeKey>, CarrierArc<T>);

impl<'n, T: Decide> ToolEdges<'n, T> {
    /// Those of the cut whose naming is `naming`, `folds` having fused its
    /// tool, `tool`.
    ///
    /// # Errors
    ///
    /// [`NamingError::HoldingsUnread`] where the kernel could not read what
    /// a face of the material, or a region its fusing lost, held.
    pub(super) fn of(
        folds: &'n [topo::ToolFold<T>],
        naming: &'n topo::BooleanNaming,
        tool: &'n Body<T>,
        bnd: Band,
    ) -> Result<Self, NamingError> {
        let (mut edges, mut fused) = (BTreeMap::new(), BTreeSet::new());
        let mut vertices = BTreeMap::new();
        for fold in folds {
            for step in &fold.steps {
                for row in 0..step.holdings.lost_rows().len() {
                    fused.extend(lost_held(&step.holdings, row)?.iter().map(|&(_, f)| f));
                }
            }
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
                let holds = |f: FaceKey| held.get(&f).into_iter().flatten().copied();
                let at = MaterialVertex {
                    body: &last.body,
                    vertex,
                    made,
                    edges: star.iter().map(|e| keyed(&keys, *e)).collect(),
                    faces: around.into_iter().flat_map(holds).collect(),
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
        if !self.holds(key) {
            return Ok(None);
        }
        let Some(m) = self.edges.get(&key) else {
            return Ok(Some(Lies::Untold));
        };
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
            return Ok(Some(Lies::Within(self.on(m, *r, key)?)));
        }
        let along = |on| Lies::Along {
            on,
            sides: &m.sides,
        };
        if let EdgeCarrier::Unread = EdgeCarrier::of_edge(m.body, m.edge)? {
            return Ok(Some(match candidates.as_slice() {
                [] => along(Vec::new()),
                [(r, _)] if self.told(key) == Some(*r) => Lies::Within(self.on(m, *r, key)?),
                _ => Lies::Untold,
            }));
        }
        let cover = joined_along(m.body, m.edge, candidates, self.bnd)?;
        let on = |rs: Vec<EdgeKey>| -> Result<Vec<On>, NamingError> {
            rs.into_iter().map(|r| self.on(m, r, key)).collect()
        };
        Ok(Some(match cover.within[..] {
            [r] => Lies::Within(self.on(m, r, key)?),
            [] => along(on(cover.along)?),
            _ => along(on(cover.within)?),
        }))
    }

    /// The edge of the tool that the kernel's record tells `key` as.
    fn told(&self, key: EdgeKey) -> Option<EdgeKey> {
        self.naming.operand_edge(Operand::B, key).of()
    }

    /// Edge `r` of the tool, which edge `m` of the material, of key `key`,
    /// lies along: they run one way where their loops run their faces on the
    /// same sides. Where a side of `m` holds both faces of `r`, that says
    /// nothing, and the two are read along their carrier.
    fn on(&self, m: &MaterialEdge<'_, T>, r: EdgeKey, key: EdgeKey) -> Result<On, NamingError> {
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
        Ok(On { edge: r, same_way })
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
                out.push((within, carrier_arc(m.body, m.edge)));
            }
        }
        Ok(out)
    }

    /// **How `e`, an edge of the cut's result `body` split off an edge of
    /// the material that lies along `on`, lies along those itself**, by
    /// those of them between two faces that `e`'s two faces hold (`sides`).
    ///
    /// # Errors
    ///
    /// As [`joined_along`].
    pub(super) fn cover(
        &self,
        (body, e): (&Body<T>, EdgeKey),
        on: &[On],
        sides: [&[FaceKey]; 2],
    ) -> Result<Cover<EdgeKey>, NamingError> {
        let [x, y] = sides;
        let held = on.iter().map(|on| on.edge).filter(|&r| {
            let (f, g) = self.faces(r);
            (x.contains(&f) && y.contains(&g)) || (x.contains(&g) && y.contains(&f))
        });
        joined_along(
            body,
            e,
            held.map(|r| (r, carrier_arc(self.tool, r))),
            self.bnd,
        )
    }

    /// Whether the fusing made `key`, a vertex of operand B's clone: the
    /// tool has none of that key.
    pub(super) fn made(&self, key: VertexKey) -> bool {
        self.vertices.get(&key).is_some_and(|v| v.made)
    }

    /// The tool's faces that the material's faces at `key`, a vertex of
    /// operand B's clone that the fusing made, hold; `None` for any other.
    pub(super) fn made_faces(&self, key: VertexKey) -> Option<&BTreeSet<FaceKey>> {
        let v = self.vertices.get(&key).filter(|v| v.made)?;
        Some(&v.faces)
    }

    /// **The tool's edges that cross at `key`, a vertex of the material**:
    /// those that the material's edges there lie along
    /// ([`Self::lies`]). A seam there is no line of its own where its faces
    /// bound one of those edges (N2, as at a union).
    ///
    /// The material has an edge of the tool on just the sides of the vertex
    /// on which it lies outside every other of the tool's solids. On the
    /// others it lies in one's closed body, inside it or on its face, where
    /// the uniting took the edge.
    ///
    /// `None` where no fold ended with the vertex, where an edge there is
    /// one that nothing tells of the tool ([`Lies::Untold`]), and where a
    /// seam there is a line of its own.
    ///
    /// # Errors
    ///
    /// As [`Self::lies`] and [`Self::at`].
    pub(super) fn crossing(&self, key: VertexKey) -> Result<Option<Crossing>, NamingError> {
        let Some(at) = self.vertices.get(&key) else {
            return Ok(None);
        };
        let p = vertex_point(at.body, at.vertex);
        let (mut rims, mut seams) = (Crossing::new(), Vec::new());
        for &e in &at.edges {
            let on = match self.lies(e)? {
                Some(Lies::Within(on)) => vec![on],
                Some(Lies::Along { on, .. }) => self.at(&on, p)?,
                Some(Lies::Untold) | None => return Ok(None),
            };
            let m = &self.edges[&e];
            if on.is_empty() {
                seams.push(&m.sides);
            }
            let (start, end) = edge_ends(m.body, m.edge);
            for on in on {
                let sides = rims.entry(on.edge).or_default();
                if start == at.vertex {
                    sides[usize::from(on.same_way)] = true;
                }
                if end == at.vertex {
                    sides[usize::from(!on.same_way)] = true;
                }
            }
        }
        let bounded: BTreeSet<FaceKey> = rims
            .keys()
            .flat_map(|&r| <[FaceKey; 2]>::from(self.faces(r)))
            .collect();
        let line = |s: &&[Vec<FaceKey>; 2]| !s.iter().flatten().any(|f| bounded.contains(f));
        Ok((!seams.iter().any(line)).then_some(rims))
    }

    /// Those of `on` that hold point `p`.
    ///
    /// # Errors
    ///
    /// As [`edge_holds_as`].
    pub(super) fn at(&self, on: &[On], p: Point3<T>) -> Result<Vec<On>, NamingError> {
        let mut out = Vec::new();
        for &o in on {
            if edge_holds_as(self.tool, o.edge, p, NameRead::OnMemberEdge, self.bnd)? {
                out.push(o);
            }
        }
        Ok(out)
    }
}

/// The key as operand B of `e`, an edge of the body a fold ended with.
fn keyed(keys: &BTreeMap<EdgeKey, EdgeKey>, e: EdgeKey) -> EdgeKey {
    let Some(&key) = keys.get(&e) else {
        unreachable!("edge {e:?} of a fold's last body is not in the fold's list of its edges")
    };
    key
}

/// An edge of a cut's fused tool lies along an edge of the tool by its
/// cover, and off its line by the reading of which way the two run.
const UNPLACED_WAY: &str = "an edge of a cut's fused tool lies along one of the tool's edges, and \
                            which way the two run is not read";
