//! Reclassification rules (a) and (b) — every sign derived from
//! [`geom_brep::enters_material`] (F3), nothing sign-copied; the
//! derivation is this module's docs.
//!
//! # Rule (a) — coplanar sectors, derived
//!
//! A sector whose face lies in the split plane belongs to the closure
//! of both sides; it must go **with the material it bounds** (it will
//! survive as a wall of that side's solid — Fig. 14.2's "artifact"
//! faces on top of Below). Where the material is, in F3 terms: take
//! `dir = +n_SP` (the Above direction). If
//! `enters_material(+n_SP, face) = Exits` (`dot(n_SP, n_face) > 0`),
//! going Above leaves the material — the material is Below, so both
//! bounding edges of the sector reclassify **Below**; `Enters` ⇒
//! **Above**. The face is held parallel to the plane by its claim (an
//! `AllZero` over its region), so the sense is read through the nonzero
//! gate ([`geom_brep::parallel_sense`]) and has no `Tangent`: a sense
//! decided zero is a face too short to read it at this ε, and escalates.
//! This reproduces the
//! book's printed `dot(feq, SP) > 0 ⇒ BELOW`, which TOG §2's
//! outward-normal convention already suggested is correct *for us* —
//! but the sign above is **derived**, and the mirror test pins it both
//! ways on a coplanar-face split.
//!
//! The coplanarity gate itself is a claim over the face's region
//! (`parallel_face`, whose docs name its refusals' rows): a face of any
//! kind is in the plane where every point of it is within the band of the
//! plane, an `AllZero` read off its cover, never the book's raw `EPS²` dot
//! test and never a tilt at the vertex levered out. Two faces in the plane
//! that send one entry to two sides disagree, and refuse
//! ([`SectorReading::InPlaneFacesDisagree`]).
//!
//! A face not in the plane is asked one thing more here: whether the cut
//! leaves a knife edge along it (`knife_edge`), which the split does not
//! build and refuses ([`SplitReduceError::KnifeEdge`]). Nothing is asked
//! of its tangent plane at the vertex (`[topo.split-face]`,
//! `crates/topo/README.md`), but of a spline wall, whose bend off a contact
//! with the plane is not read: one tangent to the plane at the vertex over
//! its whole reach is refused ([`SplitReduceError::TangencyUnsupported`]).
//!
//! # Rule (b) — in-plane edges, derived (F4)
//!
//! After rule (a), a remaining ON entry is an edge in the plane whose
//! flanking sectors are not coplanar; its cyclic neighbour entries are
//! never ON. (A divider the star cut a corner at arrives here as On only
//! where its descended side rides the plane, and goes with its corner's
//! bounds.) The entry goes where the
//! material at the edge goes, and two facts decide that: the side `S`
//! of its two neighbours, which are directions into the two flanking
//! faces, and the edge's wedge (`edge_wedge`): whether the two faces
//! are tangent-continuous, read by [`geom_brep::classify_dihedral`],
//! and otherwise whether the material wedge is under 180° (convex) or
//! over it (reflex), read by [`geom_brep::enters_material`].
//!
//! | neighbours | entry | verdict |
//! |---|---|---|
//! | `S`-ON-`S` | convex edge | `S` |
//! | `S`-ON-`S` | reflex edge | opposite `S` |
//! | `S`-ON-`S` | no corner, every face beside it on `S` or on the plane over its region | `S` |
//! | `S`-ON-`S` | no corner, a known point of a face beside it across from `S` | refused, [`SectorReading::FaceAcrossFromNeighbours`] |
//! | `S`-ON-`S` | no corner, a face beside it not shown to be on `S` | refused, in band or [`SectorReading::SideOfFaceUnproved`] |
//! | `S`-ON-`S` | no corner, a face beside it on `S`, and another edge of it at the vertex read across | refused, [`SectorReading::FaceAcrossItsEdge`] |
//! | `A`-ON-`B`, `B`-ON-`A` | any | `Below` |
//! | | in the band | refused, [`SplitReduceError::SliverSector`] |
//!
//! **Convex** — a one-sided tangency. Both faces leave the edge into
//! `S`, so every bit of material at the edge is on `S`. The edge stays
//! an ordinary edge of `S`'s piece: the vertex's runs do not split, no
//! null edge is minted, and the edge adds nothing to the section. That
//! is the answer the face contact (rule (a)) and the vertex contact (no
//! runs, `star::runs`) already give.
//!
//! **Reflex** — the plane passes through the edge, with material on
//! both sides. Tangent-edge fixture: a V-notch cut into a block's top,
//! tip edge exactly in the plane, material below; at a tip vertex the
//! entries are cyclically `[slantL: Above, tip: ON, slantR: Above,
//! cap-bisector: Below]`. Above's material near the tip is two wedges
//! whose face fans at the tip vertex are **disjoint**, and a half-edge
//! vertex admits exactly one cyclic orbit, so one merged run, producing
//! one vertex copy, cannot host both fans. Sending the tip `Below`
//! separates the runs (`{slantL}`, `{slantR}` — two null edges, two
//! vertex copies, one fan each; the tip edge survives inside Below's
//! coplanar top as an artifact edge). TOG §3's AOA→ABOVE is the
//! erratum; the book's Program 14.6 is right. The touching-wedge
//! fixture (the notch cut from below, `[slantL: Below, tip: ON,
//! slantR: Below, cap-bisector: Above]`) reads the same physical
//! configuration under `−n`, and the assignment of material to pieces
//! cannot depend on the plane's orientation, so its tip goes `Above`
//! (executed witness:
//! `review_m3_pr2.rs::r1b_orientation_equivariance_pins_bob_from_aoa`).
//! That also gives the groove fin its own vertex copies, a legal 3′
//! touching through distinct entities rather than a shared-entity
//! pinch (F2).
//!
//! Where Above's material joins round one end of the tip edge instead —
//! a valley in the plane ending at a vertex whose other edges all rise
//! — the runs are apart at the other end only. Above's piece touches
//! itself along the edge, and its section runs out along it and back;
//! the edge reaches into Below's section from its other end, and the
//! join kills it there (`join::Sweep::strip_spurs`).
//!
//! **An entry with no corner: the claim over each face beside it.** A
//! smooth edge (a curved face's seam along the plane) carries no corner
//! to read: the seam, the cusp and the slit all classify smooth. Nor does
//! a divider whose descent read nothing past its tie, a direction drawn
//! in one face. Its neighbours lie on `S`; it goes with them where every
//! face beside it is an `AllOnSideOrZero` of `S` over its region
//! (`parallel_face::SectorReach::on_side`): then no material the face
//! bounds stands across from `S`, and the entry adds nothing to the
//! section. A cylinder or a cone touched from outside is one such face,
//! along a ruling or at a cone's apex, and the body lands whole on its
//! material's side.
//!
//! Otherwise nothing says which side the entry goes to, and the split
//! refuses; it never cuts there by convention:
//!
//! - a point known on the face stands past the band across from `S`: two
//!   readings that disagree;
//! - how far the face reaches across is in the band;
//! - the face's range reaches across past the band and no point known on
//!   it does: a bound, which shows no point there.
//!
//! A claim of `S` with another bound of the same face at the vertex read
//! across is a disagreement too. A wall that bends away from its material
//! and touches the plane (a round hole or a conical socket touched from
//! inside) leaves a knife edge, which rule (a) refuses before this. The
//! rows are `sweep/tests/split_tangent_edge_curved.rs`.
//!
//! **Mixed** neighbours are a free convention: either side yields
//! manifold results; `Below` is kept for both witnesses' agreement and
//! for rule (a)'s Fig. 14.8 coplanar-edge-goes-below choice.

