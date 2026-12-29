//! **Tier 3's tied faces** (`docs/DESIGN.md` `[topology.tiers]`;
//! `crates/topo/README.md`, "Whose tangency is it?"): two faces of a vertex
//! whose corners overlap in one tangent plane, tangent along the whole
//! sector the corners share. Tier 3 reads which side of the first the second
//! stands on there and keeps it as a fact of the vertex
//! ([`crate::TiedFaces`]), as it keeps two edges along one ray
//! ([`crate::tied_vertex`]).
//!
//! **The side** is the one sign of the two faces' relative curvature over the
//! sector ([`WedgeForm`], the form the link reads its lenses by). Along a
//! *rim* that is a crease both faces share, both hold its curve and the
//! relative curvature is zero: that zero is what they share and is not
//! decided. The sign beside it is the crease's own, which check 4 read where
//! the crease closes at the vertex
//! ([`geom_brep::contact::CreaseCloses`]), and it is not decided again: a
//! sign to within ε and no size, so nothing is computed from it. An *open*
//! rim is decided, as the sagitta the relative curvature makes along it.
//!
//! **What that sagitta measures** is the curvature along the rim's tangent at
//! the vertex, `κ·s²/2` over the rim's length `s`: which way the faces bend
//! off each other there, at second order. It is no bound on how far they
//! part, or on how far one reaches past the other: a bent rim leaves its
//! tangent, and past second order the faces go where they go. What the two
//! do over the whole of an edge is the embedding question's to prove.
//!
//! **Corners left with no side** are kept as that, with why
//! ([`crate::NoSide`]), so that a reader who finds no side can tell. Two that
//! share no sector have none to keep (`NoSharedSector`): the faces leave the
//! vertex along no common direction but an edge's.
//!
//! **What refuses** ([`TiedFacesRefused`]) is only what was read and found
//! wrong: two decided curvatures of opposite signs in one sector (the faces
//! cross), and one decided Zero along an open rim, over the rim's own length
//! from above, or along a direction inside a sector no crease bounds, over
//! the longer of its rims (nothing at second order parts them there). A
//! crease at the other rim gives the side beside itself and does not answer
//! for an open rim. So a sector with an open rim along which the faces do not
//! part past the band is refused, though the body may be valid
//! (`work/embedcorner/a-valid-body-whose-edge-ends-within-the-touch-ball-of-a-tangent-corner-is-refused.md`).
//!
//! **What does not answer keeps no side and refuses nothing.** This is the
//! one list; what else speaks of it points here. The embedding question,
//! finding no side, refuses there and names the vertex:
//! - over a sector the two share, `SideUndecided`:
//!   - a curvature in band, or one that answers differently over the two
//!     lengths it is read at, as along an open rim beside a far shorter edge
//!     (`work/embedcorner/an-open-rim-beside-a-far-shorter-edge-at-its-corner-keeps-no-side.md`);
//!   - a shared crease that check 4 read apart up to the vertex, or whose
//!     ends it did not read;
//!   - a shared edge that is a cusp or a seam, whose class is the side
//!     ([`crate::EdgeClass`]);
//!   - a direction inside the sector the two read Zero along beside a crease,
//!     which gives the side beside itself and not past that direction, so a
//!     sector of half a turn or more past a crease never keeps one: the form
//!     is zero along the crease's own direction turned round;
//!   - two edges on one carrier that are not one shared edge, at a rim: a
//!     coincidence, handed on by [`crate::tied_vertex`];
//! - `CreaseDisagrees`: a crease's class against a decided curvature, or
//!   against the other rim's class. The class is a sign to within ε, so the
//!   two readings disagree and no crossing is shown;
//! - `SplineFace`: a spline face, whose bend is not read
//!   (`work/embedcorner/two-faces-tangent-at-a-vertex-one-a-spline-keep-no-tier-3-fact.md`);
//! - `CornerUndecided`: how far a corner turns, or where an edge of one lies
//!   against the other, in band; and a corner of no turn or of a whole one,
//!   whose fan [`crate::tied_vertex`] reads;
//! - `TangencyUndecided`: whether the two are tangent, in band or answered
//!   differently over the least and the most their edges run;
//! - `CornerUnread`: a normal that does not read, as at an apex, or an edge
//!   on a carrier not certified.
//!
//! **What is no pair here**, and holds no record: two faces decided to meet
//! at an angle; two planes; and two faces on one surface, which lie on each
//! other where they overlap and are a coincidence's to read. Corners that
//! meet along one ray alone share no sector, for one there has no width; the
//! ray is [`crate::tied_vertex::tied`]'s.

use geom_core::{Band, Decide, Margin, Sign, Vec3};

use crate::body::Body;
use crate::bound_side::{FaceBend, WedgeForm};
use crate::entity::{FaceKey, HalfEdgeKey, VertexKey};
use crate::rest_facts::{KeptSide, NoSide, SectorRim, TiedFaces, Tier3Facts};
use crate::tied_vertex::{Leaving, leaving, tied};

geom_core::decisions! {
    /// Whether two faces are tangent at a vertex, and which side of the first
    /// the second stands on there.
    pub enum TiedFacesRead {
        /// One edge at the corner turns from another.
        ///
        /// Which way round two edges leave the vertex about the face's
        /// normal: the sine between them, at the shorter one's extent,
        /// metres. `Zero` is half a turn, the two being no one ray.
        Turn,
        /// The two faces share a tangent plane.
        ///
        /// The sine between their normals at the least of their corners'
        /// edges, metres ([`tangent`]). Only `Zero` is tangent.
        Plane,
        /// That tangency's two readings disagree.
        PlaneStraddle,
        /// The two faces' normals point one way.
        Sense,
        /// One face bends off the other along a direction they share.
        ///
        /// Their relative curvature along it as a sagitta, metres
        /// ([`Sector::sagitta`]): its sign is the side.
        Side,
        /// That bend's two readings disagree.
        SideStraddle,
    }
}

/// Why tier 3 refused two faces tangent at a vertex
/// ([`crate::ValidationError::TiedFacesUnparted`]).
///
/// **Not on the façade's curated list**
/// (`scripts/payload-rung-sweep.py` cites this paragraph): both words of it
/// reach a Python caller in the finding's sentence, and none has had to
/// branch on them. One that must, a script that reports a crossing and moves
/// faces that nearly touch, is the reason to carry it
/// (`work/bind/payload-rungs-behind-struct-payloads.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TiedFacesRefused {
    /// The second stands on both sides of the first in the sector they share:
    /// their relative curvature is decided of two signs there.
    Cross,
    /// Nothing at second order parts the two along a direction they share,
    /// over the whole of an open rim, or of the rims beside a direction inside
    /// a sector no shared crease bounds.
    Narrow,
}

/// **A reading that did not answer**: in band, or of nothing this module
/// reads. Every reading propagates it to where it is known which it was, and
/// it ends there as the pair's [`NoSide`], refusing nothing: a sector's own
/// readings in [`one_side`] and [`Sector::read`], all before them in
/// [`sides`].
///
/// **An in-band reading's escalation stays on the record though no fact is
/// kept.** The pair passes tier 3 here, but over a box some member may
/// decide that the two cross and be refused, so the box has not settled what
/// tier 3 says of its members, and the record says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Blank;

impl From<geom_core::Indeterminate> for Blank {
    fn from(_: geom_core::Indeterminate) -> Self {
        Self
    }
}

impl From<geom_core::Escalation<TiedFacesRead>> for Blank {
    fn from(_: geom_core::Escalation<TiedFacesRead>) -> Self {
        Self
    }
}

/// A reading, or none ([`Blank`]).
type Answer<X> = Result<X, Blank>;

/// How far one ray stands counterclockwise of another about a normal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    /// The two are one ray ([`tied`]).
    Same,
    /// Under half a turn.
    Less,
    /// Half a turn.
    Half,
    /// Past half a turn.
    More,
}

/// `y`'s turn from `x` about the unit `m`.
fn turn<T: Decide>(x: &Leaving<T>, y: &Leaving<T>, m: Vec3<T>, band: Band) -> Answer<Turn> {
    if tied(x, y, band) {
        return Ok(Turn::Same);
    }
    let arm = x.extent.min(y.extent);
    let across = Margin::levered(m.dot(x.dir.cross(y.dir)), arm);
    Ok(match sign(TiedFacesRead::Turn, across, band)? {
        Sign::Positive => Turn::Less,
        Sign::Negative => Turn::More,
        // Not one ray, so opposed.
        Sign::Zero => Turn::Half,
    })
}

