//! `contfp` — point-in-face with typed ON verdicts (ch. 13's `contfv`
//! extern-out-parameter idiom as a proper sum type): the second-level
//! case codes the Boolean's reduction sweep reads, and the face
//! placement every other reader of a point against a face takes (the
//! census, tier 3, the chord join). The point is assumed on the
//! face's plane (the caller's crossing/on-plane decision precedes).
//!
//! Ladder: an ON verdict fires only at a trilean **Zero** (exact within
//! ε — where declared/structural coincidences land, e.g. a crossing
//! point computed from shared geometry); the sliver band escalates
//! typed (F6); definite margins walk on. Interior/exterior then comes
//! from one walk over the outer loop and every ring, which reads each
//! edge on its own CARRIER ([`crate::containment::carrier_loop_side`]): a line is its
//! chord, a circle or ellipse arc is crossed on its conic, and a spiric
//! or spline arc piece by piece on its own carrier.

use std::cell::OnceCell;
use std::rc::Rc;

use geom::cover::to_spheroid;
use geom_brep::recourse::{LeverOnly, Reading, RefusedArm};
use geom_core::k_stats::{Magnitude, decide_magnitude_reported};
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Sign, Vec3};

use crate::body::Body;
use crate::containment::{
    BoundaryRows, CarrierLoop, EdgeContact, OffLoop, OnEdge, OnLoop, ReadEscalation, carrier_loop,
    carrier_loop_side,
};
use crate::entity::{EdgeKey, FaceKey, LoopKey, VertexKey};
use crate::live::{AreaCycle, AreaLoops, CycleLoop, PointRing};
use crate::pieced_arc::OnEdgeAt;
use crate::read_as::AsValue;
use crate::region::{Placed, RegionRefusal};
use crate::stands::Strict;
use crate::validate::decide;
use crate::{Escalation, LoopDecision, Uncrossable};

geom_core::decisions! {
    /// Where a point lies against a face, on the carriers a plane's
    /// containment does not read.
    pub enum ContainRead {
        /// A curved edge's carrier ends at its vertex.
        ///
        /// The distance from a curved edge's carrier end to one of
        /// the edge's stored vertices — a question about the body,
        /// apart from `q`'s own distance to that end
        /// (`ContainRead::ArcEndVertex`, `ContainRead::SpiricEnd`,
        /// `ContainRead::SplineEnd`).
        ArcEndVertex,
        /// The point is on the face's carrier.
        CurvedCarrier,
        /// The point is on a planar face's plane.
        PlaneCarrier,
        /// The point is a one-vertex loop's vertex.
        Vertex,
        /// A straight edge has a length.
        EdgeLength,
        /// The point is on a straight edge.
        Edge,
        /// Which side of the ray an edge's end is on.
        EdgeSide,
        /// An edge's crossing is ahead along the ray.
        EdgeAdvance,
        /// A conic edge's span holds the point.
        ArcSpan,
        /// A conic span's two readings disagree.
        ArcStraddle,
        /// A conic edge winds past a whole turn.
        ArcWound,
        /// The point is an end of a spiric edge.
        SpiricEnd,
        /// The point is clear of a piece of a spiric edge.
        SpiricClear,
        /// The point is on a spiric edge.
        SpiricOn,
        /// A piece of a spiric edge is a point within the band.
        SpiricLeaf,
        /// The point is an end of a spline edge.
        SplineEnd,
        /// The point is clear of a piece of a spline edge.
        SplineClear,
        /// The point is on a spline edge.
        SplineOn,
        /// A piece of a spline edge is a point within the band.
        SplineLeaf,
    }
}

/// The typed `contfp` verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceContainment {
    /// Strictly outside the face.
    Out,
    /// Strictly within the face interior.
    In,
    /// On the interior of a boundary edge (the edge to split).
    OnEdge(EdgeKey),
    /// Coincident with a boundary vertex.
    OnVertex(VertexKey),
}

/// **The question a placement escalated on** (D4 ¶1 (i)): the closed
/// type an escalation of [`contfp`] and the curved doors beside it
/// carries, so its ending is an exhaustive match over the decision rather
/// than a lookup by predicate name ([`Self::ending`]). The planar loop
/// walk's own questions are [`LoopDecision`]'s, and `contfp`'s boundary
/// pre-pass asks the walk's [`LoopDecision::Boundary`] on the same
/// readings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainDecision {
    /// A question of the planar loop walk.
    Loop(LoopDecision),
    /// Whether an arc's carrier ends sit on its stored vertices, asked
    /// where the point lies within the band of an arc's end but clear of
    /// both vertices. Its margin is the end's offset from its vertex, not
    /// the point's distance, so no tolerance it gives places the point.
    ArcEnd,
    /// Whether the point lies on a face's surface. Its pass set is
    /// the caller's: off the surface is a definite `Out` where the caller
    /// asks whether the face holds the point, and a contradiction where
    /// the caller placed the point on the surface (a certified root at
    /// `reduce::wall_crossing`, a residual there). No one sign set is the
    /// decision's, so no margin gives a tolerance to tighten below.
    Carrier,
}

impl From<LoopDecision> for ContainDecision {
    fn from(decision: LoopDecision) -> Self {
        Self::Loop(decision)
    }
}

/// What a placement refusal's decision decides, as a clause: `decision`'s
/// own, or, where the refusal names none, the placement question itself.
#[must_use]
pub const fn placement_subject(decision: Option<ContainDecision>) -> &'static str {
    match decision {
        Some(ContainDecision::Loop(d)) => d.subject(),
        Some(ContainDecision::ArcEnd) => {
            "whether an arc's end lies where its boundary's corner is stored"
        }
        Some(ContainDecision::Carrier) => "whether a point lies on the face's surface",
        None => "whether a point lies inside a face, on its boundary, or outside it",
    }
}

/// The geometry lever of a placement refusal, after "Recourse: " — the one
/// source every rendering of it reads: `decision`'s own, or, where the
/// refusal names none (the point-in-solid door's escalation, the sphere
/// region's, a cone face's nappe read at the Boolean), the placement
/// question's own lever.
#[must_use]
pub const fn placement_lever(decision: Option<ContainDecision>) -> &'static str {
    match decision {
        Some(ContainDecision::Loop(d)) => d.lever(),
        Some(ContainDecision::ArcEnd) => "move the point clear of the arc's end",
        Some(ContainDecision::Carrier) => {
            "move the point exactly onto the face's surface or clearly off it"
        }
        None => "move the point clearly inside or outside the face",
    }
}

/// **The escalations each site raises**: every decision paired with each
/// way its sites' readings can stand, and `None` for a refusal that names
/// no decision. A pair not here is raised nowhere.
pub const CONTAINMENT_RAISED: [(Option<ContainDecision>, Escalation); 9] = {
    use Escalation::{Margin, Straddle};
    use LoopDecision::{ArcSpan, Boundary, Plane, Ray};
    [
        (None, Margin),
        (Some(ContainDecision::Loop(Boundary)), Margin),
        (Some(ContainDecision::Loop(Boundary)), Straddle),
        (Some(ContainDecision::Loop(Ray)), Margin),
        (Some(ContainDecision::Loop(ArcSpan)), Margin),
        (Some(ContainDecision::Loop(ArcSpan)), Straddle),
        (Some(ContainDecision::Loop(Plane)), Margin),
        (Some(ContainDecision::ArcEnd), Margin),
        (Some(ContainDecision::Carrier), Margin),
    ]
};

impl ContainDecision {
    /// Every decision, for the rows that sample them.
    pub const ALL: [Self; 6] = [
        Self::Loop(LoopDecision::Boundary),
        Self::Loop(LoopDecision::Ray),
        Self::Loop(LoopDecision::ArcSpan),
        Self::Loop(LoopDecision::Plane),
        Self::ArcEnd,
        Self::Carrier,
    ];

    /// The one ending an escalation of this decision carries, read at
    /// `reading` (D4 ¶1 (i)), from the shared table.
    #[must_use]
    pub fn ending(
        self,
        escalation: Escalation,
        diag: &Indeterminate,
        reading: impl Into<geom_brep::recourse::ReadAt>,
    ) -> String {
        self.end(escalation.arm(diag)).render(reading)
    }

    /// [`Self::ending`]'s [`geom_brep::recourse::End`], which a reader at
    /// rest stands the refusal by too.
    #[must_use]
    pub fn end(self, arm: RefusedArm<'_>) -> geom_brep::recourse::End<'_> {
        use geom_brep::recourse::End;
        let lever = placement_lever(Some(self));
        match self {
            Self::Loop(d) => d.end(arm),
            Self::ArcEnd | Self::Carrier => End::Lever(LeverOnly { lever }, arm),
        }
    }

    /// The decision's lever alone on `escalation`'s arm, with the
    /// unreadable-margin note on a poisoned margin: its ending at a door
    /// that offers no tolerance for it (the Boolean's, `refusal_routes`),
    /// read at the build.
    #[must_use]
    pub fn lever_ending(self, escalation: Escalation, diag: &Indeterminate) -> String {
        LeverOnly {
            lever: placement_lever(Some(self)),
        }
        // reads-at: build — the placement lever's ending, read at the build
        .recourse(escalation.arm(diag), Reading::Build)
    }
}

/// The one ending of an escalation that names `decision` or, `None`, no
/// decision (the unnamed lever alone), read at `reading`.
#[must_use]
pub fn placement_ending(
    decision: Option<ContainDecision>,
    escalation: Escalation,
    diag: &Indeterminate,
    reading: impl Into<geom_brep::recourse::ReadAt>,
) -> String {
    placement_end(decision, escalation.arm(diag)).render(reading)
}

/// [`placement_ending`]'s [`geom_brep::recourse::End`], which a reader at
/// rest stands the refusal by too.
#[must_use]
pub(crate) fn placement_end(
    decision: Option<ContainDecision>,
    arm: RefusedArm<'_>,
) -> geom_brep::recourse::End<'_> {
    match decision {
        Some(decision) => decision.end(arm),
        None => geom_brep::recourse::End::Lever(
            LeverOnly {
                lever: placement_lever(None),
            },
            arm,
        ),
    }
}

/// The unnamed placement's ending on `arm`, read at `reading`: its lever
/// alone, with the unreadable-margin note on a poisoned margin — the
/// `None` arm of [`placement_ending`], for a refusal that holds its
/// readings in a shape of its own rather than as one escalation.
#[must_use]
pub fn unnamed_placement_ending(
    arm: RefusedArm<'_>,
    reading: impl Into<geom_brep::recourse::ReadAt>,
) -> String {
    let reading: geom_brep::recourse::ReadAt = reading.into();
    LeverOnly {
        lever: placement_lever(None),
    }
    .recourse(arm, reading)
}

/// Typed refusal of [`contfp`].
///
/// `Clone`/`PartialEq` because a consumer CARRIES this refusal rather
/// than restating it: the tier-3′ census holds it inside
/// [`CensusUnsupportedCause::Containment`](crate::CensusUnsupportedCause::Containment),
/// and [`ValidationError`](crate::ValidationError) is a cloneable,
/// comparable value.
#[derive(Debug, Clone, PartialEq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(ContainErrorKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum ContainError {
    /// A margin landed in the sliver band — the pair is
    /// ill-conditioned at this ε.
    Escalated {
        /// The question it escalated on; `None` where the point-in-solid
        /// door or the sphere region raised it, which name none.
        decision: Option<ContainDecision>,
        /// How its refused reading stands.
        escalation: Escalation,
        /// The escalation diagnostics (named predicate inside).
        diag: Indeterminate,
    },
    /// No ray of a planar loop walk's schedule settled against this loop
    /// — each grazed or gave nothing to read
    /// ([`crate::ray_walk::NoRaySettled`]). A curved face's region walk
    /// reads the face's whole boundary, and its exhaustion is the solid
    /// door's ([`Self::Curved`],
    /// [`PointInSolidError::RegionRayExhausted`](crate::solid_contain::PointInSolidError::RegionRayExhausted)).
    RayExhausted(LoopKey),
    /// The face the caller passed does not resolve in this body.
    StaleFace(FaceKey),
    /// A loop of the face has no extent (a single point, or a self-loop
    /// whose curve has not arrived): it bounds no region a point could be
    /// placed against. Its standing is the crate's one
    /// lone-loop standing (`live::LONE_LOOP_REFUSAL`).
    EmptyLoop(LoopKey),
    /// The in-plane walk refused a loop
    /// ([`PointInLoopError::CorruptLoop`](crate::PointInLoopError::CorruptLoop), carried).
    LoopUnreadable(LoopKey),
    /// The walk could not read a loop at this point: an edge of it it
    /// could not cross stood in the way of every ray.
    Uncrossable(Uncrossable),
    /// A curved face's chart read refused. The reads are the solid
    /// door's own, so the refusal is its, carried whole.
    Curved(crate::solid_contain::PointInSolidError),
    /// The point lies in the band of an arc's end, and the vertex pass
    /// placed it definitely clear of both of the edge's stored corners
    /// ([`ContainDecision::ArcEnd`]'s definite arm, D4 ¶1 (iv)). Two
    /// definite readings that disagree, carried with the arc's ends
    /// read against those corners.
    ArcEndClearOfCorners(Box<ArcEndGaps>),
}

