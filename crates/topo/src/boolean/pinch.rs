//! **A face that passes a point of an operand more than once**, as the
//! vertex-pair readers take it: by its arcs there
//! ([`crate::link::arc::arcs`]), and not by what its corner at one vertex
//! spans.
//!
//! The reduction leaves an operand several vertices at one point, and a face
//! can have a corner at two of them. Each corner's sector then runs from its
//! own edge to its own edge back, over directions where the other vertex's
//! edges have already ended the face. Those directions are no part of it, so
//! a sector of the other operand that lies over them neither coincides with
//! the face nor crosses it.
//!
//! A pair of vertices is still read by itself. What it reads at a corner that
//! spans more than its face is held to the arcs that the corner's own edges
//! start and end ([`Pinches::crossing`], [`Pinches::overlap`],
//! [`Pinches::runs_inside`]). A corner that is an arc of its face by itself is
//! left as the pair read it, second order and all.
//!
//! The class of a vertex's edges is read off one cone of all the other
//! operand's corners at the point (`vtxfac::cone_classes`), and those are the
//! corners as the faces hold them ([`Pinches::held`]).
//!
//! *No crossing is recorded twice.* An edge is at one corner, so a ray along
//! one is one corner's; a ray inside an arc with both ends at one vertex is
//! the corner's that starts it; and one inside any other arc is minted at
//! neither. No answer here turns on which operand is first or on the order of
//! the keys; where a refusal could name one of two faces, it names the first.
//! A *coincidence* over an arc between two vertices is read at both, and has
//! to be: each pair gives the codes of its own vertex's edges. What the two
//! write in common, the covered pair of faces and the kept edges that run into
//! the dropped face, is a set.
//!
//! **Two edges on one ray** are one edge's two sides or a slit's, or bend
//! apart and are ordered by their bends ([`crate::link::tied`]). Arcs that do
//! not read, and a ray whose place on one does not, refuse where a pair asks
//! the face ([`BooleanError::SelfTouchUnread`]), at a member as at a box: the
//! corners' spans are no answer to fall back on.
//!
//! *Not yet*:
//!
//! - a crossing along the ray of two edges that bend apart, at two corners, is
//!   refused ([`BooleanError::SelfTouchUnread`]): whether it passes between
//!   them is read one order down. So is a kept edge there that does not bend in
//!   between the two;
//! - an overlap over such a horn is read as over the whole corner: whether the
//!   other solid's face reaches between its two edges is read one order down
//!   too (`work/pointlink/some-operations-at-a-self-touching-face-refuse-for-causes-not-traced.md`);
//! - a crossing inside an arc whose two ends are at two vertices belongs to
//!   neither, and refuses ([`BooleanError::RunBetweenVertices`]): the null
//!   edge there needs the two joined first
//!   (`work/pointlink/a-run-between-two-vertices-at-one-point-is-refused.md`);
//! - an edge is classed by the whole corners of a face with such a horn
//!   ([`Pinches::held`]), and can be classed wrong beside it, along its ray or
//!   clear of it
//!   (`work/pointlink/an-edge-beside-a-face-with-a-horn-is-classed-by-its-whole-corners.md`);
//! - a corner is held to its arcs at first order: two corners that overlap
//!   over directions one of the faces does not hold, and beside a tied edge
//!   one order down as well, are read apart;
//! - a face at a cone's apex is not read, nor is such a plane face held to its
//!   arcs against a cone's apex
//!   (`work/pointlink/a-corner-is-divided-by-a-direction-that-the-kernel-draws.md`).

use std::collections::BTreeMap;

use geom_core::{Band, Decide, Point3, UnitVec3, Vec3};

use super::sectors::{BoolSector, PairRecord};
use super::{BooleanError, Operand, Proven};
use crate::CurvedUnread;
use crate::body::Body;
use crate::bound_side::{BoundCarriers, BoundSupport};
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::link::arc::{self, Arc, ArcsUnread, Cell, On, Tie};
use crate::link::{Dir, TouchUnread};
use crate::live::proven;
use crate::sector_shape::SlitTips;
use crate::star::{Behind, Leaves, Star, StarFace, StarFault};

/// A bound as a star holds it: its direction and what stands behind it.
type Ray<T> = (Vec3<T>, BoundSupport<T>);

/// Where two sectors on one plane overlap ([`Pinches::overlap`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum Overlap<T: Decide> {
    /// Where the two sectors do: each corner is an arc of its face.
    AsRead,
    /// Nowhere that both faces are.
    None,
    /// At this direction, inside a part that both faces hold.
    At(Vec3<T>),
}

/// A vertex at the point, and its star as the walk read it.
type Walked<T> = ((Operand, VertexKey), Result<Star<T>, StarFault>);

/// A face's normal at the point, and its passes through it.
type Passes<T> = (UnitVec3<T>, Vec<Pass<T>>);

