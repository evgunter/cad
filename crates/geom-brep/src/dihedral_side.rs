//! **The dihedral side**: which side of one face a second face leaves
//! a shared edge on, read from the two faces' outward normals at a point
//! of the edge, for every surface kind a face carries.
//!
//! # The reading
//!
//! At a point `p` of an edge two faces share, each face has an outward
//! normal, and a face leaves the edge into its own interior along
//! `d = n × t̂`, with `t̂` the edge's direction as that face's loop walks
//! it (outer loops run counterclockwise seen from outside, so the
//! interior lies to the left of the walk). That direction is an
//! [`EdgeWalk`], minted from the edge's curve and the half-edge that
//! walks it. The departing face lies on the side of the other face that
//! `d` points to, which is [`crate::enters_material`] of `d` against the
//! other face's outward normal: the sign of `t̂ · (n_against ×
//! n_departing)`, the dihedral's sine signed by the two faces' material,
//! metered over the folded lever arm in meters (D4 ¶1,
//! [`crate::dihedral`]'s module docs).
//!
//! The sign is a first-order fact. Where the two tangent planes coincide
//! it reads zero, and which side the face lies on is decided one order
//! up, by how the faces bend apart, which this door does not read: it
//! escalates [`SideEscalation::Tangent`] rather than guess, and an
//! in-band reading escalates through the lever's own rungs.
//!
//! # Normals on every kind
//!
//! An analytic face's normal is its implicit gradient at `p`
//! ([`crate::implicit_outward_normal`]); its lever arm is
//! [`crate::curvature_lever_arm`]. A spline face has no implicit form and
//! is given no signed residual (C5, the curve × face clause): its normal
//! is its chart's `S_u × S_v` at a foot of `p` decided on the CARRIER by
//! its distance within the band, and its arm is the radius of its
//! largest principal curvature there.
//!
//! **The foot is the carrier's, not the face's.** This door reads no
//! trim. A carrier that passes within the band of `p` on a sheet the face
//! does not use (one folded back over the face, or another span of a
//! carrier that comes round) can give the foot on that sheet, whose
//! normal is not the face's. Placing the foot in the face is the face's
//! trim's reading (C5: "placed in or out of the face by the face's
//! trim"), so a caller consumes this door's side only once the foot is
//! placed in the face.
//!
//! **The chart's normal is read only where it is defined and
//! continuous.** At an irregular point of the chart (`S_u × S_v` zero:
//! coincident control rows, a pole) the normal has no value, and across a
//! C⁰ line of the chart it has a value on each side, and the jet at a foot
//! on the line reads one of them. A foot within the band of either
//! escalates [`SideEscalation::Crease`]. The irregular point is found from
//! the jet: `‖m‖·‖S_x‖/‖∂_x m‖`, for `m = S_u × S_v` and each direction `x`,
//! is a length in meters along `x` to where `m` vanishes. Where `m` is
//! affine across the gap it is that arc at a pole, where the speed along `x`
//! holds, and twice it at a kink, where the speed itself vanishes; on a
//! regular chart it is about the radius of curvature. An interior knot run
//! of multiplicity at least the degree
//! ([`geom_core::spline::KnotStructure::crease_runs`]) is a C⁰ line by its
//! multiplicity alone.
//!
//! **A closed chart's seam, where its two domain ends meet, is a C⁰ line
//! only where the normal turns across it**, which no knot says. It is
//! decided at the point, on the oriented unit normals the chart has at its
//! two ends there ([`one_normal`], `SideRead::CreaseFold`): the length of
//! their difference, over the reach. Decided zero, the seam is smooth
//! there and the foot reads its own jet's normal. Decided positive, or in
//! band, it escalates as a crease does. Two opposite normals (a cusp, a
//! chart folded back on itself) differ by twice the reach, so they are no
//! smooth seam. Two ends that meet because the whole line between them has
//! shrunk to a point are a pinch and no seam ([`pinched`]), and refuse. The
//! speeds the two ends are reached at are not compared,
//! and need not agree; nor need the curvatures, so the arm there is the
//! shorter of the two sides'.
//!
//! **The turn is levered at the longest length the caller's answer is.**
//! [`crate::classify_seam`] knows both faces' reach, so it levers the turn at
//! the longer of that and the chart's own, and the seam's class is the same
//! read from either end of the chart. A reader of one chart point knows no
//! other face, and levers it at the reach it was given: for the boolean's
//! readers ([`chart_point_normal`] at a pierce, a held chord or a slit's
//! floor, [`chart_normal_beside`] at a corner) that is the chart's control
//! net's. What they then decide by the normal they lever themselves, at the
//! sector's, the germ's or the chord's own arm, and nothing there charges the
//! turn: against a face that runs farther than the net, a turn read as none
//! can be a displacement past the band.
//!
//! **The foot's offset is charged to first order.** The normal at the
//! foot stands for the normal at `p`, a distance `δ` inside the band
//! away, so it turns by about `κ·δ` with `κ` the curvature at the foot,
//! which over an arm of at most `1/κ` is a displacement of about `δ`.
//! That is a first-order statement at the foot: `κ` is read pointwise,
//! not bounded over the gap to `p`, so a curvature rising steeply across
//! that gap is not covered by it. It assumes the normal is defined and
//! continuous between the foot and `p`, which the regularity and crease
//! readings above check at the foot alone.
//!
//! The regularity and crease readings are the door's own, and also
//! [`regular_jet`] and [`chart_normal_at`] for a reader that holds the
//! point's chart parameters already. The foot's whole reading — regular,
//! then decided onto the point, then continuous — is
//! [`chart_point_normal`], which this door reads at its projection foot
//! and the boolean's pierce at the chart point its sweep placed the
//! point at.
//!
//! **A corner of a face on a crease reads the side its sector lies on**
//! ([`chart_normal_beside`]), which the sector walk takes for a vertex on
//! the face's boundary, read off its edges' pcurves. A foot has no side,
//! so on a crease this door refuses; a corner has one: the two edges
//! bounding it leave the vertex into the chart, and each one's pcurve box
//! over its edge's half at the vertex lies past the crease line on one
//! side (`SideRead::CreaseSide`). Where both name one side the normal
//! is that side's one-sided limit, read on the span beside the line
//! ([`geom::NurbsSurface::ders_beside`]). A corner that may hold both
//! sides reads only where the two one-sided normals are decided one
//! ([`one_normal`]), as on a flat chart with a knot crease or at a smooth
//! seam. A line that is near the corner in space and not in the chart is
//! another sheet's, and there the corner is read as a foot is
//! ([`chart_normal_at`]), by its own normal or not at all.

use geom::{NurbsSurface, RunSide, SpanBeside, Surface, SurfaceJet};
use geom_core::decision::Escalation;
use geom_core::k_stats::Magnitude;
use geom_core::scalar_map::MapScalar;
use geom_core::{
    Band, Decide, Indeterminate, Lever, Margin, MarginDiag, Point3, Real, UnitVec3, Vec3,
    is_exact_zero,
};

#[cfg(test)]
use crate::certify::NurbsLane;
use crate::certify::NurbsLaneOf;

use crate::curvature_arm::curvature_lever_arm;
use crate::enters::{EntersMaterial, LeverEscalation, OutwardNormal, enters_material_reported};
use crate::implicit::implicit_outward_normal;

geom_core::decisions! {
    /// What a spline face's chart reads at a station of an edge's wedge.
    pub enum WedgeChartRead {
        /// The chart's two directions stand apart.
        Conditioning,
        /// A station lies on a line the normal breaks across.
        Line,
        /// The chart closes at its seam.
        Closed,
        /// The walk crosses the line, and which way.
        Crossing,
        /// Which side of a line the face's loop lies on.
        LoopSide,
        /// A station has an image on the chart.
        Image,
        /// The wedge's class holds over the whole span.
        Span,
        /// The chart bends past the band beside a line of it.
        Bend,
    }
}

geom_core::decisions! {
    /// What a spline face's normal reads at a point: defined, continuous,
    /// and on which side of a crease.
    pub enum SideRead {
        /// A stopped search's point is on the face.
        Foot,
        /// The point stands off every point where the normal is
        /// undefined.
        Regular,
        /// The point stands off every line the normal breaks across.
        Crease,
        /// Which side of a crease a box lies on.
        CreaseSide,
        /// The normals on a crease's two sides differ.
        CreaseFold,
        /// The rays a chart leaves its collapsed side's point along are
        /// apart.
        PoleOpens,
        /// The normal turns along a collapsed side.
        PoleTurn,
    }
}

/// Which of an edge's two half-edges walks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeHalf {
    /// The edge's `he_plus`, which walks the carrier forward.
    HePlus,
    /// The edge's `he_minus`, which walks it backward.
    HeMinus,
}

/// The edge's direction at a point, as one of its two half-edges walks
/// it: the carrier's derivative where that half-edge is the edge's
/// `he_plus`, and its negation where it is the other
/// ([`crate::EdgeCurve::walk_tangents`]'s convention). The caller mints
/// it from the half-edge in the face whose side is asked.
#[derive(Clone, Copy, Debug)]
pub struct EdgeWalk<T: Real>(Vec3<T>);

impl<T: Real> EdgeWalk<T> {
    /// The walk of `half` where the carrier's derivative is `derivative`.
    pub(crate) fn of_half(derivative: Vec3<T>, half: EdgeHalf) -> Self {
        Self(match half {
            EdgeHalf::HePlus => derivative,
            EdgeHalf::HeMinus => -derivative,
        })
    }
}

impl<T: Decide> EdgeWalk<T> {
    /// The walk of `curve`'s half `half` at the carrier's parameter `t`.
    #[must_use]
    pub fn along(curve: &crate::EdgeCurve<T>, t: T, half: EdgeHalf) -> Self {
        Self::of_half(curve.carrier().deriv(t), half)
    }
}

/// One face at the shared edge: its carrier and its `Face::sense` bit.
#[derive(Clone, Copy, Debug)]
pub struct SideFace<'a, T: Real> {
    /// The face's carrier.
    pub surface: &'a Surface<T>,
    /// The face's sense bit: its outward normal is its chart normal where
    /// `true` and the negation where `false`.
    pub sense: crate::FaceSense,
}

/// Which of the two faces [`dihedral_side`] reads a refusal names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideRole {
    /// The face whose side is asked.
    Departing,
    /// The face it is asked against.
    Against,
}

/// Which side of the face it is read against the departing face leaves
/// the edge on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceSide {
    /// Against the other face's outward normal: into its material.
    Material,
    /// Along its outward normal: away from its material.
    Outside,
}

/// Why [`dihedral_side`] read no side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SideEscalation {
    /// A spline face, at a scalar with no certified NURBS lane: the foot
    /// is a bracket read such a scalar may not mint.
    NoLane(SideRole),
    /// The projection of the point onto a spline face did not converge.
    FootInconclusive {
        /// The spline face.
        role: SideRole,
        /// The last distance the projection read, in meters.
        last_distance: f64,
    },
    /// The point's foot on a spline face's carrier lies in the band:
    /// whether the point is on that carrier is a size this tolerance
    /// cannot decide.
    FootUndecided {
        /// The spline face.
        role: SideRole,
        /// The foot distance's escalation.
        diag: Indeterminate,
    },
    /// The point's foot on a spline face's carrier, a regular point of
    /// it, is definitely apart from the point: the point is not on that
    /// carrier, so it is no point of an edge the face bounds.
    OffFace {
        /// The spline face.
        role: SideRole,
        /// The foot distance, decided past the band.
        margin: MarginDiag,
    },
    /// The point's foot on a spline face lies within the band of a point
    /// where the chart's normal is not defined or a line across which it
    /// is not continuous (module docs): an irregular point, a C⁰ knot
    /// run, or a closed chart's seam its normal is not decided one across.
    /// No normal is read.
    Crease {
        /// The spline face.
        role: SideRole,
        /// What refused ([`CreaseReading`]).
        reading: CreaseReading,
    },
    /// The arm, or the signed sine metered over it, did not decide.
    Lever(LeverEscalation),
    /// The tangent planes coincide at the point, so the departure has no
    /// first-order side: the side is the second order's to read.
    Tangent(MarginDiag),
}

/// **The side of `against` that `departing` leaves the shared edge on**
/// at `p` (module docs). `walk` is the edge's direction at `p` as
/// `departing`'s own half-edge walks it; `reach` is the faces' extent
/// from the edge, the arm's outer fold, as [`crate::classify_dihedral`]
/// takes it; `lane` is the scalar's certified NURBS lane, which a spline
/// face's foot is read through.
///
/// INVARIANT, enforced by the caller: `p` lies on the edge, so on both
/// faces. The door checks only that a spline face's CARRIER passes
/// through `p` ([`SideEscalation::OffFace`]), at a foot it does not place
/// in the face (module docs): a side read off a spline face is the
/// face's only once its caller has placed that foot in the face. An
/// analytic face's gradient is read at `p` as given.
///
/// **What leaves is a side, so the reading is of values.** A spline
/// face's foot is a place, at which no tangent is claimed (`geom_core`'s
/// README, DL5.2), so the normals, the arm and the sine are read on the
/// value channel, whatever the build's scalar. The foot is decided onto
/// `p` and off every line its normal breaks across, so another foot that
/// passes both reads the normal at `p` to the band.
///
/// # Errors
///
/// [`SideEscalation`]: a spline face's foot not decided onto its carrier,
/// or lying where its normal is not defined or not continuous, the arm or
/// the reading undecided, or a tangent dihedral.
pub fn dihedral_side<T: Decide>(
    departing: SideFace<'_, T>,
    against: SideFace<'_, T>,
    p: Point3<T>,
    walk: EdgeWalk<T>,
    reach: Lever<T>,
    lane: Option<impl NurbsLaneOf<T>>,
    band: Band,
) -> Result<(FaceSide, MarginDiag), SideEscalation> {
    let normal = |face, role| normal_at(face, role, p, reach, lane, band);
    let (n_dep, arm_dep) = normal(departing, SideRole::Departing)?;
    let (n_against, arm_against) = normal(against, SideRole::Against)?;
    let arm = reach.projected().min(arm_dep).min(arm_against);
    let departure = n_dep
        .vec()
        .cross(walk.0.map(Real::without_tangent).normalize());
    match enters_material_reported(departure, n_against, arm, band) {
        Ok((EntersMaterial::Enters, margin)) => Ok((FaceSide::Material, margin)),
        Ok((EntersMaterial::Exits, margin)) => Ok((FaceSide::Outside, margin)),
        Ok((EntersMaterial::Tangent, margin)) => Err(SideEscalation::Tangent(margin)),
        Err(e) => Err(SideEscalation::Lever(e)),
    }
}

/// A face's outward normal at a point and its curvature arm there, on the
/// value channel.
type NormalValue<T> = (OutwardNormal<<T as Real>::Value>, Lever<<T as Real>::Value>);

/// A face's outward normal at `p` and its curvature arm (module docs).
fn normal_at<T: Decide>(
    face: SideFace<'_, T>,
    role: SideRole,
    p: Point3<T>,
    reach: Lever<T>,
    lane: Option<impl NurbsLaneOf<T>>,
    band: Band,
) -> Result<NormalValue<T>, SideEscalation> {
    match face.surface.spline_chart() {
        None => {
            let (surface, p) = (face.surface.value_view(), p.map(Real::without_tangent));
            Ok((
                implicit_outward_normal(&surface, face.sense, p),
                curvature_lever_arm(&surface, p),
            ))
        }
        Some(chart) => {
            let lane = lane.ok_or(SideEscalation::NoLane(role))?;
            let foot = lane.surface_foot(chart, p, band);
            foot_normal(chart, face.sense, role, p, reach, foot, band)
        }
    }
}

/// A spline face's outward normal at the foot of `p`, and the radius of
/// its largest principal curvature there folded with `reach`.
fn foot_normal<T: Decide>(
    chart: &NurbsSurface<T>,
    sense: crate::FaceSense,
    role: SideRole,
    p: Point3<T>,
    reach: Lever<T>,
    foot: Result<
        crate::stopped_foot::Foot<geom::SurfaceProjection<T>>,
        geom::SurfaceProjectionRun<T>,
    >,
    band: Band,
) -> Result<NormalValue<T>, SideEscalation> {
    // A run that is no foot, whose best iterate's distance is in band:
    // whether the point is on the carrier is a size the tolerance cannot
    // decide, as for a foot.
    let foot = foot.map_err(|e| {
        match e.best.map(|best| {
            crate::dihedral::decide_reported(SideRead::Foot, Margin::of(best.distance), band)
        }) {
            Some(Err(diag)) => SideEscalation::FootUndecided {
                role,
                diag: diag.erased(),
            },
            _ => SideEscalation::FootInconclusive {
                role,
                last_distance: crate::stopped_foot::best_distance(&e),
            },
        }
    })?;
    let foot = foot.iterate();
    chart_point_normal_at(
        &chart.value_view(),
        sense,
        (foot.u, foot.v),
        p.map(Real::without_tangent),
        reach.projected(),
        SideRead::Foot,
        band,
    )
    .map_err(|refusal| match refusal {
        ChartPointRefusal::Irregular(reading) | ChartPointRefusal::Crease(reading) => {
            SideEscalation::Crease { role, reading }
        }
        ChartPointRefusal::Apart(margin) => SideEscalation::OffFace { role, margin },
        ChartPointRefusal::Undecided(diag) => SideEscalation::FootUndecided { role, diag },
    })
}