impl ContainError {
    /// What this refusal is to a ladder over several points
    /// ([`geom_core::ladder::Refusal`]), beside the variants it reads:
    /// an escalation by its margin; a schedule no ray settled in band; a
    /// loop the door cannot read a limit; a curved face's refusal as the
    /// solid door states it; a face that does not resolve, or two
    /// definite readings of an arc's end that disagree, a refusal of the
    /// whole query ([`geom_core::ladder::Aborts`]).
    pub(crate) fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::Escalated { diag, .. } => Ok(Refusal::Margin(*diag)),
            Self::RayExhausted(_) => Ok(Refusal::InBand),
            Self::EmptyLoop(_) => Ok(crate::live::LONE_LOOP_REFUSAL),
            Self::LoopUnreadable(_) | Self::Uncrossable(_) => Ok(Refusal::Limit),
            Self::Curved(e) => e.refusal(),
            Self::StaleFace(_) | Self::ArcEndClearOfCorners(_) => Err(Aborts),
        }
    }
}

/// **An arc's two carrier ends read against its edge's two stored
/// corners** (`ContainRead::ArcEndVertex`), every one decided: what
/// [`ContainError::ArcEndClearOfCorners`] carries. The two passes of
/// [`boundary_pre_pass`] part only by as much as an end sits off its
/// corner: the boundary reading puts the point at an end on its raw
/// chord to the end's point, the distance the vertex pass reads to the
/// corner. So where every end lies at a corner the parting is the band's,
/// reachable only at `K < 2`, which no run admits. Certification pins
/// each end within the run's zero band of its corner (`geom_brep`'s
/// `carrier_endpoint_{start,end}`), and the ends here are read through
/// the same `Curve3::eval`, so an end off both corners is read where a
/// caller's band is finer than the run's, or where the certifier's
/// distance and this reading's part by rounding across a band whose
/// width `(K − 1)·zero` is narrower than that rounding: the kernel's two
/// readings of one end disagreeing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcEndGaps {
    /// The arc's edge.
    pub(crate) edge: EdgeKey,
    /// `gaps[i][j]`: the carrier's start (`i = 0`) or end (`i = 1`)
    /// against the edge's start (`j = 0`) or end (`j = 1`) corner, in
    /// the loop's order, with the margin each was decided on.
    pub(crate) gaps: [[(Magnitude, MarginDiag); 2]; 2],
    /// The band they were decided against.
    pub(crate) band: Band,
}

impl ArcEndGaps {
    /// The end of the arc that lies definitely off both corners, as its
    /// gap to its own corner and then to the other: its own is the one
    /// the other end does not lie at, or the one of its own index where
    /// that end lies at neither. `None` where every end lies at a corner.
    fn off_end(&self) -> Option<(MarginDiag, MarginDiag)> {
        let off =
            |end: &[(Magnitude, MarginDiag); 2]| end.iter().all(|(m, _)| *m == Magnitude::Positive);
        let i = self.gaps.iter().position(off)?;
        let other = self.gaps[1 - i];
        let own = other
            .iter()
            .position(|(m, _)| *m == Magnitude::Zero)
            .map_or(i, |j| 1 - j);
        Some((self.gaps[i][own].1, self.gaps[i][1 - own].1))
    }

    /// Whether an end of the arc lies definitely off both corners.
    #[must_use]
    pub fn off_corner(&self) -> bool {
        self.off_end().is_some()
    }
}

impl core::fmt::Display for ArcEndGaps {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let zero = self.band.zero();
        match self.off_end() {
            Some((own, far)) => write!(
                f,
                "the end lies {own:e} m from its own corner, {far:e} m from the other"
            ),
            None => write!(
                f,
                "each end lies within ±{zero:e} of one corner, a parting this K cannot resolve"
            ),
        }
    }
}

// Each arm names WHAT STOPPED, the loop, edge or face it stopped at
// (`Escalated` names its decision instead, and `Curved` is the solid
// door's own sentence), and the repair that moves it where one does,
// because a consumer that carries this refusal renders it verbatim and
// adds no sentence of its own. `RayExhausted` and `Uncrossable` want
// different repairs — move the geometry, re-model the loop — so
// one shared tail would name the wrong one.
//
// `Escalated` renders its margin's payload and its decision's one ending
// at a build ([`placement_ending`]); `Curved` delegates to the carried
// refusal's own `Display`.
impl ContainError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Escalated {
                decision,
                escalation,
                diag,
            } => write!(
                f,
                "contfp: {}",
                geom_brep::recourse::undecided_at(
                    diag,
                    placement_subject(*decision),
                    at.map(|at| placement_ending(*decision, *escalation, diag, at)),
                )
            ),
            Self::RayExhausted(lp) => write!(
                f,
                concat!(
                    "contfp: ",
                    geom_core::undecided!("whether the point lies in loop {} of the face", payload)
                ),
                lp,
                crate::ray_walk::NoRaySettled
            ),
            Self::StaleFace(face) => {
                write!(f, "contfp: face {face} does not resolve in this body")
            }
            Self::EmptyLoop(lp) => write!(
                f,
                "contfp: loop {lp} of the face is a single point or not drawn yet, so \
                 it bounds no region to place a point against"
            ),
            Self::LoopUnreadable(lp) => write!(
                f,
                "contfp: the in-plane walk could not read loop {lp} of the face"
            ),
            Self::Curved(e) => write!(f, "contfp: {}", geom_brep::recourse::read_at(e, at)),
            Self::Uncrossable(u) => write!(
                f,
                "contfp: loop {} of the face cannot be read at edge {}: {u}. Recourse: {}",
                u.r#loop,
                u.edge,
                crate::meeting::CONIC_OUTLINE_RECOURSE
            ),
            Self::ArcEndClearOfCorners(gaps) => write!(
                f,
                "contfp: the point lies at an end of arc {} clear of its corners: {gaps}. \
                 Recourse: {}",
                gaps.edge,
                placement_lever(Some(ContainDecision::ArcEnd))
            ),
        }
    }
}

geom_brep::ended_by_write!(ContainError);

impl std::error::Error for ContainError {}

impl ContainError {
    /// An escalation of `decision` on its own in-band or unreadable
    /// margin.
    fn on(decision: impl Into<ContainDecision>, diag: Indeterminate) -> Self {
        Self::Escalated {
            decision: Some(decision.into()),
            escalation: Escalation::Margin,
            diag,
        }
    }
}

/// The panic for a kernel driver whose own face key a containment door
/// answered [`ContainError::StaleFace`]: a driver reads its faces out of
/// the body, so they resolve.
#[track_caller]
pub(crate) fn driver_face_stale(face: FaceKey) -> ! {
    unreachable!(
        "a kernel driver asked a containment door about face {face:?}, which does not \
         resolve: a driver reads its faces out of the body, and {}",
        crate::live::NAMES_ONLY_LIVE
    )
}