/// `margin`'s sign.
fn sign<T: Decide>(name: TiedFacesRead, margin: Margin<T>, band: Band) -> Answer<Sign> {
    Ok(crate::validate::decide(name, margin, band)?)
}

/// Where a ray lies against a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Inside,
    OnFirst,
    OnLast,
    Outside,
}

/// **A face's corner as the sector it covers**, its two edges in
/// counterclockwise order about the normal the pair is read in.
struct Corner<T: geom_core::Real> {
    rays: [Leaving<T>; 2],
    turn: Turn,
}

impl<T: Decide> Corner<T> {
    /// The corner from `first` round to `last` about `m`; [`Blank`] where the two are one ray: a horn or its complement, whose fan
    /// [`crate::tied_vertex`] reads.
    fn of(first: Leaving<T>, last: Leaving<T>, m: Vec3<T>, band: Band) -> Answer<Self> {
        let turn = turn(&first, &last, m, band)?;
        if turn == Turn::Same {
            return Err(Blank);
        }
        Ok(Self {
            rays: [first, last],
            turn,
        })
    }

    /// Where `d` lies against it.
    ///
    /// Not [`crate::validate::wedge_holds_named`]'s question, though it is a
    /// corner's too: that asks whether another side stands strictly inside,
    /// at that side's own length, and refuses or is handed a side along a
    /// bound. This tells a ray along each bound from one off it, which is
    /// what a rim is, by the reading that ties two edges ([`tied`]).
    fn place(&self, d: &Leaving<T>, m: Vec3<T>, band: Band) -> Answer<Place> {
        let [first, last] = &self.rays;
        let from = turn(first, d, m, band)?;
        if from == Turn::Same {
            return Ok(Place::OnFirst);
        }
        let to = turn(d, last, m, band)?;
        if to == Turn::Same {
            return Ok(Place::OnLast);
        }
        let inside = match self.turn {
            Turn::Less => from == Turn::Less && to == Turn::Less,
            Turn::Half => from == Turn::Less,
            // Outside it is the sector from the last to the first, under half
            // a turn.
            Turn::More => !(from == Turn::More && to == Turn::More),
            Turn::Same => return Err(Blank),
        };
        Ok(if inside {
            Place::Inside
        } else {
            Place::Outside
        })
    }
}

/// One rim of a shared sector: the edges of the two corners that leave along
/// it, one or both.
struct Rim<T: geom_core::Real> {
    edges: [Option<Leaving<T>>; 2],
}

impl<T: Decide> Rim<T> {
    /// The rim's direction.
    fn ray(&self) -> Option<&Leaving<T>> {
        self.edges.iter().flatten().next()
    }

    /// How far it runs along `ray`, its own, from above: the longer of two
    /// edges that leave along it.
    fn reach(&self, ray: &Leaving<T>) -> geom_core::Lever<T> {
        self.edges
            .iter()
            .flatten()
            .fold(ray.reach, |l, x| l.max(x.reach))
    }
}

/// **The sectors two corners share**, each from its first rim
/// counterclockwise to its last: none where they do not overlap past a ray.
/// [`Blank`] where a ray's place does not read.
fn shared_sectors<T: Decide>(
    a: &Corner<T>,
    b: &Corner<T>,
    m: Vec3<T>,
    band: Band,
) -> Answer<Vec<[Rim<T>; 2]>> {
    let one = |i: usize, l: Leaving<T>| {
        let mut edges = [None, None];
        edges[i] = Some(l);
        Rim { edges }
    };
    // The rims a sector starts at, `end` 0, or ends at, 1: an edge of one
    // corner inside the other, or on its like edge.
    let rims = |end: usize, on: Place| -> Answer<[Option<Rim<T>>; 2]> {
        let (ea, eb) = (a.rays[end], b.rays[end]);
        let first = match b.place(&ea, m, band)? {
            Place::Inside => Some(one(0, ea)),
            place if place == on => Some(Rim {
                edges: [Some(ea), Some(eb)],
            }),
            _ => None,
        };
        let second = (a.place(&eb, m, band)? == Place::Inside).then(|| one(1, eb));
        Ok([first, second])
    };
    let ([a0, b0], [a1, b1]) = (rims(0, Place::OnFirst)?, rims(1, Place::OnLast)?);
    match (a0, b0, a1, b1) {
        (Some(a0), Some(b0), Some(a1), Some(b1)) => Ok(vec![[a0, b1], [b0, a1]]),
        (Some(first), None, Some(last), None)
        | (Some(first), None, None, Some(last))
        | (None, Some(first), Some(last), None)
        | (None, Some(first), None, Some(last)) => Ok(vec![[first, last]]),
        (None, None, None, None) => Ok(Vec::new()),
        // The rays' places contradict each other within the band.
        _ => Err(Blank),
    }
}

/// **The side of the first of two faces the second stands on beside a crease
/// they share and close at**, along the first's outward normal. Both corners
/// stand on one side of it, so the faces close folded: material between them
/// where it is convex, and the second behind the first; void where it is
/// concave.
pub(crate) fn beside_a_crease(convexity: geom_brep::Convexity) -> Sign {
    match convexity {
        geom_brep::Convexity::Convex => Sign::Negative,
        geom_brep::Convexity::Concave => Sign::Positive,
    }
}

/// How two tangent faces' outward normals stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Normals {
    Alike,
    Opposed,
}

/// **Whether two faces are tangent at a vertex, and how their unit normals
/// `ma` and `mb` stand there**: the sine between them Zero over the least
/// extent of their corners' edges from below, `arm`, and from above,
/// `reach`. `None` for two that meet at an angle, [`Blank`] in band.
fn tangent<T: Decide>(
    [ma, mb]: [Vec3<T>; 2],
    [arm, reach]: [geom_core::Lever<T>; 2],
    band: Band,
) -> Answer<Option<Normals>> {
    let sine = geom_brep::decide_at_lever(
        (TiedFacesRead::Plane, TiedFacesRead::PlaneStraddle),
        geom_brep::LeverBounds::Between {
            below: arm,
            above: reach,
        },
        |l| Margin::levered(ma.cross(mb).norm(), l),
        band,
    )?;
    if sine.sign != Sign::Zero {
        return Ok(None);
    }
    match sign(TiedFacesRead::Sense, Margin::levered(ma.dot(mb), arm), band)? {
        Sign::Positive => Ok(Some(Normals::Alike)),
        Sign::Negative => Ok(Some(Normals::Opposed)),
        Sign::Zero => Err(Blank),
    }
}

/// What a rim says of the side.
#[derive(Clone, Copy, Debug)]
enum RimRead {
    /// A shared crease, with the side it gives beside it.
    Crease(crate::EdgeKey, Sign),
    /// An open rim's own sign, or Zero over its edge.
    Open(Sign),
    /// A direction inside the sector, cut there only to read it.
    Inner(Sign),
}

impl RimRead {
    /// The sign it gives.
    fn sign(self) -> Sign {
        match self {
            Self::Crease(_, sign) | Self::Open(sign) | Self::Inner(sign) => sign,
        }
    }
}

/// **The one side over a sector's wedges, or why none is kept**: the rims and
/// the middles as they were read.
///
/// Two decided curvatures of opposite signs are a crossing, whatever else is
/// unread. A crease's class gives a side only to within ε, so one that
/// disagrees with a decided curvature, or with the other rim's, is two
/// readings that disagree and no crossing shown.
fn one_side(reads: &[Answer<RimRead>]) -> Result<Result<Sign, NoSide>, TiedFacesRefused> {
    let given = |of: fn(RimRead) -> Option<Sign>, sign| {
        let read = reads.iter().flatten().copied();
        read.filter_map(of).any(|given| given == sign)
    };
    let curved = |read| match read {
        RimRead::Open(sign) | RimRead::Inner(sign) => Some(sign),
        RimRead::Crease(..) => None,
    };
    let creased = |read| match read {
        RimRead::Crease(_, sign) => Some(sign),
        RimRead::Open(_) | RimRead::Inner(_) => None,
    };
    let [curved_to, creased_to] = [curved, creased].map(|of: fn(RimRead) -> Option<Sign>| {
        [Sign::Positive, Sign::Negative].map(|sign| given(of, sign))
    });
    if curved_to == [true; 2] {
        return Err(TiedFacesRefused::Cross);
    }
    if reads.iter().any(Result::is_err) {
        return Ok(Err(NoSide::SideUndecided));
    }
    let open_zero = |read: &Answer<RimRead>| matches!(read, Ok(RimRead::Open(Sign::Zero)));
    let inside = given(curved, Sign::Zero);
    let bounded = creased_to != [false; 2];
    if reads.iter().any(open_zero) || (inside && !bounded) {
        return Err(TiedFacesRefused::Narrow);
    }
    // A crease gives the side beside it, not past a direction the two read
    // Zero along.
    if inside {
        return Ok(Err(NoSide::SideUndecided));
    }
    Ok(
        match [0, 1].map(|sign| curved_to[sign] || creased_to[sign]) {
            [true, false] => Ok(Sign::Positive),
            [false, true] => Ok(Sign::Negative),
            [true, true] => Err(NoSide::CreaseDisagrees),
            [false, false] => Err(NoSide::SideUndecided),
        },
    )
}

