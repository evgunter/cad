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
//! A pair of vertices is still read by itself. What it reads is held to the
//! face's arcs ([`Pinches::crossing`], [`Pinches::overlap`],
//! [`Pinches::runs_inside`]), and the ray of
//! a crossing belongs to one vertex: the one whose edge it runs along, or
//! the one that both of its arc's ends are at.
//!
//! *No crossing is recorded twice.* An edge is at one vertex, so a ray along
//! one is one vertex's; an arc with both ends at one vertex is that vertex's;
//! and a ray inside any other arc is minted at neither. None of this looks at
//! which operand is first, or at the order of the keys. A *coincidence* over
//! an arc between two vertices is read at both, and has to be: each pair
//! gives the codes of its own vertex's edges. What the two write in common,
//! the covered pair of faces and the kept edges that run into the dropped
//! face, is a set.
//!
//! *Not yet*: a crossing inside an arc whose two ends are at two vertices
//! belongs to neither, and refuses ([`super::BooleanError::RunBetweenVertices`]):
//! the null edge there needs the two joined first
//! (`work/boxfinish/a-run-between-two-vertices-at-one-point-is-refused.md`).

use std::collections::BTreeMap;

use geom_core::{Band, Decide, Point3, UnitVec3, Vec3};

use super::sectors::BoolSector;
use super::{Operand, Proven};
use crate::body::Body;
use crate::bound_side::BoundSupport;
use crate::entity::{FaceKey, VertexKey};
use crate::link::arc::{self, Arc, ArcsUnread, Cell, On, Tie};
use crate::link::{Dir, TouchUnread};
use crate::sector_shape::SlitTips;
use crate::star::{Star, StarFace, StarFault};

/// A bound as a star holds it: its direction and what stands behind it.
type Ray<T> = (Vec3<T>, BoundSupport<T>);

/// Where two sectors on one plane overlap ([`Pinches::overlap`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum Overlap<T: Decide> {
    /// Where the two sectors do: both faces pass the point once.
    AsRead,
    /// Nowhere that both faces are.
    None,
    /// Between these two rays, counterclockwise about `a`'s normal.
    Over(Dir<T>, Dir<T>),
}

impl<T: Decide> Overlap<T> {
    /// A direction inside the overlap, where it is not the two sectors' own.
    pub(super) fn inside(self) -> Option<Vec3<T>> {
        match self {
            Self::Over(..) if super::probe::mutant() == 7 => None,
            Self::Over(from, to) => Some((from.unit().get() + to.unit().get()).normalize()),
            Self::AsRead | Self::None => None,
        }
    }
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
    ends: [Ray<T>; 2],
}

/// A face with an arc between edges of two passes.
#[derive(Clone, Debug)]
struct Pinched<T: geom_core::Real> {
    normal: UnitVec3<T>,
    passes: Vec<Pass<T>>,
    arcs: Vec<Arc>,
}

/// The faces of both operands that pass one of their points more than once,
/// with an arc from one pass's edge to another's, by operand, vertex and face.
#[derive(Clone, Debug)]
pub(super) struct Pinches<T: geom_core::Real>(
    BTreeMap<(Operand, VertexKey, FaceKey), std::sync::Arc<Pinched<T>>>,
);

/// **Why a pair's record could not be held to a face's arcs**: a ray in band
/// of an edge of the face, at the two vertices, the pair's own and the other
/// that the face passes the point at.
#[derive(Clone, Copy, Debug)]
pub(super) struct ArcInBand {
    /// The operand of the face.
    pub operand: Operand,
    /// The face.
    pub face: FaceKey,
    /// The two vertices.
    pub vertices: [VertexKey; 2],
    /// The K row of the reading, where it was one gate's.
    pub predicate: Option<geom_core::Predicate>,
}

