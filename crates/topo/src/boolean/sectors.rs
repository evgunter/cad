//! Vertex-vertex classification, part 1: the typed sector arrays and
//! the all-pairs intersecting-sector search (Programs 15.7–15.9
//! re-derived under OUR conventions — nothing sign-copied).
//!
//! # Sector representation (derived, PR 2's geometry reused)
//!
//! The orbit visits half-edges leaving the base vertex CW-from-outside;
//! the sector after orbit edge `he_i` (the corner of
//! `face(loop(mate(he_i)))`) sweeps CCW around that face's outward
//! normal **from `dir(he_{i+1})` to `dir(he_i)`**. We store each sector
//! with explicit `start`/`end` bound VECTORS (start = the CCW-first
//! bound = the next orbit half-edge's departure: a line's chord, a
//! curved edge's tangent at the vertex), so `sectors[k].start ==
//! sectors[k+1].end` — the shared-bound chain the reclassification
//! neighbor propagation walks. The sectors are the vertex's star's
//! ([`crate::star::Star`], read by [`BoolSector::of_star`]): a wide
//! (≥ 180°) corner is cut at an interior direction there (PR 2's
//! derivation: the cone argument needs < 180°), one walk for both verbs.
//!
//! A corner at a cone's APEX has no tangent plane and is no planar
//! wedge: it is a fan of the cone's rulings, from one bound's ruling
//! round the axis to the other's ([`StarFace::Apex`]). Its bounds are
//! still rulings stored as `start`/`end` vectors, chained as above, but
//! "convex" is read round the axis, not in a plane: the star cuts the
//! corner under a half-turn and at each extremal ruling of the datums it
//! is refined against that lies inside it ([`crate::star::Star::refine`]),
//! so that across each sub-sector each datum's side along its rulings is
//! monotone, and its middle is the ruling halfway round
//! ([`BoolSector::middle`]), not its bounds' sum. The pierce reads such
//! a sector through its apex arms; the vertex–vertex lane's pair search
//! reads it through the fan arms ([`super::fan`]), and a reader with no
//! fan arm refuses by name ([`BoolSector::plane`]).
//!
//! # Side codes (the F3 chain — the 15.7 sign resolution)
//!
//! A bound's code against the other sector's face is read as its
//! [`BoundSupport`] allows ([`datum_code`]): a line edge at its far vertex, in
//! metres; a curved edge and a bisector through
//! [`geom_brep::enters_material`]: `Enters ⇒ In`, `Exits ⇒ Out`,
//! `Tangent ⇒ On` in the sector passes; the vertex-on-face pass reads a
//! conic's `Tangent` against a plane face by its bend ([`pierce_side`]).
//! Program 15.7's printed `IN = +1` (positive dot ⇒ IN)
//! is coherent only for inward normals; under TOG §2's (and our)
//! outward normals the derived mapping is the opposite — mirror-pinned
//! by `mirror_check_side_codes`.
//!
//! # Intersection test (15.9 re-derived)
//!
//! Pair (a, b) intersects iff the face-plane intersection direction
//! `±(n_a × n_b)` lies within both (convex) sectors — `within` =
//! both boundary triples `(start × dir)·n`, `(dir × end)·n` not
//! definitely negative (a Zero graze counts as within: boundary hits
//! are exactly what must flow into the ON machinery) — and neither
//! sector's two side codes read one definite side of the other's plane
//! ([`one_side`]). `within` reads the line's side of each bound at that
//! bound's reach ([`within_reaching`]), the length its code reads the
//! bound at, so a line beside a long bound is decided as its code is
//! however short the sector's other bound; where the two still differ
//! (a curved bound's code reads the edge, `within` its tangent) a
//! crossing pair sides with the codes, because they are what the germ
//! machinery consumes. The coplanar test reads the normals at the
//! sector's arm, because a coplanar pair never reads its codes: it goes
//! to the coincidence lump (`recl`), which reads a glued pair through
//! its record and refuses an unglued one on the sector's own bounds.
//! Coplanar pairs
//! (`n_a × n_b` ≈ 0) go to `sector_overlap` — the unprinted procedure,
//! designed here: overlap iff some bound of one lies strictly within
//! the other, or the two sectors' bounds are pairwise parallel (the
//! identical / identical-reversed region cases). Where either of two
//! bounds read against each other has a curve behind it, the one is read
//! against the other's wall where it has one, else by its direction
//! charged for the two bends; two straight bounds by direction. So two
//! sectors sharing a bound direction overlap where one curve leaves the
//! vertex inside the other's corner, in a crescent from the vertex, and
//! two sharing a straight bound, or two curves leaving along each other,
//! only touch. Where that reading ties on a pair of bounds with no wall
//! (an ellipse's) between two plane faces, [`sector_overlap`] reads the
//! crescent one order down from the bends; a bound with no bend to read
//! (a spline's) reads none there, and non-plane faces never reach that
//! reading. The faces' senses play no part.

use crate::sector_shape::WithinSectorRead;
use geom_brep::LeverBounds;
#[cfg(test)]
use geom_brep::enters_material;
use geom_brep::{EntersMaterial, OutwardNormal, PlaneDesc};
use geom_core::k_stats::{self, Wanting};
use geom_core::ladder::{
    Answering, Climb, Refusal, Rung, climb, climb_agreeing, climb_any, climb_every,
};
use geom_core::scalar_map::MapScalar as _;
use geom_core::{Band, Decide, Decided, Held, Lever, Margin, Point3, Sign, SizedPass, Vec3};
use std::collections::{BTreeMap, BTreeSet};

use super::refusal_routes::{AskedReading, BOUNDS_PARALLEL, Parallelism};
use super::{BooleanDecision, BooleanError, Coincide, DeclarationRead, Operand, SideCode};
use crate::body::Body;
use crate::chord_join::StaleSite;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::live::{Proven, proven};
use crate::sector_face::{ConeApex, SectorFaceError};
use crate::sector_shape::SlitTips;
use crate::star::{Around, Datum, Star, StarFace, StarFault};
use crate::validate::decide;
use geom_brep::sector_shape::SectorFault;

use crate::bound_side::Descent;
pub(super) use crate::bound_side::{BoundCarriers, BoundCurve, ChartLever};

/// A partner vertex's face, as a bound's record names it
/// ([`BoundCurve::recorded`]): the operand it is in, and its key there.
pub(super) type PartnerFace = (Operand, FaceKey);
use crate::bound_side::{
    BoundSideFault, BoundSideRead, ChargeLever, FaceDatum, FirstOrder, ReadFault, Side,
};
pub(super) use crate::bound_side::{BoundSupport, FaceBend, FaceShape, sagitta_charge};
use crate::link::metric::Reading;

geom_core::decisions! {
    /// How the corners two faces leave at one vertex meet.
    pub enum SectorPairRead {
        /// Two coplanar corners overlap, asked of their bounds and, where
        /// those tie, of the crescents between them.
        Overlap,
        /// Some pair of two corners' bounds opens a crescent, asked of every
        /// tied pair together.
        CrescentOpens,
        /// Which side of a corner's wall a direction is on.
        Wall,
        /// A tied germ is in the face's plane.
        GermTiePlane,
        /// A bound bends into the corner.
        RunsIntoBend,
        /// A touching pair lies across the crescent.
        CrescentAcross,
        /// Two corners share a crescent.
        Crescent,
        /// A run is within half a turn.
        RunAhead,
        /// A cut leaves along a bound.
        CutOnRay,
        /// Which side of a face a bound leaves to.
        DepartureSense,
        /// Which side of a face's carrier an edge leaves to, past its
        /// meeting with it.
        FaceDeparture,
        /// Which side of the wall through a bound an edge leaves to, past
        /// its meeting with it.
        WallDeparture,
        /// Two of one vertex's bounds are along one ray.
        BoundsParallel,
        /// Two solids' edges are along one ray.
        EdgesCollinear,
        /// An end of one edge is apart from the end of another that a run
        /// they share brings it to, asked of both ends together.
        EndsApart,
    }
}

geom_core::decisions! {
    /// How a corner of a face pair whose contact the door read as
    /// declared, a tangency or a junction, lies against the other solid.
    pub enum DeclaredSectorRead {
        /// Two tangent faces face one way.
        LumpSenses,
        /// Which side of the locus a bound leaves to.
        BoundSideOfLocus,
        /// A junction is at the vertex.
        JunctionSite,
        /// A bound rides the rim at the junction.
        JunctionBoundRidesRim,
    }
}

geom_core::decisions! {
    /// The sector readings that ask no question of their own.
    pub enum SectorUnaskedRead {
        /// A divider's section passes the vertex, along the divider or
        /// against it: undecided, the divider has no section and its side
        /// is the charged reading's.
        DividerSection,
        /// A departure rises off the face: undecided, the arm's gate
        /// quotes it and is raised under the arm's question.
        EntersRise,
    }
}

/// Each reading asks one coincidence of the two solids.
impl super::refusal_routes::OneQuestion for SectorPairRead {
    fn question(self) -> BooleanDecision {
        let which = match self {
            Self::Overlap
            | Self::CrescentOpens
            | Self::Wall
            | Self::RunsIntoBend
            | Self::CrescentAcross
            | Self::Crescent
            | Self::RunAhead
            | Self::CutOnRay
            | Self::BoundsParallel
            | Self::WallDeparture => Coincide::Sectors,
            Self::GermTiePlane => Coincide::EdgeOnPlane,
            Self::DepartureSense | Self::FaceDeparture => Coincide::SectorSide,
            Self::EdgesCollinear | Self::EndsApart => Coincide::EdgeOnEdge,
        };
        BooleanDecision::Coincidence(which, DeclarationRead::Moot)
    }
}

impl super::refusal_routes::CoincidenceQuestion for DeclaredSectorRead {
    fn coincidence(self) -> Coincide {
        match self {
            Self::LumpSenses | Self::BoundSideOfLocus => Coincide::TangentSide,
            Self::JunctionSite | Self::JunctionBoundRidesRim => Coincide::Rim,
        }
    }
}

/// One (convex) sector of a vertex neighborhood.
#[derive(Clone, Debug)]
pub(in crate::boolean) struct BoolSector<T: geom_core::Real> {
    /// The orbit half-edge the sector follows (CW-after `he`).
    pub he: HalfEdgeKey,
    /// CCW-first bound direction (the next orbit half-edge's departure,
    /// or a bisector).
    pub start: Vec3<T>,
    /// CCW-last bound direction (this entry's own half-edge's departure,
    /// or a bisector).
    pub end: Vec3<T>,
    /// What stands behind `start`: how its side of a plane is read.
    pub start_reach: BoundSupport<T>,
    /// What stands behind `end`.
    pub end_reach: BoundSupport<T>,
    /// The sector's face.
    pub face: FaceKey,
    /// What the face is at the base vertex ([`crate::sector_face::resolve`]): its
    /// tangent plane's outward unit normal, minted once from the CHART
    /// normal and the face's `sense` bit (S10), or a cone's apex, read
    /// as its rulings. Consumers pair a normal with the stored orbit
    /// order and must NOT re-apply the sense — the type says the sense
    /// is in.
    pub at_vertex: StarFace<T>,
    /// How the face bends at the base vertex: what a bound tied with its
    /// tangent plane is read against one order down.
    pub bend: FaceBend<T>,
    /// The metering arm: the shorter of its bounds' reaches, in metres.
    pub arm: Lever<T>,
    /// What stands behind the bounds and the face on the body: the
    /// bounds' edges and the face's carrier, which a bound's departure
    /// is read on ([`bound_code`]). `None` on a sector built by hand.
    pub carried: Option<std::sync::Arc<BoundCarriers<T, PartnerFace>>>,
}

impl<T: Decide> BoolSector<T> {
    /// Whether the glue's record puts this bound's edge on a face of the
    /// other solid ([`BoundCurve::recorded`]).
    pub(super) fn recorded(&self, which: Which) -> bool {
        let edge = self.carried.as_deref().and_then(|c| match which {
            Which::Start => c.start.as_ref(),
            Which::End => c.end.as_ref(),
        });
        edge.is_some_and(|edge| !edge.recorded.is_empty())
    }
}

impl<T: crate::props::AtRestPolicy> BoolSector<T> {
    /// **The star's sectors, as the pair algebra reads them**: sector `k`
    /// between bound `k`, its end, and bound `k + 1`, its start. Each bound
    /// and the sector's lever are read through the star's seam
    /// ([`crate::star::Bound::support`], the sector's `seam`),
    /// which the bound-side unit retires. `partners` answers a face of this
    /// body with what the partner vertex's faces are glued to it as, which an
    /// edge of that face holds ([`PartnerGlue`]); `None` where there is no
    /// partner vertex to ask of.
    pub(super) fn of_star(
        star: &Star<T>,
        body: &Body<T>,
        operand: Operand,
        partners: Option<&dyn Fn(FaceKey) -> PartnerGlue<T>>,
        band: Band,
    ) -> Vec<Self> {
        let at = body.resolve_vertex_point(star.vertex, Proven);
        let reach = star
            .sectors
            .iter()
            .enumerate()
            .map(|(k, _)| crate::star::span(star.bounds[k].support(), star.start(k).support()));
        let reach = reach.reduce(Lever::max).map(|r| r.length());
        let section = |bound: &crate::star::Bound<T>, (at_face, face): (StarFace<T>, FaceKey)| {
            let (BoundSupport::Bisector { arm, .. }, StarFace::Tangent(normal)) =
                (bound.support(), at_face)
            else {
                return None;
            };
            let surface = body.proven_face(face).surface().ok()?;
            let window = || {
                // cover-reader: refuses — a face's ball about the vertex is the region a divider's section of its face is decided over (the section doors' reach): a bigger cover widens what the lane decisions must hold over, so more escalate and the divider falls to the charged reading
                let ball = crate::cover::face_ball_about(body, face, at, band).ok()?;
                Some(geom_brep::Reach::Ball(ball))
            };
            let rims = partners.map_or_else(Vec::new, |partners| partners(face).rims);
            section_span(
                surface,
                (at, bound.dir.get(), normal.vec()),
                (arm, window),
                band,
            )
            .map(|curve| BoundCurve { rims, ..curve })
        };
        let span = |bound: &crate::star::Bound<T>| {
            if !bound.real() {
                return None;
            }
            let he = proven(&body.half_edges, bound.he, EntityId::HalfEdge);
            let edge = body.linked_edge(he.edge, EntityId::HalfEdge(bound.he), "edge");
            let curve = edge.certified()?;
            let from = if bound.he == edge.record().he_plus {
                geom_brep::curve_pair::SpanEnd::Start
            } else {
                geom_brep::curve_pair::SpanEnd::Stop
            };
            let own: std::collections::BTreeSet<FaceKey> =
                [edge.record().he_plus, edge.record().he_minus]
                    .into_iter()
                    .filter_map(|half| body.face_of_half_edge(half))
                    .collect();
            let glued: Vec<_> = partners
                .map(|partners| own.into_iter().map(partners).collect())
                .unwrap_or_default();
            let faces: std::collections::BTreeSet<FaceKey> = glued
                .iter()
                .flat_map(|glue| glue.one_carrier.iter().copied())
                .collect();
            let recorded = faces.into_iter().map(|f| (operand.other(), f)).collect();
            let rims = glued.into_iter().flat_map(|glue| glue.rims).collect();
            Some(BoundCurve {
                carrier: curve.carrier().clone(),
                params: curve.params(),
                from,
                recorded,
                rims,
            })
        };
        star.sectors
            .iter()
            .enumerate()
            .map(|(k, sector)| {
                let (end, start) = (&star.bounds[k], star.start(k));
                let face = match sector.at {
                    StarFace::Tangent(_) => body.proven_face(sector.face).surface().ok().cloned(),
                    StarFace::Apex(_) => None,
                };
                let arm = face.as_ref().and_then(|surface| {
                    ChartLever::new((operand, sector.face), surface, at, reach)
                });
                Self {
                    carried: Some(std::sync::Arc::new(BoundCarriers {
                        start: span(start).or_else(|| section(start, (sector.at, sector.face))),
                        end: span(end).or_else(|| section(end, (sector.at, sector.face))),
                        at,
                        face,
                        arm,
                        who: (operand, sector.face),
                        clear: [start.clear(), end.clear()],
                    })),
                    he: end.he,
                    start: start.dir.get(),
                    end: end.dir.get(),
                    start_reach: start.support(),
                    end_reach: end.support(),
                    face: sector.face,
                    at_vertex: sector.at,
                    bend: sector.bend,
                    arm: sector.seam,
                }
            })
            .collect()
    }
}

/// **A divider's span on its face**: the face's section by the plane
/// through `at` holding the divider `dir` and the face's normal `n`
/// there, through the section doors (`geom_brep::intersect`'s plane ×
/// sphere, spheroid, cylinder of either kind and cone), from `at` along
/// `dir` as far as the divider reaches (`reach`). `None` where the face is
/// no sphere, spheroid, cylinder or cone, its section is no carrier those doors mint (an
/// open conic, a tangency) or they refuse: such a divider has no
/// departure, and its side is the charged reading's ([`bound_code`]).
///
/// `window`, the region a cylinder's or a cone's section is decided over,
/// is read on those two alone. It reads the face's whole boundary, and a
/// planar face can hold every ring of a plate: read there it would be
/// dropped, and cost the square of the rings.
fn section_span<T: Decide>(
    surface: &geom::Surface<T>,
    (at, dir, n): (Point3<T>, Vec3<T>, Vec3<T>),
    (arm, window): (Lever<T>, impl FnOnce() -> Option<geom_brep::Reach<T>>),
    band: Band,
) -> Option<BoundCurve<T, PartnerFace>> {
    use geom_brep::intersect::{
        PlaneConeSection, PlaneCylinderSection, PlaneSite, PlaneSphereSection, PlaneSpheroidSection,
    };
    let normal = geom_core::UnitVec3::along(dir.cross(n));
    let plane = PlaneSite::new(at, normal);
    // The one of a section's two rulings that runs through `at`.
    let through = |[l1, l2]: [geom::Curve3<T>; 2]| {
        let through = |l: &geom::Curve3<T>| {
            l.param_near(at, T::zero()).is_some_and(|t| {
                let off = (l.eval(t) - at).norm();
                matches!(
                    decide(SectorUnaskedRead::DividerSection, Margin::of(off), band),
                    Ok(Sign::Zero)
                )
            })
        };
        match (through(&l1), through(&l2)) {
            (true, false) => Some(l1),
            (false, true) => Some(l2),
            _ => None,
        }
    };
    let carrier = match surface.kind() {
        geom::SurfaceKind::Sphere => {
            match geom_brep::intersect::plane_sphere_section(&plane, surface, band).ok()? {
                PlaneSphereSection::Circle(c) => c,
                _ => return None,
            }
        }
        geom::SurfaceKind::Spheroid => {
            match geom_brep::intersect::plane_spheroid_section(&plane, surface, band).ok()? {
                PlaneSpheroidSection::Parallel(c) | PlaneSpheroidSection::Aslant(c) => c,
                _ => return None,
            }
        }
        geom::SurfaceKind::Cylinder => {
            match geom_brep::intersect::plane_cylinder_section(&plane, surface, &window()?, band)
                .ok()?
            {
                PlaneCylinderSection::Rim(c) | PlaneCylinderSection::TiltedEllipse(c) => c,
                PlaneCylinderSection::ParallelLines { l1, l2 } => through([l1, l2])?,
                _ => return None,
            }
        }
        geom::SurfaceKind::EllipticCylinder => {
            use geom_brep::PlaneEllipticSection as Cut;
            match geom_brep::plane_elliptic_section(&plane, surface, &window()?, band).ok()? {
                Cut::Ellipse(c) | Cut::Circle(c) => c,
                Cut::ParallelLines { l1, l2 } => through([l1, l2])?,
                Cut::TangentLine(_) | Cut::Empty => return None,
            }
        }
        geom::SurfaceKind::Cone => {
            match geom_brep::intersect::plane_cone_section(&plane, surface, &window()?, band)
                .ok()?
            {
                PlaneConeSection::AxisNormalCircle(c) | PlaneConeSection::TiltedEllipse(c) => c,
                _ => return None,
            }
        }
        _ => return None,
    };
    let t = carrier.param_near(at, T::zero())?;
    let tangent = carrier.deriv(t);
    let speed = tangent.norm();
    // Within a quarter turn on a closed section: the departure reads the
    // stretch to its next meeting, which a divider's reach bounds.
    let sweep = (arm.length() / speed).min(T::from_f64(core::f64::consts::FRAC_PI_2));
    // The section leaves along the divider or against it: the cosine of
    // its tangent against the divider, levered at the divider's arm.
    let forward = decide(
        SectorUnaskedRead::DividerSection,
        Margin::levered(tangent.normalize().dot(dir.normalize()), arm),
        band,
    )
    .ok()?;
    let (params, from) = match forward {
        Sign::Positive => ((t, t + sweep), geom_brep::curve_pair::SpanEnd::Start),
        Sign::Negative => ((t - sweep, t), geom_brep::curve_pair::SpanEnd::Stop),
        Sign::Zero => return None,
    };
    Some(BoundCurve {
        carrier,
        params,
        from,
        recorded: Vec::new(),
        rims: Vec::new(),
    })
}

impl FaceShape {
    /// The shape of `face` of `body`. A face the classification reached
    /// has a carrier, so one without is the invariant `what` names.
    pub(super) fn of_face<T: geom_core::Real>(
        body: &Body<T>,
        face: FaceKey,
        what: &'static str,
    ) -> Result<Self, BooleanError> {
        crate::readback::face_carrier_kind(body, face)
            .map(Self::of_kind)
            .map_err(|_| BooleanError::ClassificationInvariant { what })
    }
}

impl<T: Decide> BoolSector<T> {
    /// The sector's face at the vertex: its outward normal and its bend,
    /// its first order not charged ([`NO_CURVATURE`]). A bound's side of
    /// it is [`side_read`]'s; this is the tangent plane a tie is read
    /// against.
    pub(super) fn datum(&self) -> FaceDatum<T> {
        FaceDatum::of_face(self.tangent(), self.bend, ChargeLever::Read(NO_CURVATURE()))
    }
}

impl<T: geom_core::Real> BoolSector<T> {
    /// Whether `start` is a real edge (false: a subdivision bisector).
    pub(super) fn start_edge(&self) -> bool {
        !matches!(self.start_reach, BoundSupport::Bisector { .. })
    }

    /// Whether `end` is a real edge.
    pub(super) fn end_edge(&self) -> bool {
        !matches!(self.end_reach, BoundSupport::Bisector { .. })
    }

    /// The dividers among the sector's bounds that stand clear of all
    /// that is read beside them, by their directions.
    pub(super) fn clear_dividers(&self) -> impl Iterator<Item = Vec3<T>> {
        let clear = self.carried.as_ref().map_or([false; 2], |c| c.clear);
        let bounds = [(clear[0], self.start), (clear[1], self.end)];
        bounds
            .into_iter()
            .filter(|(clear, _)| *clear)
            .map(|(_, dir)| dir)
    }

    /// The two bounds, each with the length it reaches from the base
    /// vertex: what a per-bound reading levers at.
    pub(super) fn reached_bounds(&self) -> [(Vec3<T>, Lever<T>); 2] {
        [
            (self.start, self.start_reach.lever()),
            (self.end, self.end_reach.lever()),
        ]
    }

    /// The sector's middle direction. A planar sector's is unnormalized,
    /// its bounds' sum, inside the sector, which is convex. A sector at a
    /// cone's apex is a fan of rulings round the axis (module docs), whose
    /// bounds' sum points inside the cone, off every ruling, and for a fan
    /// over a half-turn wide away from it: its middle is the ruling
    /// halfway round from `start` to `end` in the face's sweep, unit.
    /// The two bounds' azimuth is the fan's window because no sector at
    /// an apex spans a half-turn: the star quarters every whole turn and
    /// halves every wider window by the window the corner's shape decided
    /// ([`crate::star::Star::walk`]). So no row holds an unsplit
    /// whole-turn apex sector; none can be built.
    pub(super) fn middle(&self) -> Vec3<T>
    where
        T: Decide,
    {
        match self.apex() {
            Some(apex) => {
                let half = apex.azimuth_from(self.start, self.end) * T::from_f64(0.5);
                apex.ruling_from(self.start, half)
            }
            None => self.start + self.end,
        }
    }

    /// The farther of the sector's two bounds' reaches, in metres: how
    /// far from the base vertex the sector's own geometry is known.
    pub(super) fn span(&self) -> Lever<T> {
        crate::star::span(self.start_reach, self.end_reach)
    }
    /// The face's outward normal at the base vertex, its tangent plane's.
    /// A sector at a cone's apex is read through its own arms
    /// ([`Self::apex`]): the pierce's, and the vertex–vertex lane's
    /// ([`super::fan`]). A reader that may meet one and has no fan arm reads
    /// [`Self::plane`], which refuses there by name; this one panics, and
    /// is left to the readers no fan reaches (the pierce's tangent-plane
    /// arms, the planar carriers' identity rungs).
    ///
    /// The panic at an apex rests on that order, not on the type: the
    /// readers of a tangent are some sixty sites across both lanes'
    /// pair algebra, and an apex sector reaching one is a lane that
    /// skipped its apex arm, a kernel defect a typed answer would only
    /// carry further.
    #[track_caller]
    pub(super) fn tangent(&self) -> OutwardNormal<T> {
        match self.at_vertex {
            StarFace::Tangent(normal) => normal,
            StarFace::Apex(_) => unreachable!(
                "a sector at a cone's apex has no tangent plane: its readers take its fan \
                 arms (boolean::fan) or refuse through BoolSector::plane"
            ),
        }
    }

    /// **The face's tangent plane, for a reader with no fan arm**: the
    /// outward normal ([`Self::tangent`]) where the face has one; at a
    /// cone's apex the reader's refusal, by name
    /// ([`BooleanError::VertexPairAtConeApex`], `operand` the sector's),
    /// never a panic: a pair the search reads at the apex can reach a
    /// reader the fan arms do not yet cover.
    ///
    /// # Errors
    ///
    /// As above.
    pub(super) fn plane(&self, operand: Operand) -> Result<OutwardNormal<T>, BooleanError> {
        match &self.at_vertex {
            StarFace::Tangent(normal) => Ok(*normal),
            StarFace::Apex(_) => Err(BooleanError::VertexPairAtConeApex {
                operand,
                face: self.face,
            }),
        }
    }

    /// The cone the sector's face is at its apex, if the base vertex is
    /// one.
    pub(super) fn apex(&self) -> Option<&ConeApex<T>> {
        match &self.at_vertex {
            StarFace::Apex(apex) => Some(apex),
            StarFace::Tangent(_) => None,
        }
    }
}

/// Builds the sector array of `vertex`'s neighbourhood (module docs): its
/// star ([`Star`]), convex in its own geometry and refined against
/// `datums`, read as one sector per pair of consecutive bounds
/// ([`BoolSector::of_star`]). The star's corners are divided clear of the
/// plane of normal `pierced`, the pierced face's tangent plane. The pierce
/// refines against that plane; the vertex–vertex lane against the partner
/// vertex's faces ([`datums_of`]), which only a cone's apex on either side
/// can turn the side of along a sector. `partners` is
/// [`BoolSector::of_star`]'s: the pierced face, for a face of the piercing
/// solid glued one carrier with it.
pub(super) fn build_sectors<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    operand: Operand,
    vertex: VertexKey,
    tips: &SlitTips,
    (pierced, datums): (&Around, &[Datum<T>]),
    partners: Option<&dyn Fn(FaceKey) -> PartnerGlue<T>>,
    band: Band,
) -> Result<Vec<BoolSector<T>>, BooleanError> {
    let refused = |fault| star_fault(fault, operand, vertex, band);
    let mut star = Star::walk(body, vertex, tips, band).map_err(refused)?;
    crate::star::place(&mut [(body, &mut star)], pierced.clone(), band);
    star.refine(datums, band).map_err(refused)?;
    Ok(BoolSector::of_star(&star, body, operand, partners, band))
}

/// What the partner vertex's faces are glued to one face of a vertex as: what
/// an edge of that face holds of them ([`BoolSector::of_star`]).
pub(super) struct PartnerGlue<T: geom_core::Real> {
    /// Those glued one carrier with it ([`BoundCurve::recorded`]).
    one_carrier: Vec<FaceKey>,
    /// Those glued a junction with it ([`BoundCurve::rims`]).
    rims: Vec<crate::bound_side::BesideRim<T, PartnerFace>>,
}

impl<T: geom_core::Real> PartnerGlue<T> {
    /// Glued one carrier with `faces`, and a junction with none.
    pub(super) fn of_one_carrier(faces: Vec<FaceKey>) -> Self {
        Self {
            one_carrier: faces,
            rims: Vec::new(),
        }
    }
}

/// **The stars of every vertex a pair reads**, their corners divided
/// ([`crate::star::place()`]) clear of all the edges and faces, of both solids,
/// that the pairs join at their point. One star per vertex, whatever
/// pairs it is in: a pair reads it off here ([`PairStars::sectors`]) and
/// refines a copy.
pub(super) struct PairStars<T: geom_core::Real>(
    BTreeMap<(Operand, VertexKey), Result<Star<T>, StarFault>>,
    /// The faces that pass one of the points more than once.
    pub(super) super::pinch::Pinches<T>,
);

impl<T: crate::props::AtRestPolicy> PairStars<T> {
    /// The stars of `pairs`' vertices, each an A vertex and a B vertex of
    /// `bodies`. A vertex whose walk refuses is kept as its refusal, which
    /// the first pair to read it hands on.
    ///
    /// # Errors
    ///
    /// [`super::pinch::Pinches::read_point`]'s, a kernel's fault.
    pub(super) fn of(
        bodies: [(&Body<T>, &SlitTips); 2],
        pairs: &[(VertexKey, VertexKey)],
        band: Band,
    ) -> Result<Self, BooleanError> {
        let mut stars = BTreeMap::new();
        let mut pinches = super::pinch::Pinches::default();
        // The points: the vertices joined by pairs, in the pairs' order.
        let mut points: Vec<BTreeSet<(Operand, VertexKey)>> = Vec::new();
        for &(a, b) in pairs {
            let mut point = BTreeSet::from([(Operand::A, a), (Operand::B, b)]);
            points.retain(|other| {
                let apart = point.is_disjoint(other);
                if !apart {
                    point.extend(other);
                }
                apart
            });
            points.push(point);
        }
        for point in points {
            let walk = |(operand, vertex): (Operand, VertexKey)| {
                let (body, tips) = bodies[operand.index()];
                Star::walk(body, vertex, tips, band)
            };
            let mut walked: Vec<_> = point.into_iter().map(|key| (key, walk(key))).collect();
            let mut read: Vec<_> = walked
                .iter_mut()
                .filter_map(|((operand, _), star)| {
                    Some((bodies[operand.index()].0, star.as_mut().ok()?))
                })
                .collect();
            crate::star::place(&mut read, Around::default(), band);
            pinches.read_point(bodies, &walked, band)?;
            stars.extend(walked);
        }
        Ok(Self(stars, pinches))
    }

    /// **A vertex–vertex pair's sectors**: each vertex's star refined
    /// against the other's faces as it is at the shared point
    /// ([`datums_of`]), which only a cone's apex on either side can turn
    /// the side of along a sector, so that the pair search's bound codes
    /// decide each sector's interior. `one_carrier(a face, b face)` is
    /// whether the glue door decided the two one carrier, and
    /// `beside_rim(whose, own face, partner face)` the rim it glued them a
    /// junction on, with the side of the partner's carrier the own face is
    /// on ([`super::GluedPairs::beside_rim`]).
    pub(super) fn sectors(
        &self,
        bodies: [&Body<T>; 2],
        pair: (VertexKey, VertexKey),
        one_carrier: impl Fn(FaceKey, FaceKey) -> bool,
        beside_rim: impl Fn(Operand, FaceKey, FaceKey) -> Option<(crate::rim_wedge::Rim<T>, Sign)>,
        band: Band,
    ) -> Result<[Vec<BoolSector<T>>; 2], BooleanError> {
        let star = |operand, vertex| match self.0.get(&(operand, vertex)) {
            Some(Ok(star)) => Ok(star.clone()),
            Some(Err(fault)) => Err(star_fault(*fault, operand, vertex, band)),
            None => Err(BooleanError::ClassificationInvariant {
                what: "a vertex pair whose stars were not walked",
            }),
        };
        let (mut a, mut b) = (star(Operand::A, pair.0)?, star(Operand::B, pair.1)?);
        let faces =
            |star: &Star<T>| datums_of(&star.sectors.iter().map(|s| s.at).collect::<Vec<_>>());
        let (for_a, for_b) = (faces(&b), faces(&a));
        for (operand, star, datums) in [(Operand::A, &mut a, &for_a), (Operand::B, &mut b, &for_b)]
        {
            let vertex = star.vertex;
            star.refine(datums, band)
                .map_err(|fault| star_fault(fault, operand, vertex, band))?;
        }
        let faces = |star: &Star<T>| {
            let faces = star.sectors.iter().map(|s| s.face);
            faces.collect::<BTreeSet<_>>()
        };
        let (of_a, of_b) = (faces(&a), faces(&b));
        let glued = |whose: Operand, own, partners: &BTreeSet<FaceKey>| {
            let is_one = |f| match whose {
                Operand::A => one_carrier(own, f),
                Operand::B => one_carrier(f, own),
            };
            let beside = |&f: &FaceKey| {
                let (rim, side) = beside_rim(whose, own, f)?;
                let face = (whose.other(), f);
                Some(crate::bound_side::BesideRim { face, rim, side })
            };
            PartnerGlue {
                one_carrier: partners.iter().copied().filter(|&f| is_one(f)).collect(),
                rims: partners.iter().filter_map(beside).collect(),
            }
        };
        let on_b = |own| glued(Operand::A, own, &of_b);
        let on_a = |own| glued(Operand::B, own, &of_a);
        Ok([
            BoolSector::of_star(&a, bodies[0], Operand::A, Some(&on_b), band),
            BoolSector::of_star(&b, bodies[1], Operand::B, Some(&on_a), band),
        ])
    }
}

/// Each of a partner vertex's faces as a datum its sectors are refined
/// against: a tangent plane, or a cone at the shared apex.
pub(super) fn datums_of<T: geom_core::Real>(faces: &[StarFace<T>]) -> Vec<Datum<T>> {
    faces
        .iter()
        .map(|face| match face {
            StarFace::Tangent(normal) => Datum::Plane(normal.vec()),
            StarFace::Apex(apex) => Datum::Cone(*apex),
        })
        .collect()
}

/// The Boolean's refusal of `operand`'s `vertex`, whose star the walk did
/// not read. A lone vertex and a null edge in the orbit are not a gated
/// operand's, and the Boolean reads a vertex's sectors once, before it
/// hangs a null edge there.
pub(super) fn star_fault(
    fault: StarFault,
    operand: Operand,
    vertex: VertexKey,
    band: Band,
) -> BooleanError {
    match fault {
        StarFault::Lone => unreachable!(
            "{operand:?}'s vertex {vertex:?}, met through a contact, is a lone vertex: a gated \
             operand holds none"
        ),
        StarFault::NoCarrier(edge) => unreachable!(
            "{operand:?}'s vertex {vertex:?} has the null edge {edge:?} in its orbit: a gated \
             operand holds none, and the boolean reads a vertex's sectors once, before it hangs \
             one there (`vtxfac::pierced_and_paired` refuses a vertex that pierces two faces, \
             and `classify_vertex_on_face` one that crosses a face it also pairs on)"
        ),
        StarFault::Face(e) => e.boolean_refusal(operand, band),
        StarFault::NearAxis(face) => BooleanError::VertexNearConeAxis {
            operand,
            face,
            band,
        },
        StarFault::Shape(face, fault) => sector_fault(fault, vertex, face),
        StarFault::Cut(_, why) => BooleanError::with_read(why, None),
    }
}

/// A sector rung's fault at `vertex`'s corner in `face`, as the
/// Boolean refuses it.
fn sector_fault(fault: SectorFault, vertex: VertexKey, face: FaceKey) -> BooleanError {
    match fault {
        SectorFault::NonFiniteChord => BooleanError::NonFiniteSectorChord { vertex, face },
        SectorFault::UnderflowedChord => BooleanError::UnderflowedSectorChord { vertex, face },
        why @ SectorFault::Rung { .. } => AskedReading::held(AskedReading::of_sector_rung(&why)),
    }
}

impl SectorFaceError {
    /// The Boolean's refusal of a vertex of `operand` whose sector the
    /// walk could not resolve.
    pub(in crate::boolean) fn boolean_refusal(self, operand: Operand, band: Band) -> BooleanError {
        match self {
            Self::Pending { face } => unreachable!(
                "{face:?} is pending in a boolean operand: operands are finished bodies, and \
                 tier 3 refuses a pending face at rest"
            ),
            Self::Unsupported { face, kind } => BooleanError::CurvedBooleanUnsupported {
                operand,
                face,
                kind,
            },
            Self::Crease { face, reading, .. } => BooleanError::NormalAtSplineCrease {
                operand,
                face,
                band,
                reading,
            },
            // A spline face whose rows are not owed (C4's exemption)
            // stores no chart image of the edge, which the arm reads the
            // vertex at.
            Self::Unplaced { face, kind } => BooleanError::CurvedBooleanUnsupported {
                operand,
                face,
                kind,
            },
            Self::ApexUndecided { face, .. } => BooleanError::VertexNearConeAxis {
                operand,
                face,
                band,
            },
        }
    }
}

/// The refusal for a bisector reading On between two bounds definitely
/// on one side (`vtxfac`'s on-edge resolution,
/// `recl::resolve_bisector_graze`): reachable only at a band of K ≤ 2,
/// which no run's is, where the Zero is the band's and does not decide.
/// The side is read off a sign, so `on`, the Zero the bisector's code was
/// decided on, is the nonzero gate's rejection, on the log under the
/// predicate that decided it.
///
/// A tie a reading's slack made carries the sign the band decided, which
/// the nonzero gate passes: that sign is refused as the gate that admits
/// only a zero refuses it, offering no tolerance, since the `On` is the
/// slack's and not the band's.
pub(super) fn bisector_zero_refusal(on: OnReading, band: Band) -> BooleanError {
    AskedReading::of_bisector(on, band).raise()
}

/// **The charge lever of a reading that takes no curvature charge**: an
/// infinite radius of curvature, which makes the first-order charge
/// vacuous ([`crate::bound_side::read`]), as
/// [`geom_brep::curvature_lever_arm`] reports for a
/// [`geom::Surface::Plane`]. A plane's datum passes it; so does a sector
/// datum ([`BoolSector::datum`]), whose face may be curved, for the
/// readers of a bound's first-order tie with it: the vertex-pair pass
/// reads a bound's side by its departure, or charged where it has none
/// ([`side_read`]), and a tie's descent reads no further than the
/// face's own smallest radius of curvature, which its bend carries
/// ([`crate::bound_side::FaceBend`]).
#[allow(non_snake_case)]
pub(in crate::boolean) fn NO_CURVATURE<T: Decide>() -> T {
    T::from_f64(f64::MAX)
}

/// **A bound's side code against a face at the vertex**: [`crate::bound_side::read`],
/// charged for the face's curvature at its datum's lever, a first-order
/// tie descended ([`crate::bound_side::Tie::descend`]): a bound leaving
/// the face tangent to it reads the side it leaves to, and one that
/// rides it [`SideCode::On`]. A consumer that keys on the tie itself reads
/// [`bound_read`].
///
/// A bisector descends by its own sector face's bend, as any bound
/// does. Its code only relays its sector's side between two twins of
/// ONE physical sector (the fan moves no edge across it), so with mixed
/// neighbours it changes no topology; with both neighbours decided on
/// one side at first order, a bisector reading `On` is the band's, and
/// `vtxfac`'s on-edge resolution and `recl::resolve_bisector_graze`
/// refuse it.
///
/// A charge decided Zero at a lever that is read ties the bound
/// ([`crate::bound_side::TiedBy::Charge`]), and here the tie descends by
/// its jet, refusing where that reads no side. A charge in the band
/// escalates. At a lever that is a bound, every charge that is not past the
/// band escalates, and none ties.
///
/// The vertex-pair passes do not read a bound this way: they take
/// [`side_read`], where a bound with a curve behind it reads by its
/// departure ([`departure_side`]), and one the departure does not read
/// falls, against a carried face, to [`charged_read`], which refuses a
/// tie the charge made rather than descend it ([`charge_tie`]).
pub(super) fn datum_code<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    band: Band,
) -> Result<SideCode, BooleanError> {
    bound_read(dir, reach, face, Reading::plain(band)).map(|read| read.code)
}

/// [`datum_code`] against a plane face's normal, charged at `lever`.
#[cfg(test)]
pub(super) fn side_code<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face_normal: OutwardNormal<T>,
    lever: T,
    band: Band,
) -> Result<SideCode, BooleanError> {
    datum_code(
        dir,
        reach,
        FaceDatum::of_face(face_normal, FaceBend::Plane, ChargeLever::Read(lever)),
        band,
    )
}

/// **A bound's side of a pierced face, as the vertex-on-face pass reads
/// it** ([`super::vtxfac`]): [`bound_read`] on the reading `rd`, its
/// side code beside its first-order tie where it tied, which is what the
/// pass's whole-sector lump keys on: a sector tangent to the face lumps
/// whole, and its second order is the lump's, read off the two carriers.
/// The tie is what a caller that cannot use its `On` refuses through the
/// gate ([`bisector_zero_refusal`]); `None` for a side decided at first
/// order.
pub(super) fn pierce_side<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face_normal: OutwardNormal<T>,
    bend: FaceBend<T>,
    lever: ChargeLever<T>,
    rd: Reading<T>,
) -> Result<(SideCode, Option<OnReading>), BooleanError> {
    measured_read(dir, reach, FaceDatum::of_face(face_normal, bend, lever), rd)
}

/// **A bound's side of a face, read through the one bound-side reading**
/// ([`crate::bound_side`]): the side code, descended where first order
/// ties, and the tie itself where it did.
#[derive(Clone, Copy, Debug)]
pub(super) struct BoundRead {
    /// The side: `In`/`Out` off the face or leaving it tangent or near
    /// tangent, `On` riding it or back on it at the arm.
    pub code: SideCode,
    /// The tie, where the bound tied.
    pub tie: Option<BoundTie>,
}

/// **What ties a bound with a face** ([`BoundRead::tie`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum BoundTie {
    /// A reading's Zero: at first order, or on its charge
    /// ([`crate::bound_side::TiedBy`]; a consumer keying on the bound
    /// lying in the face's tangent plane reads
    /// [`crate::bound_side::TiedBy::at_first_order`]).
    Read(OnReading),
    /// The glue's record that its edge is on the face's carrier
    /// ([`BoundCurve::recorded`]). Nothing is measured here, so there is no
    /// margin to quote. The glue was decided at the run's tolerance, so
    /// another may leave the record out, but nothing read here says which.
    Recorded,
}

impl BoundTie {
    /// What put a corner on the face, as [`super::unglued_corner`]
    /// refuses on it.
    pub(super) fn corner_on(self) -> super::CornerOn {
        match self {
            Self::Read(on) => super::CornerOn::Tie(on),
            Self::Recorded => super::CornerOn::Recorded,
        }
    }
}

/// The one reading of a bound's side behind [`datum_code`] and
/// [`pierce_side`], on the reading `rd`: the run band alone, or, where
/// the side is handed to a cone, over the distance between the two
/// vertices ([`crate::link::Cone::given_reading`]).
pub(super) fn bound_read<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
) -> Result<BoundRead, BooleanError> {
    let (code, on) = measured_read(dir, reach, face, rd)?;
    Ok(BoundRead {
        code,
        tie: on.map(BoundTie::Read),
    })
}

/// [`bound_read`], with the Zero that tied the bound where one did.
fn measured_read<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
) -> Result<(SideCode, Option<OnReading>), BooleanError> {
    let band = rd.band;
    let refused = |fault| bound_refusal(fault, band);
    match crate::bound_side::read(dir, reach, face, rd).map_err(refused)? {
        FirstOrder::Off(side) => Ok((code_of(side), None)),
        FirstOrder::Tied(tie) => {
            let descent = tie.descend().map_err(|fault| read_refusal(fault, band))?;
            let code = match descent {
                Descent::Leaves(side) => code_of(side),
                Descent::Rides | Descent::Unresolved(_) => SideCode::On,
            };
            Ok((
                code,
                Some(OnReading {
                    predicate: tie.predicate,
                    decided: tie.decided,
                    by: tie.by,
                }),
            ))
        }
    }
}

/// **A bound's side of a face, as a cone is handed it**
/// ([`crate::link::Cone::reads_given`]): the one bound-side reading
/// ([`crate::bound_side::read`], with its descent) on the cone's
/// reading, as the side of the face's plane it gives — off the face, or
/// on it where the bound rides it to the orders read — and, where it
/// gives none, what the site hands instead. A bound tied at first order
/// whose descent parts from the face to no order read (a parting in the
/// band's gap or within the slack, an uncertified bend, a conic's bend on
/// a plane that reads no side) is handed as `unparted` says. A reading
/// in band (at first order, its charge or the descent's own arm) hands
/// nothing. Handed nothing, the cone reads that sector's side of the
/// bound's point itself and refuses by its own cause only where the
/// sector holds the point: a bound in band of a face's plane far outside
/// the face is read off it.
pub(in crate::boolean) fn given_side<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
    unparted: Unparted,
) -> Option<Sign> {
    given_side_read(dir, reach, face, rd, unparted).0
}

/// [`given_side`], with what read the bound against the face where it
/// tied or read no side ([`SheetRead`]): what a corner the side puts on
/// the face refuses on where no glue backs it. `None` only for a bound
/// read off the face at first order, whose side is given.
pub(super) fn given_side_read<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
    unparted: Unparted,
) -> (Option<Sign>, Option<SheetRead<T>>) {
    let on_face = match unparted {
        Unparted::OnTheFace => Some(Sign::Zero),
        Unparted::Nothing => None,
    };
    let (side, on) = match crate::bound_side::read(dir, reach, face, rd) {
        Ok(FirstOrder::Off(side)) => (side, None),
        Ok(FirstOrder::Tied(tie)) => {
            let on = Some(SheetRead::Tie(OnReading {
                predicate: tie.predicate,
                decided: tie.decided,
                by: tie.by,
            }));
            match tie.descend() {
                Ok(Descent::Leaves(side)) => (side, on),
                Ok(Descent::Rides) => return (Some(Sign::Zero), on),
                Ok(Descent::Unresolved(_)) | Err(ReadFault::Bend(_)) => return (on_face, on),
                Err(fault @ ReadFault::Charge(_)) => {
                    return (None, Some(SheetRead::Fault(BoundSideFault::Read(fault))));
                }
                Err(_) => return (None, on),
            }
        }
        Err(fault @ BoundSideFault::Read(ReadFault::Bend(_))) => {
            return (on_face, Some(SheetRead::Fault(fault)));
        }
        Err(fault) => return (None, Some(SheetRead::Fault(fault))),
    };
    (Some(code_of(side).plane_side()), on)
}

/// **What read a bound against a face where it tied or read no side**
/// ([`given_side_read`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum SheetRead<T: geom_core::Real> {
    /// Its first-order tie.
    Tie(OnReading),
    /// The glue's record that its edge is on the face
    /// ([`BoundCurve::recorded`]).
    Recorded,
    /// The reading's refusal: it read no side.
    Fault(BoundSideFault<T>),
}

impl<T: Decide> SheetRead<T> {
    /// What put the corner on the face, as [`super::unglued_corner`]
    /// refuses on it.
    pub(super) fn corner_on(self, band: Band) -> super::CornerOn {
        match self {
            Self::Tie(on) => super::CornerOn::Tie(on),
            Self::Recorded => super::CornerOn::Recorded,
            Self::Fault(fault) => super::CornerOn::Refused(bound_refusal(fault, band)),
        }
    }
}

/// **What a cone site hands for a bound tied with a face that parts from
/// it to no order read** ([`given_side`]), each site's choice by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::boolean) enum Unparted {
    /// On the face (`Zero`): its `On(k)` is the coincidence ladder's, or a
    /// typed refusal (recl's line cone, its held face).
    OnTheFace,
    /// Nothing: the cone reads the bound's point itself, so an edge a
    /// slack hides is read in band, not published on the face
    /// (`vtxfac::cone_classes`).
    Nothing,
}

/// A side of a face as a sector code: into the material (against the
/// outward normal) `In`, out of it `Out`.
fn code_of(side: Side) -> SideCode {
    match side {
        Side::Below => SideCode::In,
        Side::Above => SideCode::Out,
    }
}

/// The star's cut and the sectors' own membership read a corner alike:
/// both ask how the two solids' corners overlap.
impl super::refusal_routes::CoincidenceQuestion for WithinSectorRead {
    fn coincidence(self) -> Coincide {
        match self {
            Self::PartnerTilt
            | Self::PartnerTiltStraddle
            | Self::Within
            | Self::WithinStraddle
            | Self::RayWithin => Coincide::Sectors,
        }
    }
}

impl super::refusal_routes::OneQuestion for BoundSideRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::ChordSide | Self::WitnessSide => {
                BooleanDecision::Coincidence(Coincide::SectorSide, DeclarationRead::Moot)
            }
            Self::SectorSideCurved => BooleanDecision::PierceCurvature,
        }
    }
}

/// How a conic bound bends off a face's plane is one question, whichever
/// of its readings is undecided.
impl super::refusal_routes::OneQuestion for geom_brep::ConicBendRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::Flat | Self::Bend | Self::Side => BooleanDecision::ConicBend,
        }
    }
}

/// The boolean's refusal of a bound's side the reading did not decide.
fn bound_refusal<T: Decide>(fault: BoundSideFault<T>, band: Band) -> BooleanError {
    match fault {
        BoundSideFault::Read(fault) => read_refusal(fault, band),
        BoundSideFault::Charge(verdict) => BooleanError::CurvedSectorSideUnsupported { verdict },
        BoundSideFault::ChargeEscalated(why) => why.into(),
    }
}

/// [`bound_refusal`] before any charge.
fn read_refusal<T: Decide>(fault: ReadFault<T>, band: Band) -> BooleanError {
    match fault {
        ReadFault::Chord(why) | ReadFault::Witness(why) => why.into(),
        ReadFault::Unwitnessed(_) => BooleanError::ClassificationInvariant {
            what: "a tied edge bound against a sphere or a cylinder has no point to witness its \
                   side",
        },
        ReadFault::Departure {
            escalation,
            arm,
            departure,
        } => AskedReading::of_departure(at_departure(escalation, arm, departure, band)).raise(),
        ReadFault::Bend(why) => why.into(),
        ReadFault::Parting(escalation) => {
            AskedReading::of_curving(escalation, DeclarationRead::Moot).raise()
        }
        ReadFault::Charge(classified) => BooleanError::CurvedSectorSideUnsupported {
            verdict: geom_brep::recourse::Refused::Zero(classified),
        },
    }
}

/// The Zero a bound's first-order side reading decided, and the
/// predicate that decided it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct OnReading {
    /// The predicate that decided the tie.
    pub(super) predicate: geom_core::Predicate,
    /// The Zero, with the margin it was decided on; or, for a tie a
    /// reading's slack made, the sign the band decided and the slack
    /// refused ([`crate::bound_side::Tie::decided`]).
    pub(super) decided: Decided,
    /// What made the tie: the band, or a reading's slack, with what it
    /// hid ([`crate::bound_side::Tie::by`]).
    pub(super) by: crate::bound_side::TiedBy,
}

/// **The lever a pierced face's side verdicts charge** (`side_code`'s
/// `lever`): the smallest radius of curvature the face has where the
/// charge reads it, within a bound's reach of the pierce point.
///
/// [`geom_brep::min_radius_of_curvature`] bounds every bend of a plane,
/// sphere, cylinder or torus wherever a bound goes, and is the lever
/// for every reach. A cone's is `ρ` at the pierce point only: its
/// normal curvature `cos α·(d·φ̂)²/ρ` grows toward the axis, so a bound
/// reaching `l` toward it can meet a bend as tight as `ρ − l`.
///
/// The charge reads the bound no further than `l* = slope·lever/2`
/// (capped at the reach), and the slope is a sine, so a lever of `2ρ/3`
/// is never read past `ρ/3`, where the bend is no tighter than `2ρ/3`.
/// The cone's lever is therefore `max(ρ − reach, 2ρ/3)`: the bend
/// nearest the axis within the bound's reach, or within the stretch the
/// charge reads where that is shorter. It is positive wherever the
/// pierce normal is, since that door certified `ρ` definitely positive.
///
/// A spheroid's is likewise its bend beside the point
/// ([`geom_brep::spheroid_radius_beside`]): its least radius anywhere is a
/// long one's at the poles, whose ratio to the equator's is the radii's.
///
/// A cone's bounds the bend of the pierced point's own nappe only. The charge
/// does not see the other sheet of the double cone, which on a wide
/// cone (`α` above about 78.7°) comes within `ρ/3` of the pierce.
/// What reads a crossing onto that sheet is the crossing layer's
/// far-nappe verdict, not this lever.
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) enum PierceLever<T: geom_core::Real> {
    /// A bound on every bend the face makes, or on a spheroid on every one
    /// that a charge at it reads ([`geom_brep::spheroid_radius_beside`]).
    Everywhere(T),
    /// A cone's `ρ` at the pierce point.
    ConeAt(T),
    /// A bound on every bend within this radius of the pierce point (a
    /// spline chart's certified arm, [`geom_brep::NurbsLane::chart_arm`]),
    /// which no charge reads past: it reads at most half its lever.
    Within(f64),
    /// [`Self::Within`] formed at `T`: an elliptic wall's
    /// ([`geom_brep::bend_radius_about`]).
    WithinFormed(T),
}

impl<T: Decide> PierceLever<T> {
    /// The pierced `surface`'s lever at `p`.
    pub(super) fn of(surface: &geom::Surface<T>, p: Point3<T>) -> Self {
        let at_p = geom_brep::min_radius_of_curvature(surface, p);
        match surface {
            geom::Surface::Cone(_) => Self::ConeAt(at_p),
            geom::Surface::EllipticCylinder { frame, section } => {
                Self::WithinFormed(geom_brep::bend_radius_about(frame, *section, p))
            }
            _ => Self::Everywhere(geom_brep::spheroid_radius_beside(surface, p).unwrap_or(at_p)),
        }
    }

    /// The lever for a bound reaching `reach` from the pierce point.
    pub(super) fn within(self, reach: T) -> ChargeLever<T> {
        match self {
            Self::Everywhere(lever) => ChargeLever::Read(lever),
            Self::Within(arm) => ChargeLever::Bound(arm),
            Self::WithinFormed(arm) => ChargeLever::Formed(arm),
            Self::ConeAt(rho) => ChargeLever::Read((rho - reach).max(rho * T::from_f64(2.0 / 3.0))),
        }
    }
}

/// **A side reading's arm gate, quoted at the departure it reads**: the
/// arm is in band or decided zero, and the reading it meters is the
/// bound's departure from the face over that arm, `d̂·n̂·arm`, no longer
/// than the arm up to the in-band excess of the normal's length over one
/// (which [`geom_brep::LeverEscalation::quoting_reading`] guards). A
/// tolerance that decides the arm but leaves the
/// departure in band reads no side, so the escalation carries the
/// departure's own margin, through the arm gate's funnel, and the
/// tolerance it offers decides both, logged under its own name
/// (`SectorUnaskedRead::EntersRise`). An exactly zero departure (a bound in the
/// face's plane) reads `On` at every tolerance that decides the arm, so
/// there the arm binds and keeps its own margin, the edge's length, as an
/// arm with no tolerance to offer does (poisoned, or no smaller tolerance
/// decides it positive).
fn at_departure<T: Decide>(
    escalation: geom_brep::LeverEscalation,
    arm: T,
    departure: T,
    band: Band,
) -> geom_brep::LeverEscalation {
    // `arm / departure` is finite unless the departure is exactly zero
    // (or poison).
    if !escalation.re_quotes() || !geom_core::is_finite_length(arm / departure) {
        return escalation;
    }
    match geom_core::k_stats::decide_positive(
        SectorUnaskedRead::EntersRise,
        Margin::of(departure.abs()),
        band,
    ) {
        Err(diag) => escalation.quoting_reading(diag.erased()),
        // Only where the face normal's in-band excess over unit length
        // carries the departure past the band: the arm keeps its own
        // margin, whose tolerance decides that departure too.
        Ok(()) => escalation,
    }
}

/// **The glued touches of these two operands' sectors that abstain for one of
/// their bounds** ([`TouchSide::Abstains`]): each pair of faces, A's first. The
/// readers that hold such a bound `On` hold an interim, so a count of
/// crossings that contradicts itself beside one is of that interim, and the
/// refusal names it ([`BooleanError::TouchEndsBesideEdge`]). A touch that does
/// not read here abstains for nothing.
pub(super) fn abstaining_touches<'s, T: geom_brep::ScalarLanes>(
    a: &'s [BoolSector<T>],
    b: &'s [BoolSector<T>],
    touch: impl Fn(FaceKey, FaceKey) -> Option<TangentTouch<T>> + 's,
    band: Band,
) -> impl Iterator<Item = [FaceKey; 2]> + 's {
    let pairs = a.iter().flat_map(|sa| b.iter().map(move |sb| (sa, sb)));
    pairs
        .filter_map(move |(sa, sb)| Some((sa, sb, touch(sa.face, sb.face)?)))
        .filter(move |&(sa, sb, touch)| {
            [(sa, sb), (sb, sa)].into_iter().any(|(own, other)| {
                [Which::Start, Which::End].into_iter().any(|which| {
                    matches!(
                        touch_side(own, which, other, touch, band),
                        Ok(TouchSide::Abstains)
                    )
                })
            })
        })
        .map(|(sa, sb, _)| [sa.face, sb.face])
}

/// A tangent sector's two bounds, each with its own reach, and the arm
/// its pair's second order is levered at, or the arm's refusal
/// ([`tangent_lump`]).
pub(super) type LumpBounds<T> = ([(Vec3<T>, Lever<T>); 2], Result<SecondArm<T>, BooleanError>);

/// The **second-order lump** of a declared-`Tangent` sector pair
/// (CONTACT-DESIGN C7/C12.2 at the boolean lump sites): first-order
/// data ties along a tangency by definition, so the side a
/// geometrically-ON sector is treated on descends one order — which
/// side does the sector's face CURVE to, relative to the other face's
/// material?
///
/// The reading is [`tangent_relative_side`] along each of the
/// sector's two `bounds`, levered by `second` ([`SecondArm`]): at how far
/// the two faces both run off the locus where they run beside each other,
/// and at each bound's own reach where they meet only on the locus or the
/// door kept no locus. The arm's refusal stands once the locus gates the
/// descent. The relative curvature of every pair the
/// DEV-1 closed-form locus ([`geom_brep::tangent_locus`], the same rows
/// the door's witness derivation runs) admits is transverse only,
/// one-signed off the locus, so every bound off the locus reads the same
/// side: a bound whose departure does not show at that arm is outvoted
/// by any bound whose does, and a bound riding the locus reads an exact
/// `On`. The locus gates the descent: it exists exactly where the
/// witness lane reaches, and for the coaxial circle the glue decided the pair tangent along
/// (`glued`, [`geom_brep::coaxial_tangent`]), whose pairs are one-signed
/// off it too, and nowhere else.
///
/// The lump opens for every tangency the glue door decides, whichever
/// side the two materials lie on (C7): an internal tangency reads `In`
/// where an external one reads `Out`.
///
/// Verdicts: a bound definitely curving into the other body's
/// material ⇒ `In`; definitely away ⇒ `Out`; otherwise an in-band
/// bound escalates (an osculating pair is a sliver at this ε — F6),
/// and both bounds at an EXACT second-order zero, or held `On` where the
/// touch does not decide them ([`SideRead::Abstains`], an interim: the
/// lump holds one face and cannot reach the other body's cell beside the
/// bound), are a sector on the other face as far as it is read.
///
/// **Such a sector is on the side that the glue recorded** (`recorded`, C4's
/// one-sided cover, [`super::GluedPairs::cover`]): the whole face lies on one
/// closed side of the other's carrier, so a sector of it too short to leave
/// the carrier by the band is on that side as the rest is. Nothing is read
/// again, at no other lever. Where a bound is held `On` because the touch does
/// not decide it, the record is not asked: it is of the same carrier, which
/// holds no face beside that bound.
///
/// Where the glue recorded no side, the pair is locally conformal to every
/// order the kernel measures over its reach, so it lumps as a one-carrier pair
/// does under the pair's sense bit (`sector_outward` against `other_outward`,
/// levered at `arm`: opposed the Eq. 15.3 ⁻ lump, aligned the ⁺).
#[allow(clippy::too_many_arguments)]
pub(super) fn tangent_lump<T: Decide + geom::StoresFoot>(
    sector_surface: &geom::Surface<T>,
    other_surface: &geom::Surface<T>,
    reach: geom_brep::ExtentBall<T>,
    other_outward: OutwardNormal<T>,
    sector_outward: OutwardNormal<T>,
    p: geom_core::Point3<T>,
    op: super::BooleanOp,
    on_side: Operand,
    sector_face: FaceKey,
    (bounds, second): LumpBounds<T>,
    arm: Lever<T>,
    glued: Option<geom::Curve3<T>>,
    recorded: Option<super::CoverSide>,
    read: DeclarationRead,
    band: Band,
) -> Result<SideCode, BooleanError> {
    use geom_brep::{TangentLocus, TangentLocusError, tangent_locus};
    match tangent_locus(sector_surface, other_surface, reach, band) {
        Ok(TangentLocus::Line { .. }) => {}
        Err(TangentLocusError::Unsupported { .. })
            if matches!(glued, Some(geom::Curve3::Circle(_))) => {}
        Err(TangentLocusError::Escalated(margin)) => {
            return Err(BooleanError::of_margin(margin, read));
        }
        // The sector pair read geometrically ON while the carriers are
        // definitely apart or crossing: the same self-contradiction
        // family as a coplanar sector with definitely-distinct planes.
        Err(TangentLocusError::NotTangent { .. } | TangentLocusError::NoMeeting) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "declared-Tangent sector pair with definitely non-tangent carriers",
            });
        }
        // Outside the DEV-1 closed-form lane no witness exists and no
        // descent does either — the C5 typed refusal, same as every
        // unopened arm.
        Err(TangentLocusError::Unsupported { .. } | TangentLocusError::Unread { .. }) => {
            return Err(BooleanError::CurvedBooleanUnsupported {
                operand: on_side,
                face: sector_face,
                kind: sector_surface.kind(),
            });
        }
    };
    let second = second?;
    let n_ref = other_outward.vec();
    let abstained = core::cell::Cell::new(false);
    // Both bounds are read, and every bound that shows a side must show
    // one side ([`climb_agreeing`]); an in-band bound is kept, refusing
    // only where neither shows one.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let climbed = climb_agreeing::<T, _, _, _>(
        bounds,
        |(dir, reach)| match tangent_relative_side(
            sector_surface,
            other_surface,
            other_outward,
            p,
            dir,
            (second, reach),
            read,
            band,
        ) {
            // An interim: at a Zero run, On means this face does not
            // decide the bound, and the lump, holding one face, cannot
            // reach the other body's cell that does (row
            // `a-zero-run-bound-holds-on-where-its-reader-cannot-reach-the-neighbouring-cell`).
            Ok(SideRead::Abstains) => {
                abstained.set(true);
                Rung::Passes
            }
            Ok(SideRead::Side(SideCode::On)) => Rung::Passes,
            Ok(SideRead::Side(code)) => Rung::Answers(code),
            Err(escalation) => Rung::InBand(escalation),
        },
        PartialEq::eq,
    );
    match climbed {
        Err(_) => Err(BooleanError::ClassificationInvariant {
            what: "a tangent sector's two bounds curve to opposite sides",
        }),
        Ok(Climb::Answered { answer, .. }) => Ok(answer),
        Ok(Climb::Undecided(escalation)) => Err(escalation),
        // The exact-zero osculating residue (doc above): locally
        // conformal, so the pair's sense bit picks the Eq. 15.3 posture.
        Ok(Climb::Passed) => {
            if let Some(super::CoverSide::Off(side)) = recorded
                && !abstained.get()
            {
                // The side is of the other carrier's implicit form, whose
                // gradient may run against the face's outward normal.
                let gradient = geom_brep::implicit_gradient(other_surface, p).normalize();
                let outward = runs_outward(gradient, n_ref, band)?;
                return Ok(if outward == (side == Sign::Positive) {
                    SideCode::Out
                } else {
                    SideCode::In
                });
            }
            let posture = match crate::validate::decide(
                DeclaredSectorRead::LumpSenses,
                Margin::levered(sector_outward.vec().dot(n_ref), arm),
                band,
            ) {
                Ok(Sign::Positive) => super::tables::LumpPosture::Aligned,
                Ok(Sign::Negative) => super::tables::LumpPosture::Opposed,
                Ok(Sign::Zero) => {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "a tangent sector pair's outward normals are perpendicular",
                    });
                }
                Err(undecided) => return Err(BooleanError::with_read(undecided, Some(read))),
            };
            Ok(super::tables::posture_lump(op, on_side, posture))
        }
    }
}

/// **A declared-`Junction` sector's lump**: which side of the other
/// operand's material the sector's face lies on, at a site on the rim the
/// junction was certified over (`super::Junction`).
///
/// **Out, by the certificate, at every site on the rim.** The door glued
/// the pair a junction only where its two faces both end on the rim, the
/// outward normals aligned at every station round it (the routing's π
/// wedge), the faces leaving it on opposite sides wherever they meet,
/// abutting points included (`rim_wedge::departures`), and, but at such a
/// point, each operand's own edges on the rim convex creases
/// (`rim_wedge::rim_edges_convex`). A third face meets the vertex at such a
/// point, which is refused below. So in the plane normal to the rim at the
/// site, the sector's face leaves along the reverse of the other
/// face's direction, and the other operand's material there lies in the
/// wedge between the other face and its neighbour across the convex
/// edge, below π: the reverse direction is outside it, and so is every
/// direction of the sector's interior, which lies on the face's side of
/// the shared tangent plane's rim line. Nothing of the carriers' bend is
/// read: a junction claims no touch along the rim, so no second-order
/// descent applies (`tangent_lump` reads one only along a line).
///
/// **The certificate covers a rim edge's interior and a vertex where the
/// other operand's rim face and its neighbour across the rim are all
/// that meet** (R2's vertex case). At a vertex of the other operand on
/// the rim where a third face of its meets (a partial revolve's cut
/// plane, a corner), its material there is a cone, not the dihedral
/// wedge the convex rim edges close below π, and nothing the junction
/// read bounds that cone away from the sector's face. Such a site is
/// refused typed ([`BooleanError::CurvedBooleanUnsupported`] on the
/// sector's face), as is a site the reader cannot place on the rim (one
/// off it, or a junction whose record carries no circle): each is outside
/// what the certificate states. A placement in band, of the site on the
/// rim or of the other operand's vertex at it, is the rim's coincidence.
///
/// **Not yet answered**: no row reaches a sector site on a junction's rim
/// (the three mutants of the readers' Junction arms survive every elbow,
/// junction and tube-chain row), so a site the certificate covers is
/// refused typed too, as above, until one does.
#[allow(clippy::too_many_arguments)]
pub(super) fn junction_lump<T: geom::StoresFoot>(
    rim: Option<crate::rim_wedge::Rim<T>>,
    p: geom_core::Point3<T>,
    (other, other_face): (&Body<T>, FaceKey),
    on_side: Operand,
    sector_face: FaceKey,
    sector_kind: geom::SurfaceKind,
    read: DeclarationRead,
    band: Band,
) -> Result<SideCode, BooleanError> {
    let unplaced = || BooleanError::CurvedBooleanUnsupported {
        operand: on_side,
        face: sector_face,
        kind: sector_kind,
    };
    let rim = rim.ok_or_else(unplaced)?;
    let on = crate::rim_wedge::on_rim(rim, p, band).map_err(|refusal| {
        super::reduce::circle_refusal(
            AskedReading::of_rim_point(refusal, read),
            AskedReading::raise,
        )
    })?;
    if !on {
        return Err(unplaced());
    }
    // The other operand's vertex at the site, if it has one: the faces
    // meeting there must be its rim face and the one across the rim.
    for (vertex, _) in other.vertices() {
        let mut faces = other.faces_of_vertex_linked(vertex);
        if !faces.contains(&other_face) {
            continue;
        }
        let at = other.resolve_vertex_point(vertex, crate::live::Proven);
        let gap = Margin::of((at - p).norm());
        // question-mark: which — the vertex at the point names the faces that meet there.
        let off = crate::validate::decide(DeclaredSectorRead::JunctionSite, gap, band)
            .map_err(|undecided| BooleanError::with_read(undecided, Some(read)))?;
        if off != Sign::Zero {
            continue;
        }
        faces.sort_unstable();
        faces.dedup();
        if faces.len() > 2 {
            return Err(unplaced());
        }
    }
    // The certificate above states `Out`, but no geometry any row builds
    // reaches a sector site on a junction's rim, so no row would see this
    // arm answer wrongly; it refuses until one does
    // (`work/heldrecords/the-junction-sector-arms-are-reached-by-no-row.md`).
    Err(unplaced())
}

/// **A declared-`Junction` sector bound's side** at a v-v site on the
/// rim, refused with [`junction_lump`] until a row reaches it; on the
/// certificate it states: `On` for a bound
/// that IS the glued rim's edge (its edge a circle the rim's identity
/// ladder decides the rim, [`crate::rim_wedge::circle_is_rim`]), the edge
/// both sectors share; `Out` for every bound that leaves the rim, every
/// direction of the sector off the rim lying on the face's side of it,
/// outside the other operand's material. A bound that is NOT the rim's
/// edge yet whose direction is decided along the rim's tangent (a face
/// edge leaving the vertex tangent to the rim and curving off it, R1's
/// case) is neither: its first-order direction rides the rim while its
/// edge does not, so which side it leaves to is a second-order question
/// the junction never read. It is refused typed
/// ([`BooleanError::CurvedBooleanUnsupported`] on the sector's face). The
/// bound's sine against the rim's tangent is decided at the bound's own
/// reach, the first-order code's lever, under `DeclaredSectorRead::JunctionBoundRidesRim`;
/// in band it, or the edge's identity, is the rim's coincidence.
///
/// # Errors
///
/// As [`junction_lump`]; the tangent bound that is not the rim's edge;
/// either reading in band.
#[allow(clippy::too_many_arguments)]
pub(super) fn junction_bound_side<T: geom::StoresFoot>(
    rim: Option<crate::rim_wedge::Rim<T>>,
    p: geom_core::Point3<T>,
    (d, support): (Vec3<T>, crate::bound_side::BoundSupport<T>),
    other: (&Body<T>, FaceKey),
    on_side: Operand,
    sector_face: FaceKey,
    sector_kind: geom::SurfaceKind,
    read: DeclarationRead,
    band: Band,
) -> Result<SideCode, BooleanError> {
    let out = junction_lump(rim, p, other, on_side, sector_face, sector_kind, read, band)?;
    // Placed on the rim, so the rim is there.
    let Some(rim) = rim else {
        return Err(BooleanError::ClassificationInvariant {
            what: "a junction site placed on no rim",
        });
    };
    let in_band = |why| BooleanError::with_read(why, Some(read));
    if let Some(circle) = support.circle()
        && crate::rim_wedge::circle_is_rim(circle, rim, band).map_err(in_band)?
    {
        return Ok(SideCode::On);
    }
    let tangent = rim.axis().get().cross(p - rim.center()).normalize();
    let sine = d.normalize().cross(tangent).norm();
    match crate::validate::decide(
        DeclaredSectorRead::JunctionBoundRidesRim,
        Margin::levered(sine, support.lever()),
        band,
    )
    .map_err(|undecided| BooleanError::with_read(undecided, Some(read)))?
    {
        Sign::Zero => Err(BooleanError::CurvedBooleanUnsupported {
            operand: on_side,
            face: sector_face,
            kind: sector_kind,
        }),
        Sign::Positive | Sign::Negative => Ok(out),
    }
}

/// **The per-direction second-order side** of a declared-`Tangent`
/// sector pair: which side of the OTHER face's material does the
/// sector's carrier lie on along direction `d` from the tie point —
/// each carrier's graph acceleration over the shared tangent plane
/// toward `n̂_ref` ([`geom_brep::implicit_graph_acceleration`]; a graph
/// there by the declared tangency's first-order tie), differenced
/// across the two carriers and classified through the existing second-order
/// trilean (`geom_brep::EntersRead::SectorOrder2`,
/// `geom_brep::EntersRead::SectorOrder2Arm`). `On` is the honest
/// exact-zero: the direction rides the tangency locus (a curve on
/// either carrier along it separates at no order this kernel
/// measures) — the ON-direction machinery downstream adjudicates it,
/// exactly as a first-order On flows to the recl edge engine.
///
/// The second order is levered at `second` ([`SecondArm`]): along a
/// direction off the locus, at how far both faces run off it on that
/// side, answering only where both ends of that run read one side. A
/// side the two faces do not both run on reads no second order: the
/// touch does not decide the direction ([`SideRead::Abstains`]), and the
/// side comes from a cell of the other body that does lie beside it. A
/// direction along the locus rides it, `On`.
///
/// # Errors
///
/// A side's run in the sliver band escalates on the pair's side reading
/// (F6); one that does not read, or straddles, is
/// [`BooleanError::TangencyUnsupported`], and so is one whose nearer end
/// reads no sagitta where its farther end shows one (round an elliptic
/// cylinder the two are apart by up to the ratio of its semi-axes). The
/// second order's own reading
/// in band escalates, as does the bound's lean off the locus.
#[allow(clippy::too_many_arguments)]
pub(super) fn tangent_relative_side<T: Decide>(
    sector_surface: &geom::Surface<T>,
    other_surface: &geom::Surface<T>,
    other_outward: OutwardNormal<T>,
    p: geom_core::Point3<T>,
    d: Vec3<T>,
    (second, reach): (SecondArm<T>, Lever<T>),
    read: DeclarationRead,
    band: Band,
) -> Result<SideRead, BooleanError> {
    let n_ref = other_outward.vec();
    let d_hat = d.normalize();
    let graph_accel = |s| geom_brep::implicit_graph_acceleration(s, p, d_hat, n_ref);
    let accel = n_ref * (graph_accel(sector_surface) - graph_accel(other_surface));
    let side = |arm| {
        geom_brep::parting_side(
            accel,
            geom_brep::ReferenceNormal::of_face_outward(other_outward),
            arm,
            band,
        )
        .map(|enters| match enters {
            EntersMaterial::Enters => SideCode::In,
            EntersMaterial::Exits => SideCode::Out,
            EntersMaterial::Tangent => SideCode::On,
        })
        .map_err(|escalation| AskedReading::of_curving(escalation, read).raise())
    };
    let (across, runs) = match second {
        SecondArm::Sides { across, runs } => (across, runs),
        SecondArm::OwnReach => return side(reach).map(SideRead::Side),
    };
    // Which side of the locus the direction leaves to, over its reach.
    let lean = crate::validate::decide(
        DeclaredSectorRead::BoundSideOfLocus,
        Margin::levered(d_hat.dot(across), reach),
        band,
    )
    .map_err(|undecided| BooleanError::with_read(undecided, Some(read)))?;
    let run = match lean {
        Sign::Positive => runs[0],
        Sign::Negative => runs[1],
        Sign::Zero => return Ok(SideRead::Side(SideCode::On)),
    };
    let (near, far) = match run {
        SideArm::Beside { near, far } => (near, far),
        SideArm::Zero => return Ok(SideRead::Abstains),
        SideArm::InBand(_) => {
            return Err(AskedReading::held(AskedReading::of_side_arm(&run, read)));
        }
        SideArm::Unread => return Err(BooleanError::TangencyUnsupported),
    };
    match (side(near)?, side(far)?) {
        (at_near, at_far) if at_near == at_far => Ok(SideRead::Side(at_near)),
        // The run is known between its ends alone, and the sagitta shows at
        // the one and not at the other.
        (SideCode::On, _) | (_, SideCode::On) => Err(BooleanError::TangencyUnsupported),
        _ => Err(BooleanError::ClassificationInvariant {
            what: "a tangent sector bound's side reads apart at the two ends of the faces' run",
        }),
    }
}

/// **What a glued touch reads of one direction off its locus**
/// ([`tangent_relative_side`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SideRead {
    /// The side the touch's second order sets it to, `On` riding the
    /// locus.
    Side(SideCode),
    /// The two faces do not both run on the direction's side of the
    /// locus: the touch does not decide it.
    Abstains,
}

/// **The arm a declared-`Tangent` sector pair's second order is levered
/// at** (`crates/topo/README.md`, tier 3′): how far the two faces both
/// run off the locus the glue door kept, on each side of it
/// ([`geom_brep::shared_run_by_side`], read at rest,
/// [`super::GluedPairs::shared_run`]). A direction is levered at its own
/// side's run, not at a bound's own reach: a bound that runs past the
/// other face would read a sagitta definite that the region both faces
/// hold leaves in band.
#[derive(Clone, Copy, Debug)]
pub(super) enum SecondArm<T: geom_core::Real> {
    /// Each side's run: along `across`, then against it.
    Sides {
        /// The unit direction across the locus, toward the first side.
        across: Vec3<T>,
        /// The run on each side.
        runs: [SideArm<T>; 2],
    },
    /// A stand-in: each bound read at its own reach, as before the run
    /// was read. Where the door kept no locus (a tangency routed on a
    /// rim both faces end on, a handed tangency with no locus), and where
    /// the faces share no length of the locus and touch where they cross
    /// it ([`geom_brep::SharedRun::NoLength`]). Rows
    /// `a-tangency-the-door-keeps-no-locus-for-levers-its-sector-readings-at-a-bounds-own-reach`
    /// and `a-touch-at-a-point-of-the-locus-levers-its-sector-readings-at-a-bounds-own-reach`.
    OwnReach,
}

/// **One side's run off the locus** ([`SecondArm::Sides`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum SideArm<T: geom_core::Real> {
    /// The faces both run at least `near` and at most `far` that way,
    /// both definite: the sagitta is read at each.
    Beside { near: Lever<T>, far: Lever<T> },
    /// The faces do not both run that way: no second order is read.
    Zero,
    /// The run is in the sliver band.
    InBand(geom_core::Indeterminate),
    /// The run does not read, or its ends decide apart.
    Unread,
}

impl<T: geom_core::Real> SideArm<T> {
    /// One side's arm of its decided `run`.
    fn of(run: geom_brep::SharedRun<T>) -> Self {
        match run {
            geom_brep::SharedRun::Arm(arm) => match arm.beside() {
                Some((near, far)) => Self::Beside { near, far },
                None => Self::Zero,
            },
            geom_brep::SharedRun::InBand(diag) => Self::InBand(diag),
            geom_brep::SharedRun::Straddles
            | geom_brep::SharedRun::Unread(_)
            | geom_brep::SharedRun::NoLength => Self::Unread,
        }
    }

    fn projected(self) -> SideArm<T::Value> {
        match self {
            Self::Beside { near, far } => SideArm::Beside {
                near: near.projected(),
                far: far.projected(),
            },
            Self::Zero => SideArm::Zero,
            Self::InBand(diag) => SideArm::InBand(diag),
            Self::Unread => SideArm::Unread,
        }
    }
}

impl<T: geom_core::Real> SecondArm<T> {
    /// The arm of a glued pair's `run` off its kept locus.
    ///
    /// # Errors
    ///
    /// Where the faces' runs did not read each side: the pair's run in
    /// the sliver band escalates on the pair's side reading (F6), and one
    /// that does not read, or straddles, is
    /// [`BooleanError::TangencyUnsupported`]: no wider extent stands in
    /// for it.
    pub(super) fn of(
        run: Option<super::GluedRun<T>>,
        read: DeclarationRead,
    ) -> Result<Self, BooleanError> {
        use super::GluedRun;
        match run {
            Some(GluedRun::Sides(sides)) => Ok(Self::Sides {
                across: sides.across,
                runs: sides.runs.map(SideArm::of),
            }),
            None | Some(GluedRun::NoLength) => Ok(Self::OwnReach),
            Some(run @ GluedRun::InBand(_)) => {
                Err(AskedReading::held(AskedReading::of_glued_run(&run, read)))
            }
            Some(GluedRun::Unread) => Err(BooleanError::TangencyUnsupported),
        }
    }

    /// Both sides `arm` long, `across` the unit direction across the
    /// locus, for rows that read sectors with no glued record behind them.
    #[cfg(test)]
    pub(super) fn fixture(arm: f64, across: Vec3<f64>) -> SecondArm<f64> {
        let arm = geom_core::test_support::fixture_lever(arm);
        let side = SideArm::Beside {
            near: arm,
            far: arm,
        };
        SecondArm::Sides {
            across,
            runs: [side, side],
        }
    }

    /// This arm on the value channel
    /// ([`geom_core::Real::without_tangent`]).
    pub(super) fn projected(self) -> SecondArm<T::Value> {
        match self {
            Self::Sides { across, runs } => SecondArm::Sides {
                across: across.map(geom_core::Real::without_tangent),
                runs: runs.map(SideArm::projected),
            },
            Self::OwnReach => SecondArm::OwnReach,
        }
    }
}

/// **A sector built by hand at the origin**, for rows that read sectors
/// with no body behind them: from `start` to `end` on the tangent plane
/// with outward normal `normal`, its bounds chords `arm` long, its arm
/// `arm`, its half-edge and face the `n`th key, bending as `bend`.
#[cfg(test)]
pub(super) fn hand_sector(
    (start, end): (Vec3<f64>, Vec3<f64>),
    normal: Vec3<f64>,
    arm: f64,
    n: u64,
    bend: FaceBend<f64>,
) -> BoolSector<f64> {
    let key = slotmap::KeyData::from_ffi((1 << 32) | n);
    let o = Point3::new(0.0, 0.0, 0.0);
    let chord = |d: Vec3<f64>| BoundSupport::Chord {
        base: o,
        far: o + d * arm,
    };
    BoolSector {
        carried: None,
        he: HalfEdgeKey::from(key),
        start,
        end,
        start_reach: chord(start),
        end_reach: chord(end),
        face: FaceKey::from(key),
        at_vertex: StarFace::Tangent(OutwardNormal::from_chart(
            normal,
            geom_brep::FaceSense::ALONG,
        )),
        arm: geom_core::test_support::fixture_lever(arm),
        bend,
    }
}

/// A quarter-turn [`hand_sector`] on the plane through the origin with
/// unit normal `normal`.
#[cfg(test)]
pub(super) fn flat_corner(
    normal: Vec3<f64>,
    arm: f64,
    n: u64,
    bend: FaceBend<f64>,
) -> BoolSector<f64> {
    let start = normal.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
    hand_sector((start, normal.cross(start)), normal, arm, n, bend)
}

/// One potentially-intersecting sector pair with its four side codes
/// (the `sectors[]` record, typed).
#[derive(Clone, Copy, Debug)]
pub(super) struct PairRecord {
    /// Index into the A-side sector array.
    pub a: usize,
    /// Index into the B-side sector array.
    pub b: usize,
    /// A-sector (start, end) bound codes vs the B-sector's face.
    pub sa: (SideCode, SideCode),
    /// B-sector (start, end) bound codes vs the A-sector's face.
    pub sb: (SideCode, SideCode),
    /// Whether the pair still generates intersection geometry.
    pub intersect: bool,
    /// Why the pair is one coincidence, where it is: the record
    /// [`Self::coincident`] makes, every code `On`.
    pub coincident: Option<super::fan::Coincident>,
    /// Which ray of the two tangent planes' line `m = n_a × n_b` the pair
    /// search recorded the crossing on ([`cut_ray`]), `true` for `+m`; the
    /// germ read from the record's codes after reclassification is held
    /// to it (`insert::germ_dir`). `None` for any other record.
    pub ray: Option<bool>,
    /// Where that ray is at no one vertex of an operand whose face passes the
    /// point at two ([`super::pinch`]): a crossing that survives so refuses.
    pub unplaced: Option<super::pinch::Unplaced>,
    /// Whether A's bound read `On`, and B's, leaves along a ray that the other
    /// sector does not hold: its code is not one of that ray, and names none
    /// (`recl::spoken`).
    pub silent: [bool; 2],
}

impl PairRecord {
    /// The record of a pair the meeting read one coincidence
    /// ([`super::fan::Meeting::Coincident`]) whose sectors overlap: every
    /// code `On`, which sends it to the coincidence lump (`recl`), with
    /// why it is one coincidence. The codes say only that each sector's
    /// bounds lie on the other's face near the vertex; that the two faces
    /// are one carrier is `by`'s to say.
    pub(super) const fn coincident(a: usize, b: usize, by: super::fan::Coincident) -> Self {
        let on = (SideCode::On, SideCode::On);
        Self {
            a,
            b,
            sa: on,
            sb: on,
            intersect: true,
            coincident: Some(by),
            ray: None,
            unplaced: None,
            silent: [false; 2],
        }
    }

    /// Whether every code reads on: each sector's two bounds lie on the
    /// other's face near the vertex, to first order at the bounds' own
    /// reaches. It is a reading of the corner's neighbourhood: that the
    /// two faces are one carrier is the glue door's verdict
    /// ([`Self::coincident`]'s `Glued`), which four On codes do not make.
    pub(super) fn all_on(&self) -> bool {
        self.sa == (SideCode::On, SideCode::On) && self.sb == (SideCode::On, SideCode::On)
    }

    /// Whether this record reaches null-edge insertion: the one test
    /// [`super::insert::plan_null_pairs`] filters its survivors by,
    /// and the reduction reads to tell a vertex pair that crosses from
    /// one that only touches.
    pub(super) const fn survives(&self) -> bool {
        self.intersect
    }
}

/// Whether `dir` lies within the convex sector (Zero grazes count —
/// module docs). `strict` demands definite interior. `read` is what the
/// calling door read of the pair's declaration: the primitive takes
/// none of its own, and no declaration settles a direction's membership.
/// `dir` is a line with no reach of its own (two faces' intersection
/// direction), so its side of each bound is read at that bound's reach
/// ([`within_reaching`]). It need not be unit: two faces' line is read
/// un-normalized ([`rays_within`]).
///
/// Sense-invariant given the sector: `start`/`end` are traversal-
/// derived and `normal` already carries the sense, and `revert` flips
/// both together — a second sense fold here would cancel the one the
/// sector's face was read with and turn every membership test inside out.
pub(super) fn within<T: Decide>(
    s: &BoolSector<T>,
    dir: Vec3<T>,
    strict: bool,
    read: DeclarationRead,
    band: Band,
) -> Result<bool, BooleanError> {
    within_reaching(s, (dir, None), strict, read, band)
}

/// [`within`] for a direction that reaches `own` metres from the vertex
/// where it has a length of its own (a bound of the other sector, an
/// edge), `None` where it has none.
///
/// **A direction's side of a bound is read at the shorter of the two's
/// reaches**: for a unit direction the reading is `sin θ` times the
/// bound's reach, how far its far end lies off the direction's line, at
/// the length the side codes read the bound at ([`datum_code`]); a
/// direction with a reach of its own is known no farther than that
/// reach. Two faces' line, un-normalized, reads `sin θ · sin φ` times
/// the reach ([`rays_within`]). The sector's `arm`, the shorter chord of
/// its corner, is neither's: a short edge elsewhere at the corner would
/// leave in band a ray that the bound's own reach, and so its code,
/// reads definitely off.
pub(super) fn within_reaching<T: Decide>(
    s: &BoolSector<T>,
    (dir, own): (Vec3<T>, Option<Lever<T>>),
    strict: bool,
    read: DeclarationRead,
    band: Band,
) -> Result<bool, BooleanError> {
    let (t1, t2) = within_signs(s, (dir, own), read, band)?;
    Ok(if strict {
        t1 == Sign::Positive && t2 == Sign::Positive
    } else {
        t1 != Sign::Negative && t2 != Sign::Negative
    })
}

/// **The length one direction's side of another is read at**: the
/// shorter of the two's own reaches, `bound`'s alone where the
/// direction read against it has none (`own` is `None`: a face–face
/// line, a bisector). Every reading of two directions against each
/// other in the sector passes and the fate cuts takes its lever here
/// ([`within_reaching`]); each reach may be known only from both sides,
/// and the lever then is too.
pub(super) fn reading_lever<T: geom_core::Real>(
    bound: LeverBounds<T>,
    own: Option<LeverBounds<T>>,
) -> LeverBounds<T> {
    own.map_or(bound, |o| bound.min(o))
}

/// [`reading_lever`] of two reaches known exactly.
pub(super) fn exact_lever<T: geom_core::Real>(bound: Lever<T>, own: Option<Lever<T>>) -> Lever<T> {
    reading_lever(LeverBounds::Exact(bound), own.map(LeverBounds::Exact)).below()
}

pub(super) use crate::star::Leaned;

pub(super) use crate::star::leaned;

/// The star's order: germs it cannot tell apart are the sectors'
/// coincidence, and a sense in band is the directions'.
impl super::refusal_routes::OneQuestion for crate::star::GermOrderRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::Side | Self::Order => {
                BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot)
            }
            Self::Sense => BooleanDecision::DirectionSense,
        }
    }
}

/// **[`within_reaching`] for a direction with a curve behind it** (an
/// edge, or a divider's section of its face): against each bound of `s`
/// with a curve behind it, the curve's side of the bound is
/// [`curve_side`]'s; against any other bound, its direction's
/// ([`within_signs`]). `reach` is the direction's own.
pub(super) fn within_curve<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    bound: (
        Vec3<T>,
        BoundSupport<T>,
        Option<&BoundCurve<T, PartnerFace>>,
    ),
    band: Band,
) -> Result<bool, BooleanError> {
    Ok(within_curve_signs(s, bound, band)?.is_some())
}

/// Whether `s` holds the ray that the bound `which` of `other` leaves
/// along, as a bound or inside ([`within_curve`]).
pub(super) fn holds_bound<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    other: &BoolSector<T>,
    which: Which,
    band: Band,
) -> Result<bool, BooleanError> {
    let [start, end] = bound_curves(other);
    let bound = match which {
        Which::Start => (other.start, other.start_reach, start),
        Which::End => (other.end, other.end_reach, end),
    };
    within_curve(s, bound, band)
}

/// What read a direction's side of one bound ([`within_curve_signs`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadBy {
    /// The two are one edge ([`one_edge`]).
    OneEdge,
    /// The two directions ([`within_signs`]).
    Direction,
    /// The curve against the bound's wall ([`wall_side`]).
    Wall,
    /// The curve's direction charged for the two bends ([`charged_side`]).
    Charged,
}

/// [`within_curve`]'s two readings: which side of `start`, then of
/// `end`, the direction or its curve lies on, `Positive` toward the
/// other ([`within_signs`]), each with what read it; `None` where a bound
/// reads it decided outside. Within is a conjunction ([`every_holds`]),
/// so that bound answers though the other's reading is in band: a
/// direction opposite one bound is along that bound's line, and the
/// other bound decides it.
fn within_curve_signs<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    (dir, reach, curve): (
        Vec3<T>,
        BoundSupport<T>,
        Option<&BoundCurve<T, PartnerFace>>,
    ),
    band: Band,
) -> Result<Option<[(Sign, ReadBy); 2]>, BooleanError> {
    let direction = |side: Sign| (side, ReadBy::Direction);
    if let Some(apex) = s.apex() {
        let lever = |r: BoundSupport<T>| exact_lever(r.lever(), Some(reach.lever()));
        let (t1, t2) =
            super::fan::fan_within_signs(s, apex, (dir, lever), DeclarationRead::Moot, band)?;
        let reads = [t1, t2].map(direction);
        return Ok(reads
            .iter()
            .all(|&(side, _)| side != Sign::Negative)
            .then_some(reads));
    }
    let side = |which: Which| -> Result<(Sign, ReadBy), BooleanError> {
        let (bound, along) = match which {
            Which::Start => (
                s.carried.as_deref().and_then(|c| c.start.as_ref()),
                s.start_reach,
            ),
            Which::End => (
                s.carried.as_deref().and_then(|c| c.end.as_ref()),
                s.end_reach,
            ),
        };
        if let (Some(curve), Some(bound), Some(carried), StarFace::Tangent(n)) =
            (curve, bound, s.carried.as_deref(), s.at_vertex)
            && let Some((left, by)) =
                curve_side(curve, (dir, reach), bound, along, n.vec(), carried.at, band)?
        {
            // Toward the other bound is the start's left and the end's
            // right.
            let toward = match (which, left) {
                (Which::Start, _) | (Which::End, Sign::Zero) => left,
                (Which::End, Sign::Positive) => Sign::Negative,
                (Which::End, Sign::Negative) => Sign::Positive,
            };
            return Ok((toward, by));
        }
        within_side(
            s,
            which,
            (dir, Some(reach.lever())),
            DeclarationRead::Moot,
            band,
        )
        .map(direction)
    };
    let held = [const { core::cell::Cell::new(None) }; 2];
    let not_outside = |k: usize, which| {
        side(which).map(|read| {
            held[k].set(Some(read));
            read.0 != Sign::Negative
        })
    };
    let within = every_holds([&|| not_outside(0, Which::Start), &|| {
        not_outside(1, Which::End)
    }])?;
    Ok(match [held[0].get(), held[1].get()] {
        [Some(start), Some(end)] if within => Some([start, end]),
        _ => None,
    })
}

/// **Which side of `bound` a curve leaving the vertex `at` in the plane
/// with normal `n` goes**, `Positive` to the bound's left about `n` as it
/// leaves the vertex, `Zero` along it: against the bound's wall where it
/// reads ([`wall_side`]), else by the curve's direction `dir` at its reach
/// against the bound's, charged for the two carriers' bend
/// ([`charged_side`]); with which of the two read it. Two that are one edge
/// ([`one_edge`]) have no side, and that is asked before either. `None` where
/// both are lines: their directions read it exactly ([`within_signs`]).
fn curve_side<T: geom_brep::ScalarLanes>(
    curve: &BoundCurve<T, PartnerFace>,
    (dir, reach): (Vec3<T>, BoundSupport<T>),
    bound: &BoundCurve<T, PartnerFace>,
    along: BoundSupport<T>,
    n: Vec3<T>,
    at: Point3<T>,
    band: Band,
) -> Result<Option<(Sign, ReadBy)>, BooleanError> {
    if curve.carrier.as_line().is_some() && bound.carrier.as_line().is_some() {
        return Ok(None);
    }
    let along_it = Some((Sign::Zero, ReadBy::OneEdge));
    let same = |read: &Option<(Sign, ReadBy)>| matches!(read, Some((Sign::Zero, _)));
    where_one_edge(Some((curve, bound)), band, (along_it, same), || {
        if let Some(side) = wall_side(curve, bound, n, at, along.lever(), band)? {
            return Ok(Some((side, ReadBy::Wall)));
        }
        charged_side(curve, (dir, reach), bound, n, band).map(|side| Some((side, ReadBy::Charged)))
    })
}

/// What [`one_edge`] is left with where it does not show one edge.
const NO_ONE_EDGE: &str = "a member that shows one edge where the box does not is put on the record \
                           by `where_one_edge`, unless the box is answered alike";

/// **Whether two curves out of one vertex are one edge** ([`where_one_edge`]).
enum OneEdge {
    /// They are: each member reads so.
    Shown,
    /// They are not shown to be. Where some member of the box may show it, what
    /// was left undecided, off the record.
    Not(Wanting),
}

/// Two curves out of one vertex, where each side of a question holds one.
type CurvePair<'a, T> = Option<(
    &'a BoundCurve<T, PartnerFace>,
    &'a BoundCurve<T, PartnerFace>,
)>;

/// **What two curves out of one vertex answer where they are `one` edge, and
/// `otherwise`.** The two halves of a cut each hold a copy of its edge, whose
/// directions at the vertex need not agree to the band; one edge has no side of
/// itself, and is asked before any direction is read.
///
/// **A question left open is no answer**, and `otherwise` gives it, with nothing
/// on the record: a box in the band throughout has no member that shows one
/// edge. Where some member may, and the box is not answered as it is
/// (`alike`), the question goes on the record, so that the box is split and no
/// leaf certifies over it.
///
/// # Errors
///
/// `otherwise`'s, and a kernel fault of the meeting's.
fn where_one_edge<T: geom::StoresFoot, R>(
    pair: CurvePair<'_, T>,
    band: Band,
    (one, alike): (R, impl Fn(&R) -> bool),
    otherwise: impl FnOnce() -> Result<R, BooleanError>,
) -> Result<R, BooleanError> {
    let open = match pair {
        None => Wanting::default(),
        Some((a, b)) => match one_edge(a, b, band)? {
            OneEdge::Shown => return Ok(one),
            OneEdge::Not(open) => open,
        },
    };
    let read = otherwise();
    if !read.as_ref().is_ok_and(alike) {
        let _ = open.rests();
    }
    read
}

/// [`where_one_edge`]'s question: whether the two run together from the vertex
/// to one far end: that end, then [`runs_along`]. Nothing is asked of their
/// ends at the vertex, which is one, and it is asked of no pair of lines, whose
/// directions read that exactly.
///
/// # Errors
///
/// A kernel fault of the meeting's.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a road that does not show one edge is not taken, and what its members could have shown is handed back (ledger row F84)"
)]
fn one_edge<T: geom::StoresFoot>(
    a: &BoundCurve<T, PartnerFace>,
    b: &BoundCurve<T, PartnerFace>,
    band: Band,
) -> Result<OneEdge, BooleanError> {
    use geom_brep::curve_pair::{
        EdgePairPose, MeetRead, PairWalkRead, Sense, Span, meet_with_route,
    };
    use geom_core::decision::Decision as _;
    let not = Ok(OneEdge::Not(Wanting::default()));
    if a.carrier.as_line().is_some() && b.carrier.as_line().is_some() {
        return not;
    }
    let [sa, sb] = [a, b].map(|c| Span::new(&c.carrier, c.params));
    // Told by the far ends, most pairs of a corner are never met.
    let mut open = Wanting::default();
    if let Some((p, q)) = far_end(&sa, a.from).zip(far_end(&sb, b.from)) {
        let gap = k_stats::one_sided(MeetRead::Same, Margin::norm3(p - q), band, NO_ONE_EDGE);
        if gap.answers_among(SizedPass::Zero, &mut open).is_none() {
            return Ok(OneEdge::Not(open));
        }
    }
    // Which way the second runs where the two leave the vertex together: two
    // copies of a loop can leave it opposite ways round.
    let out = if a.from == b.from {
        Sense::Same
    } else {
        Sense::Opposite
    };
    let mut route = k_stats::Recorded::default();
    let run = k_stats::sealed(|| {
        let (met, read_by) = meet_with_route(&sa, &sb, band);
        route = read_by;
        runs_along(met).map(|run| run == Some(out))
    });
    match run.look() {
        Ok(true) => return run.splice().map(|_| OneEdge::Shown),
        Err(why) if why.refusal().is_err() => {
            return run.splice().map(|_| OneEdge::Not(Wanting::default()));
        }
        // discard: not-a-search — one question is asked once, and what it left undecided is read
        // off its route below and handed back
        Ok(false) | Err(_) => {}
    }
    // Two copies are shown one curve by how far they part alone, so where every
    // such reading left is past the zero over the whole box, no member shows it.
    // Two spirics leave one wherever a member may. The answer's own record says
    // none of it, so this reads the meeting's route.
    let shows = |of| {
        of == EdgePairPose::OneCurve.erased()
            || PairWalkRead::of(of).is_some_and(PairWalkRead::shows_one_curve)
    };
    // Two nets shown apart do not part their curves, one of which may be cut out
    // of the other: `InStep` asks that, and where it was not read, no member's
    // answer is known.
    let decided = (route.verdicts.iter()).map(|v| (v.predicate, v.sign == Sign::Zero));
    let decided = decided.filter(|&(of, zero)| zero || of != PairWalkRead::OneSpline.erased());
    let undecided = route.escalations.iter();
    let undecided = undecided.map(|e| (e.predicate(), e.source.may_be_zero()));
    let mut read = decided.chain(undecided).filter(|&(of, _)| shows(of));
    let spirics = [a, b].map(|c| c.carrier.kind()) == [geom::CurveKind::Spiric; 2];
    let first = read.next();
    let no_members = match first {
        None => spirics,
        Some((_, zero)) => !zero && !read.any(|(_, zero)| zero),
    };
    let open = Wanting::left_by(&route);
    let _not_taken = run.dropped_under("F84");
    if no_members || !open.may_settle() {
        return not;
    }
    Ok(OneEdge::Not(open))
}

/// The end of `span` away from the vertex that it leaves at `from`.
fn far_end<T: Decide>(
    span: &geom_brep::curve_pair::Span<'_, T>,
    from: geom_brep::curve_pair::SpanEnd,
) -> Option<Point3<T>> {
    let mut ends = span.ends().map(|(_, p)| p);
    match from {
        geom_brep::curve_pair::SpanEnd::Start => ends.last(),
        geom_brep::curve_pair::SpanEnd::Stop => ends.next(),
    }
}

/// The direction a bound leaves the vertex along: its carrier's
/// derivative at its vertex end, reversed where that is the span's stop.
fn leaving<T: Decide>(bound: &BoundCurve<T, PartnerFace>) -> (T, Vec3<T>) {
    use geom_brep::curve_pair::SpanEnd;
    match bound.from {
        SpanEnd::Start => (bound.params.0, bound.carrier.deriv(bound.params.0)),
        SpanEnd::Stop => (bound.params.1, -bound.carrier.deriv(bound.params.1)),
    }
}

/// **Which side of `bound` a curve leaving the vertex `at` in the plane
/// with normal `n` goes, read against the bound's wall**
/// ([`geom_brep::curve_face::carrier_distance::wall`]): the curve's
/// [`departure`](geom_brep::curve_face::carrier_distance::departure)
/// from the wall, up to its first meeting with it past the vertex. The
/// wall's positive side is the bound's left or right as its normal at the
/// vertex reads against the bound's left about `n`, a cosine levered at
/// the bound's `arm`. `None` where the bound has no wall, that sense is
/// decided zero, or the departure reads no meeting of the vertex; a
/// departure in band escalates.
fn wall_side<T: geom_brep::ScalarLanes>(
    curve: &BoundCurve<T, PartnerFace>,
    bound: &BoundCurve<T, PartnerFace>,
    n: Vec3<T>,
    at: Point3<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<Option<Sign>, BooleanError> {
    use geom_brep::curve_face::carrier_distance::{
        DepartureRefusal, Leaves, departure, distance, wall,
    };
    use geom_brep::curve_pair::Span;
    let Some(surface) = wall(&bound.carrier, n, at, band) else {
        return Ok(None);
    };
    let Some((_, _, normal)) = distance(&surface, at) else {
        return Ok(None);
    };
    let left = n.normalize().cross(leaving(bound).1.normalize());
    let above_is_left = match decide(
        SectorPairRead::Wall,
        Margin::levered(normal.dot(left), arm),
        band,
    )? {
        Sign::Positive => true,
        Sign::Negative => false,
        Sign::Zero => return Ok(None),
    };
    let span = Span::new(&curve.carrier, curve.params);
    let reads = [SectorPairRead::WallDeparture, SectorPairRead::Wall];
    let own = normal.map(geom_core::Real::without_tangent);
    let leaves = match departure(reads, &span, curve.from, (&surface, own), band) {
        Ok(leaves) => leaves,
        Err(DepartureRefusal::InBand(Some(why))) => return Err(why.into()),
        Err(_) => return Ok(None),
    };
    Ok(Some(match (leaves, above_is_left) {
        (Leaves::On, _) => Sign::Zero,
        (Leaves::Above, true) | (Leaves::Below, false) => Sign::Positive,
        _ => Sign::Negative,
    }))
}

/// **The lever of a bend no curvature bound bounds** (a crease): the least
/// positive one, whose charge clears no verdict ([`charged_side`]).
const CREASE_LEVER: f64 = f64::MIN_POSITIVE;

/// **A curve's side of a bound where no wall reads it** ([`curve_side`]):
/// its direction `dir` at its reach against the bound's left about `n`,
/// charged for the larger curvature either carrier has over its span
/// ([`geom::carrier_speed::curvature_hi_over`]), as [`charged_read`]
/// charges a face's. A verdict the charge clears stands; one it does not
/// clear is undecided, the curvature being a bound
/// ([`BooleanDecision::PierceCurvature`]). A
/// carrier whose curvature has no finite bound (a crease) clears no
/// charge. A first-order tie (the curve leaving along the bound) is
/// `Zero`, not descended: along the bound, [`runs_into`] reads it one
/// order down.
fn charged_side<T: Decide>(
    curve: &BoundCurve<T, PartnerFace>,
    (dir, reach): (Vec3<T>, BoundSupport<T>),
    bound: &BoundCurve<T, PartnerFace>,
    n: Vec3<T>,
    band: Band,
) -> Result<Sign, BooleanError> {
    let kappa = geom::carrier_speed::curvature_hi_over(&curve.carrier, curve.params).max(
        geom::carrier_speed::curvature_hi_over(&bound.carrier, bound.params),
    );
    let lever = if geom_core::is_finite_length(kappa) {
        T::one() / kappa
    } else {
        T::from_f64(CREASE_LEVER)
    };
    let datum = FaceDatum {
        reference: geom_brep::ReferenceNormal::of_germ(n, leaving(bound).1),
        bend: FaceBend::Plane,
        lever: Some(ChargeLever::Formed(lever)),
    };
    match crate::bound_side::read(dir, reach, datum, Reading::plain(band))
        .map_err(|fault| bound_refusal(fault, band))?
    {
        FirstOrder::Off(side) => Ok(match code_of(side) {
            SideCode::Out => Sign::Positive,
            SideCode::In => Sign::Negative,
            SideCode::On => Sign::Zero,
        }),
        FirstOrder::Tied(tie) => {
            charge_tie(Some((&tie.by, tie.decided)), band)?;
            Ok(Sign::Zero)
        }
    }
}

/// [`within_reaching`]'s two readings of `dir` against `s`'s bounds:
/// which side of `start`, then of `end`, it lies on, `Positive` toward
/// the other.
fn within_signs<T: Decide>(
    s: &BoolSector<T>,
    (dir, own): (Vec3<T>, Option<Lever<T>>),
    read: DeclarationRead,
    band: Band,
) -> Result<(Sign, Sign), BooleanError> {
    let lever = |r: BoundSupport<T>| exact_lever(r.lever(), own);
    if let Some(apex) = s.apex() {
        return super::fan::fan_within_signs(s, apex, (dir, lever), read, band);
    }
    let side = |which| within_side(s, which, (dir, own), read, band);
    Ok((side(Which::Start)?, side(Which::End)?))
}

/// One of [`within_signs`]' two readings, away from an apex.
fn within_side<T: Decide>(
    s: &BoolSector<T>,
    which: Which,
    (dir, own): (Vec3<T>, Option<Lever<T>>),
    read: DeclarationRead,
    band: Band,
) -> Result<Sign, BooleanError> {
    let (turn, reach) = match which {
        Which::Start => (s.start.cross(dir), s.start_reach),
        Which::End => (dir.cross(s.end), s.end_reach),
    };
    let side = Margin::levered(turn.dot(s.tangent().vec()), exact_lever(reach.lever(), own));
    decide(WithinSectorRead::Within, side, band)
        .map_err(|why| BooleanError::with_read(why, Some(read)))
}

/// **Which rays of `line` lie within every one of `sectors`**:
/// `(+line, −line)`, each `true` where [`within`] holds it in all.
///
/// The line is read scaled by its lean ([`Leaned::line`]): two faces'
/// line is read un-normalized, `m = n_a × n_b`, so its lean scales the
/// reading as [`leaned`] scales one. Read against a bound `e`
/// of `a`'s sector at `e`'s reach `L`, it measures
/// `L·(m × e)·n_a = L·((n_a·e) cos φ − n_b·e)`: the bound's own
/// departure from `a`'s plane, foreshortened by `cos φ`, less its far
/// end's offset from `b`'s plane. The two terms can add or cancel; the
/// first is within the zero wherever `a` holds its bound. For a straight
/// bound the second is what its side code reads at the chord's far point
/// ([`datum_code`]); a curved bound's code reads the edge where this
/// reads its tangent. The unit line would divide the whole by
/// `|m| = sin φ`, so a far end within the zero of both planes would read
/// off their line wherever the two faces are near parallel.
pub(super) fn rays_within<T: geom_brep::ScalarLanes>(
    line: Leaned<T>,
    sectors: &[&BoolSector<T>],
    read: DeclarationRead,
    band: Band,
) -> Result<(bool, bool), BooleanError> {
    // Any sector not holding `d` answers `false`, whatever an earlier
    // sector read; one in band refuses only where every other holds.
    let holds = |d| {
        // any-climb: pin — a_sector_not_holding_the_line_answers_past_one_in_band
        climb_every(
            WithinSectorRead::RayWithin,
            sectors,
            |s| within(s, d, false, read, band),
            BooleanError::refusal,
        )
    };
    let m = line.line();
    Ok((holds(m)?, holds(-m)?))
}

/// The sector's bounds that are edges of its face, with their unit
/// directions: `end` is `s.he`'s edge, `start` the next orbit
/// half-edge's. A subdivision bisector is no edge.
pub(super) fn bound_edges<T: Decide>(
    body: &Body<T>,
    s: &BoolSector<T>,
) -> Vec<(crate::entity::EdgeKey, Vec3<T>)> {
    bound_reaches(body, s)
        .into_iter()
        .map(|(e, dir, _)| (e, dir))
        .collect()
}

/// [`bound_edges`] with each bound's [`BoundSupport`].
pub(super) fn bound_reaches<T: Decide>(
    body: &Body<T>,
    s: &BoolSector<T>,
) -> Vec<(crate::entity::EdgeKey, Vec3<T>, BoundSupport<T>)> {
    let edge = |he| proven(&body.half_edges, he, EntityId::HalfEdge).edge;
    let mut out = Vec::new();
    if s.end_edge() {
        out.push((edge(s.he), s.end, s.end_reach));
    }
    if s.start_edge() {
        out.push((edge(body.proven_orbit_step(s.he)), s.start, s.start_reach));
    }
    out
}

/// **The one fold rule for an on-bound**: an edge read On against the
/// partner face, between bounds read `before` and `after`, joins the In
/// run unless both neighbours read Out. Both classifiers call it — the
/// vertex-on-face resolution of its entries and the vertex-vertex
/// attribution of an edge-sector crossing — so at every site, in every
/// op, a section segment along the edge is attributed to the flanking
/// sector on the Out side, and the two ends of the segment put their
/// null edges into the same face. There are two exceptions, each an
/// edge-edge germ placed on the flanker inside the other solid's wedge:
/// a germ along an edge that two crossing pairs at one vertex both cross
/// along, which folds Out in both, at both of the edge's ends, each of
/// which is a v-v site of both pairs once the reduction has split the
/// edges there ([`super::recl::Reversed`]); and a germ of a wedge that
/// crosses both wedges of a slit's or ring's line, so the line's two
/// germs lie apart on their own sides (`recl::onto_inside`).
pub(super) fn fold_on_bound(before: SideCode, after: SideCode) -> SideCode {
    match (before, after) {
        (SideCode::Out, SideCode::Out) => SideCode::Out,
        _ => SideCode::In,
    }
}

/// One of an on-bound's two flanking sectors, in orbit order: `Before`
/// holds the bound as its START, `After` as its END.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Flank {
    /// The flanker holding the on-bound as its start.
    Before,
    /// The flanker holding the on-bound as its end.
    After,
}

/// **Where [`fold_on_bound`] puts the crossing** at an on-bound whose
/// flankers' other bounds read `before` and `after`: on the flanker
/// whose key is not the fold, since the on-bound joins the run its
/// fold names and the transition lies across that flanker. `None` when
/// both keys read the fold: the run goes on through the bound and
/// nothing crosses there. Every attribution of a crossing along an
/// edge calls this: the vertex-vertex edge-sector and edge-edge
/// resolutions ([`super::recl`]).
pub(super) fn crossing_flank(before: SideCode, after: SideCode) -> Option<Flank> {
    let fold = fold_on_bound(before, after);
    match (before == fold, after == fold) {
        (true, false) => Some(Flank::After),
        (false, true) => Some(Flank::Before),
        _ => None,
    }
}

/// One operand's side of a germ: the sector the germ was attributed to
/// at `site` of `body`, and its bounds' readings against the partner
/// face as first read, before any rewrite.
#[derive(Clone, Copy)]
pub(super) struct GermSide<'a, T: geom_core::Real> {
    pub body: &'a Body<T>,
    pub operand: Operand,
    pub site: VertexKey,
    pub sector: &'a BoolSector<T>,
    pub read: (SideCode, SideCode),
}

/// Where an edge leaving a site lies against the partner past it, in
/// rank order: what the reduction recorded at its far end, or for a
/// closed edge where its own carrier runs ([`closed_reach`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Touch {
    /// No contact: the edge leaves the partner.
    Apart,
    /// On the partner's boundary: a far end in a vertex pair, or a
    /// closed edge's midpoint on a face's boundary.
    Boundary,
    /// Inside a face of the partner.
    Face,
}

/// A bound of a germ's sector read On: the edge, and its far end.
#[derive(Clone, Copy)]
struct Along {
    edge: crate::entity::EdgeKey,
    far: VertexKey,
}

/// **The cell a germ lies in** ([`super::Locus`]) on one operand, where
/// the partner holds the germ inside a face. The germ ray is the
/// intersection of the sector's face with the partner face, so a bound
/// read On is tangent to it. That bound's edge is the germ's cell only
/// when the segment runs along it, and the reduction says when it does
/// not: it splits an edge at every crossing of the partner, so an edge
/// lying on the partner ends where it records a touch. An edge whose far
/// end it records none at leaves the partner, the germ is only tangent
/// to it, and it stays inside the sector's face, as it does under a
/// bisector or with no bound On. A closed edge's far end is the site
/// itself, whose record is the site's own contact, so whether it runs
/// along the partner's face `partner` (the one the germ runs in on the
/// other operand) is read from its own carrier instead ([`closed_reach`]).
/// There it cannot lie in the face's plane outside its trim: it leaves
/// the site into the face along the germ, and the sweep would split it
/// where it crossed out. Called by every site kind, before that site's
/// surgery moves the orbit the bounds are read from.
///
/// Against a plane, a bound On at the site and a touch at the far end put
/// a conic in it. Against a curved partner they do not: an arc can touch it
/// at one end and meet it again at the other. That arc never gets here only
/// because the crossing layer refuses it
/// (`work/tang/two-balls-touching-pole-to-pole-refuse-at-the-crossing-layer.md`).
pub(super) fn germ_locus<T: crate::props::AtRestPolicy>(
    side: GermSide<'_, T>,
    partner: (&Body<T>, FaceKey),
    contacts: &super::ReductionContacts,
    band: Band,
) -> Result<super::Locus, BooleanError> {
    let Some(e) = along(side)? else {
        return Ok(super::Locus::InFace(side.sector.face));
    };
    let on = match closed_reach(side, e, (partner.0, &[partner.1]), band)? {
        None => touch(side, e.far, contacts)? != Touch::Apart,
        Some(ClosedReach::Off) => false,
        Some(ClosedReach::On(..)) => true,
        Some(ClosedReach::Beside) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a closed edge along a germ lies in the plane of the face the germ runs \
                       in, outside its trim",
            });
        }
    };
    Ok(if on {
        germ_along(e.edge)
    } else {
        super::Locus::InFace(side.sector.face)
    })
}

/// The cell of a germ that runs along `edge` ([`super::Locus`]).
pub(super) fn germ_along(edge: crate::entity::EdgeKey) -> super::Locus {
    super::Locus::OnEdge(edge)
}

/// **Both operands' cells of a germ at a vertex pair** ([`germ_locus`]
/// on each). Where both sectors hold a bound read On, the two edges
/// leave the site together: they are one segment when the reduction
/// paired their far ends ([`one_segment`]), and otherwise they part,
/// and the segment runs along
/// at most one of them: the one whose far end lies deeper in the
/// partner by what the reduction recorded there ([`Touch`]), or, where
/// both are recorded alike, the one whose curve runs inside the
/// partner's face ([`runs_in`]). The other germ is only tangent to its
/// edge, and lies in the face its curve enters ([`tangent_face`]). Two
/// edges recorded alike that the face test does not separate stay
/// `OnEdge` both. A closed edge's far end is the site itself, so where
/// it runs is read from its carrier in its far end's place
/// ([`closed_reach`]), against every face around the partner's site,
/// where an open edge's far end is read from the records. Two closed
/// edges both on the partner's boundary are one segment
/// ([`one_segment`]).
pub(super) fn germ_loci<T: crate::props::AtRestPolicy>(
    a: GermSide<'_, T>,
    b: GermSide<'_, T>,
    contacts: &super::ReductionContacts,
    declared: &super::GluedPairs<T>,
    band: Band,
) -> Result<(super::Locus, super::Locus), BooleanError> {
    use super::Locus::{InFace, OnEdge};
    let (Some(ea), Some(eb)) = (along(a)?, along(b)?) else {
        return Ok((
            germ_locus(a, (b.body, b.sector.face), contacts, band)?,
            germ_locus(b, (a.body, a.sector.face), contacts, band)?,
        ));
    };
    let reach = |side: GermSide<'_, T>, e: Along, partner: GermSide<'_, T>| {
        let faces = faces_at(partner.body, partner.site).map_err(stale_site)?;
        Ok::<_, BooleanError>(
            closed_reach(side, e, (partner.body, &faces), band)?.map(ClosedReach::touch),
        )
    };
    let (ca, cb) = (reach(a, ea, b)?, reach(b, eb, a)?);
    let (ta, tb) = match (ca, cb) {
        (Some((Touch::Boundary, _)), Some((Touch::Boundary, _))) => {
            return one_segment(a, ea, b, eb, declared, band);
        }
        (Some((ta, _)), Some((tb, _))) => (ta, tb),
        (ca, cb) => {
            let (far_a, far_b) = (site_of(a.body, ea.far)?, site_of(b.body, eb.far)?);
            if contacts
                .vv()
                .any(|c| far_a.contains(&c.a) && far_b.contains(&c.b))
            {
                return one_segment(a, ea, b, eb, declared, band);
            }
            (
                ca.map_or_else(|| touch(a, ea.far, contacts), |c| Ok(c.0))?,
                cb.map_or_else(|| touch(b, eb.far, contacts), |c| Ok(c.0))?,
            )
        }
    };
    // A closed edge's segment lies in the face its midpoint was read in.
    let tangent = |side: GermSide<'_, T>, partner: GermSide<'_, T>, e: Along| {
        let held = match (side.operand, ca, cb) {
            (Operand::A, _, Some((_, f))) | (Operand::B, Some((_, f)), _) => f,
            _ => tangent_face(side, partner, e.edge, contacts)?,
        };
        Ok::<_, BooleanError>(InFace(held.unwrap_or(side.sector.face)))
    };
    Ok(match ta.cmp(&tb) {
        core::cmp::Ordering::Greater => (OnEdge(ea.edge), tangent(b, a, ea)?),
        core::cmp::Ordering::Less => (tangent(a, b, eb)?, OnEdge(eb.edge)),
        core::cmp::Ordering::Equal if ta == Touch::Apart => {
            (InFace(a.sector.face), InFace(b.sector.face))
        }
        core::cmp::Ordering::Equal => {
            match (
                runs_in((a, ea, ca), (b, eb), band)?,
                runs_in((b, eb, cb), (a, ea), band)?,
            ) {
                (Some(true), Some(false)) => (OnEdge(ea.edge), tangent(b, a, ea)?),
                (Some(false), Some(true)) => (tangent(a, b, eb)?, OnEdge(eb.edge)),
                _ => (OnEdge(ea.edge), OnEdge(eb.edge)),
            }
        }
    })
}

/// The certified curve of a germ edge.
fn germ_curve<T: Decide>(
    body: &Body<T>,
    edge: crate::entity::EdgeKey,
) -> Result<&geom_brep::EdgeCurve<T>, BooleanError> {
    body.proven_edge(edge)
        .certified()
        .ok_or(BooleanError::ClassificationInvariant {
            what: "a germ edge is null scaffolding",
        })
}

/// **Two edges leaving a site along the germ, with paired far ends,
/// are one segment** when they are one curve from end to end: by
/// structure where both are lines or circles, or both are sections of one
/// plane and one cylinder or cone, and otherwise where the two curves
/// read so ([`one_run`]). Each is tangent to the germ at the site, and
/// the sweep splits an edge at every crossing of the partner, so neither
/// passes the other's far end.
///
/// - A line or circle meets a line or circle tangent to it at the site
///   at no other point unless the two are one curve, so the paired far
///   ends make them one.
/// - Where the glue door verified each edge's two faces one carrier
///   with the partner's two, crosswise, one a plane and the other a
///   cylinder or cone ([`same_construction`]), both edges lie on that
///   plane's section of the quadric. That section is one conic, which
///   has one branch through the site along the germ; or a line pair
///   (the plane through a cone's apex, or along a cylinder's rulings),
///   whose two lines cross at most at one point and there in two
///   directions, so the two edges leaving the site along one direction
///   are on one line. Either way they are one curve. Two curved
///   carriers can meet in two branches tangent at a point, so the
///   identity is read only where one of the two is a plane.
///
/// The first two are structure, not a test: no reading of the two curves
/// could answer otherwise. Any other conic or spline can meet such a
/// partner again, so its curve is read, and a pair that does not read as
/// one curve is refused ([`BooleanError::GermEdgeCarrierUnsupported`]).
///
/// Two closed edges (each one vertex, both its ends) pair their far
/// ends, the site, always: [`germ_loci`] asks [`closed_reach`] first,
/// and comes here where both run along the partner's boundary.
fn one_segment<T: crate::props::AtRestPolicy>(
    a: GermSide<'_, T>,
    ea: Along,
    b: GermSide<'_, T>,
    eb: Along,
    declared: &super::GluedPairs<T>,
    band: Band,
) -> Result<(super::Locus, super::Locus), BooleanError> {
    let one = Ok((germ_along(ea.edge), germ_along(eb.edge)));
    if same_construction(a, ea, b, eb, declared)? {
        return one;
    }
    let (ca, cb) = (germ_curve(a.body, ea.edge)?, germ_curve(b.body, eb.edge)?);
    let simple = |c: &geom_brep::EdgeCurve<T>| {
        matches!(
            c.carrier(),
            geom::Curve3::Line(_) | geom::Curve3::Circle(..)
        )
    };
    if (simple(ca) && simple(cb)) || one_run(&span_of(ca), &span_of(cb), band)? {
        return one;
    }
    let (side, e) = if simple(ca) { (b, eb) } else { (a, ea) };
    Err(BooleanError::GermEdgeCarrierUnsupported {
        operand: side.operand,
        edge: side
            .body
            .split_root(e.edge, |_| false)
            .map_err(BooleanError::SplitLineage)?,
        closed: false,
    })
}

/// The span `edge` holds of its carrier.
fn span_of<T: Decide>(edge: &geom_brep::EdgeCurve<T>) -> geom_brep::curve_pair::Span<'_, T> {
    geom_brep::curve_pair::Span::new(edge.carrier(), edge.params())
}

/// **Whether two edges are one curve from end to end**: they read as one
/// curve sharing a run of positive length
/// ([`geom_brep::curve_pair::Meetings::shares_a_run`]), each end of the
/// one is at the end of the other that the run brings it to, and they meet
/// nowhere beside the run ([`geom_brep::curve_pair::Meetings::as_one`]).
///
/// All three are needed. The run alone may be a part of either edge, whose
/// ends are then apart. And a curve that crosses itself holds two edges
/// with one pair of ends that share only a part: the longer one's end is
/// outside the run and at an end of the other, where the two meet beside
/// the run.
///
/// Which way each edge runs is not asked: two halves of one cut hold
/// their edge on one net, each running its own way.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where a reading of the pair falls in the
/// band, and [`BooleanError::ClassificationInvariant`] where two of them
/// contradict. A pair the reader has no answer for is `false`: nothing
/// says it is one curve.
fn one_run<T: geom::StoresFoot>(
    a: &geom_brep::curve_pair::Span<'_, T>,
    b: &geom_brep::curve_pair::Span<'_, T>,
    band: Band,
) -> Result<bool, BooleanError> {
    use geom_brep::curve_pair::Sense;
    let Some(sense) = runs_along(geom_brep::curve_pair::meet(a, b, band))? else {
        return Ok(false);
    };
    let mut across: Vec<_> = b.ends().map(|(_, p)| p).collect();
    if sense == Sense::Opposite {
        across.reverse();
    }
    let ends = a.ends().map(|(_, p)| p).zip(across);
    ends_apart(ends, band)
        .map(|apart| !apart)
        .map_err(|undecided| AskedReading::of_one_cuts_end(undecided).raise())
}

/// **Which way two spans run along each other, by what they `met` at**: `Some`
/// where they are one curve that shares a run of positive length, and meet
/// nowhere beside it. It is the core of [`one_run`] and of a corner's [`one_edge`], and says nothing of their
/// ends: a span and a part of it read so. The one asks both ends of each, and
/// refuses on what is undecided; the other knows one end of each for one vertex,
/// asks which way they leave it and where they end, and is no answer where that
/// is undecided.
///
/// # Errors
///
/// As [`one_run`], but for the ends.
fn runs_along<T: geom::StoresFoot>(
    met: Result<geom_brep::curve_pair::Meetings<T>, geom_brep::curve_pair::MeetRefusal<T>>,
) -> Result<Option<geom_brep::curve_pair::Sense>, BooleanError> {
    use geom_brep::curve_pair::{AsOne, MeetKind};
    let met = match met {
        Ok(met) => met,
        Err(refusal) => {
            return match refusal.fault.kind() {
                kind @ (MeetKind::Escalated(_) | MeetKind::Touch(_)) => {
                    Err(AskedReading::held(AskedReading::of_one_cut(kind)))
                }
                MeetKind::Unread(_) => Ok(None),
                MeetKind::Fault { what } => Err(BooleanError::ClassificationInvariant { what }),
            };
        }
    };
    Ok(match met.as_one() {
        AsOne::One { sense, beside } if met.shares_a_run() && beside.is_empty() => Some(sense),
        AsOne::One { .. } | AsOne::Two => None,
    })
}

/// **Whether some pair of `ends` is apart** ([`one_run`]): one is enough,
/// whatever another reads. One question, [`SectorPairRead::EndsApart`],
/// whose answer is all that [`one_run`] goes on from.
///
/// # Errors
///
/// A pair read in the band, where none is apart.
fn ends_apart<T: Decide>(
    ends: impl IntoIterator<Item = (Point3<T>, Point3<T>)>,
    band: Band,
) -> Result<bool, geom_core::Escalation<geom_brep::curve_pair::MeetRead>> {
    // any-climb: pin — an_end_apart_answers_past_one_in_the_gap
    climb_any(
        SectorPairRead::EndsApart,
        ends,
        |(p, q)| {
            decide(
                geom_brep::curve_pair::MeetRead::Same,
                Margin::norm3(p - q),
                band,
            )
            .map(|sign| sign != Sign::Zero)
        },
        |undecided| Ok(Refusal::Margin(undecided.erased())),
    )
}

/// Whether the faces either side of `ea` and of `eb` pair crosswise
/// as carriers the glue door verified one
/// ([`super::GluedPairs::verified_one_carrier`]), one of the two a plane
/// and the other a cylinder or cone: the two edges are then sections of
/// one plane and one quadric ([`one_segment`]). A plane meets a sphere
/// in a circle and two faces on one plane are one face, so neither
/// reaches here past the kind rule. An edge bounding one face on both
/// sides (a wrap edge) is no section of two faces.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where a germ edge's half
/// has no mate or no face, or a face's carrier does not read.
fn same_construction<T: crate::props::AtRestPolicy>(
    a: GermSide<'_, T>,
    ea: Along,
    b: GermSide<'_, T>,
    eb: Along,
    declared: &super::GluedPairs<T>,
) -> Result<bool, BooleanError> {
    use geom::SurfaceKind::{Cone, Cylinder, Plane};
    let lost = |what| BooleanError::ClassificationInvariant { what };
    let faces = |side: GermSide<'_, T>, e: EdgeKey| {
        let plus = proven(&side.body.edges, e, EntityId::Edge).he_plus;
        let minus = side
            .body
            .mate(plus)
            .ok_or(lost("a germ edge's half has no mate"))?;
        let face = |h| {
            side.body
                .face_of_half_edge(h)
                .ok_or(lost("a germ edge's half bounds no face"))
        };
        Ok::<_, BooleanError>([face(plus)?, face(minus)?])
    };
    let ([a0, a1], fb) = (faces(a, ea.edge)?, faces(b, eb.edge)?);
    if a0 == a1 || fb[0] == fb[1] {
        return Ok(false);
    }
    let kind = |f| {
        crate::readback::face_carrier_kind(a.body, f)
            .map_err(|_| lost("a germ edge's face carrier does not read"))
    };
    let section = matches!(
        (kind(a0)?, kind(a1)?),
        (Plane, Cylinder | Cone) | (Cylinder | Cone, Plane)
    );
    let one = |fa, fb| declared.verified_one_carrier(a.operand, fa, b.operand, fb);
    Ok(section
        && [fb, [fb[1], fb[0]]]
            .iter()
            .any(|&[b0, b1]| one(a0, b0) && one(a1, b1)))
}

/// Where a closed edge leaving the site runs against the partner
/// ([`closed_reach`]).
#[derive(Clone, Copy)]
enum ClosedReach {
    /// On the carrier of none of the faces read: it only touches the germ
    /// at the site.
    Off,
    /// In a planar face's plane, outside its trim.
    Beside,
    /// Along the partner: inside a planar face ([`Touch::Face`], with that
    /// face), or on one's boundary or on a curved face's carrier
    /// ([`Touch::Boundary`]).
    On(Touch, Option<FaceKey>),
}

/// A closed edge's reading as ranked ([`ClosedReach::touch`]): the
/// touch, and the face holding it where one does.
type ClosedTouch = (Touch, Option<FaceKey>);

impl ClosedReach {
    /// The reading ranked as an open edge's far end is ([`Touch`]).
    fn touch(self) -> ClosedTouch {
        match self {
            Self::Off | Self::Beside => (Touch::Apart, None),
            Self::On(touch, face) => (touch, face),
        }
    }
}

/// **Where a closed edge leaving the site runs against the partner's
/// `faces`**: its far end is the site itself, so what the reduction
/// recorded there says nothing of the edge, and its own carrier is read
/// instead: whether it lies on each face's surface over its whole span
/// ([`super::slit::carrier_on_surface`]: on, off along every piece, or
/// unread), and on a plane, where its midpoint sits in the face's trim
/// ([`in_trim`]), where its two-arc form's far vertex would be. Inside
/// one face decides; else on a plane's trim boundary or a curved face's
/// carrier, whose trim is not placed, reads as running along the
/// partner's boundary there, as a far vertex paired with the partner's
/// would; else in a plane outside its trim; else off. `None` where `e`
/// is not closed at the site.
///
/// # Errors
///
/// [`BooleanError::GermEdgeCarrierUnsupported`] where no face reads it
/// inside and the reading leaves the edge's carrier unread against some
/// face's surface ([`super::slit::Placed::Unread`], or
/// [`super::slit::Placed::EndOnly`], which leaves open whether it runs
/// along the face's boundary); the reading's
/// own escalations, and a trim the walk cannot read.
fn closed_reach<T: crate::props::AtRestPolicy>(
    side: GermSide<'_, T>,
    e: Along,
    (body, faces): (&Body<T>, &[FaceKey]),
    band: Band,
) -> Result<Option<ClosedReach>, BooleanError> {
    if !site_of(side.body, e.far)?.contains(&side.site) {
        return Ok(None);
    }
    let curve = germ_curve(side.body, e.edge)?;
    let p = curve.mid_point();
    let (mut reach, mut unread) = (ClosedReach::Off, false);
    for &face in faces {
        // question-mark: which — closed_reach names which face holds the reach.
        match super::slit::carrier_on_surface(body, curve.carrier(), curve.params(), face, band)? {
            // On the chart's end or clear of it is not told apart. No
            // operation is known to reach an `EndOnly` here.
            super::slit::Placed::Unread(_) | super::slit::Placed::EndOnly => unread = true,
            super::slit::Placed::Off => {}
            // question-mark: which — closed_reach names which face holds the reach.
            super::slit::Placed::On(_) => match in_trim(body, face, p, band)? {
                Some(PlaneRead::Inside) => {
                    return Ok(Some(ClosedReach::On(Touch::Face, Some(face))));
                }
                Some(PlaneRead::Outside) => {
                    if matches!(reach, ClosedReach::Off) {
                        reach = ClosedReach::Beside;
                    }
                }
                _ => reach = ClosedReach::On(Touch::Boundary, None),
            },
        }
    }
    if unread {
        return Err(BooleanError::GermEdgeCarrierUnsupported {
            operand: side.operand,
            edge: side
                .body
                .split_root(e.edge, |_| false)
                .map_err(BooleanError::SplitLineage)?,
            closed: true,
        });
    }
    Ok(Some(reach))
}

/// Where a point lies against a face read as a plane
/// ([`on_planar_face`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum PlaneRead {
    /// The face is not a plane.
    NotPlane,
    /// Definitely off the face's plane.
    OffPlane,
    /// On the plane, inside the face's trim.
    Inside,
    /// On the plane, outside the trim.
    Outside,
    /// On the plane, on the trim's boundary within the band.
    OnBoundary,
}

/// **Where `p` lies against the planar `face` of `body`**: its height
/// over the face's plane decided first (`SectorPairRead::GermTiePlane`), then its
/// place in the face's trim ([`crate::solid_contain::point_in_face`]).
/// A trim the walk cannot read is refused.
fn on_planar_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Result<PlaneRead, BooleanError> {
    let Some(PlaneDesc { origin, normal }) = crate::face_normal::face_plane(body, face) else {
        return Ok(PlaneRead::NotPlane);
    };
    let height = Margin::of(geom::plane_offset(origin, normal, p));
    match decide(SectorPairRead::GermTiePlane, height, band)? {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => return Ok(PlaneRead::OffPlane),
    }
    trim_read(body, face, normal, p, band)
}

/// **Where `p`, on the plane of `face`, sits in its trim**
/// ([`crate::solid_contain::point_in_face`]); `None` where the face is
/// not a plane. A trim the walk cannot read is refused.
fn in_trim<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Result<Option<PlaneRead>, BooleanError> {
    match crate::face_normal::face_plane(body, face) {
        Some(plane) => trim_read(body, face, plane.normal, p, band).map(Some),
        None => Ok(None),
    }
}

/// [`in_trim`] on the face's plane normal `normal`.
fn trim_read<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    p: Point3<T>,
    band: Band,
) -> Result<PlaneRead, BooleanError> {
    Ok(
        match crate::solid_contain::point_in_face(body, face, normal, p, band)
            .map_err(BooleanError::Containment)?
        {
            Some(true) => PlaneRead::Inside,
            Some(false) => PlaneRead::Outside,
            None => PlaneRead::OnBoundary,
        },
    )
}

/// Whether the edge `e` of `side`, past the site, runs inside the face
/// of `partner` the germ runs along: the face across the partner's own
/// edge `pe` from its sector's face. An open edge's midpoint is decided
/// on that face's plane and inside its trim ([`on_planar_face`]): the
/// sweep splits an edge where it crosses the partner's trim, so the
/// midpoint speaks for the whole edge. A closed edge, `closed` its
/// reading ([`closed_reach`]), answers by the face that reading holds it
/// in. `None`: undecided — a midpoint or a closed edge on the face's
/// boundary, a face that is not a plane, or no single face across `pe`.
/// A trim the walk cannot read is refused.
fn runs_in<T: geom_brep::ScalarLanes>(
    (side, e, closed): (GermSide<'_, T>, Along, Option<ClosedTouch>),
    (partner, pe): (GermSide<'_, T>, Along),
    band: Band,
) -> Result<Option<bool>, BooleanError> {
    let pb = partner.body;
    let edge = proven(&pb.edges, pe.edge, EntityId::Edge);
    let mut faces = Vec::new();
    for h in [edge.he_plus, edge.he_minus] {
        let f = pb.face_of_linked(h);
        if f != partner.sector.face {
            faces.push(f);
        }
    }
    let [face] = faces[..] else {
        return Ok(None);
    };
    if let Some((_, held)) = closed {
        return Ok(held.map(|held| held == face));
    }
    let p = germ_curve(side.body, e.edge)?.mid_point();
    Ok(match on_planar_face(pb, face, p, band)? {
        PlaneRead::Inside => Some(true),
        PlaneRead::Outside | PlaneRead::OffPlane => Some(false),
        PlaneRead::OnBoundary | PlaneRead::NotPlane => None,
    })
}

/// The bound of the germ's sector read On against the partner face, when
/// that bound is an edge of the face.
fn along<T: Decide>(side: GermSide<'_, T>) -> Result<Option<Along>, BooleanError> {
    let (body, s, read) = (side.body, side.sector, side.read);
    let on_start = read.0 == SideCode::On && s.start_edge();
    let on_end = read.1 == SideCode::On && s.end_edge();
    let he = match (on_start, on_end) {
        (false, false) => return Ok(None),
        (false, true) => s.he,
        (true, false) => body.proven_orbit_step(s.he),
        (true, true) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a germ sector with both edge bounds on the partner face",
            });
        }
    };
    Ok(Some(Along {
        edge: proven(&body.half_edges, he, EntityId::HalfEdge).edge,
        far: body.proven_half_edge_end(he),
    }))
}

/// The site of `vertex` ([`crate::chord_join::null_site`]), a stale
/// site vertex refused ([`stale_site`]).
fn site_of<T: Decide>(body: &Body<T>, vertex: VertexKey) -> Result<Vec<VertexKey>, BooleanError> {
    crate::chord_join::null_site(body, &[vertex]).map_err(stale_site)
}

/// The boolean's refusal of a site vertex that no longer resolves
/// ([`StaleSite`]): the null edges are the classification's, so a stale
/// key or copy among them breaks its invariant, wherever the reduction
/// reads the site.
pub(super) fn stale_site(_: StaleSite) -> BooleanError {
    BooleanError::ClassificationInvariant {
        what: StaleSite::WHAT,
    }
}

/// What the reduction recorded at the site of `far`, a vertex of the
/// germ side's operand, against the partner.
fn touch<T: Decide>(
    side: GermSide<'_, T>,
    far: VertexKey,
    contacts: &super::ReductionContacts,
) -> Result<Touch, BooleanError> {
    let site = site_of(side.body, far)?;
    Ok(
        if contacts.on(side.operand).any(|c| site.contains(&c.vertex)) {
            Touch::Face
        } else if contacts
            .vv()
            .any(|c| site.contains(&vv_sides(&c, side.operand).0))
        {
            Touch::Boundary
        } else {
            Touch::Apart
        },
    )
}

/// A vertex pair's two vertices, `operand`'s first.
fn vv_sides(c: &super::VvContact, operand: Operand) -> (VertexKey, VertexKey) {
    match operand {
        Operand::A => (c.a, c.b),
        Operand::B => (c.b, c.a),
    }
}

/// **The face a tangent germ's curve enters**: the partner's germ runs
/// along its edge `along`, so the segment is that edge, and it lies in
/// the face of `side`'s body holding both of its ends, the site and
/// where the reduction put `along`'s far end. `None` when no single face
/// holds both.
fn tangent_face<T: Decide>(
    side: GermSide<'_, T>,
    partner: GermSide<'_, T>,
    along: crate::entity::EdgeKey,
    contacts: &super::ReductionContacts,
) -> Result<Option<FaceKey>, BooleanError> {
    let edge = proven(&partner.body.edges, along, EntityId::Edge);
    let (u, v) = (
        proven(&partner.body.half_edges, edge.he_plus, EntityId::HalfEdge).start,
        proven(&partner.body.half_edges, edge.he_minus, EntityId::HalfEdge).start,
    );
    let near = site_of(partner.body, partner.site)?;
    let Some(far) = [u, v].into_iter().find(|w| !near.contains(w)) else {
        return Ok(None);
    };
    let far_site = site_of(partner.body, far)?;
    let mut far_faces: Vec<FaceKey> = contacts
        .on(partner.operand)
        .filter(|c| far_site.contains(&c.vertex))
        .map(|c| c.face)
        .collect();
    for c in contacts.vv() {
        let (mine, theirs) = vv_sides(&c, side.operand);
        if far_site.contains(&theirs) {
            far_faces.extend(faces_at(side.body, mine).map_err(stale_site)?);
        }
    }
    let at_site = faces_at(side.body, side.site).map_err(stale_site)?;
    Ok(super::fragments::sole_common_face(&at_site, &far_faces))
}

/// The faces around a site of `body` (every copy null edges tie
/// `vertex` to), deduplicated, null faces skipped. With no null edges
/// at the site, the faces around `vertex` itself. An isolated vertex
/// (a pierce-ring vertex joined to nothing) contributes none.
/// [`StaleSite`]: a site vertex that does not resolve
/// ([`crate::chord_join::null_site`]); every hop past a site vertex
/// that resolves is a link.
pub(super) fn faces_at<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
) -> Result<Vec<FaceKey>, StaleSite> {
    let mut out = Vec::new();
    for v in crate::chord_join::null_site(body, &[vertex])? {
        for he in body.vertex_orbit_linked(v) {
            let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            let data = body.linked_edge(edge, EntityId::HalfEdge(he), "edge");
            if data.curve().has_no_carrier() {
                continue;
            }
            let f = body.face_of_linked(he);
            if !out.contains(&f) {
                out.push(f);
            }
        }
    }
    Ok(out)
}

/// **Whether an edge leaving the vertex along `dir`, coplanar with `s`,
/// runs into its face**: within the sector and along neither of its
/// bounds that is an edge of the face, or, along one of them, bending
/// into the face off it one order down: along a bound, the edge enters
/// the face where it stands past the bound toward `s`
/// ([`geom_brep::parting`], decided at the shorter reach). A bound or an edge
/// with no bend to read ([`bound_bend`]) reads no entry, and neither does one
/// that is that bound's own edge ([`one_edge`]).
pub(super) fn runs_into<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    (dir, reach, curve): (
        Vec3<T>,
        BoundSupport<T>,
        Option<&BoundCurve<T, PartnerFace>>,
    ),
    band: Band,
) -> Result<bool, BooleanError> {
    if !within_curve(s, (dir, reach, curve), band)? {
        return Ok(false);
    }
    let [start, end] = bound_curves(s);
    let own = |own, is_edge: bool| curve.zip(own).filter(|_| is_edge);
    let past = || runs_past_the_bounds(s, (dir, reach), band);
    // Along neither bound's own edge, the bounds' directions are read.
    let not_the_end = || {
        let end = own(end, s.end_edge());
        where_one_edge(end, band, (false, |&runs: &bool| !runs), past)
    };
    let start = own(start, s.start_edge());
    where_one_edge(start, band, (false, |&runs: &bool| !runs), not_the_end)
}

/// [`runs_into`] of an edge within the sector that is neither bound's own.
fn runs_past_the_bounds<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    (dir, reach): (Vec3<T>, BoundSupport<T>),
    band: Band,
) -> Result<bool, BooleanError> {
    for (bound, along, is_edge) in [
        (s.start, s.start_reach, s.start_edge()),
        (s.end, s.end_reach, s.end_edge()),
    ] {
        let lever = exact_lever(along.lever(), Some(reach.lever()));
        if !(is_edge && parallel_same_as(dir, bound, lever, BOUNDS_PARALLEL, band)?) {
            continue;
        }
        let (Some((k, l)), Some((kb, lb))) = (bound_bend(reach), bound_bend(along)) else {
            return Ok(false);
        };
        let d = bound.normalize();
        let u = {
            let m = s.middle();
            (m - d * m.dot(d)).normalize()
        };
        let entered = geom_brep::parting(k - kb, u, l.min(lb));
        return Ok(decide(SectorPairRead::RunsIntoBend, entered, band)? == Sign::Positive);
    }
    Ok(true)
}

/// **Whether two directions are parallel and point the same way**: the
/// sine of their angle levered at `arm`, decided Zero, and their sense
/// ([`direction_sense`]). It is a conjunction, so two directions decided
/// to point opposite ways are not it, though their sine reads in band.
/// Both are read off the directions normalized, so a margin is a length
/// whatever the directions' norms. The caller's `reading` names the
/// parallelism margin, and so the coincidence an in-band reading refuses
/// as.
pub(super) fn parallel_same_as<T: Decide>(
    u: Vec3<T>,
    v: Vec3<T>,
    arm: Lever<T>,
    reading: Parallelism,
    band: Band,
) -> Result<bool, BooleanError> {
    let (u, v) = (u.normalize(), v.normalize());
    let sine = Margin::levered(u.cross(v).norm(), arm);
    every_holds([
        &|| Ok(decide(reading.predicate, sine, band)? == Sign::Zero),
        &|| direction_sense(u, v, arm, band),
    ])
}

/// Whether two directions read parallel point the same way (`true`)
/// or opposite ways: the star's one sense reading
/// ([`crate::star::same_sense`], `GermOrderRead::Sense`), its zero or band refused
/// as [`BooleanDecision::DirectionSense`].
pub(super) fn direction_sense<T: Decide>(
    u: Vec3<T>,
    v: Vec3<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    Ok(crate::star::same_sense(u, v, arm, band)?)
}

/// **Whether two coplanar sectors, one of each operand, overlap**: by
/// their bounds ([`bounds_overlap`]), or, where those read a pair of
/// bounds along each other and no wall decided it, one order down. Two
/// sectors sharing a bound direction from opposite sides of it overlap
/// where one bound leaves the vertex into the other's corner, in a
/// region narrowing to the vertex between the two curves. A bound with
/// a wall reads that region itself; between two plane faces,
/// [`crescent`] reads it from the bends for the pairs that tied with no
/// wall. Non-plane faces never reach [`crescent`]. The faces' senses play
/// no part: an overlap is the regions'.
fn sector_overlap<T: geom_brep::ScalarLanes>(
    a: Corner<'_, T>,
    b: Corner<'_, T>,
    contacts: &super::ReductionContacts,
    band: Band,
) -> Result<bool, BooleanError> {
    let (sa, sb) = (a.sector, b.sector);
    // One question: which pairs of bounds tied is the route to it.
    geom_core::k_stats::asked_bare(SectorPairRead::Overlap, || {
        match bounds_overlap(sa, sb, band)? {
            BoundsOverlap::Overlap => Ok(true),
            BoundsOverlap::Touch => Ok(false),
            BoundsOverlap::Tied(_)
                if sa.bend.shape() != FaceShape::Plane || sb.bend.shape() != FaceShape::Plane =>
            {
                Ok(false)
            }
            BoundsOverlap::Tied(pairs) => crescent(a, b, &pairs, contacts, band),
        }
    })
}

/// What [`bounds_overlap`] reads of two coplanar sectors.
#[derive(Clone, Debug, PartialEq, Eq)]
enum BoundsOverlap {
    /// Some bound of one lies strictly within the other, or the two
    /// sectors' bounds are pairwise parallel.
    Overlap,
    /// Neither, and no bound was read along another with no wall to
    /// decide it.
    Touch,
    /// Neither, and these pairs of bounds (whether `a`'s is its `start`,
    /// whether `b`'s is its) were read along each other by their charged
    /// directions, no wall deciding which side one leaves on.
    Tied(Vec<(bool, bool)>),
}

/// A sector's bound as [`bounds_overlap`] reads it: its direction, what stands
/// behind it, and its curve.
type Bound<'c, T> = (
    Vec3<T>,
    BoundSupport<T>,
    Option<&'c BoundCurve<T, PartnerFace>>,
);

/// `sectoroverlap` — whether some bound of one sector lies strictly
/// within the other ([`within_curve_signs`], module docs), or the two
/// sectors' bounds are pairwise parallel or one edge ([`one_edge`]), as a
/// ladder over the six readings ([`climb`], [`Answering::Any`]: any one is an overlap), so a
/// reading in band refuses only where no other answers. Where none does,
/// the pairs of bounds read along each other with no wall are returned
/// for the reading one order down.
fn bounds_overlap<T: geom_brep::ScalarLanes>(
    a: &BoolSector<T>,
    b: &BoolSector<T>,
    band: Band,
) -> Result<BoundsOverlap, BooleanError> {
    let ([a_start_curve, a_end_curve], [b_start_curve, b_end_curve]) =
        (bound_curves(a), bound_curves(b));
    let (a_start, a_end) = (
        (a.start, a.start_reach, a_start_curve),
        (a.end, a.end_reach, a_end_curve),
    );
    let (b_start, b_end) = (
        (b.start, b.start_reach, b_start_curve),
        (b.end, b.end_reach, b_end_curve),
    );
    // Each reading: the sector read against, the bound read, and which
    // pair of bounds a tie on its `start` (then its `end`) would be.
    let readings = [
        (a, b_start, [(true, true), (false, true)]),
        (a, b_end, [(true, false), (false, false)]),
        (b, a_start, [(true, true), (true, false)]),
        (b, a_end, [(false, true), (false, false)]),
    ];
    let mut tied = Vec::new();
    let along = |(u, ru, cu): Bound<'_, T>, (v, rv, cv): Bound<'_, T>| {
        where_one_edge(cu.zip(cv), band, (true, |&along| along), || {
            let lever = exact_lever(rv.lever(), Some(ru.lever()));
            parallel_same_as(u, v, lever, BOUNDS_PARALLEL, band)
        })
    };
    // any-climb: pin — coplanar_sectors_overlap_past_a_bound_read_in_band
    let climbed = climb(Answering::Any, 0..readings.len() + 2, |k| {
        let held = match readings.get(k) {
            Some(&(s, bound, pairs)) => within_curve_signs(s, bound, band).map(|reads| {
                let Some(reads) = reads else {
                    return false;
                };
                for (read, pair) in reads.iter().zip(pairs) {
                    if *read == (Sign::Zero, ReadBy::Charged) && !tied.contains(&pair) {
                        tied.push(pair);
                    }
                }
                reads.iter().all(|&(side, _)| side == Sign::Positive)
            }),
            // Identical region (same or crossed bound pairing).
            None if k == readings.len() => every_holds([
                &|| along(a_start, b_start) as Result<bool, BooleanError>,
                &|| along(a_end, b_end),
            ]),
            None => every_holds([
                &|| along(a_start, b_end) as Result<bool, BooleanError>,
                &|| along(a_end, b_start),
            ]),
        };
        Rung::holds(held, (), BooleanError::refusal)
    });
    match climbed {
        Climb::Answered { .. } => Ok(BoundsOverlap::Overlap),
        Climb::Passed if tied.is_empty() => Ok(BoundsOverlap::Touch),
        Climb::Passed => Ok(BoundsOverlap::Tied(tied)),
        Climb::Undecided(e) => Err(e),
    }
}

/// The curves behind `s`'s `start` and `end` bounds, where it carries
/// them.
fn bound_curves<T: geom_core::Real>(s: &BoolSector<T>) -> [Option<&BoundCurve<T, PartnerFace>>; 2] {
    let carried = s.carried.as_deref();
    [
        carried.and_then(|c| c.start.as_ref()),
        carried.and_then(|c| c.end.as_ref()),
    ]
}

/// A bound's curvature vector at the base vertex and its reach, where
/// the bound is an edge whose bend the sector reads: a curved edge's
/// own, a line edge's zero; `None` for a bisector, a probe, or a curved
/// edge whose bend is uncertified (a spiric section's, a spline's). A one-order-down
/// reading of a bound with none reads nothing, so the first-order
/// reading stands.
pub(super) fn bound_bend<T: Decide>(reach: BoundSupport<T>) -> Option<(Vec3<T>, Lever<T>)> {
    match reach {
        BoundSupport::Conic { bend, .. }
            if !matches!(bend.bounds, geom_brep::BendBounds::Planar { .. }) =>
        {
            None
        }
        BoundSupport::Conic { extent, bend, .. } => Some((bend.curvature, extent)),
        BoundSupport::Chord { .. } => {
            Some((Vec3::new(T::zero(), T::zero(), T::zero()), reach.lever()))
        }
        BoundSupport::Extent(_) | BoundSupport::Bisector { .. } => None,
    }
}

/// One bound [`crescent`] reads: whether it is the sector's `start`, its
/// direction, and what stands behind it.
type CrescentBound<T> = (bool, Vec3<T>, BoundSupport<T>);

/// **Whether two coplanar sectors that share one bound direction, from
/// opposite sides of it, overlap past it one order down**: the crescent
/// between two curves tangent at the vertex, read only for the pairs of
/// bounds `tied` names, those [`bounds_overlap`] read along each other
/// with no wall to decide the side (an ellipse's). With `a` on the side of
/// its bound toward `û`, the unit in-plane direction square to the
/// shared direction into `a`, and `b` on the other side of its own, the
/// two overlap from the vertex where `b`'s bound stands past `a`'s
/// toward `û` ([`geom_brep::parting`]). A line edge bends by zero, so two line
/// edges read none; a bound with no bend to read ([`bound_bend`]) reads
/// no crescent. Equal bends (one circle bounding both) read none.
///
/// The shared direction is read at the sector arm, no longer than the
/// bounds' own reaches [`bounds_overlap`] read the pair touching at. Two
/// bounds that part at their own reach leave the site at an angle the
/// arm is too short to resolve; where the corners' other edges run on
/// together from the site
/// ([`coincident_run`]), the section closes that wedge and the pair
/// reads none.
///
/// The verdict is the second-order term's sign at the vertex, read off
/// the two carriers' point curvatures, decided at the term at the
/// shorter bound's reach with its own ½: whether the band resolves the
/// crescent's width there. A crescent narrower than the band over the
/// whole of that reach is no overlap: the two bounds then run together
/// within the band from the vertex, which the end rule reads as the
/// vertex's meeting. No witness point of either bound is read
/// (`a-leaves-verdict-carries-no-witness-point`).
fn crescent<T: Decide>(
    ca: Corner<'_, T>,
    cb: Corner<'_, T>,
    tied: &[(bool, bool)],
    contacts: &super::ReductionContacts,
    band: Band,
) -> Result<bool, BooleanError> {
    let (a, b) = (ca.sector, cb.sector);
    let arm = a.arm.min(b.arm);
    // Whether one pair of bounds, `a`'s and `b`'s, opens a crescent.
    let pair = |((a_start, da, ra), (b_start, db, rb)): (CrescentBound<T>, CrescentBound<T>)|
     -> Result<bool, BooleanError> {
        let (Some((ka, la)), Some((kb, lb))) = (bound_bend(ra), bound_bend(rb)) else {
            return Ok(false);
        };
        if !matches!(ra, BoundSupport::Conic { .. }) && !matches!(rb, BoundSupport::Conic { .. }) {
            return Ok(false);
        }
        // The pair opens a crescent where every one of five readings
        // holds, none read off another ([`every_holds`]): the bounds
        // parallel, the sectors across them, the run's clause, and the
        // opening. The run's clause holds off a run, or where the bounds
        // stay parallel along it, so it is itself two readings, either
        // answering it ([`any_holds`]).
        let d = da.normalize();
        let square = |v: Vec3<T>| v - d * v.dot(d);
        let u = square(a.middle()).normalize();
        let l = la.min(lb);
        let parallel = || parallel_same_as(da, db, arm, BOUNDS_PARALLEL, band);
        // `pair_search` reads two sectors sharing a bound from one
        // side as overlapping, so a touching pair lies across it;
        // this reads that premise where the claim rests on it.
        let across = || {
            let across = Margin::levered(square(b.middle()).normalize().dot(u), arm);
            decide(SectorPairRead::CrescentAcross, across, band)
                .map_err(BooleanError::from)
                .map(|s| s == Sign::Negative)
        };
        // Measured inert since circles are read by their walls: no row
        // moves without it (`a-tangent-curves-side-of-a-sector-bound-is-read-twice`).
        let off_run = || coincident_run((ca, a_start), (cb, b_start), contacts, band).map(|run| !run);
        let along = || parallel_same_as(da, db, l, BOUNDS_PARALLEL, band);
        let run = || any_holds([&off_run as &dyn Fn() -> _, &along]);
        let opened = || {
            let opened = geom_brep::parting(kb - ka, u, l);
            decide(SectorPairRead::Crescent, opened, band)
                .map_err(BooleanError::from)
                .map(|s| s == Sign::Positive)
        };
        every_holds([&parallel as &dyn Fn() -> _, &across, &run, &opened])
    };
    // Any of the four pairs of bounds that opens a crescent is an overlap,
    // so a pair read in band is kept and refuses only where no other pair
    // opens one ([`BooleanError::refusal`]).
    let bounds = |s: &BoolSector<T>| [(true, s.start, s.start_reach), (false, s.end, s.end_reach)];
    let pairs = bounds(a)
        .into_iter()
        .flat_map(|x| bounds(b).map(|y| (x, y)))
        .filter(|((a_start, ..), (b_start, ..))| tied.contains(&(*a_start, *b_start)));
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    climb_any(
        SectorPairRead::CrescentOpens,
        pairs,
        pair,
        BooleanError::refusal,
    )
}

/// **Whether every one of a conjunction's readings holds**, as a
/// ladder over them ([`climb`], [`Answering::Any`]): a reading decided
/// not to hold answers `false`, whatever any other read; one in band is
/// kept by its standing ([`BooleanError::refusal`]) and refuses only
/// where none decides against; and one whose standing aborts (a kernel
/// fault) ends the reading at once, read past by nothing. Each reading
/// is read only where none before it answered.
fn every_holds<const N: usize>(
    readings: [&dyn Fn() -> Result<bool, BooleanError>; N],
) -> Result<bool, BooleanError> {
    // any-climb: pin — a_conjunction_answers_past_a_margin_and_never_past_a_fault
    let climbed = climb(Answering::Any, readings, |read| {
        Rung::holds(read().map(|held| !held), (), BooleanError::refusal)
    });
    match climbed {
        Climb::Answered { answer, .. } => answer.map(|()| false),
        Climb::Passed => Ok(true),
        Climb::Undecided(e) => Err(e),
    }
}

/// **Whether any one of a disjunction's readings holds**, as a ladder
/// over them ([`climb`], [`Answering::Any`]): [`every_holds`]'s dual,
/// a reading that holds answering `true`.
fn any_holds<const N: usize>(
    readings: [&dyn Fn() -> Result<bool, BooleanError>; N],
) -> Result<bool, BooleanError> {
    // any-climb: pin — a_conjunction_answers_past_a_margin_and_never_past_a_fault
    let climbed = climb(Answering::Any, readings, |read| {
        Rung::holds(read(), (), BooleanError::refusal)
    });
    match climbed {
        Climb::Answered { answer, .. } => answer.map(|()| true),
        Climb::Passed => Ok(false),
        Climb::Undecided(e) => Err(e),
    }
}

/// **Whether the section runs on from a vertex pair along the other
/// edges of the two corners whose bounds [`crescent`] reads**: the edge
/// across each corner from the bound it reads (`start`, or the end),
/// each a line or an arc of at most a half-turn ([`far_edge`]), their
/// far ends a vertex pair the reduction recorded, their departure
/// directions parallel levered at the shorter reach `L`.
///
/// Such edges lie on each other within the band. Two such arcs through
/// one pair of points `P`, `Q` (chord `c`, a line the arc of zero turn)
/// meeting at `P` at an angle `θ` turn by `α`, `α + θ` off the chord,
/// each `α ≤ π/2`, and the arc turning `α` off the chord stands
/// `(c/2)·tan(α/2)` from it at mid-chord, so they part by at most
/// `(c/4)·sec²(α/2)·θ ≤ c·θ/2` to first order. An arc's reach is no
/// shorter than its chord, so `L ≥ c`, and the parallel reading's
/// Zero, `θ·L` within the band, bounds that parting by half the band,
/// on top of the band the vertex pair stands within. Past a half-turn
/// the parting grows as `4R²θ/c`, which the reach does not bound, so a
/// longer arc carries no run.
///
/// The section carried along the run reaches the pair from both sides,
/// so where the two read bounds part at their own reach, the region
/// between them is a wedge the run's loops close, not a crescent
/// narrowing to the site. A closed edge, whose far end is the site,
/// carries nothing past it.
fn coincident_run<T: Decide>(
    a: (Corner<'_, T>, bool),
    b: (Corner<'_, T>, bool),
    contacts: &super::ReductionContacts,
    band: Band,
) -> Result<bool, BooleanError> {
    let [Some(a), Some(b)] = [far_edge(a.0, a.1, band)?, far_edge(b.0, b.1, band)?] else {
        return Ok(false);
    };
    Ok(contacts
        .vv()
        .any(|c| a.far.contains(&c.a) && b.far.contains(&c.b))
        && parallel_same_as(
            a.dir,
            b.dir,
            exact_lever(b.reach, Some(a.reach)),
            BOUNDS_PARALLEL,
            band,
        )?)
}

/// A corner [`crescent`] reads: one operand's body, its sectors at the
/// site, and the sector.
#[derive(Clone, Copy)]
struct Corner<'s, T: geom_core::Real> {
    body: &'s Body<T>,
    sectors: &'s [BoolSector<T>],
    sector: &'s BoolSector<T>,
}

/// A line or an arc of at most a half-turn leaving a site
/// ([`far_edge`]).
struct RunEdge<T: geom_core::Real> {
    /// Its unit direction at the site.
    dir: Vec3<T>,
    /// Its reach from the site, in metres, no shorter than its chord.
    reach: Lever<T>,
    /// Its far end's site.
    far: Vec<VertexKey>,
}

/// **The edge bound of `s`'s corner** that its sectors chain from:
/// with `arrival`, the bound the corner's first sector ends on (its own
/// half-edge's departure, the CCW-last bound); else the one its last
/// sector starts on (the next half-edge's departure). `None` where the
/// sectors hold no such bound of the corner.
pub(super) fn corner_edge_bound<T: geom_core::Real>(
    sectors: &[BoolSector<T>],
    s: &BoolSector<T>,
    arrival: bool,
) -> Option<(Vec3<T>, BoundSupport<T>)> {
    let mut corner = sectors.iter().filter(|o| o.he == s.he && o.face == s.face);
    if arrival {
        corner.find(|o| o.end_edge()).map(|o| (o.end, o.end_reach))
    } else {
        corner
            .find(|o| o.start_edge())
            .map(|o| (o.start, o.start_reach))
    }
}

/// The edge across `corner` from its `start` bound (or its end), where
/// it is an open line or an arc of at most a half-turn
/// ([`within_half_turn`], [`coincident_run`]).
fn far_edge<T: Decide>(
    corner: Corner<'_, T>,
    start: bool,
    band: Band,
) -> Result<Option<RunEdge<T>>, BooleanError> {
    let (body, s) = (corner.body, corner.sector);
    let bound = corner_edge_bound(corner.sectors, s, start);
    let he = if start {
        s.he
    } else {
        body.proven_orbit_step(s.he)
    };
    let Some((dir, reach)) = bound else {
        return Ok(None);
    };
    let half = proven(&body.half_edges, he, EntityId::HalfEdge);
    let far = body.proven_half_edge_end(he);
    if far == half.start {
        return Ok(None);
    }
    match germ_curve(body, half.edge)?.carrier() {
        geom::Curve3::Line(_) => {}
        geom::Curve3::Circle(..) => {
            let chord = body.resolve_vertex_point(far, Proven)
                - body.resolve_vertex_point(half.start, Proven);
            if !within_half_turn(dir, chord, band)? {
                return Ok(None);
            }
        }
        _ => return Ok(None),
    }
    Ok(Some(RunEdge {
        dir,
        reach: reach.lever(),
        far: site_of(body, far)?,
    }))
}

/// Whether an arc leaving its start along `dir` and ending `chord` off
/// it turns at most a half-turn: the chord leaves ahead of `dir`, the
/// angle between them being half the arc's turn. Decided as a length;
/// in band it escalates.
fn within_half_turn<T: Decide>(
    dir: Vec3<T>,
    chord: Vec3<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    let ahead = Margin::of(dir.normalize().dot(chord));
    Ok(decide(SectorPairRead::RunAhead, ahead, band)? == Sign::Positive)
}

/// **A bound's side code against a sector's face** ([`datum_code`]
/// against [`BoolSector::datum`]): what the sector passes read a bound
/// against.
pub(super) fn sector_code<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: &BoolSector<T>,
    band: Band,
) -> Result<SideCode, BooleanError> {
    datum_code(dir, reach, face.datum(), band)
}

/// One sector's two side codes, `(start, end)`.
type SidePair = (SideCode, SideCode);

/// **Which end of a cut sector with no bound read `On` its germ ray
/// leaves from** (`star`'s cut rule, [`crate::star::germ_line`]'s
/// `above`): the start where the start bound reads `Out` or the end bound
/// `In`. A sector with a bound read `On` is [`cut_ray`]'s.
fn cut_above(codes: SidePair) -> bool {
    codes.0 == SideCode::Out || codes.1 == SideCode::In
}

/// **Which ray of the pair's line `m = n_a × n_b` a cut sector's germ
/// leaves along**, `true` for `+m`. A bound read `On` carries the ray
/// along itself, so where one bound is `On` the ray is that bound's,
/// read by its own direction: its departure can read the other bound
/// past a joined run, on the side its first order does not, and the
/// `above` end would then name the ray the bound does not run along
/// (a hole's wall and a boss's wall nearly coplanar along their
/// vertical edges, which leave the vertex one up and one down). Any
/// other cut sector leaves from its `above` end ([`cut_above`]), along
/// `n_s × n_d`: `+m` for A's sector, `−m` for B's (`a_side`).
///
/// A bound read `On` names a ray only where it lies along the line:
/// within the band and `other`'s face's curvature charge at its reach
/// (`L²/R`, [`charge_lever`]), its sine off the line levered at the
/// reach, and then its cosine against the line, levered too, is
/// decided. A lever that is a bound (a spline chart's certified arm) charges
/// at least what the face bends, so past the band it shows only a bound off
/// the line: any other is undecided, and names no ray. Both read the line
/// by its lean, `m` unnormalized (`|m| = sin φ`), as [`rays_within`] reads
/// it: the bound lies in its own sector's plane, so its sine off the leaned
/// line is its departure from `other`'s plane, where the unit line would
/// divide it by `sin φ` and read a bound within the band of both planes off
/// their line wherever the faces are near parallel. One read `On` off the
/// line, or a sector with both bounds `On` (it lies in `other`'s face, and
/// names no ray), refuses as the sectors' coincidence; a ray is never named
/// by a projection. A bound whose edge the glue's record puts on `other`'s
/// carrier ([`recorded_on`]) is in both faces, so it is along the line with
/// nothing measured, and its cosine alone is decided.
fn cut_ray<T: Decide>(
    s: &BoolSector<T>,
    other: &BoolSector<T>,
    codes: SidePair,
    m: Vec3<T>,
    a_side: bool,
    band: Band,
) -> Result<bool, BooleanError> {
    let (d, reach, which) = match codes {
        (SideCode::On, SideCode::On) => {
            // The start bound's side of `other`'s plane, which a ray would
            // need decided off it.
            let arm = s.start_reach.lever();
            let read = k_stats::decide_reported(
                SectorPairRead::CutOnRay,
                Margin::levered(s.start.normalize().dot(other.tangent().vec()), arm),
                band,
            )?;
            let passes = if read.sign == Sign::Zero {
                SizedPass::NonZero
            } else {
                SizedPass::Zero
            };
            return Err(
                k_stats::gate_rejection(SectorPairRead::CutOnRay, read, band, passes).into(),
            );
        }
        (SideCode::On, _) => (s.start.normalize(), s.start_reach, Which::Start),
        (_, SideCode::On) => (s.end.normalize(), s.end_reach, Which::End),
        _ => return Ok(cut_above(codes) == a_side),
    };
    let arm = reach.lever();
    let sine = d.cross(m).norm();
    // Along the line within the band: the bound's sine off it at its reach
    // decided zero. Past the band, within the charge too: the sine less the
    // charge `L/R`, at the reach, not positive. At a lever that is a bound
    // the charge is one from above, so the difference shows a bound off the
    // line and never one along it.
    let along = recorded_on(s, which, other)
        || k_stats::decide_reported(SectorPairRead::CutOnRay, Margin::levered(sine, arm), band)
            .is_ok_and(|read| read.sign == Sign::Zero);
    if !along {
        let arm = arm.projected();
        let charge = Held::read(arm.length()) / charge_lever(other, arm.length())?.held();
        let off = k_stats::decide_reported(
            SectorPairRead::CutOnRay,
            Margin::held_levered(Held::read(sine.without_tangent()) - charge, arm.held_read())
                .lower_bound(),
            band,
        )?;
        // At a lever that is read, `Zero` and `Negative` both pass (within the
        // charge is along the line). No `SizedPass` says "not positive", so
        // the refusal quotes `Zero` alone.
        if off.sign == Sign::Positive {
            return Err(k_stats::gate_rejection(
                SectorPairRead::CutOnRay,
                off,
                band,
                SizedPass::Zero,
            )
            .into());
        }
    }
    match k_stats::decide_nonzero(
        SectorPairRead::CutOnRay,
        Margin::levered(d.dot(m), arm),
        band,
    )? {
        geom_core::NonzeroSign::Positive => Ok(true),
        geom_core::NonzeroSign::Negative => Ok(false),
    }
}

/// **The lever a bound's side of `other`'s face is charged at**
/// ([`charged_read`]'s): the face's least radius of curvature within the
/// bound's reach `length` ([`PierceLever`]); none on a plane, or a face
/// with no carrier held.
///
/// # Errors
///
/// [`BooleanError::PierceLeverUnread`]: a spline face whose chart's arm
/// is not read, so no bend of it is bounded.
fn charge_lever<T: Decide>(
    other: &BoolSector<T>,
    length: T::Value,
) -> Result<ChargeLever<T::Value>, BooleanError> {
    let carried = other
        .carried
        .as_deref()
        .and_then(|c| c.face.as_ref().map(|f| (f, c)));
    let lever = match (carried, other.bend) {
        (_, FaceBend::Plane) | (None, _) => return Ok(ChargeLever::Read(NO_CURVATURE())),
        (Some((surface, c)), _) => match (surface.spline_chart(), &c.arm) {
            (Some(_), Some(lever)) => PierceLever::Within(lever.arm().map_err(|cause| {
                let (operand, face) = lever.who;
                BooleanError::PierceLeverUnread {
                    operand,
                    face,
                    cause,
                }
            })?),
            (Some(_), None) => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a carried spline face holds no chart lever",
                });
            }
            (None, _) => PierceLever::of(
                &surface.value_view(),
                c.at.map(geom_core::Real::without_tangent),
            ),
        },
    };
    Ok(lever.within(length))
}

/// Whether a sector's two bounds lie definitely on one side of the
/// other's plane: the sector meets that plane only at the vertex.
pub(super) fn one_side(codes: SidePair) -> bool {
    codes.0 == codes.1 && codes.0 != SideCode::On
}

/// One of a sector's two bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Which {
    /// Its CCW-first bound.
    Start,
    /// Its CCW-last bound.
    End,
}

/// **A bound's side code against another sector's face**
/// ([`side_read`]'s code).
pub(super) fn bound_code<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    which: Which,
    other: &BoolSector<T>,
    touch: Option<TangentTouch<T>>,
    band: Band,
) -> Result<SideCode, BooleanError> {
    side_read(s, which, other, touch, band).map(|read| read.code)
}

/// **A bound's side of another sector's face, the one reading every
/// vertex-pair reader takes**: where the bound has a curve behind it (an
/// edge, or a divider's section of its face) and the face a carrier the
/// departure reads, the side the curve leaves the vertex to past its
/// meeting with the carrier ([`departure_code`]), untied; a curve that
/// leaves along the carrier, and a bound with no departure, by the
/// bound's direction against the face's tangent plane, charged for the
/// face's curvature ([`charged_read`]). A face at a cone's apex reads
/// its fan ([`super::fan::face_side_code`]). Against a face the bound's
/// own face is glued `Tangent` to (`touch`), a bound tied at first order
/// reads the touch's second order ([`touch_side`]) before its curve's
/// departure; where the touch reads none, a departure in band holds
/// rather than refuses. An edge that leaves a rim either of its faces was
/// glued a junction on leaves to that face's side ([`leaves_a_rim`]).
///
/// **An edge that bounds a face glued one carrier with `other`'s is on
/// `other`'s carrier**, and reads [`SideCode::On`] from that record
/// ([`recorded_on`]): nothing measured of the edge says it again. Its direction
/// least of all, since a fitted edge within the band of a face can leave
/// it at an angle that its reach carries past the band.
///
/// An edge with no such record that its departure reads on the face is on
/// it as well, where its direction ties: its stretch from the vertex to
/// its next meeting with the face lies there, and a descent would ask its
/// bend, which a spline has no bound for. That holds where each of the
/// edge's own faces is on another surface, which is not read here: those
/// faces and `other`'s are pairs of the same vertex search, and
/// [`super::fan::meeting`] holds it. A pair that it lets cross is on two
/// surfaces at the vertex; one undecided there refuses; and one with no tilt
/// and no glue refuses where the two sectors overlap (a plane pair in
/// [`pair_search`], any other as a [`super::fan::Coincident::Frontier`]).
///
/// Of the two readers besides that hold a departure, neither takes its `On`,
/// and so neither needs that: the pierce lane (`vtxfac`) and the line cone
/// (`recl`) take a side from it, and read the bound's direction at an `On`.
///
/// No bound is read against a spindle sheet or a spheroid, whose face has no
/// sector ([`crate::sector_face::resolve`]). Against a spline face the departure
/// may prove nothing, and the bound's direction is then read: a tie there
/// is [`SideCode::On`] with no bend shown (the crate README's *Not yet*
/// beside the rule).
pub(super) fn side_read<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    which: Which,
    other: &BoolSector<T>,
    touch: Option<TangentTouch<T>>,
    band: Band,
) -> Result<BoundRead, BooleanError> {
    let (dir, reach) = match which {
        Which::Start => (s.start, s.start_reach),
        Which::End => (s.end, s.end_reach),
    };
    let departure = match touch_or_departure(s, which, other, touch, band)? {
        Departed::Touch(read) => return Ok(read),
        Departed::Recorded => {
            return Ok(BoundRead {
                code: SideCode::On,
                tie: Some(BoundTie::Recorded),
            });
        }
        Departed::Curve(departure) => departure,
        // An interim: this reader cannot reach the other body's cell
        // beside the bound, so it holds the tie, its departure a stand-in
        // ([`TouchSide::FirstOrder`]).
        Departed::Abstains => departure_side(s, which, other, InBandDeparture::Holds, band)?,
    };
    match departure {
        // Where the bound goes is the departure's; whether its direction
        // lies in the face's tangent plane is the first order's, which a
        // reader keying on the tangency reads. A sector's datum takes no
        // curvature charge ([`BoolSector::datum`]), so no charge makes the
        // tie ([`crate::bound_side::TiedBy::Charge`]).
        Some(code) if code != SideCode::On => {
            let tie = match other.at_vertex {
                StarFace::Tangent(_) => {
                    measured_read(dir, reach, other.datum(), Reading::plain(band))
                        .ok()
                        .and_then(|(_, on)| on)
                        .map(BoundTie::Read)
                }
                StarFace::Apex(_) => None,
            };
            return Ok(BoundRead { code, tie });
        }
        // The tie is the first order's own, as above. It is where the
        // departure stands, at a face with a tangent plane alone.
        Some(_) => {
            if let Ok(FirstOrder::Tied(tie)) =
                crate::bound_side::read(dir, reach, other.datum(), Reading::plain(band))
            {
                return Ok(BoundRead {
                    code: SideCode::On,
                    tie: Some(BoundTie::Read(OnReading {
                        predicate: tie.predicate,
                        decided: tie.decided,
                        by: tie.by,
                    })),
                });
            }
        }
        None => {}
    }
    match (other.at_vertex, other.carried.as_deref()) {
        (StarFace::Tangent(normal), Some(_)) => {
            charged_read(dir, reach, other, normal, Reading::plain(band))
        }
        (StarFace::Tangent(_), None) => bound_read(dir, reach, other.datum(), Reading::plain(band)),
        (StarFace::Apex(_), _) => super::fan::face_side_code(dir, reach, other, band)
            .map(|code| BoundRead { code, tie: None }),
    }
}

/// **Whether a bound of `s` is an edge on `other`'s carrier by the glue's
/// record** ([`BoundCurve::recorded`]): a face it bounds was decided one carrier with
/// `other`'s face at the glue door.
///
/// **Not at a cone's apex.** The carrier there is both nappes, and the
/// side read is of the face's own ([`super::fan::face_side_code`]), so an
/// edge on the carrier may leave along the other nappe, off the face's. No
/// other face reaches here at a singular point of its chart but a sphere's
/// at its pole, where the carrier has one tangent plane: a spindle's face,
/// and a spline's where it has no normal, are refused before they have a
/// sector ([`crate::sector_face::resolve`]).
fn recorded_on<T: Decide>(s: &BoolSector<T>, which: Which, other: &BoolSector<T>) -> bool {
    let who = other.carried.as_deref().map(|carried| &carried.who);
    other.apex().is_none() && who.is_some_and(|who| recorded_on_face(s, which, who))
}

/// [`recorded_on`] against a face with no sector of its own: the one a
/// vertex pierces, at a point of its interior where it has one tangent
/// plane.
pub(super) fn recorded_on_face<T: Decide>(
    s: &BoolSector<T>,
    which: Which,
    who: &PartnerFace,
) -> bool {
    let edge = s.carried.as_deref().and_then(|c| match which {
        Which::Start => c.start.as_ref(),
        Which::End => c.end.as_ref(),
    });
    edge.is_some_and(|edge| edge.recorded_on(who))
}

/// **A bound's side where no departure reads it**: the bound's direction
/// against the face's tangent plane, its first order charged for the
/// face's curvature at the face's lever ([`PierceLever`], as the pierce
/// lane reads it). A verdict the charge clears stands, and a first-order
/// tie descends. A verdict the charge does not clear is refused, never read
/// one order down: what could bring the bound back is a curve, and a
/// curve's side is its departure's. A charge at a lever that is read refuses
/// it as a tie ([`BooleanError::CurvedSectorSideUnsupported`]); one in band,
/// and any at a lever that is a bound that is not past the band, as
/// undecided ([`BooleanDecision::PierceCurvature`]).
fn charged_read<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    other: &BoolSector<T>,
    normal: OutwardNormal<T>,
    rd: Reading<T::Value>,
) -> Result<BoundRead, BooleanError> {
    let band = rd.band;
    let reach = reach.projected();
    let lever = charge_lever(other, reach.lever().length())?;
    let (code, on) = measured_read(
        dir.map(geom_core::Real::without_tangent),
        reach,
        FaceDatum::of_face(normal.projected(), other.bend.projected(), lever),
        rd,
    )?;
    charge_tie(on.as_ref().map(|on| (&on.by, on.decided)), band)?;
    Ok(BoundRead {
        code,
        tie: on.map(BoundTie::Read),
    })
}

/// **A charged reading's tie, where the charge made it, refused**: a
/// verdict the band decided that the curvature charge ties is no side
/// ([`BooleanError::CurvedSectorSideUnsupported`]); a first-order tie,
/// and no tie, pass. [`charged_read`]'s and the pierce entries' rule.
pub(super) fn charge_tie(
    tie: Option<(&crate::bound_side::TiedBy, Decided)>,
    band: Band,
) -> Result<(), BooleanError> {
    match tie {
        Some((by, decided)) if !by.at_first_order() => {
            match geom_brep::recourse::Refused::of(decided, band) {
                Some(verdict) => Err(BooleanError::CurvedSectorSideUnsupported { verdict }),
                None => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

/// **Whether a bound with no departure has a side the charge clears**
/// ([`charged_read`] on the reading `rd`): `Ok` where the face is no
/// carried tangent plane, the charged reading stands, or its first-order
/// reading refuses, which the caller's own reading meets again. The
/// charge's own refusals are not the caller's to meet, since its reading
/// is uncharged: a verdict the charge ties, a charge left undecided
/// ([`BooleanDecision::PierceCurvature`]: in band, or, at a lever that is a
/// bound, not past the band or taken back from it by `rd`'s slack), and a
/// face with no lever. For a reader that keeps its own
/// reading of the side and refuses with the departure's rule.
pub(super) fn charge_clears<T: Decide>(
    s: &BoolSector<T>,
    which: Which,
    other: &BoolSector<T>,
    rd: Reading<T::Value>,
) -> Result<(), BooleanError> {
    let (StarFace::Tangent(normal), Some(_)) = (other.at_vertex, other.carried.as_deref()) else {
        return Ok(());
    };
    let (dir, reach) = match which {
        Which::Start => (s.start, s.start_reach),
        Which::End => (s.end, s.end_reach),
    };
    match charged_read(dir, reach, other, normal, rd) {
        Err(
            refused @ (BooleanError::CurvedSectorSideUnsupported { .. }
            | BooleanError::PierceLeverUnread { .. }
            | BooleanError::ClassificationInvariant { .. }),
        ) => Err(refused),
        Err(refused)
            if matches!(
                refused.escalated(),
                Some((BooleanDecision::PierceCurvature, _))
            ) =>
        {
            Err(refused)
        }
        _ => Ok(()),
    }
}

/// **What a bound against a face reads one order down** ([`touch_or_departure`]).
pub(super) enum Departed {
    /// The glued touch's second order set it off the face
    /// ([`TouchSide::Second`]).
    Touch(BoundRead),
    /// The glue's record puts its edge on the face's carrier ([`recorded_on`]).
    Recorded,
    /// Its curve's departure, where one reads.
    Curve(Option<SideCode>),
    /// The glued touch does not decide it ([`TouchSide::Abstains`]): a
    /// reader with the other body's cells in hand reads it off a cell
    /// beside it.
    Abstains,
}

/// **A bound's reading past first order against another sector's face,
/// the one rule** ([`side_read`] and the line cone's membership): a bound
/// whose edge the glue's record puts on the face's carrier is on it
/// ([`Departed::Recorded`]), and nothing of it is measured. That holds across
/// a glued touch too: such an edge is on both of the touch's faces, so on
/// their locus. Any other bound, across a glued touch (`touch`) and tied
/// at first order, reads the touch's second order ([`touch_side`]); where
/// that reads the bound on the locus, its curve's departure, which then
/// holds in band rather than refusing ([`InBandDeparture::Holds`]). Where the
/// touch abstains it says so ([`Departed::Abstains`]). A bound whose edge
/// leaves a junction's rim at this vertex leaves to the side the glue holds,
/// whichever of the edge's two faces was glued there ([`leaves_a_rim`]): that
/// is where its curve goes, and it is asked first. The rest read their
/// departure.
///
/// # Errors
///
/// The touch's refusal and the departure's.
pub(super) fn touch_or_departure<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    which: Which,
    other: &BoolSector<T>,
    touch: Option<TangentTouch<T>>,
    band: Band,
) -> Result<Departed, BooleanError> {
    if recorded_on(s, which, other) {
        return Ok(Departed::Recorded);
    }
    if let Some(code) = leaves_a_rim(s, which, other, band)? {
        return Ok(Departed::Curve(Some(code)));
    }
    let in_band = match touch {
        Some(touch) => match touch_side(s, which, other, touch, band)? {
            TouchSide::Second(read) => return Ok(Departed::Touch(read)),
            TouchSide::Abstains => return Ok(Departed::Abstains),
            TouchSide::FirstOrder => InBandDeparture::Holds,
            TouchSide::Untied => InBandDeparture::Refuses,
        },
        None => InBandDeparture::Refuses,
    };
    departure_side(s, which, other, in_band, band).map(Departed::Curve)
}

/// **The side a bound leaves the partner's face to, by a junction of either
/// face its curve lies on** ([`BoundCurve::rims`]): an edge is on both its faces,
/// so either's glue says where it goes, and the two are asked alike
/// ([`crate::tangent_line::ask_rims`]): one that decides is enough. `None` where
/// neither does: the bound then reads its departure.
///
/// **What one says**: its carrier touches the partner's along the rim and is on
/// one side of it everywhere else, so a curve on it that has this end on the rim
/// and does not run along it leaves to that side, and nothing is measured of how
/// far off it gets. Its other end says nothing of how it leaves here. A side is
/// not known to a face with none, so such a face is not asked
/// ([`super::GluedPairs::beside_rim`]).
///
/// **Why one face's answer stands for the edge, though not for the other face's
/// rim.** The answer is a side and no place. A face's carrier is nowhere on the
/// far side of the partner's (a cone's by the nappe that the rim is on, which is
/// the face's: its other one may cross a torus), and the edge is within `ε` of it
/// all along, so no point of the edge is more than `ε` onto that far side, whatever its other
/// face is. Where the other face's rim runs is another matter: that carrier
/// parts from the partner's by `s²/2R` at `s` from its rim, `1/R` the two's
/// relative curvature across it, so a vertex within `ε` of all three can be on
/// one rim and about `√(4εR)` off the other. That one passes: its rim is not
/// where the edge leaves, which says nothing of the side. Two that both answer,
/// and name opposite sides, hold the edge within `ε` of the partner all along,
/// which an edge that leaves a rim is only where it is about that short.
///
/// # Errors
///
/// The curve reading's fault, the outward normal's ([`facing`](geom_brep::curve_face::carrier_distance::facing)), and
/// [`BooleanError::ClassificationInvariant`] where the two decide opposite
/// sides.
fn leaves_a_rim<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    which: Which,
    other: &BoolSector<T>,
    band: Band,
) -> Result<Option<SideCode>, BooleanError> {
    use geom_brep::curve_face::carrier_distance::{Leaves, facing};
    let Some((curve, surface, normal)) = bound_and_face(s, which, other) else {
        return Ok(None);
    };
    let partner = other.carried.as_deref().map(|carried| carried.who);
    let rims = (curve.rims.iter())
        .filter(|beside| Some(beside.face) == partner)
        .map(|beside| (beside.rim, beside.side));
    crate::tangent_line::ask_rims(
        &geom_brep::curve_pair::Span::new(&curve.carrier, curve.params),
        rims,
        band,
        |side, _, ends| {
            let leaves = match side {
                Sign::Positive => Leaves::Above,
                Sign::Negative => Leaves::Below,
                Sign::Zero => return Ok(None),
            };
            if !ends.contains(&curve.from) {
                return Ok(None);
            }
            let at = curve.carrier.eval(match curve.from {
                geom_brep::curve_pair::SpanEnd::Start => curve.params.0,
                geom_brep::curve_pair::SpanEnd::Stop => curve.params.1,
            });
            let sense = SectorPairRead::DepartureSense;
            match facing(sense, (surface, normal.vec()), at, leaves, band) {
                Ok(leaves) => Ok(Some(leaves_code(leaves))),
                Err(refused) => no_departure(refused).map(|()| None),
            }
        },
        |one, other| one == other,
        || BooleanError::ClassificationInvariant {
            what: "an edge's two faces, each glued a junction with one face, leave its rim to \
                   opposite sides of it",
        },
    )
}

/// **A glued tangency between a bound's face and the face it is read
/// against**, as [`super::GluedPairs::touch`] hands it: how far the two
/// faces both run off the locus, and what the caller holds of the pair.
#[derive(Clone, Copy, Debug)]
pub(super) struct TangentTouch<T: geom_core::Real> {
    /// The faces' shared run off the locus ([`SecondArm::of`]).
    pub run: super::GluedRun<T>,
    /// What the caller holds of the pair.
    pub read: DeclarationRead,
}

/// **What a glued touch reads of a bound** ([`touch_side`]).
pub(super) enum TouchSide {
    /// The bound tied with the face at first order, and the touch's
    /// second order, levered at the faces' shared run, read it off.
    Second(BoundRead),
    /// The bound tied at first order, and the second order reads it on
    /// the locus: it holds its first-order reading. Its curve's departure
    /// still reads where the curve goes, and in band holds
    /// ([`InBandDeparture::Holds`]).
    ///
    /// At a Zero run, On means this face does not decide the bound; the
    /// departure read after it is a stand-in until the touch abstains. A
    /// reader that cannot yet reach the other body's cell beside the bound
    /// takes [`TouchSide::Abstains`] as this: [`side_read`] reads the
    /// bound's curve departure after it, holding in band, while
    /// `recl_sectors`'s coincident-record descent holds the bound `On`
    /// and reads no departure; the tangent lump passes the bound. Row
    /// `a-zero-run-bound-holds-on-where-its-reader-cannot-reach-the-neighbouring-cell`.
    FirstOrder,
    /// The bound tied at first order, on a side of the locus the two faces
    /// do not both run on: the touch does not decide it
    /// ([`SideRead::Abstains`]).
    Abstains,
    /// The bound is decided off the face at first order, or the pair has
    /// no carriers to read the touch on: its own reading stands.
    Untied,
}

/// **A bound against a face its own face is glued `Tangent` to**: where
/// the bound lies in the face's tangent plane at first order, which side
/// the touch's second order sets it to ([`tangent_relative_side`],
/// levered at the faces' shared run, [`SecondArm`]), not where its own
/// curve goes over its own reach.
///
/// # Errors
///
/// The touch's arm's refusal ([`SecondArm::of`]) and its reading's.
pub(super) fn touch_side<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    which: Which,
    other: &BoolSector<T>,
    touch: TangentTouch<T>,
    band: Band,
) -> Result<TouchSide, BooleanError> {
    let (dir, reach) = match which {
        Which::Start => (s.start, s.start_reach),
        Which::End => (s.end, s.end_reach),
    };
    let (StarFace::Tangent(normal), Some(own), Some(theirs)) = (
        other.at_vertex,
        s.carried.as_deref(),
        other.carried.as_deref(),
    ) else {
        return Ok(TouchSide::Untied);
    };
    let (Some(own_face), Some(their_face)) = (own.face.as_ref(), theirs.face.as_ref()) else {
        return Ok(TouchSide::Untied);
    };
    let Ok(FirstOrder::Tied(tie)) =
        crate::bound_side::read(dir, reach, other.datum(), Reading::plain(band))
    else {
        return Ok(TouchSide::Untied);
    };
    if !tie.by.at_first_order() {
        return Ok(TouchSide::Untied);
    }
    let code = match tangent_relative_side(
        own_face,
        their_face,
        normal,
        own.at,
        dir,
        (SecondArm::of(Some(touch.run), touch.read)?, reach.lever()),
        touch.read,
        band,
    )? {
        SideRead::Side(code) => code,
        SideRead::Abstains => return Ok(TouchSide::Abstains),
    };
    Ok(if code == SideCode::On {
        TouchSide::FirstOrder
    } else {
        TouchSide::Second(BoundRead {
            code,
            tie: Some(BoundTie::Read(OnReading {
                predicate: tie.predicate,
                decided: tie.decided,
                by: tie.by,
            })),
        })
    })
}

/// **A bound's departure against another sector's face**
/// ([`departure_code`]): `None` where the bound is no edge, the face is
/// at a cone's apex or has no carrier the departure reads.
pub(super) fn departure_side<T: geom_brep::ScalarLanes>(
    s: &BoolSector<T>,
    which: Which,
    other: &BoolSector<T>,
    in_band: InBandDeparture,
    band: Band,
) -> Result<Option<SideCode>, BooleanError> {
    match bound_and_face(s, which, other) {
        Some((edge, surface, normal)) => departure_code(edge, surface, normal, in_band, band),
        None => Ok(None),
    }
}

/// A bound's edge, with the other sector's carrier and its outward normal at
/// the vertex; `None` where the bound is no edge, or the face is at a cone's
/// apex or has no carrier.
#[allow(clippy::type_complexity)]
fn bound_and_face<'a, T: geom_brep::ScalarLanes>(
    s: &'a BoolSector<T>,
    which: Which,
    other: &'a BoolSector<T>,
) -> Option<(
    &'a BoundCurve<T, PartnerFace>,
    &'a geom::Surface<T>,
    OutwardNormal<T::Value>,
)> {
    let carried = s.carried.as_deref()?;
    let edge = match which {
        Which::Start => carried.start.as_ref(),
        Which::End => carried.end.as_ref(),
    }?;
    let surface = other.carried.as_deref()?.face.as_ref()?;
    match other.at_vertex {
        StarFace::Tangent(normal) => Some((edge, surface, normal.projected())),
        StarFace::Apex(_) => None,
    }
}

/// **What a departure read in band does** ([`departure_code`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InBandDeparture {
    /// It refuses: the departure is the bound's side.
    Refuses,
    /// It reads no departure, and the bound holds its first-order
    /// reading: a glued touch reads no second order there
    /// ([`TouchSide::FirstOrder`]).
    Holds,
}

/// **The side code of an edge leaving a vertex against a face through
/// it** ([`geom_brep::curve_face::carrier_distance::departure`]): the
/// side of the face's carrier the edge leaves to past its meeting with
/// it, against the face's outward normal there. `None` where the carrier has no
/// foot that the departure reads, and where it proves neither side.
pub(super) fn departure_code<T: geom_brep::ScalarLanes>(
    edge: &BoundCurve<T, PartnerFace>,
    surface: &geom::Surface<T>,
    normal: OutwardNormal<T::Value>,
    in_band: InBandDeparture,
    band: Band,
) -> Result<Option<SideCode>, BooleanError> {
    use geom_brep::curve_face::carrier_distance::{DepartureRefusal, departure};
    let span = geom_brep::curve_pair::Span::new(&edge.carrier, edge.params);
    let reads = [
        SectorPairRead::FaceDeparture,
        SectorPairRead::DepartureSense,
    ];
    match departure(reads, &span, edge.from, (surface, normal.vec()), band) {
        Ok(leaves) => Ok(Some(leaves_code(leaves))),
        Err(DepartureRefusal::InBand(Some(_))) if in_band == InBandDeparture::Holds => Ok(None),
        Err(refused) => no_departure(refused).map(|()| None),
    }
}

/// Whether a carrier's own unit normal `up`, at a point of a face on it, runs
/// along the face's `outward` normal there and not against it.
///
/// # Errors
///
/// `SectorPairRead::DepartureSense` in band, and its fault.
fn runs_outward<T: geom_core::Decide>(
    up: Vec3<T>,
    outward: Vec3<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    match decide(
        SectorPairRead::DepartureSense,
        Margin::of(up.dot(outward)),
        band,
    )? {
        Sign::Positive => Ok(true),
        Sign::Negative => Ok(false),
        Sign::Zero => Err(BooleanError::ClassificationInvariant {
            what: "a face's carrier normal at a point on it is across its outward normal",
        }),
    }
}

/// The side code of a side that the face's outward normal names.
fn leaves_code(leaves: geom_brep::curve_face::carrier_distance::Leaves) -> SideCode {
    use geom_brep::curve_face::carrier_distance::Leaves;
    match leaves {
        Leaves::On => SideCode::On,
        Leaves::Above => SideCode::Out,
        Leaves::Below => SideCode::In,
    }
}

/// What a departure that reads no side leaves its reader: nothing, where none
/// is read, or the refusal of a reading in band.
fn no_departure<E: Into<BooleanError>>(
    refused: geom_brep::curve_face::carrier_distance::DepartureRefusal<E>,
) -> Result<(), BooleanError> {
    use geom_brep::curve_face::carrier_distance::DepartureRefusal;
    match refused {
        DepartureRefusal::InBand(Some(why)) | DepartureRefusal::Facing(Some(why)) => {
            Err(why.into())
        }
        DepartureRefusal::Facing(None) => Err(BooleanError::ClassificationInvariant {
            what: "a face's carrier normal at a vertex on it is across its outward normal",
        }),
        // The crossing reading decided no meeting of the end: no stretch
        // past it is read, so there is no departure.
        DepartureRefusal::Cross(_) | DepartureRefusal::Unread | DepartureRefusal::InBand(None) => {
            Ok(())
        }
    }
}

/// The four side codes of a sector pair: each sector's bounds against
/// the other's face ([`bound_code`]).
pub(super) fn pair_codes<T: geom_brep::ScalarLanes>(
    sa: &BoolSector<T>,
    sb: &BoolSector<T>,
    touch: Option<TangentTouch<T>>,
    band: Band,
) -> Result<(SidePair, SidePair), BooleanError> {
    let code = |s, which, other| bound_code(s, which, other, touch, band);
    Ok((
        (code(sa, Which::Start, sb)?, code(sa, Which::End, sb)?),
        (code(sb, Which::Start, sa)?, code(sb, Which::End, sa)?),
    ))
}

/// The bodies and vertices of a vertex pair, A's first: what a fan
/// sector's meeting with a plane is read through
/// ([`super::fan::meeting`]).
pub(super) type PairSites<'a, T> = ([&'a Body<T>; 2], [VertexKey; 2]);

/// The all-pairs search (15.7) over a vertex pair, each operand's body,
/// vertex and sectors there: every intersecting (A-sector, B-sector)
/// pair becomes a [`PairRecord`] with its four side codes, in
/// deterministic A-major order. Where the two faces meet at the vertex
/// is [`super::fan::meeting`]'s: two planes in their line, or a
/// coincidence where they are parallel and `glued(a face, b face)` is the
/// relation the glue door glued them one carrier under (an unglued plane
/// pair parallel there refuses where its sectors overlap, and is no
/// record where they only touch); a fan of a cone's apex against a
/// plane or another fan in the rulings both hold, or a coincidence where
/// the two fans are one cone's. Two tangent planes' sectors cross where
/// each is cut by the other's face and the two cuts name one ray of the
/// planes' line ([`cut_ray`]); a fan's sector crosses where a meeting ray
/// lies within both sectors ([`rays_within`]); a coincident pair overlaps
/// or only touches ([`sector_overlap`], [`super::fan::fans_overlap`]).
/// A pair's codes read each bound across `touch(a face, b face)`, the
/// glued tangency between them where there is one ([`side_read`]).
///
/// A face that passes the point at another vertex of its operand too holds
/// less than its corner here spans. A pair's record is kept only where its
/// ray or its overlap is on an arc of each such face that ends at the pair's
/// vertex (`pinches`, [`super::pinch`]).
pub(super) fn pair_search<T: geom_brep::ScalarLanes>(
    (bodies, vertices): PairSites<'_, T>,
    sectors: [&[BoolSector<T>]; 2],
    contacts: &super::ReductionContacts,
    glued: impl Fn(FaceKey, FaceKey) -> Option<super::CarrierUse>,
    touch: impl Fn(FaceKey, FaceKey) -> Option<TangentTouch<T>>,
    pinches: &super::pinch::Pinches<T>,
    band: Band,
) -> Result<Vec<PairRecord>, BooleanError> {
    let mut records = Vec::new();
    let corner = |k: usize, sector| Corner {
        body: bodies[k],
        sectors: sectors[k],
        sector,
    };
    let site = |k: usize| Some((bodies[k], vertices[k]));
    for (i, sa) in sectors[0].iter().enumerate() {
        for (j, sb) in sectors[1].iter().enumerate() {
            // Parallel normals at the shorter arm make the pair a
            // near-coincidence at this vertex: the bound that sets the
            // arm reads at most `arm·|n_a × n_b|` off the other plane, so
            // it is On (or in band, which escalates), whatever a farther
            // bound does. A glued pair goes to the coincidence lump, every
            // code On, the door having verified it; an unglued plane pair
            // is parallel at the meeting, and refuses here on that tilt
            // where its sectors overlap. Its bounds' readings are not
            // consulted — a far bound reading off would
            // make the record half a crossing, which no germ pairing
            // closes. Two fans of one cone are the same coincidence.
            let meeting = super::fan::meeting(
                (Operand::A, site(0), sa),
                (Operand::B, site(1), sb),
                glued(sa.face, sb.face),
                band,
            )?;
            let rays = match meeting {
                super::fan::Meeting::Coincident(by) => {
                    let overlap = if sa.apex().is_some() {
                        super::fan::fans_overlap(sa, sb, band)?
                    } else {
                        sector_overlap(corner(0, sa), corner(1, sb), contacts, band)?
                    };
                    // Over directions that both faces hold, and not over
                    // what a corner spans past its face.
                    let part = match by {
                        super::fan::Coincident::Glued(verdict) if overlap => {
                            let aligned = verdict.on(sa.face, sb.face).aligned();
                            pinches.overlap(vertices, [sa, sb], aligned, band)?
                        }
                        _ => super::pinch::Overlap::AsRead,
                    };
                    if overlap && !matches!(part, super::pinch::Overlap::None) {
                        records.push(PairRecord::coincident(i, j, by));
                    }
                    continue;
                }
                super::fan::Meeting::Parallel(zero) => {
                    if sector_overlap(corner(0, sa), corner(1, sb), contacts, band)? {
                        return Err(super::fan::unglued_parallel(zero, band));
                    }
                    continue;
                }
                super::fan::Meeting::Rays(rays) => rays,
            };
            let planes = sa.apex().is_none() && sb.apex().is_none();
            // A fan's meeting rays are unit rulings: a fan's pair crosses
            // along one within both sectors.
            if !planes {
                let mut hit = false;
                for &ray in &rays {
                    let (plus, _) =
                        rays_within(Leaned::upright(ray), &[sa, sb], DeclarationRead::Moot, band)?;
                    hit |= plus;
                }
                if !hit {
                    continue;
                }
            }
            let (sa_codes, sb_codes) = pair_codes(sa, sb, touch(sa.face, sb.face), band)?;
            // A curved bound's code reads the edge, which can lie
            // wholly off the plane where its tangent holds the line.
            if one_side(sa_codes) || one_side(sb_codes) {
                continue;
            }
            // Two tangent planes: each sector is cut by the other's face
            // where its bounds read on opposite sides of it, along the ray
            // leaving its `above` side ([`crate::star::germ_line`]), a bound
            // read On carrying the ray along itself. The pair meets in a
            // germ where the two cuts name one ray of `m = n_a × n_b`
            // ([`cut_ray`]).
            let ray = if planes {
                let m = sa.tangent().vec().cross(sb.tangent().vec());
                let ray = cut_ray(sa, sb, sa_codes, m, true, band)?;
                if ray != cut_ray(sb, sa, sb_codes, m, false, band)? {
                    continue;
                }
                Some(ray)
            } else {
                None
            };
            let mut unplaced = None;
            if let Some(along) = ray {
                use super::pinch::{Holds, falls};
                let mut elsewhere = false;
                for (operand, s, other) in [(Operand::A, sa, sb), (Operand::B, sb, sa)] {
                    let site = (operand, vertices[operand.index()]);
                    let n = other.tangent().vec();
                    match pinches.crossing(site, s, n, falls(operand, along), band)? {
                        Holds::Here => {}
                        Holds::Elsewhere => elsewhere = true,
                        Holds::Unplaced(why) => {
                            unplaced.get_or_insert(why);
                        }
                    }
                }
                if elsewhere {
                    continue;
                }
            }
            records.push(PairRecord {
                a: i,
                b: j,
                sa: sa_codes,
                sb: sb_codes,
                intersect: true,
                coincident: None,
                ray,
                unplaced,
                silent: [false; 2],
            });
        }
    }
    Ok(records)
}

/// **A vertex's sectors as the corners of a cone at its point**
/// ([`crate::link::Fan`]): each orbit corner one fan about `apex`, its
/// rays its bounds and any subdivision bisectors, each a direction read
/// over its extent at both bounds ([`crate::link::Dir::of_bound`]): an
/// edge's reach from the vertex, a divider's as the walk drew it.
/// [`build_sectors`] pushes a corner's pieces one after another, the
/// end-sharing piece first, so the fan's rays run from the last piece's
/// start to the first piece's end. Nothing is decided here: the
/// subdivision is [`build_sectors`]'. `None` where a divider has no
/// extent.
pub(in crate::boolean) fn fans<T: Decide>(
    sectors: &[BoolSector<T>],
    apex: Point3<T>,
) -> Result<Vec<crate::link::Fan<T>>, crate::bound_side::NoReach> {
    corners(sectors)
        .map(|corner| {
            let mut rays = Vec::with_capacity(corner.len() + 1);
            for (k, s) in corner.iter().rev().enumerate() {
                if k == 0 {
                    rays.push(crate::link::Dir::of_bound(s.start, s.start_reach)?);
                }
                rays.push(crate::link::Dir::of_bound(s.end, s.end_reach)?);
            }
            Ok(crate::link::Fan {
                outward: corner[0].tangent().vec(),
                apex,
                rays,
            })
        })
        .collect()
}

/// **How a face of a solid's sectors at a point stands about a line
/// through it** ([`line_fans`]): a sector whose start bound lies along
/// the line, one whose end bound does, or one the line runs inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::boolean) enum LineSheet {
    Start(usize),
    End(usize),
    Across(usize),
}

/// **A solid's faces holding a line through `apex`, as the half-planes
/// they span about it**: the line cone's corners
/// ([`crate::link::Cone::gathered`]), each tagged with the sector it is
/// read from. A sector with a bound along the line is the half-plane on
/// its far bound's side: rays the line's bound, the far bound, and the
/// line's opposite ray, in the orbit's turn — the line first where it
/// is the sector's start bound, last where it is its end. A sector the
/// line runs inside is its plane's two halves, its start bound's and its
/// end bound's, parted by the line `line` and its opposite ray. Every
/// ray is a direction read over its own bound's extent
/// ([`crate::link::Dir::of_bound`]), the opposite ray over the extent of
/// the ray it mirrors ([`crate::link::Dir::opposite`]). Nothing is
/// decided here: which bound lies along the line is the sheet's
/// ([`LineSheet`]), and the orbit's turn is the sectors' order. Each
/// wedge is under half a turn, as a [`crate::link::Sector`]'s readers
/// take it, because each sector is ([`build_sectors`] subdivides a reflex
/// corner at its bisector): its far bound lies strictly on one side of
/// the line, so the line's ray and its opposite each part from it by less
/// than half a turn. The line is the other edge on the common line, a
/// real ray read over its own reach as a probe is: a reading between it
/// and a bound is levered at the lesser of the two, as every turn is, and
/// it is no direction a construction draws inside the sector, so the
/// wedge's far side along it does not enter. Refuses with why where a
/// divider has no extent ([`crate::bound_side::NoReach`]).
pub(in crate::boolean) fn line_fans<T: Decide>(
    sectors: &[BoolSector<T>],
    sheets: &[LineSheet],
    apex: Point3<T>,
    line: crate::link::Dir<T>,
) -> Result<Vec<(usize, crate::link::Fan<T>)>, crate::bound_side::NoReach> {
    use crate::link::Dir;
    let fan = |s: &BoolSector<T>, rays: Vec<Dir<T>>| crate::link::Fan {
        outward: s.tangent().vec(),
        apex,
        rays,
    };
    let mut out = Vec::with_capacity(sheets.len() + 1);
    for &sheet in sheets {
        match sheet {
            LineSheet::Start(i) => {
                let s = &sectors[i];
                let l = Dir::of_bound(s.start, s.start_reach)?;
                out.push((
                    i,
                    fan(s, vec![l, Dir::of_bound(s.end, s.end_reach)?, l.opposite()]),
                ));
            }
            LineSheet::End(i) => {
                let s = &sectors[i];
                let l = Dir::of_bound(s.end, s.end_reach)?;
                out.push((
                    i,
                    fan(
                        s,
                        vec![l.opposite(), Dir::of_bound(s.start, s.start_reach)?, l],
                    ),
                ));
            }
            LineSheet::Across(i) => {
                let s = &sectors[i];
                let (start, end) = (
                    Dir::of_bound(s.start, s.start_reach)?,
                    Dir::of_bound(s.end, s.end_reach)?,
                );
                out.push((i, fan(s, vec![line.opposite(), start, line])));
                out.push((i, fan(s, vec![line, end, line.opposite()])));
            }
        }
    }
    Ok(out)
}

/// Each corner's first sector, in [`fans`]' order: its face, and that
/// face's datum at the vertex ([`BoolSector::datum`]).
pub(in crate::boolean) fn fan_sectors<T: geom_core::Real>(
    sectors: &[BoolSector<T>],
) -> impl Iterator<Item = &BoolSector<T>> {
    corners(sectors).map(|corner| &corner[0])
}

/// A vertex's sectors by orbit corner, each one face's pieces.
fn corners<T: geom_core::Real>(
    sectors: &[BoolSector<T>],
) -> impl Iterator<Item = &[BoolSector<T>]> {
    sectors.chunk_by(|a, b| a.he == b.he)
}

#[cfg(test)]
/// Bounds the Boolean's site rows hand-build, each leaving the origin.
pub(super) mod bound_rows {
    use super::BoundSupport;
    use geom_core::{Point3, Vec3};

    /// A line edge from the origin to `v`, of length `|v|`.
    pub(in crate::boolean) fn chord_bound(v: Vec3<f64>) -> BoundSupport<f64> {
        let o = Point3::new(0.0, 0.0, 0.0);
        BoundSupport::Chord {
            base: o,
            far: o + v,
        }
    }

    /// A curved edge's support at its extent from below `extent` and its
    /// reach from the vertex `reach`, flat at the vertex.
    pub(in crate::boolean) fn conic_bound(
        extent: f64,
        reach: geom_brep::LeverBounds<f64>,
    ) -> BoundSupport<f64> {
        BoundSupport::Conic {
            extent: geom_core::test_support::fixture_lever(extent),
            reach,
            bend: geom_brep::ConicBend {
                curvature: Vec3::new(0.0, 0.0, 0.0),
                bounds: geom_brep::BendBounds::Unbounded,
            },
            arc: None,
        }
    }

    /// The oblique rim from the end of its minor axis
    /// (`star::departure::tests::a_curved_bound_is_levered_at_its_reach_from_the_vertex`):
    /// its extent from below 20, its reach from the vertex between `below`
    /// and `above` (√101, and what its reader states: no less than its
    /// cover's √104), under the extent.
    pub(in crate::boolean) fn rim_bound(below: f64, above: f64) -> BoundSupport<f64> {
        let lever = geom_core::test_support::fixture_lever::<f64>;
        conic_bound(
            20.0,
            geom_brep::LeverBounds::Between {
                below: lever(below),
                above: lever(above),
            },
        )
    }

    /// A circular arc of unit radius past half a turn, 4.43 rad, from its
    /// start: its extent from below 1.6 (`geom_brep::edge_extent_inf`,
    /// `max(chord, r(1 − cos(Δt/2)))`), its reach from the vertex the
    /// diameter, 2, exact: over the extent.
    pub(in crate::boolean) fn major_arc() -> BoundSupport<f64> {
        conic_bound(
            1.6,
            geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(2.0)),
        )
    }
}

#[cfg(test)]
/// The Boolean's reading of the sector CW-after `he`: its face and what
/// it is at `vertex`, refused as the star's walk refuses it.
pub(super) fn sector_face(
    body: &Body<f64>,
    operand: Operand,
    vertex: VertexKey,
    he: HalfEdgeKey,
    band: Band,
) -> Result<(FaceKey, StarFace<f64>), BooleanError> {
    let r = crate::sector_face::resolve(body, vertex, he, band)
        .map_err(|e| star_fault(StarFault::Face(e), operand, vertex, band))?;
    match r.at_vertex {
        crate::sector_face::VertexFace::Tangent(n) => Ok((r.face, StarFace::Tangent(n))),
        crate::sector_face::VertexFace::Apex(a) => Ok((r.face, StarFace::Apex(a))),
        crate::sector_face::VertexFace::NearAxis(_) => Err(star_fault(
            StarFault::NearAxis(r.face),
            operand,
            vertex,
            band,
        )),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use crate::boolean::fan::FanRead;
    use crate::bound_side::BoundSideRead;
    use crate::star::GermOrderRead;

    use super::*;

    use crate::contact::GlueClass;
    use geom_brep::ConicBend;
    use geom_core::Tol;

    fn band_witness() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A margin mid-way through the run's band, at any ε.
    fn gray() -> f64 {
        let band = band_witness();
        0.5 * (band.zero() + band.escalate())
    }

    /// A reading in band, kept by its standing, and a kernel fault, which
    /// aborts ([`BooleanError::refusal`]).
    fn in_band() -> BooleanError {
        let diag = decide(SectorPairRead::Crescent, Margin::of(gray()), band_witness())
            .expect_err("mid-band");
        diag.into()
    }
    fn fault() -> BooleanError {
        BooleanError::ClassificationInvariant {
            what: "a planted fault",
        }
    }

    /// **A conjunction answers `false` past a reading in band, never past
    /// a fault** ([`every_holds`], [`any_holds`]): each reading decided
    /// not to hold answers alone, wherever it stands; a reading in band
    /// refuses only where none decides against; a fault ends the reading
    /// where it stands, so no later reading answers past it, and none is
    /// read after it. The run's clause, a disjunction, answers `true` past
    /// a reading in band, never past a fault. Red against a hand-rolled
    /// conjunction that answers past any refusal.
    #[test]
    fn a_conjunction_answers_past_a_margin_and_never_past_a_fault() {
        let held = |b: bool| move || Ok::<_, BooleanError>(b);
        let refused = |e: fn() -> BooleanError| move || Err::<bool, _>(e());
        let (t, f) = (held(true), held(false));
        let (margin, kernel) = (refused(in_band), refused(fault));
        assert!(
            matches!(every_holds([&margin as &dyn Fn() -> _, &f]), Ok(false)),
            "past a margin"
        );
        assert!(
            matches!(every_holds([&t as &dyn Fn() -> _, &margin, &t]), Err(e) if e.refusal().is_ok()),
            "nothing against"
        );
        assert!(
            matches!(
                every_holds([&kernel as &dyn Fn() -> _, &f]),
                Err(BooleanError::ClassificationInvariant { .. })
            ),
            "never past a fault"
        );
        let read = core::cell::Cell::new(false);
        let after = || {
            read.set(true);
            Ok(false)
        };
        assert!(matches!(
            every_holds([&f as &dyn Fn() -> _, &after]),
            Ok(false)
        ));
        assert!(!read.get(), "a decided false stops the reading");
        assert!(every_holds([&kernel as &dyn Fn() -> _, &after]).is_err());
        assert!(!read.get(), "a fault stops the reading");
        assert!(matches!(every_holds([&t as &dyn Fn() -> _, &t]), Ok(true)));
        assert!(
            matches!(any_holds([&margin as &dyn Fn() -> _, &t]), Ok(true)),
            "the run's clause past a margin"
        );
        assert!(
            matches!(
                any_holds([&kernel as &dyn Fn() -> _, &t]),
                Err(BooleanError::ClassificationInvariant { .. })
            ),
            "the run's clause never past a fault"
        );
        assert!(matches!(any_holds([&f as &dyn Fn() -> _, &f]), Ok(false)));
    }

    /// **Two coplanar sectors whose bounds are parallel only in band read
    /// no crescent, where they are not across each other**
    /// ([`crescent`]): `a`'s start bound a conic, `b`'s start a gray
    /// angle off it, both sectors on one side of it. The bounds' parallel
    /// reading is in band, and the across reading decides they are not
    /// across, which answers the pair `false` alone; every other pair of
    /// bounds is decided apart or reads no bend. Red against the old
    /// order, which refused at the parallel reading. The body is never
    /// read: no pair reaches the coincident-run reading.
    #[test]
    fn a_crescent_answers_past_bounds_parallel_in_band() {
        let band = band_witness();
        let gray = 0.5 * (band.zero() + band.escalate());
        let z = Vec3::new(0.0, 0.0, 1.0);
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let plane = crate::bound_side::FaceBend::Plane;
        let mut a = hand_sector((x, y), z, 1.0, 1, plane);
        a.start_reach = BoundSupport::Conic {
            extent: geom_core::test_support::fixture_lever(1.0),
            reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0)),
            bend: ConicBend {
                curvature: y,
                bounds: geom_brep::BendBounds::Planar {
                    least: 1.0,
                    reach: core::f64::consts::FRAC_PI_2,
                    rise: 1.0,
                    arc: 1.0,
                    lifts_to: core::f64::consts::PI,
                },
            },
            arc: None,
        };
        let tilted = Vec3::new(1.0, gray, 0.0).normalize();
        let b = hand_sector((tilted, y), z, 1.0, 2, plane);
        assert!(
            parallel_same_as(x, tilted, a.arm, BOUNDS_PARALLEL, band).is_err(),
            "the start bounds are parallel only in band"
        );
        let body = Body::<f64>::new();
        let corner = |sector| Corner {
            body: &body,
            sectors: core::slice::from_ref(sector),
            sector,
        };
        assert!(
            matches!(
                crescent(
                    corner(&a),
                    corner(&b),
                    &[(true, true), (true, false), (false, true), (false, false)],
                    &crate::boolean::ReductionContacts::default(),
                    band
                ),
                Ok(false)
            ),
            "not across: no crescent, past the parallel reading"
        );
    }

    /// **Two coplanar sectors overlap past a bound read in band**: `b`'s
    /// start lies within the band of `a`'s, so its reading against `a`
    /// refuses, and `b`'s end lies strictly inside `a`. The ladder keeps
    /// the first reading and answers at the second ([`bounds_overlap`]); a
    /// loop that returned the first refusal would refuse the pair.
    #[test]
    fn coplanar_sectors_overlap_past_a_bound_read_in_band() {
        let band = band_witness();
        let gray = 0.5 * (band.zero() + band.escalate());
        let z = Vec3::new(0.0, 0.0, 1.0);
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let plane = crate::bound_side::FaceBend::Plane;
        let a = hand_sector((x, y), z, 1.0, 1, plane);
        let tilted = Vec3::new(1.0, gray, 0.0).normalize();
        let b = hand_sector((tilted, (x + y).normalize()), z, 1.0, 2, plane);
        assert!(
            within_curve_signs(&a, (b.start, b.start_reach, None), band).is_err(),
            "b's start reads against a in band"
        );
        assert_eq!(
            bounds_overlap(&a, &b, band).unwrap(),
            BoundsOverlap::Overlap,
            "b's end, strictly inside a, answers past it"
        );
    }

    /// **A bisector's `On` from a tie a slack made refuses typed**: the
    /// tie carries the sign the band decided (`1.5·zero` at `K = 1.4`),
    /// which the nonzero gate passes, so it is refused as the zero-only
    /// gate refuses it rather than handed to the nonzero gate.
    #[test]
    fn a_slack_ties_bisector_on_refuses_on_the_bands_zero() {
        let zero = 1e-9;
        let band = Band::new(zero, 1.4 * zero).unwrap();
        let decided = crate::validate::decide_reported(
            geom_brep::EntersRead::Enters,
            geom_core::Margin::of(1.5 * zero),
            band,
        )
        .unwrap();
        assert_eq!(
            decided.sign,
            geom_core::Sign::Positive,
            "the band decides it"
        );
        let moved = crate::validate::decide_reported(
            geom_brep::EntersRead::Enters,
            geom_core::Margin::of(-0.3 * zero),
            band,
        )
        .unwrap();
        let on = OnReading {
            predicate: geom_brep::EntersRead::Enters.erased(),
            decided,
            by: crate::bound_side::TiedBy::Slack(crate::bound_side::Hidden::Across {
                lower: moved,
                upper: decided,
            }),
        };
        assert!(
            matches!(
                bisector_zero_refusal(on, band),
                BooleanError::Escalated(asked) if matches!(asked.decision(), BooleanDecision::BisectorSide)
            ),
            "refused as the bisector's side"
        );
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// [`pair_search`] over sectors built by hand, on an empty body: no
    /// bound of theirs has a bend to read one order down.
    fn search(
        a: &[BoolSector<f64>],
        b: &[BoolSector<f64>],
        band: Band,
    ) -> Result<Vec<PairRecord>, BooleanError> {
        search_under(a, b, |_, _| None, band)
    }

    /// [`search`] over sectors of faces the glue door glued one carrier,
    /// which is a claim that they are coplanar: read, and not measured.
    fn search_glued(
        a: &[BoolSector<f64>],
        b: &[BoolSector<f64>],
        band: Band,
    ) -> Result<Vec<PairRecord>, BooleanError> {
        let glued = |fa, fb| {
            Some(super::super::CarrierUse::fixture_between(
                geom_brep::CarrierRelation::SameOpposite,
                [fa, fb],
            ))
        };
        search_under(a, b, glued, band)
    }

    fn search_under(
        a: &[BoolSector<f64>],
        b: &[BoolSector<f64>],
        glued: impl Fn(FaceKey, FaceKey) -> Option<super::super::CarrierUse>,
        band: Band,
    ) -> Result<Vec<PairRecord>, BooleanError> {
        let body = Body::new();
        let contacts = super::super::ReductionContacts::default();
        let vertex = crate::entity::VertexKey::default();
        pair_search(
            ([&body, &body], [vertex, vertex]),
            [a, b],
            &contacts,
            glued,
            |_, _| None,
            &super::super::pinch::Pinches::default(),
            band,
        )
    }

    /// **An unglued plane pair parallel at the arm refuses only where
    /// its sectors overlap** ([`pair_search`], [`super::super::fan::Meeting::Parallel`]):
    /// A's quarter on `z = 0` facing up, and B's on it facing down, no
    /// glue between them. Over A's quarter, the corner refuses on the
    /// tilt (`Coincide::CornerCrossing`); on the opposite quarter, the
    /// two touch at the vertex alone and the pair is no record.
    #[test]
    fn an_unglued_parallel_pair_refuses_only_where_its_sectors_overlap() {
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let sector = |start: Vec3<f64>, end: Vec3<f64>, normal: Vec3<f64>, n: u64| {
            hand_sector(
                (start, end),
                normal,
                1.0,
                n,
                crate::bound_side::FaceBend::Plane,
            )
        };
        let a = [sector(x, y, z, 1)];
        let body = Body::new();
        let contacts = super::super::ReductionContacts::default();
        let vertex = crate::entity::VertexKey::default();
        let unglued = |b: &[BoolSector<f64>]| {
            pair_search(
                ([&body, &body], [vertex, vertex]),
                [&a, b],
                &contacts,
                |_, _| None,
                |_, _| None,
                &super::super::pinch::Pinches::default(),
                band(),
            )
        };
        let over = unglued(&[sector(y, x, -z, 2)]);
        assert!(
            matches!(
                &over,
                Err(BooleanError::Escalated(diag)) if matches!(diag.decision(), BooleanDecision::Coincidence(Coincide::CornerCrossing, _)) && diag.predicate == FanRead::Parallel.erased()
            ),
            "overlapping, the corner's tilt: {over:?}"
        );
        let touching = unglued(&[sector(-y, -x, -z, 2)]);
        assert!(
            matches!(&touching, Ok(records) if records.is_empty()),
            "touching at the vertex alone, no record: {touching:?}"
        );
    }

    /// **A sector at a cone's apex has its middle on the cone**: the
    /// ruling halfway round between its bounds, not their sum, which
    /// points inside the cone, and for a sector more than a half-turn
    /// wide away from it. Each sector of a 45° cone's apex, from the
    /// ruling at azimuth zero round a quarter, a half less a little, and
    /// three quarters of a turn: the middle is unit, on the cone, and
    /// halfway round from the start.
    #[test]
    fn an_apex_sectors_middle_is_the_ruling_halfway_round() {
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let o = Point3::new(0.0, 1.0, 0.0);
        let h = core::f64::consts::FRAC_PI_4;
        let apex = ConeApex::stated(
            o,
            geom_core::UnitVec3::exact_y(),
            h,
            Vec3::new(1.0, 0.0, 0.0),
            geom_brep::FaceSense::ALONG,
        );
        let start = Vec3::new(h.sin(), -h.cos(), 0.0);
        for turn in [0.25, 0.45, 0.75] {
            let azimuth = turn * core::f64::consts::TAU;
            let end = apex.ruling_from(start, azimuth);
            let s = BoolSector {
                carried: None,
                he: HalfEdgeKey::from(key(1)),
                start,
                end,
                start_reach: BoundSupport::straight_bisector(
                    geom_core::test_support::fixture_lever(1.0),
                ),
                end_reach: BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(
                    1.0,
                )),
                face: FaceKey::from(key(2)),
                at_vertex: StarFace::Apex(apex),
                arm: geom_core::test_support::fixture_lever(1.0),
                bend: crate::bound_side::FaceBend::Plane,
            };
            let m = s.middle();
            assert!(
                (m.norm() - 1.0).abs() < 1e-12,
                "turn {turn}: |{m:?}| is not 1"
            );
            assert!(
                (m.dot(apex.axis().get()) + h.cos()).abs() < 1e-12,
                "turn {turn}: {m:?} is off the cone's lower nappe"
            );
            assert!(
                (apex.azimuth_from(start, m) - azimuth / 2.0).abs() < 1e-12,
                "turn {turn}: {m:?} is not halfway round"
            );
        }
    }

    /// **A direction's membership in a sector names no declaration**: a
    /// direction an in-band angle past the sector's start bound, read
    /// by `within` ahead of any declaration (the sector primitives take
    /// none), escalates as the sectors' coincidence with nothing read,
    /// and ends in its lever and the tolerance the gap gives.
    #[test]
    fn a_direction_on_a_sector_bound_escalates_with_no_declaration_read() {
        // At the least ε only the tolerance the gap gives stands down.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "a_direction_on_a_sector_bound_escalates_with_no_declaration_read",
        );
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let s = BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: x,
            end: y,
            start_reach: BoundSupport::Chord {
                base: o,
                far: o + x,
            },
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + y,
            },
            face: FaceKey::default(),
            at_vertex: StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, 1.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let err = within(
            &s,
            Vec3::new(1.0, -mid, 0.0),
            false,
            DeclarationRead::Moot,
            b,
        )
        .expect_err("an in-band direction escalates");
        let Some((decision, diag)) = err.escalated() else {
            panic!("an escalation: {err:?}");
        };
        assert_eq!(
            decision,
            BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot)
        );
        assert_eq!(diag.predicate, WithinSectorRead::Within.erased());
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.starts_with("how two corners of the two solids overlap where they meet is ")
                && text.contains(
                    "Recourse: move the parts so they clearly meet or clearly stand apart there"
                )
                && !text.contains("declare"),
            "{text}"
        );
        assert_eq!(
            text.contains(
                "clearly stand apart there, or, if this gap is intended, tighten the tolerance \
                 below "
            ),
            offers,
            "{text}"
        );
        assert_eq!(text.contains("tighten the tolerance"), offers, "{text}");
    }

    /// **A direction's norm does not move its parallelism or its sense**:
    /// two directions `θ` apart read one verdict at any norms, and an
    /// in-band reading refuses as the caller's coincidence under the
    /// caller's predicate. At a millimetre norm, `sin θ` clear of the band
    /// read raw is in its zero band, and at a kilometre one, `sin θ` in
    /// the zero band read raw is clear of it; a cosine just clear at its
    /// arm read raw at a millimetre norm is in its zero band.
    #[test]
    fn parallelism_reads_the_directions_and_not_their_norms() {
        let b = band();
        let (z, e) = (b.zero(), b.escalate());
        let apart = |sin: f64| {
            (
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new((1.0 - sin * sin).sqrt(), sin, 0.0),
            )
        };
        for (sin, want) in [(2.0 * e, false), (0.5 * z, true)] {
            let (u, v) = apart(sin);
            for norm in [1e-3, 1.0, 1e3] {
                assert_eq!(
                    parallel_same_as(
                        u * norm,
                        v * norm,
                        geom_core::test_support::fixture_lever(1.0),
                        BOUNDS_PARALLEL,
                        b
                    )
                    .unwrap(),
                    want,
                    "sin θ {sin:e} at norm {norm:e}"
                );
            }
        }
        // The sense, levered at an arm its cosine only just clears: read
        // raw at a millimetre norm it would be in its zero band.
        let (u, v) = apart(0.5 * z);
        for norm in [1e-3, 1.0, 1e3] {
            for (w, want) in [(v, true), (-v, false)] {
                assert_eq!(
                    parallel_same_as(
                        u * norm,
                        w * norm,
                        geom_core::test_support::fixture_lever(2.0 * e),
                        BOUNDS_PARALLEL,
                        b
                    )
                    .unwrap(),
                    want,
                    "the sense of {w:?} at norm {norm:e}"
                );
            }
        }
        let (u, v) = apart((z + e) / 2.0);
        for (reading, which) in [
            (BOUNDS_PARALLEL, Coincide::Sectors),
            (
                super::super::refusal_routes::RAY_COLLINEAR,
                Coincide::EdgeOnEdge,
            ),
        ] {
            let err = parallel_same_as(
                u * 1e3,
                v * 1e3,
                geom_core::test_support::fixture_lever(1.0),
                reading,
                b,
            )
            .expect_err("in band");
            let Some((decision, diag)) = err.escalated() else {
                panic!("{which:?}: an escalation: {err:?}");
            };
            assert_eq!(
                decision,
                BooleanDecision::Coincidence(which, DeclarationRead::Moot),
                "the caller's coincidence"
            );
            assert_eq!(
                diag.predicate,
                reading.predicate.erased(),
                "the caller's predicate"
            );
        }
    }

    /// **Two directions decided to point opposite ways are not parallel
    /// and alike, though the sine between them reads in band**: the
    /// reading is a conjunction. Where nothing decides against, it still
    /// refuses: the sine in band with the sense alike, and every member in
    /// band, at an arm in the band. Red against a sense read only once the
    /// sine is decided.
    #[test]
    fn an_opposite_sense_answers_past_a_sine_in_band() {
        let b = band();
        let gap = f64::midpoint(b.zero(), b.escalate());
        let read = |v: Vec3<f64>, arm: f64| {
            parallel_same_as(
                Vec3::new(1.0, 0.0, 0.0),
                v,
                geom_core::test_support::fixture_lever(arm),
                BOUNDS_PARALLEL,
                b,
            )
        };
        let turned = Vec3::new((1.0 - gap * gap).sqrt(), gap, 0.0);
        assert!(matches!(read(-turned, 1.0), Ok(false)), "opposite");
        for (what, v, arm) in [
            ("alike, the sine in band", turned, 1.0),
            (
                "both in band",
                Vec3::new(1.0, 1.0, 0.0),
                gap * core::f64::consts::SQRT_2,
            ),
        ] {
            assert!(
                matches!(
                    read(v, arm),
                    Err(BooleanError::Escalated(asked))
                        if asked.predicate == BOUNDS_PARALLEL.predicate.erased()
                ),
                "{what}: {:?}",
                read(v, arm)
            );
        }
    }

    /// **A direction one bound decides outside is outside, though it reads
    /// in band against the other**: opposite a quarter-turn sector's start
    /// up to a tilt in the band, the start's reading is in band and the
    /// end's decided. Leaving along the start with the same tilt the end
    /// decides within, so the start's reading refuses; and so it does
    /// where both read in band, at a sector whose reaches are in the band.
    /// Red against the two readings taken in turn, each refusing alone.
    #[test]
    fn a_direction_one_bound_puts_outside_is_outside_past_the_others_band() {
        let b = band();
        let gap = f64::midpoint(b.zero(), b.escalate());
        let one = geom_core::test_support::fixture_lever(1.0);
        let quarter = sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let along = Vec3::new((1.0 - gap * gap).sqrt(), gap, 0.0);
        let read = |s: &BoolSector<f64>, dir| {
            super::within_curve(s, (dir, BoundSupport::Extent(one), None), b)
        };
        assert!(matches!(read(&quarter, -along), Ok(false)), "opposite");
        let refused = |s: &BoolSector<f64>, dir, what: &str| {
            assert!(
                matches!(read(s, dir), Err(BooleanError::Escalated { .. })),
                "{what}: {:?}",
                read(s, dir)
            );
        };
        refused(&quarter, along, "along the start");
        let short = BoundSupport::Extent(geom_core::test_support::fixture_lever(
            gap * core::f64::consts::SQRT_2,
        ));
        let tiny = BoolSector {
            start_reach: short,
            end_reach: short,
            ..quarter
        };
        refused(&tiny, -Vec3::new(1.0, 1.0, 0.0).normalize(), "both in band");
    }

    /// **A degenerate direction refuses, never decides** (PR 5983's
    /// review): normalizing a zero direction is NaN in every component,
    /// so the one check must not read it as parallel or apart. Before
    /// the normalization a zero bound's cross-norm was an exact zero and
    /// read parallel on to the sense; now it must come back an error.
    #[test]
    fn a_zero_direction_refuses_rather_than_reading_parallel_or_apart() {
        let b = band();
        let u = Vec3::new(1.0, 0.0, 0.0);
        for (p, q) in [
            (Vec3::zero(), u),
            (u, Vec3::zero()),
            (Vec3::zero(), Vec3::zero()),
            (Vec3::new(f64::NAN, 0.0, 0.0), u),
        ] {
            let got = parallel_same_as(
                p,
                q,
                geom_core::test_support::fixture_lever(1.0),
                BOUNDS_PARALLEL,
                b,
            );
            assert!(got.is_err(), "{p:?} against {q:?} decided {got:?}");
        }
        // A direction far below the squares' underflow band is still a
        // direction: normalize prescales it.
        let tiny = Vec3::new(1e-300, 0.0, 0.0);
        assert!(
            parallel_same_as(
                tiny,
                u,
                geom_core::test_support::fixture_lever(1.0),
                BOUNDS_PARALLEL,
                b
            )
            .unwrap()
        );
        assert!(
            !parallel_same_as(
                -tiny,
                u,
                geom_core::test_support::fixture_lever(1.0),
                BOUNDS_PARALLEL,
                b
            )
            .unwrap()
        );
    }

    /// **Two parallel directions' sense is its own decision, and its
    /// decided zero refuses as its in-band arm does**: read at an arm in
    /// the band, and at one in the zero band, the cosine of two equal
    /// directions escalates as [`BooleanDecision::DirectionSense`] with
    /// the margin the funnel read, and both end in the corner's lever
    /// and the tolerance that margin gives (the decision passes on
    /// either definite sign, so a zero-band margin is a size a smaller
    /// tolerance decides), the lever and the floor's sentence where that
    /// tolerance lies at or below `EPS_MIN` (D4 ¶4). A clear arm reads the
    /// sense.
    #[test]
    fn a_direction_sense_refuses_its_decided_zero_as_its_in_band_arm() {
        let b = band();
        let (z, e) = (b.zero(), b.escalate());
        let u = Vec3::new(1.0, 0.0, 0.0);
        assert!(
            direction_sense(u, u, geom_core::test_support::fixture_lever(1.0), b)
                .expect("a clear arm reads the sense")
        );
        assert!(
            !direction_sense(u, -u, geom_core::test_support::fixture_lever(1.0), b)
                .expect("a clear arm reads the sense")
        );
        for arm in [(z + e) / 2.0, 0.5 * z] {
            let err = direction_sense(u, u, geom_core::test_support::fixture_lever(arm), b)
                .expect_err("a short arm refuses");
            let Some((decision, diag)) = err.escalated() else {
                panic!("{arm:e}: an escalation: {err:?}");
            };
            assert_eq!(decision, BooleanDecision::DirectionSense, "{arm:e}");
            assert_eq!(diag.predicate, GermOrderRead::Sense.erased(), "{arm:e}");
            assert_eq!(
                diag.margin.diagnostic_f64_for_error_text().value(),
                Some(arm),
                "{arm:e}: the margin the funnel read"
            );
            let text = err.render(geom_brep::recourse::Reading::Build);
            let ending = geom_core::MarginDiag::value(arm).sized_recourse(
                b,
                geom_core::SizedWords {
                    lever: "make the edges at the corner where the two faces meet span clearly \
                            more than the tolerance",
                    size: "length of the corner's shorter edge",
                    passes: geom_core::SizedPass::NonZero,
                    no_size: None,
                    unreadable: geom_core::UNREADABLE_MARGIN_NOTE,
                    refused: geom_core::RefusedReading::AsShown,
                },
            );
            assert!(
                text.starts_with(
                    "whether two parallel directions at a corner point the same way or opposite \
                     ways is undecided: "
                ) && text.ends_with(&ending),
                "{arm:e}: {text}"
            );
        }
    }

    /// **A direction sense's refusal is on the frame's escalation log**,
    /// its decided zero as its in-band arm (the second review's probe
    /// P3, adopted): each refusal is the funnel's own escalation, beside
    /// the verdict it decided, as `kstats_escalation_channel` pins for the
    /// lever-arm gates, so the log sees every refusal the Boolean raises.
    #[test]
    fn a_direction_senses_refusal_is_on_the_escalation_log() {
        use geom_core::k_stats::Bracket;
        let b = band();
        let u = Vec3::new(1.0, 0.0, 0.0);
        for (arm, decided) in [
            (0.5 * b.zero(), true),
            ((b.zero() + b.escalate()) / 2.0, false),
        ] {
            let bracket = Bracket::open();
            let err = direction_sense(u, u, geom_core::test_support::fixture_lever(arm), b)
                .expect_err("a short arm refuses");
            let log = bracket.finish();
            let BooleanError::Escalated(asked) = err else {
                panic!("{arm:e}: an escalation: {err:?}");
            };
            assert_eq!(
                log.escalations.iter().map(|e| e.source).collect::<Vec<_>>(),
                vec![asked.reading()],
                "{arm:e}: the refusal is the log's escalation"
            );
            assert_eq!(
                log.verdicts
                    .iter()
                    .map(|v| (v.predicate, v.sign))
                    .collect::<Vec<_>>(),
                if decided {
                    vec![(GermOrderRead::Sense.erased(), Sign::Zero)]
                } else {
                    vec![]
                },
                "{arm:e}: a decided zero is the verdict beside it"
            );
        }
    }

    /// The 15.7 sign resolution, mirror-pinned (F3): against a face
    /// with outward normal +z (material below), a direction with
    /// negative z ENTERS material ⇒ In; positive z ⇒ Out; in-plane ⇒
    /// On. Program 15.7's printed IN=+1 would flip the first two — the
    /// suspect side of ch. 15 erratum 4, resolved by derivation.
    #[test]
    fn mirror_check_side_codes() {
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let b = band();
        assert_eq!(
            side_code(
                Vec3::new(0.3, 0.0, -1.0),
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
                n,
                super::NO_CURVATURE(),
                b
            )
            .unwrap(),
            SideCode::In
        );
        assert_eq!(
            side_code(
                Vec3::new(0.3, 0.0, 1.0),
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
                n,
                super::NO_CURVATURE(),
                b
            )
            .unwrap(),
            SideCode::Out
        );
        assert_eq!(
            side_code(
                Vec3::new(1.0, 2.0, 0.0),
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
                n,
                super::NO_CURVATURE(),
                b
            )
            .unwrap(),
            SideCode::On
        );
    }

    pub(super) fn sector(start: [f64; 3], end: [f64; 3], normal: [f64; 3]) -> BoolSector<f64> {
        BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: Vec3::from_array(start),
            end: Vec3::from_array(end),
            start_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)),
            end_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)),
            face: FaceKey::default(),
            at_vertex: StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::from_array(normal),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        }
    }

    /// A sector whose long bound leaves the other's plane by an angle
    /// its short arm leaves in band: the planes' line lies outside it
    /// read at the long bound's reach, where the codes read the whole
    /// sector on one side of the other's plane, and the pair is no
    /// record (the boss inside a hole cut into short arcs either side of
    /// the touch, at the rims' shared vertex). At the arm the line would
    /// read within.
    #[test]
    fn a_sector_wholly_off_the_others_plane_is_no_record() {
        let b = band();
        let arm = 100.0 * b.escalate();
        let theta = b.zero() / (10.0 * arm);
        let reach = 100.0 * b.escalate() / theta;
        let floor = BoolSector {
            carried: None,
            start: Vec3::new(-theta.sin(), -theta.cos(), 0.0),
            end: Vec3::new(-1.0, 0.0, 0.0),
            start_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(reach)),
            end_reach: BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(arm)),
            arm: geom_core::test_support::fixture_lever(arm),
            ..sector([0.0; 3], [0.0; 3], [0.0, 0.0, -1.0])
        };
        let wall = BoolSector {
            carried: None,
            start: Vec3::new(0.0, 0.0, -1.0),
            end: Vec3::new(0.0, -1.0, 0.0),
            start_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(reach)),
            end_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(reach)),
            arm: geom_core::test_support::fixture_lever(reach),
            ..sector([0.0; 3], [0.0; 3], [-1.0, 0.0, 0.0])
        };
        let line = Vec3::new(0.0, -1.0, 0.0);
        assert!(
            !within(&floor, line, false, DeclarationRead::Moot, b).unwrap(),
            "the line reads outside the floor at its long bound's reach"
        );
        let at_the_arm = Margin::levered(
            floor.start.cross(line).dot(floor.tangent().vec()),
            geom_core::test_support::fixture_lever(arm),
        );
        assert_eq!(
            decide(geom_core::test_support::StandIn::Reading, at_the_arm, b).unwrap(),
            Sign::Zero,
            "at the arm"
        );
        let (codes, _) = pair_codes(&floor, &wall, None, b).unwrap();
        assert_eq!(codes, (SideCode::Out, SideCode::Out), "the floor's codes");
        let found = search(&[floor], &[wall], b).unwrap();
        assert!(found.is_empty(), "records: {found:?}");
    }

    /// Two upright faces through the z axis 10° apart, as a tilted
    /// prism's side face meets its neighbour's (`three_solids_on_one_line`):
    /// `a`'s normal at 20°, tipped by `tilt` so its bound down the axis
    /// leaves its plane by `1.23·tilt` at its reach, against `b`'s at 30°.
    fn faces_ten_degrees_apart(tilt: f64) -> (BoolSector<f64>, BoolSector<f64>) {
        let at = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            Vec3::new(c, s, 0.0)
        };
        let down = Vec3::new(0.0, 0.0, -1.0);
        let n_a = at(20.0) + Vec3::new(0.0, 0.0, -tilt);
        let a = BoolSector {
            carried: None,
            start: at(290.0),
            end: down,
            start_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(0.11)),
            end_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(1.23)),
            arm: geom_core::test_support::fixture_lever(0.11),
            ..sector([0.0; 3], [0.0; 3], n_a.normalize().to_array())
        };
        let b = BoolSector {
            carried: None,
            start: down,
            end: at(120.0),
            start_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(1.23)),
            end_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(0.4)),
            arm: geom_core::test_support::fixture_lever(0.4),
            ..sector([0.0; 3], [0.0; 3], at(30.0).to_array())
        };
        (a, b)
    }

    /// **A face tilted within the zero against a face near parallel to it
    /// decides as upright**: `a`'s bound down the axis leaves `a`'s plane
    /// by a quarter of the zero at its reach, and the faces' unit line,
    /// steeper by `1/sin 10° = 5.76`, would read in band against it at
    /// that reach; read off `b`'s plane, as its code reads it, it grazes.
    #[test]
    fn a_tilt_within_the_zero_between_near_parallel_faces_decides_as_upright() {
        let b = band();
        let tilt = 0.2 * b.zero();
        let (ua, ub) = faces_ten_degrees_apart(0.0);
        let (ta, tb) = faces_ten_degrees_apart(tilt);
        let unit = ta.tangent().vec().cross(tb.tangent().vec()).normalize();
        let steep = unit.cross(ta.end).dot(ta.tangent().vec()) * 1.23;
        assert!(
            steep > b.zero(),
            "the unit line reads {steep:e} off the long bound, past the zero {:e}",
            b.zero()
        );
        let rays = |a: &BoolSector<f64>, b_: &BoolSector<f64>| {
            let m = a.tangent().vec().cross(b_.tangent().vec());
            rays_within(Leaned::of_line(m), &[a, b_], DeclarationRead::Moot, b).unwrap()
        };
        let read = |a, b_: BoolSector<f64>| {
            let found = search(&[a], &[b_], b).unwrap_or_else(|e| panic!("refused: {e:?}"));
            found.iter().map(|r| (r.sa, r.sb)).collect::<Vec<_>>()
        };
        let upright = read(ua.clone(), ub.clone());
        assert_eq!(upright.len(), 1, "upright: one record, {upright:?}");
        assert_eq!(read(ta.clone(), tb.clone()), upright, "tilted as upright");
        assert_eq!(rays(&ta, &tb), rays(&ua, &ub), "the rays the germ reads");
    }

    /// Faces `φ` apart about the x axis — `b` the plane z = 0, `a` tipped
    /// about x — and a sector of `a` between the bounds at `θ0` and `θ1`
    /// from +x in `a`'s plane, every reach 1: a bound at `θ` lies
    /// `sin θ sin φ` off `b`'s plane at its far end.
    fn faces_phi_apart(phi: f64, (t0, t1): (f64, f64)) -> (BoolSector<f64>, BoolSector<f64>) {
        let (sp, cp) = phi.sin_cos();
        let w = Vec3::new(0.0, cp, sp);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let at = |t: f64| x * t.cos() + w * t.sin();
        let a = BoolSector {
            carried: None,
            start: at(t0),
            end: at(t1),
            ..sector([0.0; 3], [0.0; 3], [0.0, -sp, cp])
        };
        let (s, c) = 60f64.to_radians().sin_cos();
        let b = sector([c, -s, 0.0], [c, s, 0.0], [0.0, 0.0, 1.0]);
        (a, b)
    }

    /// **A bound in band off the other face's plane never reads a wrong
    /// pair**: a bound a small angle off the line of two faces near
    /// parallel, its far end three zeros off the other's plane, its code
    /// against that face in band. Where the line lies inside the sector
    /// the pair is a record or a typed refusal; where it lies outside, no
    /// record or a typed refusal. The plane-offset reading refuses both at
    /// the line today, where the unit line read the outside case as no
    /// record; a planar body's far vertex refuses first at the vertex–face
    /// pass, so a full Boolean refused it either way.
    #[test]
    fn a_bound_in_band_off_the_others_plane_reads_no_wrong_pair() {
        let b = band();
        let theta = 0.05f64;
        let phi = 3.0 * b.zero() / theta.sin();
        for (what, span, inside) in [
            ("the line inside", (-theta, theta), true),
            ("the line outside", (theta, 3.0 * theta), false),
        ] {
            let (sa, sb) = faces_phi_apart(phi, span);
            let code = sector_code(sa.start, sa.start_reach, &sb, b);
            assert!(
                code.is_err(),
                "{what}: the bound's code reads in band: {code:?}"
            );
            match search(std::slice::from_ref(&sa), std::slice::from_ref(&sb), b) {
                Ok(found) => assert_eq!(
                    found.len(),
                    usize::from(inside),
                    "{what}: the pair's records"
                ),
                Err(BooleanError::Escalated(asked))
                    if matches!(
                        asked.decision(),
                        BooleanDecision::Coincidence(Coincide::Sectors | Coincide::SectorSide, _)
                    ) => {}
                Err(e) => panic!("{what}: refused untyped: {e:?}"),
            }
        }
    }

    /// `within`: interior yes, exterior no, boundary graze counts
    /// non-strictly and not strictly.
    #[test]
    fn within_convex_sector() {
        let s = sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let b = band();
        let mid = Vec3::new(1.0, 1.0, 0.0).normalize();
        assert!(within(&s, mid, true, DeclarationRead::Moot, b).unwrap());
        assert!(
            !within(
                &s,
                Vec3::new(-1.0, -0.5, 0.0),
                false,
                DeclarationRead::Moot,
                b
            )
            .unwrap()
        );
        assert!(
            within(
                &s,
                Vec3::new(1.0, 0.0, 0.0),
                false,
                DeclarationRead::Moot,
                b
            )
            .unwrap()
        );
        assert!(!within(&s, Vec3::new(1.0, 0.0, 0.0), true, DeclarationRead::Moot, b).unwrap());
    }

    /// `sectoroverlap`: strict overlap yes; identical sectors yes;
    /// touch-only bound sharing NO (flows to the ON machinery, not to a
    /// fake coplanar pair).
    #[test]
    fn coplanar_overlap_cases() {
        let b = band();
        let s1 = sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let deep = sector([0.5, 0.5, 0.0], [-0.5, 0.5, 0.0], [0.0, 0.0, 1.0]);
        assert_eq!(
            bounds_overlap(&s1, &deep, b).unwrap(),
            BoundsOverlap::Overlap
        );
        assert_eq!(
            bounds_overlap(&s1, &s1.clone(), b).unwrap(),
            BoundsOverlap::Overlap
        );
        let touch = sector([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        assert_eq!(
            bounds_overlap(&s1, &touch, b).unwrap(),
            BoundsOverlap::Touch
        );
    }

    /// **Two sectors sharing a curved bound direction overlap where one
    /// curve leaves into the other's corner, read off the walls**: at the
    /// origin of the plane `z = 0`, `a` above the arc of radius `big`
    /// about `(0, big)` (to `+y`) and `b` below the arc of radius `small`
    /// about `(0, small)` (from `−y`), both arcs leaving along `+x`. With
    /// `small < big` the tighter arc leaves inside the looser's circle,
    /// into `a`, and the two overlap in the crescent `x²/2big < y <
    /// x²/2small`; swapped, they only touch. The directions alone read
    /// the shared `+x` as a tie either way.
    #[test]
    fn a_crescent_between_circle_bounds_reads_off_their_walls() {
        let b = band();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let arc = |r: f64| BoundCurve {
            carrier: geom::Curve3::circle(
                Point3::new(0.0, r, 0.0),
                z,
                geom_core::Size::fixture(r),
                -y,
            ),
            params: (0.0, core::f64::consts::FRAC_PI_2),
            from: geom_brep::curve_pair::SpanEnd::Start,
            recorded: Vec::new(),
            rims: Vec::new(),
        };
        let carried = |start, end| {
            Some(std::sync::Arc::new(BoundCarriers {
                clear: [false; 2],
                start,
                end,
                face: None,
                at: Point3::new(0.0, 0.0, 0.0),
                arm: None,
                who: (Operand::B, FaceKey::default()),
            }))
        };
        let pair = |big: f64, small: f64| {
            let a = BoolSector {
                carried: carried(Some(arc(big)), None),
                ..sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
            };
            let b_ = BoolSector {
                carried: carried(None, Some(arc(small))),
                ..sector([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0])
            };
            bounds_overlap(&a, &b_, b).unwrap()
        };
        for r in [0.5, 1.0] {
            let leaves = leaving(&arc(r)).1.normalize();
            assert!(
                (leaves - x).norm() < 1e-12,
                "the arc of radius {r} leaves along +x"
            );
        }
        assert_eq!(pair(1.0, 0.5), BoundsOverlap::Overlap, "the crescent");
        assert_eq!(pair(0.5, 1.0), BoundsOverlap::Touch, "swapped: a touch");
    }

    /// **Two copies of one edge, as bounds of two sectors, have no side, read
    /// before any direction of theirs.** `a` is above one spline out of the
    /// origin and `b` below it, each holding a copy that runs its own way. `b`'s
    /// direction for it is turned into `a` by a lean in the band's gap, and by
    /// one far past it. Red where the directions are read: the first refuses
    /// and the second overlaps.
    ///
    /// Where the copies part by a length in the gap the question has no answer,
    /// and the directions give theirs: nothing is refused for the asking.
    #[test]
    fn two_copies_of_one_edge_have_no_side_whatever_their_directions_say() {
        use geom_brep::curve_pair::SpanEnd;
        let b = band();
        let spline = |lift: f64| {
            let control = [[0.0, 0.0], [0.4, 0.0], [0.8, 0.3], [1.0, 0.7]];
            let control = control.map(|[x, y]| Point3::new(x, y, lift * x));
            let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
            let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
            let net = geom::NurbsCurve3::new(knots, control.to_vec(), vec![1.0; 4]).unwrap();
            geom::Curve3::Nurbs(std::sync::Arc::new(net))
        };
        let bound = |carrier, params, from| BoundCurve {
            carrier,
            params,
            from,
            recorded: Vec::new(),
            rims: Vec::new(),
        };
        let carried = |start, end| {
            Some(std::sync::Arc::new(BoundCarriers {
                clear: [false; 2],
                start,
                end,
                face: None,
                at: Point3::new(0.0, 0.0, 0.0),
                arm: None,
                who: (Operand::B, FaceKey::default()),
            }))
        };
        let read = |lean: f64, lift: f64| {
            let own = bound(spline(0.0), (0.0, 1.0), SpanEnd::Start);
            let copy = bound(spline(lift).reversed(), (-1.0, 0.0), SpanEnd::Stop);
            let above = BoolSector {
                carried: carried(Some(own), None),
                ..sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
            };
            let below = BoolSector {
                carried: carried(None, Some(copy)),
                ..sector([0.0, -1.0, 0.0], [1.0, lean, 0.0], [0.0, 0.0, 1.0])
            };
            [
                bounds_overlap(&above, &below, b),
                bounds_overlap(&below, &above, b),
            ]
        };
        for lean in [0.0, 3.0 * b.zero(), 1e-3] {
            for got in read(lean, 0.0) {
                assert_eq!(got.unwrap(), BoundsOverlap::Touch, "a lean of {lean:e}");
            }
        }
        for got in read(0.0, 3.0 * b.zero()) {
            assert!(
                matches!(got, Ok(BoundsOverlap::Tied(_))),
                "in band: {got:?}"
            );
        }
    }

    /// **The curvature charge, on the R1 review's witness.** A HOLE
    /// wall of radius 1 (material outside, so the outward normal points
    /// at the axis) and the direction `(-0.1, 1, 0)/|·|`, a definite
    /// first-order `Exits` (`d̂·n̂ = 0.0995`) that crosses back into the
    /// material before `l = 0.5`. The charge certifies `Out` at its
    /// peak, `0.0995/2`, where the ray is inside the hole.
    #[test]
    fn the_hole_wall_witness_certifies_its_side_near_the_vertex() {
        let b = band();
        let n = OutwardNormal::from_chart(Vec3::new(-1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG);
        let base = geom_core::Point3::new(1.0, 0.0, 0.0);
        let rho = |d: Vec3<f64>, l: f64| {
            let q = base + d.normalize() * l;
            q.x.hypot(q.y)
        };
        let d = Vec3::new(-0.1, 1.0, 0.0);
        assert_eq!(
            side_code(
                d,
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(0.5)),
                n,
                1.0,
                b
            )
            .unwrap(),
            SideCode::Out,
            "a definite slope certifies at slope·lever/2"
        );
        let peak = d.normalize().dot(n.vec()) / 2.0;
        assert!(rho(d, peak) < 1.0, "the certified point is in the hole");
        assert!(rho(d, 0.5) > 1.0, "the arm point has crossed back");
    }

    /// A unit-radius quarter arc at the origin, leaving along `+x` in
    /// the plane `z = 0` and bending toward `bend` (unit, normal to
    /// `+x`): its tangent, and its reach as the departure record's door mints it.
    fn quarter_arc(bend: Vec3<f64>) -> (Vec3<f64>, BoundSupport<f64>) {
        let span = core::f64::consts::FRAC_PI_2;
        let carrier = geom::Curve3::circle(
            geom_core::Point3::origin() + bend,
            Vec3::new(1.0, 0.0, 0.0).cross(bend),
            geom_core::Size::fixture(1.0),
            -bend,
        );
        let extent = geom_brep::edge_extent_inf(&carrier, 0.0, span);
        let tangent = carrier.deriv(0.0);
        let bend = ConicBend::of(&carrier, tangent, carrier.deriv2(0.0), span);
        (
            tangent.normalize() * extent.length(),
            BoundSupport::Conic {
                extent,
                reach: geom_brep::LeverBounds::Exact(extent),
                bend,
                arc: crate::bound_side::ConicArc::on(&carrier, 0.0, span),
            },
        )
    }

    /// **A cylinder-graze divider reads its descended side, in the
    /// pierce** (the split's half is
    /// `splitting::neighborhood::tests::a_cylinder_graze_divider_reads_its_descended_side`).
    /// At an oblique rim's vertex the wall's corner is straight, so the
    /// star cuts it at its bisector, a divider in the wall's tangent plane,
    /// off the wall's ruling where the rim leaves the vertex obliquely
    /// ([`crate::test_support_fixtures::oblique_rim_wall_from`]). The wall's
    /// tangent plane ties the divider at first order, and the pierce reads
    /// it one order down: the wall bends away from its outward normal, so
    /// the divider reads In against that normal and Out against its
    /// reverse, not `On`.
    #[test]
    fn a_cylinder_graze_divider_reads_its_descended_side() {
        let b = band();
        let (body, wall, vertex) =
            crate::test_support_fixtures::oblique_rim_wall_from::<f64>(0.3, 1.0);
        let star =
            crate::star::Star::walk(&body, vertex, &crate::sector_shape::SlitTips::default(), b)
                .unwrap();
        let k = (0..star.bounds.len())
            .find(|&k| !star.bounds[k].real() && star.sectors[k].face == wall)
            .expect("the wall's straight corner holds a divider");
        let StarFace::Tangent(normal) = star.sectors[k].at else {
            panic!("the wall has a tangent plane at the rim")
        };
        let divider = &star.bounds[k];
        for (n, want) in [(normal.vec(), SideCode::In), (-normal.vec(), SideCode::Out)] {
            let (code, tie) = pierce_side(
                divider.dir.get(),
                divider.support(),
                OutwardNormal::from_chart(n, geom_brep::FaceSense::ALONG),
                FaceBend::Plane,
                ChargeLever::Read(NO_CURVATURE()),
                Reading::plain(b),
            )
            .unwrap();
            assert!(tie.is_some(), "n = {n:?}: the divider ties at first order");
            assert_eq!(code, want, "n = {n:?}: descended");
        }
    }

    /// **A divider asks for its face's window only where the section door
    /// takes one**: on a cylinder and a cone, and there a face with no
    /// window has no section. On a plane, which has no section to offer,
    /// and on a sphere, whose section is a circle at any window, the
    /// window is never asked for. It is a read of the whole face, so a
    /// plate's face full of holes would be read once a vertex for nothing.
    #[test]
    fn a_divider_asks_for_a_window_only_on_a_cylinder_and_a_cone() {
        use geom::SurfaceKind::{Cone, Cylinder, Plane, Sphere, Spheroid};
        let b = band();
        let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
        let frame = geom::Frame::new(Point3::origin(), z, x);
        let radius = geom::Radius::fixture(1.0, Tol::witness());
        // A slim cone: a plane square to its side cuts it in an ellipse.
        let half = 0.3_f64;
        let slope = geom::ConeSlope::fixture_half_angle(half);
        let slant = Vec3::new(half.cos(), 0.0, -half.sin());
        let faces = [
            (Plane, plate_top(), Point3::new(0.0, 0.0, 1.0), z),
            (
                Sphere,
                geom::Surface::Sphere { frame, radius },
                Point3::new(1.0, 0.0, 0.0),
                x,
            ),
            (
                Spheroid,
                geom::Surface::Spheroid {
                    frame,
                    radii: geom::SpheroidRadii::fixture(1.0, 1.5, Tol::witness()),
                },
                Point3::new(1.0, 0.0, 0.0),
                x,
            ),
            (
                Cylinder,
                geom::Surface::Cylinder { frame, radius },
                Point3::new(1.0, 0.0, 0.0),
                x,
            ),
            (
                Cone,
                geom::Surface::Cone(geom::Cone::at_apex(frame, slope)),
                Point3::new(half.tan(), 0.0, 1.0),
                slant,
            ),
        ];
        for (kind, surface, at, n) in faces {
            assert_eq!(surface.kind(), kind);
            // Aslant in the tangent plane, off every ruling.
            let dir = (Vec3::unit_y() + n.cross(Vec3::unit_y()) * 0.3).normalize();
            let read = |window: Option<geom_brep::Reach<f64>>| {
                let mut asked = false;
                let arm = geom_brep::ExtentBall::fixture(at, 0.5).lever();
                let section = section_span(
                    &surface,
                    (at, dir, n),
                    (arm, || {
                        asked = true;
                        window
                    }),
                    b,
                );
                (section.is_some(), asked)
            };
            let ball = geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(at, 4.0));
            let takes_one = matches!(kind, Cylinder | Cone);
            assert_eq!(read(Some(ball)), (kind != Plane, takes_one), "{kind:?}");
            assert_eq!(
                read(None),
                (matches!(kind, Sphere | Spheroid), takes_one),
                "{kind:?}, no window"
            );
        }
    }

    /// **The split and the boolean read one edge's side of a plane
    /// alike**, each through its own door on one star bound: the split's
    /// [`crate::plane_side::bound_side`] and the vertex-on-face pass's
    /// [`pierce_side`]. The rim is the oblique wall's closed
    /// ellipse ([`crate::test_support_fixtures::oblique_rim_wall`]), its
    /// two departures along `±y` at the vertex `(1, 0, tan φ)`. Planes
    /// through the vertex square to `y` tie at first order and are read
    /// by the side the rim bends to; tilted ones decide at first order.
    #[test]
    fn the_split_walk_and_the_boolean_read_one_edges_side_alike() {
        let b = band();
        let (body, _, vertex) = crate::test_support_fixtures::oblique_rim_wall(0.3);
        let star =
            crate::star::Star::walk(&body, vertex, &crate::sector_shape::SlitTips::default(), b)
                .unwrap();
        let (mut read, mut descended) = (0, 0);
        for a in (0..12).map(|k| f64::from(k) * core::f64::consts::TAU / 12.0 + 0.05) {
            for lift in [0.0, 0.3, -0.3] {
                let n = Vec3::new(a.cos(), lift, a.sin()).normalize();
                for edge in star.bounds.iter().filter(|e| e.real()) {
                    let split = crate::plane_side::bound_side(
                        &body,
                        edge,
                        geom_brep::ReferenceNormal::of_split_plane(n),
                        |_| Err::<crate::PlaneSide, ()>(()),
                        b,
                    )
                    .unwrap();
                    let dir = edge.dir.get();
                    let boolean = pierce_side(
                        dir,
                        edge.support(),
                        OutwardNormal::from_chart(n, geom_brep::FaceSense::ALONG),
                        FaceBend::Plane,
                        ChargeLever::Read(NO_CURVATURE()),
                        Reading::plain(b),
                    )
                    .unwrap();
                    let want = match split {
                        crate::PlaneSide::Below => SideCode::In,
                        crate::PlaneSide::Above => SideCode::Out,
                        crate::PlaneSide::On => SideCode::On,
                    };
                    assert_eq!(
                        boolean.0, want,
                        "n = {n:?}, departure {dir:?}: the boolean reads {boolean:?}, \
                         the split {split:?}"
                    );
                    read += 1;
                    if boolean.1.is_some() && boolean.0 != SideCode::On {
                        descended += 1;
                    }
                }
            }
        }
        assert_eq!(read, 72, "every plane read at both departures");
        assert!(
            descended >= 8,
            "the planes square to the departures tie and are read one order \
             down ({descended} were)"
        );
    }

    /// **A conic tangent to a face's plane at the vertex reads the side
    /// it bends to, where the first order reads it On.** The arc's far
    /// end stands a whole radius off the plane, on the side it bends
    /// to; its tangent lies in the plane exactly.
    #[test]
    fn a_tangent_arc_reads_the_side_it_bends_to() {
        let b = band();
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        for (bend, want) in [
            (Vec3::new(0.0, 0.0, -1.0), SideCode::In),
            (Vec3::new(0.0, 0.0, 1.0), SideCode::Out),
        ] {
            let (dir, reach) = quarter_arc(bend);
            assert_eq!(
                enters_material(dir, n, reach.lever(), b).unwrap(),
                EntersMaterial::Tangent,
                "the first order ties: {bend:?}"
            );
            assert_eq!(
                side_code(dir, reach, n, NO_CURVATURE(), b).unwrap(),
                want,
                "the sector passes read the side it bends to: {bend:?}"
            );
            assert_eq!(
                pierce_side(
                    dir,
                    reach,
                    n,
                    FaceBend::Plane,
                    ChargeLever::Read(NO_CURVATURE()),
                    Reading::plain(b)
                )
                .map(|(code, on)| (code, on.is_some()))
                .unwrap(),
                (want, true),
                "the arc bending toward {bend:?} reads its side"
            );
        }
        let (dir, reach) = quarter_arc(Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(
            pierce_side(
                dir,
                reach,
                n,
                FaceBend::Plane,
                ChargeLever::Read(NO_CURVATURE()),
                Reading::plain(b)
            )
            .map(|(code, _)| code)
            .unwrap(),
            SideCode::On,
            "an arc in the face's plane is On"
        );
    }

    /// **Every verdict `pierce_side` gives a conic tied with a plane is
    /// true of the arc, sampled** (review row, R1 of PR 4575). Circles
    /// and ellipses through the origin, leaving with a first-order
    /// residue inside the band (none, or most of the band either way)
    /// and bending off `z = 0` by a stated multiple of the band, at
    /// spans short of, at, and past the `π/(2·κ_max)` cap, and from both
    /// ends of an ellipse's axes: an `In` must put a point of the edge
    /// past the escalation band below the plane, an `Out` above it, and
    /// an `On` keep every point within the escalation band. `In` and
    /// `Out` are checked at the witness the derivation names
    /// ([`geom_brep::conic_bend_side`]), found here by sampling.
    #[test]
    fn a_conic_tie_verdict_is_true_of_the_sampled_arc() {
        let b = band();
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let base = geom_core::Point3::origin();
        // A margin that decides definite clears the escalation band
        // (less the sampling's own rounding).
        let cleared = b.escalate() * (1.0 - 1e-6);
        let (mut ins, mut outs, mut ons, mut refused) = (0, 0, 0, 0);
        // (semi-axis along the start's inward normal, the other, span);
        // equal semi-axes are a circle.
        let shapes: &[(f64, f64, f64)] = &[
            (1.0, 1.0, 0.3),
            (1.0, 1.0, core::f64::consts::FRAC_PI_2),
            (1.0, 1.0, 3.0),
            (1.0, 1.0, 6.0),
            (3.0, 1.0, 0.5),
            (3.0, 1.0, 1.5),
            (3.0, 1.0, 3.0),
            (1.0, 3.0, 0.5),
            (1.0, 3.0, 1.5),
            (1.0, 3.0, 3.0),
            (10.0, 0.1, 1.0),
            (0.1, 10.0, 1.0),
        ];
        for &(along_n, along_t, span) in shapes {
            for rho in [0.0, 0.6, -0.6] {
                for q in [0.3, 0.9, 1.5, 3.0, 6.0, 9.0, 10.3, 11.0, 15.0, 30.0, 1e3] {
                    for sense in [1.0, -1.0] {
                        // The arc's own frame: it leaves along `t`,
                        // bending toward `big_n`; `u` points from the
                        // centre to the start.
                        let mk = |beta: f64, cg: f64| {
                            let t = Vec3::new(beta.cos(), 0.0, beta.sin());
                            let sg = (1.0 - cg * cg).max(0.0).sqrt();
                            let big_n = Vec3::new(-beta.sin() * cg, sg, beta.cos() * cg);
                            let u = -big_n;
                            let carrier = if along_n == along_t {
                                geom::Curve3::circle(
                                    base + big_n * along_n,
                                    u.cross(t),
                                    geom_core::Size::fixture(along_n),
                                    u,
                                )
                            } else {
                                geom::Curve3::Ellipse(geom::Ellipse::new(
                                    geom::Frame::new(base + big_n * along_n, u.cross(t), u),
                                    geom_core::Size::fixture(along_n),
                                    geom_core::Size::fixture(along_t),
                                ))
                            };
                            (carrier, big_n)
                        };
                        let (flat, _) = mk(0.0, 1.0);
                        assert!(flat.eval(0.0).distance(base) < 1e-12);
                        assert!(flat.deriv(0.0).normalize().dot(Vec3::new(1.0, 0.0, 0.0)) > 0.999);
                        let samples = 4000;
                        let param = |i: usize| span * i as f64 / samples as f64;
                        let extent_lever = geom_brep::edge_extent_inf(&flat, 0.0, span);
                        let extent = extent_lever.length();
                        // The witness the derivation names, found
                        // independently: the sample at arc length
                        // `l = min(max(extent, b·span), cap)`, `b` the
                        // lesser semi-axis (the least speed) and `cap`
                        // a half turn on a circle, `π/(2·κ_max)` on an
                        // ellipse, with `κ_max` sampled over the whole
                        // carrier.
                        let kmax = (0..=samples)
                            .map(|i| {
                                let t = core::f64::consts::TAU * i as f64 / samples as f64;
                                let (d1, d2) = (flat.deriv(t), flat.deriv2(t));
                                d1.cross(d2).norm() / d1.norm().powi(3)
                            })
                            .fold(0.0f64, f64::max);
                        let cap = if along_n == along_t {
                            core::f64::consts::PI * along_n
                        } else {
                            core::f64::consts::FRAC_PI_2 / kmax
                        };
                        let l = extent.max(along_n.min(along_t) * span).min(cap);
                        // The arc length `l` is found to a step of
                        // `span / samples²`: coarse steps up to the one it
                        // falls in, fine ones within it, so the witness
                        // lands on `l` however short it is beside a step.
                        let walk = |t0: f64, dt: f64, steps: usize, walked: f64| {
                            let mut walked = walked;
                            for i in 1..=steps {
                                let (a, b) = (t0 + dt * (i - 1) as f64, t0 + dt * i as f64);
                                let step = flat.eval(b).distance(flat.eval(a));
                                if walked + step >= l {
                                    return Err((a, step, walked));
                                }
                                walked += step;
                            }
                            Ok(walked)
                        };
                        let dt = span / samples as f64;
                        let t_l = match walk(0.0, dt, samples, 0.0) {
                            Ok(_) => span,
                            Err((t0, _, walked)) => {
                                match walk(t0, dt / samples as f64, samples, walked) {
                                    Ok(_) => t0 + dt,
                                    Err((a, step, walked)) => {
                                        a + dt / samples as f64 * (l - walked) / step
                                    }
                                }
                            }
                        };
                        // The arc's excursion along its own normal at `l`.
                        let depth = (flat.eval(t_l) - base).z;
                        let beta = (rho * b.zero() / extent).asin();
                        let cg = sense * (q * b.zero() / depth).min(1.0);
                        let (carrier, _) = mk(beta, cg);
                        let tangent = carrier.deriv(0.0);
                        let bend = ConicBend::of(&carrier, tangent, carrier.deriv2(0.0), span);
                        let dir = tangent.normalize() * extent;
                        let reach = BoundSupport::Conic {
                            extent: extent_lever,
                            reach: geom_brep::LeverBounds::Exact(extent_lever),
                            bend,
                            arc: crate::bound_side::ConicArc::on(&carrier, 0.0, span),
                        };
                        if enters_material(dir, n, extent_lever, b) != Ok(EntersMaterial::Tangent) {
                            continue;
                        }
                        let heights: Vec<f64> = (0..=samples)
                            .map(|i| (carrier.eval(param(i)) - base).z)
                            .collect();
                        let h_l = (carrier.eval(t_l) - base).z;
                        let lo = heights.iter().copied().fold(f64::INFINITY, f64::min);
                        let hi = heights.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                        let what = format!(
                            "axes ({along_n}, {along_t}), span {span}, rho {rho}, q {q}, \
                             sense {sense}: heights [{lo:e}, {hi:e}], {h_l:e} at l = {l}"
                        );
                        match pierce_side(
                            dir,
                            reach,
                            n,
                            FaceBend::Plane,
                            ChargeLever::Read(NO_CURVATURE()),
                            Reading::plain(b),
                        )
                        .map(|(code, _)| code)
                        {
                            Ok(SideCode::In) => {
                                ins += 1;
                                assert!(
                                    h_l < -cleared,
                                    "In, but the witness is not past the band below: {what}"
                                );
                            }
                            Ok(SideCode::Out) => {
                                outs += 1;
                                assert!(
                                    h_l > cleared,
                                    "Out, but the witness is not past the band above: {what}"
                                );
                            }
                            Ok(SideCode::On) => {
                                ons += 1;
                                assert!(
                                    lo.abs().max(hi.abs()) <= b.escalate(),
                                    "On, but a point leaves the band: {what}"
                                );
                            }
                            Err(BooleanError::Escalated(asked))
                                if matches!(asked.decision(), BooleanDecision::ConicBend) =>
                            {
                                refused += 1
                            }
                            other => panic!("{what}: {other:?}"),
                        }
                    }
                }
            }
        }
        eprintln!("conic tie sweep: In {ins}, Out {outs}, On {ons}, refused {refused}");
        assert!(ins > 0 && outs > 0 && ons > 0 && refused > 0);
    }

    /// **An arc long beside the band whose sagitta stays inside it is
    /// `On`** (review row, R2 of PR 4575): radius 1000, and a span whose
    /// sagitta is a tenth of the band, so the arc is over `10⁴` bands
    /// long. Bending toward the plane's normal it lies in the plane to
    /// the band; a height bound read at its reach refused.
    #[test]
    fn a_long_arc_whose_sagitta_is_in_the_band_is_on() {
        let b = band();
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let r = 1e3;
        let span = (0.2 * b.zero() / r).sqrt();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let carrier = geom::Curve3::circle(
            geom_core::Point3::origin() + z * r,
            x.cross(z),
            geom_core::Size::fixture(r),
            -z,
        );
        let chord = carrier.eval(span).distance(geom_core::Point3::origin());
        let far = (carrier.eval(span) - geom_core::Point3::origin()).z;
        assert!(
            chord > 1e4 * b.zero() && far < b.zero(),
            "the arc is long beside the band (chord {chord:e}) and its far end in it ({far:e})"
        );
        let extent = geom_brep::edge_extent_inf(&carrier, 0.0, span);
        let bend = ConicBend::of(&carrier, carrier.deriv(0.0), carrier.deriv2(0.0), span);
        let dir = carrier.deriv(0.0).normalize() * extent.length();
        assert_eq!(
            pierce_side(
                dir,
                BoundSupport::Conic {
                    extent,
                    reach: geom_brep::LeverBounds::Exact(extent),
                    bend,
                    arc: crate::bound_side::ConicArc::on(&carrier, 0.0, span)
                },
                n,
                FaceBend::Plane,
                ChargeLever::Read(NO_CURVATURE()),
                Reading::plain(b)
            )
            .map(|(code, _)| code)
            .unwrap(),
            SideCode::On,
            "the whole arc lies within the band of the plane"
        );
    }

    /// **A conic tie refuses typed where its bend does not certify a
    /// side** (an arc so short its lift stays in the band, and a spiric
    /// section, whose curvature carries no bound), **and rides a curved
    /// face `On`**: tangent to a hollow sphere of its own radius, it lies
    /// on the face to second order.
    #[test]
    fn a_conic_tie_refuses_where_its_bend_certifies_nothing() {
        let b = band();
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let conic_bend = |r: &Result<SideCode, BooleanError>| {
            matches!(
                r,
                Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), BooleanDecision::ConicBend)
            )
        };
        let (dir, reach) = quarter_arc(Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(
            pierce_side(
                dir,
                reach,
                n,
                FaceBend::ball(Vec3::new(0.0, 0.0, -1.0), 1.0),
                ChargeLever::Read(1.0),
                Reading::plain(b)
            )
            .map(|(code, _)| code)
            .unwrap(),
            SideCode::On,
            "a great arc of a hollow sphere rides it"
        );
        let BoundSupport::Conic { extent, bend, .. } = reach else {
            unreachable!("`quarter_arc` mints a conic reach")
        };
        // The arc's length and extent bounded loosely, but soundly, by
        // a length whose lift `2·sin²(short/2) ≈ short²/2` is a third
        // of the zero band.
        let short = (2.0 * b.zero() / 3.0).sqrt();
        let geom_brep::BendBounds::Planar {
            least,
            reach,
            rise,
            lifts_to,
            ..
        } = bend.bounds
        else {
            unreachable!("a circle's bend is planar")
        };
        let loose = ConicBend {
            bounds: geom_brep::BendBounds::Planar {
                least,
                reach,
                rise,
                arc: short,
                lifts_to,
            },
            ..bend
        };
        let got = pierce_side(
            dir,
            BoundSupport::Conic {
                extent: geom_core::test_support::fixture_lever(short),
                reach: geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(short)),
                bend: loose,
                arc: None,
            },
            n,
            FaceBend::Plane,
            ChargeLever::Read(NO_CURVATURE()),
            Reading::plain(b),
        )
        .map(|(code, _)| code);
        assert!(conic_bend(&got), "a lift inside the band: {got:?}");
        let spiric = BoundSupport::Conic {
            extent,
            reach: geom_brep::LeverBounds::Exact(extent),
            bend: ConicBend {
                bounds: geom_brep::BendBounds::Unbounded,
                ..bend
            },
            arc: None,
        };
        let got = pierce_side(
            dir,
            spiric,
            n,
            FaceBend::Plane,
            ChargeLever::Read(NO_CURVATURE()),
            Reading::plain(b),
        )
        .map(|(code, _)| code);
        assert!(conic_bend(&got), "a spiric tie: {got:?}");
    }

    /// **The charge's separation `Q = s²·R/4`, against the band, at
    /// radii far from 1.** Each row picks the slope `s` that puts `Q`
    /// at a stated multiple of the band, so a charge that reads a
    /// length where it should read `sqrt(band/R)` (or the reverse)
    /// lands on the wrong arm. The rows, and the slip each pins:
    ///
    /// - `Q = 0.3·zero`, a long reach: the near-tangent residue is tied
    ///   on the charge's Zero, although the first-order reading is
    ///   definite at the reach, and read one order down: a face bending
    ///   toward the bound (a hollow) takes it back in (`In`), one
    ///   bending away (a ball) leaves it out (`Out`); a first-order
    ///   reading reads `Out` for both;
    /// - `Q = 0.7·escalate`: the separation is in the band and escalates;
    ///   a charge without the sagitta reads `2Q` and certifies;
    /// - `Q = 1.2·escalate`, a long reach: certifies; a charge read at
    ///   `l*/2` sees `0.75·Q` and escalates;
    /// - `Q = 1.2·escalate`, reach `l*/2`: the reach caps the reading
    ///   at `0.75·Q`, which escalates; an uncapped charge certifies.
    #[test]
    fn the_charge_resolves_the_slope_against_the_band_at_every_radius() {
        let charge_escalated = |r: Result<SideCode, BooleanError>| {
            matches!(r, Err(BooleanError::Escalated(diag))
                if diag.predicate == BoundSideRead::SectorSideCurved.erased())
        };
        let b = band();
        let n = OutwardNormal::from_chart(Vec3::new(-1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG);
        let (zero, esc) = (b.zero(), b.escalate());
        for r in [0.01_f64, 100.0] {
            // The direction with `d̂·n̂ = s` (an `Exits`), the peak `l*`.
            let at = |q: f64| {
                let s = (4.0 * q / r).sqrt();
                (Vec3::new(-s, (1.0 - s * s).sqrt(), 0.0), s * r / 2.0)
            };
            let code = |q: f64, reach_over_peak: f64| {
                let (d, peak) = at(q);
                side_code(
                    d,
                    BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(
                        peak * reach_over_peak,
                    )),
                    n,
                    r,
                    b,
                )
            };
            // The residue: the reach is long enough that the first-order
            // reading itself is definite (`s·reach ≥ escalate`).
            let (d, peak) = at(0.3 * zero);
            let long = 2.0 * esc / (4.0 * 0.3 * zero / r).sqrt() / peak;
            assert!(
                long > 1.0,
                "R = {r}: the residue row's reach is past the peak"
            );
            let residue = |gradient: Vec3<f64>| {
                datum_code(
                    d,
                    BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(
                        peak * long,
                    )),
                    FaceDatum::of_face(n, FaceBend::ball(gradient, r), ChargeLever::Read(r)),
                    b,
                )
            };
            assert_eq!(
                residue(-n.vec()).unwrap(),
                SideCode::In,
                "R = {r}: a slope inside 2·sqrt(zero/R) is read one order down: a hollow \
                 takes the bound back in"
            );
            assert_eq!(
                residue(n.vec()).unwrap(),
                SideCode::Out,
                "R = {r}: a slope inside 2·sqrt(zero/R) is read one order down: a ball \
                 leaves the bound out"
            );
            assert!(
                charge_escalated(code(0.7 * esc, 4.0)),
                "R = {r}: a separation in the band escalates"
            );
            assert_eq!(
                code(1.2 * esc, 4.0).unwrap(),
                SideCode::Out,
                "R = {r}: a separation past the band certifies at the peak"
            );
            assert!(
                charge_escalated(code(1.2 * esc, 0.5)),
                "R = {r}: a reach short of the peak caps the reading"
            );
        }
        // A plane takes no charge: the shallowest of these is the truth.
        let (d, peak) = {
            let s = (4.0 * 0.3 * zero / 0.01).sqrt();
            (Vec3::new(-s, (1.0 - s * s).sqrt(), 0.0), s * 0.01 / 2.0)
        };
        assert_eq!(
            side_code(
                d,
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(peak * 1e6)),
                n,
                NO_CURVATURE::<f64>(),
                b
            )
            .unwrap(),
            SideCode::Out,
            "against a plane the first-order reading is the truth"
        );
    }

    /// **A tie the charge made refuses what its descent leaves
    /// unresolved, never reading `On`.** A bound rising at `1.5·escalate`
    /// off a face charged at a unit lever: its first order is decided,
    /// its charge Zero. Against a spline face (no certified bend), a
    /// straight chord and a straight bisector each refuse
    /// `CurvedSectorSideUnsupported` on the charge's Zero, as does a
    /// bisector of no certified bend against a ball; handed to a cone,
    /// each hands nothing and the charge's refusal. Red if the descent's
    /// `Uncertified` is read `On` as a first-order tie's is.
    #[test]
    fn a_charge_tie_refuses_a_descent_that_reads_no_side() {
        let b = band();
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let s = 1.5 * b.escalate();
        let d = Vec3::new((1.0 - s * s).sqrt(), 0.0, s);
        let o = Point3::origin();
        let arm = geom_core::test_support::fixture_lever(1.0);
        let fitted = FaceDatum::of_face(n, FaceBend::Fitted, ChargeLever::Read(1.0));
        let ball = FaceDatum::of_face(n, FaceBend::ball(n.vec(), 1.0), ChargeLever::Read(1.0));
        for (what, reach, face) in [
            (
                "a chord on a spline face",
                BoundSupport::Chord {
                    base: o,
                    far: o + d,
                },
                fitted,
            ),
            (
                "a bisector on a spline face",
                BoundSupport::straight_bisector(arm),
                fitted,
            ),
            (
                "an uncertified bisector on a ball",
                BoundSupport::Bisector {
                    arm,
                    bend: None,
                    run: None,
                    reach: crate::bound_side::DividerReach::Over(geom_brep::LeverBounds::Exact(
                        arm,
                    )),
                },
                ball,
            ),
        ] {
            let got = datum_code(d, reach, face, b);
            assert!(
                matches!(
                    got,
                    Err(BooleanError::CurvedSectorSideUnsupported {
                        verdict: geom_brep::recourse::Refused::Zero(_),
                    })
                ),
                "{what}: {got:?}"
            );
            let (given, on) =
                given_side_read(d, reach, face, Reading::plain(b), Unparted::OnTheFace);
            assert!(
                given.is_none()
                    && matches!(
                        on.map(|on| on.corner_on(b)),
                        Some(super::super::CornerOn::Refused(
                            BooleanError::CurvedSectorSideUnsupported { .. }
                        ))
                    ),
                "{what}: handed {given:?}"
            );
        }
    }

    /// **A tie the charge made reads its side by its jet, standing on a
    /// decided parting.** A bisector rising at `s = sqrt(zero)` off a
    /// unit ball charged at a unit lever (its charge `zero/4`, Zero), its
    /// own bend `rel` past the ball's normal section, read at the unit
    /// arm:
    ///
    /// - `rel = −s`: the parting `−s/2` is decided below and the jet
    ///   `s/2` above, so the bound leaves `Out`. Red if the charge tie
    ///   descends by its parting alone (`In`).
    /// - `rel = −2s`: the jet is `0`, the bound back on the face at the
    ///   arm, `Returned`: handed to a cone, `Nothing` hands nothing and
    ///   `OnTheFace` the face. Red if the charge tie's zero jet rides
    ///   (`Nothing` would hand the face).
    /// - `rel = 0`, an osculating bisector: the parting is Zero, and the
    ///   jet would be the rise alone, `Out`, against an order it does not
    ///   read; it refuses on the charge.
    #[test]
    fn a_charge_tie_reads_its_jet_on_a_decided_parting() {
        let b = band();
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let s = b.zero().sqrt();
        assert!(
            s * s / 4.0 < b.zero() && s / 2.0 > 10.0 * b.escalate(),
            "the charge is Zero, and the parting and the jet are decided"
        );
        let d = Vec3::new((1.0 - s * s).sqrt(), 0.0, s);
        let face = FaceDatum::of_face(n, FaceBend::ball(n.vec(), 1.0), ChargeLever::Read(1.0));
        let section = face.bend.section(d, n.vec()).unwrap();
        let bisector = |rel: f64| BoundSupport::Bisector {
            arm: geom_core::test_support::fixture_lever(1.0),
            reach: crate::bound_side::DividerReach::Over(geom_brep::LeverBounds::Exact(
                geom_core::test_support::fixture_lever(1.0),
            )),
            bend: Some(n.vec() * (section + rel)),
            run: None,
        };
        assert_eq!(
            datum_code(d, bisector(-s), face, b).unwrap(),
            SideCode::Out,
            "a parting below, a jet above"
        );
        let returned = bisector(-2.0 * s);
        let read = bound_read(d, returned, face, Reading::plain(b)).unwrap();
        assert_eq!(read.code, SideCode::On, "a jet within the zero band");
        assert!(
            read.tie
                .is_some_and(|tie| matches!(tie, BoundTie::Read(on) if on.by == crate::bound_side::TiedBy::Charge)),
            "tied on the charge"
        );
        for (unparted, want) in [
            (Unparted::Nothing, None),
            (Unparted::OnTheFace, Some(Sign::Zero)),
        ] {
            assert_eq!(
                given_side(d, returned, face, Reading::plain(b), unparted),
                want,
                "{unparted:?}: a jet back on the face at the arm"
            );
        }
        let got = datum_code(d, bisector(0.0), face, b);
        assert!(
            matches!(got, Err(BooleanError::CurvedSectorSideUnsupported { .. })),
            "an osculating bisector: {got:?}"
        );
    }

    /// **A declared-`Tangent` sector pair's second-order side escalates
    /// as the side it reads, with no declaration**, on a real raise: a
    /// unit sphere's sector against a plane it touches, read over an arm
    /// at which the relative curvature's sagitta lies in the band. The
    /// arm clears its gate, so the reading refuses; the pair is declared
    /// already, so the refusal names which way the face curves away from
    /// the other, the move that decides it and the tolerance, and no
    /// declaration.
    #[test]
    fn a_tangent_pair_side_escalates_as_the_side_it_reads() {
        // At the least ε only the tolerance the bend gives stands down.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "a_tangent_pair_side_escalates_as_the_side_it_reads",
        );
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let (p, d) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let floor = crate::test_support_fixtures::plane(
            &[p, Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0)],
            Tol::witness(),
        );
        let accel = |s| geom_brep::implicit_graph_acceleration(s, p, d, n.vec());
        let arm = (2.0 * mid / (accel(&ball) - accel(&floor)).abs()).sqrt();
        let err = tangent_relative_side(
            &ball,
            &floor,
            n,
            p,
            d,
            (
                SecondArm::<f64>::fixture(arm, d),
                geom_core::test_support::fixture_lever(1.0),
            ),
            DeclarationRead::Spent(GlueClass::Tangent),
            b,
        )
        .expect_err("an in-band sagitta escalates the reading");
        let Some((decision, diag)) = err.escalated() else {
            panic!("the reading escalates: {err:?}");
        };
        assert_eq!(
            decision,
            BooleanDecision::Coincidence(
                Coincide::TangentSide,
                DeclarationRead::Spent(GlueClass::Tangent)
            )
        );
        assert_eq!(diag.predicate, geom_brep::EntersRead::SectorOrder2.erased());
        let text =
            BooleanError::escalated_on(decision, diag).render(geom_brep::recourse::Reading::Build);
        assert!(
            text.starts_with(
                "which way a face of one solid curves away from a face of the other that it \
                 touches is undecided: "
            ) && text.contains(
                "Recourse: make one face clearly curve away from the other where they touch, or \
                 make both curve alike there"
            ) && !text.contains("declare"),
            "{text}"
        );
        assert_eq!(
            text.contains(
                "make both curve alike there, or, if this difference in bend is intended, \
                 tighten the tolerance"
            ),
            offers,
            "{text}"
        );
        assert_eq!(text.contains("tighten the tolerance"), offers, "{text}");
    }

    /// **A lever arm gate escalates as its own decision, on a real
    /// raise**: a bound read over a curved edge whose extent lies in the
    /// band reaches `geom_brep::EntersRead::Enters`'s arm rung before any side is
    /// read. The refusal names the arm's question and its lever, quotes
    /// the departure from the face the arm meters (the edge at 45°, so
    /// `extent/√2`), offers the tolerance that departure gives, which
    /// decides the side as well as the arm, and no declaration: no face
    /// pair names an edge's length. An extent that decides zero is the
    /// same decision's band-decided arm: it quotes its departure's
    /// decided margin and offers the tolerance it gives, not a kernel
    /// bug. A clear extent reads the side, and the same routing sends
    /// that reading's escalation to the coincidence it is, which no
    /// declaration is read ahead of.
    #[test]
    fn a_lever_arm_gate_escalates_as_its_own_decision() {
        use super::super::{Coincide, LeverArm};
        use test_utils::refusal::{recourse_markers, stage_prefixes, subjectless_escalations};
        // At the least ε the in-band extents' offers (their text and
        // value) stand down; the routing, the quotes and the zero arm run.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "a_lever_arm_gate_escalates_as_its_own_decision",
        );
        let b = band();
        let (z, e) = (b.zero(), b.escalate());
        let mid = (z + e) / 2.0;
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let departure = |extent: f64| Vec3::new(1.0, 0.0, 1.0).normalize().dot(n.vec()) * extent;
        let err = side_code(
            Vec3::new(1.0, 0.0, 1.0),
            BoundSupport::Extent(geom_core::test_support::fixture_lever(mid)),
            n,
            NO_CURVATURE(),
            b,
        )
        .expect_err("an in-band extent escalates the arm gate");
        let Some((decision, diag)) = err.escalated() else {
            panic!("the arm gate escalates: {err:?}");
        };
        assert_eq!(decision, BooleanDecision::LeverArm(LeverArm::SectorSide));
        // The arm re-quotes the rise only where it offers a tolerance; at
        // the least ε no offer stands and the arm keeps its own escalation.
        assert_eq!(
            diag.predicate,
            if offers {
                SectorUnaskedRead::EntersRise.erased()
            } else {
                geom_brep::EntersRead::EntersArm.erased()
            }
        );
        let text =
            BooleanError::escalated_on(decision, diag).render(geom_brep::recourse::Reading::Build);
        assert_eq!(recourse_markers(&text), 1, "{text}");
        assert!(
            subjectless_escalations(&text).is_empty() && stage_prefixes(&text, &[]).is_empty(),
            "{text}"
        );
        assert!(
            text.starts_with(
                "whether an edge at a corner is long enough to read which side of a face it \
                 leaves on is undecided: "
            ) && text.contains(
                "Recourse: make the edges at the corner where the two faces meet span clearly \
                 more than the tolerance"
            ) && !text.contains("declare"),
            "{text}"
        );
        if offers {
            assert!(
                text.contains(
                    "span clearly more than the tolerance, or, if this edge's length or rise is \
                     intended, tighten the tolerance below "
                ) && geom_core::test_support::offered_tolerance(&text).is_some_and(|offered| {
                    geom_core::test_support::is_told_offer_of(offered, departure(mid) / (e / z))
                }),
                "{text}"
            );
        } else {
            assert!(!text.contains("tighten the tolerance"), "{text}");
        }
        // The decided-zero arm: an extent inside the zero band.
        let short = 0.5 * z;
        let err = side_code(
            Vec3::new(1.0, 0.0, 1.0),
            BoundSupport::Extent(geom_core::test_support::fixture_lever(short)),
            n,
            NO_CURVATURE(),
            b,
        )
        .expect_err("a zero-band extent refuses the arm gate");
        let text = err.render(geom_brep::recourse::Reading::Build);
        // The arm re-quotes the rise it meters only where it offers a
        // tolerance to decide both (D4 ¶4's floor withholds one); else it
        // keeps its own margin. Either way the offer obeys the floor.
        let quoted = if b.offer_deciding(short).is_some() {
            departure(short)
        } else {
            short
        };
        let ending = geom_core::MarginDiag::value(quoted).sized_recourse(
            b,
            geom_core::SizedWords {
                lever: "make the edges at the corner where the two faces meet span clearly more \
                        than the tolerance",
                size: "edge's length or rise",
                passes: geom_core::SizedPass::Positive,
                no_size: None,
                unreadable: geom_core::UNREADABLE_MARGIN_NOTE,
                refused: geom_core::RefusedReading::AsShown,
            },
        );
        assert!(
            matches!(
                err.escalated(),
                Some((BooleanDecision::LeverArm(LeverArm::SectorSide), _))
            ) && text.contains(&format!("margin {quoted:e} lies within the zero band"))
                && text.ends_with(&ending)
                && !text.contains("kernel bug"),
            "{text}"
        );
        // A bound in the face's plane departs by exactly zero, which reads
        // `On` at every tolerance that decides the arm: the arm binds, and
        // the refusal quotes the edge's length under the arm's own name
        // (the coincfr4 review's in-plane pose).
        let err = side_code(
            Vec3::new(1.0, 0.0, 0.0),
            BoundSupport::Extent(geom_core::test_support::fixture_lever(mid)),
            n,
            NO_CURVATURE(),
            b,
        )
        .expect_err("an in-band extent escalates the arm gate");
        let Some((decision, diag)) = err.escalated() else {
            panic!("the arm gate escalates: {err:?}");
        };
        assert_eq!(decision, BooleanDecision::LeverArm(LeverArm::SectorSide));
        assert_eq!(diag.predicate, geom_brep::EntersRead::EntersArm.erased());
        let text =
            BooleanError::escalated_on(decision, diag).render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains(&format!("margin {mid:e} lies inside the ambiguity band")),
            "{text}"
        );
        if offers {
            assert!(
                text.contains(
                    "if this edge's length or rise is intended, tighten the tolerance below "
                ) && geom_core::test_support::offered_tolerance(&text).is_some_and(|offered| {
                    geom_core::test_support::is_told_offer_of(offered, mid / (e / z))
                }),
                "{text}"
            );
        } else {
            assert!(!text.contains("tighten the tolerance"), "{text}");
        }
        // The reading's own escalation, over a clear extent: a direction
        // in band off the face's plane is the coincidence it names.
        let err = side_code(
            Vec3::new(1.0, 0.0, mid),
            BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)),
            n,
            NO_CURVATURE(),
            b,
        )
        .expect_err("an in-band elevation escalates the reading");
        assert!(
            matches!(
                err,
                BooleanError::Escalated(asked) if matches!(asked.decision(), BooleanDecision::Coincidence(
                        Coincide::SectorSide,
                        DeclarationRead::Moot
                    ))
            ),
            "{err:?}"
        );
    }

    /// A pair whose normals agree at the shorter arm is a
    /// near-coincidence, and goes to the coincidence lump as one, every
    /// code On: a face with a 1 mm edge on the other face's plane and a
    /// 10 m edge dipping `500·ε` below it. Read at its far vertex, the
    /// long edge is In, and a record carrying that code beside the short
    /// edge's On is half a crossing that no germ pairing closes (the
    /// corner witness in `tests/contact9_side_codes.rs` refused as an
    /// invariant that way).
    #[test]
    fn a_pair_parallel_at_a_short_arm_goes_to_the_lump_as_a_coincidence() {
        let dip = 500.0 * Tol::witness().eps();
        let o = Point3::new(0.0, 0.0, 0.0);
        let chord = |v: [f64; 3]| BoundSupport::Chord {
            base: o,
            far: Point3::from_array(v),
        };
        let (a, b) = ([10.0, 1.0, -dip], [0.2e-3, 1e-3, 0.0]);
        let (va, vb) = (Vec3::from_array(a), Vec3::from_array(b));
        let tilted = BoolSector {
            carried: None,
            start: vb.normalize(),
            end: va.normalize(),
            start_reach: chord(b),
            end_reach: chord(a),
            at_vertex: StarFace::Tangent(OutwardNormal::from_chart(
                -va.cross(vb).normalize(),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(vb.norm()),
            ..sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
        };
        let top = BoolSector {
            carried: None,
            start_reach: chord([10.0, 0.0, 0.0]),
            end_reach: chord([0.0, 10.0, 0.0]),
            arm: geom_core::test_support::fixture_lever(10.0),
            ..sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
        };
        let recs = search_glued(&[tilted], &[top], band()).unwrap();
        assert_eq!(recs.len(), 1, "the sectors overlap");
        let on = (SideCode::On, SideCode::On);
        assert_eq!((recs[0].sa, recs[0].sb), (on, on), "a coincidence record");
    }

    /// The generic pair search on two orthogonal quarter-sector fans:
    /// records carry transition codes.
    /// An arc short of a half-turn carries a run and a reflex one does
    /// not, at a chord as short as the crescent's short arcs: a reflex
    /// arc through both ends of another, tangent to it within the band
    /// at its reach, parts from it by up to `4R²θ/c` across the turn.
    #[test]
    fn only_an_arc_of_at_most_a_half_turn_carries_a_run() {
        use core::f64::consts::{PI, TAU};
        let r = 0.1;
        for (turn, carries) in [
            (0.3, true),
            (PI - 0.01, true),
            (PI + 0.01, false),
            (TAU - 1e-3, false),
        ] {
            let dir = Vec3::new(0.0, 1.0, 0.0);
            let far = Vec3::new(r - r * turn.cos(), r * turn.sin(), 0.0);
            assert_eq!(
                within_half_turn(dir, far, band()).unwrap(),
                carries,
                "an arc of turn {turn}"
            );
        }
    }

    #[test]
    fn pair_search_generic_crossing() {
        // A-sector in the xy-plane (normal +z), sweeping +x → +y CCW
        // around +z; B-sector in the zx-plane (normal +y), sweeping
        // +z → +x CCW around +y. They share the boundary ray +x.
        let a = sector([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let bsec = sector([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let recs = search(&[a], &[bsec], band()).unwrap();
        assert_eq!(recs.len(), 1);
        let r = recs[0];
        // A's start (+x) lies in B's face plane: On; A's end (+y) has
        // dot(+y, n_b=+y) > 0: Exits ⇒ Out. B's start (+z): dot with
        // n_a=+z > 0 ⇒ Out; B's end (+x): On.
        assert_eq!(r.sa, (SideCode::On, SideCode::Out));
        assert_eq!(r.sb, (SideCode::Out, SideCode::On));
    }

    // -----------------------------------------------------------------
    // The second-order Tangent lump (M9-3 PR-A item 4): three-outcome
    // honest on the existing `geom_brep::EntersRead::SectorOrder2` rows, driven on
    // raw carriers through the DEV-1 locus.
    // -----------------------------------------------------------------

    fn plate_top() -> geom::Surface<f64> {
        crate::fixtures::plane_surface(
            geom_core::Point3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    }

    /// A ball over the fixtures' plate and cylinders: their verdicts are
    /// exact, so the extent only has to enclose them.
    fn fixture_reach() -> geom_brep::ExtentBall<f64> {
        geom_brep::ExtentBall::fixture(geom_core::Point3::new(2.0, 0.5, 1.0), 4.0)
    }

    /// A sector's two bounds at the fixtures' touch, both reaching
    /// `reach`: one along the shared ruling (y), one across it (x).
    fn fixture_bounds(reach: f64) -> LumpBounds<f64> {
        let lever = geom_core::test_support::fixture_lever(reach);
        (
            [
                (Vec3::new(0.0, 1.0, 0.0), lever),
                (Vec3::new(1.0, 0.0, 0.0), lever),
            ],
            Ok(SecondArm::<f64>::fixture(reach, Vec3::new(1.0, 0.0, 0.0))),
        )
    }

    /// A y-axis cylinder at height `zc`, radius `r`.
    fn y_cyl(zc: f64, r: f64) -> geom::Surface<f64> {
        geom::Surface::Cylinder {
            frame: geom::Frame::new(
                geom_core::Point3::new(2.0, 0.0, zc),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        }
    }

    /// A cylinder resting ON a plate top (external tangency along the
    /// ruling): the wall sector definitely curves AWAY from the
    /// plate's material ⇒ Out; the mirrored question (the plate's
    /// sector against the cylinder's material) is Out too.
    #[test]
    fn tangent_lump_external_tangency_is_out_both_ways() {
        let b = band();
        let p = geom_core::Point3::new(2.0, 0.5, 1.0);
        // The plate top's outward normal at the touch: +z.
        let plate_out =
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let lump = tangent_lump(
            &y_cyl(1.5, 0.5),
            &plate_top(),
            fixture_reach(),
            plate_out,
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, -1.0), geom_brep::FaceSense::ALONG),
            p,
            super::super::BooleanOp::Union,
            Operand::B,
            FaceKey::default(),
            fixture_bounds(0.5),
            geom_core::test_support::fixture_lever(0.5),
            None,
            None,
            DeclarationRead::Spent(GlueClass::Tangent),
            b,
        )
        .unwrap();
        assert_eq!(lump, SideCode::Out);
        // The cylinder wall's outward normal at the bottom ruling: -z
        // (radially away from the axis, solid wall).
        let wall_out =
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, -1.0), geom_brep::FaceSense::ALONG);
        let lump = tangent_lump(
            &plate_top(),
            &y_cyl(1.5, 0.5),
            fixture_reach(),
            wall_out,
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG),
            p,
            super::super::BooleanOp::Union,
            Operand::A,
            FaceKey::default(),
            fixture_bounds(0.5),
            geom_core::test_support::fixture_lever(0.5),
            None,
            None,
            DeclarationRead::Spent(GlueClass::Tangent),
            b,
        )
        .unwrap();
        assert_eq!(lump, SideCode::Out);
    }

    /// Internal tangency with the sector INSIDE the other body's
    /// material (a thin solid cylinder internally tangent inside a
    /// fat one): the thin wall curves definitely INTO the fat one's
    /// material ⇒ In.
    #[test]
    fn tangent_lump_nested_internal_tangency_is_in() {
        let b = band();
        // Fat solid cylinder r=0.5 about (x=2, z=1.5); thin r=0.25
        // about (x=2, z=1.25); both touch z=1 at the shared ruling.
        let p = geom_core::Point3::new(2.0, 0.5, 1.0);
        let fat_out =
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, -1.0), geom_brep::FaceSense::ALONG);
        let lump = tangent_lump(
            &y_cyl(1.25, 0.25),
            &y_cyl(1.5, 0.5),
            fixture_reach(),
            fat_out,
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, -1.0), geom_brep::FaceSense::ALONG),
            p,
            super::super::BooleanOp::Union,
            Operand::A,
            FaceKey::default(),
            fixture_bounds(0.25),
            geom_core::test_support::fixture_lever(0.25),
            None,
            None,
            DeclarationRead::Spent(GlueClass::Tangent),
            b,
        )
        .unwrap();
        assert_eq!(lump, SideCode::In);
        // At an exact second-order zero the two outward normals AGREE
        // here, so the osculating residue lumps as a continuation does,
        // not as the opposed contact the external pair below lumps as.
        let zero_arm = (b.zero() * 0.5).sqrt();
        let at_zero = tangent_lump(
            &y_cyl(1.25, 0.25),
            &y_cyl(1.5, 0.5),
            fixture_reach(),
            fat_out,
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, -1.0), geom_brep::FaceSense::ALONG),
            p,
            super::super::BooleanOp::Union,
            Operand::A,
            FaceKey::default(),
            fixture_bounds(zero_arm),
            geom_core::test_support::fixture_lever(zero_arm),
            None,
            None,
            DeclarationRead::Spent(GlueClass::Tangent),
            b,
        )
        .unwrap();
        let aligned = super::super::tables::posture_lump(
            super::super::BooleanOp::Union,
            Operand::A,
            super::super::tables::LumpPosture::Aligned,
        );
        let opposed = super::super::tables::posture_lump(
            super::super::BooleanOp::Union,
            Operand::A,
            super::super::tables::LumpPosture::Opposed,
        );
        assert_ne!(
            aligned, opposed,
            "the fixture's op tells the two senses apart"
        );
        assert_eq!(
            at_zero, aligned,
            "an aligned exact zero lumps by its senses"
        );
    }

    /// Three-outcome honesty on the metered row: the SAME external
    /// tangency at three lever arms — definite (Out), in-band
    /// (escalates, an osculating pair is a sliver at this ε), and
    /// exactly-zero displacement (the isolated osculating residue, its
    /// opposed senses the Eq. 15.3 minus-lump, In for a Union A-sector).
    #[test]
    fn tangent_lump_is_three_outcome_honest_on_the_arm() {
        let b = band();
        let p = geom_core::Point3::new(2.0, 0.5, 1.0);
        let plate_out =
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let lump_at = |bounds: [(Vec3<f64>, geom_core::Lever<f64>); 2],
                       second: Result<SecondArm<f64>, BooleanError>,
                       arm: f64| {
            tangent_lump(
                &y_cyl(1.5, 0.5),
                &plate_top(),
                fixture_reach(),
                plate_out,
                OutwardNormal::from_chart(Vec3::new(0.0, 0.0, -1.0), geom_brep::FaceSense::ALONG),
                p,
                super::super::BooleanOp::Union,
                Operand::A,
                FaceKey::default(),
                (bounds, second),
                geom_core::test_support::fixture_lever(arm),
                None,
                None,
                DeclarationRead::Spent(GlueClass::Tangent),
                b,
            )
        };
        let lump = |second: Result<SecondArm<f64>, BooleanError>, arm: f64| {
            lump_at(fixture_bounds(arm).0, second, arm)
        };
        let x = Vec3::new(1.0, 0.0, 0.0);
        let run = |arm: f64| lump(Ok(SecondArm::<f64>::fixture(arm, x)), arm);
        // sagitta = kappa_rel * arm^2 / 2 = arm^2 (kappa_rel = 2
        // here), so the arms are derived from the run's band and the
        // three rows hold at every sampled ε.
        assert_eq!(run(0.5).unwrap(), SideCode::Out);
        let inband_arm = (b.zero() * b.escalate()).sqrt().sqrt();
        match run(inband_arm) {
            Err(BooleanError::Escalated(diag)) => {
                assert_eq!(diag.predicate, geom_brep::EntersRead::SectorOrder2.erased());
            }
            other => panic!("an in-band sagitta must escalate: {other:?}"),
        }
        let zero_arm = (b.zero() * 0.5).sqrt();
        assert_eq!(run(zero_arm).unwrap(), SideCode::In);
        let lever = geom_core::test_support::fixture_lever;
        let beside = |arm: f64| SideArm::Beside {
            near: lever(arm),
            far: lever(arm),
        };
        let sides = |runs: [SideArm<f64>; 2]| Ok(SecondArm::Sides { across: x, runs });
        // Each bound reads the run on its own side of the ruling, not the
        // greater side's: across the ruling along +x the side is in band,
        // along −x it shows.
        let toward = |dir: Vec3<f64>| [(Vec3::new(0.0, 1.0, 0.0), lever(1.0)), (dir, lever(1.0))];
        let short_then_long = sides([beside(inband_arm), beside(0.5)]);
        assert!(
            matches!(
                lump_at(toward(x), short_then_long.clone(), 0.5),
                Err(BooleanError::Escalated(..))
            ),
            "the bound along +x reads its own side's run, in band"
        );
        assert_eq!(
            lump_at(toward(-x), short_then_long, 0.5).unwrap(),
            SideCode::Out,
            "the bound along −x reads its own side's run, which shows"
        );
        // A side the faces do not both run on reads no second order: a
        // bound there is not decided by the touch. The lump holds it On
        // as an interim, so a sector whose bounds are all there lumps on
        // its senses, as an exact zero does.
        let diagonal = Vec3::new(1.0, 1.0, 0.0);
        assert_eq!(
            lump_at(
                [(x, lever(1.0)), (diagonal, lever(1.0))],
                sides([SideArm::Zero, beside(0.5)]),
                0.5
            )
            .unwrap(),
            SideCode::In,
            "a sector whose touch decides neither bound lumps on its senses (interim)"
        );
        assert_eq!(
            lump_at(
                [(x, lever(1.0)), (-x, lever(1.0))],
                sides([SideArm::Zero, beside(0.5)]),
                0.5
            )
            .unwrap(),
            SideCode::Out,
            "the bound the touch decides gives the side"
        );
        // A run whose near end is in band escalates however long its far
        // end.
        let apart = SideArm::Beside {
            near: lever(inband_arm),
            far: lever(0.5),
        };
        assert!(
            matches!(
                lump(sides([apart, apart]), 0.5),
                Err(BooleanError::Escalated(..))
            ),
            "a run whose near end is in band escalates however long its far end"
        );
        // A run whose near end reads no sagitta and whose far end shows one
        // does not say which: refused typed.
        let straddles = SideArm::Beside {
            near: lever(zero_arm),
            far: lever(0.5),
        };
        assert!(
            matches!(
                lump(sides([straddles, straddles]), 0.5),
                Err(BooleanError::TangencyUnsupported)
            ),
            "a run whose sagitta shows at its far end alone"
        );
        // A run that does not read: refused typed, no bound's reach
        // standing in.
        let unread = super::super::GluedRun::Unread;
        assert!(
            matches!(
                lump(
                    SecondArm::of(Some(unread), DeclarationRead::Spent(GlueClass::Tangent)),
                    0.5
                ),
                Err(BooleanError::TangencyUnsupported)
            ),
            "a pair whose run off its locus does not read refuses typed"
        );
        // The stand-in where no run is read (no kept locus, or faces that
        // share no length of it): each bound at its own reach.
        assert_eq!(lump(Ok(SecondArm::OwnReach), 0.5).unwrap(), SideCode::Out);
    }

    /// **A sector that no bound shows off the other face is on the side the
    /// glue recorded**, whatever the op and the sector's own sense: a side of
    /// the carrier's implicit form, so of the material by the face's sense. The
    /// record is not asked where the touch does not decide a bound: the sector
    /// lumps on its senses, which part by op.
    #[test]
    fn a_sector_on_a_touch_throughout_lumps_on_its_recorded_side() {
        use super::super::{BooleanOp, CoverSide};
        let b = band();
        let p = geom_core::Point3::new(2.0, 0.5, 1.0);
        let z =
            |z: f64| OutwardNormal::from_chart(Vec3::new(0.0, 0.0, z), geom_brep::FaceSense::ALONG);
        let zero = (b.zero() * 0.5).sqrt();
        let x = Vec3::new(1.0, 0.0, 0.0);
        let lump = |other_out: f64, own_out: f64, op, side, second| {
            tangent_lump(
                &y_cyl(1.25, 0.25),
                &y_cyl(1.5, 0.5),
                fixture_reach(),
                z(other_out),
                z(own_out),
                p,
                op,
                Operand::A,
                FaceKey::default(),
                (
                    [(x, geom_core::test_support::fixture_lever(zero)); 2],
                    Ok(second),
                ),
                geom_core::test_support::fixture_lever(zero),
                None,
                side,
                DeclarationRead::Spent(GlueClass::Tangent),
                b,
            )
            .unwrap()
        };
        let on = SecondArm::<f64>::fixture(zero, x);
        let abstains = SecondArm::Sides {
            across: x,
            runs: [SideArm::Zero; 2],
        };
        // At the ruling the fat cylinder's gradient is down, away from its axis.
        for (other_out, side, want) in [
            (-1.0, Sign::Negative, SideCode::In),
            (-1.0, Sign::Positive, SideCode::Out),
            (1.0, Sign::Negative, SideCode::Out),
            (1.0, Sign::Positive, SideCode::In),
        ] {
            let recorded = Some(CoverSide::Off(side));
            for own_out in [1.0, -1.0] {
                for op in [BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Intersect] {
                    assert_eq!(
                        lump(other_out, own_out, op, recorded, on),
                        want,
                        "{op:?}, the other's outward {other_out}, the sector's {own_out}, {side:?}"
                    );
                    let senses = lump(other_out, own_out, op, None, on);
                    for (side, second) in [
                        (recorded, abstains),
                        (Some(CoverSide::Unread), on),
                        (Some(CoverSide::On), on),
                    ] {
                        assert_eq!(
                            lump(other_out, own_out, op, side, second),
                            senses,
                            "no side is recorded, or the touch does not decide the bound"
                        );
                    }
                }
            }
        }
    }

    /// The self-contradiction and out-of-lane arms stay typed: a
    /// definitely-apart pair at the lump site is the classification
    /// invariant family; a kind pair outside the DEV-1 lane keeps the
    /// C5 typed refusal.
    #[test]
    fn tangent_lump_refuses_typed_off_the_lane() {
        let b = band();
        let p = geom_core::Point3::new(2.0, 0.5, 1.0);
        let plate_out =
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        match tangent_lump(
            &y_cyl(2.5, 0.5),
            &plate_top(),
            fixture_reach(),
            plate_out,
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, -1.0), geom_brep::FaceSense::ALONG),
            p,
            super::super::BooleanOp::Union,
            Operand::A,
            FaceKey::default(),
            fixture_bounds(0.5),
            geom_core::test_support::fixture_lever(0.5),
            None,
            None,
            DeclarationRead::Spent(GlueClass::Tangent),
            b,
        ) {
            Err(BooleanError::ClassificationInvariant { .. }) => {}
            other => panic!("definitely-apart carriers at a lump site: {other:?}"),
        }
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                geom_core::Point3::new(2.0, 0.5, 2.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        match tangent_lump(
            &sphere,
            &plate_top(),
            fixture_reach(),
            plate_out,
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, -1.0), geom_brep::FaceSense::ALONG),
            p,
            super::super::BooleanOp::Union,
            Operand::A,
            FaceKey::default(),
            fixture_bounds(0.5),
            geom_core::test_support::fixture_lever(0.5),
            None,
            None,
            DeclarationRead::Spent(GlueClass::Tangent),
            b,
        ) {
            Err(BooleanError::CurvedBooleanUnsupported { .. }) => {}
            other => panic!("sphere tangency is outside the DEV-1 lane: {other:?}"),
        }
    }

    /// **A cone sector's normal is the cone face's outward normal at
    /// its corner**, at every rim corner of a frustum wall and for both
    /// senses: the chart normal `ŵ cos α − ẑ sin α` there, negated where
    /// the face is reversed, as a subtracted cone's is.
    #[test]
    fn a_cone_sector_off_the_apex_is_the_faces_outward_normal() {
        let alpha = 0.5_f64;
        let (mut body, face) = crate::boxes::tests::cone_wall(alpha, 0.0, 1.0, 0.5, 1.0);
        // The lamina's other face is left pending by the fixture, which no
        // boolean operand holds: a spline patch stands in, whose sectors
        // the walk refuses and this row skips.
        crate::fixtures::describe_pending_as(
            &mut body,
            &crate::fixtures::patch_spanning(
                Point3::new(-2.0, -2.0, 0.0),
                Point3::new(2.0, 2.0, 1.0),
            ),
        );
        let vertices: Vec<VertexKey> = body.vertices.keys().collect();
        for sense in [true, false] {
            body.set_face_sense(face, geom_brep::FaceSense::of_same_sense(sense))
                .unwrap();
            let mut read = 0;
            for &v in &vertices {
                let p = body.resolve_vertex_point(v, Proven);
                let w = Vec3::new(p.x, p.y, 0.0).normalize();
                let chart = w * alpha.cos() - Vec3::new(0.0, 0.0, alpha.sin());
                let want =
                    OutwardNormal::from_chart(chart, geom_brep::FaceSense::of_same_sense(sense))
                        .vec();
                for he in body.vertex_orbit_linked(v) {
                    match sector_face(&body, Operand::B, v, he, band()) {
                        Ok((f, n)) if f == face => {
                            read += 1;
                            assert!(
                                (n.tangent() - want).norm() < 1e-12,
                                "sense {sense} at {p:?}: {:?}, want {want:?}",
                                n.tangent()
                            );
                        }
                        _ => {}
                    }
                }
            }
            assert_eq!(read, 4, "sense {sense}: the wall's four corners");
        }
    }

    /// **A sector based at a cone's apex reads the apex.** A prism's
    /// side face is carried by a cone whose apex is one of the face's
    /// corners: the walk reads the sector there as the cone's rulings
    /// ([`VertexFace::Apex`]), naming the face, where the gradient is
    /// `0/0`; the face's next corner, off the axis, reads its normal.
    /// Without the check the poisoned normal reaches the corner rung,
    /// which escalated it as `Corner(Straight)` on a plane through a full
    /// cone's apex.
    #[test]
    fn a_cone_sector_at_the_apex_reads_the_apex() {
        let p = crate::fixtures::raw_prism(3, Tol::witness());
        let face = p.face_side[0];
        let mut body = p.body;
        let he = body
            .get_loop(body.get_face(face).unwrap().outer)
            .and_then(|l| match l.boundary {
                crate::entity::LoopBoundary::Cycle { first } => Some(first),
                crate::entity::LoopBoundary::Empty { .. } => None,
            })
            .unwrap();
        // The sector CW-after `mate(he)` is this face's corner at `he`'s
        // start; `next` is the corner after it.
        let corner = |body: &Body<f64>, he: HalfEdgeKey| {
            let orbit_he = body.mate(he).unwrap();
            (body.get_half_edge(orbit_he).unwrap().start, orbit_he)
        };
        let (apex_vertex, apex_he) = corner(&body, he);
        let next = body.get_half_edge(he).unwrap().next;
        let (off_vertex, off_he) = corner(&body, next);
        let apex = body.resolve_vertex_point(apex_vertex, Proven);
        let off = body.resolve_vertex_point(off_vertex, Proven);
        // An axis square to the edge between the two corners, so the
        // second stands the edge's length off it.
        let edge = off - apex;
        let axis = edge.cross(Vec3::new(1.0, 1.0, 1.0)).normalize();
        assert!(
            edge.cross(axis).norm() > 0.1,
            "the second corner stands off the axis"
        );
        body.set_face_surface(
            face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(apex, axis, edge.normalize()),
                    geom::ConeSlope::fixture_half_angle(0.5),
                )),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let b = band();
        let got = sector_face(&body, Operand::A, apex_vertex, apex_he, b);
        assert!(
            matches!(got, Ok((f, StarFace::Apex(at))) if f == face && at.apex().equals_exactly(apex)),
            "the apex corner: {got:?}"
        );
        let (f, n) = sector_face(&body, Operand::A, off_vertex, off_he, b)
            .expect("a corner off the axis reads its normal");
        assert!(f == face && n.tangent().norm().is_finite(), "{n:?}");
    }

    /// **A cone's lever is the bend nearest the axis the charge can
    /// read.** A bound leaving a pierce at `ρ = 0.1` along the generator
    /// toward the apex, reaching 0.08, at a slope whose charge clears
    /// the band read at `ρ` and does not read at the lever, `2ρ/3`
    /// (`ρ − reach` is shorter, and the charge reads no further than
    /// `ρ/3`): the side refuses, where read at `ρ` it certifies.
    /// Measured, the reading at `ρ` never decides a wrong side on a cone
    /// (over 2·10⁵ poses the ray's true separation never fell below the
    /// charge's claim), so this row holds the lever against loosening,
    /// not a wrong answer. A short bound takes `ρ − reach`, and a
    /// sphere's lever is its own at every reach.
    #[test]
    fn a_cone_lever_is_the_bend_nearest_the_axis_within_reach() {
        let b = band();
        let alpha = 0.5_f64;
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(alpha),
        ));
        let (rho, reach) = (0.1, 0.08);
        let p = Point3::new(rho, 0.0, rho / alpha.tan());
        let chart = Vec3::new(alpha.cos(), 0.0, -alpha.sin());
        let normal = OutwardNormal::from_chart(chart, geom_brep::FaceSense::ALONG);
        let toward_apex = -(p - Point3::origin()).normalize();
        // The charge at slope `s` is `s²·lever/4`: 1.2 escalations at
        // `ρ`, 0.8 of one at `2ρ/3`.
        let s = (4.8 * b.escalate() / rho).sqrt();
        let dir = toward_apex * (1.0 - s * s).sqrt() + chart * s;
        let bound = BoundSupport::Chord {
            base: p,
            far: p + dir * reach,
        };
        let read = |lever: PierceLever<f64>, reach: f64| match lever.within(reach) {
            ChargeLever::Read(lever) => lever,
            bound => panic!("an analytic carrier's lever is read: {bound:?}"),
        };
        let lever = PierceLever::of(&cone, p);
        let within = read(lever, reach);
        assert!(
            (within - 2.0 * rho / 3.0).abs() < 1e-15,
            "the lever a long bound reads: {within}"
        );
        assert!(
            (read(lever, 0.01) - (rho - 0.01)).abs() < 1e-15,
            "the lever a short bound reads: {}",
            read(lever, 0.01)
        );
        assert!(
            matches!(
                side_code(dir, bound, normal, within, b),
                Err(BooleanError::CurvedSectorSideUnsupported { .. })
            ) || matches!(
                side_code(dir, bound, normal, within, b),
                Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), BooleanDecision::PierceCurvature)
            ),
            "read at the lever the side refuses: {:?}",
            side_code(dir, bound, normal, within, b)
        );
        assert_eq!(
            side_code(dir, bound, normal, rho, b).unwrap(),
            SideCode::Out,
            "read at ρ the same side certifies"
        );
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        assert_eq!(
            read(PierceLever::of(&sphere, p), 1e9),
            2.0,
            "a sphere's lever does not depend on the reach"
        );
    }

    /// **A sector not holding the line answers past one in band**
    /// ([`rays_within`], `Any`). The quarter sector from `−y` to `x`, and
    /// the line a mid-band width past its `x` bound: both rays read in band of it,
    /// the bound being a line. Then the eighth from `y` toward `−x`, off
    /// the line both ways, which both rays are clearly outside. Both
    /// read `false`, each answering at the second sector past the first
    /// in band. A first-refusal loop refused at
    /// the first sector.
    #[test]
    fn a_sector_not_holding_the_line_answers_past_one_in_band() {
        let b = band();
        let z = [0.0, 0.0, 1.0];
        let first = sector([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], z);
        let h = core::f64::consts::FRAC_1_SQRT_2;
        let second = sector([0.0, 1.0, 0.0], [-h, h, 0.0], z);
        let m = Vec3::new(1.0, (b.zero() + b.escalate()) / 2.0, 0.0);
        for d in [m, -m] {
            assert!(
                within(&first, d, false, DeclarationRead::Moot, b).is_err(),
                "each ray reads in band of the first sector"
            );
        }
        assert_eq!(
            rays_within(
                Leaned::of_line(m),
                &[&first, &second],
                DeclarationRead::Moot,
                b
            )
            .unwrap(),
            (false, false)
        );
    }
}

/// **A spline leaves a vertex along its tangent, not its chord.** The
/// sweep rows' Bézier sheet (`test_support_fixtures`): the
/// arc from `(0, 0, 0)` through the control point `(1, 2, 0)` to
/// `(2, 0, 0)` leaves its start along `(1, 2, 0)`, the first leg of its
/// control net, where its chord runs along `x̂`, in the plane `y = 0`
/// that holds both its ends.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_departure_rows {
    use super::BoundSupport;
    use crate::test_support_fixtures::bezier_arc_sheet;
    use geom_core::Vec3;

    #[test]
    fn the_sector_walk_reads_a_splines_tangent() {
        let (body, edge) = bezier_arc_sheet(1.0, 1.0, geom_core::Tol::witness());
        let he = body.get_edge(edge).unwrap().he_plus;
        let vertex = body.get_half_edge(he).unwrap().start;
        let departure = crate::star::Departure::of(&body, vertex, he).unwrap();
        let (dir, reach) = (departure.dir().get(), departure.support());
        let tangent = Vec3::new(1.0, 2.0, 0.0).normalize();
        assert!(
            (dir - tangent).norm() < 1e-12,
            "the arc leaves along its tangent (1, 2, 0)/√5, got {dir:?}"
        );
        assert!(
            matches!(reach, BoundSupport::Conic { extent, .. } if (extent.length() - 2.0).abs() < 1e-12),
            "levered at its extent, the chord's length 2: {reach:?}"
        );
    }
}

/// The boolean's adaptation of the shared walk's spline refusals
/// ([`sector_face`]): no operand the boolean builds today reaches a
/// vertex on a crease of a spline face (a crossing on a corner's own
/// knot refuses first, at the crossing rung), so the mapping is pinned
/// here, on the shared walk's own fixture.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_refusal_rows {
    use super::*;
    use crate::sector_face::tests::{planar_chart, sector_of, split_at, split_at_half};
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A vertex on a crease of a spline face whose sector's side the band
    /// does not read (split within the band of the chart's knot)
    /// refuses `NormalAtSplineCrease`, naming the operand, the face and
    /// the band.
    #[test]
    fn a_crease_vertex_refuses_normal_at_spline_crease() {
        let creased = planar_chart(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1, &[0.0, 0.5, 1.0]);
        let (body, top, mid) = split_at(creased, 0.5 + 3.0 * band().zero());
        let got = sector_face(&body, Operand::B, mid, sector_of(&body, mid, top), band());
        assert!(
            matches!(
                got,
                Err(BooleanError::NormalAtSplineCrease { operand: Operand::B, face, band: b, .. })
                    if face == top && b == band()
            ),
            "{got:?}"
        );
    }

    /// A spline face with no chart image of the edge into the vertex
    /// refuses `CurvedBooleanUnsupported` on its own kind.
    #[test]
    fn a_spline_face_with_no_pcurve_refuses_curved_boolean_unsupported() {
        let smooth = planar_chart(vec![0.0, 0.0, 1.0, 1.0], 1, &[0.0, 1.0]);
        let (mut body, top, mid) = split_at_half(smooth);
        let he = sector_of(&body, mid, top);
        let into = body.mate(he).unwrap();
        body.detach_pcurve(into)
            .expect("the half-edge stores its row");
        let got = sector_face(&body, Operand::A, mid, he, band());
        assert!(
            matches!(
                got,
                Err(BooleanError::CurvedBooleanUnsupported {
                    operand: Operand::A,
                    face,
                    kind: geom::SurfaceKind::Nurbs,
                }) if face == top
            ),
            "{got:?}"
        );
    }
}

/// **[`wall_side`]'s reading, one row per wall kind**: a curve leaving
/// the vertex to each side of a bound reads opposite signs, `Positive` on
/// the bound's left about the face's normal as it leaves the vertex. The
/// wall's side is carried to the bound's left by its normal at the
/// vertex, so a wall whose positive side is the bound's right (a circle's
/// outside where it bends left) reads the curve outside it `Negative`.
#[cfg(test)]
mod wall_side_rows {
    #![allow(clippy::unwrap_used)]

    use geom::Curve3;
    use geom_brep::curve_pair::SpanEnd;
    use geom_core::{Band, Point3, Sign, Vec3};

    use super::{BoundCurve, PartnerFace, wall_side};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    fn line(origin: [f64; 3], dir: [f64; 3]) -> Curve3<f64> {
        Curve3::line(
            Point3::new(origin[0], origin[1], origin[2]),
            geom_core::UnitVec3::along(Vec3::new(dir[0], dir[1], dir[2])),
        )
    }

    /// A curve leaving its start over `(0, 0.5)`.
    fn leaving(carrier: Curve3<f64>) -> BoundCurve<f64, PartnerFace> {
        BoundCurve {
            carrier,
            params: (0.0, 0.5),
            from: SpanEnd::Start,
            recorded: Vec::new(),
            rims: Vec::new(),
        }
    }

    /// The unit circle about `z` through `(1, 0, 0)` at `0`, leaving it
    /// along `+y`.
    fn rim() -> BoundCurve<f64, PartnerFace> {
        BoundCurve {
            carrier: Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            ),
            params: (0.0, 1.0),
            from: SpanEnd::Start,
            recorded: Vec::new(),
            rims: Vec::new(),
        }
    }

    fn read(
        curve: Curve3<f64>,
        bound: &BoundCurve<f64, PartnerFace>,
        n: Vec3<f64>,
    ) -> Option<Sign> {
        let at = bound.carrier.eval(bound.params.0);
        let arm = geom_core::test_support::fixture_lever(1.0);
        wall_side(&leaving(curve), bound, n, at, arm, band()).unwrap()
    }

    #[test]
    fn a_line_bound_in_a_plane_face_reads_its_left_and_right() {
        let bound = leaving(line([0.0; 3], [1.0, 0.0, 0.0]));
        let n = Vec3::unit_z();
        let arc = |centre: [f64; 3], axis: f64, u: [f64; 3]| {
            Curve3::circle(
                Point3::new(centre[0], centre[1], centre[2]),
                Vec3::new(0.0, 0.0, axis),
                geom_core::Size::fixture(1.0),
                Vec3::new(u[0], u[1], u[2]),
            )
        };
        let up = arc([-0.6, 0.8, 0.0], 1.0, [0.6, -0.8, 0.0]);
        let down = arc([-0.6, -0.8, 0.0], -1.0, [0.6, 0.8, 0.0]);
        assert_eq!(read(up, &bound, n), Some(Sign::Positive));
        assert_eq!(read(down, &bound, n), Some(Sign::Negative));
    }

    #[test]
    fn a_circle_bound_in_a_plane_face_reads_its_outside_on_its_right() {
        let n = Vec3::unit_z();
        let out = line([1.0, 0.0, 0.0], [1.0, 0.3, 0.0]);
        let inward = line([1.0, 0.0, 0.0], [-1.0, 0.3, 0.0]);
        assert_eq!(read(out, &rim(), n), Some(Sign::Negative));
        assert_eq!(read(inward, &rim(), n), Some(Sign::Positive));
    }

    /// The rim of a cylinder face, and the equator of a sphere: a ruling
    /// or a meridian leaving up and down reads opposite signs, where the
    /// cylinder over the circle (the face, or tangent to it) reads none.
    #[test]
    fn a_rim_or_an_equator_reads_a_curve_up_and_down() {
        let n = Vec3::unit_x();
        let up = line([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let down = line([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
        assert_eq!(read(up, &rim(), n), Some(Sign::Positive));
        assert_eq!(read(down, &rim(), n), Some(Sign::Negative));
        let meridian = |axis: f64| {
            Curve3::circle(
                Point3::origin(),
                Vec3::new(0.0, axis, 0.0),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )
        };
        assert_eq!(read(meridian(-1.0), &rim(), n), Some(Sign::Positive));
        assert_eq!(read(meridian(1.0), &rim(), n), Some(Sign::Negative));
    }

    /// A rim on a cone: a ruling toward and away from the apex reads
    /// opposite signs on a steep cone and a flat one, whose walls are the
    /// rim's own plane and the cylinder over it (the squarer to the face).
    #[test]
    fn a_rim_on_a_cone_reads_a_ruling_toward_and_away_from_the_apex() {
        for (h, kind) in [
            (2.0, geom::SurfaceKind::Plane),
            (0.5, geom::SurfaceKind::Cylinder),
        ] {
            let n = Vec3::new(h, 0.0, 1.0).normalize();
            let at = Point3::new(1.0, 0.0, 0.0);
            let wall = geom_brep::curve_face::carrier_distance::wall(&rim().carrier, n, at, band());
            assert_eq!(wall.map(|w| w.kind()), Some(kind), "apex height {h}");
            let toward = line([1.0, 0.0, 0.0], [-1.0, 0.0, h]);
            let away = line([1.0, 0.0, 0.0], [1.0, 0.0, -h]);
            assert_eq!(
                read(toward, &rim(), n),
                Some(Sign::Positive),
                "apex height {h}"
            );
            assert_eq!(
                read(away, &rim(), n),
                Some(Sign::Negative),
                "apex height {h}"
            );
        }
    }
}

/// **[`cut_ray`]'s rows**: a sector of the floor (`z = 0`) cut by the
/// wall `x = 0`, the faces' line `m = n_a × n_b = +y`. A bound read `On`
/// along `±y` names that ray; one read `On` off the line, past the band
/// with no curvature to charge, and a sector with both bounds `On`,
/// refuse as the sectors' coincidence.
#[cfg(test)]
mod cut_ray_rows {
    #![allow(clippy::unwrap_used)]

    use geom_core::Vec3;

    use super::{
        BooleanDecision, BooleanError, Coincide, FaceBend, SideCode, cut_ray, hand_sector,
    };

    fn band() -> geom_core::Band {
        geom_core::Band::new(1e-9, 1e-8).unwrap()
    }

    fn sectors_coincide(got: Result<bool, BooleanError>) -> bool {
        matches!(
            got,
            Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), BooleanDecision::Coincidence(Coincide::Sectors, _))
        )
    }

    #[test]
    fn an_on_bound_names_its_ray_and_one_off_the_line_refuses() {
        let (z, x) = (Vec3::unit_z(), Vec3::unit_x());
        let wall = hand_sector((z, -z), x, 1.0, 2, FaceBend::Plane);
        let m = z.cross(x);
        let floor = |start: Vec3<f64>| {
            hand_sector(
                (start, Vec3::new(1.0, 1.0, 0.0).normalize()),
                z,
                1.0,
                1,
                FaceBend::Plane,
            )
        };
        let codes = (SideCode::On, SideCode::Out);
        let read = |start| cut_ray(&floor(start), &wall, codes, m, true, band());
        assert_eq!(read(Vec3::unit_y()).ok(), Some(true), "along +m");
        assert_eq!(read(-Vec3::unit_y()).ok(), Some(false), "along −m");
        assert!(
            sectors_coincide(read(Vec3::new(0.1, 1.0, 0.0).normalize())),
            "read On a tenth off the line"
        );
        let both = cut_ray(
            &floor(Vec3::unit_y()),
            &wall,
            (SideCode::On, SideCode::On),
            m,
            true,
            band(),
        );
        assert!(sectors_coincide(both), "both bounds On");
    }

    /// **The line is read by its lean**: faces `10°` apart, the floor's
    /// bound standing half the zero off the wall's plane at its reach.
    /// Off the leaned line (`|m| = sin 10°`) it reads that departure, in
    /// the zero, and names `+m`; off the unit line it would read
    /// `1/sin 10°` more, in the band's gap, and refuse.
    #[test]
    fn a_bound_within_the_zero_of_a_near_parallel_face_names_its_ray() {
        let (s, c) = 10f64.to_radians().sin_cos();
        let z = Vec3::unit_z();
        let n_b = Vec3::new(0.0, -s, c);
        let wall = hand_sector(
            (Vec3::unit_x(), -Vec3::unit_x()),
            n_b,
            1.0,
            2,
            FaceBend::Plane,
        );
        let m = z.cross(n_b);
        let delta = 0.5 * band().zero() / s;
        let start = Vec3::new(1.0, delta, 0.0).normalize();
        let floor = hand_sector((start, Vec3::unit_y()), z, 1.0, 1, FaceBend::Plane);
        let got = cut_ray(
            &floor,
            &wall,
            (SideCode::On, SideCode::Out),
            m,
            true,
            band(),
        );
        assert_eq!(got.ok(), Some(true));
    }
}

/// **A bound's side of a spline face's carrier, charged at its chart's
/// arm**: the lever a carried spline face's charge reads is its chart's
/// certified arm, never the spline's least radius of curvature, which is
/// poison and settled the charge on an `Invalid` margin (klein wall 3,
/// the bulb's cone face against the loop's spline wall). Where no arm is
/// read the side refuses by name.
#[cfg(test)]
mod spline_charge_rows {
    #![allow(clippy::unwrap_used)]

    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{
        BoolSector, BooleanDecision, BooleanError, BoundCarriers, BoundSupport, ChartLever,
        Coincide, FaceBend, FaceDatum, FaceKey, Operand, OutwardNormal, PartnerFace, SideCode,
        StarFace, Unparted, Which, bound_code, cut_ray, given_side, hand_sector, measured_read,
    };
    use crate::bound_side::ChargeLever;
    use crate::link::metric::Reading;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The bump `z = 1 + 0.4·u(1 − u)`, `x = u`, `y = v`, over the unit
    /// square: at `(½, ½, 1.1)` its tangent plane is `z = 1.1` and it
    /// bends down at radius 1.25.
    fn bump() -> geom::Surface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<_> = [(0.0, 1.0), (0.5, 1.2), (1.0, 1.0)]
            .into_iter()
            .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
            .collect();
        geom::Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap(),
        ))
    }

    /// A sector of the bump's face at `(½, ½, 1.1)`, outward `+z`, its
    /// chart's arm `arm`.
    fn on_the_bump(arm: ChartLever<f64, PartnerFace>) -> BoolSector<f64> {
        BoolSector {
            carried: Some(std::sync::Arc::new(BoundCarriers {
                clear: [false; 2],
                start: None,
                end: None,
                face: Some(bump()),
                at: Point3::new(0.5, 0.5, 1.1),
                arm: Some(arm),
                who: (Operand::B, FaceKey::default()),
            })),
            at_vertex: StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, 1.0),
                geom_brep::FaceSense::ALONG,
            )),
            bend: FaceBend::Fitted,
            ..hand_sector(
                (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
                Vec3::new(0.0, 0.0, 1.0),
                0.1,
                1,
                FaceBend::Fitted,
            )
        }
    }

    /// The bump's lever at `(½, ½, 1.1)`, its bounds reaching 0.1.
    fn lever() -> ChartLever<f64, PartnerFace> {
        ChartLever::new(
            (Operand::B, FaceKey::default()),
            &bump(),
            Point3::new(0.5, 0.5, 1.1),
            Some(0.1),
        )
        .unwrap()
    }

    /// A bound rising 0.1 rad off the tangent plane over a reach of 0.1.
    fn rising() -> BoolSector<f64> {
        rising_at(0.1)
    }

    /// A bound rising `theta` rad off the tangent plane over a reach of 0.1.
    fn rising_at(theta: f64) -> BoolSector<f64> {
        hand_sector(
            (
                Vec3::new(theta.cos(), 0.0, theta.sin()),
                Vec3::new(0.0, -1.0, 0.0),
            ),
            Vec3::new(theta.sin(), 0.0, -theta.cos()),
            0.1,
            2,
            FaceBend::Plane,
        )
    }

    /// The charge at the chart's arm (at most the reach, 0.1, under the
    /// bump's 1.25 radius) is about `2.5e-4` m, far past the band: the
    /// bound reads out of the face, where the spline's poison radius
    /// escalated on an `Invalid` margin.
    #[test]
    fn a_bound_charged_against_a_spline_face_reads_its_side_at_the_charts_arm() {
        let face = on_the_bump(lever());
        let got = bound_code(&rising(), Which::Start, &face, None, band());
        assert_eq!(got.unwrap(), SideCode::Out);
    }

    /// The charge is read at the arm, whatever the bound's reach: a bound
    /// rising `θ` with `θ²·arm/4` a ninth of the zero band (the arm at
    /// most the reach, 0.1) is a first-order side that the charge leaves
    /// undecided, though its rise over the reach (`θ·0.1`) clears the band.
    /// A lever larger than the arm would read it `Out`. The arm is a bound,
    /// so its charge within the zero is no tie: the face may bend less.
    #[test]
    fn a_bound_the_arms_charge_does_not_clear_is_undecided_though_its_rise_clears_the_band() {
        let b = band();
        let theta = (b.zero() / 0.025).sqrt() / 3.0;
        assert!(theta * 0.1 > 10.0 * b.escalate());
        let face = on_the_bump(lever());
        let got = bound_code(&rising_at(theta), Which::Start, &face, None, b).unwrap_err();
        assert!(
            matches!(
                got,
                BooleanError::Escalated(asked)
                    if asked.decision() == BooleanDecision::PierceCurvature
            ),
            "{got:?}"
        );
        let text = got.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains("leaves a curved face steeply enough against its bend")
                && text.contains("make the edge leave the face more steeply")
                && !text.contains("too close to tangent"),
            "{text}"
        );
    }

    /// **A spline face's charge names no ray**: a bound read `On` it whose
    /// sine off the line is past the band and within the charge at the
    /// chart's arm. The face may bend less than the arm says, so the bound
    /// is not shown along the line. Red where the charge's other side is an
    /// answer.
    ///
    /// The codes are set by hand: [`bound_code`] reads this edge `Out` of
    /// this face, so the row is of the function and not of a scene that the
    /// kernel hands it.
    #[test]
    fn a_bound_within_a_spline_faces_charge_names_no_ray() {
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let wall = |bend| hand_sector((x, y), z, 0.1, 1, bend);
        // The bound a hundredth off the line of the faces, `±x`.
        let off = Vec3::new(1.0, 0.0, 0.01).normalize();
        let leaving = hand_sector((off, z), -y, 0.1, 2, FaceBend::Plane);
        let ray = |other: &BoolSector<f64>, carried| {
            let other = BoolSector {
                carried,
                ..other.clone()
            };
            cut_ray(
                &leaving,
                &other,
                (SideCode::On, SideCode::Out),
                x,
                true,
                band(),
            )
        };
        let spline = on_the_bump(lever());
        let got = ray(&spline, spline.carried.clone()).unwrap_err();
        assert!(
            matches!(
                got,
                BooleanError::Escalated(asked)
                    if matches!(
                        asked.decision(),
                        BooleanDecision::Coincidence(Coincide::Sectors, _)
                    ) && asked.margin.rejected_sign().is_none()
            ),
            "{got:?}"
        );
        // Against a ball of the arm's radius, whose bend is read, the same
        // bound is within the charge and names the ray.
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -0.1), z, x),
            radius: geom::Radius::fixture(0.1, Tol::witness()),
        };
        let read = BoundCarriers {
            clear: [false; 2],
            start: None,
            end: None,
            face: Some(ball),
            at: Point3::origin(),
            arm: None,
            who: (Operand::B, FaceKey::default()),
        };
        let round = wall(FaceBend::ball(z, 0.1));
        assert_eq!(
            ray(&round, Some(std::sync::Arc::new(read))).ok(),
            Some(true)
        );
    }

    /// The edge of 1 m rising `s` off the spline face `z = 0`, read at
    /// `lever` over a slack of `slack`.
    fn over_a_slack(
        s: f64,
        slack: f64,
        lever: ChargeLever<f64>,
    ) -> (Option<geom_core::Sign>, Result<SideCode, BooleanError>) {
        let up = Vec3::new((1.0 - s * s).sqrt(), 0.0, s);
        let edge = BoundSupport::Chord {
            base: Point3::origin(),
            far: Point3::origin() + up,
        };
        let rd = Reading::apart(band(), slack);
        let n = OutwardNormal::from_chart(Vec3::unit_z(), geom_brep::FaceSense::ALONG);
        let face = FaceDatum::of_face(n, FaceBend::Fitted, lever);
        (
            given_side(up, edge, face, rd, Unparted::OnTheFace),
            measured_read(up, edge, face, rd).map(|(code, _)| code),
        )
    }

    /// Two true lower bounds of one spline face's arm: the shorter may read
    /// less than the longer, and never otherwise. Its charge clears the band
    /// and not the slack, which is no tie at a bound, and it says so as a
    /// charge in band does. Red where the slack ties a bound's charge.
    #[test]
    fn a_shorter_arm_never_puts_on_the_face_what_a_longer_one_reads_off_it() {
        let (given, code) = over_a_slack(0.01, 1e-3, ChargeLever::Bound(1000.0));
        assert_eq!(given, Some(geom_core::Sign::Positive));
        assert_eq!(code.unwrap(), SideCode::Out);
        // `s²·arm/4 = 2.5e-5`: past the band, within the slack.
        assert!(2.5e-5 > band().escalate());
        for lever in [ChargeLever::Bound(1.0), ChargeLever::Formed(1.0)] {
            let (given, code) = over_a_slack(0.01, 1e-3, lever);
            assert_eq!(given, None, "{lever:?}");
            assert!(
                matches!(
                    code,
                    Err(BooleanError::Escalated(asked))
                        if asked.decision() == BooleanDecision::PierceCurvature
                ),
                "{lever:?}: {code:?}"
            );
        }
        // With no slack between the points the same charge stands.
        let (given, _) = over_a_slack(0.01, 0.0, ChargeLever::Bound(1.0));
        assert_eq!(given, Some(geom_core::Sign::Positive));
    }

    /// **At a lever that is read the slack ties the charge**, as it does any
    /// length: the side it hid is read one order down, which a spline face
    /// certifies none of, so the edge is on the face.
    #[test]
    fn a_slack_ties_a_charge_whose_lever_is_read() {
        let (given, code) = over_a_slack(0.01, 1e-3, ChargeLever::Read(1.0));
        assert_eq!(given, Some(geom_core::Sign::Zero));
        assert_eq!(code.unwrap(), SideCode::On);
    }
}

/// A bound's side of a spline face at a dual ([`charge_lever`] through
/// [`ChartLever`]).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod spline_charge_dual_rows {
    use super::*;
    use geom_core::spline::KnotVector;
    use geom_core::{Dual64, DualInterval, Interval, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn bump() -> geom::Surface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<_> = [(0.0, 1.0), (0.5, 1.2), (1.0, 1.0)]
            .into_iter()
            .flat_map(|(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
            .collect();
        geom::Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap(),
        ))
    }

    fn sector<T: geom_brep::ScalarLanes>(
        lift: &(impl Fn(f64) -> T + Copy),
        (start, end): (Vec3<f64>, Vec3<f64>),
        normal: Vec3<f64>,
        arm: f64,
        n: u64,
        bend: FaceBend<T>,
    ) -> BoolSector<T> {
        let key = slotmap::KeyData::from_ffi((1 << 32) | n);
        let o = Point3::new(0.0, 0.0, 0.0).map(lift);
        let chord = |d: Vec3<f64>| BoundSupport::Chord {
            base: o,
            far: (Point3::new(0.0, 0.0, 0.0) + d * arm).map(lift),
        };
        BoolSector {
            carried: None,
            he: HalfEdgeKey::from(key),
            start: start.map(lift),
            end: end.map(lift),
            start_reach: chord(start),
            end_reach: chord(end),
            face: FaceKey::from(key),
            at_vertex: StarFace::Tangent(OutwardNormal::from_chart(
                normal.map(lift),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(lift(arm)),
            bend,
        }
    }

    fn charged<T: geom_brep::ScalarLanes>(
        lift: impl Fn(f64) -> T + Copy,
        theta: f64,
    ) -> Result<SideCode, BooleanError> {
        let surface = bump().fixture_at(geom_core::lift::Stated(lift));
        let at = Point3::new(0.5, 0.5, 1.1).map(lift);
        let lever = ChartLever::new(
            (Operand::B, FaceKey::default()),
            &surface,
            at,
            Some(lift(0.1)),
        )
        .unwrap();
        let face = BoolSector {
            carried: Some(std::sync::Arc::new(BoundCarriers {
                clear: [false; 2],
                start: None,
                end: None,
                face: Some(surface),
                at,
                arm: Some(lever),
                who: (Operand::B, FaceKey::default()),
            })),
            ..sector(
                &lift,
                (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
                Vec3::new(0.0, 0.0, 1.0),
                0.1,
                1,
                FaceBend::Fitted,
            )
        };
        let rising = sector(
            &lift,
            (
                Vec3::new(theta.cos(), 0.0, theta.sin()),
                Vec3::new(0.0, -1.0, 0.0),
            ),
            Vec3::new(theta.sin(), 0.0, -theta.cos()),
            0.1,
            2,
            FaceBend::Plane,
        );
        bound_code(&rising, Which::Start, &face, None, band())
    }

    /// **A bound charged against a spline face answers at a dual as its
    /// base build does** (DUAL-DESIGN DL1): the charge lever's arm is read on
    /// the chart's value view ([`ChartLever::arm`]), so at `Dual64` the side
    /// is the `f64` build's and at `Dual<Interval>` the `Interval` build's,
    /// payload and all, over a rise that reads out, one the charge hides, one
    /// that falls, a shallow one and a flat one. The dual bodies carry the
    /// tangent `1e3·(0.37 − x)·(0.9 + x)` on every number `x`. Red where a
    /// dual refuses where its base answers, or answers otherwise.
    #[test]
    fn a_spline_charge_answers_at_a_dual_as_its_base_build() {
        let b = band();
        let tie = (b.zero() / 0.025).sqrt() / 3.0;
        let tangent = |x: f64| 1e3 * (0.37 - x) * (0.9 + x);
        let pt = |x: f64| Interval::from_bounds(x, x);
        for theta in [0.1, tie, -0.1, 1e-3, 0.0] {
            let at_f64 = charged::<f64>(|x| x, theta);
            let at_dual = charged::<Dual64>(|x| Dual64::new(x, tangent(x)), theta);
            assert_eq!(
                format!("{at_dual:?}"),
                format!("{at_f64:?}"),
                "theta {theta}"
            );
            let at_i = charged::<Interval>(pt, theta);
            let at_di =
                charged::<DualInterval>(|x| DualInterval::new(pt(x), pt(tangent(x))), theta);
            assert_eq!(format!("{at_di:?}"), format!("{at_i:?}"), "theta {theta}");
        }
    }
}

#[cfg(test)]
#[path = "one_edge_rows.rs"]
mod one_edge_rows;
#[cfg(test)]
#[path = "one_run_rows.rs"]
mod one_run_rows;

/// **An edge on a face's carrier reads `On` it**: by the glue's record
/// where a face it bounds is glued one carrier with the face read, and by
/// its departure where it lies in an analytic face with no such record
/// ([`side_read`]).
#[cfg(test)]
mod edge_on_carrier_rows {
    #![allow(clippy::unwrap_used)]

    use geom::Curve3;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::*;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn nurbs(weights: [f64; 3], control: [Point3<f64>; 3]) -> Curve3<f64> {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, control.to_vec(), weights.to_vec()).unwrap(),
        ))
    }

    /// The arc out of the origin along `(cos θ, 0, sin θ)`, bending
    /// toward `+y`, as a spline: a chord of 1 with a bow of about a
    /// quarter.
    fn spline(theta: f64) -> Curve3<f64> {
        let t = Vec3::new(theta.cos(), 0.0, theta.sin());
        let o = Point3::origin();
        nurbs(
            [1.0; 3],
            [o, o + t * 0.5, o + t * 0.9 + Vec3::new(0.0, 0.5, 0.0)],
        )
    }

    /// A sector whose bound `which` leaves the origin along `carrier` over
    /// `[0, t1]`, its edge on `recorded` by the record; the other bound is
    /// a chord down `−z`.
    fn leaving(
        carrier: &Curve3<f64>,
        t1: f64,
        which: Which,
        recorded: Vec<PartnerFace>,
    ) -> BoolSector<f64> {
        let extent = geom_brep::edge_extent_inf(carrier, 0.0, t1);
        let dir = carrier.deriv(0.0).normalize();
        let support = match carrier {
            Curve3::Line(_) => BoundSupport::Chord {
                base: Point3::origin(),
                far: carrier.eval(t1),
            },
            _ => BoundSupport::Conic {
                extent,
                reach: geom_brep::LeverBounds::Exact(extent),
                bend: geom_brep::ConicBend::of(
                    carrier,
                    carrier.deriv(0.0),
                    carrier.deriv2(0.0),
                    t1,
                ),
                arc: None,
            },
        };
        let curve = Some(BoundCurve {
            carrier: carrier.clone(),
            params: (0.0, t1),
            from: geom_brep::curve_pair::SpanEnd::Start,
            recorded,
            rims: Vec::new(),
        });
        let down = -Vec3::unit_z();
        let mut s = hand_sector((down, down), Vec3::unit_y(), 1.0, 1, FaceBend::Plane);
        let (start, end) = match which {
            Which::Start => {
                (s.start, s.start_reach) = (dir, support);
                (curve, None)
            }
            Which::End => {
                (s.end, s.end_reach) = (dir, support);
                (None, curve)
            }
        };
        s.carried = Some(std::sync::Arc::new(BoundCarriers {
            clear: [false; 2],
            start,
            end,
            face: None,
            at: Point3::origin(),
            arm: None,
            who: (Operand::A, s.face),
        }));
        s
    }

    /// The record holding `B`'s face of `sector`, as [`leaving`] takes it.
    fn riding(sector: &BoolSector<f64>) -> Vec<PartnerFace> {
        vec![(Operand::B, sector.face)]
    }

    /// The record of an edge with nothing glued.
    const NOTHING: Vec<PartnerFace> = Vec::new();

    /// `B`'s sector of `surface` at the origin, outward `+z`.
    fn face(surface: geom::Surface<f64>, bend: FaceBend<f64>) -> BoolSector<f64> {
        let arm = ChartLever::new(
            (Operand::B, FaceKey::default()),
            &surface,
            Point3::origin(),
            Some(1.0),
        );
        let sector = hand_sector(
            (Vec3::unit_x(), Vec3::unit_y()),
            Vec3::unit_z(),
            1.0,
            2,
            bend,
        );
        BoolSector {
            carried: Some(std::sync::Arc::new(BoundCarriers {
                clear: [false; 2],
                start: None,
                end: None,
                face: Some(surface),
                at: Point3::origin(),
                arm,
                who: (Operand::B, sector.face),
            })),
            ..sector
        }
    }

    fn floor() -> BoolSector<f64> {
        face(
            geom::Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            },
            FaceBend::Plane,
        )
    }

    /// A spline wall through the origin, flat along `y` and bending down
    /// along `x`, its tangent plane there `z = 0`.
    fn wall() -> BoolSector<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<_> = [(-1.0, -0.2), (0.0, 0.2), (1.0, -0.2)]
            .into_iter()
            .flat_map(|(x, z)| [-1.0, 1.0].map(|y| Point3::new(x, y, z)))
            .collect();
        face(
            geom::Surface::Nurbs(std::sync::Arc::new(
                geom::NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap(),
            )),
            FaceBend::Fitted,
        )
    }

    /// **The glue's record answers for the edge, whatever its direction
    /// says**: an edge leaving a spline wall, or a plane, along it, at an
    /// angle whose rise over its reach is in the band, and at one past it,
    /// reads `On` the face it was glued to, at either bound, tied by the
    /// record, which has no margin to quote. With no
    /// record it refuses in the band of the plane, reads out of the wall,
    /// which falls away under it, and reads a side past the band. Red on a
    /// reading that drops the record, and on one that asks it only once
    /// something measured of the edge has answered.
    #[test]
    fn an_edge_of_a_glued_face_is_on_the_partners_carrier() {
        let b = band();
        let z = b.zero();
        let rises: [(_, &[f64], _); 2] = [
            (wall(), &[0.1], Some(SideCode::Out)),
            (floor(), &[30.0 * z, 0.1], None),
        ];
        for (face, past, in_band) in rises {
            for which in [Which::Start, Which::End] {
                let read = |theta, recorded| {
                    let s = leaving(&spline(theta), 1.0, which, recorded);
                    side_read(&s, which, &face, None, b)
                };
                for theta in [0.0, 3.0 * z].iter().chain(past) {
                    let read = read(*theta, riding(&face)).unwrap();
                    assert_eq!(read.code, SideCode::On, "{which:?} at {theta}");
                    assert!(matches!(read.tie, Some(BoundTie::Recorded)), "{read:?}");
                }
                let bare = read(3.0 * z, NOTHING).ok().map(|read| read.code);
                assert_eq!(bare, in_band, "bare in band");
                for &theta in past {
                    let bare = read(theta, NOTHING).unwrap().code;
                    assert_eq!(bare, SideCode::Out, "bare at {theta}");
                }
            }
        }
    }

    /// **At a cone's apex the record does not answer for the nappe**: an
    /// edge glued to the cone's carrier may leave the apex along either
    /// nappe, and along the one that is not the face's it is off the face,
    /// on the side it is with no record. Along the face's own it is on it.
    ///
    /// Red where the record answers at an apex.
    #[test]
    fn a_record_at_an_apex_does_not_put_the_other_nappe_on_the_face() {
        let b = band();
        let half = core::f64::consts::FRAC_PI_4;
        let cone = crate::sector_face::ConeApex::stated(
            Point3::origin(),
            geom_core::UnitVec3::exact_z(),
            half,
            Vec3::unit_x(),
            geom_brep::FaceSense::ALONG,
        );
        let ruling = Vec3::new(half.sin(), 0.0, half.cos());
        let sector = hand_sector(
            (ruling, cone.ruling_from(ruling, 1.0)),
            Vec3::unit_z(),
            1.0,
            2,
            FaceBend::Plane,
        );
        let face = BoolSector {
            at_vertex: StarFace::Apex(cone),
            carried: Some(std::sync::Arc::new(BoundCarriers {
                clear: [false; 2],
                start: None,
                end: None,
                face: None,
                at: Point3::origin(),
                arm: None,
                who: (Operand::B, sector.face),
            })),
            ..sector
        };
        for (nappe, on) in [(ruling, true), (-ruling, false)] {
            let line = Curve3::line(Point3::origin(), geom_core::UnitVec3::along(nappe));
            let read = |recorded| {
                let s = leaving(&line, 1.0, Which::Start, recorded);
                bound_code(&s, Which::Start, &face, None, b).unwrap()
            };
            let bare = read(NOTHING);
            assert_eq!(bare == SideCode::On, on, "{bare:?} along {nappe:?}");
            assert_eq!(read(riding(&face)), bare, "along {nappe:?}");
        }
    }

    /// The record names faces of one operand: an edge on another face's
    /// carrier, or on a face with this one's key in its own body, reads
    /// this one as an edge with no record does.
    #[test]
    fn a_record_of_another_face_says_nothing_of_this_one() {
        let (b, wall) = (band(), wall());
        let other = FaceKey::from(slotmap::KeyData::from_ffi((1 << 32) | 9));
        for who in [(Operand::B, other), (Operand::A, wall.face)] {
            let s = leaving(&spline(0.1), 1.0, Which::Start, vec![who]);
            assert_eq!(
                bound_code(&s, Which::Start, &wall, None, b).unwrap(),
                SideCode::Out,
                "a record of {who:?}"
            );
        }
    }

    /// **An edge lying in a plane that no face of its own is glued to is
    /// on it**: a line, a circle and a spline alike. A spline has no
    /// certified bend, so a reading that descends its tie refuses. One
    /// whose tangent lies in the plane and which bends out of it still
    /// reads the side it leaves to.
    #[test]
    fn an_edge_lying_in_an_unglued_plane_is_on_it() {
        let (b, floor) = (band(), floor());
        let o = Point3::origin();
        let circle = |toward: Vec3<f64>| {
            Curve3::circle(
                o + toward,
                Vec3::unit_x().cross(toward),
                geom_core::Size::fixture(1.0),
                -toward,
            )
        };
        let bowed = |toward: Vec3<f64>| {
            nurbs(
                [1.0; 3],
                [
                    o,
                    o + Vec3::unit_x() * 0.5,
                    o + Vec3::unit_x() * 0.9 + toward * 0.5,
                ],
            )
        };
        let (y, z) = (Vec3::unit_y(), Vec3::unit_z());
        for which in [Which::Start, Which::End] {
            let read = |carrier: &Curve3<f64>| {
                bound_code(
                    &leaving(carrier, 1.0, which, NOTHING),
                    which,
                    &floor,
                    None,
                    b,
                )
                .unwrap()
            };
            let line = Curve3::line(o, geom_core::UnitVec3::along(Vec3::unit_x()));
            assert_eq!(read(&line), SideCode::On);
            for (what, lying, up, down) in [
                ("circle", circle(y), circle(z), circle(-z)),
                ("spline", bowed(y), bowed(z), bowed(-z)),
            ] {
                assert_eq!(read(&lying), SideCode::On, "{what} in the plane");
                assert_eq!(read(&up), SideCode::Out, "{what} up");
                assert_eq!(read(&down), SideCode::In, "{what} down");
            }
        }
    }

    /// **An edge lying in a curved face that no face of its own is glued to
    /// is on it, and one tangent to the face is on the side it bends away
    /// to**, at either bound: on a cone, and on a spline wall, whose bend is
    /// not certified at the vertex. A straight edge tangent to the wall
    /// across its rulings leaves it at second order, and an arc that bends
    /// more than the wall does goes in.
    ///
    /// Red where a tie against a spline face reads `On` with nothing shown.
    #[test]
    fn an_edge_tangent_to_an_unglued_curved_face_reads_where_it_goes() {
        let (b, o) = (band(), Point3::origin());
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let line = |d: Vec3<f64>| Curve3::line(o, geom_core::UnitVec3::along(d));
        // Down by `k·x²` at `x`: the wall falls by `x²/5`.
        let falling = |k: f64| nurbs([1.0; 3], [o, o + x * 0.25, o + x * 0.5 - z * (0.25 * k)]);
        // The cone about `x + z`'s own axis whose tangent plane at the origin
        // is `z = 0`: its ruling there runs along `x`.
        let half = core::f64::consts::FRAC_PI_4;
        let axis = Vec3::new(half.cos(), 0.0, -half.sin());
        let cone_surface = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(o - x, axis, y),
            geom::ConeSlope::fixture_half_angle(half),
        ));
        let bend = FaceBend::at(&cone_surface, geom_brep::FaceSense::ALONG, o);
        let cone = face(cone_surface, bend);
        let rows = [
            (&cone, "the ruling", line(x), SideCode::On),
            (&cone, "across the rulings", line(y), SideCode::Out),
            (&cone, "bent in", falling(0.2), SideCode::In),
            (&cone, "bent out", falling(-0.2), SideCode::Out),
            (&wall(), "the ruling", line(y), SideCode::On),
            (&wall(), "across the rulings", line(x), SideCode::Out),
            (&wall(), "bent as the wall", falling(0.2), SideCode::On),
            (&wall(), "bent more", falling(0.3), SideCode::In),
            (&wall(), "bent less", falling(0.1), SideCode::Out),
        ];
        for (face, what, carrier, want) in rows {
            for which in [Which::Start, Which::End] {
                let s = leaving(&carrier, 0.9, which, NOTHING);
                let kind = face
                    .carried
                    .as_deref()
                    .unwrap()
                    .face
                    .as_ref()
                    .unwrap()
                    .kind();
                assert_eq!(
                    bound_code(&s, which, face, None, b).unwrap(),
                    want,
                    "{what} of {kind:?} at {which:?}"
                );
            }
        }
    }

    /// **An analytic edge in a plane reads `On` it by either route**: a line
    /// and a circle lying in the floor, by the record and by the departure
    /// with none. It pins the two routes' agreement, and holds whichever is
    /// asked first.
    #[test]
    fn a_line_and_a_circle_in_a_plane_answer_alike_with_a_record() {
        let (b, floor) = (band(), floor());
        let y = Vec3::unit_y();
        let line = Curve3::line(Point3::origin(), geom_core::UnitVec3::along(Vec3::unit_x()));
        let circle = Curve3::circle(
            Point3::origin() + y,
            Vec3::unit_x().cross(y),
            geom_core::Size::fixture(1.0),
            -y,
        );
        for carrier in [line, circle] {
            for recorded in [NOTHING, riding(&floor)] {
                let s = leaving(&carrier, 1.0, Which::End, recorded);
                let read = side_read(&s, Which::End, &floor, None, b).unwrap();
                assert_eq!(read.code, SideCode::On, "{:?}", carrier.kind());
                assert!(read.tie.is_some(), "tied: {:?}", carrier.kind());
            }
        }
    }

    /// **The record is read before a glued tangency**: an edge it holds on
    /// the face is on both of the touch's faces, so on their locus, and
    /// what the touch reads of its direction is not asked. Here the touch's
    /// run is unread, which refuses a bound with no record.
    #[test]
    fn the_record_is_read_before_a_glued_touch() {
        let (b, floor) = (band(), floor());
        let touched = |recorded| {
            let mut s = leaving(&spline(0.0), 1.0, Which::Start, recorded);
            let carried = s.carried.as_deref().unwrap();
            s.carried = Some(std::sync::Arc::new(BoundCarriers {
                clear: [false; 2],
                start: carried.start.clone(),
                end: None,
                face: floor.carried.as_deref().unwrap().face.clone(),
                at: carried.at,
                arm: None,
                who: carried.who,
            }));
            let touch = TangentTouch {
                run: super::super::GluedRun::Unread,
                read: DeclarationRead::Spent(super::super::GlueClass::Tangent),
            };
            bound_code(&s, Which::Start, &floor, Some(touch), b)
        };
        assert_eq!(touched(riding(&floor)).unwrap(), SideCode::On);
        let bare = touched(NOTHING);
        assert!(
            matches!(bare, Err(BooleanError::TangencyUnsupported)),
            "{bare:?}"
        );
    }

    /// The rim about the `x` axis through the origin, `x` along it: a rod runs
    /// back from it and a half ball bulges on, both of radius 1 about
    /// `(0, 0, −1)` and outward `+z` at the origin.
    fn rim_at(x: f64) -> crate::rim_wedge::Rim<f64> {
        crate::rim_wedge::Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::new(x, 0.0, -1.0), Vec3::unit_x(), Vec3::unit_z()),
            geom_core::Size::fixture(1.0),
        ))
    }

    /// `operand`'s sector at the origin on `surface`, its start bound the edge
    /// along `carrier` over `[0, t1]` and its end a chord into the material.
    fn on_the_rim(
        operand: Operand,
        surface: geom::Surface<f64>,
        carrier: &Curve3<f64>,
        t1: f64,
    ) -> BoolSector<f64> {
        let own = face(surface, FaceBend::Fitted);
        let s = leaving(carrier, t1, Which::Start, NOTHING);
        let (edge, held) = (
            s.carried.as_deref().unwrap(),
            own.carried.as_deref().unwrap(),
        );
        let carried = BoundCarriers {
            clear: [false; 2],
            start: edge.start.clone(),
            end: None,
            face: held.face.clone(),
            at: held.at,
            arm: held.arm.clone(),
            who: (operand, own.face),
        };
        BoolSector {
            at_vertex: own.at_vertex,
            carried: Some(std::sync::Arc::new(carried)),
            ..s
        }
    }

    /// The rod's sector and the half ball's at a point of their rim, each with
    /// the edge that leaves the rim: a ruling back, and a meridian on.
    fn rod_and_ball() -> [BoolSector<f64>; 2] {
        let axis = geom::Frame::new(Point3::new(0.0, 0.0, -1.0), Vec3::unit_x(), Vec3::unit_z());
        let radius = || geom::Radius::fixture(1.0, Tol::witness());
        let ruling = Curve3::line(
            Point3::origin(),
            geom_core::UnitVec3::along(-Vec3::unit_x()),
        );
        let meridian = Curve3::circle(
            Point3::new(0.0, 0.0, -1.0),
            Vec3::unit_y(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_z(),
        );
        let wall = geom::Surface::Cylinder {
            frame: axis,
            radius: radius(),
        };
        let ball = geom::Surface::Sphere {
            frame: axis,
            radius: radius(),
        };
        [
            on_the_rim(Operand::A, wall, &ruling, 1.0),
            on_the_rim(Operand::B, ball, &meridian, core::f64::consts::FRAC_PI_2),
        ]
    }

    /// **At a junction each bound leaves to its own carrier's side of the
    /// other's**: the rod's ruling is outside the ball, and the ball's meridian
    /// inside the rod's cylinder. The pair's codes hand each the side that is
    /// its own. Red where the side is turned, and where one way's side answers
    /// for both.
    #[test]
    fn each_bound_at_a_junction_leaves_to_its_own_side() {
        let b = band();
        let [rod, ball] = rod_and_ball();
        let rim = rim_at(0.0);
        let read = |s, other, side| {
            leaves_a_rim(&beside(s, other, &[(rim, side)]), Which::Start, other, b).unwrap()
        };
        assert_eq!(read(&rod, &ball, Sign::Positive), Some(SideCode::Out));
        assert_eq!(read(&ball, &rod, Sign::Negative), Some(SideCode::In));
        let (rod_out, ball_in) = (
            beside(&rod, &ball, &[(rim, Sign::Positive)]),
            beside(&ball, &rod, &[(rim, Sign::Negative)]),
        );
        let (rods, balls) = pair_codes(&rod_out, &ball_in, None, b).unwrap();
        assert_eq!((rods.0, balls.0), (SideCode::Out, SideCode::In));
    }

    /// `s` with its start edge beside these rims of `other`'s face.
    fn beside(
        s: &BoolSector<f64>,
        other: &BoolSector<f64>,
        rims: &[(crate::rim_wedge::Rim<f64>, Sign)],
    ) -> BoolSector<f64> {
        let carried = s.carried.as_deref().unwrap();
        let face = other.carried.as_deref().unwrap().who;
        let rims = rims.iter();
        let rims = rims.map(|&(rim, side)| crate::bound_side::BesideRim { face, rim, side });
        let start = BoundCurve {
            rims: rims.collect(),
            ..carried.start.clone().unwrap()
        };
        BoolSector {
            carried: Some(std::sync::Arc::new(BoundCarriers {
                clear: [false; 2],
                start: Some(start),
                end: None,
                face: carried.face.clone(),
                at: carried.at,
                arm: carried.arm.clone(),
                who: carried.who,
            })),
            ..s.clone()
        }
    }

    /// **Either of an edge's two faces says where it leaves a rim**, in either
    /// order: with one rim that holds the edge and one the edge is nowhere on,
    /// a thousand `ε` off it or metres, the side is the first's, and the log is
    /// the same both ways round with nothing open. Two that name opposite sides
    /// are a broken invariant. Red where the first face alone is asked, or where
    /// what the other left open stays.
    #[test]
    fn either_face_of_an_edge_says_where_it_leaves_a_rim() {
        let b = band();
        let [rod, ball] = rod_and_ball();
        let (on, off) = ((rim_at(0.0), Sign::Positive), (rim_at(5.0), Sign::Positive));
        // In band of the ruling's end: neither on it nor off it.
        let astride = (rim_at(3.0 * band().zero()), Sign::Positive);
        // A thousand `ε` off, where a rim can be whose carrier is within `ε` of
        // the vertex: decided off it, and silent on the side.
        let parted = (rim_at(1e3 * band().zero()), Sign::Positive);
        let alone = beside(&rod, &ball, &[parted]);
        assert!(
            leaves_a_rim(&alone, Which::Start, &ball, b)
                .unwrap()
                .is_none()
        );
        for rims in [
            [on, off],
            [off, on],
            [on, astride],
            [astride, on],
            [on, parted],
            [parted, on],
        ] {
            let s = beside(&rod, &ball, &rims);
            let log = geom_core::k_stats::Bracket::open();
            let read = leaves_a_rim(&s, Which::Start, &ball, b).unwrap();
            assert_eq!(read, Some(SideCode::Out));
            let open = log.finish().escalations;
            assert!(open.is_empty(), "{open:?}");
        }
        let turned = beside(&rod, &ball, &[on, (rim_at(0.0), Sign::Negative)]);
        assert!(matches!(
            leaves_a_rim(&turned, Which::Start, &ball, b),
            Err(BooleanError::ClassificationInvariant { .. })
        ));
    }

    /// **A face with no side is not asked which side an edge leaves to**: of two
    /// faces glued on the rim, one with a side read and one with none, the edge
    /// has the one's rim, in either order, and leaves to its side. Red where the
    /// glue hands on the other's.
    #[test]
    fn a_face_with_no_side_is_not_asked_where_an_edge_leaves_a_rim() {
        use super::super::{CoverSide, GluedPairs, JunctionCert, JunctionRim, tagged};
        let [rod, ball] = rod_and_ball();
        let bodies = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let faces: Vec<FaceKey> = bodies.faces().map(|(face, _)| face).collect();
        let (own, partner) = ([faces[0], faces[1]], faces[2]);
        let side = CoverSide::Off(Sign::Positive);
        for covers in [[side, CoverSide::Unread], [CoverSide::Unread, side]] {
            let mut glued = GluedPairs::<f64>::default();
            for (face, cover) in own.into_iter().zip(covers) {
                let rim = JunctionRim {
                    on: rim_at(0.0),
                    alone: true,
                };
                let cert = JunctionCert {
                    kinds: (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Sphere),
                    rim: Some(rim),
                    touch: crate::rim_wedge::Touch::default(),
                };
                glued.verified.junction.insert((face, partner), cert);
                let pair = (tagged(Operand::A, face), tagged(Operand::B, partner));
                glued.one_sided.insert(pair, cover);
            }
            let of = |f| glued.beside_rim(Operand::A, f, Operand::B, partner);
            let rims: Vec<_> = own.into_iter().filter_map(of).collect();
            assert_eq!(rims.len(), 1, "{covers:?}");
            let read = leaves_a_rim(&beside(&rod, &ball, &rims), Which::Start, &ball, band());
            assert_eq!(read.unwrap(), Some(SideCode::Out), "{covers:?}");
        }
    }

    /// **A spline edge leaves the rim as a ruling does**: off the rim across it,
    /// and along its first direction off the rim's plane. Its meeting with the
    /// rim is found by a search, whose attempts may stay open beside the answer.
    /// Red where only a line or a conic is read against the rim.
    #[test]
    fn a_spline_edge_leaves_a_rim_to_its_own_side() {
        let [_, ball] = rod_and_ball();
        let o = Point3::origin();
        let back = -Vec3::unit_x();
        let edge = nurbs(
            [1.0; 3],
            [
                o,
                o + back * 0.5,
                o + back * 0.9 + Vec3::new(0.0, 0.3, -0.05),
            ],
        );
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -1.0), Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let rod = on_the_rim(Operand::A, wall, &edge, 1.0);
        let s = beside(&rod, &ball, &[(rim_at(0.0), Sign::Positive)]);
        let read = leaves_a_rim(&s, Which::Start, &ball, band()).unwrap();
        assert_eq!(read, Some(SideCode::Out));
    }

    /// **Only an edge whose end at this vertex is on the rim leaves it here**:
    /// a ruling that runs to the rim at its far end, and one that is nowhere on
    /// it, are not read. Red where either end answers, or none is asked.
    #[test]
    fn an_edge_on_the_rim_at_its_other_end_does_not_leave_it_here() {
        let [rod, ball] = rod_and_ball();
        for x in [-1.0, 5.0] {
            let rod = beside(&rod, &ball, &[(rim_at(x), Sign::Positive)]);
            let read = leaves_a_rim(&rod, Which::Start, &ball, band()).unwrap();
            assert_eq!(read, None, "a rim at {x}");
        }
    }

    /// **An unglued corner on a recorded edge refuses by the record**, and
    /// quotes no margin: the edge was put on the face by a glue, so there
    /// is no distance to report and no tolerance to offer.
    #[test]
    fn an_unglued_corner_on_a_recorded_edge_quotes_no_margin() {
        let b = band();
        let (own, theirs) = (FaceKey::default(), floor().face);
        for on in [
            BoundTie::Recorded.corner_on(),
            SheetRead::<f64>::Recorded.corner_on(b),
        ] {
            let refused = super::super::unglued_corner(on, (Operand::A, own, theirs), b);
            assert!(
                matches!(
                    refused,
                    BooleanError::RecordedEdgeUngluedFace { operand: Operand::A, face, other }
                        if (face, other) == (own, theirs)
                ),
                "{refused:?}"
            );
            assert!(!refused.to_string().contains("margin"), "{refused}");
        }
    }

    /// **A vertex pair's edges hold the partner's faces that their own
    /// are glued to**: a brick on a brick, corner on corner. Each edge of
    /// the lower's top holds the upper's bottom and each edge of the
    /// upper's bottom the lower's top; the two uprights hold nothing, and
    /// with nothing glued no edge does, nor any of a star read against
    /// no partner vertex.
    #[test]
    fn a_vertex_pairs_edges_hold_the_faces_their_own_are_glued_to() {
        use crate::test_support_fixtures::brick;
        let tol = Tol::witness();
        let lower = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let upper = brick::<f64>((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), tol);
        let corner = |body: &Body<f64>| {
            body.vertices()
                .map(|(v, _)| v)
                .find(|&v| {
                    let p = body.resolve_vertex_point(v, Proven);
                    (p - Point3::new(0.0, 0.0, 1.0)).norm() < 1e-12
                })
                .unwrap()
        };
        let tips = SlitTips::of_pairs([]);
        let read = |one: &dyn Fn(FaceKey, FaceKey) -> bool| {
            let pair = (corner(&lower), corner(&upper));
            PairStars::of([(&lower, &tips), (&upper, &tips)], &[pair], band())
                .unwrap()
                .sectors([&lower, &upper], pair, one, |_, _, _| None, band())
                .unwrap()
        };
        let across = |sectors: &[BoolSector<f64>]| {
            let mut found = sectors.iter().filter(|s| {
                let StarFace::Tangent(n) = s.at_vertex else {
                    return false;
                };
                n.vec().z.abs() > 0.5
            });
            let face = found.next().unwrap().face;
            assert!(found.next().is_none(), "one horizontal face at a corner");
            face
        };
        let bare = read(&|_, _| false);
        let (top, bottom) = (across(&bare[0]), across(&bare[1]));
        let glued = read(&|a, b| (a, b) == (top, bottom));
        for (sectors, partner) in [
            (&glued[0], (Operand::B, bottom)),
            (&glued[1], (Operand::A, top)),
        ] {
            for s in sectors {
                for (dir, edge) in [s.start, s.end].into_iter().zip(bound_curves(s)) {
                    let want = if dir.normalize().z.abs() > 0.5 {
                        NOTHING
                    } else {
                        vec![partner]
                    };
                    assert_eq!(edge.unwrap().recorded, want, "along {dir:?}");
                }
            }
        }
        for s in bare.iter().flatten() {
            for edge in bound_curves(s) {
                assert_eq!(edge.unwrap().recorded, NOTHING, "asked, and nothing glued");
            }
        }
        let alone = build_sectors(
            &lower,
            Operand::A,
            corner(&lower),
            &tips,
            (&Around::default(), &[]),
            None,
            band(),
        )
        .unwrap();
        for edge in alone.iter().flat_map(bound_curves) {
            assert_eq!(edge.unwrap().recorded, NOTHING, "no partner");
        }
    }

    /// **An edge holds the rims of both its faces**, whichever the glue names: a
    /// brick's corner, one of its three faces at a time glued a junction with a
    /// face of the partner's. The two edges that bound it hold the rim and the
    /// third does not. Red where the first of an edge's faces alone hands its
    /// rims on, and where the last does.
    #[test]
    fn an_edge_holds_the_rims_of_either_of_its_faces() {
        use crate::test_support_fixtures::brick;
        let tol = Tol::witness();
        let lower = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let upper = brick::<f64>((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), tol);
        let corner = |body: &Body<f64>| {
            body.vertices()
                .map(|(v, _)| v)
                .find(|&v| {
                    let p = body.resolve_vertex_point(v, Proven);
                    (p - Point3::new(0.0, 0.0, 1.0)).norm() < 1e-12
                })
                .unwrap()
        };
        let tips = SlitTips::of_pairs([]);
        let read = |glued: Option<(FaceKey, FaceKey)>| {
            let pair = (corner(&lower), corner(&upper));
            let stars = PairStars::of([(&lower, &tips), (&upper, &tips)], &[pair], band()).unwrap();
            let beside = |whose, own, partner| {
                (whose == Operand::A && Some((own, partner)) == glued)
                    .then(|| (rim_at(0.0), Sign::Positive))
            };
            let bodies = [&lower, &upper];
            stars
                .sectors(bodies, pair, |_, _| false, beside, band())
                .unwrap()
        };
        let [own, partners] = read(None);
        let partner = partners[0].face;
        assert_eq!(own.len(), 3, "a corner's three faces");
        for face in own.iter().map(|s| s.face) {
            let [sectors, _] = read(Some((face, partner)));
            // Each edge is a bound of the two sectors it parts.
            let held = sectors.iter().flat_map(|s| bound_curves(s).map(|c| (s, c)));
            let held = held.filter(|(_, c)| !c.unwrap().rims.is_empty());
            let at: Vec<_> = held.map(|(s, _)| s.face).collect();
            assert_eq!(at.len(), 4, "two edges, each seen from its two faces");
            assert_eq!(at.iter().filter(|&&f| f == face).count(), 2);
        }
    }

    /// **An edge whose own face is undecided against the plane it lies in
    /// refuses with that pair** (a premise of the departure's `On`, held by
    /// the pair search and not by this reading): the two faces are a pair of the vertex
    /// search themselves, so a tilt between them in the band refuses the
    /// search, whichever pair's bounds read the edge `On` and whichever
    /// operand is asked first. Tilted clear of
    /// the plane, the face is on another surface and the search answers.
    #[test]
    fn an_edge_of_a_face_undecided_against_the_plane_refuses() {
        let (b, floor) = (band(), floor());
        let edge = Curve3::line(Point3::origin(), geom_core::UnitVec3::along(Vec3::unit_x()));
        let search = |tilt: f64, turned: bool| {
            let (sin, cos) = tilt.sin_cos();
            let up = Vec3::new(0.0, cos, sin);
            let lying = leaving(&edge, 1.0, Which::Start, NOTHING);
            let own = BoolSector {
                carried: lying.carried,
                ..hand_sector(
                    (Vec3::unit_x(), up),
                    Vec3::unit_x().cross(up),
                    1.0,
                    1,
                    FaceBend::Plane,
                )
            };
            assert_eq!(
                bound_code(&own, Which::Start, &floor, None, b).unwrap(),
                SideCode::On,
                "the edge lies in the plane at any tilt"
            );
            let body = Body::new();
            let vertex = VertexKey::default();
            let (own, floor) = (core::slice::from_ref(&own), core::slice::from_ref(&floor));
            pair_search(
                ([&body, &body], [vertex, vertex]),
                if turned { [floor, own] } else { [own, floor] },
                &super::super::ReductionContacts::default(),
                |_, _| None,
                |_, _| None,
                &super::super::pinch::Pinches::default(),
                b,
            )
        };
        for turned in [false, true] {
            let undecided = search(3.0 * b.zero(), turned);
            assert!(
                matches!(
                    undecided,
                    Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), BooleanDecision::Coincidence(Coincide::CornerCrossing, _))
                ),
                "{undecided:?}"
            );
            assert!(search(0.1, turned).is_ok(), "on another surface");
        }
    }

    /// **A curved own face as well, and in both operand orders**: a cylinder
    /// through an edge that lies in the plane, its tangent plane along the
    /// edge tilted in the band, refuses the search. Tangent there, the two
    /// are recorded a coincidence that no door glued, which the pass over the
    /// records refuses ([`super::super::fan::Coincident::Frontier`]). Tilted
    /// clear, the cylinder is on another surface and the search answers.
    ///
    /// Red where the search answers for a pair undecided, in either order.
    #[test]
    fn an_edge_of_a_curved_face_undecided_against_the_plane_refuses_in_both_orders() {
        let (b, floor) = (band(), floor());
        let x = Vec3::unit_x();
        let edge = Curve3::line(Point3::origin(), geom_core::UnitVec3::along(x));
        let search = |tilt: f64, turned: bool| {
            let (sin, cos) = tilt.sin_cos();
            let up = Vec3::new(0.0, cos, sin);
            let n = x.cross(up);
            let wall = geom::Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin() - n * 2.0, x, up),
                radius: geom::Radius::fixture(2.0, Tol::witness()),
            };
            let lying = leaving(&edge, 1.0, Which::Start, NOTHING);
            let bend = FaceBend::at(&wall, geom_brep::FaceSense::ALONG, Point3::origin());
            let own = BoolSector {
                carried: lying.carried,
                ..hand_sector((x, up), n, 1.0, 1, bend)
            };
            let on = bound_code(&own, Which::Start, &floor, None, b).unwrap();
            assert_eq!(on, SideCode::On, "the edge lies in the plane at any tilt");
            let body = Body::new();
            let vertex = VertexKey::default();
            let (own, floor) = (core::slice::from_ref(&own), core::slice::from_ref(&floor));
            pair_search(
                ([&body, &body], [vertex, vertex]),
                if turned { [floor, own] } else { [own, floor] },
                &super::super::ReductionContacts::default(),
                |_, _| None,
                |_, _| None,
                &super::super::pinch::Pinches::default(),
                b,
            )
        };
        for turned in [false, true] {
            for tilt in [3.0 * b.zero(), -3.0 * b.zero()] {
                let undecided = search(tilt, turned);
                assert!(
                    matches!(
                        undecided,
                        Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), BooleanDecision::Coincidence(..))
                    ),
                    "{undecided:?}"
                );
            }
            let tangent = search(0.0, turned).unwrap();
            let [record] = &tangent[..] else {
                panic!("one record of the two: {tangent:?}");
            };
            assert!(
                matches!(
                    record.coincident,
                    Some(super::super::fan::Coincident::Frontier(_))
                ),
                "{record:?}"
            );
            assert!(search(0.1, turned).is_ok(), "on another surface");
        }
    }

    /// **A bound on both faces by the record names its ray by its cosine
    /// alone**: its direction off the faces' line, past the band, says
    /// nothing. With no record it refuses.
    #[test]
    fn a_recorded_bound_names_its_ray_off_the_line() {
        let b = band();
        let other = floor();
        let codes = (SideCode::On, SideCode::Out);
        for (sign, want) in [(1.0, true), (-1.0, false)] {
            let m = Vec3::new(sign, 0.0, 0.0);
            let read = |recorded| {
                let s = leaving(&spline(0.1), 1.0, Which::Start, recorded);
                cut_ray(&s, &other, codes, m, true, b)
            };
            assert_eq!(read(riding(&other)).unwrap(), want);
            assert!(read(NOTHING).is_err(), "no record");
        }
    }
}

#[cfg(test)]
#[path = "sector_overlap_rows.rs"]
mod sector_overlap_rows;