/// **Every pair of faces tangent at every vertex**, each corner pair once:
/// kept with its side, or with why it has none, or refused (module docs).
/// Read after check 4, whose classes and closings it takes.
pub(crate) fn tied_faces_errors<T: geom::StoresFoot>(
    body: &Body<T>,
    corners: &slotmap::SecondaryMap<VertexKey, Vec<(FaceKey, HalfEdgeKey, HalfEdgeKey)>>,
    band: Band,
    facts: &mut Tier3Facts<T>,
    errors: &mut Vec<crate::ValidationError>,
) {
    for (vertex, at) in corners {
        for (i, &a) in at.iter().enumerate() {
            for &b in &at[i + 1..] {
                for read in tied_faces(body, vertex, a, b, band, facts) {
                    match read {
                        Ok(pair) => facts.keep_tied_faces(vertex, pair),
                        Err(cause) => {
                            errors.push(crate::ValidationError::TiedFacesUnparted {
                                vertex,
                                faces: [a.0, b.0],
                                cause,
                            });
                        }
                    }
                }
            }
        }
    }
}

/// One corner pair at `vertex`: the side kept over each sector the two share,
/// or one record of why none is; empty for no pair of this kind.
fn tied_faces<T: geom::StoresFoot>(
    body: &Body<T>,
    vertex: VertexKey,
    a: (FaceKey, HalfEdgeKey, HalfEdgeKey),
    b: (FaceKey, HalfEdgeKey, HalfEdgeKey),
    band: Band,
    facts: &Tier3Facts<T>,
) -> Vec<Result<TiedFaces<T>, TiedFacesRefused>> {
    let edge = |he| body.get_half_edge(he).map(|h| h.edge);
    let corner = |(_, out, back)| Some([edge(out)?, edge(back)?]);
    let (Some(ea), Some(eb)) = (corner(a), corner(b)) else {
        return Vec::new();
    };
    let of = |side| TiedFaces {
        faces: [a.0, b.0],
        edges: [ea, eb],
        side,
    };
    match sides(body, vertex, [a, b], band, facts) {
        Ok(kept) => kept.into_iter().map(|side| Ok(of(Ok(side)))).collect(),
        Err(No::Pair) => Vec::new(),
        Err(No::Side(why)) => vec![Ok(of(Err(why)))],
        Err(No::Body(wrong)) => wrong.into_iter().map(Err).collect(),
    }
}

/// Why two corners are kept on no side ([`sides`]).
enum No {
    /// They are no pair of this kind (module docs).
    Pair,
    Side(NoSide),
    /// A sector they share was found wrong.
    Body(Vec<TiedFacesRefused>),
}

/// The side kept over each sector two corners share.
fn sides<T: geom::StoresFoot>(
    body: &Body<T>,
    vertex: VertexKey,
    [(fa, a_out, a_back), (fb, b_out, b_back)]: [(FaceKey, HalfEdgeKey, HalfEdgeKey); 2],
    band: Band,
    facts: &Tier3Facts<T>,
) -> Result<Vec<KeptSide<T>>, No> {
    let unread = |_: Blank| No::Side(NoSide::CornerUnread);
    let face = |f| {
        let record = body.get_face(f).ok_or(Blank)?;
        let surface = body.get_surface(record.surface).map_err(|_| Blank)?;
        Ok((record, surface))
    };
    let ((ra, sa), (rb, sb)) = (face(fa).map_err(unread)?, face(fb).map_err(unread)?);
    let plane = |s: &geom::Surface<T>| s.kind() == geom::SurfaceKind::Plane;
    if ra.surface == rb.surface || (plane(sa) && plane(sb)) {
        return Err(No::Pair);
    }
    let sides = [a_out, a_back, b_out, b_back].map(|he| leaving(body, he));
    let [Some(ao), Some(ab), Some(bo), Some(bb)] = sides else {
        return Err(unread(Blank));
    };
    let normal = |f| crate::validate::corner_normal(body, f, vertex, band)?.ok_or(Blank);
    let (ma, mb) = (normal(fa).map_err(unread)?, normal(fb).map_err(unread)?);
    let arm = [ab, bo, bb].iter().fold(ao.extent, |l, x| l.min(x.extent));
    let reach = [ab, bo, bb].iter().fold(ao.reach, |l, x| l.min(x.reach));
    let normals = tangent([ma, mb], [arm, reach], band)
        .map_err(|_| No::Side(NoSide::TangencyUndecided))?
        .ok_or(No::Pair)?;
    // About `a`'s normal: `b`'s corner turns the other way where the two
    // normals are opposed.
    let (b0, b1) = match normals {
        Normals::Opposed => (bb, bo),
        Normals::Alike => (bo, bb),
    };
    let sectors = Corner::of(ao, ab, ma, band)
        .and_then(|a| shared_sectors(&a, &Corner::of(b0, b1, ma, band)?, ma, band))
        .map_err(|_| No::Side(NoSide::CornerUndecided))?;
    if sectors.is_empty() {
        return Err(No::Side(NoSide::NoSharedSector));
    }
    let p = crate::readback::vertex_point(body, vertex).map_err(|_| unread(Blank))?;
    let bends = [FaceBend::at(sa, ra.sense, p), FaceBend::at(sb, rb.sense, p)];
    if bends.iter().any(|bend| matches!(bend, FaceBend::Fitted)) {
        return Err(No::Side(NoSide::SplineFace));
    }
    let sector = Sector {
        body,
        bends,
        normal: ma,
        arm,
        band,
        facts,
    };
    let reads = sectors.iter().map(|rims| sector.read(rims)).collect();
    let kept = over_every_sector(reads).map_err(No::Body)?;
    let side = |(side, rims)| KeptSide {
        normal: ma,
        side,
        rims,
    };
    Ok(kept.map_err(No::Side)?.into_iter().map(side).collect())
}

/// **What the sectors one corner pair shares come to**: a sector found
/// wrong is refused, whatever another says. Else the pair is tied over every
/// one of them or keeps nothing, for a fact of one alone would be read as
/// the pair's.
fn over_every_sector(
    reads: Vec<Result<Result<Sided, NoSide>, TiedFacesRefused>>,
) -> Result<Result<Vec<Sided>, NoSide>, Vec<TiedFacesRefused>> {
    let wrong: Vec<_> = reads.iter().filter_map(|r| r.err()).collect();
    if wrong.is_empty() {
        Ok(reads.into_iter().flatten().collect())
    } else {
        Err(wrong)
    }
}

/// What a shared sector is read by.
struct Sector<'a, T: geom_core::Real> {
    body: &'a Body<T>,
    bends: [FaceBend<T>; 2],
    /// The first face's outward normal.
    normal: Vec3<T>,
    /// The least of the four edges' extents from below.
    arm: geom_core::Lever<T>,
    band: Band,
    facts: &'a Tier3Facts<T>,
}

/// **A sector cut to wedges under half a turn**: the rays between them, from
/// its first rim on. A sector past half a turn is cut over half a
/// turn alone, for the form is one value along a direction and its opposite,
/// and the rays then do not end at its last rim (`ends`).
struct Cut<T: geom_core::Real> {
    rays: Vec<Vec3<T>>,
    ends: bool,
    rims: [RimRead; 2],
    /// What its two rims say, then every ray inside it.
    reads: Vec<Answer<RimRead>>,
    /// The longer of its two rims, from above: how far a Zero inside it must
    /// hold.
    reach: geom_core::Lever<T>,
}

/// A sector's side and what each rim said.
type Sided = (Sign, [SectorRim; 2]);

