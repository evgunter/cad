//! **The carve of a closed run of edges on one pair of supports**: one
//! band face, bounded by a trim on each support and closed on itself by
//! one slit. A revolution's rim ([`super::surgery`]'s annulus) and a grown
//! run ([`super::fitted`]) are both this carve; what differs is where the
//! trims lie and what surface the band wears, which each caller states.
//!
//! The run's edges meet at its *crossings*, where a support's own seam may
//! end. The two supports are taken alike. At a crossing each has a foot,
//! the point its trim passes ([`Side`]): on the support's seam where one
//! ends there, whose split puts the foot on both; else out along a strut.
//!
//! 1. each crossing's feet are made, by split or by strut;
//! 2. each support's strip is cut off it, trim by trim;
//! 3. each run edge dies, merging its two strips into one sector;
//! 4. each crossing's vertex dies with one of its two foot edges, and the
//!    other, a piece of a seam, then spans the two feet. At the closure it
//!    stays, as the band's slit; at every other crossing it dies too,
//!    merging the two sectors beside it.
//!
//! A plane band has no chart to seam: its slit dies last, and the inner of
//! its two trims is the face's ring ([`Cycle::ring`]).
//!
//! So a support's seam ends on the band's trim at a vertex of its own, on
//! the band, and the band is one face whatever the seams cut. A strut's
//! foot off the closure is left on a trim between two pieces of one
//! carrier, and the join that every blend ends with takes it away.
//!
//! **The struts leave the body tier-2 invalid until the trims are cut**: a
//! foot is valence-1 until then. Validity is a claim about the body at
//! rest.
//!
//! The birth records of all of it are written here. The trims' and the
//! slit's own descriptions are the caller's, once the band wears its
//! surface.

use geom_core::{Bounds, Decide, Point3, Real, RigidMotion, Size, Tol, UnitVec3};
use topo::construction::{Construct, FaceSurface, MefCreated, MefSite, MekrSite};
use topo::{Body, EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};

use geom_brep::EdgeCurveSpec;

use super::BlendError;
use super::junction::{self, strut_foot};
use super::naming::{BlendNaming, RimSide};
use super::surgery::{
    ExpectedSource, SourceFaces, SplitFragments, disagrees, edge_touches, flank, halves_of,
    loop_of_half, op, point_of, retire_fragment, unresolved,
};

/// The supports' places: the host's, then the mate's.
pub(super) const SIDES: [RimSide; 2] = [RimSide::Host, RimSide::Mate];

/// Where a crossing's foot on one support comes from.
#[derive(Clone, Copy)]
pub(super) enum Side {
    /// The support's seam that ends there, as the body holds it now, and
    /// the source edge it has to be a piece of where the plan names one.
    Seam {
        live: EdgeKey,
        source: Option<EdgeKey>,
    },
    /// No seam ends there: a strut out to the trim.
    Strut,
}

/// One edge of the run.
pub(super) struct Arc<T: Real> {
    pub(super) edge: EdgeKey,
    /// Its halves on the two supports.
    pub(super) halves: [HalfEdgeKey; 2],
    /// Each support's trim, run with that support's loop. `None` where the
    /// trim is a row of the band's own surface: its description names that
    /// surface's key, which the body gives only once the band has a face to
    /// wear it. The cut then runs along a scaffold, and the caller states
    /// the trim after.
    pub(super) trims: [Option<EdgeCurveSpec<T>>; 2],
}

/// One vertex of the run.
pub(super) struct Crossing<T: Real> {
    pub(super) vertex: VertexKey,
    /// Each support's foot, and where it goes.
    pub(super) feet: [(Side, Point3<T>); 2],
    /// The edge of the run that a refusal here names.
    pub(super) named: EdgeKey,
}

