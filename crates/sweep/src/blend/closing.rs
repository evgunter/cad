//! **Whether a blend's trims still go round a face** ([`stay_open`]).
//!
//! On a plane face each requested edge's band leaves a trim: the edge moved
//! in by its setback, between the points where it crosses its neighbours'.
//! As the size grows the trims move in, and at some size the face between
//! them closes: a trim has shrunk to a point and past it runs backwards, or a
//! corner that points into the face has reached a trim across it. A triangle
//! closes at its incircle's radius. Past that every corner can still be read
//! and every band built, and what they bound is no face.
//!
//! So the trims go round the face exactly where each runs the way that its
//! edge does and no two cross but at the corners that they share. A loop of them is then
//! simple, and it turns as the face's own loop does, since each side keeps
//! its direction and each corner its angle; so it bounds what is left of the
//! face, on the same side.
//!
//! **The size at which the face closes** is read off the same trims at a
//! share of their setbacks ([`largest`]). A setback is its size times what
//! the edge's two faces alone say, so at a share of it stands the trim of
//! that share of the size.
//!
//! A side is read where both its ends are known: a corner of two requested
//! edges that round alike, or a tangent junction, whose trim ends square to
//! it. A side cut off at an end face is another meter's
//! (`end_face::feet_in_order`), and so is a corner that mixes convexities.

use geom::Surface;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Band, Bounds, Decide, Margin, Point3, Share, Sign, Vec3};
use topo::{Body, EdgeKey, EntityId, FaceKey, VertexKey};

use super::arms::{Banded, TrimShape};
use super::battery::{carrier_of, classified};
use super::chain::{Chain, Link};
use super::seam::{SeamRim, crossing, crossing_point};
use super::surgery::{point_of, surface_missed, unbuilt_end, unresolved};
use super::{BlendDecision, BlendError, BlendSite, UnbuiltEnd, classify_reported};

/// How finely the size at which a face closes is found: to this share of the
/// size asked for, which is finer than the refusal tells it.
// work-bound: construction — a coarser size is another number in the refusal, told to three figures
const SHARES: u32 = 1 << 31;

/// Where a side's trim ends at one of its edge's ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    /// Where it crosses the trim of the side it turns onto.
    Turn(usize),
    /// Square to the vertex, at a tangent junction.
    Square,
    /// Elsewhere, as another meter reads.
    Other,
}

/// How two sides of a face meet ([`Sides::joint`]).
enum Joint {
    /// At no corner.
    None,
    /// At one, this end of the first.
    One(usize),
    /// At every crossing that their trims have.
    Whole,
}

/// **One requested edge of a face**, by its trim there.
struct Side<T: geom_core::Real> {
    edge: EdgeKey,
    ends: [VertexKey; 2],
    /// The two vertices' points.
    at: [Point3<T>; 2],
    /// The trim, whose `out` leads back to the edge.
    rim: SeamRim<T>,
    /// How far in the trim stands from the edge.
    setback: T,
    /// The edge's direction from its first end to its second, on a line; on a
    /// circle, the direction it starts in.
    along: Vec3<T>,
    /// How far round a circle it goes.
    turn: T,
    meets: [End; 2],
}