/// One pass of a face through the point: a corner of it at one vertex.
#[derive(Clone, Copy, Debug)]
struct Pass<T: geom_core::Real> {
    vertex: VertexKey,
    /// Where the vertex stands.
    at: Point3<T>,
    /// The edge that the face leaves by, and the one that it comes back by.
    ends: [PassEnd<T>; 2],
    /// The corner lies between a slit's two edges, or round a wrap edge's
    /// tip ([`SlitTips::holds`]).
    tip: bool,
}

/// An edge at the point, by which a pass leaves or comes back. The corner's
/// sectors carry the half-edge of the one back.
#[derive(Clone, Copy, Debug)]
struct PassEnd<T: geom_core::Real> {
    ray: Ray<T>,
    /// Its half-edge out of the vertex.
    he: HalfEdgeKey,
    edge: EdgeKey,
    line: bool,
    /// Its curvature vector at the point ([`crate::star::Departure::bend`]).
    bend: Option<Vec3<T>>,
}

impl<T: geom_core::Real> PassEnd<T> {
    /// Whether two that lie along one ray lie there as their face keeps them,
    /// and do not bend apart ([`crate::link::kept_along`]).
    fn kept_with(&self, other: &Self) -> bool {
        crate::link::kept_along((self.edge, self.line), (other.edge, other.line))
    }
}

/// Where a ray stands on an arc, to one of the corners that the arc's ends are
/// at ([`Pinched::stands`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// Off the arc.
    Off,
    /// Inside it.
    Inside,
    /// Along the corner's own edge.
    Own,
    /// Along the other corner's.
    Other,
    /// Along both, which bend apart off it: at first order, nowhere.
    Tied,
}

/// A face with an arc between edges of two passes.
#[derive(Clone, Debug)]
struct Pinched<T: geom_core::Real> {
    normal: UnitVec3<T>,
    passes: Vec<Pass<T>>,
    arcs: Vec<Arc>,
}

/// A face that passes a point more than once, as [`Pinches::read_point`]
/// read it.
#[derive(Clone, Debug)]
enum FaceRead<T: geom_core::Real> {
    /// Its arcs.
    Arcs(Pinched<T>),
    /// They did not read. The refusal comes up where a pair asks the face.
    Unread([VertexKey; 2], TouchUnread),
}

/// The faces of both operands that pass one of their points more than once,
/// with an arc from one corner's edge to another's or with none read, by
/// operand, vertex and face.
#[derive(Clone, Debug)]
pub(super) struct Pinches<T: geom_core::Real>(
    BTreeMap<(Operand, VertexKey, FaceKey), std::sync::Arc<FaceRead<T>>>,
);

/// Whether a crossing that a pair of vertices reads is the pair's
/// ([`Pinches::crossing`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holds {
    /// It is.
    Here,
    /// Its ray is on no arc of the face, or on one that is another vertex's.
    Elsewhere,
    /// No one vertex's.
    Unplaced(Unplaced),
}

/// A crossing at no one vertex, by the arc of an operand's face that its ray
/// is on. It refuses where it survives the pair's reclassification
/// ([`Unplaced::refusal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Unplaced {
    pub operand: Operand,
    pub face: FaceKey,
    /// The vertices that the arc's ends are at.
    pub vertices: [VertexKey; 2],
    /// The ray is the one that both of the arc's edges leave along and bend
    /// apart off, and not inside the arc.
    pub tied: bool,
}

impl Unplaced {
    pub(super) fn refusal(self) -> BooleanError {
        let Self {
            operand,
            face,
            vertices,
            tied,
        } = self;
        if tied {
            BooleanError::SelfTouchUnread {
                operand,
                face,
                vertices,
                why: TouchUnread::Curved(CurvedUnread::Unreadable),
                predicate: None,
            }
        } else {
            BooleanError::RunBetweenVertices {
                operand,
                face,
                vertices,
            }
        }
    }
}

/// A vertex pair as it was read, for [`Pinches::run`].
#[derive(Clone, Copy)]
pub(super) struct ReadPair<'a, T: geom_core::Real> {
    pub vertices: [VertexKey; 2],
    pub sectors: [&'a [BoolSector<T>]; 2],
    pub records: &'a [PairRecord],
}

impl<T: geom_core::Real> ReadPair<'_, T> {
    /// The crossings that are left here.
    fn left(&self) -> impl Iterator<Item = &PairRecord> {
        self.records.iter().filter(|r| r.survives())
    }

    fn odd(&self) -> bool {
        !self.left().count().is_multiple_of(2)
    }

    /// Whether a crossing here is of a corner of `operand`'s that the edge of
    /// half-edge `he` bounds, on either side of it.
    fn left_along(&self, operand: Operand, he: HalfEdgeKey) -> bool {
        let sectors = self.sectors[operand.index()];
        self.left().any(|r| {
            // A corner's edge back is its own half-edge, and its edge out the
            // next corner's.
            let k = [r.a, r.b][operand.index()];
            let own = sectors[k].he;
            let mut on = sectors.iter().cycle().skip(k).take(sectors.len());
            own == he || on.find(|s| s.he != own).is_some_and(|next| next.he == he)
        })
    }
}