/// `face`'s outer loop and rings ([`crate::live::FaceView::loops`]), the face
/// the caller's key.
fn face_loops<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<AreaLoops<'_, T>, ContainError> {
    body.face(face)
        .ok_or(ContainError::StaleFace(face))?
        .area_loops()
        .map_err(|no| ContainError::EmptyLoop(no.r#loop))
}

/// **`contfp`** — classifies point `q` (already on the plane of `face`,
/// with unit plane normal `normal`) against the face. Sweep order is
/// deterministic: the boundary pre-pass ([`boundary_pre_pass`] —
/// vertices over ALL loops first, then edge interiors over all loops)
/// decides every ON case before ray parity runs.
///
/// # Errors
///
/// [`ContainError`] — sliver escalations or unwalkable topology.
pub fn contfp<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<FaceContainment, ContainError> {
    contfp_decided(body, face, normal, q, band).map(|(at, _)| at)
}

/// Whether `q`, placed off every edge of a loop by the boundary pass, is
/// inside that loop's region: the walk that trusts the pass.
fn inside_read<T: geom_brep::ScalarLanes>(
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> impl Fn(&(LoopKey, OffLoop<T>)) -> Result<bool, ContainError> {
    move |(lk, read)| Ok(carrier_loop_side(*lk, read, normal, q, band)?)
}

/// **[`contfp`]'s reading against one loop alone**: its boundary pass
/// ([`cycles_pre_pass`]: the loop's vertices, then its edges, each on
/// its own carrier) over `r#loop`, then the region that loop bounds, by
/// the walk that trusts the pass. A point on the loop is named at the
/// vertex or edge it lies on. Check 9's nesting arm reads a ring's
/// vertices against its face's outer loop through it, so check 9 and the
/// face door read one loop through one instrument.
///
/// # Errors
///
/// As [`contfp`].
pub(crate) fn loop_placement<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    r#loop: LoopKey,
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<FaceContainment, ContainError> {
    let cycle = body.area_cycle(r#loop).map_err(|miss| match miss {
        crate::live::NoArea::Torn => ContainError::LoopUnreadable(r#loop),
        crate::live::NoArea::Point | crate::live::NoArea::Undescribed => {
            ContainError::EmptyLoop(r#loop)
        }
    })?;
    let (normal, q) = (normal.map(T::without_tangent), q.map(T::without_tangent));
    let read = match cycles_pre_pass(&[cycle], &[], q, band)? {
        PrePass::On(on, _) => return Ok(on),
        PrePass::Off(read) => read,
    };
    let inside_one = inside_read(normal, q, band);
    let mut inside = true;
    for one in &read {
        inside &= inside_one(one)?;
    }
    Ok(if inside {
        FaceContainment::In
    } else {
        FaceContainment::Out
    })
}

/// [`contfp`], with the margin that decided an `OnEdge` or `OnVertex`
/// verdict (`None` for `In` and `Out`, which decide no coincidence).
/// A site that reads a face of either kind reads
/// [`placement_unheld`], the one dispatch, rather than this beside
/// the curved door.
///
/// # Errors
///
/// As [`contfp`].
pub(crate) fn contfp_decided<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<(FaceContainment, Option<OnEdgeAt>), ContainError> {
    let (normal, q) = (normal.map(T::without_tangent), q.map(T::without_tangent));
    contfp_by_value(body, face, normal, q, band)
}

/// [`contfp_decided`] of a point and a normal on the value channel, where
/// it decides.
///
/// # Errors
///
/// As [`contfp`].
fn contfp_by_value<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T::Value>,
    q: Point3<T::Value>,
    band: Band,
) -> Result<(FaceContainment, Option<OnEdgeAt>), ContainError> {
    let loops = face_loops(body, face)?;

    let read = match boundary_pre_pass(&loops, q, band)? {
        PrePass::On(on, margin) => return Ok((on, Some(margin))),
        PrePass::Off(read) => read,
    };

    // Interior/exterior: inside the outer loop AND outside every ring,
    // each read on its edges' own carriers by a walk that trusts the
    // pre-pass above — `q` is definitely off every edge — so it answers
    // inside or outside.
    let inside = inside_read(normal, q, band);
    let Some((outer, rings)) = read.split_first() else {
        unreachable!("the pre-pass reads every loop of the face, and a face has its outer loop")
    };
    if !inside(outer)? {
        return Ok((FaceContainment::Out, None));
    }
    for ring in rings {
        if inside(ring)? {
            return Ok((FaceContainment::Out, None));
        }
    }
    Ok((FaceContainment::In, None))
}

/// **Boundary containment** for an on-carrier point against a CURVED
/// face: the shared boundary pre-pass ([`boundary_pre_pass`]), and
/// nothing after it. `None` is the honest remainder: this walk answers
/// about the BOUNDARY only, and the interior/exterior question belongs
/// to [`curved_face_containment`].
///
/// # Errors
///
/// [`ContainError`] — sliver escalations or unwalkable topology.
pub(super) fn curved_boundary_containment<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Result<Option<(FaceContainment, OnEdgeAt)>, ContainError> {
    boundary_by_value(body, face, q.map(T::without_tangent), band)
}

/// [`curved_boundary_containment`] of a point on the value channel, where
/// it decides.
///
/// # Errors
///
/// As [`curved_boundary_containment`].
fn boundary_by_value<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T::Value>,
    band: Band,
) -> Result<Option<(FaceContainment, OnEdgeAt)>, ContainError> {
    let loops = face_loops(body, face)?;
    Ok(match boundary_pre_pass(&loops, q, band)? {
        PrePass::On(on, margin) => Some((on, margin)),
        PrePass::Off(_) => None,
    })
}

/// **The shared boundary pre-pass**: vertex coincidence over ALL
/// loops FIRST — an edge-interior verdict must never shadow a vertex
/// coincidence, across loops exactly as within one (the invariant
/// [`contfp`] always stated; running it per loop let an outer-edge
/// hit shadow a ring vertex, fixed here with its red-then-green row
/// below) — then edge interiors over all loops, each edge on the row
/// its carrier has: a `Line` is the distance to its closed segment
/// ([`crate::ray_walk::on_segment_margin`]), a circle or an ellipse is asked its
/// own conic and trim, and a spiric or a spline is read piece by piece
/// on its own carrier — all through
/// [`crate::containment::LoopEdge::contact`], the one
/// boundary reading the carrier walk runs too, so a point this pass
/// places off an edge is off it for the walk. This is [`contfp`]'s ONE
/// boundary pass: the walk after it trusts it and runs none of its own.
/// Rows, one home: `ContainRead::Vertex`, `ContainRead::Edge`, `ContainRead::EdgeLength`,
/// — for the conic disposition — [`ContainRead`]'s `Arc*` variants, for
/// the spiric its `Spiric*` ones, and for the spline its `Spline*` ones.
///
/// Which cell holds `q` is the answer (`OnVertex(v)`, `OnEdge(e)`: its
/// consumers read the key), so a cell read in band may be the true
/// holder and no later cell answers past it: a vertex's escalation
/// refuses ahead of every edge, and one loop's ahead of every later loop,
/// as [`crate::containment::CarrierLoop::place_off`] refuses ahead of a later edge.
///
/// The loops are gathered as the body stores them and read on the value
/// channel, `q`'s own: the answer is a selection (`geom-core` README,
/// DL5.3).
fn boundary_pre_pass<T: geom_brep::ScalarLanes>(
    loops: &AreaLoops<'_, T>,
    q: Point3<T::Value>,
    band: Band,
) -> Result<PrePass<T::Value>, ContainError> {
    let cycles: Vec<AreaCycle<'_, T>> = loops.cycles().map(|(lp, _)| lp).collect();
    cycles_pre_pass(&cycles, loops.point_rings(), q, band)
}

/// [`boundary_pre_pass`] over `cycles` and the point rings `points`,
/// whatever face they bound: a face's whole boundary, or one loop of it
/// ([`loop_placement`]).
fn cycles_pre_pass<T: geom_brep::ScalarLanes>(
    cycles: &[AreaCycle<'_, T>],
    points: &[PointRing<T>],
    q: Point3<T::Value>,
    band: Band,
) -> Result<PrePass<T::Value>, ContainError> {
    if let Some((v, margin)) = vertex_pass(vertices_of(cycles.iter().copied(), points), q, band)? {
        return Ok(PrePass::On(v, margin));
    }
    let mut read = Vec::new();
    for &cycle in cycles {
        let lk = cycle.key();
        // question-mark: which — the per-loop place_off (its doc says so).
        match carrier_loop::<AsValue, _, _>(cycle, ROWS.conic(), band)?
            .place_off(q, ROWS, band)
            .map_err(boundary_escalation)?
        {
            Ok(off) => read.push((lk, off)),
            Err(OnLoop { lp, edge, on }) => {
                // question-mark: which — the point is on this edge, and its answer names it.
                let (at, margin) = on_loop(&lp, (edge, on), band)?;
                return Ok(PrePass::On(at, margin));
            }
        }
    }
    Ok(PrePass::Off(read))
}

/// The refusal of an edge's reading in the pre-pass.
fn boundary_escalation(e: ReadEscalation) -> ContainError {
    ContainError::Escalated {
        decision: Some(LoopDecision::Boundary.into()),
        escalation: e.escalation,
        diag: e.diag,
    }
}

/// The vertices of `cycles`, loop by loop, then those of the point rings
/// `points`, each with its point.
fn vertices_of<'l, T: geom_brep::ScalarLanes>(
    cycles: impl Iterator<Item = AreaCycle<'l, T>>,
    points: &'l [PointRing<T>],
) -> impl Iterator<Item = (VertexKey, Point3<T::Value>)> {
    cycles
        .flat_map(|lp| loop_cycle_points(lp.cycle_loop()))
        .map(|(v, _, p)| (v, p))
        .chain(
            points
                .iter()
                .flat_map(|ring| ring.vertices.iter().map(|&v| (v, ring.point))),
        )
        .map(|(v, p)| (v, p.map(T::without_tangent)))
}

/// [`cycles_pre_pass`]'s first pass: the first of `vertices` that holds `q`,
/// with its margin.
fn vertex_pass<V: Decide>(
    vertices: impl Iterator<Item = (VertexKey, Point3<V>)>,
    q: Point3<V>,
    band: Band,
) -> Result<Option<(FaceContainment, OnEdgeAt)>, ContainError> {
    for (v, p) in vertices {
        // question-mark: which — the answer names which vertex holds the point.
        if let Some(margin) = one_vertex_at(ContainRead::Vertex, q, p, band)
            .map_err(|why| ContainError::on(LoopDecision::Boundary, why.erased()))?
        {
            return Ok(Some((FaceContainment::OnVertex(v), margin.into())));
        }
    }
    Ok(None)
}

/// **What the pre-pass answers of a point on edge `i` of `lp`**, `on` where
/// the loop's readings put it ([`CarrierLoop::edge_readings`]).
fn on_loop<V: Decide>(
    lp: &CarrierLoop<V>,
    (i, on): (usize, OnEdge),
    band: Band,
) -> Result<(FaceContainment, OnEdgeAt), ContainError> {
    match on {
        OnEdge::On(on) => Ok((FaceContainment::OnEdge(lp.keys[i]), on)),
        // Within the band of a curved edge's END, which the vertex
        // pass above placed definitely clear of both of this edge's
        // vertices. The end is read exactly (a circle through its
        // radius, an ellipse, a spiric or a spline as a distance from
        // `q`), so the two passes disagree only by as much as the
        // carrier's ends sit off the stored vertices, on its own row
        // (`ContainRead::ArcEndVertex`). Certification pins each
        // carrier end within the run's zero band of its vertex
        // (`geom_brep`'s `carrier_endpoint_{start,end}` rows), and the
        // ends are read through the same `Curve3::eval`; [`ArcEndGaps`]
        // says where each of its arms is read. An end in band of a
        // corner escalates on that margin; with every one decided,
        // the finding carries them.
        OnEdge::End => {
            let Some(carrier_ends) = lp.edges[i].carrier_ends() else {
                unreachable!("only a curved arc reads End")
            };
            let ([c0, c1], v0, v1) = (
                carrier_ends,
                lp.verts[i],
                lp.verts[(i + 1) % lp.verts.len()],
            );
            let gap = |c: Point3<V>, v: Point3<V>| {
                decide_magnitude_reported(ContainRead::ArcEndVertex, Margin::norm3(v - c), band)
                    .map_err(|diag| ContainError::on(ContainDecision::ArcEnd, diag.erased()))
            };
            let gaps = [[gap(c0, v0)?, gap(c0, v1)?], [gap(c1, v0)?, gap(c1, v1)?]];
            Err(ContainError::ArcEndClearOfCorners(Box::new(ArcEndGaps {
                edge: lp.keys[i],
                gaps,
                band,
            })))
        }
    }
}

/// Every cell of a face's boundary that holds a point ([`face_cells_at`]).
#[derive(Default)]
pub(crate) struct CellsAt {
    /// The vertices, each once, those of a lone-vertex loop among them.
    pub(crate) vertices: Vec<VertexKey>,
    /// The edges that hold it between their ends, each once: none with an end
    /// among [`Self::vertices`].
    pub(crate) edges: Vec<EdgeKey>,
}

/// **Every cell of `face`'s boundary that holds `q`**, where a placement
/// ([`boundary_pre_pass`]) names the first that it meets. A face can hold a
/// point in several: a corner of it on another of its own edges, two of its
/// edges that touch, two vertices at one place.
///
/// Read by the pre-pass's own rows, so the cell that it names is among them.
/// `at` is a cell that the caller holds `q` in, taken as read, and so is a
/// vertex on the same [`crate::PointKey`] as one: a posed box is no point apart
/// from itself by its values. An edge with an end among the vertices is not
/// asked: it bounds the face there by that end.
///
/// `census::solid_cells_at` gathers the same of a solid. It stays apart: it is
/// asked of edges and not of loops, keeps no reason of a refusal, and is
/// recorded under the census's own reads.
///
/// # Errors
///
/// As the pre-pass: a cell read in band refuses, since it may hold the point.
/// `None` where an edge's own reading does not place the point.
pub(crate) fn face_cells_at<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (face, at): (FaceKey, FaceContainment),
    q: Point3<T>,
    band: Band,
) -> Result<Option<CellsAt>, ContainError> {
    let key = |v| body.get_vertex(v).map(|v| v.point);
    let known = |u| matches!(at, FaceContainment::OnVertex(v) if u == v || key(u) == key(v));
    let q = q.map(T::without_tangent);
    let boundary = |why: Indeterminate| ContainError::on(LoopDecision::Boundary, why);
    let loops = face_loops(body, face)?;
    let cycles: Vec<AreaCycle<'_, T>> = loops.cycles().map(|(lp, _)| lp).collect();
    let mut cells = CellsAt::default();
    let vertices = (cycles.iter())
        .flat_map(|&lp| loop_cycle_points(lp.cycle_loop()))
        .map(|(v, _, p)| (v, p))
        .chain(
            (loops.point_rings().iter())
                .flat_map(|ring| ring.vertices.iter().map(|&v| (v, ring.point))),
        );
    for (v, p) in vertices {
        if cells.vertices.contains(&v) {
            continue;
        }
        if known(v)
            || one_vertex_at(ContainRead::Vertex, q, p.map(T::without_tangent), band)
                .map_err(|why| boundary(why.erased()))?
                .is_some()
        {
            cells.vertices.push(v);
        }
    }
    for &cycle in &cycles {
        let ends = loop_cycle_points(cycle.cycle_loop());
        let n = ends.len();
        let held = |i: usize| cells.vertices.contains(&ends[i % n].0);
        if (0..n).all(|i| held(i) || held(i + 1)) {
            continue;
        }
        // question-mark: not-a-search — a loop left unread may hold the point in a cell not named.
        let lp = carrier_loop::<AsValue, _, _>(cycle, ROWS.conic(), band)?;
        for (i, edge) in lp.edges.iter().enumerate() {
            if held(i) || held(i + 1) || cells.edges.contains(&lp.keys[i]) {
                continue;
            }
            let on = at == FaceContainment::OnEdge(lp.keys[i])
                || match edge
                    .contact((lp.verts[i], lp.verts[(i + 1) % n]), q, ROWS, band)
                    .map_err(|e| ContainError::Escalated {
                        decision: Some(LoopDecision::Boundary.into()),
                        escalation: e.escalation,
                        diag: e.diag,
                    })? {
                    EdgeContact::Off => false,
                    EdgeContact::On(_) => true,
                    EdgeContact::End | EdgeContact::Unread => return Ok(None),
                };
            if on {
                cells.edges.push(lp.keys[i]);
            }
        }
    }
    Ok(Some(cells))
}

/// What [`boundary_pre_pass`] found: a boundary verdict, or every loop
/// read on its carriers — with `q` definitely off each of their edges —
/// for the walk that follows.
enum PrePass<T: geom_core::Real> {
    On(FaceContainment, OnEdgeAt),
    /// Every loop read on its carriers, with the read that put `q` off
    /// each of its edges.
    Off(Vec<(LoopKey, OffLoop<T>)>),
}

/// The pre-pass's rows ([`crate::containment::LoopEdge::contact`]).
const ROWS: BoundaryRows<ContainRead> = crate::rows::CONTACT;

/// **Point-in-face containment on a CURVED face** — the face-level
/// analog of the solid door's hit test, and the door the curved sweep
/// arm's frontier names.
///
/// The boundary walk runs first and unchanged
/// ([`curved_boundary_containment`]): an ON verdict is an ON verdict
/// whatever the surface is. Then the CARRIER: a face is a subset of its
/// surface, so a point definitely off the surface is definitely outside
/// the face, and saying so here is what keeps the region reading below
/// from answering about a point that is not on the surface at all.
///
/// Only then does this ask the interior question, of the face's region
/// read from its boundary edges, rings included, by the one reading the
/// ray lane takes too: [`crate::sphere_region`], [`crate::torus_region`]
/// and, for a cylinder or a cone, [`crate::ruled_region`]
/// ([`sphere_face_containment`], [`torus_face_containment`],
/// [`ruled_face_containment`]). Nothing is read in a chart there. A
/// spline face has neither an implicit carrier nor a closed-form region,
/// so its carrier and its trim are both read on its chart
/// ([`crate::spline_region`]).
///
/// `None` is therefore the honest remainder — a boundary edge the
/// reading has no closed form for, a spline face whose reading did not
/// settle, or a point on the region's boundary that the boundary walk
/// did not place — and the caller keeps its typed frontier door there.
///
/// # Errors
///
/// [`ContainError`] — sliver escalations or unwalkable topology.
pub fn curved_face_containment<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Result<Option<FaceContainment>, ContainError> {
    Ok(match curved_face_placement(body, face, q, band)? {
        CurvedPlacement::OffCarrier => Some(FaceContainment::Out),
        CurvedPlacement::Trim(v) => v,
    })
}

