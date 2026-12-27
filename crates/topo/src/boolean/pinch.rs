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
//! face's arcs ([`Pinches::crossing`], [`Pinches::overlap`]), and the ray of
//! a crossing belongs to one vertex: the one whose edge it runs along, or
//! the one that both of its arc's ends are at.
//!
//! *Not yet*: a crossing inside an arc whose two ends are at two vertices
//! belongs to neither, and refuses ([`super::BooleanError::RunBetweenVertices`]):
//! the null edge there needs the two joined first
//! (`work/boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md`).

use std::collections::BTreeMap;

use geom_core::ladder::{Answering, Climb, Rung, climb};
use geom_core::{Band, Decide, Point3, UnitVec3, Vec3};

use super::sectors::BoolSector;
use super::{Operand, Proven};
use crate::body::Body;
use crate::bound_side::BoundSupport;
use crate::entity::{FaceKey, HalfEdgeKey, VertexKey};
use crate::link::arc::{self, Arc, ArcsUnread, Cell, On, Tie};
use crate::link::{Dir, TouchUnread, Unsettled};
use crate::sector_shape::SlitTips;
use crate::star::{Star, StarFace, StarFault};

/// A bound as a star holds it: its direction and what stands behind it.
type Ray<T> = (Vec3<T>, BoundSupport<T>);

/// One pass of a face through the point: a corner of it at one vertex.
#[derive(Clone, Copy, Debug)]
struct Pass<T: geom_core::Real> {
    vertex: VertexKey,
    /// Where the vertex stands.
    at: Point3<T>,
    /// The half-edge that the corner's sectors follow: its edge back's.
    he: HalfEdgeKey,
    /// The edge that the face leaves by, and the one it comes back by.
    ends: [(HalfEdgeKey, Ray<T>); 2],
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
            let [out, back] = pass.ends.map(|(_, ray)| dir(ray));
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
        let out = dir(self.passes[arc.out].ends[0].1)?;
        let back = dir(self.passes[arc.back].ends[1].1)?;
        Ok(Cell {
            normal: self.normal,
            reach: out.arm().max(back.arm()),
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
        stars: &[((Operand, VertexKey), Result<Star<T>, StarFault>)],
        band: Band,
    ) {
        let mut faces: BTreeMap<(Operand, FaceKey), (UnitVec3<T>, Vec<Pass<T>>)> = BTreeMap::new();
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
                    (b.he, (b.dir.get(), b.support()))
                };
                let pass = Pass {
                    vertex: *vertex,
                    at,
                    he: star.bounds[k].he,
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
            let read = Pinched::of(normal, passes, band);
            let Ok(Some(pinched)) = read else { continue };
            let pinched = std::sync::Arc::new(pinched);
            for vertex in vertices {
                self.0.insert((operand, vertex, face), pinched.clone());
            }
        }
    }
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
    ) -> Result<Holds, Unsettled<T>> {
        let Some(pinched) = self.get(operand, vertex, s.face) else {
            return Ok(Holds::Here);
        };
        for arc in pinched.at(vertex) {
            let ends = pinched.vertices(arc);
            let cell = pinched.cell(arc).map_err(|_| Unsettled::Unplaced)?;
            let rays = arc::line_on(pinched.passes[arc.out].at, &cell, n, band)?;
            let held = match if falls { rays.falls } else { rays.rises } {
                On::Off => continue,
                On::Inside if ends[0] == ends[1] => true,
                On::Inside => return Ok(Holds::Between(ends)),
                On::Out => ends[0] == vertex,
                On::Back => ends[1] == vertex,
                On::Ends => ends.contains(&vertex),
            };
            if held {
                return Ok(Holds::Here);
            }
        }
        Ok(Holds::Elsewhere)
    }

    /// **Whether two sectors on one plane, one of each operand, overlap where
    /// both faces are**: over an arc of each that has an end at its vertex.
    /// `aligned` is whether the two faces' outward normals agree. The caller
    /// has read the two sectors overlapping.
    pub(super) fn overlap(
        &self,
        vertices: [VertexKey; 2],
        [a, b]: [&BoolSector<T>; 2],
        aligned: bool,
        band: Band,
    ) -> Result<bool, TouchUnread> {
        let [pa, pb] = [
            self.get(Operand::A, vertices[0], a.face),
            self.get(Operand::B, vertices[1], b.face),
        ];
        if pa.is_none() && pb.is_none() {
            return Ok(true);
        }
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
            if aligned {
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
        // Where intervals share more than a ray, one of them starts inside
        // every other, or where it starts.
        let p = pa
            .or(pb)
            .map_or_else(Point3::origin, |pinched| pinched.passes[0].at);
        let m = a.tangent().vec();
        let starts = asked
            .iter()
            .flat_map(|all| (0..all.len()).map(move |k| (all, k)));
        let read = climb(Answering::Any, starts, |(all, k)| {
            for (j, &(out, back, tie)) in all.iter().enumerate() {
                if j == k {
                    continue;
                }
                match arc::starts_in(p, m, (out, back, tie), all[k].0, band) {
                    Ok(true) => {}
                    Ok(false) => return Rung::Passes,
                    Err(why) => {
                        return Rung::refused(why, |w| w.refusal(), core::convert::identity);
                    }
                }
            }
            Rung::Answers(TouchUnread::InBand)
        });
        match read {
            Climb::Answered { .. } => Ok(true),
            Climb::Passed => Ok(false),
            Climb::Undecided(why) => Err(why),
        }
    }

    /// **The corners of `vertex`, a partner's, as its faces hold them**: a
    /// corner whose face ends at another vertex's edge first ends there. Each
    /// arc of a face starts at one corner, so a cone gathered of every vertex
    /// at the point holds each face once.
    pub(super) fn held(
        &self,
        operand: Operand,
        vertex: VertexKey,
        sectors: &[BoolSector<T>],
        band: Band,
    ) -> Result<Vec<BoolSector<T>>, TouchUnread> {
        let mut out = Vec::with_capacity(sectors.len());
        for corner in sectors.chunk_by(|a, b| a.he == b.he) {
            let ends_at = self.get(operand, vertex, corner[0].face).and_then(|p| {
                let k = p.passes.iter().position(|pass| pass.he == corner[0].he)?;
                let arc = p.arcs.iter().find(|arc| arc.out == k)?;
                (arc.back != k).then(|| (p, p.passes[arc.back].ends[1].1))
            });
            let Some((pinched, back)) = ends_at else {
                out.extend(corner.iter().cloned());
                continue;
            };
            // The pieces run from the corner's last to its first,
            // counterclockwise: those before the edge back, and the part of
            // the one that it lies in.
            let m = corner[0].tangent().vec();
            let mut kept = Vec::new();
            for s in corner.iter().rev() {
                let piece = (dir((s.start, s.start_reach))?, dir((s.end, s.end_reach))?);
                let p = pinched.passes[0].at;
                if arc::ends_in(p, m, piece, dir(back)?, band)? {
                    let mut last = s.clone();
                    (last.end, last.end_reach) = back;
                    kept.push(last);
                    break;
                }
                kept.push(s.clone());
            }
            out.extend(kept.into_iter().rev());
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