/// Why [`chart_point_normal`] read no normal at a chart point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChartPointRefusal {
    /// The chart point lies within the band of an irregular point of the
    /// chart, where `S_u × S_v` vanishes ([`regular_jet`]).
    Irregular(CreaseReading),
    /// The chart's point there is definitely apart from the point.
    Apart(MarginDiag),
    /// Whether the chart's point there is the point is in band.
    Undecided(Indeterminate),
    /// The chart point lies within the band of a line the chart's normal
    /// is not continuous across, or is not decided so ([`chart_normal_at`]):
    /// its distance from the line, or in band the turn of the normal across
    /// it, over the reach.
    Crease(CreaseReading),
}

/// **A spline chart's outward normal at the chart point `(u, v)` of a
/// point `p`**, and the radius of its largest principal curvature there
/// folded with `reach`: the one reading of a chart point for every
/// reader that holds one, a projection foot ([`dihedral_side`]) or a
/// chart point the caller placed on the face's own sheet.
///
/// The jet is read where the chart is regular ([`regular_jet`]) first: a
/// chart point where the chart's speed vanishes is a stationary point of
/// the distance, not a nearest one, so its distance decides nothing until
/// the point is regular. Then `S(u, v)` is decided onto `p` (`name`, a
/// magnitude), and the normal read where it is continuous
/// ([`chart_normal_at`]), with `sense` folded in there.
///
/// # Errors
///
/// [`ChartPointRefusal`], as its variants say.
pub fn chart_point_normal<N: geom_core::decision::Names, T: Decide>(
    chart: &NurbsSurface<T>,
    sense: crate::FaceSense,
    (u, v): (T, T),
    p: Point3<T>,
    reach: Lever<T>,
    name: N,
    band: Band,
) -> Result<(OutwardNormal<T>, Lever<T>), ChartPointRefusal> {
    let jet =
        regular_jet(chart, (u, v), reach.length(), band).map_err(ChartPointRefusal::Irregular)?;
    match crate::dihedral::decide_magnitude_reported(name, Margin::of((jet.point - p).norm()), band)
    {
        Ok((Magnitude::Zero, _)) => {}
        Ok((Magnitude::Positive, margin)) => return Err(ChartPointRefusal::Apart(margin)),
        Err(diag) => return Err(ChartPointRefusal::Undecided(N::erase(diag))),
    }
    chart_normal_at(chart, sense, &jet, (u, v), reach, band).map_err(ChartPointRefusal::Crease)
}

/// **The step from a chart point that is a place to the chart's
/// scalar**, at a scalar that carries no tangent. Private, and called
/// only by [`chart_point_normal_at`]
/// (`the_step_to_a_chart_place_is_this_files_own` pins both). What it
/// means at each scalar the bound admits is what `geom::places`' step
/// means: the number itself at `f64` and the probe, the point `[x, x]`
/// at `Interval`, its own unknown at `Sym` (`Real::from_computed`): every
/// caller hands a foot found for a moving point (a projection's, or the
/// in-trim foot a cell walk kept), which stands in for each member's own
/// foot, so the expression does not read it at its number (DL5.2). The
/// bound, which no dual meets, is `Real<Value = T>`, "no tangent
/// transport" and nothing more: the step decides nothing.
fn at_place<T: Real<Value = T>>(x: f64) -> T {
    // from_computed: found — dihedral_side::at_place: a point's foot, a projection's or the
    //   in-trim one a cell walk kept, read at and never held
    T::from_computed(x)
}

/// **[`chart_point_normal`] at a chart point that is a place**: `(u, v)`
/// is where the caller's placement chose to read the chart (a cell's
/// centre the point was decided into), not a root the model determines,
/// so it has no derivative and the normal read there has none
/// (`geom-core`'s README, DL5.2's place row). The reading therefore
/// exists only at a scalar that carries no tangent, `Value = T`: a
/// build at another scalar reads its chart's value view here, and is
/// handed the normal at `T::Value`.
///
/// ```compile_fail,E0271
/// use geom_core::{Band, Dual64, Lever, Point3};
/// fn at_a_dual(chart: &geom::NurbsSurface<Dual64>, p: Point3<Dual64>, reach: Lever<Dual64>, band: Band) {
///     let _ = geom_brep::chart_point_normal_at(chart, geom_brep::FaceSense::ALONG, (0.5, 0.5), p, reach, geom_brep::CertifyRead::WitnessOnSurface1, band);
/// }
/// ```
///
/// ```
/// use geom_core::{Band, Lever, Point3};
/// fn at_f64(chart: &geom::NurbsSurface<f64>, p: Point3<f64>, reach: Lever<f64>, band: Band) {
///     let _ = geom_brep::chart_point_normal_at(chart, geom_brep::FaceSense::ALONG, (0.5, 0.5), p, reach, geom_brep::CertifyRead::WitnessOnSurface1, band);
/// }
/// ```
///
/// A dual's chart is read on its value view, and what comes back is the
/// value scalar's:
///
/// ```
/// use geom_core::{Band, Dual64, Lever, Point3, Real};
/// fn on_its_values(
///     chart: &geom::NurbsSurface<Dual64>,
///     p: Point3<Dual64>,
///     reach: Lever<f64>,
///     band: Band,
/// ) -> Option<geom_brep::OutwardNormal<f64>> {
///     let p = p.map(Real::without_tangent);
///     geom_brep::chart_point_normal_at(&chart.value_view(), geom_brep::FaceSense::ALONG, (0.5, 0.5), p, reach, geom_brep::CertifyRead::WitnessOnSurface1, band)
///         .ok()
///         .map(|(normal, _)| normal)
/// }
/// ```
///
/// The bound is the step's, `Value = T` ("no tangent transport"),
/// spelled on `Decide` because the reading it steps into decides
/// ([`chart_point_normal`] is over `T: Decide`): one condition, on the
/// trait this function needs anyway.
///
/// # Errors
///
/// [`chart_point_normal`]'s.
pub fn chart_point_normal_at<N: geom_core::decision::Names, T: Decide<Value = T>>(
    chart: &NurbsSurface<T>,
    sense: crate::FaceSense,
    (u, v): (f64, f64),
    p: Point3<T>,
    reach: Lever<T>,
    name: N,
    band: Band,
) -> Result<(OutwardNormal<T>, Lever<T>), ChartPointRefusal> {
    chart_point_normal(
        chart,
        sense,
        (at_place(u), at_place(v)),
        p,
        reach,
        name,
        band,
    )
}

/// Why a spline chart's normal is not read at a point (module docs): the
/// point's distance from where the normal is not defined or not
/// continuous, zero or in band; or, in band, the turn between the normals
/// on a line's two sides, over the reach.
pub type CreaseReading = Result<MarginDiag, Indeterminate>;

/// **The jet of `chart` at `(u, v)`, where its normal is defined**: the
/// regularity reading of the module docs. `reach` is the extent the
/// caller reads the face over, which a direction along which
/// `S_u × S_v` does not change reads as the distance to an irregular
/// point.
///
/// # Errors
///
/// The [`CreaseReading`] of an irregular point (`S_u × S_v` vanishing:
/// coincident control rows, a pole) within the band of `(u, v)`.
pub fn regular_jet<T: Decide>(
    chart: &NurbsSurface<T>,
    (u, v): (T, T),
    reach: T,
    band: Band,
) -> Result<SurfaceJet<T>, CreaseReading> {
    let jet = chart.ders(u, v);
    match near_as(SideRead::Regular, irregular_reach(&jet, reach), band) {
        Some(reading) => Err(reading),
        None => Ok(jet),
    }
}

/// **A spline face's outward normal at a regular jet of its chart** at
/// `(u, v)` ([`regular_jet`]), and the radius of its largest principal
/// curvature there folded with `reach`. The point is the face's own: the
/// caller decides it is (a foot decided onto the carrier and placed in
/// the face, or a boundary point read off its pcurve).
///
/// # Errors
///
/// The [`CreaseReading`] of a line the normal is not continuous across
/// (an interior knot run of multiplicity at least the degree, or a
/// closed chart's seam the two ends' normals are not decided one at)
/// within the band of the jet's point: the face has a normal on each side
/// of it, and no one of them is the normal there.
pub fn chart_normal_at<T: Decide>(
    chart: &NurbsSurface<T>,
    sense: crate::FaceSense,
    jet: &SurfaceJet<T>,
    (u, v): (T, T),
    reach: Lever<T>,
    band: Band,
) -> Result<(OutwardNormal<T>, Lever<T>), CreaseReading> {
    chart_normal_turning(chart, sense, jet, (u, v), (reach, || reach), band)
}

/// [`chart_normal_at`] with the turn of a seam's normals levered at
/// `turn_over`, read only on a seam: the longer of the chart's reach and the
/// length the caller levers its own reading at, where it knows that one
/// ([`crate::classify_seam`]).
pub(crate) fn chart_normal_turning<T: Decide>(
    chart: &NurbsSurface<T>,
    sense: crate::FaceSense,
    jet: &SurfaceJet<T>,
    (u, v): (T, T),
    (reach, turn_over): (Lever<T>, impl FnOnce() -> Lever<T>),
    band: Band,
) -> Result<(OutwardNormal<T>, Lever<T>), CreaseReading> {
    let lines = creases_near(chart, jet.point, (u, v), band);
    // An interior run is a crease by its multiplicity.
    if let Some(run) = lines.iter().find(|line| line.seam_end.is_none()) {
        return Err(run.reading);
    }
    let own = (
        OutwardNormal::from_chart(jet.du.cross(jet.dv).normalize(), sense),
        crate::curvature_arm::chart_jet_arm(jet, reach),
    );
    let Some(seam) = lines.first() else {
        return Ok(own);
    };
    if let Some(reading) = pinched(chart, jet.point, (u, v), &lines, band) {
        return Err(reading);
    }
    // At a corner both directions close at, four spans meet.
    let sides = |dir| {
        lines
            .iter()
            .find(|line| line.dir == dir)
            .map_or(vec![None], |line| line.sides().to_vec())
    };
    let arm = one_normal(
        chart,
        sense,
        (u, v),
        &lines,
        (&sides(ChartDir::U), &sides(ChartDir::V)),
        (reach, turn_over(), seam.reading),
        band,
    )?;
    // The jet's own normal, and not a side's. On the seam the two are one
    // to the band. But a line is near by its distance in space, so the point
    // can be on another sheet of the chart that passes through the seam, and
    // there the seam's normal is not the point's.
    Ok((own.0, own.1.min(arm)))
}

/// A length the foot lies within: `Some` with its reading where the band
/// does not decide it positive (zero or in band), `None` past the band.
fn near_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    distance: T,
    band: Band,
) -> Option<CreaseReading> {
    match crate::dihedral::decide_magnitude_reported(name, Margin::of(distance), band) {
        Ok((Magnitude::Positive, _)) => None,
        Ok((Magnitude::Zero, margin)) => Some(Ok(margin)),
        Err(diag) => Some(Err(N::erase(diag))),
    }
}

/// **A first-order estimate of how far from the jet's point the chart's
/// normal `m = S_u × S_v` vanishes**, in meters: the least over the two
/// directions of `‖m‖·‖S_x‖/‖∂_x m‖`, the distance at which `m`'s
/// linearisation at the point reaches zero, folded with `reach` so a
/// direction along which `m` does not change reads the faces' extent.
/// It is read at one point and bounds nothing: `m` can vanish nearer
/// than it says where its higher derivatives are large, so a gate on it
/// rejects a point near an irregular one only as far as the
/// linearisation sees. Poison where `m` and its change both vanish.
fn irregular_reach<T: Decide>(jet: &SurfaceJet<T>, reach: T) -> T {
    let m = jet.du.cross(jet.dv);
    let along = |speed: T, dm: Vec3<T>| {
        let lever = m.norm() * speed;
        lever / dm.norm().max(lever / reach)
    };
    let dm_u = jet.duu.cross(jet.dv) + jet.du.cross(jet.duv);
    let dm_v = jet.duv.cross(jet.dv) + jet.du.cross(jet.dvv);
    along(jet.du.norm(), dm_u).min(along(jet.dv.norm(), dm_v))
}

/// **The interior crease run of `chart` the point at `(u, v)` lies on**, or
/// within the band of: `None` where it is decided off every one, and a run
/// decided at the point before one in the band. A closed chart's seam is
/// not one, smooth or creased: it is where the chart's domain ends, and no
/// knot of the surface. `(u, v)` is in the chart's cover, as a boundary
/// point's own parameters off its edge's image are.
pub fn interior_crease_at<T: Decide>(
    chart: &NurbsSurface<T>,
    (u, v): (T, T),
    band: Band,
) -> Option<CreaseReading> {
    let (u, v) = crate::chart_cover::named_in_domain(chart, (u, v), band);
    let at = chart.ders(u, v).point;
    let runs: Vec<CreaseReading> = creases_near(chart, at, (u, v), band)
        .into_iter()
        .filter(|line| line.seam_end.is_none())
        .map(|line| line.reading)
        .collect();
    runs.iter().find(|r| r.is_ok()).or(runs.first()).copied()
}

/// **Whether an edge along `carrier` over its interval `(t0, t1)`, between two
/// faces of the one spline `surface`, lies inside it**: along one line of its
/// chart, where the surface bends, everywhere along the line and within
/// the band beside it, at a radius decided past the band. A bend tighter than
/// that is a fold at this tolerance, whether or not the net makes it exactly
/// sharp.
///
/// `sides` gives each face's sense and its image of the edge. The images are the
/// caller's, each certified on the edge already, and off the chart's seam the
/// edge is not placed on them again.
///
/// - *Two sides*: the faces have one sense. The edge runs one way about the one
///   face and the other way about the other, each lying to the left as its own
///   outward normal sees it, so two that lie on one side of it, the wall folded
///   back on itself, have opposite senses.
/// - *One line*: both images are iso lines ([`crate::Pcurve::IsoLine`]) stated by the
///   same numbers, read as structure. A curve of space that a chart carries at
///   two places has two images, and an image of another form is not compared.
///   The seam of a closed chart alone is one line with two numbers, the chart's
///   two ends, and is read as such ([`one_plane_across_seam`]). Either image may
///   state either: which one it states says nothing of where the face lies.
/// - *All of it*: its stretch stays in the domain of the coordinate that moves
///   along it, so the radius speaks for the whole edge.
/// - *The radius* ([`crate::NurbsLane::bend_radius_beside`], `bend`) is a lower
///   bound, over the chart's cells cut finer until one cut shows it
///   ([`crate::CellResolution::LADDER`]). There is none where the chart may have
///   no normal, where the strip runs past an end of the domain, or where a knot line of full multiplicity lies in
///   the strip or meets the line, its ends included. The strip is as wide as
///   the band, so a crease this line may lie on is one that
///   [`interior_crease_at`] refuses at a point of it. On the seam the strip is
///   the chart's two ends, each read on its own side.
///
/// `Ok(false)` says only that this does not show it, and so does a scalar with
/// no reader.
///
/// # Errors
///
/// `geom_brep::WedgeChartRead::Bend`, where a radius is read on such a line and
/// is not past the band.
pub fn one_smooth_line<T: Decide>(
    surface: &geom::Surface<T>,
    sides: [(crate::FaceSense, &crate::Pcurve<T>); 2],
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    reach: crate::ReachBounds<'_, T>,
    bend: Option<crate::BendReader<T>>,
    band: Band,
) -> Result<bool, Indeterminate> {
    use geom_core::ladder::{Answering, Rung, climb};
    let [(sense, image), (other_sense, other_image)] = sides;
    let (
        Some(chart),
        crate::Pcurve::IsoLine { line, at0, rate },
        crate::Pcurve::IsoLine {
            line: other,
            at0: other_at0,
            rate: other_rate,
        },
    ) = (surface.spline_chart(), image, other_image)
    else {
        return Ok(false);
    };
    let same = |a: T, b: T| is_exact_zero(a - b);
    if sense != other_sense
        || line.axis != other.axis
        || !same(*at0, *other_at0)
        || !same(*rate, *other_rate)
    {
        return Ok(false);
    }
    let (arm_u, arm_v) = chart.stretch_sup();
    let (domain_u, domain_v) = (
        chart.knot_values_u().domain(),
        chart.knot_values_v().domain(),
    );
    let (held, run, run_arm) = match line.axis {
        crate::ssi::ChartAxis::U => (domain_u, domain_v, arm_v),
        crate::ssi::ChartAxis::V => (domain_v, domain_u, arm_u),
    };
    let (a, b) = (*at0 + *rate * t0, *at0 + *rate * t1);
    let (low, high) = (a.min(b), a.max(b));
    // How far the stretch runs past the domain.
    let past = (run.0 - low).max(high - run.1).max(T::zero());
    let stays = matches!(
        near_as(WedgeChartRead::Line, run_arm.to_meters(past), band),
        Some(Ok(_))
    );
    let Some(bend) = bend.filter(|_| stays) else {
        return Ok(false);
    };
    let at = |value: T| crate::ChartLine {
        axis: line.axis,
        value,
    };
    let bends = |value: T, sides: crate::LineSides| {
        let strip = crate::BesideLine {
            line: at(value),
            run: (low, high),
            sides,
            within: band.escalate(),
        };
        // any-climb: pin — a_wall_bounded_loosely_whole_answers_at_a_finer_cut
        climb(Answering::Any, crate::CellResolution::LADDER, |cut| {
            bend(chart, &strip, cut).map_or(Rung::Passes, |radius| {
                let margin = Margin::<T, _>::at_least(radius);
                let past = crate::dihedral::decide_positive(WedgeChartRead::Bend, margin, band);
                Rung::of_reading(past.map(Some).map_err(geom_core::Escalation::erased))
            })
        })
        .into_reading()
        .map(|shown| shown.is_some())
    };
    let on_an_end = |value: T| same(value, held.0) || same(value, held.1);
    if on_an_end(line.value) && on_an_end(other.value) {
        let ends = [held.0, held.1].map(|value| crate::Pcurve::IsoLine {
            line: at(value),
            at0: *at0,
            rate: *rate,
        });
        return Ok(
            one_plane_across_seam(surface, ends, (carrier, (t0, t1)), reach, band)
                && bends(held.0, crate::LineSides::Above)?
                && bends(held.1, crate::LineSides::Below)?,
        );
    }
    if !same(line.value, other.value) {
        return Ok(false);
    }
    bends(line.value, crate::LineSides::Both)
}