use geom_brep::EntersMaterial;
use geom_core::k_stats::{Magnitude, decide_magnitude_reported};
use geom_core::{Band, Decide, Margin};

use super::parallel_face::{FaceClaims, OffSide, SectorReach};
use super::{KnifeEdge, KnifeEdgeSite, SectorReading, SplitPlane, SplitReduceError};
use crate::PlaneSide;
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, HalfEdgeKey, VertexKey};
use crate::face_reach::UncoveredFace;
use crate::live::{Proven, proven};
use crate::rows::SplitRuleRead;
use crate::sector_face::SectorCarrier;
use crate::star::{Star, StarFace};

/// Rule (a): reclassify both bounding entries of every sector whose face
/// lies in the plane, and refuse a knife edge along any other (module
/// docs). `classes` holds each bound's side of the plane as read; two
/// faces in the plane that send one bound to two sides refuse.
///
/// Returns, per entry, its sector's face as reached from the vertex, with
/// its claim, which rule (b) asks for a side.
///
/// A face's extent is read off its cover, as the split's chords through
/// the same wall do (`chord_join::section_reach`).
pub(super) fn apply_rule_a<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    star: &Star<T>,
    (classes, claims): (&mut [PlaneSide], &mut FaceClaims<T>),
    band: Band,
) -> Result<Vec<SectorReach<T>>, SplitReduceError> {
    let vertex = star.vertex;
    let n = classes.len();
    let mut faces = Vec::with_capacity(n);
    // Where a face in the plane sent each bound.
    let mut sent = vec![None; n];
    // The edges lying in the plane, as classified before this rule
    // rewrites any entry: where a knife edge's contact runs.
    let in_plane: Vec<bool> = classes
        .iter()
        .zip(&star.bounds)
        .map(|(&c, b)| c == PlaneSide::On && b.real())
        .collect();
    let read = classes.to_vec();
    for k in 0..n {
        let face = star.sectors[k].face;
        let refuse = |reading| SplitReduceError::SliverSector {
            vertex,
            face,
            reading,
        };
        let sliver = |diag| refuse(SectorReading::Escalated(diag));
        let reach = SectorReach::of(body, star, k, claims, band)?;
        let extent = reach.above();
        // Distinct K name from the shared sector rungs' `geom_brep::SectorRead::Arm`
        // (the shorter-chord arm): this margin is the FACE extent.
        // Still lane-prefixed, and correctly so — the boolean lane has
        // no counterpart to it, so #652's pooling does not reach it.
        // `sector_shape` decided this sector's shorter chord past the band
        // before this rule runs, and the face's extent from the vertex is
        // at least that chord: a zero here is a kernel bug (D9 row 4).
        match decide_magnitude_reported(SplitRuleRead::Extent, Margin::of(extent.length()), band) {
            Ok((Magnitude::Positive, _)) => {}
            Ok((Magnitude::Zero, margin)) => unreachable!(
                "face {face:?}'s extent from vertex {vertex:?} decided zero (margin {margin:e}, \
                 band ({:e}, {:e})), past which `sector_shape` decided the sector's shorter \
                 chord, an arm the extent bounds",
                band.zero(),
                band.escalate()
            ),
            Err(diag) => return Err(sliver(diag.erased())),
        }
        // Where a knife edge at this sector touches: an in-plane straight
        // edge bounding it, else the vertex.
        let knife_at = || {
            [k, (k + 1) % n]
                .into_iter()
                .filter(|&j| in_plane[j])
                .map(|j| proven(&body.half_edges, star.bounds[j].he, EntityId::HalfEdge).edge)
                .find(|&e| straight(body, e))
                .map_or(KnifeEdgeSite::Vertex(vertex), KnifeEdgeSite::Edge)
        };
        let ruling = star.bounds[k].dir.get();
        if let Some(face) = reach.in_plane_face(ruling, plane).map_err(sliver)? {
            // It goes with the material it bounds, whatever its kind: both
            // bounds of its sector take that side.
            let (class, _) = face.material_side().map_err(sliver)?;
            for j in [k, (k + 1) % n] {
                if sent[j].is_some_and(|other| other != class) {
                    return Err(refuse(SectorReading::InPlaneFacesDisagree));
                }
                (classes[j], sent[j]) = (class, Some(class));
            }
        } else if matches!(star.sectors[k].carrier, SectorCarrier::Spline(_)) {
            if reach.tangent_at_the_vertex(plane, band).map_err(sliver)? {
                return Err(SplitReduceError::TangencyUnsupported { face, vertex });
            }
        } else if super::knife_edge::knife_edge(body, plane, (star, k), &reach, &read, band)
            .map_err(refuse)?
        {
            return Err(SplitReduceError::KnifeEdge(KnifeEdge {
                wall: face,
                at: knife_at(),
            }));
        }
        faces.push(reach);
    }
    Ok(faces)
}

/// Whether `edge` is a straight line: the shape of the contact a plane
/// tangent to a cylinder or a cone makes, along a ruling.
pub(super) fn straight<T: Decide>(body: &Body<T>, edge: EdgeKey) -> bool {
    body.proven_edge(edge)
        .certified()
        .is_some_and(|c| !c.carrier().is_curved())
}