/// A closed run, planned.
pub(super) struct Cycle<T: Real> {
    pub(super) arcs: Vec<Arc<T>>,
    /// One per arc.
    pub(super) crossings: Vec<Crossing<T>>,
    /// Which crossing keeps the slit.
    pub(super) closure: usize,
    /// The support faces.
    pub(super) supports: Vec<FaceKey>,
    /// The size of the blend, for a scaffold's.
    pub(super) size: Size<T>,
    /// The support whose trim is the inner circle of a plane band, which
    /// keeps no slit; `None` for a band that keeps one.
    pub(super) ring: Option<usize>,
}

/// What the carve made.
pub(super) struct CarvedCycle {
    pub(super) face: FaceKey,
    /// Each arc's trims, host and mate.
    pub(super) trims: Vec<[EdgeKey; 2]>,
    /// The slit, where the band keeps one.
    pub(super) slit: Option<EdgeKey>,
}

/// A crossing's foot once made, joined to the crossing by `near`.
enum Anchor {
    Seam(SplitFragments),
    Strut { foot: VertexKey, near: EdgeKey },
}

impl Anchor {
    fn foot(&self) -> VertexKey {
        match self {
            Self::Seam(split) => split.vertex,
            Self::Strut { foot, .. } => *foot,
        }
    }

    fn near(&self) -> EdgeKey {
        match self {
            Self::Seam(split) => split.near,
            Self::Strut { near, .. } => *near,
        }
    }
}

/// A crossing's two feet: the piece of a seam that comes to span them, and
/// the side whose edge dies with the vertex. The mate's seam where there is
/// one, else the host's.
fn spanning(
    anchors: &[Anchor; 2],
    vertex: VertexKey,
) -> Result<(&SplitFragments, &Anchor), BlendError> {
    match anchors {
        [other, Anchor::Seam(split)] | [Anchor::Seam(split), other] => Ok((split, other)),
        [Anchor::Strut { .. }, Anchor::Strut { .. }] => Err(disagrees(
            EntityId::Vertex(vertex),
            "a vertex of a closed run where neither support has a seam",
        )),
    }
}