/// **Whether a spline `surface` closes along an edge on its chart's seam with
/// one tangent plane there to the band**, all along the edge: `rows` are the
/// edge's images on the chart's two ends.
///
/// - Each end holds the edge within the band, by its image's certificate, so
///   the chart closes along it. The certificate is over the end's whole row: a
///   chart that parts beyond the edge is refused too. The two rows have to
///   share their weights bit for bit, up to one factor.
/// - The two ends leave the edge one way at every point of it, and nowhere is
///   the one folded back on the other (`contact::sides_along`): a fold's two
///   sides touch as a smooth wall's do.
/// - The two touch along the whole edge, read as two faces that share it as a
///   row of their charts ([`crate::contact`]), over `reach`: the sine between
///   the ways they leave it, about the edge's own tangent, is within the band.
///
/// What is read is the turn about the edge. Each row may lie off the edge by
/// the band, and over a short span that much tips its tangent, and the normal
/// with it, by more than the band: a place read as one, and not a corner.
///
/// **The band is enough here, and inside the chart it is not asked.** Off the
/// ends one net has one tangent plane at each point, and there is nothing to
/// compare. At the seam two rows of control meet, as two surfaces do along an
/// edge, and nothing but a reading says how nearly.
fn one_plane_across_seam<T: Decide>(
    surface: &geom::Surface<T>,
    rows: [crate::Pcurve<T>; 2],
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> bool {
    use crate::contact::{Contact, ContactArms, HeldImage, LazyArm, Leaving};
    let held = |row| crate::PcurveCache::certify(row, t0, t1, carrier, surface, band).ok();
    let [first, last] = rows;
    let Some((first, last)) = held(first).zip(held(last)) else {
        return false;
    };
    let (span, arm) = ((t0, t1), reach.below());
    let images = [&first, &last].map(|row| (surface, Some(HeldImage::of(row))));
    matches!(
        crate::contact::sides_along(images, carrier, span, arm, band),
        Some(Ok(Leaving::OneWay(geom_core::NonzeroSign::Positive)))
    ) && matches!(
        crate::contact::contact_over(
            [(surface, Some(&first)), (surface, Some(&last))],
            carrier,
            span,
            ContactArms {
                crossing: LazyArm::known(arm),
                touching: reach,
            },
            band,
        ),
        Some(Ok(Contact::Touching))
    )
}

/// A parameter direction of a chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChartDir {
    /// `u`: a line of it is an iso line `u = c`, across which `u` changes.
    U,
    /// `v`.
    V,
}

impl ChartDir {
    /// `(of_u, of_v)` read in this direction.
    fn pick<X>(self, (of_u, of_v): (X, X)) -> X {
        match self {
            Self::U => of_u,
            Self::V => of_v,
        }
    }

    /// The [`geom::NurbsSurface::ders_beside`] argument naming `side` of
    /// breakpoint run `run` in this direction and none in the other.
    fn beside(self, run: usize, side: RunSide) -> (SpanBeside, SpanBeside) {
        match self {
            Self::U => (Some((run, side)), None),
            Self::V => (None, Some((run, side))),
        }
    }
}

/// A line of a chart its normal may not be continuous across, near a point
/// ([`creases_near`]).
#[derive(Clone, Copy, Debug)]
struct CreaseLine<T: Decide> {
    /// The direction its parameter is of.
    dir: ChartDir,
    /// The breakpoint run it lies on: an interior crease run, or for a
    /// closed chart's seam the first run (its other copy the last).
    run: usize,
    /// Its parameter value.
    at: T,
    /// For a seam, the domain's last run and its value.
    seam_end: Option<(usize, T)>,
    /// The point's distance from it, as decided: zero, or in band.
    reading: CreaseReading,
}

impl<T: Decide> CreaseLine<T> {
    /// The line's two sides, as [`geom::NurbsSurface::ders_beside`] names
    /// them: above its run, and below it, or below a seam's other end.
    fn sides(&self) -> [SpanBeside; 2] {
        let below = self.seam_end.map_or(self.run, |(last, _)| last);
        [
            Some((self.run, RunSide::Above)),
            Some((below, RunSide::Below)),
        ]
    }

    /// Whether the point at `(u, v)`, whose jet is `jet`, is within the band
    /// of the line in the chart, metered at the chart's speed across it: a
    /// line near in space alone is on another sheet.
    fn is_beside(&self, jet: &SurfaceJet<T>, (u, v): (T, T), band: Band) -> bool {
        let (own, speed) = self.dir.pick(((u, jet.du.norm()), (v, jet.dv.norm())));
        let from = |at: T| near_as(WedgeChartRead::Line, (own - at).abs() * speed, band).is_some();
        from(self.at) || self.seam_end.is_some_and(|(_, end)| from(end))
    }

    /// The parameter to read `side` of this line at, `own` being the
    /// point's: a seam's own end on that side, whose span no other
    /// parameter near the seam lies in, and the point's own elsewhere.
    fn parameter(&self, own: T, side: SpanBeside) -> T {
        match (self.seam_end, side) {
            (Some(_), Some((run, _))) if run == self.run => self.at,
            (Some((_, end)), Some(_)) => end,
            _ => own,
        }
    }
}

/// Every line of `chart` its normal may not be continuous across that the
/// foot `at`, at chart parameters `(u, v)`, lies within the band of
/// (module docs), `u`'s first: per direction, each interior crease run,
/// measured from the foot along the iso line through it, then a closed
/// seam, both domain ends within the band of the foot, smooth or not. An
/// open chart's own boundary, where a rim point's foot sits, is one end
/// alone and no line.
///
/// Whether the chart closes is asked at the foot alone, by the two ends'
/// distances from it, and so is not [`crate::spline_net_closes`]'s question
/// nor [`chart_station_jets`]', which read the whole boundary rows: those two
/// name a period or read a side past the end, which every point of the seam
/// must share. Here a chart whose ends meet at the foot and part elsewhere
/// still has two normals at the foot.
fn creases_near<T: Decide>(
    chart: &NurbsSurface<T>,
    at: Point3<T>,
    (u, v): (T, T),
    band: Band,
) -> Vec<CreaseLine<T>> {
    let near = |d: T| near_as(SideRead::Crease, d, band);
    crease_distances(chart, at, (u, v))
        .into_iter()
        .filter_map(|line| {
            let reading = match line.seam_end {
                None => near(line.distance[0])?,
                Some(_) => match (near(line.distance[0]), near(line.distance[1])) {
                    (Some(reading), Some(_)) => reading,
                    _ => return None,
                },
            };
            Some(CreaseLine {
                dir: line.dir,
                run: line.run,
                at: line.at,
                seam_end: line.seam_end,
                reading,
            })
        })
        .collect()
}

/// **The reading of a seam among `lines` that is a pinch**: `None` where each
/// leads round the chart and back. Both ends of a direction are near a point
/// `at` where the chart closes, and also where the whole iso line through it
/// shrinks to a point, closed chart or not: a pole, or a wall's rulings
/// pinched to nothing. There the chart has no normal, and the jets at the two
/// ends agree on what is left of one, which rounding can be all of, so
/// neither their turn nor [`irregular_reach`] says so. The line is told from
/// a pinch by a point of it decided off `at`, asked at each span's middle.
fn pinched<T: Decide>(
    chart: &NurbsSurface<T>,
    at: Point3<T>,
    (u, v): (T, T),
    lines: &[CreaseLine<T>],
    band: Band,
) -> Option<CreaseReading> {
    let leads_off = |dir: ChartDir| {
        let ends: Vec<T> = dir
            .pick((chart.knot_values_u(), chart.knot_values_v()))
            .breakpoints()
            .collect();
        ends.windows(2).any(|span| {
            let middle = geom::mid_param(span[0], span[1]);
            let (u, v) = dir.pick(((middle, v), (u, middle)));
            let off = (chart.ders(u, v).point - at).norm();
            near_as(SideRead::Crease, off, band).is_none()
        })
    };
    lines
        .iter()
        .find(|line| line.seam_end.is_some() && !leads_off(line.dir))
        .map(|line| line.reading)
}

/// A line of a chart its normal may not be continuous across, with the
/// point's distance from it along the iso line through the point: one
/// distance for an interior crease run, one per domain end for a closed
/// seam ([`crease_distances`]).
struct CreaseDistance<T: Real> {
    dir: ChartDir,
    run: usize,
    at: T,
    seam_end: Option<(usize, T)>,
    distance: [T; 2],
}

/// Every line [`creases_near`] reads, near or not, with the point's
/// distances from it, `u`'s first: per direction, each interior crease
/// run, then the domain's two ends, which are one line only where both
/// are near (a closed seam).
fn crease_distances<T: Decide>(
    chart: &NurbsSurface<T>,
    at: Point3<T>,
    (u, v): (T, T),
) -> Vec<CreaseDistance<T>> {
    let mut lines = Vec::new();
    for (knots, dir) in [
        (chart.knot_values_u(), ChartDir::U),
        (chart.knot_values_v(), ChartDir::V),
    ] {
        let from = |c: T| {
            let on_line = match dir {
                ChartDir::U => chart.ders(c, v).point,
                ChartDir::V => chart.ders(u, c).point,
            };
            (on_line - at).norm()
        };
        let runs: Vec<T> = knots.breakpoints().collect();
        for r in knots.structure().crease_runs() {
            let d = from(runs[r]);
            lines.push(CreaseDistance {
                dir,
                run: r,
                at: runs[r],
                seam_end: None,
                distance: [d, d],
            });
        }
        let last = runs.len() - 1;
        lines.push(CreaseDistance {
            dir,
            run: 0,
            at: runs[0],
            seam_end: Some((last, runs[last])),
            distance: [from(runs[0]), from(runs[last])],
        });
    }
    lines
}

/// How a face's half-edge runs along the station's tangent, the
/// direction its loop's material lies to the left of, seen from the
/// outward normal ([`chart_station_jets`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Runs {
    /// With the tangent: the walk's plus face.
    Along,
    /// Against it: the minus face.
    Against,
    /// Not known to the walk (a rim's, whose faces ride it on their own
    /// edges).
    Unknown,
}

/// **An escalation of a reading that has nothing to decide on**: the
/// kernel holds no value of the quantity `name` reads, so its margin is
/// unreadable. It is taken back from the funnel door, which records it
/// on the frame's log as it records any unreadable margin; an unreadable
/// margin never classifies positive.
pub(crate) fn unread<N: geom_core::decision::Names>(name: N, band: Band) -> Indeterminate {
    N::erase(
        crate::dihedral::decide_positive(name, Margin::of(f64::NAN), band)
            .err()
            .unwrap_or_else(|| unreachable!("an unreadable margin never classifies positive")),
    )
}

/// `jet`, gated where its normal is defined and well-conditioned: past
/// the band of an irregular point by [`irregular_reach`]'s estimate
/// (`geom_brep::SideRead::Regular`), and with `S_u` and `S_v` apart by more
/// than the band over `reach` (`geom_brep::WedgeChartRead::Conditioning`: the sine of
/// their angle, levered at `reach`), so the normal's direction is not
/// read off two nearly parallel tangents.
fn conditioned<T: Decide>(
    jet: SurfaceJet<T>,
    reach: T,
    band: Band,
) -> Result<SurfaceJet<T>, Indeterminate> {
    crate::dihedral::decide_positive(
        SideRead::Regular,
        Margin::of(irregular_reach(&jet, reach)),
        band,
    )
    .map_err(Escalation::erased)?;
    let sine = jet.du.cross(jet.dv).norm() / (jet.du.norm() * jet.dv.norm());
    crate::dihedral::decide_positive(WedgeChartRead::Conditioning, Margin::of(sine * reach), band)
        .map_err(Escalation::erased)?;
    Ok(jet)
}

/// One side of a line, as the chart parameter it is read at and the span
/// beside it.
type LineSide<T> = (T, SpanBeside);

