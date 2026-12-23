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
//! **An open rim beside a crease that closes may read Zero.** Its sagitta is
//! then within the band over the rim's edge as trimmed, its extent read from
//! above, so the most the wrong side could reach along it is within ε. The
//! crease gives the side, and the fact says that the rim read Zero
//! ([`crate::SectorRim::Zero`]).
//!
//! **Two corners between the same two edges that share no sector** are kept as
//! that ([`crate::CornersApart`]): one is the rest of the turn the other
//! leaves, so the faces leave the vertex along no common direction but the
//! edges', and a crease is read along each. A reader told so by nothing would
//! take the pair for one no reading answered.
//!
//! **What refuses** ([`TiedFacesRefused`]) is only what was read and found
//! wrong: a relative curvature decided of two signs in one sector (the faces
//! cross), and one decided Zero with no crease to give the side (they stand
//! within the band of each other).
//!
//! **What is not answered keeps no fact and refuses nothing**; the embedding
//! question, finding none, refuses there and names the vertex:
//! - a reading in band, of the tangency, of a ray's place or of a curvature;
//! - a shared crease that closes at order two, that check 4 read apart up to
//!   the vertex, or whose ends it did not read;
//! - a shared edge that is a cusp or a seam, whose class is the side
//!   ([`crate::EdgeClass`]);
//! - a direction inside the sector the two read Zero along beside a crease,
//!   which gives the side beside itself and not past that direction;
//! - two edges on one carrier that are not one shared edge, at a rim: a
//!   coincidence, handed on by [`crate::tied_vertex`];
//! - a face with no certified bend or normal at the vertex: a spline's, or
//!   one at an apex.
//!
//! **What is no pair here**: two planes, and two faces on one surface, which
//! lie on each other where they overlap and are a coincidence's to read; and
//! corners that meet along one ray alone, tied there by
//! [`crate::tied_vertex::tied`], whose sector has no width.

use geom_core::{Band, Decide, Margin, Sign, Vec3};

use crate::body::Body;
use crate::bound_side::{FaceBend, WedgeForm};
use crate::entity::{FaceKey, HalfEdgeKey, VertexKey};
use crate::rest_facts::{CornersApart, SectorRim, TiedFaces, Tier3Facts};
use crate::tied_vertex::{Leaving, leaving, tied};

/// Why tier 3 refused two faces tangent at a vertex
/// ([`crate::ValidationError::TiedFacesUnparted`]).
///
/// **Not carried to the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py` names this rung; the disposition table
/// cites this paragraph), as [`crate::TieRefused`] is not. The falsifier is
/// a Python caller who must tell the two apart: one is a defect report, the
/// other two faces to move apart, and today that caller reads which one out
/// of the sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TiedFacesRefused {
    /// The second stands on both sides of the first in the sector they share:
    /// their relative curvature is decided of two signs there.
    Cross,
    /// The two stand within the band of each other along a direction they
    /// share, over its edge or the sector's arm, with no shared crease there
    /// to say which side the second is on.
    Narrow,
}

/// What a sector two corners share came to, or that they share none.
enum Read<T: geom_core::Real> {
    Kept(TiedFaces<T>),
    Apart(CornersApart),
    Refused(TiedFacesRefused),
}

/// **A reading that did not answer**: in band, or of nothing this module
/// reads. Every reading propagates it, and it ends in one of two places,
/// each keeping no fact and refusing nothing: a sector's own readings in
/// [`one_side`], where one decided crossing outweighs it, and all before
/// them in [`tied_faces_errors`].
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
    Ok(match sign("tied_faces_turn", across, band)? {
        Sign::Positive => Turn::Less,
        Sign::Negative => Turn::More,
        // Not one ray, so opposed.
        Sign::Zero => Turn::Half,
    })
}