/// **Carve the run** (module docs). The band's face wears a support's
/// surface still, and its trims and slit wait for their descriptions.
///
/// # Errors
///
/// A split's, an operator's or the body's refusal, typed; the caller's
/// body is a clone, so a refusal here leaves the operand as it was.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only through the seam split's window test, as a selection (DL5(b))
pub(super) fn carve<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    cycle: &Cycle<T>,
    sources: &SourceFaces,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<CarvedCycle, BlendError> {
    let run: Vec<EdgeKey> = cycle.arcs.iter().map(|a| a.edge).collect();
    let (Some(&chain), Some(closing)) = (run.first(), cycle.crossings.get(cycle.closure)) else {
        unreachable!("a closed run is planned over at least one edge, one crossing to each")
    };

    // ---- (1) The feet: the mate's, then the host's. ----
    let mut anchors: Vec<[Anchor; 2]> = Vec::with_capacity(cycle.crossings.len());
    let mut mates = Vec::with_capacity(cycle.crossings.len());
    for c in &cycle.crossings {
        mates.push(foot(body, cycle, c, 1, chain, rec, tol)?);
    }
    for (c, mate) in cycle.crossings.iter().zip(mates) {
        anchors.push([foot(body, cycle, c, 0, chain, rec, tol)?, mate]);
    }

    // ---- (2) The trims. The run that moves to the new face is the run's
    // side, so each support keeps its key and the strips are new. ----
    let mut trims: Vec<[Option<MefCreated>; 2]> = cycle.arcs.iter().map(|_| [None, None]).collect();
    for side in 0..2 {
        for (arc, made) in cycle.arcs.iter().zip(&mut trims) {
            let lone = match &mut anchors[..] {
                [at] => match &mut at[side] {
                    Anchor::Strut { foot, near } => Some((*foot, near)),
                    Anchor::Seam(_) => None,
                },
                _ => None,
            };
            made[side] = Some(match lone {
                Some((foot, near)) => {
                    let (trim, strut) =
                        lone_trim(body, (arc, side), (foot, *near), cycle.size, tol)?;
                    *near = strut;
                    trim
                }
                None => {
                    let feet: Vec<VertexKey> = anchors.iter().map(|a| a[side].foot()).collect();
                    trim(body, (arc, side), &feet, cycle.size, tol)?
                }
            });
        }
    }
    let trims: Vec<[MefCreated; 2]> = trims
        .into_iter()
        .map(|made| {
            let [Some(host), Some(mate)] = made else {
                unreachable!("each arc's trim was cut on each side above")
            };
            [host, mate]
        })
        .collect();

    // ---- (3) The run's edges, each killed from the host strip's side, so
    // the mate strips are the band's sectors. ----
    for arc in &cycle.arcs {
        sources.kef_minted(body, arc.halves[0], "closed rim edge kef", tol)?;
    }

    // ---- (4) The crossings, the closure last, so every sector merge
    // still has two sectors to merge. ----
    let order = (0..cycle.crossings.len())
        .filter(|ix| *ix != cycle.closure)
        .chain(core::iter::once(cycle.closure));
    for ix in order {
        let vertex = cycle.crossings[ix].vertex;
        let (split, other) = spanning(&anchors[ix], vertex)?;
        let dying = other.near();
        if ix == cycle.closure {
            junction::retire(
                body,
                dying,
                vertex,
                split.near,
                "closed rim closure kev",
                tol,
            )?;
        } else {
            junction::carry_through(body, dying, vertex, split.near, sources, tol)?;
        }
    }
    let (slit, _) = spanning(&anchors[cycle.closure], closing.vertex)?;
    let face = trims
        .first()
        .and_then(|[_, mate]| body.face_of_half_edge(mate.he_minus))
        .ok_or_else(|| unresolved(EntityId::Edge(chain), "a closed run's band face"))?;
    if cycle.supports.contains(&face) {
        return Err(disagrees(
            EntityId::Face(face),
            "a closed rim's band merged back into one of its own supports",
        ));
    }

    // ---- A plane band's slit. `kemr`'s first argument's side becomes the
    // ring, and the half arriving at the inner circle is followed by it.
    // ----
    if let Some(inner) = cycle.ring {
        let foot = anchors[cycle.closure][inner].foot();
        let (hp, hm) = halves_of(body, slit.near)
            .ok_or_else(|| unresolved(EntityId::Edge(slit.near), "a flat band's slit"))?;
        let (arriving, leaving) = if body.half_edge_end(hp) == Some(foot) {
            (hp, hm)
        } else {
            (hm, hp)
        };
        body.kemr(arriving, leaving)
            .map_err(|e| op("flat band slit kemr", e))?;
    }

    // ---- The records. A seam's far piece is recorded at its split. A
    // strut is minted and killed here, so it is no source's and owes no
    // row. ----
    for (c, at) in cycle.crossings.iter().zip(&anchors) {
        let (split, other) = spanning(at, c.vertex)?;
        junction::record_feet(rec, split, other.foot(), c.vertex, &run);
    }
    for (arc, made) in cycle.arcs.iter().zip(&trims) {
        for (trim, side) in made.iter().zip(SIDES) {
            rec.rim_trims.push((trim.edge, arc.edge, side));
        }
    }
    if cycle.ring.is_none() {
        rec.slits.push((slit.near, slit.source, run.clone()));
    }
    rec.dead.edges.extend(&run);
    for (ix, (c, at)) in cycle.crossings.iter().zip(&anchors).enumerate() {
        let (split, other) = spanning(at, c.vertex)?;
        if let Anchor::Seam(other) = other {
            retire_fragment(rec, other.near, other.source);
        }
        if ix != cycle.closure || cycle.ring.is_some() {
            retire_fragment(rec, split.near, split.source);
        }
        rec.dead.vertices.push(c.vertex);
    }
    rec.bands.push((face, run));
    Ok(CarvedCycle {
        face,
        trims: trims
            .iter()
            .map(|[host, mate]| [host.edge, mate.edge])
            .collect(),
        slit: cycle.ring.is_none().then_some(slit.near),
    })
}