impl<T: Decide> Default for Pinches<T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

fn dir<T: Decide>((dir, reach): Ray<T>) -> Result<Dir<T>, TouchUnread> {
    Dir::of_bound(dir, reach).map_err(|_| TouchUnread::InBand)
}

impl<T: Decide> Pinched<T> {
    /// A face's arcs at a point, its corners `passes` there; `None` where
    /// each corner is an arc of the face by itself.
    fn of(
        normal: UnitVec3<T>,
        passes: Vec<Pass<T>>,
        band: Band,
    ) -> Result<Option<Self>, ArcsUnread> {
        let mut rays = Vec::with_capacity(passes.len());
        for pass in &passes {
            let [out, back] = pass.ends.map(|end| dir(end.ray));
            rays.push((out?, back?));
        }
        // An edge back along a leaving edge. One edge's two sides, and a
        // slit's two edges, make a full turn, and so do two line edges on one
        // segment, between which a face has no area. Two curves on one
        // tangent are ordered by their bends.
        let tie = |out: usize, back: usize| {
            let (leaves, comes) = (passes[out].ends[0], passes[back].ends[1]);
            let tip = out == back && passes[out].tip;
            if tip || leaves.kept_with(&comes) {
                return Ok(Tie::FullTurn);
            }
            let (Some(k), Some(l)) = (leaves.bend, comes.bend) else {
                return Err(TouchUnread::Curved(CurvedUnread::Unreadable).into());
            };
            crate::link::tied(normal.get(), (rays[out].0, k), (rays[back].1, l), band)
                .map_err(ArcsUnread::Unread)
        };
        let arcs = arc::arcs(
            passes[0].at,
            normal.get(),
            &rays,
            tie,
            crate::link::plain_reading(band).into(),
        )?;
        Ok(arcs.iter().any(|arc| arc.out != arc.back).then_some(Self {
            normal,
            passes,
            arcs,
        }))
    }

    /// **What a ray's place on `arc` is to its corner `k`**, one of the two
    /// that its ends are at: the one reading of it, whatever the ray is asked
    /// for. Where the arc's two edges lie along each other and bend apart, a
    /// ray along both ([`On::Ends`]) is placed by neither: what the other solid
    /// has there may pass between them. Two that lie there by structure do not
    /// bend apart, and such a ray runs along the corner's own.
    fn stands(&self, arc: &Arc, k: usize, on: On) -> Stands {
        let own = |end: usize| if end == k { Stands::Own } else { Stands::Other };
        match on {
            On::Off => Stands::Off,
            On::Inside => Stands::Inside,
            On::Out => own(arc.out),
            On::Back => own(arc.back),
            On::Ends => {
                let (leaves, comes) = (self.passes[arc.out].ends[0], self.passes[arc.back].ends[1]);
                if arc.out == arc.back || leaves.kept_with(&comes) {
                    Stands::Own
                } else {
                    Stands::Tied
                }
            }
        }
    }

    /// The arcs with an end that is corner `k`'s own edge, where that corner
    /// is not an arc by itself: the one that it starts and the one that it
    /// ends.
    fn of_corner(&self, k: usize) -> impl Iterator<Item = &Arc> {
        let ends = move |arc: &&Arc| (arc.out == k) != (arc.back == k);
        self.arcs.iter().filter(ends)
    }

    fn cell(&self, arc: &Arc) -> Result<Cell<T>, TouchUnread> {
        let out = dir(self.passes[arc.out].ends[0].ray)?;
        let back = dir(self.passes[arc.back].ends[1].ray)?;
        Ok(Cell {
            normal: self.normal,
            arc: Some((out, back, arc.tie)),
        })
    }

    fn vertices(&self, arc: &Arc) -> [VertexKey; 2] {
        [self.passes[arc.out].vertex, self.passes[arc.back].vertex]
    }
}