/// [`curved_face_containment`] with its two kinds of `Out` kept apart.
///
/// A point outside a curved face is outside for one of two reasons, and
/// a caller that put the point ON the carrier must not read them as one:
///
/// - [`CurvedPlacement::OffCarrier`]: the point is definitely off the
///   face's SURFACE. For a caller that certified the point onto that
///   surface — a certified root, a residual that decided `Zero` — this
///   CONTRADICTS its own certificate, and the only honest answer is to
///   keep its typed door.
/// - `Trim(Some(FaceContainment::Out))`: the point is on the surface and
///   the face's region excludes it — a sibling face's incidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CurvedPlacement {
    /// Definitely off the face's carrier surface.
    OffCarrier,
    /// On the carrier (or not tested yet, where the boundary walk
    /// already answered): the trim's verdict, `None` for no verdict.
    Trim(Option<FaceContainment>),
}

/// **Where a point lies against a face of any kind**: the one read
/// that places a vertex-on-face record, at rest by the census's confirm
/// and in a boolean's carry onto the pieces of a divided face, and a
/// section witness in its face. On a plane, `q` is first decided on the
/// plane by `on_plane` (the caller's predicate) and `OffCarrier` is that
/// decision's nonzero, then [`placement_unheld`] places it; on a
/// curved face that door places it outright. `Trim(None)` is the curved
/// door's remainder, a face it does not read.
///
/// # Errors
///
/// [`PlacementError::OnPlane`] where the on-plane margin is in band, and
/// [`PlacementError::Door`] carrying the containment door's own refusal.
pub(crate) fn face_placement<N: geom_core::decision::Names, T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
    on_plane: N,
) -> Result<CurvedPlacement, PlacementError> {
    face_placement_charted(body, face, q, band, on_plane).map(|(at, _)| at)
}

/// [`face_placement`], with the chart point a spline face's `In`
/// placement was decided at ([`ChartedPlacement`]'s third), `None` for
/// every other placement and kind.
///
/// # Errors
///
/// As [`face_placement`].
pub(crate) fn face_placement_charted<N: geom_core::decision::Names, T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
    on_plane: N,
) -> Result<(CurvedPlacement, Option<(f64, f64)>), PlacementError> {
    if off_its_plane(body, face, q, band, on_plane).map_err(PlacementError::OnPlane)? {
        return Ok((CurvedPlacement::OffCarrier, None));
    }
    placement_unheld(body, face, q, band)
        .map(|(at, _, foot)| (at, foot.map(|f| f.uv)))
        .map_err(PlacementError::Door)
}

/// **Whether `q` is definitely off a planar `face`'s plane**, by `on_plane`
/// (the caller's predicate): what [`face_placement`] and
/// [`placement_region_first`] ask, each in its own order. Never of a
/// curved face, whose door reads its carrier itself.
///
/// # Errors
///
/// The offset reads in band.
fn off_its_plane<N: geom_core::decision::Names, T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
    on_plane: N,
) -> Result<bool, Indeterminate> {
    let Ok(&geom::Surface::Plane { frame, .. }) = body.proven_face(face).surface() else {
        return Ok(false);
    };
    let offset = Margin::of(geom::plane_offset(frame.origin(), frame.axis(), q));
    decide(on_plane, offset, band)
        .map(|sign| sign != Sign::Zero)
        .map_err(N::erase)
}

/// **Where a point the caller holds on `face`'s carrier lies against
/// the face** ([`crate::held::Held`]): its premise checked where
/// debug assertions are on, then the placement every point gets. An
/// analytic curved face reads its carrier only for a point nothing has
/// settled ([`crate::held::Held::is_settled`]); a settled one is placed in
/// band, and is `OffCarrier` where it reads definitely off, in every build:
/// that is read before the check, which would panic on it. A spline face
/// reads its carrier always, since the point's foot on it is what places
/// it. What `OffCarrier` means at a held point is the caller's to say, at
/// the call.
///
/// # Errors
///
/// The containment door's own refusal.
#[track_caller]
pub(crate) fn placement_on_carrier<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    held: crate::held::Held<T>,
    band: Band,
) -> Result<ChartedPlacement, ContainError> {
    on_carrier_by_value(body, face, held.value(), band)
}

/// [`placement_on_carrier`] of a point on the value channel, where it
/// decides: what a caller asks whose point is a place, or any number it
/// holds without a tangent.
///
/// # Errors
///
/// The containment door's own refusal.
#[track_caller]
pub(crate) fn on_carrier_by_value<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    held: crate::held::Held<T::Value>,
    band: Band,
) -> Result<ChartedPlacement, ContainError> {
    if settled_off_its_wall(body, face, held, band) {
        return Ok((CurvedPlacement::OffCarrier, None, None));
    }
    check_held(body, face, held, band);
    asked_by_value(body, face, held.point(), band, Asked::of(held))
}

/// **How many points of a pair's section were asked to be placed on its
/// faces**, on one thread: a row about such a placement reads it.
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod witnesses {
    use core::cell::Cell;

    std::thread_local! {
        static PLACED: Cell<usize> = const { Cell::new(0) };
    }

    /// One more is asked.
    pub(crate) fn note() {
        PLACED.set(PLACED.get() + 1);
    }

    /// How many were asked while `work` ran, and its value.
    pub(crate) fn during<R>(work: impl FnOnce() -> R) -> (usize, R) {
        let before = PLACED.get();
        let out = work();
        (PLACED.get() - before, out)
    }
}

/// The premise of a point held on `face`'s carrier
/// ([`crate::held::Held::check`]), where debug assertions are on. That
/// check passes a spline by as well; it is asked here first, so that no
/// spline surface is copied to its value for nothing.
#[track_caller]
fn check_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    held: crate::held::Held<T::Value>,
    band: Band,
) {
    if !cfg!(debug_assertions) {
        return;
    }
    if let Some(Ok(surface)) = body.face(face).map(|view| view.surface())
        && geom_brep::is_analytic(surface)
    {
        held.check(&surface.value_view(), band);
    }
}

/// **Where a point the caller holds on a curved `face`'s carrier lies in
/// the face's region, the boundary pre-pass passed over**: the caller has
/// decided that no edge or vertex of the face stands at the point, by a
/// reading of its own, and asks only which side of the boundary it is
/// on. A plane answers `Trim(None)`.
///
/// # Errors
///
/// The containment door's own refusal.
#[track_caller]
pub(crate) fn interior_placement_on_carrier<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    held: crate::held::Held<T>,
    band: Band,
) -> Result<CurvedPlacement, ContainError> {
    let held = held.value();
    if settled_off_its_wall(body, face, held, band) {
        return Ok(CurvedPlacement::OffCarrier);
    }
    check_held(body, face, held, band);
    let read = &DoorReads::once(band);
    curved_interior_placement(FaceDoor { body, face, read }, held.point(), Asked::of(held))
        .map(|(at, _)| at)
}

/// Whether `held` is settled on a curved `face`'s carrier and reads
/// definitely off it ([`crate::held::Held::is_off`]): what settled it is
/// contradicted, a defect at its caller. A plane is not asked, and a spline
/// face reads its carrier in placing the point.
fn settled_off_its_wall<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    held: crate::held::Held<T::Value>,
    band: Band,
) -> bool {
    match body.face(face).map(|view| view.surface()) {
        None | Some(Err(_) | Ok(geom::Surface::Plane { .. })) => false,
        Some(Ok(surface)) => {
            held.is_settled()
                && geom_brep::is_analytic(surface)
                && held.is_off(&surface.value_view(), band)
        }
    }
}

/// **Where a point lies against `face`, with nothing said of its
/// carrier**: the dispatch of every placement, the plane's
/// [`contfp_decided`] (with the face's stored normal, which it reads
/// sign-blind) or the curved [`curved_face_by_value`], whose
/// `OffCarrier` is a reading. A point the caller holds on the carrier
/// goes through [`placement_on_carrier`].
///
/// # Errors
///
/// The containment door's own refusal.
pub(crate) fn placement_unheld<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Result<ChartedPlacement, ContainError> {
    asked_by_value(body, face, q.map(T::without_tangent), band, Asked::Unheld)
}

/// **What a placement past the boundary pre-pass is asked** of an analytic
/// curved face: whether it decides the point on the carrier first.
#[derive(Clone, Copy)]
enum Asked {
    /// A point nothing has settled on the carrier: the carrier is decided
    /// first, and a point off it is `OffCarrier`.
    Unheld,
    /// A point settled on the carrier ([`crate::held::Held::is_settled`]):
    /// the face's region, no carrier decision.
    Settled,
}

impl Asked {
    /// What a point its caller holds on the carrier is asked.
    fn of<T: Decide>(held: crate::held::Held<T>) -> Self {
        if held.is_settled() {
            Self::Settled
        } else {
            Self::Unheld
        }
    }

    /// Whether the point is decided on the carrier before the region.
    const fn decides_carrier(self) -> bool {
        matches!(self, Self::Unheld)
    }
}

/// [`placement_unheld`] and [`placement_on_carrier`] on the value channel,
/// on what is `asked` of a curved face. **Every placement
/// decides here and below**: the face is gathered as the body stores it and
/// read on the value channel ([`crate::read_as::AsValue`]), since where a
/// point lies is a selection (`geom-core` README, DL5.3).
///
/// # Errors
///
/// The containment door's own refusal.
fn asked_by_value<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T::Value>,
    band: Band,
    asked: Asked,
) -> Result<ChartedPlacement, ContainError> {
    let view = body.face(face).ok_or(ContainError::StaleFace(face))?;
    match view.surface() {
        Ok(&geom::Surface::Plane { frame, .. }) => {
            let normal = frame.axis().map(T::without_tangent);
            contfp_by_value(body, face, normal, q, band)
                .map(|(at, margin)| (CurvedPlacement::Trim(Some(at)), margin, None))
        }
        _ => curved_face_by_value(body, face, q, band, asked),
    }
}

/// **Where a point no one holds on `face`'s carrier lies against the
/// face, its region read first**: a planar face's plane is asked of a point
/// the region places strictly inside, and of one the region refuses.
/// Definitely off it is `OffCarrier` at both; so the region's refusal
/// stands only for a point that may be on the plane. A point the region
/// places outside is never refused for its offset, however far the plane is
/// carried to reach it. One on the boundary is there by its distance in
/// space from an edge or a vertex, and asks no more. A curved door reads
/// its carrier itself.
///
/// [`face_placement`] is the other order, where the offset decides first.
///
/// # Errors
///
/// The containment door's own refusal, and [`ContainDecision::Carrier`]
/// where the offset of a point inside the region reads in band.
pub(crate) fn placement_region_first<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Result<CurvedPlacement, ContainError> {
    use geom_core::k_stats::step;
    body.face(face).ok_or(ContainError::StaleFace(face))?;
    let off = || off_its_plane(body, face, q, band, ContainRead::PlaneCarrier);
    let mut off_plane = false;
    let placed = step(
        "a point definitely off the plane is off the face, whatever its region reads",
        || placement_unheld(body, face, q, band),
        |placed| {
            off_plane = placed.is_err()
                && step(
                    "the region has refused already, and its refusal is the answer",
                    off,
                    Result::is_err,
                ) == Ok(true);
            off_plane
        },
    );
    if off_plane {
        return Ok(CurvedPlacement::OffCarrier);
    }
    let (at, _, _) = placed?;
    if at != CurvedPlacement::Trim(Some(FaceContainment::In)) {
        return Ok(at);
    }
    match off() {
        Ok(false) => Ok(at),
        Ok(true) => Ok(CurvedPlacement::OffCarrier),
        Err(diag) => Err(ContainError::on(ContainDecision::Carrier, diag)),
    }
}

/// Why [`face_placement`] placed nothing.
#[derive(Clone, Debug)]
pub(crate) enum PlacementError {
    /// The point's margin from the face's plane is in band.
    OnPlane(Indeterminate),
    /// The containment door refused, its refusal carried whole.
    Door(ContainError),
}

/// The placement behind [`curved_face_containment`] (see
/// [`CurvedPlacement`]); the public door is its projection.
///
/// # Errors
///
/// As [`curved_face_containment`].
pub(crate) fn curved_face_placement<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Result<CurvedPlacement, ContainError> {
    curved_face_by_value(body, face, q.map(T::without_tangent), band, Asked::Unheld)
        .map(|(at, _, _)| at)
}

/// **A face's point door, for a question that places many points of it**:
/// the face's loops and its region, each read once at a band and kept, and
/// each spline edge of them keeping the balls that its pieces are read in
/// ([`SplineArc::keeping`](crate::spline_arc::SplineArc::keeping)). A point
/// is placed as a door built for it alone places it ([`curved_face_placement`]).
///
/// **Nothing kept can be stale.** Each value is a function of the body, the
/// face and the band: the body is borrowed for as long as the reader lives, so
/// no operation changes it under one; the reader is of one face, and a band is
/// told by its numbers. Nothing else is read: no tie, no fact of another face,
/// and no symbolic session, since the engine is asked only at scalars that
/// certify. A spline edge's balls hang on the edge's own copy
/// of its curve here, so no other curve's are served for them. A build decides
/// once what each point's would have decided again, and no record misses it: the
/// engine reads in [`geom_core::k_stats::unlogged`]'s scope. The question's
/// windows hold the reader and drop it, and a copy of a window starts empty.
///
/// **What it holds** is the face's edges once at each of two bands, and at most
/// [`geom::NurbsCurve3::with_span_memo`]'s share for each spline edge.
pub(crate) struct FaceReader<'b, T: geom_core::Real> {
    body: &'b Body<T>,
    face: FaceKey,
    /// Whether what a point's door reads is kept for the next.
    keeps: bool,
    read: std::cell::RefCell<Vec<Rc<DoorReads<T>>>>,
}