/// The piece of the seam `live` that ends at `vertex` now: a seam that runs
/// from one crossing of the run to another is split at both, and the first
/// split leaves the second a piece of another key.
fn seam_at<T: Decide>(
    body: &Body<T>,
    live: EdgeKey,
    source: Option<EdgeKey>,
    vertex: VertexKey,
    rec: &BlendNaming,
) -> EdgeKey {
    let ends_there = |piece: EdgeKey| edge_touches(body, piece, vertex);
    if ends_there(live) {
        return live;
    }
    let mut pieces = rec.meridian_remnants.iter();
    pieces
        .find(|&&(piece, of)| Some(of) == source && ends_there(piece))
        .map_or(live, |&(piece, _)| piece)
}

/// Make `crossing`'s foot on its support `side`.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only through the seam split's window test, as a selection (DL5(b))
fn foot<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    cycle: &Cycle<T>,
    crossing: &Crossing<T>,
    side: usize,
    chain: EdgeKey,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<Anchor, BlendError> {
    let (from, target) = crossing.feet[side];
    match from {
        Side::Seam { live, source } => junction::split_at(
            body,
            seam_at(body, live, source, crossing.vertex, rec),
            crossing.vertex,
            crossing.named,
            target,
            source.map(|source| ExpectedSource { source, chain }),
            rec,
            ["closed rim host seam split", "closed rim mate seam split"][side],
            tol,
        )
        .map(Anchor::Seam),
        // The strut leaves from the arc that starts at the crossing on
        // this side, between it and the one that ends there.
        Side::Strut => {
            let start = cycle
                .arcs
                .iter()
                .map(|a| a.halves[side])
                .find(|&h| {
                    body.get_half_edge(h)
                        .is_some_and(|h| h.start == crossing.vertex)
                })
                .ok_or_else(|| {
                    disagrees(
                        EntityId::Vertex(crossing.vertex),
                        "a rim crossing no arc's traversal starts at on one support",
                    )
                })?;
            let made = strut_foot(
                body,
                start,
                crossing.vertex,
                target,
                ["closed rim host strut mev", "closed rim mate strut mev"][side],
                tol,
            )?;
            Ok(Anchor::Strut {
                foot: made.vertex,
                near: made.edge,
            })
        }
    }
}

/// The trim's own spec, or its scaffold between two feet: the chord, and
/// from a foot round to itself a circle through it.
fn along<T: Decide>(
    spec: Option<&EdgeCurveSpec<T>>,
    (from, to): (Point3<T>, Point3<T>),
    closed: bool,
    size: Size<T>,
    edge: EdgeKey,
) -> Result<EdgeCurveSpec<T>, BlendError> {
    if let Some(spec) = spec {
        return Ok(spec.clone());
    }
    if !closed {
        return Ok(EdgeCurveSpec::line_between(from, to));
    }
    let centre = from - UnitVec3::<T>::exact_x().get() * size.get();
    let frame = geom::Frame::of_motion(&RigidMotion::axes_xy(centre));
    EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(geom::Curve3::Circle(geom::Circle::new(frame, size))),
        T::zero(),
        T::tau(),
    )
    .ok_or_else(|| {
        super::surgery::unbuilt_geometry(EntityId::Edge(edge), "a closed trim's scaffold circle")
    })
}

fn at<T: Decide>(body: &Body<T>, v: VertexKey) -> Result<Point3<T>, BlendError> {
    point_of(body, v).ok_or_else(|| unresolved(EntityId::Vertex(v), "a rim band's foot"))
}