/// Rule (b): reclassify every remaining ON entry by its cyclic
/// neighbours and, where both sit on one side, by the wedge of the
/// in-plane edge between its two flanking faces, or, where it has no
/// corner, by the claim over each of them (module docs). Checks the
/// no-consecutive-ONs invariant loudly first (the book assumes it; we
/// refuse if it fails). `faces` is what rule (a) returned, and `read`
/// each bound's side of the plane before it.
pub(super) fn apply_rule_b<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    star: &Star<T>,
    (classes, unresolved): (&mut [PlaneSide], &[bool]),
    (faces, read): (&[SectorReach<T>], &[PlaneSide]),
    band: Band,
) -> Result<(), SplitReduceError> {
    let vertex = star.vertex;
    let n = classes.len();
    for k in 0..n {
        if classes[k] == PlaneSide::On && classes[(k + 1) % n] == PlaneSide::On {
            return Err(SplitReduceError::ConsecutiveOnSectors { vertex });
        }
    }
    for k in 0..n {
        if classes[k] != PlaneSide::On {
            continue;
        }
        let k_prev = (k + n - 1) % n;
        let (prev, next) = (classes[k_prev], classes[(k + 1) % n]);
        classes[k] = match (prev, next) {
            (side @ (PlaneSide::Below | PlaneSide::Above), next) if next == side => {
                if star.bounds[k].real() {
                    match edge_wedge(body, star, k, band)? {
                        Some(true) => side,
                        Some(false) => side.opposite(),
                        None => neighbours_side(star, &[k_prev, k], (faces, read), side)?,
                    }
                } else if unresolved[k] {
                    // A divider whose descent read nothing past its tie
                    // has no second-order side: it goes as an edge with no
                    // corner does, by the one face it is drawn in.
                    neighbours_side(star, &[k], (faces, read), side)?
                } else {
                    // A divider still On after its descent rides the
                    // plane: its face lies on `S` at both of its
                    // sub-sectors' far bounds and in the plane along it at
                    // most, so no material across from `S` reaches it.
                    side
                }
            }
            _ => PlaneSide::Below,
        };
    }
    Ok(())
}

/// The wedge of the edge that is bound `k` of `star`: `None` where its
/// two faces are tangent-continuous ([`geom_brep::Dihedral::Tangent`]),
/// else whether the material wedge is under 180°. The sector before the
/// bound is its own face's, the sector after it its mate's.
///
/// Smooth or not is the dihedral classifier's own question, read
/// through [`geom_brep::classify_dihedral`] levered at the faces' extent
/// ([`crate::edge_wedge_reach`]), the lever tier 3's check 4 reads it
/// at. That classifier is unsigned, and which side of 180° a corner is
/// on is not its question: that sign is whether the direction into the
/// mate's face, across the edge, enters the own face's material against
/// its outward normal, decided at the same extent's reach
/// ([`geom_brep::enters_material_at_reach`]). Where either face is a cone at its apex, both are read along
/// the edge's ray ([`StarFace::normal_along`]).
fn edge_wedge<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    star: &Star<T>,
    k: usize,
    band: Band,
) -> Result<Option<bool>, SplitReduceError> {
    let vertex = star.vertex;
    let n = star.bounds.len();
    let (own, mate) = (&star.sectors[(k + n - 1) % n], &star.sectors[k]);
    let (own_face, own_at, mate_face, mate_at) = (own.face, own.at, mate.face, mate.at);
    let sliver = |diag| SplitReduceError::SliverSector {
        vertex,
        face: mate_face,
        reading: SectorReading::Escalated(diag),
    };
    let sector_surface = |f| body.proven_face(f).expect_described();
    let (s_own, s_mate) = (sector_surface(own_face), sector_surface(mate_face));
    let along = star.bounds[k].dir.get();
    let he = star.bounds[k].he;
    let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
    let Some(extent_read) = crate::edge_wedge_reach(body, edge, band) else {
        unreachable!("the star read {edge:?}'s departure off its certified carrier")
    };
    let extent = extent_read.bounds();
    // Both faces are read along the edge: at the vertex where each has a
    // tangent plane, and where either is a cone at its apex, whose normal
    // is constant along the ruling the edge leaves on and undefined at the
    // apex itself, at the edge's own middle, a point of both faces.
    let p = match (own_at, mate_at) {
        (StarFace::Tangent(_), StarFace::Tangent(_)) => body.resolve_vertex_point(vertex, Proven),
        _ => body
            .linked_edge(edge, EntityId::HalfEdge(he), "edge")
            .certified()
            .unwrap_or_else(|| unreachable!("the star read {edge:?} off its certified carrier"))
            .mid_point(),
    };
    let (n_own, n_mate) = (own_at.normal_along(along), mate_at.normal_along(along));
    let spline = [own, mate]
        .into_iter()
        .any(|s| matches!(s.carrier, SectorCarrier::Spline(_)));
    if spline {
        if spline_edge_smooth(body, he, (s_own, s_mate), extent, band)
            .map_err(|refused| refused.at(vertex, mate_face))?
        {
            return Ok(None);
        }
    } else {
        match geom_brep::classify_dihedral(s_own, s_mate, p, extent, band) {
            Ok(geom_brep::Dihedral::Tangent(_)) => return Ok(None),
            Ok(geom_brep::Dihedral::Corner(_)) => {}
            Err(escalation) => return Err(sliver(escalation.diag())),
        }
    }
    // The mate runs the edge backwards, so its face's interior lies at
    // `n_mate × (−along)` (interior-left, the orbit conventions in
    // `neighborhood`).
    let into_mate = along.cross(n_mate.vec());
    // Its Tangent is acted on, so it is decided against both bounds of
    // the reach ([`geom_brep::enters_material_at_reach`]).
    let arm = if spline {
        extent
    } else {
        geom_brep::folded_lever_arm(s_own, s_mate, p, extent)
    };
    match geom_brep::enters_material_at_reach(into_mate, n_own, arm, band) {
        Ok(EntersMaterial::Enters) => Ok(Some(true)),
        Ok(EntersMaterial::Exits) => Ok(Some(false)),
        // The same wedge over the same arm read transverse just above,
        // so only the two normal reads' rounding can land here; it reads
        // as smooth.
        Ok(EntersMaterial::Tangent) => Ok(None),
        Err(escalation) => Err(sliver(escalation.diag())),
    }
}

/// Why the wedge of an edge beside a spline wall was not read.
enum SplineWedge {
    /// Its dihedral reads in the band.
    Undecided(geom_core::Indeterminate),
    /// A wall has no one normal at the edge, or no image of it to read one
    /// at.
    NoNormal,
}

impl SplineWedge {
    /// The split's refusal at `vertex`, on `face`.
    fn at(self, vertex: VertexKey, face: crate::entity::FaceKey) -> SplitReduceError {
        match self {
            Self::Undecided(diag) => SplitReduceError::SliverSector {
                vertex,
                face,
                reading: SectorReading::Escalated(diag),
            },
            Self::NoNormal => SplitReduceError::TangencyUnsupported { face, vertex },
        }
    }
}