/// **A spline face's jets at a station of a wedge, just before and just
/// after it along the walk** (module docs): `chart`'s jet at `(u, v)`,
/// the chart parameters of `station`'s point on the face's own sheet, in
/// the chart's cover ([`crate::chart_cover::named_in_domain`]), gated where
/// its normal is defined ([`conditioned`]), read once for both unless the
/// station lies on a line the normal may break across.
///
/// A line is an interior crease run, or a closed chart's seam (its two
/// domain ends decided one line where the station is, by the distance
/// between them, `geom_brep::WedgeChartRead::Closed`); an open chart's end is no line,
/// its one side being the face. Whether an end closes is asked only
/// where the walk reads a side past it: a side inside the domain is the
/// station's own jet whether or not the chart closes. The station lies on a line where its own
/// parameter lies within the band of the line's, metered at the chart's
/// speed across it (`geom_brep::WedgeChartRead::Line`). There the face is read at the
/// line, on the side the walk reaches it from and the side it leaves on:
/// an edge crossing the line (its image's rate across the line decided,
/// `geom_brep::WedgeChartRead::Crossing`) reads the span it comes from before and the
/// span it enters after, and one running along it reads the span its
/// loop's material lies in, by `runs` and `sense`, both times
/// (`geom_brep::WedgeChartRead::LoopSide`). A side past a closed chart's end is read
/// at its other end. A line within the band of the station in space but
/// not in the chart is another sheet of it, and escalates: the station's
/// own jet would not be read beside it (`geom_brep::SideRead::Crease`).
///
/// # Errors
///
/// An escalation of any gate above; a line the walk runs along whose
/// loop side the walk does not know ([`Runs::Unknown`]), or two lines of
/// one direction at the station.
pub(crate) fn chart_station_jets<T: Decide>(
    chart: &NurbsSurface<T>,
    (u, v): (T, T),
    station: &crate::dihedral::Station<T>,
    (sense, runs): (crate::FaceSense, Runs),
    reach: T,
    band: Band,
) -> Result<([SurfaceJet<T>; 2], bool), Indeterminate> {
    let (u, v) = crate::chart_cover::named_in_domain(chart, (u, v), band);
    let own = conditioned(chart.ders(u, v), reach, band)?;
    let at = station.point();
    // The station's tangent in the chart, `τ = a·S_u + b·S_v`, by the
    // first fundamental form.
    let tau = station.tangent();
    let (e, f, g) = (own.du.dot(own.du), own.du.dot(own.dv), own.dv.dot(own.dv));
    let (tu, tv) = (tau.dot(own.du), tau.dot(own.dv));
    let area = e * g - f.powi(2);
    let (a, b) = ((g * tu - f * tv) / area, (e * tv - f * tu) / area);
    let lever = reach / tau.norm();
    let mut sides: [Option<[LineSide<T>; 2]>; 2] = [None, None];
    for (slot, dir) in [(0, ChartDir::U), (1, ChartDir::V)] {
        let knots = match dir {
            ChartDir::U => chart.knot_values_u(),
            ChartDir::V => chart.knot_values_v(),
        };
        let (p, speed) = dir.pick(((u, own.du.norm()), (v, own.dv.norm())));
        let on_line = |c: T| match dir {
            ChartDir::U => chart.ders(c, v).point,
            ChartDir::V => chart.ders(u, c).point,
        };
        let in_chart = |c: T| near_as(WedgeChartRead::Line, (p - c).abs() * speed, band).is_some();
        let runs_at: Vec<T> = knots.breakpoints().collect();
        let last = runs_at.len() - 1;
        let mut lines: Vec<(usize, T)> = Vec::new();
        for r in knots.structure().crease_runs() {
            let c = runs_at[r];
            if in_chart(c) {
                lines.push((r, c));
            } else {
                crate::dihedral::decide_positive(
                    SideRead::Crease,
                    Margin::of((on_line(c) - at).norm()),
                    band,
                )
                .map_err(Escalation::erased)?;
            }
        }
        let (c0, c1) = (runs_at[0], runs_at[last]);
        let (near0, near1) = (in_chart(c0), in_chart(c1));
        // Whether the chart closes across its two ends in `dir`: their
        // points through the station, and how far apart its two sides stand
        // as curves, the farther. The sides carry the ends' own coordinates,
        // which the points through the station only sum to, so a stack its
        // ends are a step apart reads the step. The measure is
        // [`crate::spline_net_closes`]'s; that fold reads a net in band as
        // open, which would read a side here where this escalates.
        let closed = || {
            let axis = dir.pick((crate::ChartAxis::U, crate::ChartAxis::V));
            let rows = crate::pcurve_cache::sides_apart(chart, axis)
                .into_iter()
                .flatten()
                .fold(T::zero(), |most, apart| most.max(apart));
            crate::dihedral::decide_magnitude_reported(
                WedgeChartRead::Closed,
                Margin::of((on_line(c0) - on_line(c1)).norm().max(rows)),
                band,
            )
            .map(|(magnitude, _)| magnitude == Magnitude::Zero)
        };
        // A domain end the station is on: the end's run, its parameter,
        // and the other end's, which the side past it wraps to if the
        // chart closes there.
        let end = if near0 || near1 {
            Some(if near0 {
                (0, c0, (last, c1))
            } else {
                (last, c1, (0, c0))
            })
        } else {
            let far = (on_line(c0) - at).norm().max((on_line(c1) - at).norm());
            // question-mark: not-a-search — every crease run the station is not on must lie off it
            // in space, in both chart directions (another sheet escalates); every line is needed,
            // so the first refusal is as good as any.
            crate::dihedral::decide_positive(SideRead::Crease, Margin::of(far), band)
                .map_err(Escalation::erased)?;
            None
        };
        let (run, c, seam) = match (lines.as_slice(), end) {
            ([], None) => continue,
            (&[(run, c)], None) => (run, c, None),
            ([], Some((run, c, other))) => (run, c, Some(other)),
            (&[(run, c)], Some(_)) if !closed().map_err(Escalation::erased)? => (run, c, None),
            _ => return Err(unread(WedgeChartRead::Line, band)),
        };
        let (across, other) = dir.pick(((a, b), (b, a)));
        let crossing = crate::dihedral::decide(
            WedgeChartRead::Crossing,
            Margin::of(across * speed * lever),
            band,
        );
        let increasing = match crossing {
            Ok(geom_core::Sign::Positive) => [false, true],
            Ok(geom_core::Sign::Negative) => [true, false],
            Ok(geom_core::Sign::Zero) | Err(_) => {
                let walks = match runs {
                    Runs::Along => T::from_f64(1.0),
                    Runs::Against => T::from_f64(-1.0),
                    // An end of a chart that does not close there is the
                    // face's one side, whichever side the loop is on.
                    Runs::Unknown if seam.is_some() && !closed().map_err(Escalation::erased)? => {
                        continue;
                    }
                    Runs::Unknown => return Err(unread(WedgeChartRead::LoopSide, band)),
                };
                // The loop's left, `(−b, a)` rotated from its direction,
                // read across the line.
                let left = match dir {
                    ChartDir::U => -other,
                    ChartDir::V => other,
                } * walks;
                let other_speed = dir.pick((own.dv.norm(), own.du.norm()));
                let side = crate::dihedral::decide_nonzero(
                    WedgeChartRead::LoopSide,
                    Margin::of(left * other_speed * lever),
                    band,
                )
                .map_err(Escalation::erased)?;
                let up = (side == geom_core::NonzeroSign::Positive) == sense.same_sense();
                [up, up]
            }
        };
        // At a domain end, a side inside the domain is the station's own
        // jet; only a side past the end asks whether the chart closes
        // there, and an end that does not close is no line.
        if seam.is_some() {
            let inside = |up: bool| (run == 0) == up;
            if increasing.into_iter().all(inside) || !closed().map_err(Escalation::erased)? {
                continue;
            }
        }
        let side = |up: bool| -> LineSide<T> {
            match (seam, up) {
                (None, true) => (c, Some((run, RunSide::Above))),
                (None, false) => (c, Some((run, RunSide::Below))),
                (Some(_), true) if run == 0 => (c, Some((run, RunSide::Above))),
                (Some(_), false) if run != 0 => (c, Some((run, RunSide::Below))),
                (Some((wrap, at)), true) => (at, Some((wrap, RunSide::Above))),
                (Some((wrap, at)), false) => (at, Some((wrap, RunSide::Below))),
            }
        };
        sides[slot] = Some([side(increasing[0]), side(increasing[1])]);
    }
    if sides.iter().all(Option::is_none) {
        return Ok(([own, own], false));
    }
    let read = |k: usize| {
        let (pu, bu) = sides[0].map_or((u, None), |s| s[k]);
        let (pv, bv) = sides[1].map_or((v, None), |s| s[k]);
        conditioned(chart.ders_beside(pu, pv, (bu, bv)), reach, band)
    };
    Ok(([read(0)?, read(1)?], true))
}

/// Which side of `line` the box `[lo, hi]` (its parameter range across
/// the line) lies on, if one (`SideRead::CreaseSide`): for an
/// interior line, the side the box reaches past the line on, and not the
/// other; for a seam, the domain end the box touches (beside the first
/// run, above it, or the last, below it), and not the other, or, for a box
/// that runs on past an end in the chart's cover, the side it runs on to.
/// Each reach is a signed parameter difference metered at the chart's speed
/// across the line on that side's span at `(u, v)`; a reach decided positive
/// is past, one decided zero or negative is not.
///
/// # Errors
///
/// A reach the band does not decide, as its [`CreaseReading`].
fn side_of_line<T: Decide>(
    chart: &NurbsSurface<T>,
    (u, v): (T, T),
    line: &CreaseLine<T>,
    (lo, hi): (T, T),
    band: Band,
) -> Result<Option<(usize, RunSide)>, CreaseReading> {
    let past = |m: T, (run, side): (usize, RunSide)| {
        let own = line.dir.pick((u, v));
        let on = line.parameter(own, Some((run, side)));
        let (u, v) = line.dir.pick(((on, v), (u, on)));
        let jet = chart.ders_beside(u, v, line.dir.beside(run, side));
        let speed = line.dir.pick((jet.du, jet.dv)).norm();
        crate::dihedral::decide(
            SideRead::CreaseSide,
            Margin::metered(m, geom_core::InfSpeed::new(speed)),
            band,
        )
        .map(|sign| sign == geom_core::Sign::Positive)
        .map_err(|cause| Err(cause.erased()))
    };
    let above = (line.run, RunSide::Above);
    Ok(match line.seam_end {
        None => {
            let up = past(hi - line.at, above)?;
            let down = past(line.at - lo, (line.run, RunSide::Below))?;
            match (up, down) {
                (true, false) => Some(above),
                (false, true) => Some((line.run, RunSide::Below)),
                _ => None,
            }
        }
        Some((last, end)) => {
            // A box that runs past an end of the domain, in the cover, is on
            // the other end's side there, unless it is on both.
            let below = (last, RunSide::Below);
            if !crate::chart_cover::inside(hi, (line.at, end)) && past(hi - end, below)? {
                return Ok((!past(end - lo, below)?).then_some(above));
            }
            if !crate::chart_cover::inside(lo, (line.at, end)) && past(line.at - lo, above)? {
                return Ok((!past(hi - line.at, above)?).then_some(below));
            }
            let off_first = past(lo - line.at, above)?;
            let off_last = past(end - hi, (last, RunSide::Below))?;
            match (off_first, off_last) {
                (false, true) => Some(above),
                (true, false) => Some((last, RunSide::Below)),
                _ => None,
            }
        }
    })
}

/// The outward normal and arm of `chart`'s regular jet `jet`, or the
/// reading of the irregular point it lies within the band of
/// ([`regular_jet`]'s).
fn normal_of_jet<T: Decide>(
    jet: &SurfaceJet<T>,
    sense: crate::FaceSense,
    reach: Lever<T>,
    band: Band,
) -> Result<(OutwardNormal<T>, Lever<T>), CreaseReading> {
    if let Some(reading) = near_as(
        SideRead::Regular,
        irregular_reach(jet, reach.length()),
        band,
    ) {
        return Err(reading);
    }
    Ok((
        OutwardNormal::from_chart(jet.du.cross(jet.dv).normalize(), sense),
        crate::curvature_arm::chart_jet_arm(jet, reach),
    ))
}

/// A corner's own and next bounds' unit directions, and its arm: what
/// [`chart_normal_beside`] reads whether it is convex off.
type ConvexityOf<T> = (
    (UnitVec3<T>, UnitVec3<T>),
    crate::sector_shape::CornerArm<T>,
);

/// **A spline face's outward normal at a corner `(u, v)`, on its
/// sector's side of any crease there.** Where the corner lies within the
/// band of a line the chart's normal is not continuous across
/// ([`chart_normal_at`]'s refusal), the face has a normal on each side of
/// the line, and the corner's sector, between its two bounding edges,
/// lies on one side or straddles the line. `bounds` are the two bounding
/// edges' pcurves' chart boxes, each over the stretch of its edge nearest
/// the corner ([`crate::Pcurve::chart_box`]). Each box's side of each line
/// is decided ([`side_of_line`]): where both name one side of every
/// line, and the corner is decided convex about that side's normal
/// ([`crate::sector_shape::sector_shape`] on `(own, next)` at `arm`, the
/// corner's counter-clockwise-last and -first bounds as that module
/// takes them; `corner` gives the three, or `None` where the direction of
/// either bound is not known, whose corner is then not known to be convex),
/// the jet is read on the span beside each line there
/// ([`geom::NurbsSurface::ders_beside`]). Otherwise the sector may hold
/// both sides, and it reads only if the one-sided normals on every side
/// it may hold are decided one (`SideRead::CreaseFold`, their angle
/// levered at `reach`), as on a flat chart. Each jet read is checked
/// regular ([`regular_jet`]'s reading). Off every crease it is
/// [`regular_jet`] then [`chart_normal_at`].
///
/// **A corner at a pole of the chart**, a side of it that is one point, reads
/// the one normal the surface has there (`crate::collapsed_normal`): no jet
/// has it, and every line that ends on the side meets the corner, so nothing
/// below is asked there.
///
/// # Errors
///
/// A [`CreaseReading`]: a collapsed side with no one normal; an irregular
/// point of a jet read; a side reach
/// the band does not decide (the side decision's own); two lines near
/// in one direction (a crease run and a seam, or two runs), whose spans
/// between are not read, as the first's; and a sector that may hold
/// both sides of a line whose two normals differ or are not decided
/// equal, as that line's.
pub fn chart_normal_beside<T: Decide>(
    chart: &NurbsSurface<T>,
    sense: crate::FaceSense,
    (u, v): (T, T),
    bounds: [&crate::ChartWindow<T>; 2],
    corner: Option<ConvexityOf<T>>,
    reach: Lever<T>,
    band: Band,
) -> Result<OutwardNormal<T>, CreaseReading> {
    let (u, v) = crate::chart_cover::named_in_domain(chart, (u, v), band);
    if let Some(normal) = crate::collapsed_normal::at_corner(chart, (u, v), reach, band) {
        return Ok(OutwardNormal::from_chart(normal?, sense));
    }
    let bounds = bounds.map(|b| crate::chart_cover::window_beside(chart, b, (u, v), band));
    let jet = chart.ders(u, v);
    let lines = creases_near(chart, jet.point, (u, v), band);
    // A line near in space and not in the chart is on another sheet, where no
    // side of it is the corner's: the corner is read as a foot is.
    let elsewhere = |line: &CreaseLine<T>| !line.is_beside(&jet, (u, v), band);
    let first_line = match lines.first() {
        Some(first) if !lines.iter().any(elsewhere) => first,
        _ => {
            let jet = regular_jet(chart, (u, v), reach.length(), band)?;
            return chart_normal_at(chart, sense, &jet, (u, v), reach, band).map(|(n, _)| n);
        }
    };
    if let Some(reading) = pinched(chart, jet.point, (u, v), &lines, band) {
        return Err(reading);
    }
    for dir in [ChartDir::U, ChartDir::V] {
        let mut of_dir = lines.iter().filter(|l| l.dir == dir);
        if let (Some(first), Some(_)) = (of_dir.next(), of_dir.next()) {
            return Err(first.reading);
        }
    }
    // Per direction, the sides the sector may hold: the one both bounds
    // name, or both; and the reading a fold across a straddled line
    // refuses with.
    let (mut of_u, mut of_v): (Vec<SpanBeside>, Vec<SpanBeside>) = (vec![None], vec![None]);
    let mut fold = first_line.reading;
    for line in &lines {
        let window =
            |b: &crate::ChartWindow<T>| line.dir.pick(((b.u_min, b.u_max), (b.v_min, b.v_max)));
        let sides = [
            side_of_line(chart, (u, v), line, window(&bounds[0]), band)?,
            side_of_line(chart, (u, v), line, window(&bounds[1]), band)?,
        ];
        let held = match sides {
            [Some(a), Some(b)] if a == b => vec![Some(a)],
            _ => {
                fold = line.reading;
                line.sides().to_vec()
            }
        };
        match line.dir {
            ChartDir::U => of_u = held,
            ChartDir::V => of_v = held,
        }
    }
    // Both bounds on one side of every line: the corner lies on that side
    // where it is convex there, the positive cone of its bounds
    // ([`crate::sector_shape`]'s rung 2, about that side's normal). A
    // reflex or undecided corner may sweep across a line its bounds both
    // lie beside, so it holds every side.
    if let ([bu], [bv]) = (of_u.as_slice(), of_v.as_slice()) {
        let side = normal_of_jet(
            &jet_beside(chart, (u, v), &lines, (*bu, *bv)),
            sense,
            reach,
            band,
        )?;
        let convex = corner.is_some_and(|(dirs, arm)| {
            crate::sector_shape::sector_shape(dirs, arm, side.0, false, band)
                .is_ok_and(|shape| shape.bisector.is_none())
        });
        if convex {
            return Ok(side.0);
        }
        for line in &lines {
            let both = line.sides().to_vec();
            match line.dir {
                ChartDir::U => of_u = both,
                ChartDir::V => of_v = both,
            }
        }
    }
    let (own, _) = normal_of_jet(&jet, sense, reach, band)?;
    one_normal(
        chart,
        sense,
        (u, v),
        &lines,
        (&of_u, &of_v),
        (reach, reach, fold),
        band,
    )?;
    Ok(own)
}

/// The jet of `chart` at `(u, v)` beside the lines among `lines` that
/// `(bu, bv)` names a side of, a seam's two sides each at its own end.
fn jet_beside<T: Decide>(
    chart: &NurbsSurface<T>,
    (u, v): (T, T),
    lines: &[CreaseLine<T>],
    (bu, bv): (SpanBeside, SpanBeside),
) -> SurfaceJet<T> {
    let on = |dir: ChartDir, own: T, side: SpanBeside| {
        lines
            .iter()
            .find(|l| l.dir == dir)
            .map_or(own, |l| l.parameter(own, side))
    };
    chart.ders_beside(on(ChartDir::U, u, bu), on(ChartDir::V, v, bv), (bu, bv))
}