/// **The requested sides of one plane face**.
struct Sides<T: geom_core::Real> {
    normal: Vec3<T>,
    sides: Vec<Side<T>>,
    band: Band,
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
impl<T: Decide + Bounds> Sides<T> {
    /// The sides of `face` among the links of `chains`; `None` where the face
    /// is no plane or no two of them turn onto one another.
    fn of<B: Banded<T>>(
        body: &Body<T>,
        chains: &[Chain<T, B>],
        face: FaceKey,
        band: Band,
    ) -> Result<Option<Self>, BlendError> {
        let surface = body
            .face_surface(face)
            .map_err(|miss| surface_missed(face, "a requested edge's support", miss))?;
        let Surface::Plane { frame } = surface else {
            return Ok(None);
        };
        let normal = frame.axis();
        let links: Vec<(usize, &Link<T, B>)> = chains
            .iter()
            .enumerate()
            .flat_map(|(ci, c)| c.links().map(move |l| (ci, l)))
            .collect();
        let on: Vec<(usize, &Link<T, B>)> = links
            .iter()
            .copied()
            .filter(|(_, l)| l.stands_on(face))
            .collect();
        let mut sides = Vec::with_capacity(on.len());
        for (i, &(ci, link)) in on.iter().enumerate() {
            let Some(trim) = link.trim_record(face) else {
                return Ok(None);
            };
            let (a, b) = body
                .edge_vertices(link.edge())
                .ok_or_else(|| unresolved(EntityId::Edge(link.edge()), "a requested edge"))?;
            let point = |v: VertexKey| {
                point_of(body, v)
                    .ok_or_else(|| unresolved(EntityId::Vertex(v), "a requested edge's end"))
            };
            let at = [point(a)?, point(b)?];
            let (carrier, t0, t1) = carrier_of(body, link.edge())?;
            let (rim, setback, along) = match trim.curve {
                TrimShape::Line(line) => {
                    let (out, setback) = line.offset(at[0]).direction_and_length();
                    let along = at[1] - at[0];
                    let rim = SeamRim::Line {
                        origin: line.origin,
                        dir: line.dir.get(),
                        out,
                    };
                    (rim, setback, along.normalize())
                }
                TrimShape::Circle { frame, radius } => {
                    let center = frame.origin();
                    let grown = (at[0] - center).norm() - radius;
                    let rim = SeamRim::Circle {
                        center,
                        radius,
                        // copysign-mint: asked — which way a round side moves in, its setback no
                        // smaller than the size
                        out: T::one().copysign(grown),
                    };
                    (rim, grown.abs(), carrier.ders1(t0).1)
                }
            };
            let end = |v: VertexKey| {
                let here = |(_, l): &&(usize, &Link<T, B>)| l.start() == v || l.end() == v;
                // A corner that mixes convexities ends its trims elsewhere.
                if a == b
                    || links
                        .iter()
                        .filter(here)
                        .any(|(_, l)| l.convexity != link.convexity)
                {
                    return End::Other;
                }
                let mut next = on.iter().enumerate().filter(|(j, x)| *j != i && here(x));
                match (next.next(), next.next()) {
                    (Some((_, (cj, _))), None)
                        if *cj == ci && chains[ci].junctions.iter().any(|j| j.vertex == v) =>
                    {
                        End::Square
                    }
                    (Some((j, _)), None) => End::Turn(j),
                    _ => End::Other,
                }
            };
            sides.push(Side {
                edge: link.edge(),
                ends: [a, b],
                at,
                rim,
                setback,
                along,
                turn: (t1 - t0).abs(),
                meets: [end(a), end(b)],
            });
        }
        let turns = sides
            .iter()
            .any(|s| s.meets.iter().any(|m| matches!(m, End::Turn(_))));
        Ok(turns.then_some(Self {
            normal,
            sides,
            band,
        }))
    }

    /// The trim at the share `k` of its setback, by how far out it stands.
    fn out(&self, i: usize, k: T) -> T {
        self.sides[i].setback * (T::one() - k)
    }

    /// Where side `i`'s trim ends at its end `e`, at the share `k` of every
    /// setback. `None` where that is not read here, or where the two trims
    /// that end there certainly do not cross.
    fn foot(&self, i: usize, e: usize, k: T) -> Option<Point3<T>> {
        let side = &self.sides[i];
        let vertex = side.at[e];
        match side.meets[e] {
            End::Other => None,
            End::Square => Some(match side.rim {
                SeamRim::Line { out, .. } => vertex - out * (side.setback * k),
                SeamRim::Circle { center, out, .. } => {
                    vertex - (vertex - center).normalize() * (out * side.setback * k)
                }
            }),
            End::Turn(j) => {
                let rims = [side.rim, self.sides[j].rim];
                let w = [self.out(i, k), self.out(j, k)];
                let apart = crossing(rims, w, self.normal, vertex)
                    .is_some_and(|c| certified_hi(c.less) < 0.0 || certified_hi(c.more) < 0.0);
                (!apart).then(|| crossing_point(rims, w, self.normal, vertex))
            }
        }
    }