impl<T: crate::props::AtRestPolicy> Pinches<T> {
    /// Reads the point of `stars`, both operands' there, and keeps the faces
    /// that pass it more than once. A face at a cone's apex is not read: its
    /// corners stand as the walk read them. Nor is a point where a star did
    /// not read, whose faces are not all there: a pair at that vertex refuses
    /// for it ([`super::sectors::PairStars::sectors`]).
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`], where a face's edges out and
    /// back do not alternate round the point: an operand's faces cover no
    /// direction twice.
    pub(super) fn read_point(
        &mut self,
        bodies: [(&Body<T>, &SlitTips); 2],
        stars: &[Walked<T>],
        band: Band,
    ) -> Result<(), BooleanError> {
        if stars.iter().any(|(_, star)| star.is_err()) {
            return Ok(());
        }
        let mut faces: BTreeMap<(Operand, FaceKey), Passes<T>> = BTreeMap::new();
        for ((operand, vertex), star) in stars {
            let Ok(star) = star else { continue };
            let (body, tips) = bodies[operand.index()];
            let at = body.resolve_vertex_point(*vertex, Proven);
            // The orbit's edges, each with the sector after it.
            let edges: Vec<_> = star
                .bounds
                .iter()
                .zip(&star.sectors)
                .filter_map(|(bound, sector)| match bound.leaves {
                    Leaves::Edge(departure) => Some((bound, sector, departure)),
                    Leaves::Divider(_) => None,
                })
                .collect();
            let end = |k: usize| {
                let (bound, _, departure) = edges[k % edges.len()];
                PassEnd {
                    ray: (bound.dir.get(), departure.support()),
                    he: bound.he,
                    edge: proven(&body.half_edges, bound.he, EntityId::HalfEdge).edge,
                    line: matches!(departure.behind(), Behind::LineEdge { .. }),
                    bend: departure.bend(),
                }
            };
            for (k, (_, sector, _)) in edges.iter().enumerate() {
                let StarFace::Tangent(normal) = sector.at else {
                    continue;
                };
                let pass = Pass {
                    vertex: *vertex,
                    at,
                    ends: [end(k + 1), end(k)],
                    tip: tips.holds(*vertex, sector.face),
                };
                faces
                    .entry((*operand, sector.face))
                    .or_insert_with(|| (UnitVec3::along(normal.vec()), Vec::new()))
                    .1
                    .push(pass);
            }
        }
        for ((operand, face), (normal, passes)) in faces {
            if passes.len() < 2 {
                continue;
            }
            let vertices: Vec<_> = passes.iter().map(|pass| pass.vertex).collect();
            let read = match Pinched::of(normal, passes, band) {
                Ok(None) => continue,
                Ok(Some(pinched)) => FaceRead::Arcs(pinched),
                Err(ArcsUnread::Unread(why)) => {
                    let first = vertices[0];
                    let other = vertices.iter().find(|&&v| v != first);
                    FaceRead::Unread([first, *other.unwrap_or(&first)], why)
                }
                Err(ArcsUnread::Tied { .. } | ArcsUnread::Twice { .. }) => {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "a face's edges out of a point and back into it do not alternate \
                               round it",
                    });
                }
            };
            let read = std::sync::Arc::new(read);
            for vertex in vertices {
                self.0.insert((operand, vertex, face), read.clone());
            }
        }
        Ok(())
    }
}

/// A sector's corner of a face whose corner there is not its arc: the face,
/// and which of its passes the corner is.
type Corner<'a, T> = (&'a Pinched<T>, usize);

/// [`Pinches::overlap`]'s reading, `corners` the two sectors' where their
/// faces are not what the corners span.
fn overlap_read<T: Decide>(
    [a, b]: [&BoolSector<T>; 2],
    [of_a, of_b]: [Option<Corner<'_, T>>; 2],
    aligned: bool,
    band: Band,
) -> Result<Overlap<T>, TouchUnread> {
    let sector = |s: &BoolSector<T>| {
        Ok::<_, TouchUnread>((
            dir((s.start, s.start_reach))?,
            dir((s.end, s.end_reach))?,
            None,
        ))
    };
    let arcs = |corner: Option<Corner<'_, T>>| -> Result<Vec<_>, TouchUnread> {
        corner.map_or(Ok(vec![None]), |(p, k)| {
            p.of_corner(k).map(|arc| Ok(p.cell(arc)?.arc)).collect()
        })
    };
    // Each interval counterclockwise about `a`'s normal.
    let turned = |(out, back, tie)| {
        if aligned {
            (out, back, tie)
        } else {
            (back, out, tie)
        }
    };
    let own = vec![sector(a)?, turned(sector(b)?)];
    let p = of_a
        .or(of_b)
        .map_or_else(Point3::origin, |(pinched, _)| pinched.passes[0].at);
    let m = a.tangent().vec();
    // Two sectors that share only a ray overlap one order down, between an
    // edge of each along it, and a face holds the directions beside its edge.
    if arc::common(p, m, core::slice::from_ref(&own), band)?.is_none() {
        return Ok(Overlap::AsRead);
    }
    let mut asked = Vec::new();
    for of_a in arcs(of_a)? {
        for of_b in arcs(of_b)? {
            let mut all = own.clone();
            all.extend(of_a);
            all.extend(of_b.map(turned));
            asked.push(all);
        }
    }
    let part = arc::common(p, m, &asked, band)?;
    Ok(part
        .and_then(|part| arc::middle(m, part))
        .map_or(Overlap::None, Overlap::At))
}

impl<T: Decide> Pinches<T> {
    /// The corner of `operand`'s that sector `s` at `vertex` is of, where its
    /// face ends elsewhere than the corner does; `None` where the corner is
    /// the face's.
    ///
    /// # Errors
    ///
    /// [`BooleanError::SelfTouchUnread`], where the face's arcs did not read.
    fn corner(
        &self,
        (operand, vertex): (Operand, VertexKey),
        s: &BoolSector<T>,
    ) -> Result<Option<Corner<'_, T>>, BooleanError> {
        let pinched = match self.0.get(&(operand, vertex, s.face)).map(|read| &**read) {
            None => return Ok(None),
            Some(&FaceRead::Unread(vertices, why)) => {
                return Err(BooleanError::SelfTouchUnread {
                    operand,
                    face: s.face,
                    vertices,
                    why,
                    predicate: None,
                });
            }
            Some(FaceRead::Arcs(pinched)) => pinched,
        };
        let is_it = |pass: &Pass<T>| (pass.vertex, pass.ends[1].he) == (vertex, s.he);
        let k =
            pinched
                .passes
                .iter()
                .position(is_it)
                .ok_or(BooleanError::ClassificationInvariant {
                    what: "a sector of no corner that its face has at the point",
                })?;
        Ok(pinched
            .of_corner(k)
            .next()
            .is_some()
            .then_some((pinched, k)))
    }

    /// **The run between two vertices of one operand that leaves two of
    /// `pairs` an odd count each**: it passes from one vertex to the other
    /// along an arc of a face, so the pairs at the arc's two ends are both odd,
    /// and at one of them a crossing is left of a corner that the arc's edge
    /// there bounds, the face's own or the one across the edge. At the other
    /// the run may go on over a face that the two solids share. `None` where
    /// no arc answers so: the odd count is then no run's.
    pub(super) fn run(&self, pairs: &[ReadPair<'_, T>]) -> Option<Unplaced> {
        self.0.iter().find_map(|(&(operand, _, face), read)| {
            let FaceRead::Arcs(pinched) = &**read else {
                return None;
            };
            let run = |arc: &&Arc| {
                let ends = [(arc.out, 0), (arc.back, 1)].map(|(k, end)| {
                    let pass = pinched.passes[k];
                    let at =
                        |pair: &&ReadPair<'_, T>| pair.vertices[operand.index()] == pass.vertex;
                    let odd = || pairs.iter().filter(at).filter(|pair| pair.odd());
                    let along = odd().any(|pair| pair.left_along(operand, pass.ends[end].he));
                    (pass.vertex, odd().next().is_some(), along)
                });
                ends[0].0 != ends[1].0
                    && ends.iter().all(|end| end.1)
                    && ends.iter().any(|end| end.2)
            };
            let arc = pinched.arcs.iter().find(run)?;
            Some(Unplaced {
                operand,
                face,
                vertices: pinched.vertices(arc),
                tied: false,
            })
        })
    }

    /// **Whether a crossing of `s`, a sector of `operand`'s at `vertex`, with
    /// a face of tangent normal `n` is that corner's**, its ray the one that
    /// the face's sweep falls through `n`'s plane by (`falls`) or the one that
    /// it rises by. A corner that is an arc of its face by itself holds what
    /// it spans.
    ///
    /// # Errors
    ///
    /// [`BooleanError::SelfTouchUnread`], where the face's arcs, or the ray's
    /// place on one, did not read.
    pub(super) fn crossing(
        &self,
        (operand, vertex): (Operand, VertexKey),
        s: &BoolSector<T>,
        n: Vec3<T>,
        falls: bool,
        band: Band,
    ) -> Result<Holds, BooleanError> {
        let Some((pinched, k)) = self.corner((operand, vertex), s)? else {
            return Ok(Holds::Here);
        };
        for arc in pinched.of_corner(k) {
            let ends = pinched.vertices(arc);
            let unread = |why, predicate| BooleanError::SelfTouchUnread {
                operand,
                face: s.face,
                vertices: ends,
                why,
                predicate,
            };
            let unplaced = |tied| {
                Holds::Unplaced(Unplaced {
                    operand,
                    face: s.face,
                    vertices: ends,
                    tied,
                })
            };
            let cell = pinched.cell(arc).map_err(|why| unread(why, None))?;
            // A contradiction of the arc's readings is within the band too
            // ([`arc::line_on`]).
            // question-mark: which — the arc that the ray lies on names whose vertex the crossing is.
            let rays = arc::line_on(pinched.passes[arc.out].at, &cell, n, band)
                .map_err(|why| unread(TouchUnread::InBand, why.predicate()))?;
            let on = if falls { rays.falls } else { rays.rises };
            let held = match pinched.stands(arc, k, on) {
                Stands::Off | Stands::Other => false,
                Stands::Own => true,
                Stands::Inside if ends[0] != ends[1] => return Ok(unplaced(false)),
                // Between two corners of one vertex: the first's.
                Stands::Inside => arc.out == k,
                Stands::Tied => return Ok(unplaced(true)),
            };
            if held {
                return Ok(Holds::Here);
            }
        }
        Ok(Holds::Elsewhere)
    }

    /// **Whether the ray `dir`, in the plane of `s`, a sector of `operand`'s
    /// at `vertex`, runs into its face**, as far as the first order says:
    /// inside an arc that the corner starts or ends, or along the corner's own
    /// edge there, where the caller has read which way it bends off that edge
    /// ([`super::sectors::runs_into`]). Along a ray that the corner's edge and
    /// another's bend apart off, it does where it bends in between the two, and
    /// refuses where it does not. `true` of a corner that is an arc by
    /// itself, which the caller has read whole.
    ///
    /// # Errors
    ///
    /// As [`Self::crossing`].
    pub(super) fn runs_inside(
        &self,
        (operand, vertex): (Operand, VertexKey),
        s: &BoolSector<T>,
        ray: Ray<T>,
        band: Band,
    ) -> Result<bool, BooleanError> {
        let Some((pinched, k)) = self.corner((operand, vertex), s)? else {
            return Ok(true);
        };
        for arc in pinched.of_corner(k) {
            let unread = |why| BooleanError::SelfTouchUnread {
                operand,
                face: s.face,
                vertices: pinched.vertices(arc),
                why,
                predicate: None,
            };
            let (support, ray) = (ray.1, dir(ray).map_err(unread)?);
            let Some(ends) = pinched.cell(arc).map_err(unread)?.arc else {
                continue;
            };
            let (p, m) = (pinched.passes[arc.out].at, pinched.normal.get());
            // question-mark: which — one arc of the face holds the ray, and names itself.
            let on = arc::place_in(p, m, ends, ray, band).map_err(unread)?;
            match pinched.stands(arc, k, on) {
                Stands::Off | Stands::Other => {}
                Stands::Inside | Stands::Own => return Ok(true),
                // The caller has read it bend in off the corner's own edge. It
                // runs in where it bends in off the other's too; where it does
                // not, the kept piece beside it lies over the horn or clear of
                // it, which is not read.
                Stands::Tied => {
                    let off = TouchUnread::Curved(CurvedUnread::Unreadable);
                    let bend = super::sectors::bound_bend(support).ok_or_else(|| unread(off))?;
                    let own = (ray, bend.0);
                    let edge = if arc.out == k {
                        pinched.passes[arc.back].ends[1]
                    } else {
                        pinched.passes[arc.out].ends[0]
                    };
                    let other = (
                        dir(edge.ray).map_err(unread)?,
                        edge.bend.ok_or_else(|| unread(off))?,
                    );
                    let (leaves, comes) = if arc.out == k {
                        (own, other)
                    } else {
                        (other, own)
                    };
                    // question-mark: which — as the arc's ends above.
                    let between = crate::link::tied(m, leaves, comes, band).map_err(unread)?;
                    if between != Tie::AtStart {
                        return Err(unread(off));
                    }
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// **Where two sectors on one plane, one of each operand, overlap that
    /// both faces are**: over an arc of each that its corner starts or ends.
    /// `aligned` is whether the two faces' outward normals agree. The caller
    /// has read the two sectors overlapping, and that is the answer where each
    /// corner is an arc of its face, and where the two share no more than a
    /// ray at first order.
    ///
    /// # Errors
    ///
    /// As [`Self::crossing`].
    pub(super) fn overlap(
        &self,
        vertices: [VertexKey; 2],
        [a, b]: [&BoolSector<T>; 2],
        aligned: bool,
        band: Band,
    ) -> Result<Overlap<T>, BooleanError> {
        let of_a = self.corner((Operand::A, vertices[0]), a)?;
        let of_b = self.corner((Operand::B, vertices[1]), b)?;
        let (operand, face, (pinched, k)) = match (of_a, of_b) {
            (None, None) => return Ok(Overlap::AsRead),
            (Some(corner), _) => (Operand::A, a.face, corner),
            (None, Some(corner)) => (Operand::B, b.face, corner),
        };
        overlap_read([a, b], [of_a, of_b], aligned, band).map_err(|why| {
            let own = pinched.passes[k].vertex;
            let arc = pinched.of_corner(k).next();
            BooleanError::SelfTouchUnread {
                operand,
                face,
                vertices: arc.map_or([own; 2], |arc| pinched.vertices(arc)),
                why,
                predicate: None,
            }
        })
    }

    /// **The corners of `vertex`, a partner's, as its faces hold them**: a
    /// corner whose face ends at another corner's edge first ends there. Each
    /// arc of a face starts at one corner, so a cone gathered of every vertex
    /// at the point holds each face once. *Not yet* where one of the face's arcs
    /// is a horn: it holds no direction at first order, and an edge along its
    /// ray is placed one order down. Such a face's corners are all handed on
    /// whole, since a cone of some cut and some whole does not close, and an
    /// edge beside it, along the ray or clear of it, can be classed wrong
    /// (`work/pointlink/an-edge-beside-a-face-with-a-horn-is-classed-by-its-whole-corners.md`).
    ///
    /// # Errors
    ///
    /// As [`Self::crossing`].
    pub(super) fn held(
        &self,
        operand: Operand,
        vertex: VertexKey,
        sectors: &[BoolSector<T>],
        band: Band,
    ) -> Result<Vec<BoolSector<T>>, BooleanError> {
        let mut out = Vec::with_capacity(sectors.len());
        for corner in sectors.chunk_by(|a, b| a.he == b.he) {
            let starts = self
                .corner((operand, vertex), &corner[0])?
                .and_then(|(p, k)| Some((p, p.arcs.iter().find(|arc| arc.out == k)?)));
            let horn = |p: &Pinched<T>| p.arcs.iter().any(|arc| arc.tie == Some(Tie::AtStart));
            let cut = starts.filter(|(p, _)| !horn(p));
            let Some((pinched, arc)) = cut else {
                out.extend(corner.iter().cloned());
                continue;
            };
            let unread = |why| BooleanError::SelfTouchUnread {
                operand,
                face: corner[0].face,
                vertices: pinched.vertices(arc),
                why,
                predicate: None,
            };
            let back = pinched.passes[arc.back].ends[1].ray;
            let (p, m) = (pinched.passes[arc.out].at, corner[0].tangent().vec());
            // The pieces run counterclockwise from the corner's last to its
            // first, and the arc's own order says that its edge back comes
            // before the corner's: one of them holds it.
            let mut ends = None;
            for (at, s) in corner.iter().enumerate().rev() {
                let start = dir((s.start, s.start_reach)).map_err(unread)?;
                let end = dir((s.end, s.end_reach)).map_err(unread)?;
                let back = dir(back).map_err(unread)?;
                // question-mark: which — the piece that the edge back lies in ends the arc.
                let on = arc::place_in(p, m, (start, end, None), back, band).map_err(unread)?;
                if matches!(on, On::Inside | On::Back) {
                    ends = Some(at);
                    break;
                }
            }
            let ends = ends.ok_or(BooleanError::ClassificationInvariant {
                what: "a face's arc ends in no piece of the corner that starts it",
            })?;
            let last = &corner[ends];
            // The face and the bound that the piece starts at are what they
            // were. Its last bound is another corner's edge, whose curve this
            // one does not carry.
            let carried = last.carried.as_deref().map(|carried| BoundCarriers {
                end: None,
                clear: [carried.clear[0], false],
                ..carried.clone()
            });
            out.push(BoolSector {
                end: back.0,
                end_reach: back.1,
                arm: last.start_reach.lever().min(back.1.lever()),
                carried: carried.map(std::sync::Arc::new),
                ..last.clone()
            });
            out.extend(corner[ends + 1..].iter().cloned());
        }
        Ok(out)
    }
}

/// Which way a pair's ray runs through each operand's sweep: `along` is
/// whether it runs along `n_a × n_b`, which `a`'s face falls through `b`'s
/// plane by, and `b`'s rises through `a`'s by.
pub(super) const fn falls(operand: Operand, along: bool) -> bool {
    match operand {
        Operand::A => along,
        Operand::B => !along,
    }
}

#[cfg(test)]
#[path = "pinch_rows.rs"]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Point3, Tol};

    use crate::boolean::{BooleanOp, BooleanResult, Operand, SideCode};
    use crate::solid_contain::{SolidContainment, point_in_solid};
    use crate::test_support::{self as fx, finished};
    use crate::{AtRestBody, Body};

    /// A prism in quarters over the points `base`, counterclockwise seen from
    /// where `along`, its other edge, comes from.
    fn prism(base: &[[f64; 3]], along: [f64; 3]) -> AtRestBody<f64> {
        let tol = Tol::witness();
        let mut body = Body::new();
        let corners: Vec<_> = (0..base.len()).map(|k| (k as f64, 0.0)).collect();
        let at = |k: f64, _, end| {
            let quarter = |axis: usize| (base[k as usize][axis] + end * along[axis]) / 4.0;
            Point3::new(quarter(0), quarter(1), quarter(2))
        };
        let faces = fx::FaceGeometry::Certified;
        fx::prism_ops(&mut body, &corners, (0.0, 1.0), at, faces, tol);
        fx::describe_as_intersections(&mut body, tol);
        finished("a prism", body, tol)
    }

    /// A prism along `x` over a `(y, z)` profile, all in quarters.
    fn along_x(profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
        let base: Vec<_> = profile.iter().map(|&(y, z)| [x.0, y, z]).collect();
        prism(&base, [x.1 - x.0, 0.0, 0.0])
    }

    /// The union of two solids that touch, an operand of a row.
    fn united(x: &AtRestBody<f64>, y: &AtRestBody<f64>) -> AtRestBody<f64> {
        match crate::union(x, y, Tol::witness()) {
            Ok(BooleanResult::Body(r)) => r.body,
            other => panic!("the operand builds: {other:?}"),
        }
    }

    fn boxed(x: (f64, f64), (y0, y1): (f64, f64), (z0, z1): (f64, f64)) -> AtRestBody<f64> {
        along_x(&[(y0, z0), (y1, z0), (y1, z1), (y0, z1)], x)
    }

    /// How many edges the reduction of `x ∪ y` classes `In` beside a vertex, each
    /// edge classed as the other operand holds a point just along it; `None`
    /// where a run between two vertices refuses.
    fn read_inside(x: &AtRestBody<f64>, y: &AtRestBody<f64>) -> Option<usize> {
        let tol = Tol::witness();
        let red = match crate::boolean_reduce(BooleanOp::Union, x, y, tol) {
            Ok(red) => red,
            Err(crate::BooleanError::RunBetweenVertices { .. }) => return None,
            Err(why) => panic!("{why:?}"),
        };
        let point =
            |body: &Body<f64>, v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let mut inside = 0;
        for row in &red.edge_classes {
            let (own, clone, other) = match row.operand {
                Operand::A => (x, &red.a, y),
                Operand::B => (y, &red.b, x),
            };
            let (from, to) = crate::query::edge_ends(own, row.edge);
            let (from, to) = (point(own, from), point(own, to));
            let along = (to - from).normalize() * if row.starts { 1e-3 } else { -1e-3 };
            let q = point(clone, row.vertex) + along;
            let want = match point_in_solid(other, q, Band::linear(tol).unwrap(), tol).unwrap() {
                SolidContainment::In => SideCode::In,
                SolidContainment::Out => SideCode::Out,
                SolidContainment::OnBoundary => SideCode::On,
            };
            assert_eq!(row.class, want, "{row:?}");
            inside += usize::from(row.class == SideCode::In);
        }
        Some(inside)
    }

    /// **An edge beside a point where a face of the other solid touches itself
    /// is classed by what the face holds there.** `a` is a box on two wedges;
    /// the narrow one's top edge comes up to the box's bottom edge at
    /// `(1, 1.25, 0.75)`, on the face `x = 1` of both. `b` is a box with a
    /// corner there, whose edge up runs inside `a`'s material in that face's
    /// plane; and one with an edge through the point, which `a` first alone
    /// reads (the other order's run goes between the two vertices). Red where a
    /// corner's whole span is taken for its face: the edge up is then read on
    /// the boundary.
    #[test]
    fn an_edge_beside_the_touching_point_is_classed_by_what_the_face_holds() {
        let narrow = along_x(&[(3.0, 2.0), (5.0, 2.0), (5.0, 3.0)], (4.0, 5.0));
        let wide = along_x(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (3.0, 4.0));
        let a = united(
            &united(&boxed((4.0, 5.0), (4.0, 6.0), (3.0, 4.0)), &narrow),
            &wide,
        );
        let corner = boxed((3.0, 4.0), (5.0, 6.0), (3.0, 4.0));
        let through = boxed((2.0, 4.0), (5.0, 6.0), (2.0, 5.0));
        for (name, x, y) in [
            ("a, corner", &a, &corner),
            ("corner, a", &corner, &a),
            ("a, through", &a, &through),
        ] {
            assert!(read_inside(x, y).is_some_and(|n| n > 0), "{name}");
        }
    }

    /// **A corner is cut where its face ends past a drawn divider**, and the
    /// pieces before that one are the face's too: the corner that starts the arc
    /// is drawn in more pieces than the first, and the arc ends beyond it. Red
    /// where those pieces are left out: the cone does not close.
    #[test]
    fn a_corner_whose_face_ends_past_a_divider_keeps_the_pieces_before_it() {
        let slant = [3.0, 0.5, -0.5];
        let a = united(
            &united(
                &prism(&[[0.0, 0.0, 0.0], [0.0, 1.0, 2.0], [0.0, 0.0, 2.0]], slant),
                &prism(
                    &[
                        [0.0, 2.0, -2.0],
                        [0.0, -2.0, 2.0],
                        [0.0, -4.0, 0.0],
                        [0.0, 0.0, -4.0],
                    ],
                    slant,
                ),
            ),
            &boxed((-2.0, 0.0), (-0.4, 2.5), (-0.4, 0.4)),
        );
        let b = prism(
            &[[0.0, 2.0, 2.0], [0.0, 2.0, -1.0], [0.0, 0.0, 0.0]],
            [-2.0, -0.5, 0.0],
        );
        let inside: Vec<_> = [(&a, &b), (&b, &a)]
            .into_iter()
            .filter_map(|(x, y)| read_inside(x, y))
            .collect();
        assert!(inside.iter().any(|&n| n > 0), "{inside:?}");
    }
}