/// **Whether `chart` has one outward normal at `(u, v)` on every side of
/// `lines` that `of_u` and `of_v` name** (module docs), and the shortest of
/// the sides' arms, folded with `reach`. Each side's jet is checked regular
/// ([`normal_of_jet`]), and the turn between every two sides is levered at
/// `turn_over`: two sides within a zero of a third can be two zeros apart,
/// and which one is read first says nothing. `chart_cover::turn_across`
/// measures the same turn, for a sum of turns along a window, and decides
/// nothing by it.
///
/// # Errors
///
/// A side's irregular point, as its reading; `fold` where two sides' normals
/// are decided apart; the decision's own escalation where the band does not
/// say.
fn one_normal<T: Decide>(
    chart: &NurbsSurface<T>,
    sense: crate::FaceSense,
    uv: (T, T),
    lines: &[CreaseLine<T>],
    (of_u, of_v): (&[SpanBeside], &[SpanBeside]),
    (reach, turn_over, fold): (Lever<T>, Lever<T>, CreaseReading),
    band: Band,
) -> Result<Lever<T>, CreaseReading> {
    let mut arm = reach;
    let mut read: Vec<OutwardNormal<T>> = Vec::with_capacity(4);
    for &bu in of_u {
        for &bv in of_v {
            let jet = jet_beside(chart, uv, lines, (bu, bv));
            let (normal, bends) = normal_of_jet(&jet, sense, reach, band)?;
            for other in &read {
                let turn = (normal.vec() - other.vec()).norm();
                match crate::dihedral::decide_magnitude_reported(
                    SideRead::CreaseFold,
                    Margin::levered(turn, turn_over),
                    band,
                ) {
                    Ok((Magnitude::Zero, _)) => {}
                    Ok((Magnitude::Positive, _)) => return Err(fold),
                    Err(diag) => return Err(Err(diag.erased())),
                }
            }
            read.push(normal);
            arm = arm.min(bends);
        }
    }
    Ok(arm)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;
    use geom_core::spline::KnotVector;

    use geom_core::test_support::fixture_lever;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The band's geometric middle: a length no row's band decides.
    fn in_band() -> f64 {
        let b = band();
        (b.zero() * b.escalate()).sqrt()
    }

    fn lane() -> Option<NurbsLane<f64>> {
        Some(NurbsLane::certified())
    }

    /// **The step to a chart place is this file's own**: `at_place` is
    /// declared once here, with no visibility and under the bound no
    /// dual meets, it is called twice (the chart point's two parameters,
    /// in [`chart_point_normal_at`]), and no other file of the crate
    /// names it. Red on a `pub` of any kind, on a looser bound, on a
    /// third call, and on a caller elsewhere.
    #[test]
    fn the_step_to_a_chart_place_is_this_files_own() {
        let own = test_utils::source::code_only(include_str!("dihedral_side.rs"));
        let body = own.split("#[cfg(test)]\n#[allow").next().unwrap();
        let declared: Vec<&str> = body.lines().filter(|l| l.contains("fn at_place")).collect();
        assert_eq!(
            declared,
            ["fn at_place<T: Real<Value = T>>(x: f64) -> T {"],
            "at_place is declared once, at column zero, with no visibility"
        );
        assert_eq!(
            body.matches("at_place(").count(),
            2,
            "a chart point's two parameters are the only places stepped"
        );
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let sources = test_utils::source::rust_sources(&src);
        assert!(
            sources
                .iter()
                .any(|path| path.ends_with("dihedral_side.rs")),
            "the crate's sources are read"
        );
        let elsewhere: Vec<std::path::PathBuf> = sources
            .into_iter()
            .filter(|path| {
                if path.ends_with("dihedral_side.rs") {
                    return false;
                }
                // A file whose text holds no `at_place` has none in its
                // code, so only the files that do are lexed.
                let raw = std::fs::read_to_string(path).unwrap();
                test_utils::source::holds(&raw, "at_place")
                    && test_utils::source::code_only(&raw)
                        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .any(|word| word == "at_place")
            })
            .collect();
        assert!(
            elsewhere.is_empty(),
            "at_place named outside dihedral_side.rs: {elsewhere:?}"
        );
    }

    /// **A chart point that is a place reads the `f64` build's normal at
    /// a dual, bit for bit.** The
    /// chart and the point carry the tangent `1e3·(0.37 − x)·(0.9 + x)`
    /// on every number `x` (not a similarity's velocity, which would move
    /// no normal); the dual build reads its value view, so its normal and
    /// arm are `f64`s (bound as such below) and are the `f64` build's.
    /// Red where the value view is not the base build's bits.
    ///
    /// **The last assertion is a premise, not a falsifier.** It reads
    /// the path main took, [`chart_point_normal`] with the chart point
    /// entered as a constant of the dual build, and shows that the
    /// normal it returns carries a non-zero tangent on this fixture: the
    /// number no reader may take for the normal's derivative, and the
    /// reason the fixture can tell the two paths apart. No change to
    /// [`chart_point_normal_at`] reddens it. `topo`'s
    /// `vtxfac_spline_rows::at_a_dual_a_pierce_of_a_spline_face_answers_as_its_base_build`
    /// reads a dual's pierce of a spline face end to end.
    #[test]
    fn a_placed_chart_normal_is_the_value_channels_at_a_dual() {
        use geom_core::Dual64;
        let Surface::Nurbs(chart) = floor_wall(1.0) else {
            panic!("the wall is a spline");
        };
        let uv = (0.25, 0.5);
        let p = chart.eval(uv.0, uv.1);
        let reach = fixture_lever(1.0);
        let at_f64 = chart_point_normal_at(
            &chart,
            crate::FaceSense::ALONG,
            uv,
            p,
            reach,
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap();
        let seeded = |x: f64| Dual64::new(x, 1e3 * (0.37 - x) * (0.9 + x));
        let dual = chart.fixture_at(seeded);
        let (normal, arm): (OutwardNormal<f64>, Lever<f64>) = chart_point_normal_at(
            &dual.value_view(),
            crate::FaceSense::ALONG,
            uv,
            p.map(seeded).map(Real::without_tangent),
            reach,
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap();
        let bits = |n: OutwardNormal<f64>, arm: Lever<f64>| {
            let v = n.vec();
            [v.x, v.y, v.z, arm.length()].map(f64::to_bits)
        };
        assert_eq!(
            bits(normal, arm),
            bits(at_f64.0, at_f64.1),
            "the dual build's reading"
        );
        let frozen = chart_point_normal(
            &dual,
            crate::FaceSense::ALONG,
            (Dual64::constant(uv.0), Dual64::constant(uv.1)),
            p.map(seeded),
            fixture_lever(Dual64::constant(1.0)),
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap()
        .0
        .vec();
        assert!(
            [frozen.x, frozen.y, frozen.z]
                .iter()
                .any(|c| c.deriv.abs() > 1.0),
            "a place held as a constant of the dual build reads a normal with a tangent: \
             {frozen:?}"
        );
    }

    /// **At a dual a side is its base's**, margin and all, whatever the
    /// tangents of the surfaces, the point, the walk and the reach: two
    /// analytic faces, a floor and a cylinder standing on it (a spline
    /// face's lane is minted at no dual). Red if a normal, an arm or the
    /// sine is read on any channel but the value.
    #[test]
    fn at_a_dual_a_side_is_its_bases() {
        use geom_core::Dual64;
        use geom_core::lift::Stated;
        let seeded = |x: f64| Dual64::new(x, 1e3 * (0.37 - x) * (0.9 + x));
        let (floor, wall) = (floor(), cylinder());
        let (floor_d, wall_d) = (
            floor.fixture_at(Stated(seeded)),
            wall.fixture_at(Stated(seeded)),
        );
        let (p, t) = (Point3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let ask = |half| {
            let along = crate::FaceSense::ALONG;
            let base = dihedral_side(
                face(&wall, along),
                face(&floor, along),
                p,
                EdgeWalk::of_half(t, half),
                fixture_lever(1.0),
                lane(),
                band(),
            );
            let dual = dihedral_side(
                SideFace {
                    surface: &wall_d,
                    sense: along,
                },
                SideFace {
                    surface: &floor_d,
                    sense: along,
                },
                p.map(seeded),
                EdgeWalk::of_half(t.map(seeded), half),
                fixture_lever(seeded(1.0)),
                None::<geom_core::NoLane>,
                band(),
            );
            (base, dual)
        };
        for half in [EdgeHalf::HePlus, EdgeHalf::HeMinus] {
            let (base, dual) = ask(half);
            assert!(base.is_ok(), "{base:?}");
            assert_eq!(base, dual);
        }
    }

    fn face(surface: &Surface<f64>, sense: crate::FaceSense) -> SideFace<'_, f64> {
        SideFace { surface, sense }
    }

    /// The door at `reach`, walking a carrier that runs along `t` by its
    /// `he_plus`.
    fn side_at(
        departing: SideFace<'_, f64>,
        against: SideFace<'_, f64>,
        p: Point3<f64>,
        t: Vec3<f64>,
        reach: f64,
    ) -> Result<FaceSide, SideEscalation> {
        let walk = EdgeWalk::of_half(t, EdgeHalf::HePlus);
        dihedral_side(
            departing,
            against,
            p,
            walk,
            fixture_lever(reach),
            lane(),
            band(),
        )
        .map(|(s, _)| s)
    }

    fn side(
        departing: SideFace<'_, f64>,
        against: SideFace<'_, f64>,
        p: Point3<f64>,
        t: Vec3<f64>,
    ) -> Result<FaceSide, SideEscalation> {
        side_at(departing, against, p, t, 1.0)
    }

    fn plane(origin: Point3<f64>, normal: Vec3<f64>, u_ref: Vec3<f64>) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(origin, normal.normalize(), u_ref),
        }
    }

    /// The plane `z = 0`, its chart normal `+z`.
    fn floor() -> Surface<f64> {
        plane(Point3::new(0.0, 0.0, 0.0), Z, X)
    }

    /// A surface linear along the edge `edge(s)`, `s ∈ [−1, 1]`, with the
    /// rows `edge(s) + profile[k]` on the knots `kv`.
    fn spline(
        edge: impl Fn(f64) -> Point3<f64>,
        kv: KnotVector,
        profile: &[Vec3<f64>],
    ) -> Surface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [-1.0, 1.0]
            .into_iter()
            .flat_map(|s| profile.iter().map(|&d| edge(s) + d).collect::<Vec<_>>())
            .collect();
        let n = 2 * profile.len();
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(ku, kv, control, vec![1.0; n]).unwrap(),
        ))
    }

    fn quadratic() -> KnotVector {
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
    }

    /// A wall rising from the edge, quadratic away from it: it leaves
    /// along `v1` and bends toward `v2 − 2·v1`.
    fn wall(edge: impl Fn(f64) -> Point3<f64>, v1: Vec3<f64>, v2: Vec3<f64>) -> Surface<f64> {
        spline(edge, quadratic(), &[Vec3::new(0.0, 0.0, 0.0), v1, v2])
    }

    /// A ruled surface along the `x` axis through the `(y, z)` profile.
    fn ruled(kv: KnotVector, profile: &[(f64, f64)]) -> Surface<f64> {
        let rows: Vec<Vec3<f64>> = profile.iter().map(|&(y, z)| Vec3::new(0.0, y, z)).collect();
        spline(|s| Point3::new(s, 0.0, 0.0), kv, &rows)
    }

    /// A wall on the floor along the `x` axis, leaving it toward `+y`
    /// with the rise `rise` per unit run and curving up past it.
    fn floor_wall(rise: f64) -> Surface<f64> {
        wall(
            |s| Point3::new(s, 0.0, 0.0),
            Vec3::new(0.0, 0.5, 0.5 * rise),
            Vec3::new(0.0, 1.0, rise + 0.5),
        )
    }

    /// The cylinder `x² + y² = 1`.
    fn cylinder() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Z, X),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    /// A spline wall on the cylinder's ruling `(1, 0, z)`, leaving it
    /// toward `+y` and out (`flare > 0`) or in.
    fn ruling_wall(flare: f64) -> Surface<f64> {
        wall(
            |s| Point3::new(1.0, 0.0, s),
            Vec3::new(0.5 * flare, 0.5, 0.0),
            Vec3::new(flare, 1.0, 0.0),
        )
    }

    /// A carrier folded along the `x` axis at the C⁰ knot `v = ½`: the
    /// half `v < ½` is `(s, −a, a)`, the half `v > ½` is `(s, a, a)`.
    fn creased() -> Surface<f64> {
        ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            &[(-1.0, 1.0), (0.0, 0.0), (1.0, 1.0)],
        )
    }

    /// The same fold with no knot crease: degree 2, a simple knot at `½`
    /// and the middle two control rows coincident, so `S_v` vanishes on
    /// the fold and `crease_runs` lists nothing.
    fn kinked() -> Surface<f64> {
        ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            &[(-1.0, 1.0), (0.0, 0.0), (0.0, 0.0), (1.0, 1.0)],
        )
    }

    const ON_EDGE: Point3<f64> = Point3::new(0.3, 0.0, 0.0);
    const ON_RULING: Point3<f64> = Point3::new(1.0, 0.0, 0.3);
    const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
    const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);

    fn is_crease(got: Result<FaceSide, SideEscalation>) -> bool {
        matches!(got, Err(SideEscalation::Crease { .. }))
    }

    /// A spline wall against a plane, rising and falling: the side is the
    /// wall's departure, and a wall of either sense, walked the way its
    /// own loop walks the edge, reads the same side.
    #[test]
    fn a_spline_wall_reads_its_side_of_a_plane() {
        let floor = floor();
        for (rise, want) in [(1.0, FaceSide::Outside), (-1.0, FaceSide::Material)] {
            let w = floor_wall(rise);
            // Sense true: the chart normal `S_u × S_v` is outward and the
            // interior `+v` lies to its left walking `+x`; sense false
            // walks `−x`.
            for (sense, t) in [(true, X), (false, -X)] {
                assert_eq!(
                    side(
                        face(&w, crate::FaceSense::of_same_sense(sense)),
                        face(&floor, crate::FaceSense::ALONG),
                        ON_EDGE,
                        t
                    ),
                    Ok(want),
                    "rise {rise}, wall sense {sense}"
                );
            }
            let flipped = match want {
                FaceSide::Outside => FaceSide::Material,
                FaceSide::Material => FaceSide::Outside,
            };
            assert_eq!(
                side(
                    face(&w, crate::FaceSense::ALONG),
                    face(&floor, crate::FaceSense::AGAINST),
                    ON_EDGE,
                    X
                ),
                Ok(flipped),
                "rise {rise}, floor sense false"
            );
        }
    }

    /// The minus half walks the carrier backward: the same face walked by
    /// the edge's other half reads the other side.
    #[test]
    fn the_minus_half_walks_the_carrier_backward() {
        let (w, floor) = (floor_wall(1.0), floor());
        let read = |half| {
            let walk = EdgeWalk::of_half(X, half);
            dihedral_side(
                face(&w, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                ON_EDGE,
                walk,
                fixture_lever(1.0),
                lane(),
                band(),
            )
            .map(|(s, _)| s)
        };
        assert_eq!(read(EdgeHalf::HePlus), Ok(FaceSide::Outside));
        assert_eq!(read(EdgeHalf::HeMinus), Ok(FaceSide::Material));
    }

    /// A plane against a spline wall: the floor strip on either bank of
    /// the edge, read against the rising wall, whose material lies on its
    /// `+y, −z` side.
    #[test]
    fn a_plane_reads_its_side_of_a_spline_wall() {
        let (floor, w) = (floor(), floor_wall(1.0));
        assert_eq!(
            side(
                face(&floor, crate::FaceSense::ALONG),
                face(&w, crate::FaceSense::ALONG),
                ON_EDGE,
                X
            ),
            Ok(FaceSide::Material),
            "the strip under the wall"
        );
        assert_eq!(
            side(
                face(&floor, crate::FaceSense::ALONG),
                face(&w, crate::FaceSense::ALONG),
                ON_EDGE,
                -X
            ),
            Ok(FaceSide::Outside),
            "the strip behind it"
        );
    }

    /// A spline wall against a cylinder across a ruling, both ways out of
    /// it, and the cylinder against the wall on both banks.
    #[test]
    fn a_spline_wall_and_a_cylinder_read_each_others_side() {
        let cyl = cylinder();
        for (flare, want) in [(1.0, FaceSide::Outside), (-1.0, FaceSide::Material)] {
            let w = ruling_wall(flare);
            assert_eq!(
                side(
                    face(&w, crate::FaceSense::ALONG),
                    face(&cyl, crate::FaceSense::ALONG),
                    ON_RULING,
                    Z
                ),
                Ok(want),
                "flare {flare}"
            );
        }
        // The outward wall's material lies on its `+x, −y` side, so the
        // cylinder's sheet leaving the ruling toward `−y` (walking `+z`
        // under its outward `+x`) enters it and the sheet toward `+y`
        // does not.
        let w = ruling_wall(1.0);
        assert_eq!(
            side(
                face(&cyl, crate::FaceSense::ALONG),
                face(&w, crate::FaceSense::ALONG),
                ON_RULING,
                Z
            ),
            Ok(FaceSide::Material),
            "the cylinder toward −y"
        );
        assert_eq!(
            side(
                face(&cyl, crate::FaceSense::ALONG),
                face(&w, crate::FaceSense::ALONG),
                ON_RULING,
                -Z
            ),
            Ok(FaceSide::Outside),
            "the cylinder toward +y"
        );
    }

    /// A wall leaving the floor tangent to it has no first-order side,
    /// and one leaving at an angle the band cannot tell from tangent
    /// escalates: neither guesses.
    #[test]
    fn a_tangent_or_in_band_departure_escalates() {
        let floor = floor();
        assert!(
            matches!(
                side(
                    face(&floor_wall(0.0), crate::FaceSense::ALONG),
                    face(&floor, crate::FaceSense::ALONG),
                    ON_EDGE,
                    X
                ),
                Err(SideEscalation::Tangent(_))
            ),
            "a tangent wall"
        );
        // The wall's sine is about its rise and its curvature radius one
        // (`S_v ≈ ŷ`, `S_vv = ẑ` at the edge), so the margin metered over
        // the unit reach is about the rise: placed inside the band.
        let rise = in_band();
        match side(
            face(&floor_wall(rise), crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::ALONG),
            ON_EDGE,
            X,
        ) {
            Err(SideEscalation::Lever(e)) => {
                assert_eq!(e.rung(), crate::LeverRung::Reading, "the reading escalates");
            }
            other => panic!("an in-band rise {rise} read {other:?}"),
        }
    }

    /// The arm folds the wall's curvature: past its radius of curvature
    /// the faces' reach meters nothing, so a rise in band over that radius
    /// escalates however far the faces run.
    #[test]
    fn the_arm_is_the_walls_radius_of_curvature_past_its_reach() {
        // The wall bends at `κ ≈ 1`, so its arm is one: a rise in band
        // there, over a reach whose own arm would carry it ten times past
        // the band.
        let rise = in_band();
        let reach = 10.0 * band().escalate() / rise;
        let near = floor_wall(rise);
        match side_at(
            face(&near, crate::FaceSense::ALONG),
            face(&floor(), crate::FaceSense::ALONG),
            ON_EDGE,
            X,
            reach,
        ) {
            Err(SideEscalation::Lever(e)) => {
                assert_eq!(e.rung(), crate::LeverRung::Reading, "the reading escalates");
            }
            other => panic!("rise {rise} over reach {reach} read {other:?}"),
        }
    }

    /// A point whose foot on the spline carrier lies in the band is a size
    /// the tolerance cannot place on it: escalated, not read.
    #[test]
    fn a_foot_in_band_escalates() {
        // Beside the wall's rim, off its chart: the foot is the rim point
        // and its distance is the offset.
        let off = Point3::new(0.3, -in_band(), 0.0);
        assert!(
            matches!(
                side(
                    face(&floor_wall(1.0), crate::FaceSense::ALONG),
                    face(&floor(), crate::FaceSense::ALONG),
                    off,
                    X
                ),
                Err(SideEscalation::FootUndecided {
                    role: SideRole::Departing,
                    ..
                })
            ),
            "an in-band foot"
        );
    }

    /// A point off the spline carrier is no point of its edge: refused,
    /// not read at its foot.
    #[test]
    fn a_point_off_the_spline_face_is_refused() {
        let off = Point3::new(0.3, -0.2, 0.0);
        assert!(
            matches!(
                side(
                    face(&floor_wall(1.0), crate::FaceSense::ALONG),
                    face(&floor(), crate::FaceSense::ALONG),
                    off,
                    X
                ),
                Err(SideEscalation::OffFace {
                    role: SideRole::Departing,
                    ..
                })
            ),
            "the wall's foot is 0.2 m away"
        );
    }

    /// A scalar with no certified NURBS lane reads no spline face, and
    /// names which face it could not read; an analytic pair needs no lane.
    #[test]
    fn a_spline_face_without_a_lane_refuses_typed() {
        let (w, floor) = (floor_wall(-1.0), floor());
        let walk = EdgeWalk::of_half(X, EdgeHalf::HePlus);
        assert_eq!(
            dihedral_side(
                face(&floor, crate::FaceSense::ALONG),
                face(&w, crate::FaceSense::ALONG),
                ON_EDGE,
                walk,
                fixture_lever(1.0),
                None::<geom_core::NoLane>,
                band()
            ),
            Err(SideEscalation::NoLane(SideRole::Against))
        );
        let tilted = plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, -1.0, 1.0), X);
        assert_eq!(
            dihedral_side(
                face(&tilted, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                ON_EDGE,
                walk,
                fixture_lever(1.0),
                None::<geom_core::NoLane>,
                band()
            )
            .map(|(s, _)| s),
            Ok(FaceSide::Outside),
            "the plane the rising wall leaves along"
        );
    }

    /// Each half of the creased carrier, as a face whose rim is the
    /// crease, has a normal of its own there that the chart's jet cannot
    /// tell from the other half's: the side escalates, on either walk.
    #[test]
    fn each_half_of_a_creased_carrier_escalates_on_the_crease() {
        let (c, floor) = (creased(), floor());
        for (half, walk) in [("lower", -X), ("upper", X)] {
            let got = side(
                face(&c, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                ON_EDGE,
                walk,
            );
            assert!(
                matches!(
                    got,
                    Err(SideEscalation::Crease {
                        role: SideRole::Departing,
                        ..
                    })
                ),
                "the {half} half read {got:?}"
            );
        }
    }

    /// Past the band from the crease, a creased carrier reads the span
    /// the foot lies in: the lower half against the plane `x = 0.3`
    /// across its line there.
    #[test]
    fn a_creased_carrier_reads_its_side_off_the_crease() {
        let c = creased();
        let cut = plane(Point3::new(0.3, 0.0, 0.0), X, Vec3::new(0.0, 1.0, 0.0));
        let p = Point3::new(0.3, -0.5, 0.5);
        // The lower half's outward normal is ∝ (0, 1, 1), so walking
        // (0, −1, 1) its interior lies toward +x.
        let t = Vec3::new(0.0, -1.0, 1.0);
        let read = |t| {
            side(
                face(&c, crate::FaceSense::ALONG),
                face(&cut, crate::FaceSense::ALONG),
                p,
                t,
            )
        };
        assert_eq!(read(t), Ok(FaceSide::Outside), "toward +x");
        assert_eq!(read(-t), Ok(FaceSide::Material), "toward −x");
    }

    /// A C⁰ fold need not be a knot crease: coincident control rows fold
    /// the chart where `S_v` vanishes, and a foot within the band of it
    /// escalates as the knot crease's does.
    #[test]
    fn a_kink_from_coincident_control_rows_escalates_like_a_knot_crease() {
        let floor = floor();
        // On the upper half, a tenth of the band from the fold: within
        // the band of the lower face too, so a point of its rim edge.
        let a = band().zero() / 10.0;
        let p = Point3::new(0.3, a, a);
        let knot = side(
            face(&creased(), crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::ALONG),
            p,
            -X,
        );
        let kink = side(
            face(&kinked(), crate::FaceSense::ALONG),
            face(&floor, crate::FaceSense::ALONG),
            p,
            -X,
        );
        assert!(is_crease(knot), "the knot-run fold read {knot:?}");
        assert!(is_crease(kink), "the coincident-row fold read {kink:?}");
    }

    /// A point on a kinked chart near its fold, where Newton takes the
    /// zero-speed fold for a foot, is read at itself and not as off the
    /// chart: a sheet rising from the floor past the fold has its side, and
    /// a point within the band of the fold is the crease's.
    #[test]
    fn a_point_on_a_kinked_chart_is_not_refused_off_it() {
        let read = |rise: f64| {
            side(
                face(&kinked(), crate::FaceSense::ALONG),
                face(&floor(), crate::FaceSense::ALONG),
                Point3::new(0.3, rise, rise),
                X,
            )
        };
        let got = read(1e-3);
        assert_eq!(got.ok(), Some(FaceSide::Outside), "on the rising sheet");
        let got = read(0.1 * band().zero());
        assert!(is_crease(got), "a point on the fold read {got:?}");
    }

    /// Beside the kink, the regularity reach reads the distance to it:
    /// `S_v` is affine across the gap on the kinked chart's span, so the
    /// reading is exact up to the factor `‖S_vv‖δ²` bears to the arc
    /// `‖S_vv‖δ²/2`.
    #[test]
    fn the_regularity_reach_is_the_distance_to_the_kink() {
        let k = kinked();
        let chart = k.spline_chart().unwrap();
        for dv in [1e-3, 1e-5] {
            let jet = chart.ders(0.65, 0.5 + dv);
            let arc = (jet.point - chart.ders(0.65, 0.5).point).norm();
            let got = irregular_reach(&jet, 1.0);
            assert!(
                (got / (2.0 * arc) - 1.0).abs() < 1e-6,
                "at δ = {dv}: read {got}, the arc is {arc}"
            );
        }
    }

    /// A chart closed in `v` with a C⁰ seam: its two ends meet along the
    /// edge with opposite normals, so a foot on the seam escalates.
    #[test]
    fn a_closed_charts_seam_escalates() {
        let fin = ruled(quadratic(), &[(0.0, 0.0), (1.0, 1.0), (0.0, 0.0)]);
        let got = side(
            face(&fin, crate::FaceSense::ALONG),
            face(&floor(), crate::FaceSense::ALONG),
            ON_EDGE,
            X,
        );
        assert!(is_crease(got), "the seam read {got:?}");
    }

    /// The loop `(0,0) → … → (0,0)` in `(y, z)` that leaves the seam along
    /// `leaves` and comes back to it along `arrives`, each the control leg
    /// there, ruled along `x`: closed in `v`, simple knots only.
    fn looped(leaves: (f64, f64), arrives: (f64, f64)) -> Surface<f64> {
        ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap(),
            &[
                (0.0, 0.0),
                leaves,
                (1.0, 1.0),
                (-1.0, 1.0),
                (-arrives.0, -arrives.1),
                (0.0, 0.0),
            ],
        )
    }

    /// [`regular_jet`] then [`chart_normal_at`] at `(u, v)`, over `reach`.
    fn read_at<T: Decide>(
        chart: &NurbsSurface<T>,
        uv: (T, T),
        reach: T,
    ) -> Result<(OutwardNormal<T>, Lever<T>), CreaseReading> {
        let jet = regular_jet(chart, uv, reach, band())?;
        let along = crate::FaceSense::ALONG;
        chart_normal_at(chart, along, &jet, uv, fixture_lever(reach), band())
    }

    /// **A tangent-continuous seam has one normal, and a foot on it reads
    /// its side**: the loop leaves the seam and comes back to it along
    /// `+y`, its chart normal `+z` there, so walked along `+x` it departs
    /// along `+y`, outside the plane whose outward normal is `(0, 1, 1)`.
    /// The same face of the other sense, walked the other way, departs the
    /// same way.
    #[test]
    fn a_smooth_seam_reads_its_one_side() {
        let wall = looped((1.0, 0.0), (1.0, 0.0));
        let cut = plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 1.0), X);
        let cut = || face(&cut, crate::FaceSense::ALONG);
        for (sense, walk) in [
            (crate::FaceSense::ALONG, X),
            (crate::FaceSense::AGAINST, -X),
        ] {
            let got = side(face(&wall, sense), cut(), ON_EDGE, walk);
            assert_eq!(got, Ok(FaceSide::Outside), "{sense:?}");
        }
    }

    /// **A seam reads by its angle over the reach**: up a ladder of angles
    /// the loop comes back to the seam at, it reads while the turn is
    /// decided none, refuses with the turn's own margin while the band
    /// does not say, and refuses as the crease past it, to the right angle
    /// and to the loop folded back on itself, whose two normals are
    /// opposite in one tangent plane. Either end of the chart answers
    /// alike, and a reach `k` times as long takes an angle `k` times less.
    #[test]
    fn a_seam_reads_only_where_its_two_normals_are_decided_one() {
        let b = band();
        let gap = 0.5 * (b.zero() + b.escalate());
        for reach in [1.0, 8.0] {
            for (turn, want) in [
                (0.0, "reads"),
                (0.5 * b.zero(), "reads"),
                (gap, "undecided"),
                (2.0 * b.escalate(), "crease"),
                (0.2, "crease"),
                (reach * core::f64::consts::FRAC_PI_2, "crease"),
                (reach * core::f64::consts::PI, "crease"),
            ] {
                let (sin, cos) = (turn / reach).sin_cos();
                let wall = looped((1.0, 0.0), (cos, sin));
                let chart = wall.spline_chart().unwrap();
                for v in [0.0, 1.0] {
                    let got = read_at(chart, (0.65, v), reach);
                    let says = match &got {
                        Ok((n, _)) => {
                            assert!((n.vec() - Z).norm() < 1e-5, "{turn:e} at {v}: {n:?}");
                            "reads"
                        }
                        Err(Err(diag)) => {
                            assert_eq!(diag.predicate, SideRead::CreaseFold.erased());
                            "undecided"
                        }
                        Err(Ok(_)) => "crease",
                    };
                    assert_eq!(says, want, "turn {turn:e} over {reach} at {v}: {got:?}");
                }
            }
        }
    }

    /// **A foot in the band of a seam reads as the seam does, on either
    /// side**, and refuses where that is creased; one off the band reads
    /// whatever the seam is.
    #[test]
    fn a_foot_beside_a_seam_reads_as_on_it() {
        for (arrives, smooth) in [((1.0, 0.0), true), ((0.0, 1.0), false)] {
            let wall = looped((1.0, 0.0), arrives);
            let chart = wall.spline_chart().unwrap();
            // The seam is reached at the speed `8`, on either side.
            for (off, near) in [
                (0.5 * band().zero(), true),
                (in_band(), true),
                (4.0 * band().escalate(), false),
            ] {
                for v in [off / 8.0, 1.0 - off / 8.0] {
                    let got = read_at(chart, (0.65, v), 1.0);
                    assert_eq!(got.is_ok(), smooth || !near, "{arrives:?} at {v}: {got:?}");
                }
            }
        }
    }

    /// **A foot on the seam's point in space and another sheet of the chart
    /// reads its own sheet**: a figure of eight leaves its seam at the
    /// origin along `+y` and passes the origin again at mid-chart along
    /// `-z`, square to it. The seam is smooth, and at mid-chart the normal
    /// is that pass's, not the seam's.
    ///
    /// *Breaks if* the normal handed back is a side of the seam's.
    #[test]
    fn a_foot_on_another_sheet_at_the_seam_reads_its_own_normal() {
        let eight = figure_of_eight([(2.0, 2.0), (0.0, 1.0), (0.0, -1.0), (-2.0, -2.0)]);
        let chart = eight.spline_chart().unwrap();
        let y = Vec3::new(0.0, 1.0, 0.0);
        for (v, want) in [(0.0, Z), (0.5, y), (1.0, Z)] {
            let at = chart.eval(0.65, v);
            assert!(at.y.abs() < 1e-15 && at.z.abs() < 1e-15, "{v}: {at:?}");
            let (n, _) = read_at(chart, (0.65, v), 1.0).unwrap();
            assert!((n.vec() - want).norm() < 1e-12, "{v}: {n:?}");
        }
    }

    /// **A corner on another sheet at the seam reads its own normal too**,
    /// at mid-chart of the same figure of eight and of one whose second pass
    /// leans up at 45° to the seam's: its boxes astride the corner's
    /// parameter, or to one side of it and reaching the chart's own end, which
    /// touches the seam's parameter without the corner being on it. A corner
    /// at the chart's end reads the seam's.
    ///
    /// *Breaks if* a line's side is read for a corner near it in space alone:
    /// the leaning corner is convex about the seam's normal too, and reads it.
    #[test]
    fn a_corner_on_another_sheet_at_the_seam_reads_its_own_normal() {
        for (pass, own) in [
            (
                [(2.0, 2.0), (0.0, 1.0), (0.0, -1.0), (-2.0, -2.0)],
                Vec3::new(0.0, 1.0, 0.0),
            ),
            (
                [(2.0, -2.0), (-1.0, -1.0), (1.0, 1.0), (-2.0, 2.0)],
                unit(0.0, -1.0, 1.0),
            ),
        ] {
            let eight = figure_of_eight(pass);
            for (v, v_box, want) in [
                (0.5, (0.3, 0.7), own),
                (0.5, (0.5, 0.7), own),
                (0.5, (0.0, 0.5), own),
                (0.5, (0.5, 1.0), own),
                (0.0, (0.0, 0.05), Z),
                (1.0, (0.95, 1.0), Z),
            ] {
                // The corner's chords, near it, where they leave as the boxes do.
                let near = ((0.6, 0.7), (v_box.0.max(v - 0.05), v_box.1.min(v + 0.05)));
                let bound = ((0.6, 0.7), v_box);
                let chords = convex_in(&eight, (0.65, v), near);
                let got = beside_with(&eight, (0.65, v), [bound; 2], chords).unwrap();
                assert!((got - want).norm() < 1e-12, "{v} into {v_box:?}: {got:?}");
            }
        }
    }

    /// A chart closed in `v` whose loop is a figure of eight: smooth at its
    /// seam, along `+y` through the origin, and through the origin again at
    /// `v = ½`, half way between the middle two of `pass`.
    fn figure_of_eight(pass: [(f64, f64); 4]) -> Surface<f64> {
        let interior = (1..8).map(|k| f64::from(k) / 8.0);
        let knots = [0.0; 3].into_iter().chain(interior).chain([1.0; 3]);
        ruled(
            KnotVector::clamped(knots.collect(), 2).unwrap(),
            &[
                (0.0, 0.0),
                (1.0, 0.0),
                (2.0, 0.0),
                pass[0],
                pass[1],
                pass[2],
                pass[3],
                (-2.0, 0.0),
                (-1.0, 0.0),
                (0.0, 0.0),
            ],
        )
    }

    /// **The two sides may part in speed and in curvature**: a loop slower
    /// by ten at one end than the other, either end, and bending tighter
    /// there, reads its normal, and at both ends the arm of the side that
    /// bends more.
    #[test]
    fn a_seam_of_unequal_speeds_reads_the_shorter_arm() {
        let reach = 100.0;
        for (leaves, arrives) in [(0.1, 1.0), (1.0, 0.1)] {
            let wall = looped((leaves, 0.0), (arrives, 0.0));
            let chart = wall.spline_chart().unwrap();
            let [first, last] = [0.0, 1.0].map(|v| {
                let jet = chart.ders(0.65, v);
                crate::curvature_arm::chart_jet_arm(&jet, fixture_lever(reach)).length()
            });
            let (short, long) = (first.min(last), first.max(last));
            assert!(10.0 * short < long && long < reach, "{first} and {last}");
            for v in [0.0, 1.0] {
                let (n, arm) = read_at(chart, (0.65, v), reach).unwrap();
                assert!((n.vec() - Z).norm() < 1e-12, "{n:?}");
                assert_eq!(arm.length(), short, "{leaves} to {arrives}, at {v}");
            }
        }
    }

    /// **Where a chart closes both ways, all four spans at its corner are
    /// read.** On flat nets `P_ij = a_i + b_j` the corner's tangents are
    /// `a`'s and `b`'s legs. In the second each seam alone has one normal at
    /// the corner's first end, and the span at both last ends is turned
    /// over: `(1, 3) × (3, 1)` points down.
    #[test]
    fn a_corner_of_two_seams_reads_all_four_spans() {
        let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let net = |a: [(f64, f64); 2], b: [(f64, f64); 2]| {
            let legs =
                |[out, back]: [(f64, f64); 2]| [(0.0, 0.0), out, (-back.0, -back.1), (0.0, 0.0)];
            let control = legs(a)
                .iter()
                .flat_map(|p| legs(b).map(|q| Point3::new(p.0 + q.0, p.1 + q.1, 0.0)))
                .collect();
            NurbsSurface::new(knots(), knots(), control, vec![1.0; 16]).unwrap()
        };
        let (x, y) = ((1.0, 0.0), (0.0, 1.0));
        let smooth = net([x, (2.0, 0.0)], [y, y]);
        let turned = net([x, (1.0, 3.0)], [y, (3.0, 1.0)]);
        for uv in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)] {
            let (n, _) = read_at(&smooth, uv, 1.0).unwrap();
            assert!((n.vec() - Z).norm() < 1e-12, "{uv:?}: {n:?}");
            let got = read_at(&turned, uv, 1.0);
            assert!(matches!(got, Err(Ok(_))), "{uv:?}: {got:?}");
        }
    }

    /// **A seam that ends in a pole reads as the rest of the chart does
    /// there**: down the ruling of a cone's chart to its apex, the seam
    /// refuses within the band of the apex, as a ruling off it does, and
    /// past it reads the normal square to that ruling.
    #[test]
    fn a_seam_ending_in_a_pole_reads_as_a_ruling_off_it() {
        let ring = [
            (0.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (0.0, -1.0),
        ];
        let kv =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap();
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [1.0, 0.0]
            .iter()
            .flat_map(|&r| ring.map(|(x, y)| Point3::new(r * x, r * y, 1.0 - r)))
            .collect();
        let cone = NurbsSurface::new(ku, kv, control, vec![1.0; 12]).unwrap();
        let b = band();
        for (from_apex, reads) in [
            (0.0, false),
            (0.3 * b.zero(), false),
            (100.0 * b.escalate(), true),
            (0.5, true),
        ] {
            // The rulings at `y = -1`, on the seam, and at `y = 1` opposite.
            for (v, y) in [(0.0, 1.0), (1.0, 1.0), (0.5, -1.0)] {
                let got = read_at(&cone, (1.0 - from_apex, v), 1.0);
                assert_eq!(got.is_ok(), reads, "{from_apex:e} at {v}: {got:?}");
                if let Ok((n, _)) = got {
                    let off = (n.vec() - unit(0.0, y, -1.0)).norm();
                    assert!(off < 1e-6, "{from_apex:e} at {v}: {n:?}");
                }
            }
        }
    }

    /// **A pinch is no seam**: a strip whose rulings shrink to a point at
    /// `u = ½`, both its edges through it. Its two ends in `v` meet there
    /// though it does not close, and a hair beside the pinch the regularity
    /// reach divides rounding by rounding and reads clear of it. Refused from
    /// either edge and between them, by a foot and by a corner; off the pinch
    /// the strip reads.
    ///
    /// *Breaks if* two ends near a point are a seam wherever they are: their
    /// jets agree, and the pinch answers a normal.
    #[test]
    fn a_pinch_is_not_read_as_a_smooth_seam() {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(0.0, 1.0), (0.5, -0.5), (1.0, 1.0)]
            .iter()
            .flat_map(|&(x, down)| [Point3::new(x, 0.0, 1.0 - down), Point3::new(x, 0.0, 1.0)])
            .collect();
        let weights = vec![1.0, 1.0, 2.0, 2.0, 1.0, 1.0];
        let strip = NurbsSurface::new(ku, kv, control, weights).unwrap();
        let beside_it = 0.499_999_999_999_288_7;
        assert!(regular_jet(&strip, (beside_it, 1.0), 1.0, band()).is_ok());
        let surface = Surface::Nurbs(std::sync::Arc::new(strip.clone()));
        for v in [0.0, 0.5, 1.0] {
            let foot = read_at(&strip, (beside_it, v), 1.0);
            assert!(foot.is_err(), "a foot at {v}: {foot:?}");
            let bound = ((0.4, 0.5), (0.0, 1.0));
            let corner = beside(&surface, (beside_it, v), bound);
            assert!(corner.is_err(), "a corner at {v}: {corner:?}");
            assert!(read_at(&strip, (0.4, v), 1.0).is_ok(), "off it at {v}");
        }
    }

    /// **A seam reached at no speed on one side refuses at both ends**: the
    /// loop comes back with its last two control points together, so its
    /// last end has no normal, though its first end is regular.
    #[test]
    fn a_seam_with_one_irregular_side_refuses() {
        let wall = looped((1.0, 0.0), (0.0, 0.0));
        let chart = wall.spline_chart().unwrap();
        assert!(regular_jet(chart, (0.65, 0.0), 1.0, band()).is_ok());
        for v in [0.0, 1.0] {
            let got = read_at(chart, (0.65, v), 1.0);
            let Err(Err(diag)) = got else {
                panic!("{v}: {got:?}");
            };
            assert_eq!(diag.predicate, SideRead::Regular.erased(), "{v}");
        }
    }

    /// The seam reads alike at every scalar, to the normal: at `Interval`,
    /// at `Sym`, and at a dual whose parameters carry a tangent, where the
    /// two normals' difference is exactly zero.
    #[test]
    fn a_seam_reads_alike_at_every_scalar() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Dual64, Interval, Sym};
        fn normal<T: Decide>(
            chart: &NurbsSurface<f64>,
            lift: impl Fn(f64) -> T + Copy,
            v: f64,
        ) -> Result<Vec3<T>, CreaseReading> {
            let at = (lift(0.65), lift(v));
            read_at(&chart.fixture_at(lift), at, lift(1.0)).map(|(n, _)| n.vec())
        }
        for (arrives, reads) in [((1.0, 0.0), true), ((0.8, 0.6), false)] {
            let wall = looped((1.0, 0.0), arrives);
            let chart = wall.spline_chart().unwrap();
            for v in [0.0, 1.0] {
                let boxed = normal(chart, |x| Interval::from_bounds(x, x), v);
                let sym = normal(chart, Sym::<f64>::from_f64, v);
                let dual = normal(chart, |x| Dual64::new(x, 1.0), v);
                if !reads {
                    assert!(matches!(boxed, Err(Ok(_))), "{v}: {boxed:?}");
                    assert!(matches!(sym, Err(Ok(_))), "{v}: {sym:?}");
                    assert!(matches!(dual, Err(Ok(_))), "{v}: {dual:?}");
                    continue;
                }
                let (boxed, sym, dual) = (boxed.unwrap(), sym.unwrap(), dual.unwrap());
                for (x, want) in [(boxed.x, 0.0), (boxed.y, 0.0), (boxed.z, 1.0)] {
                    let (lo, hi) = (x.lo(), x.hi());
                    assert!(
                        lo <= want && want <= hi && hi - lo < 1e-12,
                        "{v}: {boxed:?}"
                    );
                }
                let read = Vec3::new(sym.x.value(), sym.y.value(), sym.z.value());
                assert!((read - Z).norm() < 1e-12, "{v}: {sym:?}");
                let read = Vec3::new(dual.x.value, dual.y.value, dual.z.value);
                assert!((read - Z).norm() < 1e-12, "{v}: {dual:?}");
            }
        }
    }

    /// **Every two of a corner's four normals are compared**: on a chart
    /// closed both ways each seam turns the normal by 0.95 of a zero, the
    /// two square to each other or nearly along one line, so the first and
    /// each other read one, and the two farthest apart stand 1.89 zeros
    /// apart. The corner refuses whichever of the four is read first, with
    /// either direction walked backwards.
    #[test]
    fn a_corner_of_two_seams_compares_every_two_normals() {
        let b = band();
        let turn = 0.95 * b.zero();
        let kn = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        // `a` and `b` nearly along one line, so that tilting either one's
        // returning leg turns the normal about nearly that line.
        let (sin, cos) = 0.2_f64.sin_cos();
        let (a, c) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(cos, sin, 0.0));
        let up = Vec3::new(0.0, 0.0, turn * sin);
        let o = Vec3::new(0.0, 0.0, 0.0);
        let net = |ga: [Vec3<f64>; 4], gb: [Vec3<f64>; 4]| {
            let control = ga
                .iter()
                .flat_map(|&p| gb.map(|q| Point3::new(0.0, 0.0, 0.0) + p + q))
                .collect();
            NurbsSurface::new(kn(), kn(), control, vec![1.0; 16]).unwrap()
        };
        let back = |[p, q, r, s]: [Vec3<f64>; 4]| [s, r, q, p];
        // One leg tilted: one turn, inside the zero.
        let one = net([o, a, -(a + up), o], [o, c, -c, o]);
        for sign in [1.0, -1.0] {
            let (ga, gb) = ([o, a, -(a + up), o], [o, c, -(c + up * sign), o]);
            for (order, chart) in [
                ("as built", net(ga, gb)),
                ("u back", net(back(ga), gb)),
                ("v back", net(ga, back(gb))),
                ("both back", net(back(ga), back(gb))),
            ] {
                let corners = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
                let normals = corners.map(|(u, v)| {
                    let jet = chart.ders(u, v);
                    jet.du.cross(jet.dv).normalize()
                });
                let apart = |i: usize, j: usize| (normals[i] - normals[j]).norm() / b.zero();
                let widest = (0..4)
                    .flat_map(|i| (0..i).map(move |j| (i, j)))
                    .map(|(i, j)| apart(i, j))
                    .fold(0.0, f64::max);
                assert!((1.8..1.95).contains(&widest), "{sign} {order}: {widest}");
                for uv in corners {
                    assert!(read_at(&one, uv, 1.0).is_ok(), "one turn at {uv:?}");
                    let got = read_at(&chart, uv, 1.0);
                    assert!(got.is_err(), "{sign} {order} at {uv:?}: {got:?}");
                }
            }
        }
    }

    /// A chart box `[u0, u1] × [v0, v1]`.
    fn window(((u0, u1), (v0, v1)): ((f64, f64), (f64, f64))) -> crate::ChartWindow<f64> {
        crate::ChartWindow {
            u_min: u0,
            u_max: u1,
            v_min: v0,
            v_max: v1,
        }
    }

    /// [`chart_normal_beside`] on `surface`'s chart at `(u, v)`, a corner
    /// whose two bounding edges leave into the boxes `bounds` along the
    /// chords `(own, next)`, read to a unit vector.
    fn beside_with(
        surface: &Surface<f64>,
        (u, v): (f64, f64),
        bounds: [((f64, f64), (f64, f64)); 2],
        chords: (Vec3<f64>, Vec3<f64>),
    ) -> Result<Vec3<f64>, CreaseReading> {
        beside_known(surface, (u, v), bounds, Some(chords))
    }

    /// [`beside_with`], the chords known or not.
    fn beside_known(
        surface: &Surface<f64>,
        (u, v): (f64, f64),
        bounds: [((f64, f64), (f64, f64)); 2],
        chords: Option<(Vec3<f64>, Vec3<f64>)>,
    ) -> Result<Vec3<f64>, CreaseReading> {
        let chart = surface.spline_chart().unwrap();
        let at = chart.ders(u, v).point;
        let [a, b] = bounds.map(window);
        let net = geom::cover::Cover::net(chart.control().to_vec());
        let reach = crate::ExtentBall::of_cover_from(net.as_ref(), at).lever();
        let bound = |c: Vec3<f64>| (UnitVec3::chord(c).0, crate::EdgeReach::of_chord(at, at + c));
        let corner = chords.map(|(own, next)| {
            let ((own, ro), (next, rn)) = (bound(own), bound(next));
            ((own, next), crate::sector_shape::CornerArm::of(ro, rn))
        });
        chart_normal_beside(
            chart,
            crate::FaceSense::ALONG,
            (u, v),
            [&a, &b],
            corner,
            reach,
            band(),
        )
        .map(OutwardNormal::vec)
    }

    /// A convex corner's chords inside the box `bound`: from the chart
    /// point at `(u, v)` to the box's two corners farthest from it, the
    /// pair ordered counter-clockwise about the chart's normal at the
    /// box's middle.
    fn convex_in(
        surface: &Surface<f64>,
        (u, v): (f64, f64),
        ((u0, u1), (v0, v1)): ((f64, f64), (f64, f64)),
    ) -> (Vec3<f64>, Vec3<f64>) {
        let chart = surface.spline_chart().unwrap();
        let far = |lo: f64, hi: f64, at: f64| {
            if (hi - at).abs() >= (at - lo).abs() {
                hi
            } else {
                lo
            }
        };
        let at = chart.ders(u, v).point;
        let (fu, fv) = (far(u0, u1, u), far(v0, v1, v));
        let (a, b) = if (u1 - u0) >= (v1 - v0) {
            (chart.ders(u0, fv).point - at, chart.ders(u1, fv).point - at)
        } else {
            (chart.ders(fu, v0).point - at, chart.ders(fu, v1).point - at)
        };
        let mid = chart.ders(0.5 * (u0 + u1), 0.5 * (v0 + v1));
        let n = mid.du.cross(mid.dv);
        if b.cross(a).dot(n) > 0.0 {
            (a, b)
        } else {
            (b, a)
        }
    }

    /// [`beside_with`] for a convex corner with one bounding edge into
    /// each of `bounds`, its chords [`convex_in`] the first box.
    fn beside2(
        surface: &Surface<f64>,
        (u, v): (f64, f64),
        bounds: [((f64, f64), (f64, f64)); 2],
    ) -> Result<Vec3<f64>, CreaseReading> {
        beside_with(
            surface,
            (u, v),
            bounds,
            convex_in(surface, (u, v), bounds[0]),
        )
    }

    /// [`beside2`] for a convex corner both of whose bounding edges
    /// leave into the box `bound`.
    fn beside(
        surface: &Surface<f64>,
        (u, v): (f64, f64),
        bound: ((f64, f64), (f64, f64)),
    ) -> Result<Vec3<f64>, CreaseReading> {
        beside2(surface, (u, v), [bound, bound])
    }

    fn unit(x: f64, y: f64, z: f64) -> Vec3<f64> {
        Vec3::new(x, y, z).normalize()
    }

    /// **Each side of a fold reads its own normal.** On the creased
    /// carrier at `(0.3, 0, 0)`, on the crease `v = ½`, a box leaving
    /// below the crease reads the lower half's normal `∝ (0, 1, 1)`, one
    /// leaving above it the upper half's `∝ (0, −1, 1)`, and a box off
    /// the crease in `u` changes nothing (no line of `u` is near).
    #[test]
    fn each_side_of_a_fold_reads_its_own_normal() {
        let c = creased();
        let at = (0.65, 0.5);
        for ((v0, v1), want, side) in [
            ((0.3, 0.5), unit(0.0, 1.0, 1.0), "below"),
            ((0.5, 0.7), unit(0.0, -1.0, 1.0), "above"),
        ] {
            let got =
                beside(&c, at, ((0.6, 0.7), (v0, v1))).unwrap_or_else(|e| panic!("{side}: {e:?}"));
            assert!((got - want).norm() < 1e-12, "{side}: {got:?}");
        }
    }

    /// **A box along the crease, or astride it, refuses in band**: neither
    /// side, or both, is named, so the line's own reading comes back.
    #[test]
    fn a_box_along_or_astride_the_crease_refuses() {
        let c = creased();
        for (box_v, what) in [((0.5, 0.5), "along"), ((0.3, 0.7), "astride")] {
            let got = beside(&c, (0.65, 0.5), ((0.6, 0.7), box_v));
            assert!(got.is_err(), "{what}: {got:?}");
        }
        // Within the band of the crease on the far side still names none.
        let a = band().zero() / 10.0;
        let got = beside(&c, (0.65, 0.5), ((0.6, 0.7), (0.5 - a, 0.5 + a)));
        assert!(got.is_err(), "in band: {got:?}");
    }

    /// **An irregular side refuses**: the fold's upper span has coincident
    /// control rows, so `S_v` vanishes on it, and a box leaving into it
    /// reads no side of the crease there, while the lower side reads; and
    /// a side decided whose one-sided jet is irregular reads no normal.
    #[test]
    fn an_irregular_side_refuses_and_the_regular_one_reads() {
        let c = ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            &[(-1.0, 1.0), (0.0, 0.0), (0.0, 0.0)],
        );
        let at = (0.65, 0.5);
        let upper = beside(&c, at, ((0.6, 0.7), (0.5, 0.7)));
        assert!(upper.is_err(), "the degenerate side read {upper:?}");
        let lower = beside(&c, at, ((0.6, 0.7), (0.3, 0.5))).unwrap();
        assert!((lower - unit(0.0, 1.0, 1.0)).norm() < 1e-12, "{lower:?}");
        // A named side whose span is irregular: above the crease `S_v`
        // runs along the edge, parallel to `S_u`, so the side is decided
        // (its speed across the line is not zero) and its normal is not.
        let along = spline(
            |s| Point3::new(s, 0.0, 0.0),
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            &[
                Vec3::new(0.0, -1.0, 1.0),
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ],
        );
        let upper = beside(&along, at, ((0.6, 0.7), (0.5, 0.7)));
        assert!(upper.is_err(), "the side along the edge read {upper:?}");
        let lower = beside(&along, at, ((0.6, 0.7), (0.3, 0.5))).unwrap();
        assert!((lower - unit(0.0, 1.0, 1.0)).norm() < 1e-12, "{lower:?}");
    }

    /// **A closed chart's seam reads the end the box touches**: the
    /// two-span fin's first span leaves the edge along `(0, 1, 1)` and its
    /// last arrives back along `(0, 1, −1)`, so the two ends read the
    /// normals `∝ (0, −1, 1)` and `∝ (0, 1, 1)`, each on its own span (a
    /// one-span chart's two ends share their span).
    #[test]
    fn a_seam_reads_the_end_the_box_touches() {
        let fin = ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            &[(0.0, 0.0), (1.0, 1.0), (-1.0, 1.0), (0.0, 0.0)],
        );
        let first = beside(&fin, (0.65, 0.0), ((0.6, 0.7), (0.0, 0.2))).unwrap();
        let last = beside(&fin, (0.65, 1.0), ((0.6, 0.7), (0.8, 1.0))).unwrap();
        assert!((first - unit(0.0, -1.0, 1.0)).norm() < 1e-12, "{first:?}");
        assert!((last - unit(0.0, 1.0, 1.0)).norm() < 1e-12, "{last:?}");
        // The same two sides from the seam's other end, the boxes past it:
        // each side is read at its own end, where its span bends away.
        for (v, past, within, want) in [
            (1.0, (1.0, 1.2), (0.0, 0.2), first),
            (0.0, (-0.2, 0.0), (0.8, 1.0), last),
        ] {
            let u = (0.6, 0.7);
            let chords = convex_in(&fin, (0.65, 1.0 - v), (u, within));
            let got = beside_with(&fin, (0.65, v), [(u, past); 2], chords).unwrap();
            assert!((got - want).norm() < 1e-12, "{past:?}: {got:?}");
        }
        let both = beside(&fin, (0.65, 0.0), ((0.6, 0.7), (0.0, 1.0)));
        assert!(both.is_err(), "a box over the whole loop read {both:?}");
    }

    /// **A corner and its boxes are read in the chart's cover**: past the
    /// seam a corner reads the normal its copy in the domain reads, whatever
    /// copies its two boxes stand on, and a corner on the seam reads the
    /// side its box runs on to.
    #[test]
    fn a_corner_past_a_seam_reads_as_its_copy_in_the_domain() {
        // Closed in `v` over `[0, 1]`, a crease at a quarter and one at the
        // seam.
        let ring = ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap(),
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)],
        );
        let u = (0.6, 0.7);
        let near = |v: f64, box_v: [(f64, f64); 2], want: Vec3<f64>| {
            let copy = |(lo, hi): (f64, f64), k: f64| (lo + k, hi + k);
            let base = |x: (f64, f64)| {
                let turns = (0.5 * (x.0 + x.1)).floor();
                copy(x, -turns)
            };
            let chords = convex_in(&ring, (0.65, v - v.floor()), (u, base(box_v[0])));
            for turns in [[0.0, 0.0], [1.0, 1.0], [1.0, 0.0], [-2.0, 1.0]] {
                let bounds = [(u, copy(box_v[0], turns[0])), (u, copy(box_v[1], turns[1]))];
                let got = beside_with(&ring, (0.65, v + turns[0]), bounds, chords)
                    .unwrap_or_else(|e| panic!("{v}, {box_v:?}, {turns:?}: {e:?}"));
                assert!(
                    (got - want).norm() < 1e-9,
                    "{v}, {box_v:?}, {turns:?}: {got:?}"
                );
            }
        };
        let (below, right) = (unit(0.0, 0.0, 1.0), unit(0.0, -1.0, 0.0));
        let left = unit(0.0, 1.0, 0.0);
        // Off every crease, and on each side of the interior one.
        near(1.1, [(1.1, 1.2); 2], below);
        near(1.25, [(1.05, 1.25); 2], below);
        near(1.25, [(1.25, 1.45); 2], right);
        // On the seam, running on past it, and back from it.
        near(1.0, [(1.0, 1.2); 2], below);
        near(1.0, [(0.8, 1.0); 2], left);
        near(0.0, [(-0.2, 0.0); 2], left);
    }

    /// **A reach on the far side of the line, within its band, reads as
    /// not past at either side's speed** (review of 6749, M1): the lower
    /// half is a thousand times faster across the line than the upper, so
    /// the vertex a quarter-band above the line, its box running up from
    /// it, measures `at − lo` negative and past the band at the lower
    /// speed. That is "does not reach below", and the upper side reads.
    #[test]
    fn a_reach_a_hair_negative_at_the_other_sides_speed_reads_not_past() {
        let c = ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            &[(-1000.0, 1000.0), (0.0, 0.0), (1.0, 1.0)],
        );
        let v = 0.5 + band().zero() / 4.0 / 2.83;
        let got = beside(&c, (0.65, v), ((0.6, 0.7), (v, 0.7))).unwrap();
        assert!((got - unit(0.0, -1.0, 1.0)).norm() < 1e-9, "{got:?}");
    }

    /// **A box reaching an in-band distance past the line on one side and
    /// far past it on the other refuses in band**: the side decision's own
    /// reading, which [`geom_core::ladder::Refusal::of_crease`] ranks as a
    /// margin, not a limit.
    #[test]
    fn an_in_band_reach_on_one_side_refuses_in_band() {
        let c = creased();
        // The lower half's speed across the line is 2·√2: four of the
        // band's zero in metres, inside its escalation.
        let a = 4.0 * band().zero() / (2.0 * 2f64.sqrt());
        for bound in [((0.6, 0.7), (0.5 - a, 0.7)), ((0.6, 0.7), (0.3, 0.5 + a))] {
            let got = beside(&c, (0.65, 0.5), bound);
            let Err(reading) = got else {
                panic!("{bound:?} read {got:?}");
            };
            assert!(
                matches!(
                    geom_core::ladder::Refusal::of_crease(reading),
                    geom_core::ladder::Refusal::Margin(_)
                ),
                "{bound:?}: {reading:?}"
            );
        }
    }

    /// **The lower side irregular refuses too**: below the crease the
    /// span's `S_v` runs along the edge, parallel to `S_u`, so a box
    /// leaving below names that side and reads no normal there, while the
    /// upper side reads.
    #[test]
    fn an_irregular_lower_side_refuses_and_the_upper_reads() {
        let c = spline(
            |s| Point3::new(s, 0.0, 0.0),
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            &[
                Vec3::new(-1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 1.0),
            ],
        );
        let at = (0.65, 0.5);
        let lower = beside(&c, at, ((0.6, 0.7), (0.3, 0.5)));
        assert!(lower.is_err(), "the side along the edge read {lower:?}");
        let upper = beside(&c, at, ((0.6, 0.7), (0.5, 0.7))).unwrap();
        assert!((upper - unit(0.0, -1.0, 1.0)).norm() < 1e-12, "{upper:?}");
    }

    /// **A sector straddling a fold refuses; one straddling a flat crease
    /// reads** (review of 6749, M2): the corner's two bounding edges leave
    /// on opposite sides of the line, so the sector holds both halves. On
    /// the fold their normals differ, and no one normal is the corner's;
    /// on a flat chart with the same knot crease they are one, and it
    /// reads.
    #[test]
    fn a_sector_straddling_a_fold_refuses_and_a_flat_one_reads() {
        let below = ((0.6, 0.7), (0.3, 0.5));
        let above = ((0.6, 0.7), (0.5, 0.7));
        let fold = beside2(&creased(), (0.65, 0.5), [below, above]);
        assert!(
            matches!(fold, Err(Ok(_))),
            "a straddled fold refuses as the line's limit: {fold:?}"
        );
        let flat = ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            &[(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0)],
        );
        let got = beside2(&flat, (0.65, 0.5), [below, above]).unwrap();
        assert!((got - unit(0.0, 0.0, 1.0)).norm() < 1e-12, "{got:?}");
    }

    /// **A crease decided at the point is read before one in its band**, in
    /// whichever direction each runs: a flat chart with one crease in `u`
    /// and one in `v`.
    #[test]
    fn a_decided_interior_crease_is_read_before_one_in_band() {
        use geom_core::spline::KnotVector;
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let inside = 0.5 + 0.5 * (band.zero() + band.escalate());
        let chart = |ku: f64, kv: f64| {
            let knots = |k: f64| vec![0.0, 0.0, 0.0, k, k, 1.0, 1.0, 1.0];
            let ticks = |k: f64| [0.0, 0.5 * k, k, 0.5 * (k + 1.0), 1.0];
            let control = ticks(ku)
                .iter()
                .flat_map(|&x| ticks(kv).map(|y| Point3::new(x, y, 0.0)))
                .collect();
            NurbsSurface::new(
                KnotVector::clamped(knots(ku), 2).unwrap(),
                KnotVector::clamped(knots(kv), 2).unwrap(),
                control,
                vec![1.0; 25],
            )
            .unwrap()
        };
        let read = |ku, kv| super::interior_crease_at(&chart(ku, kv), (0.5, 0.5), band);
        assert!(matches!(read(inside, 0.5), Some(Ok(_))), "decided in v");
        assert!(matches!(read(0.5, inside), Some(Ok(_))), "decided in u");
        assert!(matches!(read(inside, 0.7), Some(Err(_))), "in band alone");
        assert!(read(0.3, 0.7).is_none(), "off both");
    }

    /// **An interior crease is read in the chart's cover**: on a loop closed
    /// over `[0, 1]` with a crease at a quarter, a turn on either way as at
    /// the quarter itself; the seam, a corner here, is no interior crease.
    #[test]
    fn an_interior_crease_is_read_a_turn_on() {
        let ring = ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0], 1).unwrap(),
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)],
        );
        let ring = ring.spline_chart().unwrap();
        for turn in [-1.0, 0.0, 1.0] {
            let at = |v: f64| super::interior_crease_at(ring, (0.65, v + turn), band());
            assert!(matches!(at(0.25), Some(Ok(_))), "{turn}: {:?}", at(0.25));
            assert!(at(0.4).is_none() && at(0.0).is_none(), "{turn}");
        }
    }

    /// **Two lines near in one direction refuse**: two crease runs a hair
    /// apart in `v`, both within the band of the corner, leave the span
    /// between them unread, whatever the box names.
    #[test]
    fn two_creases_near_in_one_direction_refuse() {
        let h = band().zero() / 10.0;
        let c = ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 0.5 + h, 1.0, 1.0], 1).unwrap(),
            &[(-1.0, 1.0), (0.0, 0.0), (0.0, 0.0), (1.0, 1.0)],
        );
        let got = beside(&c, (0.65, 0.5), ((0.6, 0.7), (0.5, 0.7)));
        assert!(got.is_err(), "{got:?}");
    }

    /// **A reflex corner whose bounds both leave on one side refuses**
    /// (review of 6749, M2, ruled (a)): above the fold's crease, a corner
    /// whose two chords leave into the upper half reads that half's normal
    /// where it is convex there, the positive cone of its chords; the
    /// same two chords taken the other way round bound the reflex corner,
    /// which sweeps through the lower half too, and the two halves'
    /// normals differ.
    #[test]
    fn a_reflex_corner_whose_bounds_leave_on_one_side_refuses() {
        let c = creased();
        let above = ((0.6, 0.7), (0.5, 0.7));
        let (a, b) = (Vec3::new(-0.1, 0.1, 0.1), Vec3::new(0.1, 0.1, 0.1));
        let convex = beside_with(&c, (0.65, 0.5), [above, above], (a, b)).unwrap();
        assert!((convex - unit(0.0, -1.0, 1.0)).norm() < 1e-12, "{convex:?}");
        let reflex = beside_with(&c, (0.65, 0.5), [above, above], (b, a));
        assert!(
            matches!(reflex, Err(Ok(_))),
            "the reflex corner read {reflex:?}"
        );
    }

    /// **A corner whose bounds' directions are not known is not known to be
    /// convex**, so on a fold it may sweep through both halves and refuses,
    /// though both its bounds lie on one side of the crease. Off the crease,
    /// and on a crease with one normal, no direction is asked for.
    #[test]
    fn a_corner_of_unknown_directions_may_hold_both_sides_of_a_fold() {
        let above = ((0.6, 0.7), (0.5, 0.7));
        let got = beside_known(&creased(), (0.65, 0.5), [above; 2], None);
        assert!(matches!(got, Err(Ok(_))), "on the fold: {got:?}");
        let off = beside_known(&creased(), (0.65, 0.6), [above; 2], None).unwrap();
        assert!(
            (off - unit(0.0, -1.0, 1.0)).norm() < 1e-12,
            "off it: {off:?}"
        );
        let flat = ruled(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            &[(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0)],
        );
        let one = beside_known(&flat, (0.65, 0.5), [above; 2], None).unwrap();
        assert!((one - Z).norm() < 1e-12, "on a flat crease: {one:?}");
    }
}