    /// How far `to` stands past `from` along side `i`, the way its edge runs:
    /// on a circle the turn between them times the trim's radius at `k`, of at
    /// most half a turn either way.
    fn past(&self, i: usize, (from, to): (Point3<T>, Point3<T>), k: T) -> T {
        let side = &self.sides[i];
        match side.rim {
            SeamRim::Line { .. } => (to - from).dot(side.along),
            SeamRim::Circle {
                center,
                radius,
                out,
            } => {
                let (u, v) = (from - center, to - center);
                let axis = (side.at[0] - center).cross(side.along).normalize();
                // atan2: turn — how far round a side's own circle one foot stands from another
                axis.dot(u.cross(v)).atan2(u.dot(v)) * (radius + out * self.out(i, k))
            }
        }
    }

    /// **How long side `i`'s trim is at the share `k`**, less than nothing
    /// where it runs backwards; `None` where an end of it is not read.
    fn length(&self, i: usize, k: T) -> Option<T> {
        let side = &self.sides[i];
        let feet = [self.foot(i, 0, k)?, self.foot(i, 1, k)?];
        Some(match side.rim {
            SeamRim::Line { .. } => self.past(i, (feet[0], feet[1]), k),
            // The edge's own turn, less what the corners take of it.
            SeamRim::Circle { radius, out, .. } => {
                side.turn * (radius + out * self.out(i, k))
                    - self.past(i, (side.at[0], feet[0]), k)
                    - self.past(i, (feet[1], side.at[1]), k)
            }
        })
    }

    /// The end of side `i` at which it meets side `j`: `None` where they
    /// share no corner, and nothing to read ([`Self::crossed`]) where they
    /// share two, or run on into one another tangent, since every crossing
    /// that their trims have is then a corner.
    fn joint(&self, i: usize, j: usize) -> Joint {
        let (a, b) = (&self.sides[i], &self.sides[j]);
        let mut shared = (0..2).filter(|&e| b.ends.contains(&a.ends[e]));
        match (shared.next(), shared.next()) {
            (None, _) => Joint::None,
            (Some(e), None) if a.meets[e] != End::Square => Joint::One(e),
            _ => Joint::Whole,
        }
    }

    /// **How far within both their trims those of sides `i` and `j` cross**,
    /// at the share `k`: the least distance along either from a crossing to
    /// an end, less than nothing where no crossing is within both. The
    /// corner that they share is none of these. `None` where their carriers
    /// certainly do not cross but there, or an end is not read.
    fn crossed(&self, i: usize, j: usize, k: T) -> Option<T> {
        let rims = [self.sides[i].rim, self.sides[j].rim];
        let w = [self.out(i, k), self.out(j, k)];
        // Circles about one centre never cross: they are pieces of one, cut
        // where its wall is, or stand one inside the other.
        if let [
            SeamRim::Circle { center: a, .. },
            SeamRim::Circle { center: b, .. },
        ] = rims
            && certified_lo(a.distance(b)) <= self.band.zero()
        {
            return None;
        }
        let corner = match self.joint(i, j) {
            Joint::Whole => return None,
            Joint::One(e) => Some(e),
            Joint::None => None,
        };
        // The first of two crossings is on the side of the point given, the
        // shared corner where there is one.
        let vertex = self.sides[i].at[corner.unwrap_or(0)];
        let points = match crossing(rims, w, self.normal, vertex) {
            Some(c) if certified_hi(c.less) < 0.0 || certified_hi(c.more) < 0.0 => return None,
            Some(c) => c.both()[usize::from(corner.is_some())..].to_vec(),
            None if corner.is_some() => return None,
            None => {
                let [SeamRim::Line { dir, .. }, SeamRim::Line { out, .. }] = rims else {
                    return None;
                };
                // Two sides that run alike never cross, and two that all but do
                // cross past the end of either.
                if certified_lo(dir.dot(out).abs()) <= self.band.zero() {
                    return None;
                }
                vec![crossing_point(rims, w, self.normal, vertex)]
            }
        };
        let within = |i: usize, p: Point3<T>| {
            let feet = [self.foot(i, 0, k)?, self.foot(i, 1, k)?];
            let (from, to) = (self.past(i, (feet[0], p), k), self.past(i, (p, feet[1]), k));
            // Past half a turn from one end it stands within from the other.
            Some(match self.sides[i].rim {
                SeamRim::Line { .. } => from.min(to),
                SeamRim::Circle { .. } => {
                    let length = self.length(i, k)?;
                    from.min(length - from).max(to.min(length - to))
                }
            })
        };
        points
            .into_iter()
            .map(|p| Some(within(i, p)?.min(within(j, p)?)))
            .try_fold(None, |most: Option<T>, m| {
                let m = m?;
                Some(Some(most.map_or(m, |x| x.max(m))))
            })?
    }