impl ArcInBand {
    /// The refusal: the corner `partner` of the other operand, its edge
    /// `edge` read against the face at both vertices.
    pub(super) fn refusal(
        self,
        partner: VertexKey,
        edge: crate::entity::HalfEdgeKey,
    ) -> super::BooleanError {
        super::BooleanError::VertexReadTwice {
            operand: self.operand.other(),
            vertex: partner,
            reads: self.vertices.map(super::SectorRead::Pair),
            in_band: Some(super::EdgeInBand {
                edge,
                face: Some(self.face),
                predicate: self.predicate,
            }),
        }
    }
}

/// Whether a crossing that a pair of vertices reads is the pair's
/// ([`Pinches::crossing`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holds {
    /// It is.
    Here,
    /// Its ray is on no arc of the face, or on one that is another vertex's.
    Elsewhere,
    /// Its ray is inside an arc whose ends are at these two vertices.
    Between([VertexKey; 2]),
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
    /// Face `face`'s arcs at a point, its corners `passes` there; `None`
    /// where each corner is an arc of the face by itself.
    fn of(
        normal: UnitVec3<T>,
        passes: Vec<Pass<T>>,
        band: Band,
    ) -> Result<Option<Self>, ArcsUnread> {
        let mut rays = Vec::with_capacity(passes.len());
        for pass in &passes {
            let [out, back] = pass.ends.map(dir);
            rays.push((out?, back?));
        }
        // Two edges along one ray are a slit's two or one edge's two sides,
        // and make a full turn: a face that held nothing between them would
        // leave an edge back over, which `arcs` refuses.
        let arcs = arc::arcs(
            passes[0].at,
            normal.get(),
            &rays,
            |_, _| Ok(Tie::FullTurn),
            crate::link::plain_reading(band).into(),
        )?;
        Ok(arcs.iter().any(|arc| arc.out != arc.back).then_some(Self {
            normal,
            passes,
            arcs,
        }))
    }

    /// The arcs with an end at `vertex`.
    fn at(&self, vertex: VertexKey) -> impl Iterator<Item = &Arc> {
        self.arcs.iter().filter(move |arc| {
            [arc.out, arc.back]
                .iter()
                .any(|&k| self.passes[k].vertex == vertex)
        })
    }

    fn cell(&self, arc: &Arc) -> Result<Cell<T>, TouchUnread> {
        let out = dir(self.passes[arc.out].ends[0])?;
        let back = dir(self.passes[arc.back].ends[1])?;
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
    /// corners stand as the walk read them.
    pub(super) fn read_point(
        &mut self,
        bodies: [(&Body<T>, &SlitTips); 2],
        stars: &[Walked<T>],
        band: Band,
    ) {
        let mut faces: BTreeMap<(Operand, FaceKey), Passes<T>> = BTreeMap::new();
        for ((operand, vertex), star) in stars {
            let Ok(star) = star else { continue };
            let at = bodies[operand.index()]
                .0
                .resolve_vertex_point(*vertex, Proven);
            let n = star.bounds.len();
            for k in (0..n).filter(|&k| star.bounds[k].real()) {
                let sector = &star.sectors[k];
                let StarFace::Tangent(normal) = sector.at else {
                    continue;
                };
                // The next real bound round the orbit, this one again at a
                // strut's tip.
                let Some(next) = (1..=n)
                    .map(|j| (k + j) % n)
                    .find(|&j| star.bounds[j].real())
                else {
                    continue;
                };
                let ray = |j: usize| {
                    let b = &star.bounds[j];
                    (b.dir.get(), b.support())
                };
                let pass = Pass {
                    vertex: *vertex,
                    at,
                    ends: [ray(next), ray(k)],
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
            if super::probe::mutant() == 3 {
                continue;
            }
            let corners: Vec<_> = passes.iter().map(|p| p.ends.map(|r| r.0)).collect();
            let point = passes[0].at;
            let missing = stars.iter().filter(|(_, s)| s.is_err()).count();
            let read = Pinched::of(normal, passes, band);
            super::probe::face(
                bodies[operand.index()].0,
                face,
                (point, normal.get()),
                &corners,
                &vertices,
                match &read {
                    Ok(Some(p)) => Ok(Some(
                        p.arcs.iter().map(|a| [a.out, a.back]).collect::<Vec<_>>(),
                    )),
                    Ok(None) => Ok(None),
                    Err(why) => Err(format!("{why:?}")),
                },
                missing,
            );
            let Ok(Some(pinched)) = read else { continue };
            let pinched = std::sync::Arc::new(pinched);
            for vertex in vertices {
                self.0.insert((operand, vertex, face), pinched.clone());
            }
        }
    }
}

/// [`Pinches::overlap`]'s reading, `pa` and `pb` the two faces' arcs, `None`
/// for one that passes the point once.
fn overlap_read<T: Decide>(
    vertices: [VertexKey; 2],
    [a, b]: [&BoolSector<T>; 2],
    [pa, pb]: [Option<&Pinched<T>>; 2],
    aligned: bool,
    band: Band,
) -> Result<Option<[Dir<T>; 2]>, TouchUnread> {
    let sector = |s: &BoolSector<T>| {
        Ok::<_, TouchUnread>((
            dir((s.start, s.start_reach))?,
            dir((s.end, s.end_reach))?,
            None,
        ))
    };
    let arcs = |pinched: Option<&Pinched<T>>, vertex| -> Result<Vec<_>, TouchUnread> {
        pinched.map_or(Ok(vec![None]), |p| {
            p.at(vertex).map(|arc| Ok(p.cell(arc)?.arc)).collect()
        })
    };
    // Each interval counterclockwise about `a`'s normal.
    let turned = |(out, back, tie)| {
        if aligned || super::probe::mutant() == 8 {
            (out, back, tie)
        } else {
            (back, out, tie)
        }
    };
    let own = [sector(a)?, turned(sector(b)?)];
    let mut asked = Vec::new();
    for of_a in arcs(pa, vertices[0])? {
        for of_b in arcs(pb, vertices[1])? {
            let mut all: Vec<_> = own.to_vec();
            all.extend(of_a);
            all.extend(of_b.map(turned));
            asked.push(all);
        }
    }
    let p = pa
        .or(pb)
        .map_or_else(Point3::origin, |pinched| pinched.passes[0].at);
    arc::common(p, a.tangent().vec(), &asked, band)
}

impl<T: Decide> Pinches<T> {
    fn get(&self, operand: Operand, vertex: VertexKey, face: FaceKey) -> Option<&Pinched<T>> {
        self.0.get(&(operand, vertex, face)).map(|p| &**p)
    }

    /// The two vertices of an arc of one of `operand`'s faces at `vertex`,
    /// where the face passes the point at another vertex too.
    pub(super) fn between(
        &self,
        operand: Operand,
        vertex: VertexKey,
    ) -> Option<(FaceKey, [VertexKey; 2])> {
        self.0
            .iter()
            .filter(|((o, v, _), _)| (*o, *v) == (operand, vertex))
            .find_map(|(&(_, _, face), pinched)| {
                pinched
                    .at(vertex)
                    .map(|arc| pinched.vertices(arc))
                    .find(|[v, w]| v != w)
                    .map(|ends| (face, ends))
            })
    }

    /// **Whether a crossing of `s`, a sector of `operand`'s at `vertex`, with
    /// a face of tangent normal `n` is that vertex's**, its ray the one that
    /// the face's sweep falls through `n`'s plane by (`falls`) or the one that
    /// it rises by. A face that passes the point once holds what its corner
    /// spans.
    pub(super) fn crossing(
        &self,
        (operand, vertex): (Operand, VertexKey),
        s: &BoolSector<T>,
        n: Vec3<T>,
        falls: bool,
        band: Band,
    ) -> Result<Holds, ArcInBand> {
        let Some(pinched) = self.get(operand, vertex, s.face) else {
            return Ok(Holds::Here);
        };
        for arc in pinched.at(vertex) {
            let ends = pinched.vertices(arc);
            let in_band = |predicate| ArcInBand {
                operand,
                face: s.face,
                vertices: ends,
                predicate,
            };
            // question-mark: which — the arc that the ray lies on names whose vertex the crossing is.
            let cell = pinched.cell(arc).map_err(|_| in_band(None))?;
            // question-mark: which — as the arc's rays above.
            let rays = arc::line_on(pinched.passes[arc.out].at, &cell, n, band)
                .map_err(|why| in_band(why.predicate()))?;
            let held = match if falls { rays.falls } else { rays.rises } {
                On::Off if super::probe::mutant() == 1 => true,
                On::Off => continue,
                On::Inside if ends[0] == ends[1] => true,
                On::Inside => return Ok(Holds::Between(ends)),
                On::Out => super::probe::mutant() == 4 || ends[0] == vertex,
                On::Back => ends[1] == vertex,
                On::Ends => ends.contains(&vertex),
            };
            if held {
                return Ok(Holds::Here);
            }
        }
        Ok(Holds::Elsewhere)
    }

    /// **Whether the ray `dir`, in the plane of `operand`'s `face`, runs inside
    /// the face** at `vertex`: strictly inside one of its arcs that has an end
    /// there. `true` of a face that passes the point once, whose corner the
    /// caller has read.
    pub(super) fn runs_inside(
        &self,
        (operand, vertex, face): (Operand, VertexKey, FaceKey),
        ray: Ray<T>,
        band: Band,
    ) -> Result<bool, ArcInBand> {
        let Some(pinched) = self.get(operand, vertex, face) else {
            return Ok(true);
        };
        if super::probe::mutant() == 5 {
            return Ok(true);
        }
        for arc in pinched.at(vertex) {
            let in_band = |_| ArcInBand {
                operand,
                face,
                vertices: pinched.vertices(arc),
                predicate: None,
            };
            // question-mark: which — the ray as a direction, for the arc below.
            let ray = dir(ray).map_err(in_band)?;
            // question-mark: which — the arc's own rays, for its reading below.
            let Some(ends) = pinched.cell(arc).map_err(in_band)?.arc else {
                continue;
            };
            let (p, m) = (pinched.passes[arc.out].at, pinched.normal.get());
            // question-mark: which — one arc of the face holds the ray inside, and names itself.
            if arc::place_in(p, m, ends, ray, band).map_err(in_band)? == On::Inside {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// **Where two sectors on one plane, one of each operand, overlap that
    /// both faces are**: over an arc of each that has an end at its vertex.
    /// `aligned` is whether the two faces' outward normals agree. The caller
    /// has read the two sectors overlapping, and that is the answer where
    /// both faces pass the point once.
    pub(super) fn overlap(
        &self,
        vertices: [VertexKey; 2],
        [a, b]: [&BoolSector<T>; 2],
        aligned: bool,
        band: Band,
    ) -> Result<Overlap<T>, ArcInBand> {
        let [pa, pb] = [
            self.get(Operand::A, vertices[0], a.face),
            self.get(Operand::B, vertices[1], b.face),
        ];
        if pa.is_none() && pb.is_none() || super::probe::mutant() == 2 {
            return Ok(Overlap::AsRead);
        }
        overlap_read(vertices, [a, b], [pa, pb], aligned, band)
            .map(|part| part.map_or(Overlap::None, |[from, to]| Overlap::Over(from, to)))
            .map_err(|_| {
                let (operand, face, vertex, pinched) = match (pa, pb) {
                    (Some(p), _) => (Operand::A, a.face, vertices[0], p),
                    (None, Some(p)) => (Operand::B, b.face, vertices[1], p),
                    (None, None) => unreachable!("two faces that pass the point once are not read"),
                };
                let ends = pinched
                    .at(vertex)
                    .map(|arc| pinched.vertices(arc))
                    .find(|[v, w]| v != w)
                    .unwrap_or([vertex; 2]);
                ArcInBand {
                    operand,
                    face,
                    vertices: ends,
                    predicate: None,
                }
            })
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