impl<'b, T: geom_core::Real> FaceReader<'b, T> {
    /// The door of `face` that keeps nothing: each point has its own.
    pub(crate) fn once(body: &'b Body<T>, face: FaceKey) -> Self {
        Self {
            body,
            face,
            keeps: false,
            read: Default::default(),
        }
    }

    /// The door of `face` that keeps what it reads, for one question.
    pub(crate) fn keeping(body: &'b Body<T>, face: FaceKey) -> Self {
        Self {
            keeps: true,
            ..Self::once(body, face)
        }
    }

    /// The body read.
    pub(crate) fn body(&self) -> &'b Body<T> {
        self.body
    }

    /// The face read.
    pub(crate) fn face(&self) -> FaceKey {
        self.face
    }

    /// What is read at `band`. A question asks at two at most, the sweep's own
    /// and the one that its trim's error sets.
    fn at(&self, band: Band) -> Rc<DoorReads<T>> {
        let mut read = self.read.borrow_mut();
        if let Some(held) = read.iter().find(|held| held.band == band) {
            return Rc::clone(held);
        }
        let new = Rc::new(DoorReads {
            keeps: self.keeps,
            ..DoorReads::once(band)
        });
        if self.keeps {
            read.push(Rc::clone(&new));
        }
        new
    }
}

impl<T: geom_brep::ScalarLanes> FaceReader<'_, T> {
    /// [`curved_face_placement`] of `q` at `band`.
    ///
    /// # Errors
    ///
    /// As [`curved_face_containment`].
    pub(crate) fn curved_placement(
        &self,
        q: Point3<T>,
        band: Band,
    ) -> Result<CurvedPlacement, ContainError> {
        let door = FaceDoor {
            body: self.body,
            face: self.face,
            read: &self.at(band),
        };
        curved_by_value(door, q.map(T::without_tangent), Asked::Unheld).map(|(at, _, _)| at)
    }
}

/// A copy starts a store of its own.
impl<T: geom_core::Real> Clone for FaceReader<'_, T> {
    fn clone(&self) -> Self {
        Self {
            read: Default::default(),
            ..*self
        }
    }
}

impl<T: geom_core::Real> core::fmt::Debug for FaceReader<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            body: _,
            face,
            keeps,
            read,
        } = self;
        f.debug_struct("FaceReader")
            .field("face", face)
            .field("keeps", keeps)
            .field("bands", &read.borrow().len())
            .finish_non_exhaustive()
    }
}

/// A face's vertices, loop by loop and then its point rings, and each of its
/// loops with its edges on their carriers, once it is read: what
/// [`boundary_pre_pass`] reads, in its order.
struct HeldLoops<V: geom_core::Real> {
    vertices: Vec<(VertexKey, Point3<V>)>,
    cycles: Vec<OnceCell<Result<CarrierLoop<V>, ContainError>>>,
}

/// **What a curved face's door reads of its face at one band**: a function of
/// the body, the face and the band, so each is read on the first point that
/// asks it, and a refusal is kept with the rest.
struct DoorReads<T: geom_core::Real> {
    band: Band,
    /// Whether the face's spline edges keep what they read.
    keeps: bool,
    loops: OnceCell<Result<HeldLoops<T::Value>, ContainError>>,
    #[allow(clippy::type_complexity)] // a region, none, or its builder's refusal
    region: OnceCell<Result<Option<FaceRegion<T::Value>>, ContainError>>,
}

impl<T: geom_core::Real> DoorReads<T> {
    /// The reads of one point's door.
    fn once(band: Band) -> Self {
        Self {
            band,
            keeps: false,
            loops: OnceCell::new(),
            region: OnceCell::new(),
        }
    }
}

/// A curved face's door at one band, over what it has read.
struct FaceDoor<'a, T: geom_core::Real> {
    body: &'a Body<T>,
    face: FaceKey,
    read: &'a DoorReads<T>,
}

impl<T: geom_core::Real> Clone for FaceDoor<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: geom_core::Real> Copy for FaceDoor<'_, T> {}

impl<T: geom_brep::ScalarLanes> FaceDoor<'_, T> {
    /// [`boundary_by_value`], off the loops held.
    fn boundary(
        self,
        q: Point3<T::Value>,
    ) -> Result<Option<(FaceContainment, OnEdgeAt)>, ContainError> {
        let band = self.read.band;
        // The loops as the body stores them, gathered while one of them is
        // still to be read.
        let gathered = OnceCell::new();
        let gather = || {
            (gathered
                .get_or_init(|| face_loops(self.body, self.face))
                .as_ref())
            .map_err(ContainError::clone)
        };
        let hold = || {
            let loops = gather()?;
            let cycles: Vec<_> = loops.cycles().map(|(lp, _)| lp).collect();
            Ok(HeldLoops {
                vertices: vertices_of(cycles.iter().copied(), loops.point_rings()).collect(),
                cycles: cycles.iter().map(|_| OnceCell::new()).collect(),
            })
        };
        let HeldLoops { vertices, cycles } =
            (self.read.loops.get_or_init(hold).as_ref()).map_err(ContainError::clone)?;
        if let Some(on) = vertex_pass(vertices.iter().copied(), q, band)? {
            return Ok(Some(on));
        }
        for (i, held) in cycles.iter().enumerate() {
            let read = || {
                let Some((cycle, _)) = gather()?.cycles().nth(i) else {
                    unreachable!("the face's loops are held as they were gathered")
                };
                // question-mark: which — the per-loop place_off (its doc says so).
                let lp = carrier_loop::<AsValue, _, _>(cycle, ROWS.conic(), band)?;
                Ok(if self.read.keeps { lp.keeping() } else { lp })
            };
            let lp = (held.get_or_init(read).as_ref()).map_err(ContainError::clone)?;
            // question-mark: which — the per-loop place_off (its doc says so).
            if let Err(on) = (lp.edge_readings(q, ROWS, band)).map_err(boundary_escalation)? {
                return on_loop(lp, on, band).map(Some);
            }
        }
        Ok(None)
    }

    /// The region's side of `q`, a point on the face's carrier: the last step
    /// of each analytic arm, through the region its kind has
    /// ([`FaceRegion::of`]).
    fn trimmed(self, q: Point3<T::Value>) -> Result<CurvedPlacement, ContainError> {
        let DoorReads {
            band,
            keeps,
            ref region,
            ..
        } = *self.read;
        let build = || {
            let region = FaceRegion::of(self.body, self.face, band).map_err(solid_err)?;
            Ok(region.map(|r| if keeps { r.keeping() } else { r }))
        };
        match region.get_or_init(build) {
            Ok(Some(region)) => region_placement(self.face, region.contains_beside(q, &[], band)),
            Ok(None) => Ok(CurvedPlacement::Trim(None)),
            Err(why) => Err(why.clone()),
        }
    }
}

/// A placement, the margin that decided a boundary verdict, and a
/// spline face's in-trim foot ([`curved_face_by_value`]).
pub(crate) type ChartedPlacement = (
    CurvedPlacement,
    Option<OnEdgeAt>,
    Option<crate::spline_region::Foot>,
);

/// [`curved_face_placement`], with the margin that decided a boundary
/// verdict (`OnEdge`, `OnVertex`), as [`contfp_decided`] keeps it, and
/// the foot a spline face's `In` placement was decided at: the in-trim
/// foot of `q` on the face's own sheet, with the margin that put `q` on
/// it ([`crate::spline_region::spline_face_placement`]), `None` for
/// every other placement and every other kind.
///
/// # Errors
///
/// As [`curved_face_containment`].
fn curved_face_by_value<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T::Value>,
    band: Band,
    asked: Asked,
) -> Result<ChartedPlacement, ContainError> {
    let read = &DoorReads::once(band);
    curved_by_value(FaceDoor { body, face, read }, q, asked)
}

/// [`curved_face_by_value`] through `door`.
fn curved_by_value<T: geom_brep::ScalarLanes>(
    door: FaceDoor<'_, T>,
    q: Point3<T::Value>,
    asked: Asked,
) -> Result<ChartedPlacement, ContainError> {
    if let Some((v, margin)) = door.boundary(q)? {
        return Ok((CurvedPlacement::Trim(Some(v)), Some(margin), None));
    }
    curved_interior_placement(door, q, asked).map(|(at, foot)| (at, None, foot))
}

/// [`curved_face_placement`] past the boundary pre-pass, with a spline
/// face's in-trim foot ([`curved_face_by_value`]).
fn curved_interior_placement<T: geom_brep::ScalarLanes>(
    door: FaceDoor<'_, T>,
    q: Point3<T::Value>,
    asked: Asked,
) -> Result<(CurvedPlacement, Option<crate::spline_region::Foot>), ContainError> {
    let FaceDoor { body, face, read } = door;
    let band = read.band;
    let view = body.proven_face(face);
    let surface = view.surface().map_err(|_| {
        ContainError::Curved(crate::solid_contain::PointInSolidError::PendingFace { face })
    })?;
    if surface.spline_chart().is_some() {
        return crate::spline_region::spline_face_placement(body, face, q, band);
    }
    let surface = &*surface.value_view();
    let analytic = match *surface {
        geom::Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            let radial = geom::Line { origin, dir: axis }.offset(q);
            ruled_face_containment(door, radial.norm() - radius.get(), q, asked)
        }
        // The whole DOUBLE cone ([`geom_brep::cone_elevation`] with no
        // nappe), because that is the surface the face's carrier states:
        // a point on the mirror nappe is ON the carrier, and the face's
        // region puts it outside the face.
        geom::Surface::Cone(cone) => {
            let elevation = geom_brep::cone_elevation(&cone, None, q);
            ruled_face_containment(door, elevation, q, asked)
        }
        geom::Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            let carrier = SphereCarrier {
                center,
                radius: radius.get(),
            };
            sphere_face_containment(door, carrier, q, asked)
        }
        // From above: a point is on the spheroid where one of its points is
        // within the band.
        geom::Surface::Spheroid { frame, radii } => {
            let elevation = to_spheroid(frame, radii, q);
            ruled_face_containment(door, elevation, q, asked)
        }
        geom::Surface::EllipticCylinder { frame, section } => {
            let elevation = crate::solid_contain::elliptic_elevation(&frame, section, q);
            ruled_face_containment(door, elevation, q, asked)
        }
        geom::Surface::Torus { .. } | geom::Surface::Spindle { .. } => {
            let carrier = TorusCarrier::of(surface);
            torus_face_containment(door, carrier, q, asked)
        }
        geom::Surface::Nurbs(_) | geom::Surface::Approx(_) => {
            unreachable!("a spline chart took the spline arm above")
        }
        geom::Surface::Plane { .. } => Ok(CurvedPlacement::Trim(None)),
    };
    analytic.map(|at| (at, None))
}

/// The SPHERE arm of [`curved_face_containment`], reached after the
/// shared boundary walk.
///
/// The CARRIER first, as on every chart (a face is a subset of its
/// surface, so a point definitely off the sphere is definitely outside
/// the face), then the face's region, read from its boundary arcs by the
/// one reading the ray lane takes too ([`crate::sphere_region`]). A face
/// closed on its own surface is handed to this door as a trimmed one and
/// read the same way: every edge of it is a seam, so its region is the
/// whole sphere.
///
/// `None` is the honest remainder: a boundary edge that is not a circle
/// arc nor a spline arc, or a point on the region's
/// boundary that the walk above did not place. A region no ray
/// settles refuses as a planar face's does.
fn sphere_face_containment<T: geom_brep::ScalarLanes>(
    door: FaceDoor<'_, T>,
    carrier: SphereCarrier<T::Value>,
    q: Point3<T::Value>,
    asked: Asked,
) -> Result<CurvedPlacement, ContainError> {
    let band = door.read.band;
    let SphereCarrier { center, radius } = carrier;
    if asked.decides_carrier() {
        match decide(
            ContainRead::CurvedCarrier,
            Margin::of((q - center).norm() - radius),
            band,
        ) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => return Ok(CurvedPlacement::OffCarrier),
            Err(diag) => return Err(ContainError::on(ContainDecision::Carrier, diag.erased())),
        }
    }
    door.trimmed(q)
}

/// A region reading's verdict ([`crate::sphere_region`],
/// [`crate::torus_region`], [`crate::ruled_region`]) as this door states
/// it: `None` on the region's boundary, which the boundary walk did not
/// place. A refusal other than an escalation is the solid door's about
/// `face` ([`RegionRefusal::of_face`]), carried as [`ContainError::Curved`].
fn region_placement(
    face: FaceKey,
    reading: Result<Option<bool>, RegionRefusal>,
) -> Result<CurvedPlacement, ContainError> {
    match reading {
        Ok(Some(true)) => Ok(CurvedPlacement::Trim(Some(FaceContainment::In))),
        Ok(Some(false)) => Ok(CurvedPlacement::Trim(Some(FaceContainment::Out))),
        Ok(None) => Ok(CurvedPlacement::Trim(None)),
        Err(RegionRefusal::Escalated(diag)) => Err(ContainError::Escalated {
            decision: None,
            escalation: Escalation::Margin,
            diag,
        }),
        Err(
            e @ (RegionRefusal::RayExhausted
            | RegionRefusal::WoundPastPeriod
            | RegionRefusal::Unreadable(_)
            | RegionRefusal::CrossingUnread { .. }),
        ) => Err(solid_err(e.of_face(face))),
    }
}