/// `margin`'s sign.
fn sign<T: Decide>(name: &'static str, margin: Margin<T>, band: Band) -> Answer<Sign> {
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

/// **The two edges two corners both lie between**, `None` where either has
/// one of its own. A [`Corner`]'s turn is decided, neither none nor whole, so
/// two such corners sharing no sector are one the rest of the other's turn;
/// two that meet along a third edge's ray are not of this kind.
fn same_two_edges<T: geom_core::Real>(a: &Corner<T>, b: &Corner<T>) -> Option<[crate::EdgeKey; 2]> {
    let [x, y] = a.rays.map(|l| l.edge);
    let other = b.rays.map(|l| l.edge);
    (other == [x, y] || other == [y, x]).then_some([x, y])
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

/// **The one side over a sector's wedges**, or why there is none: the rims
/// and the middles as they were read.
fn one_side(reads: &[Answer<RimRead>]) -> Result<Option<Sign>, TiedFacesRefused> {
    let mut side: Option<Sign> = None;
    let (mut creased, mut zero, mut inside) = (false, false, false);
    for read in reads {
        let Ok(read) = *read else {
            return Ok(None);
        };
        let given = match read {
            RimRead::Crease(_, given) => {
                creased = true;
                given
            }
            RimRead::Open(Sign::Zero) => {
                zero = true;
                continue;
            }
            RimRead::Inner(Sign::Zero) => {
                inside = true;
                continue;
            }
            RimRead::Open(given) | RimRead::Inner(given) => given,
        };
        match side {
            None => side = Some(given),
            Some(side) if side == given => {}
            // Two creases closing with opposite sides are two readings of
            // check 4's that disagree, each to within ε: no crossing is shown.
            Some(_) if matches!(read, RimRead::Crease(..)) && !decided(reads) => return Ok(None),
            Some(_) => return Err(TiedFacesRefused::Cross),
        }
    }
    match (zero || inside, creased) {
        (true, false) => Err(TiedFacesRefused::Narrow),
        // A crease gives the side beside it, not past a direction the two
        // read Zero along.
        (true, true) if inside => Ok(None),
        _ => Ok(side),
    }
}

/// Whether some reading of a sector is a curvature decided off zero.
fn decided(reads: &[Answer<RimRead>]) -> bool {
    reads.iter().flatten().any(|r| {
        matches!(
            r,
            RimRead::Open(Sign::Positive | Sign::Negative)
                | RimRead::Inner(Sign::Positive | Sign::Negative)
        )
    })
}

/// **Every pair of faces tangent at every vertex**, each corner pair once:
/// kept, refused, or left with no fact (module docs). Read after check 4,
/// whose classes and closings it takes.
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
                for read in tied_faces(body, vertex, a, b, band, facts).unwrap_or_default() {
                    match read {
                        Read::Kept(tie) => facts.keep_tied_faces(vertex, tie),
                        Read::Apart(pair) => facts.keep_corners_apart(vertex, pair),
                        Read::Refused(cause) => {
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

/// One corner pair at `vertex`, a reading per sector the two share;
/// [`Blank`] for no pair of this kind, and where a reading did not answer.
fn tied_faces<T: geom::StoresFoot>(
    body: &Body<T>,
    vertex: VertexKey,
    (fa, a_out, a_back): (FaceKey, HalfEdgeKey, HalfEdgeKey),
    (fb, b_out, b_back): (FaceKey, HalfEdgeKey, HalfEdgeKey),
    band: Band,
    facts: &Tier3Facts<T>,
) -> Answer<Vec<Read<T>>> {
    let get = |f| body.get_face(f).ok_or(Blank);
    let (ra, rb) = (get(fa)?, get(fb)?);
    if ra.surface == rb.surface {
        return Err(Blank);
    }
    let surface = |key| body.get_surface(key).map_err(|_| Blank);
    let (sa, sb) = (surface(ra.surface)?, surface(rb.surface)?);
    let plane = |s: &geom::Surface<T>| s.kind() == geom::SurfaceKind::Plane;
    if plane(sa) && plane(sb) {
        return Err(Blank);
    }
    let sides = [a_out, a_back, b_out, b_back].map(|he| leaving(body, he));
    let [Some(ao), Some(ab), Some(bo), Some(bb)] = sides else {
        return Err(Blank);
    };
    let normal = |f| crate::validate::corner_normal(body, f, vertex, band)?.ok_or(Blank);
    let (ma, mb) = (normal(fa)?, normal(fb)?);
    let arm = [ab, bo, bb].iter().fold(ao.extent, |l, x| l.min(x.extent));
    let reach = [ab, bo, bb].iter().fold(ao.reach, |l, x| l.min(x.reach));
    let levers = geom_brep::LeverBounds::Between {
        below: arm,
        above: reach,
    };
    let tangent = geom_brep::decide_at_lever(
        ("tied_faces_plane", "tied_faces_plane_straddle"),
        levers,
        |l| Margin::levered(ma.cross(mb).norm(), l),
        band,
    );
    if tangent?.sign != Sign::Zero {
        return Err(Blank);
    }
    // About `a`'s normal: `b`'s corner turns the other way where the two
    // normals are opposed.
    let opposed = match sign("tied_faces_sense", Margin::levered(ma.dot(mb), arm), band)? {
        Sign::Positive => false,
        Sign::Negative => true,
        Sign::Zero => return Err(Blank),
    };
    let (b0, b1) = if opposed { (bb, bo) } else { (bo, bb) };
    let (a, b) = (Corner::of(ao, ab, ma, band)?, Corner::of(b0, b1, ma, band)?);
    let sectors = shared_sectors(&a, &b, ma, band)?;
    if sectors.is_empty() {
        let edges = same_two_edges(&a, &b).ok_or(Blank)?;
        let faces = [fa, fb];
        return Ok(vec![Read::Apart(CornersApart { faces, edges })]);
    }
    let p = crate::readback::vertex_point(body, vertex).map_err(|_| Blank)?;
    let (ka, kb) = (FaceBend::at(sa, ra.sense, p), FaceBend::at(sb, rb.sense, p));
    if matches!(ka, FaceBend::Fitted) || matches!(kb, FaceBend::Fitted) {
        return Err(Blank);
    }
    let sector = Sector {
        body,
        bends: [ka, kb],
        normal: ma,
        arm,
        band,
        facts,
    };
    let reads: Vec<_> = sectors.iter().map(|rims| sector.read(rims)).collect();
    Ok(match over_every_sector(reads) {
        Ok(sided) => sided
            .into_iter()
            .map(|(side, rims)| {
                Read::Kept(TiedFaces {
                    faces: [fa, fb],
                    sides: [[a_out, a_back], [b_out, b_back]],
                    edges: [[ao.edge, ab.edge], [bo.edge, bb.edge]],
                    normal: ma,
                    side,
                    rims,
                    arm,
                })
            })
            .collect(),
        Err(wrong) => wrong.into_iter().map(Read::Refused).collect(),
    })
}

/// **What the sectors one corner pair shares come to**: a sector found
/// wrong is refused, whatever another says. Else the pair is tied over every
/// one of them or keeps nothing, for a fact of one alone would be read as
/// the pair's.
fn over_every_sector(
    reads: Vec<Result<Option<Sided>, TiedFacesRefused>>,
) -> Result<Vec<Sided>, Vec<TiedFacesRefused>> {
    let wrong: Vec<_> = reads.iter().filter_map(|r| r.err()).collect();
    if wrong.is_empty() {
        let kept: Option<Vec<Sided>> = reads.into_iter().map(|r| r.ok()?).collect();
        Ok(kept.unwrap_or_default())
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
}

/// A sector's side and what each rim said.
type Sided = (Sign, [SectorRim; 2]);

impl<T: geom::StoresFoot> Sector<'_, T> {
    /// **The sector from `first` round to `last`**: its side and its rims, or
    /// `None` where a reading does not answer.
    fn read(&self, [first, last]: &[Rim<T>; 2]) -> Result<Option<Sided>, TiedFacesRefused> {
        let Ok(Cut {
            rays,
            ends,
            rims,
            mut reads,
        }) = self.cut(first, last)
        else {
            return Ok(None);
        };
        for (k, pair) in rays.windows(2).enumerate() {
            // Beside a crease the mixed value is the crease's own, and check
            // 4 decided it.
            let beside = (k == 0 && matches!(rims[0], RimRead::Crease(..)))
                || (ends && k + 2 == rays.len() && matches!(rims[1], RimRead::Crease(..)));
            if !beside {
                reads.push(self.middle([pair[0], pair[1]]).map(RimRead::Inner));
            }
        }
        let Some(side) = one_side(&reads)? else {
            return Ok(None);
        };
        let kept = rims.map(|rim| match rim {
            RimRead::Crease(edge, _) => SectorRim::Crease(edge),
            RimRead::Open(Sign::Zero) => SectorRim::Zero,
            RimRead::Open(_) | RimRead::Inner(_) => SectorRim::Decided,
        });
        Ok(Some((side, kept)))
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
        let inner = rays[1..]
            .iter()
            .take(if ends { rays.len() - 2 } else { rays.len() - 1 })
            .map(|&u| self.along(u, self.arm, None).map(RimRead::Inner));
        let reads = [Ok(rims[0]), Ok(rims[1])]
            .into_iter()
            .chain(inner)
            .collect();
        Ok(Cut {
            rays,
            ends,
            rims,
            reads,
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
        // The rim's edge as trimmed: the longer of two that leave along it.
        let reach = rim
            .edges
            .iter()
            .flatten()
            .fold(ray.reach, |l, x| l.max(x.reach));
        self.along(ray.dir, self.arm, Some(reach))
            .map(RimRead::Open)
    }

    /// **A shared crease's side beside it**, where check 4 read it closing at
    /// the vertex at order one. Both corners stand on one side of it, so the
    /// faces close folded: material between them where it is convex, and the
    /// second behind the first; void where it is concave.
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
        if at != Some(geom_brep::contact::CloseOrder::First) {
            return Err(Blank);
        }
        let side = match convexity {
            geom_brep::Convexity::Convex => Sign::Negative,
            geom_brep::Convexity::Concave => Sign::Positive,
        };
        Ok(RimRead::Crease(x.edge, side))
    }

    /// **The relative curvature's sign along the unit `u`**, as its sagitta at
    /// `below`; a Zero there stands only over `above` as well, where one is
    /// given.
    fn along(
        &self,
        u: Vec3<T>,
        below: geom_core::Lever<T>,
        above: Option<geom_core::Lever<T>>,
    ) -> Answer<Sign> {
        let [a, b] = self.bends;
        self.sagitta(
            crate::bound_side::parting_rise(a, b, self.normal, u).ok_or(Blank)?,
            below,
            above,
        )
    }

    /// The sign of a relative curvature `kappa`, as [`Self::along`] reads it.
    fn sagitta(
        &self,
        kappa: T,
        below: geom_core::Lever<T>,
        above: Option<geom_core::Lever<T>>,
    ) -> Answer<Sign> {
        geom_brep::decide_at_lever(
            ("tied_faces_side", "tied_faces_side_straddle"),
            geom_brep::LeverBounds::Between {
                below,
                above: above.unwrap_or(below),
            },
            |l| Margin::sagitta(kappa, l),
            self.band,
        )
        .map(|read| read.sign)
        .map_err(Blank::from)
    }

    /// **The form's sign inside a wedge** under half a turn. A
    /// mixed value with the rims, or Zero, keeps theirs, and one decided
    /// against them is read at the direction the form turns at
    /// ([`WedgeForm::least`]). One in band keeps theirs where the form's
    /// bound from their side is decided ([`WedgeForm::floor`]).
    fn middle(&self, wedge: [Vec3<T>; 2]) -> Answer<Sign> {
        let [a, b] = self.bends;
        let form = WedgeForm::over(a, b, self.normal, wedge).ok_or(Blank)?;
        let rim = self.sagitta(form.rims[0], self.arm, None)?;
        match self.sagitta(form.mixed, self.arm, None) {
            Ok(Sign::Zero) => Ok(rim),
            Ok(mixed) if mixed == rim || rim == Sign::Zero => Ok(mixed),
            Ok(_) => self.sagitta(form.least(), self.arm, None),
            Err(Blank) => {
                let within = self.sagitta(form.floor(rim), self.arm, None)?;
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
    use crate::rest_facts::{SectorRim, Tier3Facts};
    use crate::tied_vertex::Leaving;
    use geom_brep::Convexity;
    use geom_brep::contact::{CloseOrder, CreaseCloses};
    use geom_core::interval::Interval;
    use geom_core::{Band, Decide, Mat3, Sign, Tol, Vec3};
    use slotmap::KeyData;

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

    /// What tier 3 read of the crease `1`: its class and the order it closes
    /// at, `None` where its ends were not read.
    type CreaseRead = (Convexity, Option<Option<CloseOrder>>);

    /// The sector from the angle `from` to `to`, `sized` metres its arm,
    /// between the plane `z = 0` and a second face past it by `q`; its rims
    /// the creases `1` and `2` where `creases` gives them, else an edge of
    /// one face, the last `long` metres.
    fn sector<T: geom::StoresFoot>(
        q: [f64; 3],
        (from, to): (f64, f64),
        (sized, long): (f64, f64),
        creases: [Option<CreaseRead>; 2],
    ) -> Result<Option<Sided>, TiedFacesRefused> {
        let body = crate::Body::<T>::new();
        let mut facts = Tier3Facts::<T>::default();
        for (k, crease) in (1..).zip(creases) {
            let Some((convexity, order)) = crease else {
                continue;
            };
            facts.keep_wedge(
                edge(k),
                geom_brep::WedgeVerdict::Crease {
                    convexity,
                    margin: geom_core::MarginDiag::value(1.0),
                    closes: order.map(|start| CreaseCloses { start, end: None }),
                },
            );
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
            bends: [FaceBend::Plane, bend(q)],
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
    ) -> Result<Option<Sided>, TiedFacesRefused> {
        let at = sector::<f64>(q, rims, sized, creases);
        let boxed = sector::<Interval>(q, rims, sized, creases);
        assert_eq!(at, boxed, "{q:?} over {rims:?}, {sized:?} m, {creases:?}");
        at
    }

    /// The same with its last rim open and every edge `sized` metres.
    fn read(
        q: [f64; 3],
        rims: (f64, f64),
        sized: f64,
        crease: Option<CreaseRead>,
    ) -> Result<Option<Sided>, TiedFacesRefused> {
        read_between(q, rims, (sized, sized), [crease, None])
    }

    const CLOSED: Option<Option<CloseOrder>> = Some(Some(CloseOrder::First));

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
                assert_eq!(
                    read(q, (0.0, to), 1.0, None),
                    Ok(Some((side, apart))),
                    "{to}"
                );
            }
        }
        // `x² − y²`: zero at `±π/4`.
        for rims in [(-0.6, 0.6), (-0.6, 0.0)] {
            assert_eq!(
                read([1.0, 0.0, -1.0], rims, 1.0, None),
                Ok(Some((Sign::Positive, apart))),
                "{rims:?}"
            );
        }
    }

    /// **A sign that changes inside the sector is a crossing**: a rim of
    /// each sign; both rims positive and the middle negative, cut to one
    /// wedge or several; and beside a crease whose side the open rim
    /// contradicts. Red if the middle is not read, or a ray inside the
    /// sector.
    #[test]
    fn a_sign_that_changes_inside_the_sector_is_refused_as_a_crossing() {
        let cross = Err(TiedFacesRefused::Cross);
        assert_eq!(read([1.0, 0.0, -1.0], (0.0, 1.2), 1.0, None), cross);
        // `x² + y² − 4xy`: positive on both axes, `−1` between them.
        assert_eq!(read([1.0, -2.0, 1.0], (0.0, PI / 2.0), 1.0, None), cross);
        // `x² − y²`, negative about `π/2` alone.
        assert_eq!(read([1.0, 0.0, -1.0], (0.0, PI), 1.0, None), cross);
        assert_eq!(
            read(
                [0.0, -1.0, 0.0],
                (0.0, 0.7),
                1.0,
                Some((Convexity::Concave, CLOSED))
            ),
            cross,
            "against the crease"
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
        let kept = Ok(Some((Sign::Positive, [SectorRim::Decided; 2])));
        for m in [-0.1, -0.5, -0.9] {
            assert_eq!(at(m), kept, "{m}");
        }
        // The least is `1 + m` along the unit middle.
        let past = curving(2.0 * band().escalate());
        assert_eq!(at(-1.0 + past), kept);
        assert_eq!(at(-1.0 - past), Err(TiedFacesRefused::Cross));
        let within = curving(0.5 * (band().zero() + band().escalate()));
        assert_eq!(at(-1.0 + within), Ok(None), "in band");
        assert_eq!(at(-1.0), Err(TiedFacesRefused::Narrow), "zero between");
        // Rims just past the band, the mixed value in band against them: what
        // is left between is in band.
        let escalate = band().escalate();
        let (rim, mixed) = (curving(1.05 * escalate), curving(0.9 * escalate));
        assert_eq!(read([rim, -mixed, rim], quarter, 1.0, None), Ok(None));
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
        let kept = Ok(Some((Sign::Positive, [SectorRim::Decided; 2])));
        for sized in [1.0, 0.1] {
            let (zero, escalate) = (band().zero(), band().escalate());
            assert_eq!(over(2.0 * escalate, sized), kept);
            assert_eq!(over(0.5 * (zero + escalate), sized), Ok(None));
            assert_eq!(over(0.5 * zero, sized), Err(TiedFacesRefused::Narrow));
        }
    }

    /// **A contact of third order or higher keeps no fact**: the relative
    /// curvature vanishes on the whole sector, so nothing reads the side:
    /// refused with no crease, and beside one that closes at order two,
    /// left with no fact. Red if a crease is taken for its side at an
    /// order it does not close at.
    #[test]
    fn a_contact_of_third_order_keeps_no_fact() {
        let flat = [0.0; 3];
        let rims = (0.0, 1.0);
        assert_eq!(read(flat, rims, 1.0, None), Err(TiedFacesRefused::Narrow));
        let second = Some((Convexity::Convex, Some(Some(CloseOrder::Second))));
        assert_eq!(read(flat, rims, 1.0, second), Ok(None));
    }

    /// **A crease that closes at order one gives the side beside it**: a
    /// convex one behind the first face, a concave one in front, whatever
    /// the form's mixed value reads, with the open rim decided on that
    /// side. A crease whose ends were not read, one read apart up to the
    /// vertex, and one closing at order two give none. Red if an unread end
    /// is taken for a closing one, or the convexities are taken for each
    /// other.
    #[test]
    fn a_crease_gives_the_side_only_where_it_closes_at_order_one() {
        // `±2xy`: zero along the crease, of one sign to `π/2`.
        for (convexity, m, side) in [
            (Convexity::Convex, -1.0, Sign::Negative),
            (Convexity::Concave, 1.0, Sign::Positive),
        ] {
            let q = [0.0, m, 0.0];
            let at = |closes| read(q, (0.0, 0.7), 1.0, Some((convexity, closes)));
            let rims = [SectorRim::Crease(edge(1)), SectorRim::Decided];
            assert_eq!(at(CLOSED), Ok(Some((side, rims))));
            for closes in [None, Some(None), Some(Some(CloseOrder::Second))] {
                assert_eq!(at(closes), Ok(None), "{closes:?}");
            }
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
            assert_eq!(at(1.0, [concave; 2]), Ok(Some((Sign::Positive, rims))));
            assert_eq!(at(-1.0, [convex; 2]), Ok(Some((Sign::Negative, rims))));
            assert_eq!(at(1.0, [concave, convex]), Ok(None), "{to}");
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
            Ok(Some((Sign::Positive, kept)))
        );
        assert_eq!(read(q, (0.0, 4.0), 1.0, concave), Ok(None));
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
        let rims = [SectorRim::Crease(edge(1)), SectorRim::Zero];
        assert_eq!(over(1.0), Ok(Some((Sign::Positive, rims))));
        assert_eq!(over(10.0), Ok(None));
    }

    /// **An open rim beside a crease that closes**: read Zero over its edge,
    /// the crease gives the side and the fact says the rim read Zero; in
    /// band, nothing is kept; decided the other way, a crossing. Red if a
    /// Zero rim is kept as decided, or an in-band one as Zero.
    #[test]
    fn an_open_rim_beside_a_crease_may_read_zero_and_says_so() {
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
        let crease = SectorRim::Crease(edge(1));
        let kept = |rim| Ok(Some((Sign::Positive, [crease, rim])));
        let (zero, escalate) = (band().zero(), band().escalate());
        assert_eq!(over(2.0 * escalate), kept(SectorRim::Decided));
        for within in [0.5, -0.5] {
            assert_eq!(over(within * zero), kept(SectorRim::Zero), "{within}");
        }
        for sign in [1.0, -1.0] {
            assert_eq!(over(sign * 0.5 * (zero + escalate)), Ok(None), "{sign}");
        }
        assert_eq!(over(-2.0 * escalate), Err(TiedFacesRefused::Cross));
    }

    /// **A pair that shares two sectors is tied over both or keeps nothing**,
    /// and one found wrong is refused whatever the other says. Red if a
    /// sector that did not answer is passed over, or hides one that crosses.
    #[test]
    fn a_pair_is_tied_over_every_sector_it_shares_or_keeps_nothing() {
        let kept: Sided = (Sign::Positive, [SectorRim::Decided; 2]);
        let cross = TiedFacesRefused::Cross;
        for (reads, want) in [
            (vec![Ok(Some(kept)), Ok(Some(kept))], Ok(vec![kept, kept])),
            (vec![Ok(Some(kept)), Ok(None)], Ok(Vec::new())),
            (vec![Ok(None), Err(cross)], Err(vec![cross])),
            (vec![Err(cross), Ok(Some(kept))], Err(vec![cross])),
        ] {
            assert_eq!(over_every_sector(reads.clone()), want, "{reads:?}");
        }
    }

    /// **Two corners are read apart only where both extents are decided and
    /// they lie between the same two edges**: the quarter turn and the three
    /// quarters left, or two half turns, and at an angle just decided. An
    /// angle in band, and a corner of no turn or a whole one, are no corner
    /// read; two that touch along a third edge's ray share no sector and are
    /// not apart in this sense; and a corner against itself shares one. Red
    /// if an undecided extent is read, or the third edge's ray is passed.
    #[test]
    fn two_corners_are_apart_only_where_both_are_decided_between_the_same_edges() {
        fn at<T: Decide>(
            [e, f]: [f64; 2],
            other: [(u64, f64); 2],
        ) -> super::Answer<Option<[EdgeKey; 2]>> {
            let m = Vec3::unit_z();
            let a = Corner::<T>::of(leaving(1, e, 1.0), leaving(2, f, 1.0), m, band())?;
            let [from, to] = other.map(|(k, angle)| leaving(k, angle, 1.0));
            let b = Corner::<T>::of(from, to, m, band())?;
            let none = shared_sectors(&a, &b, m, band())?.is_empty();
            Ok(super::same_two_edges(&a, &b).filter(|_| none))
        }
        let apart = Ok(Some([edge(1), edge(2)]));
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
            ([0.0, 1.0], [(3, 1.0), (4, 2.0)], Ok(None)),
            ([0.0, 1.0], [(2, 1.0), (4, 2.0)], Ok(None)),
            ([0.0, 1.0], [(1, 0.0), (2, 1.0)], Ok(None)),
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