/// Whether the faces beside the edge under `he`, one of them a spline
/// wall, are tangent-continuous across it: [`edge_wedge`]'s question, read
/// by the seam's one dihedral reading ([`crate::pcurves::seam_reading`]),
/// each spline face at the edge's middle on its own chart.
fn spline_edge_smooth<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    he: HalfEdgeKey,
    (s_own, s_mate): (&geom::Surface<T>, &geom::Surface<T>),
    extent: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Result<bool, SplineWedge> {
    use crate::pcurves::{SeamUnread, seam_face, seam_reading};
    let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
    let curve = body
        .linked_edge(edge, EntityId::HalfEdge(he), "edge")
        .certified()
        .unwrap_or_else(|| unreachable!("the star read {edge:?} off its certified carrier"));
    let mate = body
        .mate(he)
        .unwrap_or_else(|| unreachable!("{edge:?} of the orbit has both its halves"));
    let side = |h, s| seam_face(body, h, s, Some(curve), band).ok_or(SplineWedge::NoNormal);
    let faces = [side(he, s_own)?, side(mate, s_mate)?];
    let middle = geom::mid_param(curve.params().0, curve.params().1);
    let tangent = geom_brep::Station::on(curve.carrier(), middle).tangent();
    match seam_reading(faces, curve.mid_point(), Some(tangent), extent, band) {
        Ok(geom_brep::DihedralClass::Smooth) => Ok(true),
        Ok(geom_brep::DihedralClass::Transverse) => Ok(false),
        Err(SeamUnread::Lever(e)) => Err(SplineWedge::Undecided(e.diag())),
        Err(SeamUnread::Crease(_) | SeamUnread::SmoothAtAFit) => Err(SplineWedge::NoNormal),
    }
}

/// **Where an `S`-ON-`S` entry with no corner goes** (module docs): to
/// `side`, where the face of each of `sectors`, the ones beside it, is on
/// that side of the plane or on it over its region, and none of its
/// bounds at the vertex was `read` across.
fn neighbours_side<T: Decide>(
    star: &Star<T>,
    sectors: &[usize],
    (faces, read): (&[SectorReach<T>], &[PlaneSide]),
    side: PlaneSide,
) -> Result<PlaneSide, SplitReduceError> {
    let n = star.sectors.len();
    for &k in sectors {
        let face = star.sectors[k].face;
        let refuse = |reading| SplitReduceError::SliverSector {
            vertex: star.vertex,
            face,
            reading,
        };
        // Every face beside the entry has to be on its neighbours' side, so
        // the first that is not refuses.
        faces[k].on_side(side).map_err(|off| {
            refuse(match off {
                OffSide::Across(margin) => SectorReading::FaceAcrossFromNeighbours { margin },
                OffSide::InBand(diag) => SectorReading::Escalated(diag),
                OffSide::Unproved(margin) => SectorReading::SideOfFaceUnproved { margin },
            })
        })?;
        let across = (0..n)
            .filter(|&j| star.sectors[j].face == face)
            .flat_map(|j| [j, (j + 1) % n])
            .any(|j| read[j] == side.opposite());
        if across {
            return Err(refuse(SectorReading::FaceAcrossItsEdge));
        }
    }
    Ok(side)
}