impl<T: geom::StoresFoot> Sector<'_, T> {
    /// **The sector from `first` round to `last`**: its side and its rims, or
    /// why none is kept.
    fn read(&self, [first, last]: &[Rim<T>; 2]) -> Result<Result<Sided, NoSide>, TiedFacesRefused> {
        let Ok(Cut {
            rays,
            ends,
            rims,
            reads: mut said,
            reach,
        }) = self.cut(first, last)
        else {
            return Ok(Err(NoSide::SideUndecided));
        };
        // What each ray said: the first rim, those inside, and the last rim
        // where the rays end at it.
        let mut along = vec![Ok(rims[0])];
        along.extend_from_slice(&said[2..]);
        if ends {
            along.push(Ok(rims[1]));
        }
        for (pair, signs) in rays.windows(2).zip(along.windows(2)) {
            let wedge = [pair[0], pair[1]];
            said.extend(match [signs[0], signs[1]] {
                // Beside a crease the mixed value is the crease's own, which
                // check 4 decided.
                [Ok(RimRead::Crease(_, side)), _] | [_, Ok(RimRead::Crease(_, side))] => {
                    let against = side.flip();
                    self.against(wedge, side, reach)
                        .then_some(Ok(RimRead::Inner(against)))
                }
                [Ok(x), Ok(y)] => Some(
                    self.middle(wedge, [x.sign(), y.sign()], reach)
                        .map(RimRead::Inner),
                ),
                _ => Some(Err(Blank)),
            });
        }
        let side = match one_side(&said)? {
            Ok(side) => side,
            Err(why) => return Ok(Err(why)),
        };
        let kept = rims.map(|rim| match rim {
            RimRead::Crease(edge, _) => SectorRim::Crease(edge),
            RimRead::Open(_) | RimRead::Inner(_) => SectorRim::Decided,
        });
        Ok(Ok((side, kept)))
    }

    /// The sector cut to wedges under half a turn ([`Cut`]);
    /// [`Blank`] where a rim or a turn does not answer.
    fn cut(&self, first: &Rim<T>, last: &Rim<T>) -> Answer<Cut<T>> {
        let rims = [self.rim(first)?, self.rim(last)?];
        let (x, y) = (first.ray().ok_or(Blank)?, last.ray().ok_or(Blank)?);
        let quarter = self.normal.cross(x.dir);
        let (rays, ends) = match turn(x, y, self.normal, self.band)? {
            Turn::Same => return Err(Blank),
            Turn::Less => (vec![x.dir, y.dir], true),
            Turn::Half => (vec![x.dir, quarter, y.dir], true),
            Turn::More => (vec![x.dir, quarter, -x.dir], false),
        };
        let reach = first.reach(x).max(last.reach(y));
        let inner = rays[1..]
            .iter()
            .take(if ends { rays.len() - 2 } else { rays.len() - 1 })
            .map(|&u| self.along(u, reach).map(RimRead::Inner));
        let reads = [Ok(rims[0]), Ok(rims[1])]
            .into_iter()
            .chain(inner)
            .collect();
        Ok(Cut {
            rays,
            ends,
            rims,
            reads,
            reach,
        })
    }

    /// What one rim says.
    fn rim(&self, rim: &Rim<T>) -> Answer<RimRead> {
        if let [Some(x), Some(y)] = &rim.edges {
            if x.edge == y.edge {
                return self.crease(x);
            }
            if crate::tied_vertex::one_carrier(self.body, x, y, self.band) {
                return Err(Blank);
            }
        }
        let ray = rim.ray().ok_or(Blank)?;
        self.along(ray.dir, rim.reach(ray)).map(RimRead::Open)
    }

    /// **A shared crease's side beside it**, where check 4 read it closing at
    /// the vertex ([`beside_a_crease`]), at whatever order: the class is its
    /// side to within ε, and a curvature decided against it is asked for
    /// apart ([`Self::against`]).
    fn crease(&self, x: &Leaving<T>) -> Answer<RimRead> {
        let Some(crate::EdgeClass::Crease(convexity)) = self.facts.class(x.edge) else {
            return Err(Blank);
        };
        let closes = self.facts.closes(x.edge).ok_or(Blank)?;
        let at = if x.at_start() {
            closes.start
        } else {
            closes.end
        };
        if !at {
            return Err(Blank);
        }
        Ok(RimRead::Crease(x.edge, beside_a_crease(convexity)))
    }

    /// **The relative curvature's sign along the unit `u`**
    /// ([`Self::sagitta`]).
    fn along(&self, u: Vec3<T>, reach: geom_core::Lever<T>) -> Answer<Sign> {
        let [a, b] = self.bends;
        let kappa = crate::bound_side::parting_rise(a, b, self.normal, u).ok_or(Blank)?;
        self.sagitta(kappa, reach)
    }

    /// **The sign of a relative curvature `kappa`**, as the sagitta it makes
    /// over the sector's arm and over `reach`, how far the direction it is
    /// read along is asked of: one sign at both, so a Zero is one over the
    /// whole of it. [`Blank`] where the two differ.
    fn sagitta(&self, kappa: T, reach: geom_core::Lever<T>) -> Answer<Sign> {
        geom_brep::decide_at_lever(
            (TiedFacesRead::Side, TiedFacesRead::SideStraddle),
            geom_brep::LeverBounds::Between {
                below: self.arm,
                above: reach.max(self.arm),
            },
            |l| Margin::sagitta(kappa, l),
            self.band,
        )
        .map(|read| read.sign)
        .map_err(Blank::from)
    }

    /// The form over `wedge`.
    fn form(&self, wedge: [Vec3<T>; 2]) -> Answer<WedgeForm<T>> {
        let [a, b] = self.bends;
        WedgeForm::over(a, b, self.normal, wedge).ok_or(Blank)
    }

    /// **Whether the form is decided against `side` in a wedge beside a
    /// crease that gives it**: the crease's slope, a sign to within ε, and
    /// the curvature a decided amount in from it are then two readings that
    /// disagree. One that does not answer is not against it.
    fn against(&self, wedge: [Vec3<T>; 2], side: Sign, reach: geom_core::Lever<T>) -> bool {
        self.form(wedge)
            .and_then(|form| self.sagitta(form.mixed, reach))
            .is_ok_and(|mixed| mixed == side.flip())
    }

    /// **The form's sign inside a wedge** under half a turn, whose two rays
    /// read `rays`. They read one sign, or one of them Zero, or both; two
    /// signs are a crossing already. The mixed value with that sign, or
    /// Zero, keeps it. One decided against it is read at the direction the
    /// form turns at ([`WedgeForm::least`]), whichever ray read which. One in
    /// band keeps it where the form's bound from its side is decided
    /// ([`WedgeForm::floor`]).
    fn middle(
        &self,
        wedge: [Vec3<T>; 2],
        rays: [Sign; 2],
        reach: geom_core::Lever<T>,
    ) -> Answer<Sign> {
        let form = self.form(wedge)?;
        let [x, y] = rays;
        let rim = if x == Sign::Zero { y } else { x };
        match self.sagitta(form.mixed, reach) {
            Ok(Sign::Zero) => Ok(rim),
            Ok(mixed) if mixed == rim || rim == Sign::Zero => Ok(mixed),
            Ok(_) => self.sagitta(form.least(), reach),
            Err(Blank) => {
                let within = self.sagitta(form.floor(rim), reach)?;
                (within == rim && rim != Sign::Zero)
                    .then_some(rim)
                    .ok_or(Blank)
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rows {
    use core::f64::consts::PI;

    use super::{Corner, Rim, Sector, Sided, TiedFacesRefused, over_every_sector, shared_sectors};
    use crate::bound_side::FaceBend;
    use crate::entity::EdgeKey;
    use crate::rest_facts::{NoSide, SectorRim, Tier3Facts};
    use crate::tied_vertex::Leaving;
    use geom_brep::Convexity;
    use geom_brep::contact::CreaseCloses;
    use geom_core::interval::Interval;
    use geom_core::{Band, Decide, Mat3, Point3, Sign, Tol, Vec3};
    use slotmap::KeyData;

    /// What a sector is read as.
    type Read = Result<Result<Sided, NoSide>, TiedFacesRefused>;

    const UNREAD: Read = Ok(Err(NoSide::SideUndecided));

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn edge(k: u64) -> EdgeKey {
        KeyData::from_ffi(k | 1 << 32).into()
    }

    fn lever<T: Decide>(length: f64) -> geom_core::Lever<T> {
        let o = geom_core::Point3::origin();
        geom_brep::ExtentBall::point(o + Vec3::new(length, 0.0, 0.0).map(T::from_f64)).lever_from(o)
    }

    /// The edge `k` leaving at `angle`, `length` long.
    fn leaving<T: Decide>(k: u64, angle: f64, length: f64) -> Leaving<T> {
        let dir = Vec3::new(angle.cos(), angle.sin(), 0.0).map(T::from_f64);
        Leaving::fixture(edge(k), true, dir, lever(length))
    }

    /// A face standing past the tangent plane `z = 0` by `q/2` of a
    /// direction, `q = [a, b, c]` the form `a·x² + 2b·xy + c·y²`.
    fn bend<T: Decide>([a, b, c]: [f64; 3]) -> FaceBend<T> {
        let v = |x: f64, y: f64| Vec3::new(-x, -y, 0.0).map(T::from_f64);
        FaceBend::Implicit {
            gradient: Vec3::unit_z(),
            hessian: Mat3::from_cols(v(a, b), v(b, c), Vec3::zero()),
            radius: T::one(),
            round: None,
        }
    }

    /// What tier 3 read of the crease `1`: its class and whether it closes at
    /// the vertex, `None` where its ends were not read.
    type CreaseRead = (Convexity, Option<bool>);

    /// Check 4's verdict of a crease read so, its start the vertex.
    fn crease_read((convexity, closes): CreaseRead) -> geom_brep::WedgeVerdict {
        geom_brep::WedgeVerdict::Crease {
            convexity,
            margin: geom_core::MarginDiag::value(1.0),
            closes: closes.map(|start| CreaseCloses { start, end: false }),
        }
    }

    /// The sector of `q` between open rims `lengths` metres long, read over
    /// `arm`, at both scalars, which answer alike.
    fn sectors_read(q: [f64; 3], (from, to): (f64, f64), arm: f64, lengths: [f64; 2]) -> Read {
        fn at<T: geom::StoresFoot>(q: [f64; 3], rims: [(f64, f64); 2], arm: f64) -> Read {
            let (body, facts) = (crate::Body::<T>::new(), Tier3Facts::<T>::default());
            let [first, last] = rims;
            Sector {
                body: &body,
                bends: [FaceBend::Plane, bend(q)],
                normal: Vec3::unit_z(),
                arm: lever(arm),
                band: band(),
                facts: &facts,
            }
            .read(&[
                Rim {
                    edges: [Some(leaving(1, first.0, first.1)), None],
                },
                Rim {
                    edges: [None, Some(leaving(2, last.0, last.1))],
                },
            ])
        }
        let rims = [(from, lengths[0]), (to, lengths[1])];
        let (one, boxed) = (at::<f64>(q, rims, arm), at::<Interval>(q, rims, arm));
        assert_eq!(one, boxed, "{q:?} over {rims:?} at {arm}");
        one
    }

    /// The sector from the angle `from` to `to`, `sized` metres its arm,
    /// between the plane `z = 0` and a second face past it by `q`; its rims
    /// the creases `1` and `2` where `creases` gives them, else an edge of
    /// one face, the last `long` metres.
    fn sector<T: geom::StoresFoot>(
        q: [f64; 3],
        rims: (f64, f64),
        sized: (f64, f64),
        creases: [Option<CreaseRead>; 2],
    ) -> Read {
        sector_of::<T>([FaceBend::Plane, bend(q)], rims, sized, creases)
    }

    /// [`sector`] between two faces that bend by `bends`.
    fn sector_of<T: geom::StoresFoot>(
        bends: [FaceBend<T>; 2],
        (from, to): (f64, f64),
        (sized, long): (f64, f64),
        creases: [Option<CreaseRead>; 2],
    ) -> Read {
        let body = crate::Body::<T>::new();
        let mut facts = Tier3Facts::<T>::default();
        for (k, crease) in (1..).zip(creases) {
            let Some((convexity, order)) = crease else {
                continue;
            };
            facts.keep_wedge(edge(k), crease_read((convexity, order)));
        }
        let (first, last) = (leaving(1, from, sized), leaving(2, to, long));
        let rims = [
            Rim {
                edges: [Some(first), creases[0].map(|_| first)],
            },
            Rim {
                edges: [creases[1].map(|_| last), Some(last)],
            },
        ];
        Sector {
            body: &body,
            bends,
            normal: Vec3::unit_z(),
            arm: lever(sized),
            band: band(),
            facts: &facts,
        }
        .read(&rims)
    }

    /// [`sector`] at both scalars, which answer alike.
    fn read_between(
        q: [f64; 3],
        rims: (f64, f64),
        sized: (f64, f64),
        creases: [Option<CreaseRead>; 2],
    ) -> Read {
        let at = sector::<f64>(q, rims, sized, creases);
        let boxed = sector::<Interval>(q, rims, sized, creases);
        assert_eq!(at, boxed, "{q:?} over {rims:?}, {sized:?} m, {creases:?}");
        at
    }

    /// The same with its last rim open and every edge `sized` metres.
    fn read(q: [f64; 3], rims: (f64, f64), sized: f64, crease: Option<CreaseRead>) -> Read {
        read_between(q, rims, (sized, sized), [crease, None])
    }

    const CLOSED: Option<bool> = Some(true);

    /// A curvature whose sagitta over a metre is `margin`.
    fn curving(margin: f64) -> f64 {
        2.0 * margin
    }

    /// **A form of one sign over the sector is kept on its side**, at every
    /// width of sector: definite forms of each sign, one zero along a
    /// direction outside the sector, and one negative there. Red if a
    /// wedge's middle, or a ray a wide sector is cut at, is read as another
    /// direction's.
    #[test]
    fn a_form_of_one_sign_over_the_sector_is_kept() {
        let apart = [SectorRim::Decided; 2];
        for to in [0.3, 1.2, PI / 2.0, 2.0, 3.1, PI, 4.0, 5.5] {
            for (q, side) in [
                ([1.0, 0.0, 1.0], Sign::Positive),
                ([1.0, 0.0, 0.5], Sign::Positive),
                ([-1.0, 0.0, -0.5], Sign::Negative),
            ] {
                assert_eq!(read(q, (0.0, to), 1.0, None), Ok(Ok((side, apart))), "{to}");
            }
        }
        // `x² − y²`: zero at `±π/4`.
        for rims in [(-0.6, 0.6), (-0.6, 0.0)] {
            assert_eq!(
                read([1.0, 0.0, -1.0], rims, 1.0, None),
                Ok(Ok((Sign::Positive, apart))),
                "{rims:?}"
            );
        }
    }

    /// **A sign that changes inside the sector is a crossing**: a rim of
    /// each sign; both rims positive and the middle negative, cut to one
    /// wedge or several. An open rim against a crease's class is none. Red
    /// if the middle is not read, or a ray inside the sector.
    #[test]
    fn a_sign_that_changes_inside_the_sector_is_refused_as_a_crossing() {
        let cross = Err(TiedFacesRefused::Cross);
        assert_eq!(read([1.0, 0.0, -1.0], (0.0, 1.2), 1.0, None), cross);
        // `x² + y² − 4xy`: positive on both axes, `−1` between them.
        assert_eq!(read([1.0, -2.0, 1.0], (0.0, PI / 2.0), 1.0, None), cross);
        // `x² − y²`, negative about `π/2` alone.
        assert_eq!(read([1.0, 0.0, -1.0], (0.0, PI), 1.0, None), cross);
        // Against a crease's class alone, no curvature changes sign.
        let concave = Some((Convexity::Concave, CLOSED));
        assert_eq!(
            read([0.0, -1.0, 0.0], (0.0, 0.7), 1.0, concave),
            Ok(Err(NoSide::CreaseDisagrees))
        );
    }

    /// **A mixed value against the rims is no crossing until the form's
    /// least is** ([`crate::bound_side::WedgeForm::least`]): over a quarter
    /// turn `x² + y² + 2m·xy` keeps its sign for `m` down to `−1`, where it
    /// is zero along the middle. At a mixed value short of it the pair is
    /// kept; past it, by more than the band, refused as a crossing; within
    /// the band of it, no fact and no refusal but the Zero its own middle
    /// reads. Red if the mixed value alone refuses, or its least is not
    /// read.
    #[test]
    fn a_mixed_value_against_the_rims_is_read_at_the_forms_least() {
        let quarter = (0.0, PI / 2.0);
        let at = |m: f64| read([1.0, m, 1.0], quarter, 1.0, None);
        let kept = Ok(Ok((Sign::Positive, [SectorRim::Decided; 2])));
        for m in [-0.1, -0.5, -0.9] {
            assert_eq!(at(m), kept, "{m}");
        }
        // The least is `1 + m` along the unit middle.
        let past = curving(2.0 * band().escalate());
        assert_eq!(at(-1.0 + past), kept);
        assert_eq!(at(-1.0 - past), Err(TiedFacesRefused::Cross));
        let within = curving(0.5 * (band().zero() + band().escalate()));
        assert_eq!(at(-1.0 + within), UNREAD, "in band");
        assert_eq!(at(-1.0), Err(TiedFacesRefused::Narrow), "zero between");
        // Rims just past the band, the mixed value in band against them: what
        // is left between is in band.
        let escalate = band().escalate();
        let (rim, mixed) = (curving(1.05 * escalate), curving(0.9 * escalate));
        assert_eq!(read([rim, -mixed, rim], quarter, 1.0, None), UNREAD);
    }

    /// **A curvature in band keeps nothing and refuses nothing**; one the
    /// band reads Zero is refused where no crease gives a side. A decided
    /// one is kept, and which it is turns on the edges' length. Red if an
    /// in-band curvature is rounded, or read over another arm.
    #[test]
    fn a_curvature_in_band_keeps_no_fact_and_a_zero_one_is_refused() {
        let over = |margin: f64, sized: f64| {
            let k = curving(margin) / (sized * sized);
            read([k, 0.0, k], (0.0, 1.0), sized, None)
        };
        let kept = Ok(Ok((Sign::Positive, [SectorRim::Decided; 2])));
        for sized in [1.0, 0.1] {
            let (zero, escalate) = (band().zero(), band().escalate());
            assert_eq!(over(2.0 * escalate, sized), kept);
            assert_eq!(over(0.5 * (zero + escalate), sized), UNREAD);
            assert_eq!(over(0.5 * zero, sized), Err(TiedFacesRefused::Narrow));
        }
    }

    /// **A contact of third order or higher is refused**: the relative
    /// curvature vanishes on the whole sector, so the open rim reads Zero,
    /// beside a crease that closes or with none. Red if a crease is let
    /// stand for the open rim.
    #[test]
    fn a_contact_of_third_order_is_refused() {
        let flat = [0.0; 3];
        let rims = (0.0, 1.0);
        assert_eq!(read(flat, rims, 1.0, None), Err(TiedFacesRefused::Narrow));
        let crease = Some((Convexity::Convex, CLOSED));
        assert_eq!(read(flat, rims, 1.0, crease), Err(TiedFacesRefused::Narrow));
    }

    /// **A crease along a curve the two faces cross in without a slope at the
    /// vertex, with the curvature decided against its class, keeps no side.**
    /// The torus `R = 2`, `r = 1` about `y` and the cylinder of radius `2`
    /// about the line through `(0, 0, 1)` along `(1, 1, 0)`, tangent at
    /// `V = (0, 0, 3)`. Their relative curvature is zero along `(3, −1, 0)`
    /// and `−5/6` across it, so they cross in two curves through `V`,
    /// tangent to that direction and `±0.077t²` off it, and along either the
    /// faces' sine is of second order. The torus is in front of the cylinder
    /// between the two curves, and behind it outside them.
    ///
    /// With an edge on one curve: the sector on its outer side is of one
    /// side, the class's, and is kept. The sector on the other side holds the
    /// second curve inside, where the faces cross, and the class there is the
    /// other. Red if the class is taken for the side with the curvature
    /// decided against it.
    ///
    /// The two faces are stated and no body: every operation on the two whole
    /// solids so placed refuses at the torus's equator (`CurvedPierce…`).
    #[test]
    fn a_crease_with_no_slope_at_the_vertex_against_the_curvature_keeps_no_side() {
        let tol = geom_core::Tol::witness();
        let along = Vec3::new(3.0, -1.0, 0.0).normalize();
        let across = Vec3::new(1.0, 3.0, 0.0).normalize();
        // How far the torus stands in front of the cylinder over the point
        // `s` across and `t` along.
        let front = |t: f64, s: f64| {
            let p = along * t + across * s;
            let w = (p.y - p.x) / 2.0_f64.sqrt();
            let ring = 2.0 + (1.0 - p.y * p.y).sqrt();
            (ring * ring - p.x * p.x).sqrt() - (1.0 + (4.0 - w * w).sqrt())
        };
        // The edge is the curve at `s > 0`, the second curve the one at
        // `s < 0`: past it the torus is behind again, inside the sector.
        for t in [0.1, 0.4] {
            let t2 = t * t;
            assert!(front(t, 0.08 * t2) < 0.0 && front(t, 0.076 * t2) > 0.0);
            assert!(front(t, -0.076 * t2) > 0.0 && front(t, -0.08 * t2) < 0.0);
        }
        let vertex = Point3::new(0.0, 0.0, 3.0);
        let bends = [
            geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 1.0, 0.0).normalize(),
                    Vec3::unit_z(),
                ),
                radius: geom::Radius::fixture(2.0, tol),
            },
            geom::Surface::Torus {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_z()),
                ring: geom::RingTorus::fixture(2.0, 1.0, tol),
            },
        ]
        .map(|s| FaceBend::at(&s, geom_brep::FaceSense::ALONG, vertex));
        let edge_at = (-1.0_f64 / 3.0).atan();
        let read = |rims, creases| sector_of::<f64>(bends, rims, (1.0, 1.0), creases);
        let outer = read(
            (edge_at, edge_at + 0.7),
            [Some((Convexity::Convex, CLOSED)), None],
        );
        let rims = [SectorRim::Crease(edge(1)), SectorRim::Decided];
        assert_eq!(outer, Ok(Ok((Sign::Negative, rims))));
        let inner = read(
            (edge_at - 0.7, edge_at),
            [None, Some((Convexity::Concave, CLOSED))],
        );
        assert_eq!(inner, Ok(Err(NoSide::CreaseDisagrees)));
    }

    /// **A crease that closes at the vertex gives the side beside it**: a
    /// convex one behind the first face, a concave one in front, whatever
    /// the form's mixed value reads, with the open rim decided on that
    /// side. A crease whose ends were not read, and one read apart up to the
    /// vertex, give none. Red if an unread end is taken for a closing one, or
    /// the convexities are taken for each other.
    #[test]
    fn a_crease_gives_the_side_only_where_it_closes() {
        // `±2xy`: zero along the crease, of one sign to `π/2`.
        for (convexity, m, side) in [
            (Convexity::Convex, -1.0, Sign::Negative),
            (Convexity::Concave, 1.0, Sign::Positive),
        ] {
            let q = [0.0, m, 0.0];
            let at = |closes| read(q, (0.0, 0.7), 1.0, Some((convexity, closes)));
            let rims = [SectorRim::Crease(edge(1)), SectorRim::Decided];
            assert_eq!(at(CLOSED), Ok(Ok((side, rims))));
            for closes in [None, Some(false)] {
                assert_eq!(at(closes), UNREAD, "{closes:?}");
            }
        }
    }

    /// **An edge check 4 told no turn of gives no side beside it**
    /// ([`crate::EdgeClass::Open`]): the sector of the row above, its shared
    /// rim such an edge. Red if a rim both faces share is a side whatever its
    /// class.
    #[test]
    fn a_shared_rim_of_no_told_turn_gives_no_side() {
        let (body, mut facts) = (crate::Body::<f64>::new(), Tier3Facts::<f64>::default());
        facts.keep_open(edge(1));
        for m in [-1.0, 1.0] {
            let (first, last) = (leaving(1, 0.0, 1.0), leaving(2, 0.7, 1.0));
            let read = Sector {
                body: &body,
                bends: [FaceBend::Plane, bend([0.0, m, 0.0])],
                normal: Vec3::unit_z(),
                arm: lever(1.0),
                band: band(),
                facts: &facts,
            }
            .read(&[
                Rim {
                    edges: [Some(first), Some(first)],
                },
                Rim {
                    edges: [None, Some(last)],
                },
            ]);
            assert_eq!(read, UNREAD, "{m}");
        }
    }

    /// **Between two creases** ([`super::one_side`]): of one class, kept on
    /// its side, a quarter turn apart as a lens's always are among them; of
    /// two, two readings of check 4's that disagree, so no fact and no
    /// crossing shown. Red if two classes are read as a crossing, or a rim's
    /// own zero as one inside the sector.
    #[test]
    fn between_two_creases_the_side_is_theirs() {
        let (concave, convex) = (
            Some((Convexity::Concave, CLOSED)),
            Some((Convexity::Convex, CLOSED)),
        );
        let rims = [SectorRim::Crease(edge(1)), SectorRim::Crease(edge(2))];
        for to in [0.7, PI / 2.0, 2.5_f64] {
            // Zero along both rims, `sign` between them.
            let at = |sign: f64, creases| {
                let q = [0.0, sign * to.sin(), -sign * 2.0 * to.cos()];
                read_between(q, (0.0, to), (1.0, 1.0), creases)
            };
            assert_eq!(at(1.0, [concave; 2]), Ok(Ok((Sign::Positive, rims))));
            assert_eq!(at(-1.0, [convex; 2]), Ok(Ok((Sign::Negative, rims))));
            let disagree = Ok(Err(NoSide::CreaseDisagrees));
            assert_eq!(at(1.0, [concave, convex]), disagree, "{to}");
        }
    }

    /// **A direction inside the sector the two read Zero along beside a
    /// crease keeps no fact**: a sector past half a turn holds the crease's
    /// own direction turned round, where the form is zero too. Red if that
    /// Zero is taken for an open rim's.
    #[test]
    fn a_zero_inside_the_sector_beside_a_crease_keeps_no_fact() {
        let concave = Some((Convexity::Concave, CLOSED));
        // `y²`: zero along the crease alone, and its opposite.
        let q = [0.0, 0.0, 1.0];
        let kept = [SectorRim::Crease(edge(1)), SectorRim::Decided];
        assert_eq!(
            read(q, (0.0, 2.0), 1.0, concave),
            Ok(Ok((Sign::Positive, kept)))
        );
        assert_eq!(read(q, (0.0, 4.0), 1.0, concave), UNREAD);
    }

    /// **An open rim's Zero is over its own edge as trimmed**, not over the
    /// least of the corners': a sagitta within the band over the shorter and
    /// past it over the rim's own is neither, and keeps no fact. Red if the
    /// rim's own edge is not asked.
    #[test]
    fn an_open_rims_zero_is_read_over_its_own_edge() {
        let to = 0.7_f64;
        let concave = Some((Convexity::Concave, CLOSED));
        let m = curving(0.5 * band().zero()) / (2.0 * to.cos() * to.sin());
        let over = |long| read_between([0.0, m, 0.0], (0.0, to), (1.0, long), [concave, None]);
        assert_eq!(over(1.0), Err(TiedFacesRefused::Narrow));
        assert_eq!(over(10.0), UNREAD);
    }

    /// **An open rim beside a crease that closes, read Zero over its edge, is
    /// refused**: the crease gives the side beside itself and does not answer
    /// for the rim. Decided on the crease's side, the pair is kept; in band,
    /// nothing is kept, nor decided the other way. Red if the crease
    /// stands in for a rim that reads Zero, or an in-band rim is refused.
    #[test]
    fn an_open_rim_that_reads_zero_beside_a_crease_is_refused() {
        let to = 0.7_f64;
        let over = |margin: f64| {
            // `2m·xy` along the rim, over a metre.
            let m = curving(margin) / (2.0 * to.cos() * to.sin());
            read(
                [0.0, m, 0.0],
                (0.0, to),
                1.0,
                Some((Convexity::Concave, CLOSED)),
            )
        };
        let rims = [SectorRim::Crease(edge(1)), SectorRim::Decided];
        let (zero, escalate) = (band().zero(), band().escalate());
        assert_eq!(over(2.0 * escalate), Ok(Ok((Sign::Positive, rims))));
        for within in [0.5, -0.5] {
            assert_eq!(
                over(within * zero),
                Err(TiedFacesRefused::Narrow),
                "{within}"
            );
        }
        for sign in [1.0, -1.0] {
            assert_eq!(over(sign * 0.5 * (zero + escalate)), UNREAD, "{sign}");
        }
        assert_eq!(
            over(-2.0 * escalate),
            Ok(Err(NoSide::CreaseDisagrees)),
            "decided the other way"
        );
    }

    /// **A pair that shares two sectors is tied over both or keeps nothing**,
    /// and one found wrong is refused whatever the other says. Red if a
    /// sector that did not answer is passed over, or hides one that crosses.
    #[test]
    fn a_pair_is_tied_over_every_sector_it_shares_or_keeps_nothing() {
        let kept: Sided = (Sign::Positive, [SectorRim::Decided; 2]);
        let cross = TiedFacesRefused::Cross;
        for (reads, want) in [
            (vec![Ok(Ok(kept)), Ok(Ok(kept))], Ok(Ok(vec![kept, kept]))),
            (vec![Ok(Ok(kept)), UNREAD], Ok(Err(NoSide::SideUndecided))),
            (vec![UNREAD, Err(cross)], Err(vec![cross])),
            (vec![Err(cross), Ok(Ok(kept))], Err(vec![cross])),
        ] {
            assert_eq!(over_every_sector(reads.clone()), want, "{reads:?}");
        }
    }

    /// **A Zero inside a sector refuses only where it holds over the rims'
    /// own length**: the arm is the least of the two corners' edges, one of
    /// which may bound no part of the sector. Two forms that bend 100 and 10
    /// per metre along their rims and 0.1 between, over rims a metre long and
    /// an arm at which 0.1 reads Zero, keep no fact; with the rims that short
    /// too, they are refused. Red if the arm alone is asked, or the rims'
    /// Zero is taken for the inside's.
    #[test]
    fn a_zero_inside_refuses_only_over_the_rims_own_length() {
        // The arm: 0.1/m reads half the band's zero over it.
        let arm = (band().zero() / 0.1_f64).sqrt();
        // Over a quarter turn, `b₀b₂ − b₁²` made 0.1 at the turning point.
        let (b0, b2) = (100.0_f64, 10.0_f64);
        let b1 = {
            let at = |b1: f64| {
                let (x, y) = (b2 - b1, b0 - b1);
                (b0 * x * x + 2.0 * b1 * x * y + b2 * y * y) / (x * x + y * y)
            };
            let (mut lo, mut hi) = (-(b0 * b2).sqrt(), 0.0);
            for _ in 0..200 {
                let mid = 0.5 * (lo + hi);
                if at(mid) < 0.1 { lo = mid } else { hi = mid }
            }
            hi
        };
        let over = |rims: f64| sectors_read([b0, b1, b2], (0.0, PI / 2.0), arm, [rims; 2]);
        assert_eq!(over(1.0), UNREAD, "they part by 5 cm at a metre");
        assert_eq!(over(arm), Err(TiedFacesRefused::Narrow));
    }

    /// **A form of one sign is no crossing whichever rim is read first**:
    /// `z·x² − 2m·xy + y²`, its first rim Zero and its mixed value decided
    /// against its other, of one sign for `m² < z` and turning within the
    /// band otherwise; and `sin²(θ − d)` lifted off zero, near a rim. Neither
    /// is decided of two signs, so neither is a crossing, and both orders of
    /// the rims answer alike. A dip decided past the band is one, either way
    /// round. Red if a mixed value stands for a side beside a rim that read
    /// Zero.
    #[test]
    fn a_form_not_decided_of_two_signs_is_no_crossing_either_way_round() {
        let quarter = (0.0, PI / 2.0);
        let both = |[a, b, c]: [f64; 3]| {
            let (one, other) = (
                read([a, b, c], quarter, 1.0, None),
                read([c, b, a], quarter, 1.0, None),
            );
            assert_eq!(one, other, "[{a:e}, {b:e}, {c:e}] and its mirror image");
            one
        };
        let zero = curving(0.5 * band().zero());
        for m in [0.5 * zero.sqrt(), 0.99 * zero.sqrt()] {
            assert_ne!(both([zero, -m, 1.0]), Err(TiedFacesRefused::Cross), "{m:e}");
        }
        for lift in [0.0, zero] {
            for d in [0.1 * zero.sqrt(), 0.9 * zero.sqrt()] {
                let (s, c) = d.sin_cos();
                let q = [s * s + lift, -s * c, c * c + lift];
                assert_ne!(both(q), Err(TiedFacesRefused::Cross), "{d:e} up {lift:e}");
            }
        }
        // Dips by `m²` below zero beside a rim that reads Zero.
        let m = curving(3.0 * band().escalate()).sqrt();
        assert_eq!(both([zero, -m, 1.0]), Err(TiedFacesRefused::Cross));
    }

    /// **A curvature decided against a crease's class shows no crossing; two
    /// decided against each other do.** Beside a crease classed positive: the
    /// wedge and the rim both decided negative are one curvature's sign
    /// against a class to within ε, and no side is kept, with that reason; the
    /// wedge decided negative and the rim positive is a form that changes
    /// sign, a crossing. Undecided, the wedge is not against it. Red if the
    /// wedge beside a crease goes unasked, or a class counts as a curvature.
    #[test]
    fn a_curvature_decided_against_the_crease_keeps_no_fact() {
        let concave = Some((Convexity::Concave, CLOSED));
        let to = 0.7_f64;
        // Zero along the crease, 1/m along the rim, `b₁` between.
        let at = |b1: f64| {
            let (s, c) = to.sin_cos();
            // `u₀ = x̂`, `u₁ = (c, s)`: `q(u₀, u₁) = b·s`, `q(u₁) = 1`.
            let b = b1 / s;
            read(
                [0.0, b, (1.0 - 2.0 * b * c * s) / (s * s)],
                (0.0, to),
                1.0,
                concave,
            )
        };
        let kept = Ok(Ok((
            Sign::Positive,
            [SectorRim::Crease(edge(1)), SectorRim::Decided],
        )));
        let past = curving(4.0 * band().escalate());
        assert_eq!(at(past), kept);
        assert_eq!(at(-past), Err(TiedFacesRefused::Cross));
        let against = read([0.0, -1.0, -1.0], (0.0, to), 1.0, concave);
        assert_eq!(against, Ok(Err(NoSide::CreaseDisagrees)));
        let within = curving(band().zero());
        assert_eq!(at(-within), kept, "not decided against it");
    }

    /// **Two faces are tangent only where their normals' sine reads Zero over
    /// the corners' edges, from below and from above** ([`super::tangent`]),
    /// alike or opposed: at an angle decided, in band, or Zero over the arm
    /// and past it over the reach, they are no pair of this kind. Red if the
    /// angle goes unasked, or the extent from above.
    #[test]
    fn two_faces_are_tangent_only_where_the_sine_is_zero_over_the_whole_extent() {
        fn at<T: Decide>(
            angle: f64,
            opposed: bool,
            reach: f64,
        ) -> super::Answer<Option<super::Normals>> {
            let way = if opposed { -1.0 } else { 1.0 };
            let n = Vec3::new(angle.sin(), 0.0, way * angle.cos()).map(T::from_f64);
            super::tangent([Vec3::unit_z(), n], [lever(1.0), lever(reach)], band())
        }
        use super::{Blank, Normals};
        let (zero, escalate) = (band().zero(), band().escalate());
        for (angle, reach, tangent) in [
            (0.0, 1.0, Ok(true)),
            (0.5 * zero, 1.0, Ok(true)),
            (0.5 * (zero + escalate), 1.0, Err(Blank)),
            (2.0 * escalate, 1.0, Ok(false)),
            (0.3, 1.0, Ok(false)),
            (0.5 * zero, 100.0, Err(Blank)),
        ] {
            for (opposed, normals) in [(false, Normals::Alike), (true, Normals::Opposed)] {
                let want = tangent.map(|tangent| tangent.then_some(normals));
                assert_eq!(at::<f64>(angle, opposed, reach), want, "{angle:e}, {reach}");
                assert_eq!(
                    at::<Interval>(angle, opposed, reach),
                    want,
                    "{angle:e}, {reach}"
                );
            }
        }
    }

    /// **A rim two edges leave along runs as far as the longer of them**: one
    /// that reads Zero over the shorter and not over the longer keeps no
    /// fact. Red if the shorter stands for both.
    #[test]
    fn a_rim_of_two_edges_runs_as_far_as_the_longer() {
        fn at<T: geom::StoresFoot>(long: f64) -> Read {
            let (body, mut facts) = (crate::Body::<T>::new(), Tier3Facts::<T>::default());
            facts.keep_wedge(edge(1), crease_read((Convexity::Concave, CLOSED)));
            let to = 0.7_f64;
            let m = curving(0.5 * band().zero()) / (2.0 * to.cos() * to.sin());
            let (first, short) = (leaving(1, 0.0, 1.0), leaving(2, to, 1.0));
            let rims = [
                Rim {
                    edges: [Some(first), Some(first)],
                },
                Rim {
                    edges: [Some(short), Some(leaving(3, to, long))],
                },
            ];
            Sector {
                body: &body,
                bends: [FaceBend::Plane, bend([0.0, m, 0.0])],
                normal: Vec3::unit_z(),
                arm: lever(1.0),
                band: band(),
                facts: &facts,
            }
            .read(&rims)
        }
        for (long, want) in [(1.0, Err(TiedFacesRefused::Narrow)), (10.0, UNREAD)] {
            assert_eq!(at::<f64>(long), want, "{long} m");
            assert_eq!(at::<Interval>(long), want, "{long} m, interval");
        }
    }

    /// **Two corners are read to share no sector only where both extents are
    /// decided**: the quarter turn and the three quarters left, or two half
    /// turns, and at an angle just decided; two that touch along a ray, of
    /// one edge or of two. An angle in band, and a corner of no turn or a
    /// whole one, are no corner read; and a corner against itself shares one.
    /// Red if an undecided extent is read.
    #[test]
    fn two_corners_share_no_sector_only_where_both_are_decided() {
        fn at<T: Decide>([e, f]: [f64; 2], other: [(u64, f64); 2]) -> super::Answer<bool> {
            let m = Vec3::unit_z();
            let a = Corner::<T>::of(leaving(1, e, 1.0), leaving(2, f, 1.0), m, band())?;
            let [from, to] = other.map(|(k, angle)| leaving(k, angle, 1.0));
            let b = Corner::<T>::of(from, to, m, band())?;
            Ok(shared_sectors(&a, &b, m, band())?.is_empty())
        }
        let apart = Ok(true);
        let (zero, escalate) = (band().zero(), band().escalate());
        for (a, b, want) in [
            ([0.0, PI / 2.0], [(2, PI / 2.0), (1, 0.0)], apart),
            ([0.0, 4.0], [(2, 4.0), (1, 0.0)], apart),
            ([0.0, PI], [(2, PI), (1, 0.0)], apart),
            (
                [0.0, 2.0 * escalate],
                [(2, 2.0 * escalate), (1, 0.0)],
                apart,
            ),
            ([0.0, 0.0], [(2, 0.0), (1, 0.0)], Err(super::Blank)),
            (
                [0.0, 0.5 * (zero + escalate)],
                [(2, 0.5 * (zero + escalate)), (1, 0.0)],
                Err(super::Blank),
            ),
            ([0.0, 1.0], [(3, 1.0), (4, 2.0)], apart),
            ([0.0, 1.0], [(2, 1.0), (4, 2.0)], apart),
            ([0.0, 1.0], [(1, 0.0), (2, 1.0)], Ok(false)),
        ] {
            assert_eq!(at::<f64>(a, b), want, "{a:?} {b:?}");
            assert_eq!(at::<Interval>(a, b), want, "{a:?} {b:?}, interval");
        }
    }

    /// **The sectors two corners share**, by the edges on their rims: one
    /// inside the other, one rim shared or both, overlapping past one rim,
    /// past both (two sectors), and none where they stand apart, back to
    /// back or along one ray alone. Red if a corner past a straight angle is
    /// read as the turn it leaves, or a sector of no width is one.
    #[test]
    fn the_sectors_two_corners_share() {
        fn at<T: Decide>(a: [f64; 2], b: [f64; 2]) -> super::Answer<Vec<[Vec<u64>; 2]>> {
            let m = Vec3::unit_z();
            let corner = |k: u64, [from, to]: [f64; 2]| {
                Corner::<T>::of(leaving(k, from, 1.0), leaving(k + 1, to, 1.0), m, band())
            };
            let shared = shared_sectors(&corner(1, a)?, &corner(3, b)?, m, band())?;
            let keys = |rim: &Rim<T>| -> Vec<u64> {
                let named = |l: &Leaving<T>| (1..5).find(|&k| edge(k) == l.edge);
                rim.edges.iter().flatten().filter_map(named).collect()
            };
            Ok(shared.iter().map(|s| [keys(&s[0]), keys(&s[1])]).collect())
        }
        let one = |x: &[u64], y: &[u64]| vec![[x.to_vec(), y.to_vec()]];
        for (a, b, want) in [
            ([0.0, 2.0], [0.5, 1.0], one(&[3], &[4])),
            ([0.5, 1.0], [0.0, 2.0], one(&[1], &[2])),
            ([0.0, 2.0], [0.0, 1.0], one(&[1, 3], &[4])),
            ([0.0, 2.0], [0.0, 2.0], one(&[1, 3], &[2, 4])),
            ([0.0, 1.0], [0.5, 2.0], one(&[3], &[2])),
            ([0.0, 4.0], [0.5, 1.0], one(&[3], &[4])),
            ([0.0, 4.0], [3.5, 5.0], one(&[3], &[2])),
            (
                [0.0, 4.0],
                [3.5, 1.0],
                vec![[vec![1], vec![4]], [vec![3], vec![2]]],
            ),
            ([0.0, 1.0], [2.0, 3.0], Vec::new()),
            ([0.0, 1.0], [1.0, 2.0], Vec::new()),
            ([0.0, 4.0], [4.0, 0.0], Vec::new()),
            ([0.0, PI], [0.5, 1.0], one(&[3], &[4])),
            ([0.0, PI], [4.0, 5.0], Vec::new()),
        ] {
            assert_eq!(at::<f64>(a, b), Ok(want.clone()), "{a:?} {b:?}");
            assert_eq!(at::<Interval>(a, b), Ok(want), "{a:?} {b:?}, interval");
        }
    }
}