/// One sphere carrier's data, as [`sphere_face_containment`] reads it.
struct SphereCarrier<T: geom_core::Real> {
    center: Point3<T>,
    radius: T,
}

/// One torus carrier's data, as [`torus_face_containment`] reads it.
struct TorusCarrier<T: geom_core::Real> {
    axis: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
    /// A spindle sheet rather than a ring torus.
    sheet: bool,
}

impl<T: Decide> TorusCarrier<T> {
    /// The carrier of a torus or a spindle sheet.
    ///
    /// # Panics
    ///
    /// On any other surface: the dispatch reads the kind first.
    fn of(surface: &geom::Surface<T>) -> Self {
        let (frame, major_radius, minor_radius, sheet) = match *surface {
            geom::Surface::Torus {
                frame,
                ring: torus_ring,
            } => {
                let major_radius = torus_ring.major_radius();
                let minor_radius = torus_ring.minor_radius();
                (frame, major_radius, minor_radius, false)
            }
            geom::Surface::Spindle { frame, sheet, .. } => {
                let (major_radius, minor_radius) = sheet.radii();
                (frame, major_radius, minor_radius, true)
            }
            _ => unreachable!("a torus carrier is a torus's or a sheet's"),
        };
        Self {
            axis: geom::Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            },
            major_radius,
            minor_radius,
            sheet,
        }
    }

    /// **`q`'s distance off the carrier**, in metres: on a ring torus the
    /// elevation off its tube, `√((ρ − R)² + h²) − r`, its exact signed
    /// distance; on a sheet its distance from the sheet's arc
    /// ([`geom::sheet_distance`]), which the circle's elevation falls short
    /// of beyond an apex.
    fn elevation(&self, q: Point3<T>) -> T {
        let (r_big, r) = (self.major_radius, self.minor_radius);
        if self.sheet {
            let (h, rho) = self.axis.height_and_distance(q);
            geom::sheet_distance(r_big, r, rho, h)
        } else {
            crate::solid_contain::torus_elevation(self.axis, r_big, r, q)
        }
    }
}

/// The TORUS and SPINDLE SHEET charts' arm of [`curved_face_containment`],
/// reached after the shared boundary walk: a sheet is the torus's chart
/// with `R` signed, read by the one region reading.
///
/// The same steps as the sphere arm, in the same order and for the same
/// reasons: the CARRIER first (the point's distance off it,
/// [`TorusCarrier::elevation`]), then the face's region, read from its
/// boundary edges by the reading the ray lane takes of a ring torus too
/// ([`crate::torus_region`]). This door is asked about ONE face, so it
/// reads that face's own region whatever group it sits in: a donut's two
/// faces are each bounded by the parallels they share, and a face closed
/// on its own surface has only seams, so its region is the whole torus or
/// sheet.
///
/// `None` is the honest remainder: a boundary edge that lies in no plane
/// and is no spline arc, or a point on the region's
/// boundary that the walk above did not place. A region no path
/// settles refuses as a planar face's does.
fn torus_face_containment<T: geom_brep::ScalarLanes>(
    door: FaceDoor<'_, T>,
    carrier: TorusCarrier<T::Value>,
    q: Point3<T::Value>,
    asked: Asked,
) -> Result<CurvedPlacement, ContainError> {
    let band = door.read.band;
    let elevation = carrier.elevation(q);
    if asked.decides_carrier() {
        match decide(ContainRead::CurvedCarrier, Margin::of(elevation), band) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => return Ok(CurvedPlacement::OffCarrier),
            Err(diag) => return Err(ContainError::on(ContainDecision::Carrier, diag.erased())),
        }
    }
    door.trimmed(q)
}

/// The CYLINDER and CONE arm of [`curved_face_containment`], reached
/// after the shared boundary walk.
///
/// The same steps as the sphere arm, in the same order and for the same
/// reasons: the CARRIER first (`elevation`, the point's distance off the
/// wall or the double cone), then the face's region, read from its
/// boundary edges by the one reading the ray lane takes too
/// ([`crate::ruled_region`]). A cone's apex is read like any other point
/// of it.
///
/// `None` is the honest remainder: a boundary edge that is not a line, a
/// circle, an ellipse or a spline, or a point on the region's boundary
/// that the walk above did not place. A region no path settles refuses as a
/// planar face's does.
fn ruled_face_containment<T: geom_brep::ScalarLanes>(
    door: FaceDoor<'_, T>,
    elevation: T::Value,
    q: Point3<T::Value>,
    asked: Asked,
) -> Result<CurvedPlacement, ContainError> {
    let band = door.read.band;
    if asked.decides_carrier() {
        match decide(ContainRead::CurvedCarrier, Margin::of(elevation), band) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => return Ok(CurvedPlacement::OffCarrier),
            Err(diag) => return Err(ContainError::on(ContainDecision::Carrier, diag.erased())),
        }
    }
    door.trimmed(q)
}

/// **A curved face's region, to read cut to some of its surface cycles**:
/// the region its door reads, by the face's kind, built once and cut to each
/// set of cycles that is asked ([`crate::region::Region::keep_cycles`]), so a
/// cycle is read alone or against a torus's essential pair.
///
/// It keeps the last few points it placed, so a point joined to one of them
/// by a path clear of every edge kept is placed with no edge crossed
/// ([`crate::region::Path::Joined`]).
pub(crate) struct CycleSides<T: geom_core::Real> {
    face: FaceKey,
    region: FaceRegion<T::Value>,
    /// The points placed last, the latest at the end.
    placed: Vec<Placed<T::Value>>,
}

/// How many points [`CycleSides`] keeps. The vertices of a face's cycles
/// come cycle by cycle, one feature's beside the next, so the latest are
/// near; each kept costs a point that none of them joins one more path of
/// clearances.
// work-bound: construction — a point that none kept joins is placed by the edges it crosses, another route to its side, which can refuse
const PLACED: usize = 4;

/// The region of a face on each kind of surface that has one, held on the
/// value channel, where a point is placed in it.
#[derive(Clone)]
enum FaceRegion<T: geom_core::Real> {
    Sphere(crate::sphere_region::SphereFaceRegion<T>),
    Spheroid(crate::spheroid_region::SpheroidFaceRegion<T>),
    Torus(crate::torus_region::TorusFaceRegion<T>),
    Ruled(crate::ruled_region::RuledFaceRegion<T>),
}

impl<T: geom_brep::ScalarLanes> FaceRegion<T> {
    /// `face`'s region by its surface's kind, the one choice of it for a
    /// reading in the face. `None` where no door reads one: a plane, a spline
    /// chart, or an edge of a kind the face's door does not admit.
    ///
    /// # Errors
    ///
    /// A face with no surface yet, or the region's builder refusing.
    fn of<S: geom_brep::ScalarLanes<Value = T>>(
        body: &Body<S>,
        face: FaceKey,
        band: Band,
    ) -> Result<Option<Self>, crate::solid_contain::PointInSolidError> {
        use crate::{ruled_region, sphere_region, spheroid_region, torus_region};
        let surface = body
            .proven_face(face)
            .surface()
            .map_err(|_| crate::solid_contain::PointInSolidError::PendingFace { face })?;
        Ok(match surface {
            geom::Surface::Cylinder { .. }
            | geom::Surface::EllipticCylinder { .. }
            | geom::Surface::Cone(_) => {
                ruled_region::ruled_face_region_as::<AsValue, _>(body, face, band)?.map(Self::Ruled)
            }
            geom::Surface::Sphere { .. } => {
                sphere_region::sphere_face_region_as::<AsValue, _>(body, face)?.map(Self::Sphere)
            }
            geom::Surface::Torus { .. } | geom::Surface::Spindle { .. } => {
                torus_region::torus_face_region_as::<AsValue, _>(body, face)?.map(Self::Torus)
            }
            geom::Surface::Spheroid { .. } => {
                spheroid_region::spheroid_face_region_as::<AsValue, _>(body, face)?
                    .map(Self::Spheroid)
            }
            geom::Surface::Plane { .. } | geom::Surface::Nurbs(_) | geom::Surface::Approx(_) => {
                None
            }
        })
    }

    /// This region, its spline edges keeping what they read
    /// ([`geom::Curve3::with_span_memo`]).
    fn keeping(self) -> Self {
        fn kept<T: Decide, R: crate::region::Region<T>>(mut region: R) -> R {
            for edge in region.edges_mut() {
                edge.carrier = edge.carrier.with_span_memo();
            }
            region
        }
        match self {
            Self::Sphere(region) => Self::Sphere(kept(region)),
            Self::Spheroid(region) => Self::Spheroid(kept(region)),
            Self::Torus(region) => Self::Torus(kept(region)),
            Self::Ruled(region) => Self::Ruled(kept(region).keeping_own()),
        }
    }

    /// The door's reading of `q` beside the points `placed`.
    fn contains_beside(
        &self,
        q: Point3<T>,
        placed: &[Placed<T>],
        band: Band,
    ) -> Result<Option<bool>, RegionRefusal> {
        match self {
            Self::Sphere(region) => region.contains_beside(q, placed, band),
            Self::Spheroid(region) => region.contains_beside(q, placed, band),
            Self::Torus(region) => region.contains_beside(q, placed, band),
            Self::Ruled(region) => region.contains_beside(q, placed, band),
        }
    }
}

#[cfg(test)]
impl CycleSides<f64> {
    /// A ruled region built by hand, no point placed.
    pub(crate) fn fixture(region: crate::ruled_region::RuledFaceRegion<f64>) -> Self {
        Self {
            face: FaceKey::default(),
            region: FaceRegion::Ruled(region),
            placed: Vec::new(),
        }
    }

    /// The points kept.
    pub(crate) fn placed(&self) -> &[Placed<f64>] {
        &self.placed
    }
}

impl<T: geom_brep::ScalarLanes> CycleSides<T> {
    /// `face`'s region, every surface cycle of it kept, or `None`
    /// ([`FaceRegion::of`]).
    ///
    /// # Errors
    ///
    /// As [`FaceRegion::of`]'s.
    pub(crate) fn of(
        body: &Body<T>,
        face: FaceKey,
        band: Band,
    ) -> Result<Option<Self>, ContainError> {
        let region = FaceRegion::of(body, face, band).map_err(solid_err)?;
        Ok(region.map(|region| Self {
            face,
            region,
            placed: Vec::new(),
        }))
    }

    /// The region the surface cycles `keep` bound alone, no point placed.
    pub(crate) fn cut(&self, keep: &[usize]) -> Self {
        use crate::region::Region as _;
        let region = match self.region.clone() {
            FaceRegion::Sphere(region) => FaceRegion::Sphere(region.keep_cycles(keep)),
            FaceRegion::Spheroid(region) => FaceRegion::Spheroid(region.keep_cycles(keep)),
            FaceRegion::Torus(region) => FaceRegion::Torus(region.keep_cycles(keep)),
            FaceRegion::Ruled(region) => FaceRegion::Ruled(region.keep_cycles(keep)),
        };
        Self {
            face: self.face,
            region,
            placed: Vec::new(),
        }
    }

    /// **Where `q` lies against the cycles kept.** `q` is a vertex of the
    /// body, which tier 3's check 3 holds to the face's carrier (at a dual,
    /// [`crate::OverBase`]'s "A tier-3 premise at a dual"), or a chart
    /// singularity of the face's own surface (a sphere's pole, a cone's
    /// apex), which lies on it by construction, so this reads no carrier
    /// decision and never answers `OffCarrier`. `Trim(Some(In))` on the
    /// face's side of the cycles, `Trim(Some(Out))` off it, `Trim(None)` on
    /// one of them.
    ///
    /// # Errors
    ///
    /// As [`curved_face_containment`]'s doors': `q` in the band of an edge
    /// kept, no path decided, or an arc wound past a turn.
    pub(crate) fn side(
        &mut self,
        q: Point3<T>,
        band: Band,
    ) -> Result<CurvedPlacement, ContainError> {
        let q = q.map(T::without_tangent);
        let reading = self.region.contains_beside(q, &self.placed, band);
        if let Ok(Some(inside)) = reading {
            if self.placed.len() == PLACED {
                self.placed.remove(0);
            }
            let side = Strict::of_inside(inside);
            self.placed.push(Placed { at: q, side });
        }
        region_placement(self.face, reading)
    }
}

pub(super) fn solid_err(e: crate::solid_contain::PointInSolidError) -> ContainError {
    match e {
        crate::solid_contain::PointInSolidError::Escalated { diag, .. } => {
            ContainError::Escalated {
                decision: None,
                escalation: Escalation::Margin,
                diag,
            }
        }
        e => ContainError::Curved(e),
    }
}

