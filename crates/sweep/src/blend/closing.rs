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
//! So on each plane face each trim has to run the way that its edge does,
//! and no two may cross but at the corners that they share. A loop of them is
//! then simple, and it turns as the face's own loop does, since each side
//! keeps its direction and each corner its angle; so it bounds what is left
//! of the face within that loop, on the same side.
//!
//! What this does not read: which side of one loop another's trims stand on.
//! On a face with a hole the outer trims and the hole's may trade places
//! without crossing, where a band has gone right over the hole. The reach
//! refuses those, as it does whatever a band meets that is not requested.
//!
//! **The size at which the face closes** is read off the same trims at a
//! share of their setbacks ([`largest`]). A setback is its size times what
//! the edge's two faces alone say, so at a share of it stands the trim of
//! that share of the size.
//!
//! A side is read where both its ends are known: a corner of two requested
//! edges that round alike, or a tangent junction, whose trim ends square to
//! it. A side cut off at an end face is another meter's
//! (`end_face::feet_in_order`), and so is a corner that mixes convexities. A
//! face none of whose requested edges turn onto one another, as with a closed
//! circular rim or a ring of tangent edges, is not read here at all.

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
    /// setback, or by how much, less than nothing, the two trims that turn
    /// there fall short of crossing. `None` where another meter reads that
    /// end.
    fn foot(&self, i: usize, e: usize, k: T) -> Option<Result<Point3<T>, T>> {
        let side = &self.sides[i];
        let vertex = side.at[e];
        match side.meets[e] {
            End::Other => None,
            End::Square => Some(Ok(match side.rim {
                SeamRim::Line { out, .. } => vertex - out * (side.setback * k),
                SeamRim::Circle { center, out, .. } => {
                    vertex - (vertex - center).normalize() * (out * side.setback * k)
                }
            })),
            End::Turn(j) => {
                let rims = [side.rim, self.sides[j].rim];
                let w = [self.out(i, k), self.out(j, k)];
                Some(
                    match crossing(rims, w, self.normal, vertex).map(|c| c.less.min(c.more)) {
                        Some(short) if certified_hi(short) < 0.0 => Err(short),
                        _ => Ok(crossing_point(rims, w, self.normal, vertex)),
                    },
                )
            }
        }
    }

    /// Both ends of side `i`'s trim ([`Self::foot`]).
    fn feet(&self, i: usize, k: T) -> Option<Result<[Point3<T>; 2], T>> {
        let (from, to) = (self.foot(i, 0, k)?, self.foot(i, 1, k)?);
        Some(from.and_then(|from| Ok([from, to?])))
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
    /// where it runs backwards or has no end; `None` where another meter
    /// reads an end of it.
    fn length(&self, i: usize, k: T) -> Option<T> {
        Some(match self.feet(i, k)? {
            Ok(feet) => self.between(i, feet, k),
            Err(short) => short,
        })
    }

    /// How long side `i`'s trim is between its two `feet`.
    fn between(&self, i: usize, feet: [Point3<T>; 2], k: T) -> T {
        let side = &self.sides[i];
        match side.rim {
            SeamRim::Line { .. } => self.past(i, (feet[0], feet[1]), k),
            // The edge's own turn, less what the corners take of it.
            SeamRim::Circle { radius, out, .. } => {
                side.turn * (radius + out * self.out(i, k))
                    - self.past(i, (side.at[0], feet[0]), k)
                    - self.past(i, (feet[1], side.at[1]), k)
            }
        }
    }

    /// The end of side `i` at which it meets side `j`: `None` where they
    /// share no corner, and nothing to read ([`Self::short_of`]) where they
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

    /// **How far short of crossing the trims of sides `i` and `j` are**, at
    /// the share `k`, less than nothing where they cross; the corner that
    /// they share is no crossing. Of two straight trims, how far they lie
    /// apart along or across one of them. With an arc, for each point that their
    /// carriers cross at, the further of how far it stands past an end of
    /// either trim, and, for two that share no corner, how far the carriers
    /// themselves are from reaching one another; so two that all but touch are
    /// read as that close, and not by which side of touching they are on.
    ///
    /// `None` where there is nothing to read at any size: every crossing that
    /// the two have is a corner of theirs, or they have none, or another meter
    /// reads an end of one.
    fn short_of(&self, i: usize, j: usize, k: T) -> Option<T> {
        let feet = [self.feet(i, k)?, self.feet(j, k)?];
        let rims = [self.sides[i].rim, self.sides[j].rim];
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
        let feet = match feet {
            [Ok(a), Ok(b)] => [a, b],
            [Err(short), _] | [_, Err(short)] => return Some(short),
        };
        let w = [self.out(i, k), self.out(j, k)];
        // The first of two crossings is on the side of the point given, the
        // shared corner where there is one.
        let vertex = self.sides[i].at[corner.unwrap_or(0)];
        let past_an_end = |p: Point3<T>| {
            -self
                .within(i, feet[0], p, k)
                .min(self.within(j, feet[1], p, k))
        };
        match (crossing(rims, w, self.normal, vertex), corner) {
            (Some(c), None) => {
                let [p, q] = c.both().map(past_an_end);
                Some(p.min(q).max(-c.less.min(c.more)))
            }
            (Some(c), Some(_)) => Some(past_an_end(c.both()[1])),
            (None, Some(_)) => None,
            // Two straight trims cross unless they lie apart along or across
            // one of them, however nearly they run alike.
            (None, None) => {
                let apart = |u: Vec3<T>| {
                    let [[a, b], [c, d]] = feet.map(|f| f.map(|p| (p - vertex).dot(u)));
                    (a.min(b) - c.max(d)).max(c.min(d) - a.max(b))
                };
                let [
                    SeamRim::Line { dir: d, out: n, .. },
                    SeamRim::Line { dir: e, out: m, .. },
                ] = rims
                else {
                    unreachable!("only two lines have no crossing over a circle's centre");
                };
                Some(apart(d).max(apart(n)).max(apart(e)).max(apart(m)))
            }
        }
    }

    /// How far within side `i`'s trim, between its `feet`, the point `p` of
    /// its carrier stands: from the nearer end, less than nothing past one.
    fn within(&self, i: usize, feet: [Point3<T>; 2], p: Point3<T>, k: T) -> T {
        let (from, to) = (self.past(i, (feet[0], p), k), self.past(i, (p, feet[1]), k));
        match self.sides[i].rim {
            SeamRim::Line { .. } => from.min(to),
            // Past half a turn from one end it stands within from the other.
            SeamRim::Circle { .. } => {
                let length = self.between(i, feet, k);
                from.min(length - from).max(to.min(length - to))
            }
        }
    }

    /// Every reading of the trims at the share `k` that has to be positive
    /// for them to go round the face, each with the edge that it is of.
    fn readings(&self, k: T) -> impl Iterator<Item = (EdgeKey, T)> + '_ {
        let n = self.sides.len();
        let runs = (0..n).filter_map(move |i| Some((self.sides[i].edge, self.length(i, k)?)));
        let pairs = (0..n)
            .flat_map(move |i| (0..i).map(move |j| (i, j)))
            .filter_map(move |(i, j)| Some((self.sides[i].edge, self.short_of(i, j, k)?)));
        runs.chain(pairs)
    }

    /// Whether the trims certainly go round the face at `k` of the
    /// [`SHARES`] of their setbacks.
    fn open(&self, k: u32) -> bool {
        self.readings(T::share(Share::of(k, SHARES)))
            .all(|(_, r)| certified_lo(r) > 0.0)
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

/// The requested sides of each support of `chains` that has any to read
/// ([`Sides::of`]).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
fn faces<T: Decide + Bounds, B: Banded<T>>(
    body: &Body<T>,
    chains: &[Chain<T, B>],
    band: Band,
) -> Result<Vec<Sides<T>>, BlendError> {
    let mut faces: Vec<FaceKey> = chains
        .iter()
        .flat_map(Chain::links)
        .flat_map(|l| [l.face_a, l.face_b])
        .collect();
    faces.sort_unstable();
    faces.dedup();
    faces
        .into_iter()
        .filter_map(|face| Sides::of(body, chains, face, band).transpose())
        .collect()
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
    let read = faces(body, chains, band)?;
    let mut least = corner;
    for sides in read {
        if !sides.open(under) {
            least = least.min(sides.largest(size));
        }
    }
    Ok(least)
}

/// **The trims of `chains` go round every plane face that they stand on**
/// (module docs), so far as they are read.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] ([`UnbuiltEnd::FaceCloses`]) where a trim runs
/// backwards or two cross, naming the size below which none does on any face,
/// and an edge of the face that closes at it; [`BlendError::Escalated`] in
/// band where no face certainly closes; [`BlendError::BodyNotIntact`] for an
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
    let mut first: Option<(f64, UnbuiltEnd)> = None;
    let mut in_band = None;
    let read = faces(body, chains, band)?;
    for sides in read {
        let mut closes = None;
        for (edge, reading) in sides.readings(T::one()) {
            match classify_reported(BlendSite::Chain, decision, Margin::of(reading), band) {
                Ok(decided) if decided.sign == Sign::Positive => {}
                Ok(decided) => {
                    closes = Some((edge, classified(decision, reading, band, decided.sign)));
                    break;
                }
                Err(e) => in_band = in_band.or(Some(e)),
            }
        }
        let Some((edge, margin)) = closes else {
            continue;
        };
        let below = sides.largest(size);
        if first.as_ref().is_none_or(|(least, _)| below < *least) {
            let closes = UnbuiltEnd::FaceCloses {
                edge,
                below,
                margin,
            };
            first = Some((below, closes));
        }
    }
    match (first, in_band) {
        (Some((_, closes)), _) => Err(unbuilt_end(closes)),
        (None, Some(e)) => Err(e),
        (None, None) => Ok(()),
    }
}

/// **Two bands of the request that the reach cannot tell apart, told by the
/// size at which the face closes** where the trims at `size` say that one
/// does: bands that meet across a face close it, and that refusal names the
/// size to go below. Any other refusal is returned as it is.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides only
// through classify; a bracket read only to report a refusal or to pick
pub(super) fn closes_first<T: Decide + Bounds, B: Banded<T>>(
    refused: BlendError,
    body: &Body<T>,
    chains: &[Chain<T, B>],
    size: T,
    band: Band,
) -> BlendError {
    let of_two_bands = match &refused {
        BlendError::FaceClearance { at, .. } | BlendError::ReachSpent { at, .. } => {
            matches!(at, EntityId::Edge(_))
        }
        // In band it does not say what it read.
        BlendError::Escalated { decision, .. } => *decision == BlendDecision::FaceClearance,
        _ => false,
    };
    if !of_two_bands {
        return refused;
    }
    match stay_open(body, chains, size, band) {
        Err(closes @ BlendError::UnbuiltEnd(UnbuiltEnd::FaceCloses { .. })) => closes,
        _ => refused,
    }
}