/// Cut one arc's strip off its support, between the feet beside it in the
/// support's loop, read live: each cut splits the face under it.
fn trim<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    (arc, side): (&Arc<T>, usize),
    feet: &[VertexKey],
    size: Size<T>,
    tol: Tol,
) -> Result<MefCreated, BlendError> {
    let half = arc.halves[side];
    let lp = loop_of_half(body, half)
        .ok_or_else(|| unresolved(EntityId::Edge(arc.edge), "a rim arc's loop"))?;
    // The foot edge that runs into the arc starts at the one foot, and the
    // half after the foot edge that runs out of it at the other. Checked:
    // a wrong site here is a wrong solid and not a refusal.
    let site = flank(body, lp, |row| row.0 == half, 1, 2)?
        .filter(|((_, a), (_, b))| feet.contains(a) && feet.contains(b));
    let Some(((he1, a), (he2, b))) = site else {
        return Err(disagrees(
            EntityId::Loop(lp),
            "an arc's two feet around it in its support's loop",
        ));
    };
    let ends = (at(body, a)?, at(body, b)?);
    let spec = along(arc.trims[side].as_ref(), ends, a == b, size, arc.edge)?;
    body.mef(
        MefSite::Chords { he1, he2 },
        spec,
        FaceSurface::Inherit,
        tol,
    )
    .map_err(|e| {
        op(
            ["closed rim host trim mef", "closed rim mate trim mef"][side],
            e,
        )
    })
}

/// **The trim of a run's one edge about a strut**: the trim is a closed
/// curve through the one foot, so no chord spans two feet, and a cut from
/// the foot to itself hands the lone curve to the new face: the support
/// would keep the strip and the new face its remainder. The strip has to be
/// the new face, so the moves are taken so that the support's own cycle is
/// what the trim enters:
///
/// 1. `kemr` the strut, the edge's side becoming a ring and the support's
///    cycle (its outer or ring designation kept) the lone foot;
/// 2. a lone-vertex `mef` there: the support's cycle keeps the trim's plus
///    half, the new face, the strip, takes its minus half;
/// 3. move the edge's ring onto the strip;
/// 4. `mekr` the strut back across the strip, foot to vertex, leaving the
///    strip's one cycle as any strutted trim leaves it.
///
/// The support keeps its key, its designations and its other rings, and
/// the plus half runs as any trim's does. Returns the trim and the strut's
/// new key.
fn lone_trim<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    (arc, side): (&Arc<T>, usize),
    (foot, strut): (VertexKey, EdgeKey),
    size: Size<T>,
    tol: Tol,
) -> Result<(MefCreated, EdgeKey), BlendError> {
    let rim_half = arc.halves[side];
    let Some((hp, hm)) = halves_of(body, strut) else {
        unreachable!("lone trim: the strut was minted by this carve and nothing killed it")
    };
    let (out, back) = if body.half_edge_end(hp) == Some(foot) {
        (hp, hm)
    } else {
        (hm, hp)
    };
    let around = loop_of_half(body, out)
        .ok_or_else(|| unresolved(EntityId::Edge(strut), "a lone strut's loop"))?;
    let ring = body
        .kemr(back, out)
        .map_err(|e| op("closed rim lone strut kemr", e))?
        .ring;
    let pf = at(body, foot)?;
    let spec = along(arc.trims[side].as_ref(), (pf, pf), true, size, arc.edge)?;
    let trim = body
        .mef(
            MefSite::Lone { r#loop: around },
            spec,
            FaceSurface::Inherit,
            tol,
        )
        .map_err(|e| op("closed rim lone trim mef", e))?;
    let strip = body
        .face_of_half_edge(trim.he_minus)
        .ok_or_else(|| unresolved(EntityId::Edge(trim.edge), "a lone trim's new face"))?;
    body.ring_move(ring, strip)
        .map_err(|e| op("closed rim lone trim ring move", e))?;
    let pv = body
        .get_half_edge(rim_half)
        .and_then(|h| point_of(body, h.start))
        .ok_or_else(|| unresolved(EntityId::HalfEdge(rim_half), "a rim vertex"))?;
    let joined = body
        .mekr(
            MekrSite::Cycles {
                target: trim.he_minus,
                ring: rim_half,
            },
            EdgeCurveSpec::line_between(pf, pv),
            tol,
        )
        .map_err(|e| op("closed rim lone strut mekr", e))?;
    Ok((trim, joined.edge))
}