impl From<UncoveredFace> for SplitReduceError {
    fn from(UncoveredFace { face, why }: UncoveredFace) -> Self {
        Self::UncoveredFace { face, why }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entity::{FaceKey, VertexKey};
    use geom_core::{Point3, Sign, Tol};

    use PlaneSide::{Above as A, Below as B, On as O};

    /// One rule (b) row: a right prism over `profile` (x–y corners,
    /// z ∈ [0, 1]) whose corner `(apex, 1)` makes an edge along z in
    /// the split plane y = 1, taken with normal `normal · y`.
    struct Row {
        label: &'static str,
        profile: &'static [(f64, f64)],
        apex: f64,
        normal: f64,
        context: PlaneSide,
        convex: Option<bool>,
        verdict: PlaneSide,
    }

    /// Wedge touching y = 1 from above along its apex edge.
    const APEX_DOWN: &[(f64, f64)] = &[(3.0, 4.0), (6.0, 1.0), (9.0, 4.0)];
    /// Wedge touching y = 1 from below.
    const APEX_UP: &[(f64, f64)] = &[(3.0, -2.0), (9.0, -2.0), (6.0, 1.0)];
    /// A thin wedge leaning right: one flanking face's outward normal
    /// points up, the other's down, yet all its material is above.
    const LEANING: &[(f64, f64)] = &[(6.0, 1.0), (8.0, 4.0), (7.0, 4.0)];
    /// A block with a V-groove whose floor edge lies in y = 1.
    const GROOVE: &[(f64, f64)] = &[
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 2.0),
        (5.0, 2.0),
        (4.0, 1.0),
        (3.0, 2.0),
        (0.0, 2.0),
    ];
    /// The same groove leaning right: both its walls slope the same way.
    const LEANING_GROOVE: &[(f64, f64)] = &[
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 2.0),
        (5.0, 2.0),
        (4.0, 1.0),
        (4.5, 2.0),
        (0.0, 2.0),
    ];

    /// The ON entry at `(x, 1, 0)` whose edge runs to `(x, 1, 1)`, its
    /// neighbours' classes, its wedge, and its verdict.
    fn classify_apex(row: &Row) -> (PlaneSide, PlaneSide, Option<bool>, PlaneSide) {
        let tol = Tol::witness();
        let fx = crate::test_support_fixtures::prism::<f64>(row.profile, 1.0, tol);
        let operand = crate::test_support::finished("the fixture", fx.body.clone(), tol);
        let plane = crate::test_support_fixtures::split_plane(
            geom_core::Point3::new(0.0, 1.0, 0.0),
            geom_core::Vec3::new(0.0, row.normal, 0.0),
            tol,
        );
        let at = |z: f64| {
            let i = row
                .profile
                .iter()
                .position(|&(x, y)| x == row.apex && y == 1.0);
            let i = i.expect("the profile has the apex corner");
            if z == 0.0 { fx.bottom[i] } else { fx.top[i] }
        };
        let (base, far) = (at(0.0), at(1.0));
        let band = Band::linear(tol).unwrap();
        let (sides, _) = crate::vertex_sides(&operand, &plane, tol).unwrap();
        let tips = crate::sector_shape::SlitTips::of(&fx.body);
        let hood = super::super::neighborhood::classify(
            &fx.body,
            &plane,
            &sides,
            base,
            (&tips, &mut FaceClaims::new(&plane, band)),
            band,
        )
        .unwrap();
        let n = hood.classes.len();
        let k = hood
            .star
            .bounds
            .iter()
            .position(|b| b.real() && fx.body.half_edge_end(b.he) == Some(far))
            .expect("the in-plane edge is in the orbit");
        let convex = edge_wedge(&fx.body, &hood.star, k, band).unwrap();
        let classes = &hood.classes;
        (
            classes[(k + n - 1) % n],
            classes[(k + 1) % n],
            convex,
            classes[k],
        )
    }

    /// The derived rule (b) table (module docs), one fixture per row,
    /// both plane orientations: a convex in-plane edge goes with its
    /// neighbours, a reflex one to the opposite side.
    #[test]
    fn rule_b_derived_table() {
        const CONVEX: Option<bool> = Some(true);
        const REFLEX: Option<bool> = Some(false);
        #[rustfmt::skip]
        let rows = [
            Row { label: "wedge from above, +y", profile: APEX_DOWN, apex: 6.0, normal: 1.0, context: A, convex: CONVEX, verdict: A },
            Row { label: "wedge from above, -y", profile: APEX_DOWN, apex: 6.0, normal: -1.0, context: B, convex: CONVEX, verdict: B },
            Row { label: "wedge from below, +y", profile: APEX_UP, apex: 6.0, normal: 1.0, context: B, convex: CONVEX, verdict: B },
            Row { label: "wedge from below, -y", profile: APEX_UP, apex: 6.0, normal: -1.0, context: A, convex: CONVEX, verdict: A },
            Row { label: "leaning wedge, +y", profile: LEANING, apex: 6.0, normal: 1.0, context: A, convex: CONVEX, verdict: A },
            Row { label: "groove floor, +y", profile: GROOVE, apex: 4.0, normal: 1.0, context: A, convex: REFLEX, verdict: B },
            Row { label: "groove floor, -y", profile: GROOVE, apex: 4.0, normal: -1.0, context: B, convex: REFLEX, verdict: A },
            Row { label: "leaning groove floor, +y", profile: LEANING_GROOVE, apex: 4.0, normal: 1.0, context: A, convex: REFLEX, verdict: B },
        ];
        for row in &rows {
            let (prev, next, convex, verdict) = classify_apex(row);
            assert_eq!(
                (prev, next),
                (row.context, row.context),
                "{}: context",
                row.label
            );
            assert_eq!(convex, row.convex, "{}: wedge", row.label);
            assert_eq!(verdict, row.verdict, "{}: verdict", row.label);
        }
    }

    /// Mixed neighbours take `Below` whatever the edge: a brick's edge
    /// through which the plane y = z cuts, in both orientations.
    #[test]
    fn rule_b_mixed_context_goes_below() {
        let tol = Tol::witness();
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let body = crate::test_support::finished("the body", body, tol);
        let band = Band::linear(tol).unwrap();
        let h = core::f64::consts::FRAC_1_SQRT_2;
        let point = |v: VertexKey| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let at = |x: f64| {
            body.vertices()
                .find(|&(k, _)| {
                    let p = point(k);
                    (p.x, p.y, p.z) == (x, 0.0, 0.0)
                })
                .unwrap()
                .0
        };
        let (base, far) = (at(0.0), at(1.0));
        for s in [1.0, -1.0] {
            let plane = crate::test_support_fixtures::split_plane(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, s * h, -s * h),
                tol,
            );
            let (sides, _) = crate::vertex_sides(&body, &plane, tol).unwrap();
            let entries =
                super::super::classify_neighborhood(&body, &plane, &sides, base, band).unwrap();
            let n = entries.len();
            let k = entries
                .iter()
                .position(|e| body.half_edge_end(e.he) == Some(far))
                .unwrap();
            let pair = (entries[(k + n - 1) % n].class, entries[(k + 1) % n].class);
            assert!(matches!(pair, (A, B) | (B, A)), "s = {s}: context {pair:?}");
            assert_eq!(entries[k].class, PlaneSide::Below, "s = {s}");
        }
    }

    /// **A divider whose descent read nothing past its tie goes by the
    /// claim over its face; one that rides the plane goes with its
    /// corner.** On the oblique rim's straight wall corner, with the
    /// divider On between two bounds on one side:
    ///
    /// - against the wall's tangent plane there, the wall lies Below or on
    ///   it over its region: the unresolved divider goes Below with Below
    ///   neighbours, and refuses with Above ones, the wall's far points
    ///   standing across;
    /// - against a tilted plane that crosses the wall, it refuses with
    ///   either, by a point known across or by a range not shown to stay:
    ///   the second order it lacks is not supplied by convention;
    /// - the riding divider goes with its bounds at each.
    #[test]
    fn an_unresolved_divider_goes_by_the_claim_over_its_face() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, wall, vertex) =
            crate::test_support_fixtures::oblique_rim_wall_from::<f64>(0.3, 1.0);
        let star = Star::walk(
            &body,
            vertex,
            &crate::sector_shape::SlitTips::default(),
            band,
        )
        .unwrap();
        let n = star.bounds.len();
        let k = (0..n)
            .find(|&k| !star.bounds[k].real() && star.sectors[k].face == wall)
            .expect("the wall's straight corner holds a divider");
        let at = body.resolve_vertex_point(vertex, Proven);
        let tangent = star.sectors[k].at.tangent();
        for (label, normal, stays) in [
            ("tangent", tangent, Some(B)),
            ("crossing", geom_core::Vec3::new(1.0, 2.0, 3.0), None),
        ] {
            let plane = crate::test_support_fixtures::split_plane(at, normal, Tol::witness());
            let claims = &mut FaceClaims::new(&plane, band);
            let faces: Vec<_> = (0..n)
                .map(|j| SectorReach::of(&body, &star, j, claims, band).unwrap())
                .collect();
            for side in [A, B] {
                let read = |unresolved: bool| {
                    let mut classes = vec![side; n];
                    classes[k] = O;
                    let mut ties = vec![false; n];
                    ties[k] = unresolved;
                    let read = classes.clone();
                    apply_rule_b(&body, &star, (&mut classes, &ties), (&faces, &read), band)
                        .map(|()| classes[k])
                };
                assert_eq!(
                    read(false).ok(),
                    Some(side),
                    "{label}: a riding divider goes with its bounds"
                );
                let got = read(true);
                if stays == Some(side) {
                    assert_eq!(got.ok(), Some(side), "{label}: its wall is on that side");
                } else {
                    assert!(
                        matches!(
                            got,
                            Err(SplitReduceError::SliverSector {
                                reading: SectorReading::FaceAcrossFromNeighbours { .. }
                                    | SectorReading::SideOfFaceUnproved { .. },
                                ..
                            })
                        ),
                        "{label}, neighbours {side:?}: {got:?}"
                    );
                }
            }
        }
    }

    /// Consecutive ON entries are the loud invariant failure, never a
    /// silent walk-on.
    #[test]
    fn consecutive_on_refuses() {
        let mut e = [O, O, B];
        let (body, star) = corner_star();
        let band = Band::linear(Tol::witness()).unwrap();
        let faces = corner_faces(&body, &star, &corner_plane((0.0, 0.0, 1.0)), band);
        let read = e;
        let err =
            apply_rule_b(&body, &star, (&mut e, &[false; 3]), (&faces, &read), band).unwrap_err();
        assert!(matches!(err, SplitReduceError::ConsecutiveOnSectors { .. }));
    }

    // ============ The lever arm may not be under-claimed ============

    /// The unit cube's corner at the origin (faces x = 0, y = 0, z = 0,
    /// each reaching √2 from it) and its orbit.
    fn cube_corner() -> (Body<f64>, VertexKey) {
        let body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let vertex = body
            .vertices()
            .map(|(k, _)| k)
            .find(|&v| {
                body.resolve_vertex_point(v, Proven)
                    .equals_exactly(Point3::origin())
            })
            .expect("the cube has a corner at the origin");
        (body, vertex)
    }

    fn corner_plane(n: (f64, f64, f64)) -> SplitPlane<f64> {
        let l = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt();
        crate::test_support_fixtures::split_plane(
            Point3::origin(),
            geom_core::Vec3::new(n.0 / l, n.1 / l, n.2 / l),
            Tol::witness(),
        )
    }

    /// The cube corner's star: three convex sectors, no dividers.
    fn corner_star() -> (Body<f64>, Star<f64>) {
        let (body, vertex) = cube_corner();
        let star = Star::walk(
            &body,
            vertex,
            &crate::sector_shape::SlitTips::default(),
            Band::linear(Tol::witness()).unwrap(),
        )
        .unwrap();
        (body, star)
    }

    /// Each sector's face of `star`, its claim asked against `plane`.
    fn corner_faces(
        body: &Body<f64>,
        star: &Star<f64>,
        plane: &SplitPlane<f64>,
        band: Band,
    ) -> Vec<SectorReach<f64>> {
        let claims = &mut FaceClaims::new(plane, band);
        (0..star.sectors.len())
            .map(|k| SectorReach::of(body, star, k, claims, band).unwrap())
            .collect()
    }

    /// A refusal's ending is the split's lever alone, after a payload
    /// that is not the poisoned-margin sentence.
    fn ends_in_the_lever(label: &str, e: &SplitReduceError) {
        let text = e.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.ends_with(&format!(
                ". Recourse: {}",
                super::super::SPLIT_COINCIDENCE_RECOURSE
            )),
            "{label}: the lever alone: {text}"
        );
        assert!(
            !text.contains("invalid"),
            "{label}: a reading, not poison: {text}"
        );
    }

    /// **A face extent decided zero is a kernel bug.** `sector_shape`
    /// decides each sector's shorter chord past the band before rule (a),
    /// and the extent bounds it; handed a band whose zero holds the cube's
    /// √2 extent directly, rule (a) panics naming the face and margin.
    #[test]
    #[should_panic(expected = "decided zero (margin 1.414")]
    fn a_face_extent_decided_zero_panics() {
        let (body, star) = corner_star();
        let band = Band::new(2.0, 4.0).unwrap();
        let plane = corner_plane((0.0, 0.0, 1.0));
        let _ = apply_rule_a(
            &body,
            &plane,
            &star,
            (&mut [PlaneSide::On; 3], &mut FaceClaims::new(&plane, band)),
            band,
        );
    }

    /// The diagonal normals: each lies at 45° to two of the corner's faces
    /// and square to the third.
    const DIAGONALS: [(f64, f64, f64); 12] = [
        (1.0, 1.0, 0.0),
        (1.0, -1.0, 0.0),
        (-1.0, 1.0, 0.0),
        (-1.0, -1.0, 0.0),
        (1.0, 0.0, 1.0),
        (1.0, 0.0, -1.0),
        (-1.0, 0.0, 1.0),
        (-1.0, 0.0, -1.0),
        (0.0, 1.0, 1.0),
        (0.0, 1.0, -1.0),
        (0.0, -1.0, 1.0),
        (0.0, -1.0, -1.0),
    ];

    /// The sense escalation a face claimed in the plane with an arm too
    /// short to read its sense: the nonzero gate's rejection, carrying the
    /// margin it decided zero, `±√½·√2 = ±1` for a face at 45° to the
    /// plane, or 0 for the face square to it, which at this band is within
    /// it at every point too.
    fn too_short_to_read(
        (body, normal): (&Body<f64>, (f64, f64, f64)),
        label: &str,
        e: &SplitReduceError,
    ) {
        let SplitReduceError::SliverSector {
            face,
            reading: SectorReading::Escalated(diag),
            ..
        } = e
        else {
            panic!("{label}: {e:?}");
        };
        let Ok(geom::Surface::Plane { frame, .. }) = body.proven_face(*face).surface() else {
            panic!("{label}: the cube's face is a plane")
        };
        let n = geom_core::Vec3::new(normal.0, normal.1, normal.2).normalize();
        // The face square to the plane reads 0; one at 45° to it, `±1`.
        let want = if frame.axis().dot(n).abs() < 0.5 {
            0.0
        } else {
            1.0
        };
        assert_eq!(
            diag.predicate,
            geom_brep::EntersRead::Enters.erased(),
            "{label}"
        );
        assert_eq!(
            diag.margin.rejected_sign(),
            Some(Sign::Zero),
            "{label}: the gate's rejection of a decided zero"
        );
        let geom_core::ErrorTextReading::Value(m) = diag.margin.diagnostic_f64_for_error_text()
        else {
            panic!("{label}: a point margin: {diag:?}");
        };
        assert!(
            (m.abs() - want).abs() <= 1e-15,
            "{label}: the margin {m}, where {want} is the face's"
        );
        assert!(
            e.render(geom_brep::recourse::Reading::Build)
                .contains("within the zero band"),
            "{label}: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
        ends_in_the_lever(label, e);
    }

    /// **A plane face decided parallel to the plane has no `Tangent`
    /// sense.** At K < √2 a face can read both parallel and square to the
    /// plane over one arm: the corner's faces reach √2, and at 45° the
    /// sine and the cosine there are both 1, inside a zero band of 1.1
    /// whose escalation threshold 1.3 the extent passes. Rule (a) reads
    /// the sense from the parallel verdict, so it refuses through the
    /// nonzero gate, keeping the margin, at every diagonal normal.
    #[test]
    fn a_plane_face_too_short_to_read_its_sense_escalates_its_zero() {
        let (body, star) = corner_star();
        let band = Band::new(1.1, 1.3).unwrap();
        for n in DIAGONALS {
            let label = format!("normal {n:?}");
            let plane = corner_plane(n);
            match apply_rule_a(
                &body,
                &plane,
                &star,
                (&mut [PlaneSide::On; 3], &mut FaceClaims::new(&plane, band)),
                band,
            ) {
                Err(e) => too_short_to_read((&body, n), &label, &e),
                Ok(_) => panic!("{label}: answered"),
            }
        }
    }

    /// **An entry with no corner goes with its neighbours only by the claim
    /// over each face beside it.** The cube's corner against its face
    /// `x = 0`, whose neighbours `y = 0` and `z = 0` stand on `+x` or on
    /// the plane: read as if two of them met at a smooth edge,
    ///
    /// - with neighbours on `+x`, the entry goes there;
    /// - with neighbours across, it refuses at a face's far corner, 1 off
    ///   the plane;
    /// - with neighbours on `+x` and a bound of one face read across from
    ///   its claim, it refuses.
    #[test]
    fn an_entry_with_no_corner_goes_by_the_claims_beside_it() {
        let (body, star) = corner_star();
        for zero in [1e-12, 1e-9, 1e-6] {
            let band = Band::new(zero, 10.0 * zero).unwrap();
            for (s, material) in [(1.0, A), (-1.0, B)] {
                let label = format!("zero {zero:e}, normal {s}·x");
                let faces = corner_faces(&body, &star, &corner_plane((s, 0.0, 0.0)), band);
                let beside: Vec<usize> = (0..3)
                    .filter(|&k| star.sectors[k].at.tangent().x == 0.0)
                    .collect();
                assert_eq!(beside.len(), 2, "{label}: two faces square to the plane");
                let go = |side, read: [PlaneSide; 3]| {
                    neighbours_side(&star, &beside, (&faces, &read), side)
                };
                let read = [material; 3];
                assert_eq!(go(material, read).ok(), Some(material), "{label}");
                let e = go(material.opposite(), [O; 3]).unwrap_err();
                let SplitReduceError::SliverSector {
                    reading: SectorReading::FaceAcrossFromNeighbours { margin },
                    ..
                } = e
                else {
                    panic!("{label}: across from its faces: {e:?}")
                };
                assert_eq!(margin, geom_core::MarginDiag::value(s), "{label}");
                ends_in_the_lever(&label, &e);
                let mut torn = read;
                torn[beside[0]] = material.opposite();
                let e = go(material, torn).unwrap_err();
                assert!(
                    matches!(
                        e,
                        SplitReduceError::SliverSector {
                            reading: SectorReading::FaceAcrossItsEdge,
                            ..
                        }
                    ),
                    "{label}: {e:?}"
                );
                ends_in_the_lever(&label, &e);
            }
        }
    }

    /// **A bound read across refuses in whichever sector of the face it
    /// is.** The cube's corner with two of its sectors named one face, as a
    /// face that meets a vertex twice has them: the entry stands beside the
    /// first, and the bound read across is the one the first does not have.
    #[test]
    fn a_face_across_its_edge_in_another_of_its_sectors_refuses() {
        let (body, mut star) = corner_star();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let faces = corner_faces(&body, &star, &corner_plane((1.0, 0.0, 0.0)), band);
        let beside = (0..3)
            .find(|&k| star.sectors[k].at.tangent().x == 0.0)
            .expect("the corner has a face square to the plane");
        let other = (beside + 2) % 3;
        star.sectors[other].face = star.sectors[beside].face;
        let go = |read: [PlaneSide; 3]| neighbours_side(&star, &[beside], (&faces, &read), A);
        assert_eq!(go([A; 3]).ok(), Some(A), "no bound across");
        let mut read = [A; 3];
        read[other] = B;
        let got = go(read);
        assert!(
            matches!(
                got,
                Err(SplitReduceError::SliverSector {
                    reading: SectorReading::FaceAcrossItsEdge,
                    ..
                })
            ),
            "{got:?}"
        );
    }

    /// **Every face beside an entry is asked, and not the first alone.** The
    /// cube's corner against the plane that leans off its face `x = 0` into
    /// the cube along `y`: of the two faces square to `x = 0`, `y = 0` is on
    /// one side of the plane and `z = 0` reaches across it. Whichever comes
    /// first, the one across refuses.
    #[test]
    fn every_face_beside_an_entry_is_asked_for_its_side() {
        let (body, star) = corner_star();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let faces = corner_faces(&body, &star, &corner_plane((1.0, -0.5, 0.0)), band);
        let square_to = |pick: fn(geom_core::Vec3<f64>) -> f64| {
            (0..3)
                .find(|&k| pick(star.sectors[k].at.tangent()) != 0.0)
                .expect("the corner has a face square to each axis")
        };
        let (within, across) = (square_to(|n| n.y), square_to(|n| n.z));
        for beside in [[within, across], [across, within]] {
            let got = neighbours_side(&star, &beside, (&faces, &[O; 3]), A);
            assert!(
                matches!(
                    got,
                    Err(SplitReduceError::SliverSector {
                        face,
                        reading: SectorReading::FaceAcrossFromNeighbours { .. },
                        ..
                    }) if face == star.sectors[across].face
                ),
                "{beside:?}: {got:?}"
            );
        }
        let alone = neighbours_side(&star, &[within], (&faces, &[O; 3]), A);
        assert_eq!(alone.ok(), Some(A), "the face within is on its side");
    }

    /// **A face whose side of the plane is in band is on neither side.** The
    /// cube's corner against the plane that leans off its face `x = 0` into
    /// the cube along `y` by five times the band's zero over an edge: the
    /// face `z = 0` reaches across by that much, and refuses on its own
    /// claim's reading.
    #[test]
    fn a_face_whose_side_is_in_band_takes_no_side() {
        let (body, star) = corner_star();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let faces = corner_faces(&body, &star, &corner_plane((1.0, -5e-9, 0.0)), band);
        let across = (0..3)
            .find(|&k| star.sectors[k].at.tangent().z != 0.0)
            .expect("the corner has a face square to z");
        let got = neighbours_side(&star, &[across], (&faces, &[O; 3]), A);
        let Err(SplitReduceError::SliverSector {
            reading: SectorReading::Escalated(diag),
            ..
        }) = got
        else {
            panic!("{got:?}")
        };
        let geom_core::ErrorTextReading::Value(m) = diag.margin.diagnostic_f64_for_error_text()
        else {
            panic!("a point margin: {diag:?}");
        };
        assert!((m.abs() - 5e-9).abs() < 1e-12, "{diag:?}");
    }

    /// **Two faces in the plane that hold their material on both sides of
    /// it disagree**, and the split refuses rather than let the later one
    /// win: a flat tetrahedron a tenth of the band's zero high, against the
    /// plane of its base, at a corner of the base.
    #[test]
    fn two_faces_in_the_plane_on_both_sides_of_it_refuse() {
        let tol = Tol::witness();
        let high = 1e3 * tol.eps();
        let band = Band::new(10.0 * high, 100.0 * high).unwrap();
        let base = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
        let pose = crate::test_support_meeting::Pose::turn("home", [0.0, 0.0, 1.0], 0.0, [0.0; 3]);
        let body = crate::test_support_meeting::posed_pyramid(&base, [0.6, 0.6, high], &pose, tol);
        let vertex = body
            .vertex_points()
            .find(|(_, p)| p.equals_exactly(Point3::origin()))
            .unwrap()
            .0;
        let tips = crate::sector_shape::SlitTips::default();
        let star = Star::walk(&body, vertex, &tips, band).unwrap();
        let plane = corner_plane((0.0, 0.0, 1.0));
        let n = star.bounds.len();
        let got = apply_rule_a(
            &body,
            &plane,
            &star,
            (&mut vec![O; n], &mut FaceClaims::new(&plane, band)),
            band,
        );
        assert!(
            matches!(
                got,
                Err(SplitReduceError::SliverSector {
                    reading: SectorReading::InPlaneFacesDisagree,
                    ..
                })
            ),
            "{got:?}"
        );
    }

    /// **A sector reading whose margin could not be read ends in the
    /// lever and the unreadable-margin note**; every other reading ends in
    /// the lever alone. The poisoned margin is the funnel's own, from a
    /// NaN; the split reads it at the operation.
    #[test]
    fn a_poisoned_sector_reading_adds_its_note_to_the_lever() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let poisoned =
            geom_core::k_stats::decide(crate::SplitFaceRead::Coplanar, Margin::of(f64::NAN), band)
                .unwrap_err();
        assert!(poisoned.source().margin.is_invalid());
        let lever = format!("Recourse: {}", super::super::SPLIT_COINCIDENCE_RECOURSE);
        let noted = geom_core::lever_recourse(
            super::super::SPLIT_COINCIDENCE_RECOURSE,
            Some(geom_core::UNREADABLE_MARGIN_NOTE),
        );
        let read =
            geom_core::k_stats::decide(crate::SplitFaceRead::Coplanar, Margin::of(5e-9), band)
                .unwrap_err();
        for (label, reading, want) in [
            (
                "poisoned",
                SectorReading::Escalated(poisoned.erased()),
                &noted,
            ),
            ("in band", SectorReading::Escalated(read.erased()), &lever),
            (
                "across from its neighbours",
                SectorReading::FaceAcrossFromNeighbours {
                    margin: geom_core::MarginDiag::value(-0.5),
                },
                &lever,
            ),
            (
                "its side not proved",
                SectorReading::SideOfFaceUnproved {
                    margin: geom_core::MarginDiag::value(-0.5),
                },
                &lever,
            ),
            ("across its edge", SectorReading::FaceAcrossItsEdge, &lever),
            ("two faces", SectorReading::InPlaneFacesDisagree, &lever),
        ] {
            assert_eq!(&reading.ending(), want, "{label}");
            let text = SplitReduceError::SliverSector {
                vertex: VertexKey::default(),
                face: FaceKey::default(),
                reading,
            }
            .render(geom_brep::recourse::Reading::Build);
            assert!(text.ends_with(want.as_str()), "{label}: {text}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod edge_view_review_probes {
    use crate::entity::EntityId;
    use crate::geometry::CurveKey;
    use crate::test_support_fixtures::declined_cube;
    use geom_core::Tol;

    /// Claim 3: a torn curve link is not read as an answer by `straight`.
    #[test]
    fn straight_panics_on_a_torn_curve_link() {
        let mut body = declined_cube::<f64>(Tol::witness()).body;
        let edge = body.edges().next().unwrap().0;
        assert!(super::straight(&body, edge), "a cube edge is straight");
        body.get_edge_mut(edge).unwrap().curve = CurveKey::default();
        let msg = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = super::straight(&body, edge);
        }));
        assert!(
            msg.contains(&format!("{}'s curve names", EntityId::Edge(edge))),
            "{msg}"
        );
    }

    /// Claim 1/2: the doors' miss behaviour.
    #[test]
    fn doors_miss_as_documented() {
        let body = declined_cube::<f64>(Tol::witness()).body;
        let stale = crate::entity::EdgeKey::default();
        assert!(body.edge(stale).is_none());
        assert!(
            body.stored_curve(stale).is_err(),
            "stored_curve stays typed"
        );
        let he = body.half_edges().next().unwrap().0;
        let msg = crate::surgery::tests::panic_message(|| {
            let _ = body.linked_edge(stale, EntityId::HalfEdge(he), "edge");
        });
        assert!(
            msg.contains(&format!("{}", EntityId::HalfEdge(he))),
            "{msg}"
        );
        let msg = crate::surgery::tests::panic_message(|| {
            let _ = body.proven_edge(stale);
        });
        assert!(msg.contains(&format!("{}", EntityId::Edge(stale))), "{msg}");
    }

    /// `validate::wraps` is tier 2's reading too (`closed_by_tier`
    /// through `wrap_tips`), on a body tier 1 may refuse: a torn curve
    /// link reads "not a wrap" there, and tier 1 reports the link.
    #[test]
    fn wraps_reads_a_torn_curve_link_as_no() {
        let mut body = declined_cube::<f64>(Tol::witness()).body;
        let edge = body.edges().next().unwrap().0;
        body.get_edge_mut(edge).unwrap().curve = CurveKey::default();
        assert!(
            !crate::validate::wraps(&body, edge),
            "no wrap, and no panic"
        );
        assert!(
            crate::validate::validate_closed(&body).is_err(),
            "tier 1 reports the torn link"
        );
    }
}