    /// Every reading of the trims at the share `k` that has to be positive
    /// for them to go round the face, each with the edge that it is of.
    fn readings(&self, k: T) -> impl Iterator<Item = (EdgeKey, Option<T>)> + '_ {
        let n = self.sides.len();
        let read = move |i: usize| self.sides[i].meets.iter().all(|m| *m != End::Other);
        let runs = (0..n)
            .filter(move |&i| read(i))
            .map(move |i| (self.sides[i].edge, self.length(i, k)));
        let pairs = (0..n)
            .flat_map(move |i| (0..i).map(move |j| (i, j)))
            .filter(move |&(i, j)| read(i) && read(j))
            .filter_map(move |(i, j)| Some((self.sides[i].edge, Some(-self.crossed(i, j, k)?))));
        runs.chain(pairs)
    }

    /// Whether the trims certainly go round the face at `k` of the
    /// [`SHARES`] of their setbacks.
    fn open(&self, k: u32) -> bool {
        self.readings(T::share(Share::of(k, SHARES)))
            .all(|(_, r)| r.is_some_and(|r| certified_lo(r) > 0.0))
    }

    /// The greatest size under `size` at which the trims were found to go
    /// round the face, where at `size` itself they do not: halved in on.
    fn largest(&self, size: T) -> f64 {
        let (mut open, mut shut) = (0, SHARES);
        while shut - open > 1 {
            let k = open + (shut - open) / 2;
            if self.open(k) {
                open = k;
            } else {
                shut = k;
            }
        }
        certified_lo(size * T::share(Share::of(open, SHARES)))
    }
}

/// The plane-supporting faces of `chains`, each once.
fn faces<T: geom_core::Real, B>(chains: &[Chain<T, B>]) -> Vec<FaceKey> {
    let mut faces: Vec<FaceKey> = chains
        .iter()
        .flat_map(Chain::links)
        .flat_map(|l| [l.face_a, l.face_b])
        .collect();
    faces.sort_unstable();
    faces.dedup();
    faces
}

/// **The largest size at which every face's trims go round it**, at most
/// `corner`, under which the trims of some corner cross and at `size` do not:
/// `corner` itself where they go round every face just under it.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] for an edge or a face that does not resolve.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a bracket
// read only to state a size in a refusal already decided
pub(super) fn largest<T: Decide + Bounds, B: Banded<T>>(
    body: &Body<T>,
    chains: &[Chain<T, B>],
    (size, corner): (T, f64),
    band: Band,
) -> Result<f64, BlendError> {
    let share = (corner / certified_lo(size)).clamp(0.0, 1.0);
    let under = ((share * f64::from(SHARES)) as u32).saturating_sub(1);
    let mut least = corner;
    for face in faces(chains) {
        if let Some(sides) = Sides::of(body, chains, face, band)?
            && !sides.open(under)
        {
            least = least.min(sides.largest(size));
        }
    }
    Ok(least)
}

/// **The trims of `chains` go round every plane face that they stand on**
/// (module docs).
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] ([`UnbuiltEnd::FaceCloses`]) where a trim runs
/// backwards or two cross, naming the size below which they do not;
/// [`BlendError::Escalated`] in band; [`BlendError::BodyNotIntact`] for an
/// edge or a face that does not resolve.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub(super) fn stay_open<T: Decide + Bounds, B: Banded<T>>(
    body: &Body<T>,
    chains: &[Chain<T, B>],
    size: T,
    band: Band,
) -> Result<(), BlendError> {
    let decision = BlendDecision::FaceTrims;
    for face in faces(chains) {
        let Some(sides) = Sides::of(body, chains, face, band)? else {
            continue;
        };
        for (edge, reading) in sides.readings(T::one()) {
            let Some(reading) = reading else {
                continue;
            };
            let site = BlendSite::Chain;
            let decided = classify_reported(site, decision, Margin::of(reading), band)?;
            if decided.sign != Sign::Positive {
                return Err(unbuilt_end(UnbuiltEnd::FaceCloses {
                    edge,
                    below: sides.largest(size),
                    margin: classified(decision, reading, band, decided.sign),
                }));
            }
        }
    }
    Ok(())
}