/// The loop's (start vertex, half-edge, point) cycle.
fn loop_cycle_points<T: Decide>(
    lp: CycleLoop<'_, T>,
) -> Vec<(VertexKey, crate::entity::HalfEdgeKey, Point3<T>)> {
    lp.edges()
        .iter()
        .map(|m| (m.half.start, m.he, m.point))
        .collect()
}

/// **Whether two points are one vertex** (the distance between them,
/// under the caller's `name`): the margin that decided them one, `None`
/// decided apart, the escalation when the band cannot say. A distance
/// has no negative side: a magnitude.
pub(crate) fn one_vertex_at<N: geom_core::Names, T: Decide>(
    name: N,
    p: Point3<T>,
    q: Point3<T>,
    band: Band,
) -> Result<Option<MarginDiag>, N::Escalation> {
    let distance = geom_core::Margin::norm3(p - q);
    let (magnitude, margin) = geom_core::k_stats::decide_magnitude_reported(name, distance, band)?;
    Ok((magnitude == geom_core::k_stats::Magnitude::Zero).then_some(margin))
}

#[cfg(test)]
#[path = "torus_landing_rows.rs"]
mod torus_landing_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entity::LoopBoundary;
    use geom_core::Tol;

    /// **The region first, then the plane** ([`placement_region_first`]):
    /// over a unit square, a point on its plane is inside, one definitely
    /// off the plane is off the carrier though its projection is inside,
    /// and one in band of the plane refuses. Beside the square each of
    /// those offsets reads outside. Over an edge or a corner the region
    /// refuses the projection: a point definitely off the plane is off the carrier, with
    /// nothing left undecided on the log, and one in band of the plane keeps
    /// the region's refusal.
    ///
    /// Red where the offset is not read (the second and the third are
    /// inside, and the points over the boundary refuse), or is read first (the
    /// last of the points beside refuses).
    #[test]
    fn a_planes_offset_is_read_only_of_a_point_its_region_holds() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let unit = (0.0, 1.0);
        let body = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, tol);
        let up = |f| {
            crate::face_normal::face_outward_normal(&body, f)
                .unwrap()
                .vec()
                .z
                > 0.5
        };
        let top = body.faces().map(|(f, _)| f).find(|&f| up(f)).unwrap();
        let at = |x: f64, off: f64| {
            placement_region_first(&body, top, Point3::new(x, 0.5, 1.0 + off), band)
        };
        let in_band = 3.0 * band.zero();
        assert_eq!(
            at(0.5, 0.0).unwrap(),
            CurvedPlacement::Trim(Some(FaceContainment::In))
        );
        assert_eq!(at(0.5, 0.5).unwrap(), CurvedPlacement::OffCarrier);
        assert!(matches!(
            at(0.5, in_band),
            Err(ContainError::Escalated {
                decision: Some(ContainDecision::Carrier),
                ..
            })
        ));
        for off in [0.0, 0.5, in_band] {
            let beside = at(5.0, off).unwrap();
            assert_eq!(
                beside,
                CurvedPlacement::Trim(Some(FaceContainment::Out)),
                "{off}"
            );
        }
        // Its projection on an edge, and in band of a corner: the second
        // leaves the region's ray undecided on the log.
        let inside = 1.0 - in_band;
        let logged = [(1.0, 0.5), (inside, inside)].map(|(x, y)| {
            let q = Point3::new(x, y, 1.5);
            let refused = geom_core::k_stats::Bracket::open();
            assert!(placement_unheld(&body, top, q, band).is_err(), "{x} {y}");
            let logged = !refused.finish().escalations.is_empty();
            let answered = geom_core::k_stats::Bracket::open();
            let at = placement_region_first(&body, top, q, band).unwrap();
            assert_eq!(at, CurvedPlacement::OffCarrier, "{x} {y}");
            assert!(answered.finish().escalations.is_empty(), "{x} {y}");
            logged
        });
        assert_eq!(logged, [false, true]);
        let over = Point3::new(1.0, 0.5, 1.0 + 0.5 * band.escalate() + 0.5 * band.zero());
        let region = placement_unheld(&body, top, over, band).unwrap_err();
        let kept = placement_region_first(&body, top, over, band).unwrap_err();
        assert_eq!(format!("{kept:?}"), format!("{region:?}"));
    }

    /// **A curved face measures a point nothing has settled, and no other**
    /// ([`crate::held::Held::is_settled`]): over a wall, a point in band of
    /// it and inside its trim is placed where another decision settled it
    /// there, and refuses on the wall's own reading where its offset is all
    /// that speaks for it, through both held doors. A plane places both.
    #[test]
    fn a_point_settled_on_a_wall_is_not_measured_and_one_in_band_is() {
        use crate::held::Held;
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let off = f64::midpoint(band.zero(), band.escalate());
        let mut wall = Body::<f64>::new();
        let frame = CylFrame::canonical(1.0);
        let face = cyl_wall_sheet(&mut wall, frame, (-0.5, 0.5), (0.0, 1.0), tol);
        set_sheet_sense(&mut wall, face, geom_brep::FaceSense::ALONG, tol);
        let at = Point3::new(1.0 + off, 0.0, 0.5);
        let doors = |held: Held<f64>| {
            [
                placement_on_carrier(&wall, face, held, band).map(|(at, ..)| at),
                interior_placement_on_carrier(&wall, face, held, band),
            ]
        };
        for read in doors(Held::settled(at)) {
            assert!(
                matches!(read, Ok(CurvedPlacement::Trim(Some(FaceContainment::In)))),
                "settled: {read:?}"
            );
        }
        // Definitely off is a broken premise, and no place.
        for read in doors(Held::settled(Point3::new(1.5, 0.0, 0.5))) {
            assert!(matches!(read, Ok(CurvedPlacement::OffCarrier)), "{read:?}");
        }
        for read in doors(Held::in_band(at)) {
            assert!(
                matches!(
                    read,
                    Err(ContainError::Escalated {
                        decision: Some(ContainDecision::Carrier),
                        ..
                    })
                ),
                "in band: {read:?}"
            );
        }

        let block =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let top = crate::test_support_fixtures::face_facing(&block, 1.0);
        let over = Point3::new(0.5, 0.5, 1.0 + off);
        for held in [Held::settled(over), Held::in_band(over)] {
            let read = placement_on_carrier(&block, top, held, band).map(|(at, ..)| at);
            assert!(
                matches!(read, Ok(CurvedPlacement::Trim(Some(FaceContainment::In)))),
                "over a plane: {read:?}"
            );
        }
    }

    /// **A sheet's carrier distance is the distance to its arc**
    /// ([`TorusCarrier::elevation`], [`geom::sheet_distance`]): on the
    /// sheet zero; at a point of the axis whose nearest point of the
    /// meridian circle lies across the axis, on the spindle's other sheet
    /// (past the lemon's apex; at the apple's centre, the other sheet a
    /// short arc there by the horn), the distance to the apex, which the
    /// circle's elevation falls short of (six times over at that apple);
    /// and on a ring torus the tube's signed elevation unchanged.
    #[test]
    fn a_sheets_carrier_distance_is_to_its_arc() {
        let carrier = |major_radius: f64, minor_radius: f64, sheet: bool| TorusCarrier {
            axis: geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom_core::UnitVec3::exact_z(),
            },
            major_radius,
            minor_radius,
            sheet,
        };
        let at = |big: f64, u: f64, v: f64| {
            let rho = big + v.cos();
            Point3::new(rho * u.cos(), rho * u.sin(), v.sin())
        };
        for (what, big, h) in [
            ("the lemon", -0.5, 1.0),
            ("an apple by the horn", 0.95, 0.0),
        ] {
            let sheet = carrier(big, 1.0, true);
            let apex = geom::sheet_apex(big, 1.0).height;
            assert!(
                sheet.elevation(at(big, 0.7, 0.3)).abs() < 1e-14,
                "{what}: a point of the sheet is on it"
            );
            let past = Point3::new(0.0, 0.0, h);
            let ring = crate::solid_contain::torus_elevation(sheet.axis, big, 1.0, past);
            let got = sheet.elevation(past);
            assert!(
                (got - (h - apex).abs()).abs() < 1e-14 && ring.abs() < got,
                "{what}: the distance is to the apex ({}), not the circle's {ring}: {got}",
                (h - apex).abs()
            );
        }
        let ring = carrier(2.0, 0.5, false);
        assert_eq!(
            ring.elevation(Point3::new(2.1, 0.0, 0.0)),
            crate::solid_contain::torus_elevation(ring.axis, 2.0, 0.5, Point3::new(2.1, 0.0, 0.0)),
            "a ring torus reads the tube's elevation"
        );
    }

    /// **A curved face's exhausted region walk is the solid door's refusal
    /// about that face** ([`region_placement`]): carried as `Curved`, with
    /// the face the door was asked about, where a loop walk's exhaustion
    /// names its loop.
    #[test]
    fn a_region_walks_exhaustion_carries_its_face() {
        use crate::solid_contain::PointInSolidError;
        let face = FaceKey::from(slotmap::KeyData::from_ffi((1 << 32) | 7));
        let got = region_placement(face, Err(RegionRefusal::RayExhausted));
        assert_eq!(
            got,
            Err(ContainError::Curved(
                PointInSolidError::RegionRayExhausted { face }
            )),
            "the region walk's exhaustion is the face's"
        );
    }

    /// **The face-level containment door keeps its two kinds of `Out`
    /// apart on a cone** (on `crate::boxes`' cone-wall fixture). A point
    /// on the MIRROR nappe is on the double-cone carrier the face's
    /// surface states, so
    /// `curved_face_placement` answers `Trim(Some(Out))` — a sibling
    /// face's incidence — and never `OffCarrier`, which the crossing
    /// layer reads as a contradiction of its own on-carrier
    /// certificate. A point off the carrier is `OffCarrier`, and a
    /// carrier point outside the azimuth window is `Trim(Some(Out))`.
    #[test]
    fn a_cone_band_places_the_mirror_nappe_on_its_carrier() {
        use crate::boxes::tests::cone_wall;
        let alpha = 30.0_f64.to_radians();
        let (mut body, face) = cone_wall(alpha, 0.0, 1.0, 0.5, 1.0);
        let band = Band::linear(Tol::witness()).unwrap();
        crate::test_support_fixtures::set_sheet_sense(
            &mut body,
            face,
            geom_brep::FaceSense::ALONG,
            Tol::witness(),
        );
        let at = |u: f64, z: f64, off: f64| {
            let rho = z.abs() * alpha.tan() + off;
            Point3::new(rho * u.cos(), rho * u.sin(), z)
        };
        let place = |p| curved_face_placement(&body, face, p, band).unwrap();
        assert_eq!(
            place(at(0.5, 0.75, 0.0)),
            CurvedPlacement::Trim(Some(FaceContainment::In))
        );
        assert_eq!(
            place(at(0.5, -0.75, 0.0)),
            CurvedPlacement::Trim(Some(FaceContainment::Out)),
            "the mirror nappe is on the carrier"
        );
        assert_eq!(place(at(0.5, 0.75, 1e-3)), CurvedPlacement::OffCarrier);
        assert_eq!(
            place(at(2.0, 0.75, 0.0)),
            CurvedPlacement::Trim(Some(FaceContainment::Out)),
            "outside the azimuth window"
        );
    }

    /// Each escalation ends as its decision and its reading give it (D4
    /// ¶1 (i)), pinned by literal text over the arms each site can raise:
    /// a sized decision's lever with the tolerance its in-band margin
    /// gives on a side it passes, its lever alone on a side it refuses or
    /// on a straddle of two bounds, a lever-only decision's lever on every
    /// arm, and the unreadable-margin note on a poisoned margin alone. A
    /// build and a read at rest end alike on every one of these arms.
    #[test]
    fn an_escalation_ends_as_its_decision_gives_it() {
        use geom_brep::recourse::Reading;
        use geom_core::MarginDiag;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let diag = |margin| Indeterminate {
            margin,
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let above = diag(MarginDiag::value(5e-9));
        let below = diag(MarginDiag::value(-5e-9));
        let poisoned = diag(MarginDiag::INVALID);
        // The wording pin: each decision's user-visible words spelled once,
        // as literals, so a change to `placement_lever` or a decision's
        // `lever` shows here. Every other test reads the words from those.
        const NOTE: &str = "an unreadable margin may indicate a kernel bug worth reporting";
        const NOTE_AT_REST: &str =
            "an unreadable margin may indicate a kernel or file defect worth reporting";
        const BOUNDARY: &str =
            "Recourse: move the point exactly onto the boundary or clearly off it";
        const RAY: &str = "Recourse: nudge the point so no boundary corner lines up with it";
        const ARC: &str =
            "Recourse: move the geometry so this arc stays clearly short of a full turn";
        const PLANE: &str =
            "Recourse: move the geometry so the face is flat and the point lies on it";
        const END: &str = "Recourse: move the point clear of the arc's end";
        const CARRIER: &str =
            "Recourse: move the point exactly onto the face's surface or clearly off it";
        const UNNAMED: &str = "Recourse: move the point clearly inside or outside the face";
        let loop_ = |d| Some(ContainDecision::Loop(d));
        let tighten = |lever: &str, size: &str| {
            format!("{lever}, or, if this {size} is intended, tighten the tolerance below 5e-10 m")
        };
        use Escalation::{Margin, Straddle};
        let rows = [
            (
                loop_(LoopDecision::Boundary),
                Margin,
                above,
                tighten(BOUNDARY, "distance"),
            ),
            (
                loop_(LoopDecision::Boundary),
                Margin,
                below,
                tighten(BOUNDARY, "distance"),
            ),
            (
                loop_(LoopDecision::Boundary),
                Margin,
                poisoned,
                format!("{BOUNDARY}; {NOTE}"),
            ),
            (
                loop_(LoopDecision::Boundary),
                Straddle,
                poisoned,
                BOUNDARY.to_owned(),
            ),
            (loop_(LoopDecision::Ray), Margin, above, RAY.to_owned()),
            (
                loop_(LoopDecision::Ray),
                Margin,
                poisoned,
                format!("{RAY}; {NOTE}"),
            ),
            (loop_(LoopDecision::ArcSpan), Margin, below, ARC.to_owned()),
            (
                loop_(LoopDecision::ArcSpan),
                Straddle,
                poisoned,
                ARC.to_owned(),
            ),
            (loop_(LoopDecision::Plane), Margin, above, PLANE.to_owned()),
            (Some(ContainDecision::ArcEnd), Margin, above, END.to_owned()),
            (
                Some(ContainDecision::ArcEnd),
                Margin,
                poisoned,
                format!("{END}; {NOTE}"),
            ),
            (
                Some(ContainDecision::Carrier),
                Margin,
                above,
                CARRIER.to_owned(),
            ),
            (
                Some(ContainDecision::Carrier),
                Margin,
                below,
                CARRIER.to_owned(),
            ),
            (None, Margin, above, UNNAMED.to_owned()),
            (None, Margin, poisoned, format!("{UNNAMED}; {NOTE}")),
        ];
        for decision in ContainDecision::ALL {
            assert!(
                rows.iter().any(|(d, ..)| *d == Some(decision)),
                "{decision:?} has no pinned ending"
            );
        }
        for (decision, escalation, cause, ending) in rows {
            let row = format!("{decision:?} {escalation:?} {}", cause.margin);
            // A poisoned margin's note names the file at rest.
            let stored = match ending.strip_suffix(NOTE) {
                Some(lever) => format!("{lever}{NOTE_AT_REST}"),
                None => ending.clone(),
            };
            for reading in [Reading::Build, Reading::AtRest] {
                let ending = match reading {
                    Reading::Build => &ending,
                    Reading::AtRest => &stored,
                };
                assert_eq!(
                    &placement_ending(decision, escalation, &cause, reading),
                    ending,
                    "{row} ({reading:?})"
                );
            }
            // One lever source: the ending opens with the decision's lever.
            assert!(
                ending.starts_with(&format!("Recourse: {}", placement_lever(decision))),
                "{row}"
            );
            let refusal = ContainError::Escalated {
                decision,
                escalation,
                diag: cause,
            };
            assert_eq!(
                refusal.render(geom_brep::recourse::Reading::Build),
                format!(
                    "contfp: {} is undecided: {}. {ending}",
                    placement_subject(decision),
                    cause.payload()
                ),
                "{row}: the refusal renders its payload and the one ending"
            );
            if let Some(ContainDecision::Loop(decision)) = decision {
                let walk = crate::PointInLoopError::Escalated {
                    r#loop: LoopKey::default(),
                    decision,
                    escalation,
                    diag: cause,
                }
                .render(geom_brep::recourse::Reading::Build);
                assert!(walk.ends_with(&format!(". {ending}")), "{row}: {walk}");
            }
            let at_rest = crate::ValidationError::RingNestingUndecided {
                face: FaceKey::default(),
                ring: LoopKey::default(),
                source: refusal,
            }
            .render(geom_brep::recourse::Reading::AtRest);
            assert!(
                at_rest.ends_with(&format!(
                    "{} is undecided at this tolerance. {stored}",
                    placement_subject(decision)
                )),
                "{row}: {at_rest}"
            );
        }
    }

    /// **The pre-pass tags the boundary question**: a point at the band's
    /// midpoint off a straight outer edge of the holed box's top face,
    /// clear of its corners, escalates on the loop walk's `Boundary`
    /// decision with its margin, and ends in the valued tighten.
    #[test]
    fn contfp_tags_a_point_in_band_of_an_edge_as_the_boundary_question() {
        use geom_brep::recourse::Reading;
        // At the least ε only the valued tighten stands down.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "contfp_tags_a_point_in_band_of_an_edge_as_the_boundary_question",
        );
        let body = crate::fixtures::ops_holed_box(Tol::witness()).body;
        let band = Band::linear(Tol::witness()).unwrap();
        let m = 0.5 * (band.zero() + band.escalate());
        let got = body
            .faces
            .iter()
            .filter(|(_, f)| !f.rings.is_empty())
            .map(|(k, _)| {
                contfp(
                    &body,
                    k,
                    Vec3::new(0.0, 0.0, 1.0),
                    Point3::new(0.5, m, 1.0),
                    band,
                )
            })
            .find(|got| matches!(got, Err(ContainError::Escalated { .. })))
            .expect("the top face escalates at its edge");
        let Err(ContainError::Escalated {
            decision,
            escalation,
            diag,
        }) = got
        else {
            unreachable!("found as an escalation")
        };
        assert_eq!(
            decision,
            Some(ContainDecision::Loop(LoopDecision::Boundary))
        );
        assert_eq!(escalation, Escalation::Margin);
        let ending = placement_ending(decision, escalation, &diag, Reading::AtRest);
        assert_eq!(
            ending.contains("if this distance is intended, tighten the tolerance below"),
            offers,
            "{ending}"
        );
    }

    /// The cross-loop shadowing row (red-then-green, M9-3 fix pass):
    /// `contfp`'s stated invariant — an edge-interior verdict never
    /// shadows a vertex coincidence — must hold ACROSS loops, not
    /// only within one. The scaffold moves a RING vertex of the holed
    /// box's ringed face to within the zero band of an OUTER edge's
    /// interior and queries that exact point: the per-loop pre-pass
    /// answered `OnEdge` (the outer loop's edge pass ran before the
    /// ring's vertex pass); the shared all-loops-vertex-first pass
    /// answers `OnVertex`. The body is a POINT SCAFFOLD only — the
    /// pre-pass consumes vertex points and chords derived from them,
    /// and nothing else of the (now geometrically inconsistent) box
    /// is read.
    #[test]
    fn a_ring_vertex_is_never_shadowed_by_an_outer_edge() {
        let holed = crate::fixtures::ops_holed_box(Tol::witness());
        let mut body = holed.body;
        let band = Band::linear(Tol::witness()).unwrap();
        // The ringed face whose outer cycle lies at z = 1 (the top).
        let (face, ring) = body
            .faces
            .iter()
            .find_map(|(k, f)| {
                let ring = *f.rings.first()?;
                let LoopBoundary::Cycle { first } = body.loops.get(f.outer)?.boundary else {
                    return None;
                };
                let top = body
                    .loop_cycle(first)?
                    .into_iter()
                    .all(|he| body.half_edge_start_point(he).is_some_and(|p| p.z == 1.0));
                (top).then_some((k, ring))
            })
            .expect("the holed box has a ringed top face");
        let ring_vertex = {
            let LoopBoundary::Cycle { first } = body.loops[ring].boundary else {
                panic!("the ring is a cycle");
            };
            body.half_edges[first].start
        };
        // Move the ring vertex within the zero band of the outer
        // edge from (0,0,1) to (1,0,1), strictly interior in span.
        let q = geom_core::Point3::new(0.5, 4e-10, 1.0);
        let pk = body.vertices[ring_vertex].point;
        body.points[pk] = q;
        let got = contfp(&body, face, geom_core::Vec3::new(0.0, 0.0, 1.0), q, band)
            .expect("the pre-pass decides");
        assert_eq!(
            got,
            FaceContainment::OnVertex(ring_vertex),
            "the ring vertex must win over the outer edge's interior"
        );
    }

    /// The point a band of `K < sqrt(2)` reads at the half-disc's arc end
    /// and clear of its corner: `0.95·zero` off the circle and `0.95·zero`
    /// along it from the end, so `≈ 1.34·zero` from the corner at the end.
    fn beside_the_arc_end(end: Point3<f64>, zero: f64) -> Point3<f64> {
        end + Vec3::new(-0.95 * zero, 0.95 * zero, 0.0)
    }

    /// **A point at an arc's end the vertex pass placed clear of its
    /// corners is a finding, not an escalation** (D4 ¶1 (iv)), through the
    /// public door on a body the public operators built.
    ///
    /// - **An end off both corners**, here at a band finer than the
    ///   run's: the cap's corner stands `off = zero/2` from its arc's
    ///   end, certified at the run's band, and `contfp` reads it at a band
    ///   of zero `off/50`. The finding leads with the gap to the end's own
    ///   corner, `off`. It logs no escalation, each end is decided once
    ///   against each corner, and it ends in the arc end's lever at a
    ///   build (through the Boolean too:
    ///   `boolean::standing_rows::a_point_in_face_refusal_ends_on_the_containment_findings_lever`).
    /// - **The band's own parting no longer parts them**: on a cap whose
    ///   corner is its arc's end, the boundary reading puts a point at the
    ///   end only on its raw chord to the end's point, the distance the
    ///   vertex pass reads to the corner. A point `≈ 1.34·zero` from the
    ///   corner at `K = 1.25` is clear of both, with its foot within the
    ///   zero band of the end along the arc, which the side of the end
    ///   cannot place beside a chord past the band: it escalates on that
    ///   straddle (`geom_brep::SpanRead::EndStraddle`). At the run's `K` the
    ///   same point is the vertex reading's escalation.
    #[test]
    fn a_point_at_an_arc_end_clear_of_its_corners_is_a_finding() {
        use crate::test_support_fixtures::half_disc_cap;
        use geom_core::{ErrorTextReading, k_stats::Bracket};
        let tol = Tol::witness();
        let run = Band::linear(tol).unwrap();
        let zero = run.zero();
        let lever = format!(
            "Recourse: {}",
            placement_lever(Some(ContainDecision::ArcEnd))
        );
        let read = |m: MarginDiag| match m.diagnostic_f64_for_error_text() {
            ErrorTextReading::Value(v) => v,
            other => panic!("a point reading: {other:?}"),
        };
        let finding = |what: &str, body: &Body<f64>, face, q, band| {
            let bracket = Bracket::open();
            let got = contfp(body, face, Vec3::unit_z(), q, band);
            let log = bracket.finish();
            let Err(ContainError::ArcEndClearOfCorners(gaps)) = &got else {
                panic!("{what}: the finding: {got:?}");
            };
            assert!(log.escalations.is_empty(), "{what}: no escalation: {log:?}");
            assert_eq!(
                log.verdicts
                    .iter()
                    .filter(|v| v.predicate == ContainRead::ArcEndVertex.erased())
                    .count(),
                4,
                "{what}: each end decided once against each corner"
            );
            let built = got
                .as_ref()
                .unwrap_err()
                .render(geom_brep::recourse::Reading::Build);
            assert!(built.ends_with(lever.as_str()), "{what}: {built}");
            **gaps
        };
        let off = zero / 2.0;
        let fine = Band::new(off / 50.0, off / 5.0).unwrap();
        let (body, cap, end) = half_disc_cap(off, tol);
        let gaps = finding("off its corner", &body, cap, end, fine);
        let Some((own, far)) = gaps.off_end() else {
            panic!("an end lies off both corners at the finer band: {gaps:?}");
        };
        assert!(
            (read(own) - off).abs() <= 4.0 * f64::EPSILON && (read(far) - 2.0).abs() < 1e-9,
            "the finding leads with the end's own corner, `off` away: {own:e}, {far:e}"
        );
        let (body, cap, end) = half_disc_cap(0.0, tol);
        let q = beside_the_arc_end(end, zero);
        let narrow = Band::new(zero, 1.25 * zero).unwrap();
        assert!(
            matches!(
                contfp(&body, cap, Vec3::unit_z(), q, narrow),
                Err(ContainError::Escalated { diag, .. })
                    if diag.predicate == geom_brep::SpanRead::EndStraddle.erased()
            ),
            "the band's own parting escalates on the end's straddle"
        );
        if run.escalate() / zero <= 1.4 {
            test_utils::vacuity::stood_down(
                "a_point_at_an_arc_end_clear_of_its_corners_is_a_finding",
                "the run's K is too narrow to read the corner gap in band",
            );
        } else {
            assert!(
                matches!(
                    contfp(&body, cap, Vec3::unit_z(), q, run),
                    Err(ContainError::Escalated {
                        decision: Some(ContainDecision::Loop(LoopDecision::Boundary)),
                        escalation: Escalation::Margin,
                        diag,
                    }) if diag.predicate == ContainRead::Vertex.erased()
                ),
                "at the run's K the corner gap is in band, and escalates"
            );
        }
    }
}
