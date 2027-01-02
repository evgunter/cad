//! **The section of two distinct surfaces, as one value** (C5): one
//! constructor that is the only dispatch on kind pairs for the pairs it
//! serves, a pose decided once per pair, and the components every reader
//! of the pair takes.
//!
//! # The value
//!
//! [`pair_section`] reads two surfaces, over a region its caller hands
//! (the operation's ball, or, through [`pair_section_over`], the cover of
//! where the pair's own faces can share, C3) and with the march door
//! where the caller holds them, and answers either
//! the section ([`SectionRead::Built`]) or that the pair is read
//! elsewhere ([`SectionRead::Elsewhere`], with the door that reads it,
//! [`ClosedDoor`], which lists a coaxial cone pair's circles and two
//! parallel cones' conic on the value, [`door_value`]):
//! its match on kinds is exhaustive with no wildcard arm, so a kind added
//! to [`SurfaceKind`] is a compile-time visit here as it is at `route`.
//! With no march door it refuses a spline against an implicit surface
//! its hull does not decide, and every curved one
//! ([`SectionError::NoMarch`]).
//!
//! A [`PairSection`] holds:
//!
//! - **`decided`**, every `Zero` verdict that chose the arm, with its
//!   margin ([`ZeroVerdict`]): a coincidence (the sphere's centre on the
//!   cylinder's axis) is a record its consumer keeps (D10), and a
//!   tangency is classification data that refuses toward C7 wherever a
//!   carrier is wanted. An arm that lists its tangent locus over the
//!   region (a tangent ruling, a touch point, a cone pair's touch on its
//!   rulings) keeps the tangency only where the region reaches that
//!   locus, by the one test that lists it (`where_reached`): one the
//!   region is decided clear of lies past every face the operation
//!   holds, so the pair cannot meet there. An arm read over a bounded
//!   side's ball lists a tangent circle or loop (a coaxial pair's tangent
//!   circle or parallel, a plane's cap circle on a torus, cylinder ×
//!   sphere's figure-eight, cone × torus's tangent component) the same
//!   way, by the closed form's own ball against the region
//!   (`locus_listed`). Clear is decided at the band's scale (the
//!   placement reads `Outside` once the region stands a band past the
//!   locus or its ball), while two surfaces tangent along a locus stay
//!   within ε of each other over a strip about `√(2ρε)` wide about it
//!   (`ρ` the radius of their relative curvature across it): a region a
//!   few bands clear of the locus reads the pair apart though the
//!   surfaces pass within ε of each other inside it. That is the reading
//!   chosen: a tangency stands among the verdicts where the surfaces
//!   meet inside the region;
//! - **its components, where a closed form counts them**
//!   ([`Components::Counted`]): each a loop, a point, or a curve or region
//!   that reaches a surface's chart boundary ([`ComponentShape`]),
//!   whether it winds about each surface's carrier, a witness point with
//!   how far it may stand from the component, and its carrier at
//!   classification ([`ClassCarrier`]): a closed form, the general rung
//!   (marched on demand by [`PairSection::carry`]), one a spline ×
//!   implicit whole reading fitted and certified, or none (a tangency,
//!   a boundary region or a spline section's piece, classification
//!   only). Where no closed form counts them
//!   ([`Components::Marched`]: a general cylinder × torus or torus ×
//!   torus pose), the components are the march's, listed only once
//!   carried. An empty count is the surfaces disjoint; `Marched` never
//!   reads as that. Where a spline × implicit pose's regularity sweep
//!   proves no component closed ([`Components::Reaching`]), none is
//!   counted or listed: each ends on a side of the wall's chart the
//!   verdict names, and a reader that needs the list reads the pose
//!   whole ([`PairSection::read_whole`]).
//!
//! # Classified, then carried
//!
//! The value is built in two states. [`PairSection`] is the
//! classification: it costs no march and needs no lane, but on a plane
//! and a spline past its hull and door, whose classification is the
//! boundary pass, the regularity sweep and, where that declines, C3's
//! whole reading on the same pass ([`spline_implicit`]), read through the
//! march door.
//! [`PairSection::carry`] turns it into a [`CarriedSection`], which lists
//! the components, every one holding a carrier a reader can take a foot
//! on: a closed form as classified, or the general rung's fitted curve
//! with its C2 certificate ([`crate::ssi::SsiCertificate`]). Where the
//! classification is marched, the carried components are the march's
//! closed branches, each winding as the fitted loop's turns about each
//! surface's axis and core circle, read over the loop's narrow chain
//! in ℝ³ (C2 limb 3), say
//! ([`winds`]); where it is counted, the march's distinct branches are
//! matched one to one to the count, so the closed form is a cross-check
//! of the march's exhaustiveness receipt, and where the ruling sweep
//! counted a ruled pair ([`ruling`]) that match is its exhaustiveness and
//! no cell sweep runs. A reader that needs a list no closed form
//! counts carries. A site's component is its foot on the carried section
//! ([`CarriedSection::site`]), the one reading of it. Only `carry`
//! builds a `CarriedSection`, and it refuses where a component has no
//! carrier, so no reader takes a foot on a carrier that does not exist.
//! The march is written at `f64`, and [`SsiLane`] is the door to it:
//! holding one is the statement that the scalar may march
//! (`SsiLane::marched`, at `f64` alone).
//!
//! # The pairs it serves
//!
//! Cylinder × sphere, the five torus pairs (a ring torus against a
//! sphere, a cylinder or another ring torus, [`torus`], against a cone
//! off its axis, [`cone_torus`], and against a plane in every pose,
//! [`plane_torus`]), two cylinders ([`cylinders`]),
//! which have no bounded side and are read over the region,
//! and the closed-form conic pairs ([`conic_pairs`]): plane × sphere and
//! sphere × sphere, read over a sphere's ball, and a plane against a
//! cylinder of either kind, read over the region; and, through the march door, a plane,
//! cylinder, cone, sphere or torus against a NURBS or approximating surface
//! ([`spline_implicit`],
//! [`SplineImplicitPose`], whose whole reading the section certificate
//! reads and the boolean's join carries). Each
//! analytic pair's pose
//! ([`CylinderSpherePose`], [`SphereTorusPose`], [`CylinderTorusPose`],
//! [`TorusTorusPose`], [`ConeTorusPose`], [`PlaneTorusPose`],
//! [`CylinderCylinderPose`]) is
//! decided once, and
//! every reader of the pair
//! reads it: the C5 table's pose question ([`crate::route_pose`]), the
//! ℝ³ march ([`PairSection::carry`]'s, and the torus pairs' own doors:
//! [`crate::ssi::sphere_torus_ssi`], [`crate::ssi::cylinder_torus_ssi`],
//! [`crate::ssi::torus_torus_ssi`], [`crate::ssi::cone_torus_ssi`],
//! [`crate::ssi::plane_torus_ssi`]), and
//! through this value the
//! Boolean's section table and the section certificate. A torus pair's
//! tangency is its critical gap's ([`gap`]), the one place it is
//! decided.

pub use cone_torus::ConeTorusRead;
pub use gap::GapSweepRead;
use geom::{Curve3, NurbsCurve3, Surface, SurfaceKind};
use geom_core::k_stats::{Pick, steer, steer_at};
use geom_core::scalar_map::MapScalar as _;
use geom_core::solved::{Reach, Room};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, Vec3,
};
pub use plane_torus::PlaneTorusRead;
pub use spline_implicit::{CellRead, CurvedPartnerRead, NurbsSectionRead};
pub use torus::TorusPairRead;
pub use torus_arms::TorusArmRead;

use crate::ExtentBall;
use crate::intersect::{SectionError, route};
use crate::locus_certificate::LocusCertificate;
use crate::ssi::{BranchEnd, SsiCertificate, SsiDomain, SsiError};
use crate::stated_curve::StatedCurve;

mod abreast;
mod cells;
pub mod closed_door;
pub mod coaxial;
pub mod cone_torus;
pub mod cones;
pub mod conic_pairs;
pub mod cylinders;
pub mod door_value;
pub mod elliptic_marched;
pub mod gap;
pub mod plane_cone;
pub mod plane_torus;
pub(crate) mod ruling;
pub mod shared_meridian;
pub mod spline_implicit;
pub mod spline_pair;
pub mod torus;
mod torus_arms;
pub mod torus_coincidence;
pub mod winds;

pub use closed_door::{ClosedDoor, ClosedSection, DoorReach};
pub use coaxial::{
    CoaxialRead, CoaxialTangent, TouchSite, coaxial_tangent, coaxial_tangent_kinds,
    coaxial_touch_sites, tangent_curve,
};
pub use cone_torus::{ApexContact, ConeTorusPose, ConeTorusRefusal, KtQuestion, KtStance};
pub use cones::{ConeDecision, ConeRead, ConeRuledPose, ConeStance};
pub use conic_pairs::{
    PlaneCylinderPose, PlaneEllipticPose, PlaneSpherePose, PlaneSpheroidPose, SphereSpherePose,
};
pub use cylinders::{
    CcDecision, CcNode, CcStance, CylinderCylinderPose, RegionPlacement, Silhouette,
};
pub use door_value::{DoorForm, DoorPose};
pub use elliptic_marched::EllipticMarchedPose;
pub use gap::Gap;
pub use plane_cone::PlaneConePose;
pub use plane_torus::{
    PlaneTorusMeridian, PlaneTorusPose, PtCut, PtPinch, PtStance, plane_torus_closed_form,
};
pub use ruling::RulingRead;
pub use spline_implicit::{
    FaceChart, FaceEnds, FacesDeclined, FacesRead, ImplicitFace, RingAngles, SplineImplicitPose,
};
pub use spline_pair::{KnownPair, KnownRow, SplinePairPose};
pub use torus::{
    AxisPose, CtStance, CylinderTorusPose, Ring, SphereTorusPose, StStance, TorusGap,
    TorusPoseRefusal, TorusQuestion, TorusTorusPose, TtStance, Turn, axis_pose,
};
#[cfg(any(test, feature = "test-support"))]
pub use torus::{shown_off_every_tube_circle, tangent_nowhere};
pub use torus_arms::{Pinch, SquareWall, signs_across, signs_as};
pub use torus_coincidence::{
    TorusCoincidence, TorusCoincidenceRead, TorusData, TorusDatum, TorusDisplacement, tori_coincide,
};
pub use winds::{Winding, WindsRefusal};

geom_core::decisions! {
    /// What a section value reads of its own components: a node's rays, a
    /// branch's cut end, and where a site stands on a carrier.
    pub enum SectionSiteRead {
        /// A component runs along a node's ray.
        NodeRay,
        /// Which way it runs along the ray.
        NodeRaySense,
        /// Which of a carrier's two ends is nearer.
        CutEndSide,
        /// A branch ends at the cut end.
        CutEndAtEnd,
        /// A site stands off a node.
        SiteAtNode,
        /// A site stands off a joint.
        SiteAtJoint,
        /// Which of a joint's two ends a direction leaves along.
        JointHeading,
        /// A foot on an arc is within the band of its end at a joint, along
        /// the arc.
        SiteByJointEnd,
        /// A site's residual along its carrier is zero.
        SiteFootAlong,
        /// A site's foot settled within reach of its witness.
        SiteFootWindow,
        /// A site stands within its carrier's curvature radius.
        SiteFootBend,
        /// A site's residual points out of an open component's span.
        SiteFootPastEnd,
        /// A site's foot is at the end it stands past.
        SiteFootAtEnd,
        /// A foot is within its open arc's span.
        SiteInSpan,
        /// A witness is past the span's end by more than the zero's
        /// reach.
        SiteInSpanPast,
        /// A witness is past the span's end by less than the zero's
        /// reach.
        SiteInSpanPastNear,
        /// The two bounds of one overshoot disagree.
        SiteInSpanPastStraddle,
    }
}

geom_core::decisions! {
    /// **What steers a section's listing**: a component listed past the
    /// region is on both surfaces all the same, and one is left out only
    /// where it is shown clear, so each is read off the log (ledger row F72
    /// in `docs/predicate-dimension-audit.md`).
    pub enum SectionChoice {
        /// Which side of a region an occupant stands on, so which listing
        /// of a pair's components is taken (`cylinders::placement`).
        Listing,
        /// Whether a generator reaches past the apex, one way or the other.
        GeneratorSpan,
        /// Whether an open conic's branch enters the region.
        OpenArc,
        /// Whether a cone × cylinder circle, or a coaxial cone pair's, is
        /// clear of the region.
        CircleReach,
    }
}

impl SectionChoice {
    /// The pick by a length against `band`.
    pub(crate) fn by_length<T: Decide>(self, length: T, band: Band) -> Pick {
        steer_at(self, Margin::of(length), "F72", band)
    }

    /// **Whether a circle at `station` along an axis is shown clear of a
    /// region's window `(lo, hi)` along it** ([`Self::CircleReach`]), the
    /// window widened by `pad` either way: the most the section's own
    /// circle may stand off `station` along the axis, which each caller
    /// argues for its pose (a coaxial wall's, a coaxial cone pair's).
    pub(crate) fn station_clear<T: Decide>(
        (lo, hi): (T, T),
        station: T,
        pad: T,
        band: Band,
    ) -> bool {
        let reached = (hi - station).min(station - lo) + pad;
        Self::CircleReach.by_length(reached, band) == Pick::Negative
    }

    /// Whether some member may hold more of `length` than the band's
    /// escalation: `false` only where none does.
    pub(crate) fn held_past<T: Decide>(self, length: T, band: Band) -> bool {
        let past = Margin::of(length).less(band.escalate());
        steer(self, past, "F72") != Pick::Negative
    }
}

/// **`v`'s part square to the unit `a`, and its norm**, taken as
/// `a × (v × a)`, which stands square to `a` to the rounding of its own
/// size: `v − a·(a·v)` keeps a component along `a` of `v`'s size times
/// the rounding, which dividing by a small norm (a centre or a plane
/// near the axis) turns into a direction off the plane square to `a`.
pub fn square_part<T: Real>(v: Vec3<T>, a: Vec3<T>) -> (Vec3<T>, T) {
    let perp = a.cross(v.cross(a));
    (perp, perp.norm())
}

/// The angle between two axis LINES as a chord, `|a₁ − σ·a₂|` for the
/// sign σ that brings them nearest: `2·sin(θ/2)`, which bounds how far
/// a unit offset turns between them. Comparison-free (`min`).
pub fn line_tilt<T: Real>(a1: Vec3<T>, a2: Vec3<T>) -> T {
    (a1 - a2).norm().min((a1 + a2).norm())
}

// ---------------------------------------------------------------------
// The cylinder × sphere pose
// ---------------------------------------------------------------------

geom_core::decisions! {
    /// **The questions the cylinder × sphere pose decides**, in the order
    /// they are decided, each on one margin in metres.
    pub enum CsDecision {
        /// The sphere's centre's distance `d` from the cylinder's
        /// axis.
        Coaxial,
        /// Coaxial: `R − r`, how far the sphere reaches past the
        /// wall.
        WallReach,
        /// Off the axis: `R − |d − r|`, how far the sphere
        /// reaches past the wall's nearest ruling.
        NearReach,
        /// Off the axis: `R − (d + r)`, how far it reaches past
        /// the wall's farthest ruling.
        FarReach,
    }
}

/// **Why a cylinder × sphere pose is not decided**: a pose question in
/// the band.
///
/// Two doors read it, each in its own refusal vocabulary: the section
/// value as a [`SectionError`] (`From`), and the march as an
/// [`SsiError`] ([`SsiError::of_pose`]), whose refusals carry the
/// SSI door's endings (D4 ¶1) that a `SectionError` does not.
#[derive(Clone, Debug, PartialEq)]
pub enum PoseRefusal {
    /// A pose question in the band or poisoned.
    Undecided {
        /// Which question.
        decision: CsDecision,
        /// Its diagnostics.
        diag: Indeterminate,
    },
}

impl From<PoseRefusal> for SectionError {
    fn from(refusal: PoseRefusal) -> Self {
        match refusal {
            PoseRefusal::Undecided { diag, .. } => Self::undecided_on(diag),
        }
    }
}

/// **How the sphere stands to the cylinder**, decided.
#[derive(Clone, Copy, Debug)]
pub enum CsStance<T: Real> {
    /// The sphere's centre on the axis (`CsDecision::Coaxial` decided `Zero`):
    /// two circles, the tangent circle, or nothing, by the wall reach.
    Coaxial {
        /// The coaxiality's margin: a coincidence its consumer records.
        coaxial: MarginDiag,
        /// `CsDecision::WallReach`.
        wall: Decided,
    },
    /// The centre definitely off the axis.
    Apart {
        /// The unit direction from the axis toward the centre.
        toward: Vec3<T>,
        /// `CsDecision::NearReach`: `Negative` misses the wall, `Zero` touches it
        /// at one point, `Positive` crosses it.
        near: Decided,
        /// `CsDecision::FarReach`, decided only where the sphere crosses the
        /// wall: `Negative` one loop, `Zero` the figure-eight's node,
        /// `Positive` two loops.
        far: Option<Decided>,
    },
}

/// **The cylinder × sphere pose, decided once**: the radii guarded, the
/// sphere's centre placed against the cylinder's axis, and the reach
/// past the wall read. Every number a reader of the pair takes is here,
/// so readers agree by construction; its one constructor is
/// [`Self::decide`], so a pose a reader holds is a decided one.
///
/// In the cylinder's frame put the sphere's centre at offset `d` from
/// the axis, the cylinder's radius `r` and the sphere's `R`. A wall point
/// at azimuth `θ` from the centre's side lies on the sphere at heights
/// `±h(θ)` over the centre's foot, `h² = R² − r² − d² + 2rd·cos θ`: the
/// sphere misses the wall when `R < |d − r|`, crosses it in one loop
/// when `|d − r| < R < d + r` and in two, each the graph `±h` over the
/// whole circle, when `R > d + r`. The equalities are tangencies: at the
/// nearest ruling a touch, at the farthest the loop's node.
#[derive(Clone, Debug)]
pub struct CylinderSpherePose<T: Real> {
    cylinder: Surface<T>,
    sphere: Surface<T>,
    cylinder_first: bool,
    axis: Vec3<T>,
    foot: Point3<T>,
    center: Point3<T>,
    r: T,
    big_r: T,
    offset: T,
    stance: CsStance<T>,
}

impl<T: Decide> CylinderSpherePose<T> {
    /// **Decides the pose of `a` and `b`**, a cylinder and a sphere in
    /// either order (the order is kept for the readers that march in
    /// it). In order, one margin per question:
    ///
    /// 1. `CsDecision::Coaxial`, `d`: `Zero` is the coaxial pose, a coincidence
    ///    (D10); definite is off the axis; in band escalates.
    /// 2. Coaxial: `CsDecision::WallReach`, `R − r`. The exactly degenerate
    ///    formula is the one read under a `Zero` offset.
    /// 3. Off the axis: `CsDecision::NearReach`, `R − |d − r|`, then where it is
    ///    positive `CsDecision::FarReach`, `R − (d + r)`.
    ///
    /// # Errors
    ///
    /// [`PoseRefusal`]; a pair that is not a cylinder and a sphere is
    /// `None`.
    pub fn decide(a: &Surface<T>, b: &Surface<T>, band: Band) -> Option<Result<Self, PoseRefusal>> {
        let (cylinder, sphere, cylinder_first) = match (a, b) {
            (Surface::Cylinder { .. }, Surface::Sphere { .. }) => (a, b, true),
            (Surface::Sphere { .. }, Surface::Cylinder { .. }) => (b, a, false),
            _ => return None,
        };
        let (
            &Surface::Cylinder {
                frame: cylinder_frame,
                radius: r,
            },
            &Surface::Sphere {
                frame: sphere_frame,
                radius: big_r,
                ..
            },
        ) = (cylinder, sphere)
        else {
            return None;
        };
        let (origin, axis) = (cylinder_frame.origin(), cylinder_frame.axis_unit());
        let center = sphere_frame.origin();
        Some(
            Self::decide_stance(
                geom::Line { origin, dir: axis },
                center,
                r.get(),
                big_r.get(),
                band,
            )
            .map(|(foot, offset, stance)| Self {
                cylinder: cylinder.clone(),
                sphere: sphere.clone(),
                cylinder_first,
                axis: axis.get(),
                foot,
                center,
                r: r.get(),
                big_r: big_r.get(),
                offset,
                stance,
            }),
        )
    }

    #[allow(clippy::type_complexity)] // (foot, offset, stance) — one pose
    fn decide_stance(
        axis: geom::Line<T>,
        center: Point3<T>,
        r: T,
        big_r: T,
        band: Band,
    ) -> Result<(Point3<T>, T, CsStance<T>), PoseRefusal> {
        let geom::Line { origin, dir: axis } = axis;
        let read_as = |name: CsDecision, value: T| {
            geom_core::k_stats::decide_reported(name, Margin::of(value), band)
        };
        let pose = |decision: CsDecision, value: T| {
            read_as(decision, value).map_err(|diag| PoseRefusal::Undecided {
                decision,
                diag: diag.erased(),
            })
        };
        // `axis` is unit by the surface's own invariant.
        let (off, d) = square_part(center - origin, axis.get());
        let foot = center - off;
        let coaxial = pose(CsDecision::Coaxial, d)?;
        let stance = if coaxial.sign == Sign::Zero {
            CsStance::Coaxial {
                coaxial: coaxial.margin,
                wall: pose(CsDecision::WallReach, big_r - r)?,
            }
        } else {
            let near = pose(CsDecision::NearReach, big_r - (d - r).abs())?;
            let far = match near.sign {
                Sign::Positive => Some(pose(CsDecision::FarReach, big_r - (d + r))?),
                Sign::Zero | Sign::Negative => None,
            };
            CsStance::Apart {
                toward: off * (T::one() / d),
                near,
                far,
            }
        };
        Ok((foot, d, stance))
    }

    /// The cylinder, as given.
    pub fn cylinder(&self) -> &Surface<T> {
        &self.cylinder
    }

    /// The sphere, as given.
    pub fn sphere(&self) -> &Surface<T> {
        &self.sphere
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        if self.cylinder_first {
            (&self.cylinder, &self.sphere)
        } else {
            (&self.sphere, &self.cylinder)
        }
    }

    /// The cylinder's axis, unit by the surface's invariant.
    pub fn axis(&self) -> Vec3<T> {
        self.axis
    }

    /// The sphere centre's foot on the axis.
    pub fn foot(&self) -> Point3<T> {
        self.foot
    }

    /// The sphere's centre.
    pub fn center(&self) -> Point3<T> {
        self.center
    }

    /// The sphere's own ball, which holds the section.
    pub fn ball(&self) -> ExtentBall<T> {
        side_ball(&self.sphere)
    }

    /// **The ball the ruling sweep reads the section against**: the
    /// sphere's cover's ball, its centre out to `R`, widened by
    /// `max(R, 64·escalate)` ([`ExtentBall::of_cover_within`]). The section
    /// lies on the sphere, so its own ball holds it whole and no component
    /// has a cut end; but every meeting lies on that ball's boundary,
    /// where no leaf of the sweep decides a side. Every meeting stands `R`
    /// from the centre, so a cell's meetings read inside exactly where
    /// their enclosure's reach past its true points is under the padding
    /// (less the band). The padding is the sphere's own
    /// scale, so that it grows with the loops a cell must hold; and never
    /// under 64 escalation widths, so that a sphere a few bands across
    /// still has room many bands past the band. A cell's two ends then
    /// always read inside, so a sheet is never cut, and the sweep's
    /// reading of a sheet's monotonicity and velocity can answer nothing
    /// but inside: neither enters this pair's count. A cone's rulings
    /// against a sphere read the same ball ([`sphere_sweep_ball`]).
    pub(crate) fn sweep_ball(&self, band: Band) -> ExtentBall<T> {
        sphere_sweep_ball(&self.sphere, self.big_r, band)
    }

    /// **The cylinder's rulings against the sphere**
    /// ([`ruling::RuledCylinderSphere`]), in the frame toward the centre,
    /// where the centre stands off the axis.
    pub(crate) fn ruled(&self) -> Option<ruling::RuledCylinderSphere<T>> {
        let CsStance::Apart { toward, .. } = self.stance else {
            return None;
        };
        Some(ruling::RuledCylinderSphere {
            foot: self.foot,
            n: toward,
            v: self.axis.cross(toward),
            axis: self.axis,
            r: self.r,
            d: self.offset,
            big_r: self.big_r,
            lever: crate::uniform_curvature_arm(&self.cylinder),
        })
    }

    /// The cylinder's radius `r` and the sphere's `R`, both decided
    /// positive.
    pub fn radii(&self) -> (T, T) {
        (self.r, self.big_r)
    }

    /// The centre's distance `d` from the axis.
    pub fn offset(&self) -> T {
        self.offset
    }

    /// How the sphere stands.
    pub fn stance(&self) -> CsStance<T> {
        self.stance
    }

    /// **The tangency the pose decided**, if any: the wall reach of a
    /// coaxial pose, or the near or far reach off the axis, decided
    /// `Zero`. Classification data at every reader, never a carrier.
    pub fn tangency(&self) -> Option<ZeroVerdict> {
        let tangent = |decision: CsDecision, d: Decided| {
            (d.sign == Sign::Zero).then_some(ZeroVerdict {
                decision: SectionDecision::Tangency(decision.erased()),
                margin: d.margin,
            })
        };
        match self.stance {
            CsStance::Coaxial { wall, .. } => tangent(CsDecision::WallReach, wall),
            CsStance::Apart { near, far, .. } => tangent(CsDecision::NearReach, near)
                .or_else(|| far.and_then(|f| tangent(CsDecision::FarReach, f))),
        }
    }

    /// The point where an off-axis sphere stands nearest the wall: on the
    /// ruling nearest the centre, at the centre's height.
    fn nearest_ruling(&self, toward: Vec3<T>) -> Point3<T> {
        self.foot + toward * self.r
    }
}

// ---------------------------------------------------------------------
// The section value
// ---------------------------------------------------------------------

/// What a `Zero` verdict among the section's ([`PairSection::decided`])
/// means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZeroKind {
    /// The surfaces stand in a coincident pose (D10): the consumer keeps
    /// it as a record.
    Coincidence,
    /// The surfaces are tangent along a component or at a point (C7),
    /// where the region reaches it: classification data, no carrier.
    Tangency,
}

/// **A coincident pose a section decided** (D10), by its site: the
/// record its consumer keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coincident {
    /// `CsDecision::Coaxial`: the sphere's centre on the cylinder's axis.
    CylinderSphere,
    /// `TorusPairRead::SphereCoaxial`: the sphere's centre on the torus's axis.
    SphereTorus,
    /// `TorusPairRead::AxesOffset`: the cylinder's axis on the torus's.
    CylinderTorus,
    /// `TorusPairRead::AxesOffset`: the second torus's axis on the first's.
    TorusTorus,
    /// `TorusArmRead::SharedMeridianPlace` and
    /// `TorusArmRead::SharedMeridianRadius`, jointly: a cylinder and a torus
    /// tangent along one meridian ([`shared_meridian`]).
    SharedMeridian,
    /// `CcDecision::RadiusEquality`: two cylinders of one radius, at the node
    /// pose.
    CylinderRadii,
    /// `CcDecision::AxesMeet`: two cylinders' axes meeting, at the node pose.
    CylinderAxesMeet,
    /// `ConeDecision::ApexOnPartner`: a cone's apex on the other surface, a node
    /// or a touch.
    ConeApex,
    /// `SectionPoseRead::ConeSphereStation`: a sphere centred on a cone's
    /// axis through its apex, a touch (a root station of the coaxial closed form at the
    /// apex, [`ClosedDoor::on_the_value`]).
    SphereThroughApex,
    /// `SectionPoseRead::ConeTorusStation`: a torus sharing a cone's axis
    /// through its apex, a touch (likewise).
    TorusThroughApex,
}

impl Coincident {
    /// The decision, erased.
    #[must_use]
    pub const fn name(self) -> geom_core::Predicate {
        match self {
            Self::CylinderSphere => CsDecision::Coaxial.erased(),
            Self::SphereTorus => TorusPairRead::SphereCoaxial.erased(),
            Self::CylinderTorus | Self::TorusTorus => TorusPairRead::AxesOffset.erased(),
            Self::SharedMeridian => torus_arms::TorusArmRead::SharedMeridianPlace.erased(),
            Self::CylinderRadii => CcDecision::RadiusEquality.erased(),
            Self::CylinderAxesMeet => CcDecision::AxesMeet.erased(),
            Self::ConeApex => ConeDecision::ApexOnPartner.erased(),
            Self::SphereThroughApex => {
                crate::intersect::SectionPoseRead::ConeSphereStation.erased()
            }
            Self::TorusThroughApex => crate::intersect::SectionPoseRead::ConeTorusStation.erased(),
        }
    }
}

/// **Which decision a `Zero` verdict was decided on**, by what it means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionDecision {
    /// A coincident pose.
    Coincidence(Coincident),
    /// A tangency, by the row that decided it: a cylinder × sphere
    /// reach, a torus pair's critical gap, or a coaxial pose's
    /// closed-form tube row.
    Tangency(geom_core::Predicate),
}

impl SectionDecision {
    /// The decision, erased.
    #[must_use]
    pub const fn name(self) -> geom_core::Predicate {
        match self {
            Self::Coincidence(c) => c.name(),
            Self::Tangency(row) => row,
        }
    }

    /// What the decision means.
    #[must_use]
    pub const fn kind(self) -> ZeroKind {
        match self {
            Self::Coincidence(_) => ZeroKind::Coincidence,
            Self::Tangency(_) => ZeroKind::Tangency,
        }
    }
}

/// One `Zero` verdict that chose the section's arm: every coincidence,
/// and a tangency where the region reaches its locus
/// ([`PairSection::decided`]).
#[derive(Clone, Copy, Debug)]
pub struct ZeroVerdict {
    /// The decision, and what it means.
    pub decision: SectionDecision,
    /// Its margin.
    pub margin: MarginDiag,
}

/// **An arm's tangency, where the region reaches its locus** (module
/// docs, [`PairSection::decided`]): `listed` is whether the arm's own
/// listing over the region holds that locus, so the verdict follows the
/// one test that lists it, and a locus the region is decided clear of,
/// past every face the operation holds, leaves no tangency behind.
pub(crate) fn where_reached(tangency: Option<ZeroVerdict>, listed: bool) -> Option<ZeroVerdict> {
    tangency.filter(|_| listed)
}

/// **Whether an arm lists a closed-form locus held in `ball`** (module
/// docs): `false` only where `region` is decided clear of `ball`
/// (`cylinders::placement` reads it `Outside`), the one placement test
/// every closed form's listing takes: a crossing circle or ellipse the
/// region is clear of is not listed, and an arm read over a bounded
/// side's ball lists its tangent locus nowhere there, so
/// [`where_reached`] drops the tangency with it. A pair asked with no
/// region lists it, as it lists every closed form over that side's ball.
/// A choice of listing, so it records no margin.
pub(crate) fn locus_listed<T: Decide>(
    region: Option<impl Into<crate::SectionDomain<T>>>,
    ball: ExtentBall<T>,
    band: Band,
) -> bool {
    region.is_none_or(|region| {
        cylinders::placement(cylinders::Occupant::ball(ball), region, band)
            != RegionPlacement::Outside
    })
}

/// **A tangent locus as an arm lists it, beside whether it is listed**
/// ([`locus_listed`]): the one component `locus` builds where `region` is
/// not decided clear of `ball`, and none past it, so that the flag the
/// arm hands [`where_reached`] is the reading that listed the locus.
pub(crate) fn listed_locus<T: Decide, C>(
    region: Option<ExtentBall<T>>,
    ball: ExtentBall<T>,
    band: Band,
    locus: impl FnOnce() -> C,
) -> (Vec<C>, bool) {
    let listed = locus_listed(region, ball, band);
    (listed.then(locus).into_iter().collect(), listed)
}

/// Whether a component is a closed curve, one point, or a curve with
/// ends (C3: a component is closed, ends on the domain's boundary, or
/// ends at a node).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentShape {
    /// A closed curve.
    Loop,
    /// One point, where the surfaces touch.
    Point,
    /// A curve with ends, each on the domain's boundary or at a node.
    Open {
        /// Where it ends.
        ends: ComponentEnds,
    },
}

impl ComponentShape {
    /// The nodes an open component's ends stand at, start first; none for
    /// a loop or a point.
    #[must_use]
    pub fn nodes(self) -> [Option<usize>; 2] {
        match self {
            Self::Open { ends } => ends.nodes.nodes(),
            Self::Loop | Self::Point => [None, None],
        }
    }
}

/// **Where an open component ends**: the sides of each surface's
/// parameter rectangle it reaches (rim ends, in the order the section was
/// asked of), whether it reaches the region it is read over (a cut end), and
/// the nodes it ends at ([`NodeEnds`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentEnds {
    /// The rectangle sides it reaches on each surface.
    pub rims: [ChartReach; 2],
    /// The region cuts it: a marched branch ends on the region's
    /// sphere, or a closed form runs past the region (it is carried whole,
    /// its carrier exact there).
    pub cut: bool,
    /// The nodes its ends stand at.
    pub nodes: NodeEnds,
}

impl ComponentEnds {
    /// Both ends on the region's boundary.
    #[must_use]
    pub fn cut() -> Self {
        Self {
            cut: true,
            ..Self::default()
        }
    }
}

/// **The node ends of an open component**, by the end of its carrier's
/// span each stands at: `start` at the span's first parameter, `end` at
/// its last. An end at no listed node is `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeEnds {
    /// The end at the span's first parameter.
    pub start: Option<NodeEnd>,
    /// The end at the span's last parameter.
    pub end: Option<NodeEnd>,
}

impl NodeEnds {
    /// Both ends, start first.
    #[must_use]
    pub fn both(self) -> [Option<NodeEnd>; 2] {
        [self.start, self.end]
    }

    /// The nodes the ends stand at, start first.
    #[must_use]
    pub fn nodes(self) -> [Option<usize>; 2] {
        self.both().map(|e| e.map(|e| e.node))
    }
}

/// **An arc end at a node** (C5): the node, by its index in
/// [`PairSection::nodes`], and the ray it leaves the node along, named by
/// the node's tangent line and the sense along it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeEnd {
    /// The node's index.
    pub node: usize,
    /// The node's tangent line it leaves along.
    pub line: NodeLine,
    /// The sense it leaves that line along.
    pub sense: RaySense,
}

impl NodeEnd {
    /// The ray it leaves along, by its place in the node's turn
    /// ([`SectionNode::ray_index`]).
    #[must_use]
    pub fn ray(self) -> usize {
        SectionNode::<f64>::ray_index(self.line, self.sense)
    }
}

/// One of a node's two tangent lines ([`SectionNode::lines`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeLine {
    /// `lines[0]`.
    First,
    /// `lines[1]`.
    Second,
}

/// The sense an arc leaves a node along its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaySense {
    /// Along the line's vector.
    Along,
    /// Against it.
    Against,
}

/// One surface of the pair, in the order the section was asked of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PairSide {
    /// The first.
    First,
    /// The second.
    Second,
}

impl PairSide {
    /// The other surface.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::First => Self::Second,
            Self::Second => Self::First,
        }
    }

    /// This side's entry of `pair`, given in the pair's order.
    pub fn of<X>(self, [first, second]: [X; 2]) -> X {
        match self {
            Self::First => first,
            Self::Second => second,
        }
    }
}

/// **A node of the section, as the value lists it** (C5): its point, the
/// surfaces' common unit normal there, its two tangent lines and the side
/// of each other the surfaces lie on in the sectors between them, all
/// read off the surfaces' relative second fundamental form
/// `Q = II₁ − II₂` there, indefinite and nondegenerate: the lines are
/// `Q`'s null lines, and `Q`'s sign on a sector says which surface lies
/// on the normal's side of the other there.
///
/// The four rays in their turn counterclockwise about `normal` are
/// `+lines[0]`, `+lines[1]`, `−lines[0]`, `−lines[1]` ([`Self::ray_index`]),
/// and sector `i` runs from ray `i` to ray `i + 1`.
///
/// **A neutral point of a tangency** (C7) is the one other kind: a branch
/// crosses there the curve along which the surfaces touch. `Q` vanishes
/// whole at it, so its lines are the two curves' own tangents, read off the
/// section's closed form, and [`NodeSides::Across`] is what tells it.
#[derive(Clone, Copy, Debug)]
pub struct SectionNode<T: Real> {
    /// The node.
    pub point: Point3<T>,
    /// The surfaces' common unit normal.
    pub normal: Vec3<T>,
    /// The two tangent lines, unit: `lines[1]` turned from `lines[0]`
    /// counterclockwise about `normal` by less than a half turn.
    pub lines: [Vec3<T>; 2],
    /// Which surface lies on `normal`'s side of the other in each sector.
    pub sides: NodeSides,
}

/// **Which surface lies on a node's normal's side of the other, sector by
/// sector** ([`SectionNode::above_in`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeSides {
    /// A cone's apex: the cone has no tangent plane there and lies on both
    /// sides of the partner's over a sector it holds.
    Apex,
    /// The surfaces cross along both lines, so the sides alternate: this
    /// one in sector 0, from `+lines[0]` to `+lines[1]`. `topo`'s vertex
    /// faces (`vtxfac`) decide on it: an equal cylinder pair's node and a
    /// cone pair's crossing tangency, where the value decided it
    /// (`RulingRead::CrossingSide`).
    Alternate(PairSide),
    /// The surfaces touch along `lines[0]` and cross along `lines[1]` alone
    /// (a tangency's neutral point): this one in the two sectors beside
    /// `+lines[0]`, the other in the two beside `−lines[0]`.
    Across(PairSide),
}

impl<T: Real> SectionNode<T> {
    /// The ray along `line` in `sense`, unit.
    #[must_use]
    pub fn ray(&self, line: NodeLine, sense: RaySense) -> Vec3<T> {
        let l = match line {
            NodeLine::First => self.lines[0],
            NodeLine::Second => self.lines[1],
        };
        match sense {
            RaySense::Along => l,
            RaySense::Against => -l,
        }
    }

    /// The rays in their turn about `normal`, by line and sense: ray `i`
    /// is `RAYS[i]`, the one home of the order.
    pub const RAYS: [(NodeLine, RaySense); 4] = [
        (NodeLine::First, RaySense::Along),
        (NodeLine::Second, RaySense::Along),
        (NodeLine::First, RaySense::Against),
        (NodeLine::Second, RaySense::Against),
    ];

    /// The ray's place in the turn about `normal`, `0..4`
    /// ([`Self::RAYS`]).
    #[must_use]
    pub fn ray_index(line: NodeLine, sense: RaySense) -> usize {
        Self::RAYS
            .iter()
            .position(|&r| r == (line, sense))
            .unwrap_or_else(|| unreachable!("every line and sense is a ray"))
    }

    /// **The ray nearest a direction**, by index in [`Self::RAYS`], from
    /// its dots with the four rays: the largest, the first of equals
    /// (D9). The one home of that undecided rule, what decides its lead
    /// the caller's; a direction the reader must hold to one ray exactly
    /// is [`Self::ray_running`]'s.
    #[must_use]
    pub fn nearest_ray(dots: [f64; 4]) -> usize {
        (1..4).fold(0, |best, i| if dots[i] > dots[best] { i } else { best })
    }

    /// The four rays, unit, in their turn ([`Self::RAYS`]).
    #[must_use]
    pub fn rays(&self) -> [Vec3<T>; 4] {
        Self::RAYS.map(|(line, sense)| self.ray(line, sense))
    }

    /// The surface lying on `normal`'s side of the other in sector `i`
    /// (from ray `i` to ray `i + 1`, mod 4); `None` at a cone's apex.
    #[must_use]
    pub fn above_in(&self, sector: usize) -> Option<PairSide> {
        let (first, side) = match self.sides {
            NodeSides::Apex => return None,
            NodeSides::Alternate(side) => (sector.is_multiple_of(2), side),
            NodeSides::Across(side) => (matches!(sector % 4, 0 | 3), side),
        };
        Some(if first { side } else { side.other() })
    }
}

impl<T: Decide> SectionNode<T> {
    /// **The ray a direction runs along, decided**, by index in
    /// [`Self::RAYS`]: the one whose sine with `dir` is decided Zero at
    /// `lever` (`SectionSiteRead::NodeRay`) and whose dot is decided Positive
    /// (`SectionSiteRead::NodeRaySense`): its line's other ray runs the other
    /// way. `None` where no ray does. The one home of the decided rule,
    /// read where a germ or a chord leaving a node must name the arc end
    /// it leaves from (C5).
    ///
    /// # Errors
    ///
    /// [`SiteRefusal::Escalated`] where a reading is in band;
    /// [`SiteRefusal::Desync`] where two rays run along `dir`.
    pub fn ray_running(
        &self,
        dir: Vec3<T::Value>,
        lever: geom_core::Lever<T::Value>,
        band: Band,
    ) -> Result<Option<usize>, SiteRefusal> {
        use geom_core::k_stats::decide;
        let mut along = None;
        for (j, ray) in self.rays().into_iter().enumerate() {
            let ray = ray.map(Real::without_tangent);
            // question-mark: which — the answer names the ray that runs along `dir`.
            let sine = decide(
                SectionSiteRead::NodeRay,
                Margin::levered(dir.cross(ray).norm(), lever),
                band,
            )
            .map_err(|e| SiteRefusal::undecided(e.erased()))?;
            if sine != Sign::Zero {
                continue;
            }
            // question-mark: which — the same ray's sense, on the line the read above put it on.
            let sense = decide(
                SectionSiteRead::NodeRaySense,
                Margin::levered(dir.dot(ray), lever),
                band,
            )
            .map_err(|e| SiteRefusal::undecided(e.erased()))?;
            if sense == Sign::Positive && along.replace(j).is_some() {
                return Err(SiteRefusal::Desync(
                    "a direction leaving a node runs along two of its rays",
                ));
            }
        }
        Ok(along)
    }
}

/// **The sides of a surface's parameter rectangle a component reaches**,
/// each named by the parameter it holds fixed and the end it holds it
/// at: whether a side is the surface's boundary, a seam of a closed
/// channel or a collapsed side (a pole) is the reader's question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChartReach {
    /// `[u held fixed, v held fixed]`, each `[at the low end, at the
    /// high end]`.
    sides: [[bool; 2]; 2],
}

impl ChartReach {
    /// The side `side` alone.
    #[must_use]
    pub fn side(side: crate::ssi::ChartSide) -> Self {
        let mut sides = [[false; 2]; 2];
        sides[axis_index(side.fixed)][end_index(side.end)] = true;
        Self { sides }
    }

    /// The two sides meeting at `corner`.
    #[must_use]
    pub fn corner(corner: crate::ssi::ChartCorner) -> Self {
        use crate::ssi::{ChartAxis, ChartSide};
        Self::side(ChartSide {
            fixed: ChartAxis::U,
            end: corner.u,
        })
        .or(Self::side(ChartSide {
            fixed: ChartAxis::V,
            end: corner.v,
        }))
    }

    /// The sides either reaches.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        let mut sides = self.sides;
        for (mine, theirs) in sides.iter_mut().flatten().zip(other.sides.iter().flatten()) {
            *mine |= *theirs;
        }
        Self { sides }
    }

    /// It reaches some side.
    #[must_use]
    pub fn any(self) -> bool {
        self.sides.iter().flatten().any(|&s| s)
    }

    /// The sides it reaches.
    pub fn sides(self) -> impl Iterator<Item = crate::ssi::ChartSide> {
        use crate::ssi::{ChartAxis, ChartEnd, ChartSide};
        [
            (ChartAxis::U, ChartEnd::Low),
            (ChartAxis::U, ChartEnd::High),
            (ChartAxis::V, ChartEnd::Low),
            (ChartAxis::V, ChartEnd::High),
        ]
        .into_iter()
        .filter(move |&(fixed, end)| self.sides[axis_index(fixed)][end_index(end)])
        .map(|(fixed, end)| ChartSide { fixed, end })
    }
}

/// **The sides an open section's components end on**, `[on the first
/// surface, on the second]`: some side in all, so a reader asking that
/// every side it names bounds its surface is never answered by an empty
/// list ([`Components::Reaching`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reached([ChartReach; 2]);

impl Reached {
    /// The sides `rims`, or `None` where neither names one.
    #[must_use]
    pub fn new(rims: [ChartReach; 2]) -> Option<Self> {
        rims.iter().any(|r| r.any()).then_some(Self(rims))
    }

    /// The sides on each surface, `[on the first, on the second]`.
    #[must_use]
    pub fn rims(self) -> [ChartReach; 2] {
        self.0
    }
}

/// A chart axis's index in [`ChartReach`]'s sides.
fn axis_index(axis: crate::ssi::ChartAxis) -> usize {
    match axis {
        crate::ssi::ChartAxis::U => 0,
        crate::ssi::ChartAxis::V => 1,
    }
}

/// A chart end's index in [`ChartReach`]'s sides.
fn end_index(end: crate::ssi::ChartEnd) -> usize {
    match end {
        crate::ssi::ChartEnd::Low => 0,
        crate::ssi::ChartEnd::High => 1,
    }
}

/// A component's carrier as classified.
#[derive(Clone, Debug)]
pub enum ClassCarrier<T: Real> {
    /// A closed form, the whole of a closed curve.
    Closed(Curve3<T>),
    /// A closed form over a parameter span: an arc between nodes, or a
    /// line cut by the region.
    Span {
        /// The curve.
        curve: Curve3<T>,
        /// The span of it the component is.
        span: (T, T),
    },
    /// The general rung's: marched and fitted by [`PairSection::carry`].
    General,
    /// Fitted and certified by the reading that listed it, a spline ×
    /// implicit section's whole reading, which carries it as it is: the
    /// component, or why it carries none.
    Fitted(Box<Result<CarriedComponent<T>, CarryError>>),
    /// None mints: the component is classification data, for the reason
    /// given.
    Unminted(NoCarrier),
    /// An open conic's branch whose exact arc over the region
    /// ([`crate::ConicBranch::arc_over`]) refused.
    ArcRefused {
        /// Which conic the section is.
        conic: crate::OpenConic,
        /// The arc's refusal.
        source: crate::ConicArcError,
    },
    /// The surfaces are tangent along this whole curve, which the pose
    /// reading that decided the tangency certifies ([`coaxial_tangent`]):
    /// classification data as [`NoCarrier::Tangent`] is, with its locus.
    Tangent(Curve3<T>),
    /// The surfaces touch along this arc, which ends at nodes where a
    /// branch they cross along meets it ([`shared_meridian`]). The carry
    /// lists it so that the arcs keep their places and a site on it is
    /// told from one on the branch, and marks it
    /// ([`CarriedSection::touches`]): it is no curve a result's edge is.
    Touching {
        /// The curve.
        curve: Curve3<T>,
        /// The span of it the arc is.
        span: (T, T),
    },
}

impl<T: Real> ClassCarrier<T> {
    /// Why the component mints no carrier, where it mints none: a
    /// [`Self::Tangent`] component is a tangency, which no section mints,
    /// and a [`Self::ArcRefused`] one is the open conic whose arc refused.
    #[must_use]
    pub fn unminted(&self) -> Option<NoCarrier> {
        match self {
            Self::Unminted(why) => Some(*why),
            Self::Tangent(_) => Some(NoCarrier::Tangent),
            Self::ArcRefused { conic, .. } => Some(NoCarrier::of_open_conic(*conic)),
            Self::Closed(_)
            | Self::Span { .. }
            | Self::General
            | Self::Fitted(_)
            | Self::Touching { .. } => None,
        }
    }
}

/// **Why a classified component has no carrier** ([`ClassCarrier::Unminted`],
/// [`CarryRefusal::Unminted`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::VariantArray))]
pub enum NoCarrier {
    /// The surfaces are tangent along the component or at it, a C7
    /// construction the section does not mint: its locus is
    /// [`crate::tangent_locus`]'s, or the curve a coaxial pair's
    /// component carries ([`ClassCarrier::Tangent`]).
    Tangent,
    /// The thinner cylinder touches the fatter one from inside, at a node
    /// the two lobes end at; no march that starts at a node is built.
    Pinch,
    /// A spline × implicit touch decided Zero at a critical point of the
    /// composite: the surfaces meet at one point within the band.
    Touch,
    /// A spline × implicit section leaves the wall's rectangle at a
    /// corner, within the band.
    WallRegion,
    /// A spline pair's section is a handed-in row, or leaves the domain at
    /// a handed-in corner.
    RowRegion,
    /// A cone's apex touches the other surface, the cone's form definite
    /// on its tangent plane there: an isolated point of the section.
    ApexTouch,
    /// A plane cuts a cone parallel to a generator, in a parabola, whose
    /// exact arc over the region ([`crate::ConicBranch::arc_over`]) did
    /// not mint.
    Parabola,
    /// A plane cuts both nappes of a cone, in a hyperbola, whose exact
    /// arc over the region ([`crate::ConicBranch::arc_over`]) did not
    /// mint.
    Hyperbola,
}

impl NoCarrier {
    /// **The one sentence this reason is rendered by.**
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::Tangent => {
                "the surfaces are tangent along a component of the section or at a point of it, \
                 a C7 construction the section does not mint"
            }
            Self::Pinch => {
                "the thinner wall touches the fatter one from inside, a node its two lobes end \
                 at, and no march that starts at a node is built"
            }
            Self::Touch => {
                "a touch decided Zero at a critical point of the composite: the surfaces meet at \
                 one point within the band, and no carrier is minted for it"
            }
            Self::WallRegion => {
                "a Corner region: the section leaves the wall's rectangle at a corner within the \
                 band, and no carrier is minted for it"
            }
            Self::RowRegion => {
                "a Side or Corner region of a handed-in row or corner: the section there is the \
                 row, or leaves the domain at the corner, and no carrier is minted for it"
            }
            Self::ApexTouch => {
                "a cone's apex touches the other surface at one point, an isolated point of the \
                 section, and no carrier is minted for it"
            }
            Self::Parabola => {
                "a plane cuts a cone in a parabola, whose arc through the parts' region could \
                 not be written as a curve"
            }
            Self::Hyperbola => {
                "a plane cuts a cone in a hyperbola, whose arc through the parts' region could \
                 not be written as a curve"
            }
        }
    }

    /// The reason a component on an open conic with no arc is classified
    /// by.
    #[must_use]
    pub const fn of_open_conic(conic: crate::OpenConic) -> Self {
        match conic {
            crate::OpenConic::Parabola => Self::Parabola,
            crate::OpenConic::Hyperbola => Self::Hyperbola,
        }
    }

    /// **The open conic a plane × cone component is**, where it is one
    /// ([`Self::Parabola`], [`Self::Hyperbola`]).
    #[must_use]
    pub const fn open_conic(self) -> Option<crate::OpenConic> {
        match self {
            Self::Parabola => Some(crate::OpenConic::Parabola),
            Self::Hyperbola => Some(crate::OpenConic::Hyperbola),
            Self::Tangent
            | Self::Pinch
            | Self::Touch
            | Self::WallRegion
            | Self::RowRegion
            | Self::ApexTouch => None,
        }
    }

    /// **The recourse every rendering of this reason ends with.** A
    /// tangency, an inner pinch and a touch are each a meeting the
    /// surfaces can be moved off, to cross or to part clearly.
    /// A section leaving a wall at its corner or along a handed-in row, or
    /// a plane × cone parabola or hyperbola whose arc did not mint, is one
    /// it has no carrier for
    /// yet.
    #[must_use]
    pub const fn recourse(self) -> &'static str {
        match self {
            Self::Tangent | Self::Pinch | Self::Touch | Self::ApexTouch => {
                geom_core::move_recourse!("so the surfaces clearly cross or clearly part")
            }
            Self::WallRegion | Self::RowRegion | Self::Parabola | Self::Hyperbola => {
                geom_core::NOT_YET_ENDING
            }
        }
    }
}

impl core::fmt::Display for NoCarrier {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.sentence())
    }
}

/// One connected component of a section, as classified.
#[derive(Clone, Debug)]
pub struct SectionComponent<T: Real> {
    /// A loop, a point or a curve with ends.
    pub shape: ComponentShape,
    /// Whether the arm proves it winds about each surface's carrier (it
    /// is essential there), in the order the section was asked of:
    /// `false` claims nothing, since an arm that does not read
    /// essentiality lists none. A component carried as its classification
    /// fitted it ([`ClassCarrier::Fitted`]) is listed with the winding it
    /// carries, so the certificate reads what the join does. The
    /// certificate clears a loop that winds about a surface whose face
    /// holds none that does (`topo`'s `section_cert`, W2), so a wrong claim
    /// here would pass a loop inside both faces unseen, a wrong body; a
    /// missing one only refuses. An arc that ends at nodes claims
    /// nothing here: its node-joined set, the connected component,
    /// claims it ([`PairSection::node_sets`]).
    pub winds: [bool; 2],
    /// One point of it, where the arm names one: in closed form; the
    /// meeting of a ruling that the ruling sweep chose, over a box one of
    /// each member; or a spline section's wall point with a point of the
    /// component bracketed near it ([`spline_implicit`]). A place on the
    /// component, so at the value scalar: its readers ask which side of a
    /// face, or which branch, it lies on.
    pub witness: Option<Point3<T::Value>>,
    /// **How far the witness may stand from the component**, in metres:
    /// zero for a closed form and for a chosen ruling's meeting, the
    /// bracket's bound for a spline section's.
    pub pad: f64,
    /// Its carrier.
    pub carrier: ClassCarrier<T>,
    /// **Its two cut ends**, where the ruling sweep cut it open: where it
    /// crosses the boundary of the ball the march ends at, each a point
    /// of the section in the cell of the ruling angle that isolates that
    /// crossing, within the band's escalation edge of the boundary (and
    /// its reading's own width), not guaranteed within its zero; both the
    /// ends of the one marched branch the carry reads the component on
    /// (`PairSection::ended_by`), each within the branch's pad of its end
    /// ([`PairSection::carry`]). A found place, so at the value scalar: it
    /// says which branch, and is stored nowhere.
    pub cut_ends: Option<[Point3<T::Value>; 2]>,
}

impl<T: Real> SectionComponent<T> {
    /// A component a closed form reads: its witness, where it has one,
    /// on the component.
    pub(crate) fn closed_form(
        shape: ComponentShape,
        winds: [bool; 2],
        witness: Option<Point3<T>>,
        carrier: ClassCarrier<T>,
    ) -> Self {
        Self::witnessed(shape, winds, witness.map(|w| w.projected()), carrier)
    }

    /// [`Self::closed_form`] with its witness read on the value channel,
    /// as the ruling sweep hands it out.
    pub(crate) fn witnessed(
        shape: ComponentShape,
        winds: [bool; 2],
        witness: Option<Point3<T::Value>>,
        carrier: ClassCarrier<T>,
    ) -> Self {
        Self {
            shape,
            winds,
            witness,
            pad: 0.0,
            carrier,
            cut_ends: None,
        }
    }
}

/// **A section's components, as classified** (module docs).
#[derive(Clone, Debug)]
pub enum Components<T: Real> {
    /// A closed form counts them: these, and no others. Empty is the
    /// surfaces disjoint.
    Counted(Vec<SectionComponent<T>>),
    /// No closed form counts them: they are the march's closed branches,
    /// listed by [`PairSection::carry`].
    Marched,
    /// Some component, and none closed: each is open, its ends on the
    /// sides of each surface's chart [`Reached`] names, and none is
    /// counted or listed. No component at all is an empty
    /// [`Components::Counted`]. A spline × implicit pose's regularity sweep
    /// answers it ([`spline_implicit`]); a reader that needs the list reads
    /// the pose whole ([`PairSection::read_whole`]).
    Reaching(Reached),
}

/// **The section of two distinct surfaces, classified** (module docs).
#[derive(Clone, Debug)]
pub struct PairSection<T: Real> {
    pose: PairPose<T>,
    decided: Vec<ZeroVerdict>,
    components: Components<T>,
    nodes: Vec<SectionNode<T>>,
    node_sets: Vec<NodeSet>,
    joints: Vec<SectionJoint<T>>,
    lever: geom_core::Lever<T>,
}

/// **A point of the section on the seam of a closed wall.** The wall's
/// chart has two sides there and the wall one line, so the section runs
/// on through the point and an arc's end at it is no end of the section:
/// the two arc ends that are the one point are listed joined. One arc
/// may hold both, a section that goes once round.
#[derive(Clone, Copy, Debug)]
pub struct SectionJoint<T: Real> {
    /// The point: the end on the low side of the chart, where one stands
    /// there.
    pub point: Point3<T>,
    /// The ends joined, or why they are not.
    pub joined: Result<JoinedEnds<T>, Unjoined>,
}

/// **Two arc ends that are one point of the section**
/// ([`SectionJoint`]).
#[derive(Clone, Copy, Debug)]
pub struct JoinedEnds<T: Real> {
    /// Each end: its component and the end of its span.
    pub ends: [(usize, SpanEnd); 2],
    /// The unit direction the first end leaves the point in; the second
    /// leaves in the opposite one.
    pub dir: Vec3<T>,
}

/// **Why an arc's end on a closed wall's seam is joined to no other**
/// ([`SectionJoint`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unjoined {
    /// Not exactly one end stands at the point on the seam's other side,
    /// or in the band of it.
    Partner,
    /// The two ends' directions are not decided one.
    Bend,
    /// The section leaves along the seam, or in the band of it, so the
    /// side it leaves on is not read.
    Along,
}

/// **A node-joined set of a counted section's components** (C5): arcs
/// that share nodes, which together are one connected component of the
/// section. Whether that component winds about each surface's carrier is
/// a fact about the set, not about any one arc of it, so the set claims
/// it and its arcs claim nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeSet {
    /// The arcs, by their index among the counted components.
    pub arcs: Vec<usize>,
    /// Whether the set proves it winds about each surface's carrier, in
    /// the order the section was asked of; `false` claims nothing.
    pub winds: [bool; 2],
}

/// **The node-joined sets of `listed`** ([`NodeSet`]): arcs joined where
/// they share a node, each set claiming `winds`.
pub(super) fn node_joined<T: Real>(
    listed: &[SectionComponent<T>],
    nodes: usize,
    winds: [bool; 2],
) -> Vec<NodeSet> {
    let ends = |c: &SectionComponent<T>| match c.shape {
        ComponentShape::Open { ends } => ends.nodes.nodes(),
        ComponentShape::Loop | ComponentShape::Point => [None, None],
    };
    let mut sets: Vec<NodeSet> = Vec::new();
    for node in 0..nodes {
        let arcs: Vec<usize> = (0..listed.len())
            .filter(|&i| ends(&listed[i]).contains(&Some(node)))
            .collect();
        if arcs.is_empty() {
            continue;
        }
        // Merge every set already holding one of these arcs.
        let (mut joined, rest): (Vec<NodeSet>, Vec<NodeSet>) = sets
            .into_iter()
            .partition(|set| set.arcs.iter().any(|a| arcs.contains(a)));
        let mut all: Vec<usize> = joined.drain(..).flat_map(|set| set.arcs).collect();
        all.extend(arcs);
        all.sort_unstable();
        all.dedup();
        sets = rest;
        sets.push(NodeSet { arcs: all, winds });
    }
    sets
}

/// **The pose a section was built over**, one per pair it serves.
#[derive(Clone, Debug)]
pub enum PairPose<T: Real> {
    /// Cylinder × sphere.
    CylinderSphere(CylinderSpherePose<T>),
    /// Sphere × torus.
    SphereTorus(SphereTorusPose<T>),
    /// Cylinder × torus.
    CylinderTorus(CylinderTorusPose<T>),
    /// Torus × torus.
    TorusTorus(TorusTorusPose<T>),
    /// Cone × torus, off the axis.
    ConeTorus(ConeTorusPose<T>),
    /// Plane × torus, tilted against the axis.
    PlaneTorus(PlaneTorusPose<T>),
    /// Cylinder × cylinder, either of them round or elliptic.
    CylinderCylinder(CylinderCylinderPose<T>),
    /// A cone and a cylinder.
    ConeCylinder(ConeRuledPose<T>),
    /// Two cones.
    ConeCone(ConeRuledPose<T>),
    /// A cone and a sphere, off the cone's axis.
    ConeSphere(ConeRuledPose<T>),
    /// A spline wall and an implicit surface.
    SplineImplicit(Box<SplineImplicitPose<T>>),
    /// Two spline walls.
    SplinePair(Box<SplinePairPose<T>>),
    /// Plane × sphere.
    PlaneSphere(PlaneSpherePose<T>),
    /// Plane × spheroid.
    PlaneSpheroid(PlaneSpheroidPose<T>),
    /// Sphere × sphere.
    SphereSphere(SphereSpherePose<T>),
    /// Plane × cylinder.
    PlaneCylinder(PlaneCylinderPose<T>),
    /// Plane × elliptic cylinder.
    PlaneElliptic(PlaneEllipticPose<T>),
    /// Elliptic cylinder × sphere or torus.
    EllipticMarched(EllipticMarchedPose<T>),
    /// Plane × cone.
    PlaneCone(PlaneConePose<T>),
    /// A cone pair the value reads elsewhere, listed through its door
    /// ([`ClosedDoor::on_the_value`]): a sphere or a torus on the cone's
    /// axis, or two cones of one aperture on parallel axes.
    Door(DoorPose<T>),
}

impl<T: Real> PairPose<T> {
    /// The cylinder × sphere pose, where it is one.
    pub fn cylinder_sphere(&self) -> Option<&CylinderSpherePose<T>> {
        match self {
            Self::CylinderSphere(p) => Some(p),
            Self::SphereTorus(_)
            | Self::CylinderTorus(_)
            | Self::TorusTorus(_)
            | Self::ConeTorus(_)
            | Self::PlaneTorus(_)
            | Self::CylinderCylinder(_)
            | Self::ConeCylinder(_)
            | Self::ConeCone(_)
            | Self::ConeSphere(_)
            | Self::SplineImplicit(_)
            | Self::SplinePair(_)
            | Self::PlaneSphere(_)
            | Self::PlaneSpheroid(_)
            | Self::SphereSphere(_)
            | Self::PlaneCylinder(_)
            | Self::PlaneElliptic(_)
            | Self::EllipticMarched(_)
            | Self::PlaneCone(_)
            | Self::Door(_) => None,
        }
    }
}

impl<T: Decide> PairPose<T> {
    /// **The one parallel the pose decided the two surfaces tangent
    /// along**, where it decided them coaxial: a cylinder and a sphere of
    /// one radius, or a sphere, a cylinder or a ring torus against a ring
    /// torus whose coaxial tube or wall row reads `Zero`. The same circle
    /// [`coaxial_tangent`] builds from the surfaces, read off the pose a
    /// held section already decided, and answered whether or not the
    /// section lists it: past the region the section lists no tangent
    /// circle and records no tangency (`locus_listed`), and the pose still
    /// names its parallel. `None` for every other pose.
    ///
    /// # Errors
    ///
    /// A sphere × torus or torus × torus contact whose distance from the axis is no size
    /// ([`SectionError::Size`]).
    pub fn tangent_parallel(&self) -> Result<Option<Curve3<T>>, SectionError> {
        match self {
            Self::CylinderSphere(p) => Ok(p.tangent_circle()),
            Self::SphereTorus(p) => p.tangent_parallel(),
            Self::CylinderTorus(p) => Ok(p.tangent_parallel()),
            Self::TorusTorus(p) => p.tangent_parallel(),
            _ => Ok(None),
        }
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        match self {
            Self::CylinderSphere(p) => p.operands(),
            Self::SphereTorus(p) => p.operands(),
            Self::CylinderTorus(p) => p.operands(),
            Self::TorusTorus(p) => p.operands(),
            Self::ConeTorus(p) => p.operands(),
            Self::PlaneTorus(p) => p.operands(),
            Self::CylinderCylinder(p) => p.operands(),
            Self::ConeCylinder(p) | Self::ConeCone(p) | Self::ConeSphere(p) => p.operands(),
            Self::SplineImplicit(p) => p.operands(),
            Self::SplinePair(p) => p.operands(),
            Self::PlaneSphere(p) => p.operands(),
            Self::PlaneSpheroid(p) => p.operands(),
            Self::SphereSphere(p) => p.operands(),
            Self::PlaneCylinder(p) => p.operands(),
            Self::PlaneElliptic(p) => p.operands(),
            Self::EllipticMarched(p) => p.operands(),
            Self::PlaneCone(p) => p.operands(),
            Self::Door(p) => p.operands(),
        }
    }

    /// **A ball holding the whole section**, what the march searches
    /// ([`SsiLane`]): every point of the section lies on both surfaces,
    /// so inside the ball of either that is bounded. A sphere is its own
    /// ball, and is taken where the pair has one; a ring torus lies in
    /// `|x − c| ≤ R + r` (each of its points is `r` from a core point,
    /// which is `R` from the centre), the smaller of two tori's as the
    /// pose decided it ([`TorusTorusPose::ball`]). A cylinder is
    /// unbounded along its axis, and a plane unbounded everywhere, so
    /// neither is ever the ball: two cylinders, and a plane and a
    /// cylinder, are read over the region
    /// ([`CylinderCylinderPose::region`], [`PlaneCylinderPose::region`]),
    /// which holds every section point the operation can use. Their
    /// section may be listed over a wider ball
    /// ([`CylinderCylinderPose::domain`]); this one is what a direction's
    /// angle to it is levered at.
    pub fn ball(&self) -> ExtentBall<T> {
        match self {
            Self::CylinderSphere(p) => p.ball(),
            Self::SphereTorus(p) => p.ball(),
            Self::CylinderTorus(p) => p.ball(),
            Self::TorusTorus(p) => p.ball(),
            Self::ConeTorus(p) => p.ball(),
            Self::PlaneTorus(p) => p.ball(),
            Self::CylinderCylinder(p) => p.region(),
            Self::ConeCylinder(p) | Self::ConeCone(p) => p.region(),
            Self::ConeSphere(p) => p.sphere().map_or_else(
                || unreachable!("a cone × sphere pose holds its sphere"),
                side_ball,
            ),
            Self::SplineImplicit(p) => p.ball(),
            Self::SplinePair(p) => p.ball(),
            Self::PlaneSphere(p) => p.ball(),
            Self::PlaneSpheroid(p) => p.ball(),
            Self::SphereSphere(p) => p.ball(),
            Self::PlaneCylinder(p) => p.region(),
            Self::PlaneElliptic(p) => p.region(),
            Self::EllipticMarched(p) => p.ball(),
            Self::PlaneCone(p) => p.region(),
            Self::Door(p) => p.ball(),
        }
    }

    /// **The ball the section is listed over**, which a march of it ends at: a
    /// ruled pair's own domain ([`crate::section_domain`]), and any other
    /// pair's [`Self::ball`].
    pub(crate) fn domain(&self) -> crate::SectionDomain<T> {
        match self {
            Self::CylinderCylinder(p) => p.domain(),
            Self::ConeCylinder(p) | Self::ConeCone(p) => p.domain(),
            _ => self.ball().into(),
        }
    }
}

/// **The ball of a whole carrier's cover**, where it has one: a bounded
/// side's own ball (a sphere's, [`side_ball`]), which holds every section
/// it is a side of, or a closed-form component's, the whole curve it
/// lists, read against the region.
pub(crate) fn covered_ball<T: Decide>(whole: &geom::cover::Covered<T>) -> ExtentBall<T> {
    ExtentBall::of_covered(whole.as_ref().ok())
}

/// **The ball a ruled side's sweep reads a sphere of radius `radius`
/// against** ([`CylinderSpherePose::sweep_ball`]'s docs): its cover's
/// ball widened by `max(R, 64·escalate)`.
pub(crate) fn sphere_sweep_ball<T: Decide>(
    sphere: &Surface<T>,
    radius: T,
    band: Band,
) -> ExtentBall<T> {
    let pad = radius.max(band.escalate_width().times(geom_core::lit!(64.0)).at::<T>());
    sphere.cover().map_or_else(
        |_| ExtentBall::of_covered(None),
        |cover| ExtentBall::of_cover_within(&cover, pad),
    )
}

/// [`covered_ball`] of a bounded side.
pub(crate) fn side_ball<T: Decide>(surface: &Surface<T>) -> ExtentBall<T> {
    covered_ball(&surface.cover())
}

/// **A chart lane's domain**: the cube of half-width `half_extent` about
/// `center`, its feature extent `extent`, at the standard accounting
/// floor.
fn domain_about(center: Point3<f64>, half_extent: f64, extent: f64) -> SsiDomain {
    SsiDomain {
        center,
        half_extent,
        extent,
        floor_scale: 1.0,
    }
}

/// **A whole reading's refusal as the section value's**, for both spline
/// lanes (spline × implicit, two spline walls): a tangency the reading
/// reports ([`SsiError::tangency`]: the march's transversality, a graze
/// or a side held tangent, a tangency along a handed-in row, a section
/// touching a side of two charts that nothing handed in covers) is a
/// pinch named by its decision; an escalation is the value's escalation,
/// as the analytic arms' in-band readings are, and so is a side decided
/// Zero whose neighbouring zero set is bounded in band
/// ([`SsiError::SideCoincidence`] undecided); that refusal decided Zero
/// instead is a defect `side_region` asserts against, and is
/// [`SectionError::Unaccounted`] by name; a cap of the kernel's that ran
/// out ([`SsiError::ran_out`]) is that cap
/// ([`SectionError::Spent`]); and any other refusal,
/// the reading's incapacity among them, is [`SectionError::Unaccounted`],
/// carrying its cause.
pub(crate) fn whole_reading_refused(e: SsiError) -> SectionError {
    if let Some(predicate) = e.tangency() {
        return SectionError::Pinched { predicate };
    }
    if let Some(cap) = e.ran_out() {
        return SectionError::Spent(cap);
    }
    match e {
        SsiError::Escalated { cause, .. } | SsiError::CertificateEscalated { cause, .. } => {
            SectionError::undecided_on(cause)
        }
        SsiError::SideCoincidence {
            verdict: crate::ssi::BandVerdict::Undecided(cause),
            ..
        } => SectionError::undecided_on(cause),
        defect @ SsiError::SideCoincidence {
            verdict: crate::ssi::BandVerdict::Refused(_),
            ..
        } => SectionError::Unaccounted {
            cause: defect.to_string(),
        },
        other => SectionError::Unaccounted {
            cause: other.to_string(),
        },
    }
}

/// What [`pair_section`] answers.
// The section is the variant every reader takes, read once per pair and
// matched at once; boxing it would cost each of them a deref for the
// rare `Elsewhere`.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug)]
pub enum SectionRead<T: Real> {
    /// The pair's section.
    Built(PairSection<T>),
    /// The pair's section in this pose is not built by this value: the
    /// closed form that reads it, or that none does ([`ClosedDoor`]).
    Elsewhere(ClosedDoor),
}

/// **The section of `a` and `b`** (module docs): the one dispatch on
/// kind pairs this value has, exhaustive with no wildcard arm.
///
/// # Errors
///
/// The arm's [`SectionError`]: a pose question in
/// the band ([`SectionError::Escalated`]); two tori decided one
/// ([`SectionError::CoincidentSurfaces`]), a closed-form count refused
/// ([`SectionError::Pinched`], [`SectionError::Unordered`]); a pair with
/// no bounded side asked with no `region` ([`SectionError::NoRegion`]);
/// a spline and an implicit surface asked with no `lane`
/// ([`SectionError::NoMarch`]), and with one, the pass's and the whole
/// reading's refusals, mapped by name ([`spline_implicit`]).
///
/// `region` is a ball holding every section point the reader can use:
/// the operation's (C5), the ball about the overlap of the two operands'
/// covers, padded, or a reader's own. A pair with no bounded side (two cylinders, a
/// plane and a cylinder) is read over it; a pair with a sphere or a
/// torus side is read over that side's own ball, and reads `region` only
/// to list a tangent circle or loop where it is not decided clear of it
/// (module docs, `locus_listed`). A reader that holds the region the
/// pair's own faces can share ([`pair_section_over`]) hands it as a cover
/// instead.
///
/// The section is listed over the region too; [`pair_section_listed`] lists
/// it over another ball.
///
/// `lane` is the march door: a spline wall (an approximating surface read
/// as its fit) and an implicit surface (a plane, cylinder, cone, sphere or
/// torus) are classified through it ([`spline_implicit`]), and two spline
/// walls read whole. No other pair reads it.
pub fn pair_section<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    region: Option<ExtentBall<T>>,
    lane: Option<impl SsiLaneOf<T>>,
    band: Band,
) -> Result<SectionRead<T>, SectionError> {
    let over = region.map(|ball| (crate::Reach::Ball(ball), ball.into()));
    pair_section_read(a, b, over, lane, band)
}

/// [`pair_section`], its pose levered across `region` and the section of a
/// ruled pair (two cylinders, a cone and a cylinder, two cones) listed over
/// `domain`: swept, cut and marched there ([`crate::section_domain`]). No
/// other pair reads `domain`: a tangent locus of theirs is listed by `region`,
/// and so are the circles a cone meets a coaxial cone or cylinder in, closed
/// forms that no ball cuts.
///
/// # Errors
///
/// As [`pair_section`].
pub fn pair_section_listed<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    (region, domain): (ExtentBall<T>, crate::SectionDomain<T>),
    lane: Option<impl SsiLaneOf<T>>,
    band: Band,
) -> Result<SectionRead<T>, SectionError> {
    pair_section_read(a, b, Some((crate::Reach::Ball(region), domain)), lane, band)
}

/// **[`pair_section`] over the region the pair's own faces can share**
/// (C3): `region` held as a cover, every point where a face on one
/// carrier can meet a face on the other in the operation, padded by the
/// band (the section table's door builds it, `topo`'s
/// `glue::section_door`). Each arm reads off it the bound it needs:
///
/// - levered from a foot on an axis, the cover itself
///   ([`crate::Reach::Region`]): plane × cone its window along the cone's
///   axis from its apex, so an apex no face of the pair reaches is not
///   read; two cylinders, of either kind, their window along each axis
///   ([`crate::Reach::foot_on`], [`crate::Reach::lever_from`]). Each cuts
///   its components by the cover's ball, as over a ball;
/// - every other pair that reads a region, the cover's ball
///   ([`crate::Reach::ball`]): the sphere and torus arms, which read it
///   only to list a tangent locus, and a cone and a torus, likewise.
///
/// The table hands it to every pair that [`reads_its_own_region`], whose
/// doc names the kinds it hands none yet.
///
/// # Errors
///
/// As [`pair_section`].
pub fn pair_section_over<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    region: Option<geom::cover::Cover<T>>,
    lane: Option<impl SsiLaneOf<T>>,
    band: Band,
) -> Result<SectionRead<T>, SectionError> {
    let over = region.map(|cover| {
        let reach = crate::Reach::Region(cover);
        let domain = reach.ball().into();
        (reach, domain)
    });
    pair_section_read(a, b, over, lane, band)
}

/// [`pair_section`] and [`pair_section_over`]: `region` a ball or a
/// cover ([`crate::Reach::Ball`], [`crate::Reach::Region`]), with the ball
/// that a ruled pair's section is listed over.
fn pair_section_read<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    over: Option<(crate::Reach<T>, crate::SectionDomain<T>)>,
    lane: Option<impl SsiLaneOf<T>>,
    band: Band,
) -> Result<SectionRead<T>, SectionError> {
    let (ka, kb) = (a.kind(), b.kind());
    let wrong = |expected| Err(SectionError::WrongLane { expected });
    let (region, domain) = over.unzip();
    // The region's ball, for every arm that reads a ball: a placement or
    // a cut, and the levers of the cone pairs' and the closed forms'
    // poses. The arms levered from a foot on an axis (plane × cone, two
    // cylinders, a plane and a cylinder of either kind) read the region
    // itself, a cover by its window along that axis.
    let ball = region.as_ref().map(crate::Reach::ball);
    // A ball alone (`ball_of`), or the region as handed (`whole_of`).
    let ball_of = |pair| ball.ok_or(SectionError::NoRegion { pair });
    let whole_of = |pair| region.clone().ok_or(SectionError::NoRegion { pair });
    // The ball a ruled pair's section is listed over.
    let listed_in = |pair| domain.ok_or(SectionError::NoRegion { pair });
    match arm(ka, kb) {
        Arm::CylinderSphere => match CylinderSpherePose::decide(a, b, band) {
            Some(pose) => cylinder_sphere(pose?, ball, band).map(SectionRead::Built),
            None => wrong("a cylinder and a sphere"),
        },
        Arm::SphereTorus => match SphereTorusPose::decide(a, b, band) {
            Some(pose) => torus::sphere_torus(pose?, ball, band).map(SectionRead::Built),
            None => wrong("a sphere and a torus"),
        },
        Arm::CylinderTorus => match CylinderTorusPose::decide(a, b, band) {
            Some(pose) => torus::cylinder_torus(pose?, ball, band).map(SectionRead::Built),
            None => wrong("a cylinder and a torus"),
        },
        Arm::TorusTorus => match TorusTorusPose::decide(a, b, band) {
            Some(pose) => torus::torus_torus(pose?, ball, band).map(SectionRead::Built),
            None => wrong("two tori"),
        },
        // A coaxial cone is the closed form's.
        Arm::ConeTorus => match ConeTorusPose::decide(a, b, band) {
            Some(Ok(pose)) if matches!(pose.stance(), KtStance::Coaxial { .. }) => {
                Ok(SectionRead::Elsewhere(ClosedDoor::ConeTorusCoaxial {
                    cone: cone_side(ka),
                }))
            }
            Some(pose) => cone_torus::cone_torus(pose?, ball, band).map(SectionRead::Built),
            None => wrong("a cone and a torus"),
        },
        Arm::PlaneTorus => match PlaneTorusPose::decide(a, b, band) {
            Some(pose) => plane_torus::plane_torus(pose?, ball, band).map(SectionRead::Built),
            None => wrong("a plane and a torus"),
        },
        Arm::CylinderCylinder => {
            let (reach, domain) = (
                whole_of("cylinder×cylinder")?,
                listed_in("cylinder×cylinder")?,
            );
            match CylinderCylinderPose::decide_over(a, b, &reach, domain, band) {
                Some(pose) => cylinders::cylinder_cylinder(pose?, band).map(SectionRead::Built),
                None => wrong("two cylinders"),
            }
        }
        Arm::ConeRuled => {
            const PAIR: &str = "a cone against a cylinder or a cone";
            let (region, domain) = (ball_of(PAIR)?, listed_in(PAIR)?);
            match ConeRuledPose::decide_over(a, b, region, domain, band) {
                Some(Ok(ConeRead::Pose(pose))) => {
                    cones::cone_ruled(pose, band).map(SectionRead::Built)
                }
                Some(Ok(ConeRead::Elsewhere(door))) => Ok(SectionRead::Elsewhere(door)),
                Some(Err(e)) => Err(e),
                None => wrong("a cone and a cylinder or a cone"),
            }
        }
        // A sphere on the cone's axis is the closed form's.
        Arm::ConeSphere => match ConeRuledPose::decide_sphere(a, b, band) {
            Some(Ok(ConeRead::Pose(pose))) => cones::cone_ruled(pose, band).map(SectionRead::Built),
            Some(Ok(ConeRead::Elsewhere(door))) => Ok(SectionRead::Elsewhere(door)),
            Some(Err(e)) => Err(e),
            None => wrong("a cone and a sphere"),
        },
        Arm::PlaneSphere => match PlaneSpherePose::decide(a, b, band) {
            Some(pose) => Ok(SectionRead::Built(conic_pairs::plane_sphere(pose?))),
            None => wrong("a plane and a sphere"),
        },
        Arm::PlaneSpheroid => match PlaneSpheroidPose::decide(a, b, band) {
            Some(pose) => Ok(SectionRead::Built(conic_pairs::plane_spheroid(pose?))),
            None => wrong("a plane and a spheroid"),
        },
        Arm::SphereSphere => match SphereSpherePose::decide(a, b, band) {
            Some(pose) => Ok(SectionRead::Built(conic_pairs::sphere_sphere(pose?))),
            None => wrong("two spheres"),
        },
        Arm::PlaneCylinder => {
            let reach = whole_of("plane×cylinder")?;
            match PlaneCylinderPose::decide(a, b, &reach, band) {
                Some(pose) => Ok(SectionRead::Built(conic_pairs::plane_cylinder(pose?, band))),
                None => wrong("a plane and a cylinder"),
            }
        }
        Arm::PlaneElliptic => {
            let reach = whole_of("plane×elliptic cylinder")?;
            match PlaneEllipticPose::decide(a, b, &reach, band) {
                Some(pose) => Ok(SectionRead::Built(conic_pairs::plane_elliptic(pose?, band))),
                None => wrong("a plane and an elliptic cylinder"),
            }
        }
        Arm::EllipticMarched => match EllipticMarchedPose::of(a, b) {
            Some(pose) => Ok(SectionRead::Built(elliptic_marched::elliptic_marched(pose))),
            None => wrong("an elliptic cylinder and a sphere or a torus"),
        },
        Arm::SplineImplicit => {
            spline_implicit::classified(a, b, lane, band).map(SectionRead::Built)
        }
        Arm::SplinePair => {
            spline_pair::classified(a, b, spline_pair::KnownPair::default(), lane, band)
                .map(SectionRead::Built)
        }
        Arm::PlanePlane => Ok(SectionRead::Elsewhere(ClosedDoor::PlanePlane)),
        Arm::PlaneCone => {
            let reach = whole_of("plane×cone")?;
            match PlaneConePose::decide(a, b, reach, band) {
                Some(pose) => plane_cone::plane_cone(pose?, band).map(SectionRead::Built),
                None => wrong("a plane and a cone"),
            }
        }
        Arm::Unlaned(which) => Ok(SectionRead::Elsewhere(ClosedDoor::Unclassified {
            which,
            why: route(ka, kb).note,
        })),
    }
}

/// Which side of a cone pair the cone stands on, `ka` the first kind.
fn cone_side(ka: SurfaceKind) -> PairSide {
    if ka == SurfaceKind::Cone {
        PairSide::First
    } else {
        PairSide::Second
    }
}

/// **The value's arm for a kind pair**: the one dispatch on kinds, which
/// [`pair_section`] reads and [`serves`] answers from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    CylinderSphere,
    SphereTorus,
    CylinderTorus,
    TorusTorus,
    ConeTorus,
    PlaneTorus,
    CylinderCylinder,
    ConeRuled,
    ConeSphere,
    PlaneSphere,
    PlaneSpheroid,
    SphereSphere,
    PlaneCylinder,
    PlaneElliptic,
    EllipticMarched,
    SplineImplicit,
    SplinePair,
    /// Two planes, the value's door elsewhere ([`ClosedDoor::PlanePlane`]).
    PlanePlane,
    PlaneCone,
    /// A pair no section lane reads, named ([`ClosedDoor::Unclassified`]).
    Unlaned(&'static str),
}

/// [`Arm`] by kinds, exhaustive with no wildcard arm, so a kind added to
/// [`SurfaceKind`] is a compile-time visit here as it is at [`route`].
fn arm(ka: SurfaceKind, kb: SurfaceKind) -> Arm {
    use SurfaceKind::{
        Approx, Cone, Cylinder, EllipticCylinder, Nurbs, Plane, Sphere, Spheroid, Spindle, Torus,
    };
    match (ka, kb) {
        (Cylinder, Sphere) | (Sphere, Cylinder) => Arm::CylinderSphere,
        (Sphere, Torus) | (Torus, Sphere) => Arm::SphereTorus,
        (Cylinder, Torus) | (Torus, Cylinder) => Arm::CylinderTorus,
        (Torus, Torus) => Arm::TorusTorus,
        (Cone, Torus) | (Torus, Cone) => Arm::ConeTorus,
        (Plane, Torus) | (Torus, Plane) => Arm::PlaneTorus,
        (Cylinder | EllipticCylinder, Cylinder | EllipticCylinder) => Arm::CylinderCylinder,
        (Cone, Cylinder | EllipticCylinder | Cone) | (Cylinder | EllipticCylinder, Cone) => {
            Arm::ConeRuled
        }
        (Cone, Sphere) | (Sphere, Cone) => Arm::ConeSphere,
        (Plane, Sphere) | (Sphere, Plane) => Arm::PlaneSphere,
        (Plane, Spheroid) | (Spheroid, Plane) => Arm::PlaneSpheroid,
        (Sphere, Sphere) => Arm::SphereSphere,
        (Plane, Cylinder) | (Cylinder, Plane) => Arm::PlaneCylinder,
        (Plane | Cylinder | Cone | Sphere | Torus, Nurbs | Approx)
        | (Nurbs | Approx, Plane | Cylinder | Cone | Sphere | Torus) => Arm::SplineImplicit,
        (Nurbs | Approx, Nurbs | Approx) => Arm::SplinePair,
        (Plane, Plane) => Arm::PlanePlane,
        (Plane, Cone) | (Cone, Plane) => Arm::PlaneCone,
        (Spindle, Plane | Cylinder | Cone | Sphere | Torus | Spindle | Nurbs | Approx)
        | (Plane | Cylinder | Cone | Sphere | Torus | Nurbs | Approx, Spindle) => {
            Arm::Unlaned("spindle×any")
        }
        (Plane, EllipticCylinder) | (EllipticCylinder, Plane) => Arm::PlaneElliptic,
        (EllipticCylinder, Sphere | Torus) | (Sphere | Torus, EllipticCylinder) => {
            Arm::EllipticMarched
        }
        (EllipticCylinder, Spheroid | Spindle | Nurbs | Approx)
        | (Spheroid | Spindle | Nurbs | Approx, EllipticCylinder) => {
            Arm::Unlaned("elliptic cylinder×curved")
        }
        (Spheroid, Cylinder | Cone | Sphere | Spheroid | Torus | Spindle | Nurbs | Approx)
        | (Cylinder | Cone | Sphere | Torus | Spindle | Nurbs | Approx, Spheroid) => {
            Arm::Unlaned("spheroid×curved")
        }
    }
}

/// **[`pair_section`] of two spline walls with rows and corners handed in
/// as known** ([`spline_pair`], [`crate::ssi::Section::of_known`]), each
/// in the order `a`, `b`: the door the interior-loop guard reads a pair
/// of spline faces through, the rows and vertices they share handed in.
///
/// # Errors
///
/// As [`pair_section`] on two spline walls.
pub fn spline_pair_section<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    known: spline_pair::KnownPair<T>,
    lane: Option<impl SsiLaneOf<T>>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    spline_pair::classified(a, b, known, lane, band)
}

/// **Whether the value builds the section of kinds `a` and `b` by
/// classification** — the filter a reader scanning many pairs applies
/// before it asks [`pair_section`], read off the one dispatch
/// [`pair_section`] reads ([`arm`]), so not a second spelling of it
/// (`work/sect/the-c5-kind-dispatch-is-spelled-twice.md`). A pair with a
/// spline side is not among them, whether against an implicit surface
/// or another spline: its section is a whole reading, read per pair
/// through [`pair_section`]'s march door ([`spline_pair_section`] where
/// rows are handed in) by the reader that asks it ([`builds`]). A
/// cone against a torus is among them, though its coaxial pose is read
/// elsewhere ([`ConeTorusPose`]), as a sphere on a cone's axis and two
/// cones of one aperture on parallel axes are, so a reader of a served
/// pair still meets `Elsewhere` there; those three doors list their
/// components on the value for a reader that carries them
/// ([`ClosedDoor::on_the_value`]).
#[must_use]
pub fn serves(a: SurfaceKind, b: SurfaceKind) -> bool {
    match arm(a, b) {
        Arm::CylinderSphere
        | Arm::SphereTorus
        | Arm::CylinderTorus
        | Arm::TorusTorus
        | Arm::ConeTorus
        | Arm::PlaneTorus
        | Arm::CylinderCylinder
        | Arm::PlaneSphere
        | Arm::PlaneSpheroid
        | Arm::SphereSphere
        | Arm::PlaneCylinder
        | Arm::PlaneElliptic
        | Arm::EllipticMarched
        | Arm::PlaneCone
        | Arm::ConeRuled
        | Arm::ConeSphere => true,
        Arm::SplineImplicit | Arm::SplinePair | Arm::PlanePlane | Arm::Unlaned(_) => false,
    }
}

/// **A ball that holds the whole section of two ruled walls**, each a
/// cylinder of either kind or a cone, where the section is bounded; `None`
/// for any other pair, and where it is not read as bounded over `reach`.
///
/// A section runs off without bound only along a direction that a ruling of
/// each wall has. Two cylinders have none where their axes cross, and lie
/// in the ball of their two slabs
/// ([`ExtentBall::of_crossing_cylinders`]). With a cone, the least angle `δ`
/// between a ruling of the one and a ruling of the other bounds how far from
/// the cone's apex they meet ([`cones::whole_ball`]).
///
/// A reader that asks for a loop of the section reads it over this ball, and
/// no loop is then cut. It is a quarter wider than what it holds, so the
/// section stands clear of its edge.
#[must_use]
pub fn whole_section_ball<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    reach: &crate::Reach<T>,
    band: Band,
) -> Option<ExtentBall<T>> {
    let ball = match arm(a.kind(), b.kind()) {
        Arm::CylinderCylinder => cylinders::whole_ball(a, b, reach, band),
        Arm::ConeRuled => cones::whole_ball(a, b, reach, band),
        _ => None,
    }?;
    Some(ball.widened(T::from_f64(1.25)))
}

/// **Whether the section of kinds `a` and `b` is read across the region
/// its reader hands**, read off the one dispatch ([`arm`]): a pair with no
/// bounded side, a plane, cylinder or cone against another (the value's
/// two cylinders, plane and cylinder, plane and cone, and cone pairs). A pair with a sphere or a torus side
/// is read over that side's own ball, plane × plane over its line, and a
/// spline pair over its knot rectangle, none of them across the region.
#[must_use]
pub fn reads_region(a: SurfaceKind, b: SurfaceKind) -> bool {
    match arm(a, b) {
        // Kept by hand beside the dispatch it mirrors: the arms that
        // refuse without a region in `pair_section_read` (`ball_of`,
        // `whole_of`: cylinder×cylinder, a cone against a cylinder or a
        // cone, plane×cylinder of either kind, plane×cone). An arm that
        // starts or stops reading the region changes its row here.
        Arm::CylinderCylinder
        | Arm::ConeRuled
        | Arm::PlaneCylinder
        | Arm::PlaneElliptic
        | Arm::PlaneCone => true,
        Arm::CylinderSphere
        | Arm::SphereTorus
        | Arm::CylinderTorus
        | Arm::TorusTorus
        | Arm::ConeTorus
        | Arm::PlaneTorus
        | Arm::EllipticMarched
        | Arm::ConeSphere
        | Arm::PlaneSphere
        | Arm::PlaneSpheroid
        | Arm::SphereSphere
        | Arm::SplineImplicit
        | Arm::SplinePair
        | Arm::PlanePlane
        | Arm::Unlaned(_) => false,
    }
}

/// **Whether [`pair_section`] builds the section of kinds `a` and `b` at
/// all**: by classification ([`serves`]), or through its march door, a
/// spline wall against an implicit surface ([`SplineImplicitPose`]) or
/// another spline wall ([`SplinePairPose`]), whose section is read whole
/// with the rows and corners the two share handed in
/// ([`spline_pair_section`]). Read off the one dispatch ([`arm`]).
#[must_use]
pub fn builds(a: SurfaceKind, b: SurfaceKind) -> bool {
    serves(a, b) || matches!(arm(a, b), Arm::SplineImplicit | Arm::SplinePair)
}

/// **Whether a pair of kinds `a` and `b` is traced in ℝ³** (C3): each
/// side enters the section through its implicit residual where the ℝ³
/// tube and exhaustion enclose it
/// ([`crate::ssi::enclose::has_implicit_enclosure`]: a plane, a
/// cylinder of either kind, a sphere, a cone, a torus), else through its chart. So
/// "traced in ℝ³" means exactly that both sides have a residual
/// enclosure, and the roster is read from there rather than kept here:
/// a kind gains the region the day it gains its enclosure, and not
/// before (a spindle sheet, enclosed by neither, is traced by neither).
/// Only such a pair is read over a region (C3); a chart side's
/// knot rectangle bounds the pair, and the region never cuts it.
#[must_use]
pub fn traced_in_r3(a: SurfaceKind, b: SurfaceKind) -> bool {
    use crate::ssi::enclose::has_implicit_enclosure;
    has_implicit_enclosure(a) && has_implicit_enclosure(b)
}

/// **Whether a pair of kinds `a` and `b` is read over the region its own
/// faces can share** (C3, [`pair_section_over`]): every pair traced in
/// ℝ³ ([`traced_in_r3`]) but one kind, each arm reading off that region
/// the bound it needs ([`pair_section_over`]). A pair with a chart side
/// is bounded by its knot rectangle instead, and no region cuts it.
///
/// The cone pairs, a cone against a cylinder of either kind or another
/// cone ([`ConeRuledPose`]), are read over the operation's region for now:
/// they read a region only as a ball, and over their own a cylinder
/// resting on a cone's apex escalates and a cone × cone build is lost
/// (`work/sectcone/the-cone-pairs-decide-their-apex-where-no-face-holds-it.md`).
///
/// A plane and a cylinder of either kind read their own region's cover by
/// its window along the wall's axis. The tilted conic is anchored at that
/// window's middle ([`crate::plane_cylinder_section`]), so another region
/// starts the same closed curve elsewhere, and the tilt row's lever is
/// read from there: the pair's own, which may be longer or shorter than
/// the operation's was. `topo`'s Boolean reads both sides of a whole
/// turn's seam, so what it reads of a closed edge does not turn on where
/// the curve starts.
#[must_use]
pub fn reads_its_own_region(a: SurfaceKind, b: SurfaceKind) -> bool {
    traced_in_r3(a, b) && !matches!(arm(a, b), Arm::ConeRuled)
}

impl<T: Decide> CylinderSpherePose<T> {
    /// **A circle about the shared axis at `center`**: on the cylinder's
    /// own frame, whose axis and seam the pose holds, moved there, so
    /// nothing is decided or re-squared, of the cylinder's radius.
    fn circle_at(&self, center: Point3<T>) -> Curve3<T> {
        let Surface::Cylinder { frame, radius } = self.cylinder else {
            unreachable!("a cylinder × sphere pose holds its cylinder")
        };
        Curve3::Circle(geom::Circle::new(frame.with_origin(center), radius.size()))
    }

    /// The margins that decided [`Self::tangent_circle`]: the
    /// coaxiality's and the wall reach's Zero, jointly.
    fn tangent_margin(&self) -> Option<MarginDiag> {
        match self.stance {
            CsStance::Coaxial { coaxial, wall } if wall.sign == Sign::Zero => {
                Some(coaxial.jointly(wall.margin))
            }
            _ => None,
        }
    }

    /// The coaxial pose's tangent circle, the sphere's equator, where the
    /// wall reach decided `Zero`; `None` for every other pose.
    fn tangent_circle(&self) -> Option<Curve3<T>> {
        match self.stance {
            CsStance::Coaxial { wall, .. } if wall.sign == Sign::Zero => {
                Some(self.circle_at(self.center))
            }
            _ => None,
        }
    }
}

/// **The cylinder × sphere arm over its decided pose**, read over the
/// sphere's own ball: every component is listed whatever the region but
/// the tangent ones, the coaxial pose's tangent circle and the far
/// ruling's figure-eight, which are listed, and their tangency stands
/// among the verdicts, only where `region` is not decided clear of them
/// ([`locus_listed`], [`PairSection::decided`]).
fn cylinder_sphere<T: Decide>(
    pose: CylinderSpherePose<T>,
    region: Option<ExtentBall<T>>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    // `winds` is read in the order the pose was asked of.
    let order = |on_cylinder: bool, on_sphere: bool| {
        if pose.cylinder_first {
            [on_cylinder, on_sphere]
        } else {
            [on_sphere, on_cylinder]
        }
    };
    let mut decided = Vec::new();
    let circle = |station: T| pose.circle_at(pose.center + pose.axis * station);
    let ring = |carrier| {
        SectionComponent::closed_form(ComponentShape::Loop, order(true, false), None, carrier)
    };
    // Each arm answers its components beside whether its tangent locus,
    // where the pose stands on one, is listed: a tangent component past
    // the region is none of the section's (`listed_locus`).
    let (components, listed) = match pose.stance {
        CsStance::Coaxial { coaxial, wall } => {
            decided.push(ZeroVerdict {
                decision: SectionDecision::Coincidence(Coincident::CylinderSphere),
                margin: coaxial,
            });
            match wall.sign {
                // Both factors are definitely positive: `R − r` by the
                // reach, `R + r` as the sum of two guarded radii. The
                // factored form keeps an interval evaluation tight.
                Sign::Positive => {
                    let station = ((pose.big_r - pose.r) * (pose.big_r + pose.r)).sqrt();
                    (
                        vec![
                            ring(ClassCarrier::Closed(circle(station))),
                            ring(ClassCarrier::Closed(circle(T::zero() - station))),
                        ],
                        true,
                    )
                }
                Sign::Zero => {
                    let equator = circle(T::zero());
                    listed_locus(region, cylinders::closed_form_ball(&equator), band, || {
                        ring(ClassCarrier::Tangent(equator))
                    })
                }
                Sign::Negative => (Vec::new(), true),
            }
        }
        CsStance::Apart { toward, near, far } => match (near.sign, far.map(|f| f.sign)) {
            (Sign::Negative, _) => (Vec::new(), true),
            (Sign::Zero, _) => (
                vec![SectionComponent::closed_form(
                    ComponentShape::Point,
                    [false, false],
                    Some(pose.nearest_ruling(toward)),
                    ClassCarrier::Unminted(NoCarrier::Tangent),
                )],
                true,
            ),
            // One loop, or two past the far ruling: the ruling sweep
            // counts them and witnesses each. The sphere's ball holds the
            // section, so a swept component with a cut end is a sweep
            // that disagrees with the pose.
            (Sign::Positive, Some(Sign::Negative | Sign::Positive)) => {
                let ruled = pose.ruled().unwrap_or_else(|| {
                    unreachable!("an off-axis stance's pose reads its ruled side")
                });
                let swept =
                    ruling::sweep(&ruled.projected(), pose.sweep_ball(band).projected(), band)?;
                debug_assert_eq!(
                    swept.loops,
                    if far.map(|f| f.sign) == Some(Sign::Positive) {
                        2
                    } else {
                        1
                    },
                    "the ruling sweep's arcs of a positive discriminant are the loops the \
                     pose's far reach counts: one arc bounded by two branch points where the \
                     sphere crosses the wall in one loop, the whole turn past the far ruling"
                );
                let loops = swept
                    .components
                    .into_iter()
                    .map(|c| match c.cut_ends() {
                        Some(_) => Err(SectionError::Unaccounted {
                            cause: "the ruling sweep cut a cylinder × sphere component, \
                                    which the sphere's own ball holds whole"
                                .to_owned(),
                        }),
                        None => Ok(SectionComponent::witnessed(
                            ComponentShape::Loop,
                            order(c.encircles, false),
                            Some(c.witness),
                            ClassCarrier::General,
                        )),
                    })
                    .collect::<Result<_, _>>()?;
                (loops, true)
            }
            // The figure-eight through the far ruling's node, witnessed on
            // the ruling nearest the centre, `√((R − |d − r|)(R + |d − r|))`
            // above the foot.
            // The loop lies on the sphere, so its ball is the sphere's.
            (Sign::Positive, Some(Sign::Zero)) => {
                let q = (pose.offset - pose.r).abs();
                let t = ((pose.big_r - q) * (pose.big_r + q)).sqrt();
                listed_locus(region, pose.ball(), band, || {
                    SectionComponent::closed_form(
                        ComponentShape::Loop,
                        [false, false],
                        Some(pose.nearest_ruling(toward) + pose.axis * t),
                        ClassCarrier::Unminted(NoCarrier::Tangent),
                    )
                })
            }
            (Sign::Positive, None) => unreachable!(
                "the pose reads the far reach wherever the near reach is positive \
                 (`CylinderSpherePose::decide_stance`)"
            ),
        },
    };
    decided.extend(where_reached(pose.tangency(), listed));
    Ok(PairSection {
        lever: crate::uniform_curvature_arm(&pose.cylinder),
        pose: PairPose::CylinderSphere(pose),
        decided,
        components: Components::Counted(components),
        nodes: Vec::new(),
        node_sets: Vec::new(),
        joints: Vec::new(),
    })
}

/// The desync of a component whose tube pads no band, read by the carry
/// ([`CarryError::Desync`]) and by a site ([`SiteRefusal::Desync`]).
const TUBE_PADS_NO_BAND: &str = "a component's tube pads no band";

/// **Why a site has no component of its section**, or more than one.
///
/// A narrowing of [`CarryError`]: each arm is one of its arms
/// (`From<SiteRefusal> for CarryError`), and the carry's own refusals
/// ([`CarryRefusal`]'s other arms) are not among them. It is a type of
/// its own for the site's readers in `topo`, which map exactly these
/// three into their own sorts and must not be handed a march, a lane or
/// a seat refusal no site makes: `chord_join`'s
/// `From<(FaceKey, SiteRefusal)> for JoinError`, `boolean::join`'s
/// `site_refusal`, and `boolean::section_table`'s `FootRefusal::Site`.
#[derive(Clone, Debug, PartialEq)]
pub enum SiteRefusal {
    /// The reading in the band or poisoned.
    Escalated(SiteMargin),
    /// The site lies on no component, or on two: the site was not read
    /// from this section.
    Desync(&'static str),
    /// A spline component's piece walk could not run: not a fault. It
    /// stands as the walk's refusal does
    /// ([`geom::PieceWalkRefusal::refusal`]): unsettled past its budget,
    /// a limit where the spline bounds no speed.
    Unwalked(geom::PieceWalkRefusal),
}

/// **What a site's reading left undecided** ([`SiteRefusal::Escalated`]):
/// the reading, and which of a consumer's questions it answers. Only this
/// crate builds one, from a reading of a site against its section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteMargin {
    reading: Indeterminate,
    about: SiteQuestion,
}

/// What an undecided site reading is about, for a consumer that asks its
/// own question of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteQuestion {
    /// The site's gap off its component's carrier (`geom::CarrierRead::Gap`).
    CarrierGap,
    /// Anything else of where the site stands on its section.
    Place,
}

impl SiteMargin {
    /// The undecided reading.
    #[must_use]
    pub const fn reading(&self) -> Indeterminate {
        self.reading
    }

    /// What it is about.
    #[must_use]
    pub const fn about(&self) -> SiteQuestion {
        self.about
    }

    /// A margin a row states.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub const fn fixture(reading: Indeterminate, about: SiteQuestion) -> Self {
        Self { reading, about }
    }
}

/// Reads as the reading it holds.
impl core::ops::Deref for SiteMargin {
    type Target = Indeterminate;

    fn deref(&self) -> &Indeterminate {
        &self.reading
    }
}

impl SiteRefusal {
    /// The refusal of a site whose place an undecided reading leaves open.
    const fn undecided(reading: Indeterminate) -> Self {
        Self::Escalated(SiteMargin {
            reading,
            about: SiteQuestion::Place,
        })
    }
}

impl From<SiteRefusal> for CarryError {
    fn from(refusal: SiteRefusal) -> Self {
        match refusal {
            SiteRefusal::Escalated(margin) => Self::undecided(margin.reading()),
            SiteRefusal::Desync(what) => Self::Desync(what),
            SiteRefusal::Unwalked(why) => Self::Refused(CarryRefusal::Unwalked(why)),
        }
    }
}

impl SiteRefusal {
    /// The refusal of a site read against its component's carrier. No
    /// public `From`: that would let any crate fill the margin.
    fn on_carrier(refusal: geom::CarrierRefusal) -> Self {
        use geom::{CarrierEscalation, CarrierRefusal};
        match refusal {
            CarrierRefusal::Escalated(CarrierEscalation::Gap(reading)) => {
                Self::Escalated(SiteMargin {
                    reading,
                    about: SiteQuestion::CarrierGap,
                })
            }
            CarrierRefusal::Escalated(
                CarrierEscalation::InBand(reading) | CarrierEscalation::Straddle(reading),
            ) => Self::undecided(reading),
            CarrierRefusal::Unwalked(why) => Self::Unwalked(why),
        }
    }
}

impl PairSection<f64> {
    /// **A section read about `grid`, written back to `world`**
    /// (`ssi::pose`, the write-back rule), the pose it was asked of: every
    /// point it holds (each component's witness, cut ends, carrier, cell
    /// and run boxes, each node's point) put on the world's grid about the
    /// anchor before it was certified, and moved back here exactly, and
    /// the carried witnesses read on the world carriers. Its directions,
    /// distances, chart data, verdicts and counts a translation leaves
    /// alone; its lever is the world pose's. A spline × implicit pose's
    /// pass is carried on `world`, its key the re-posed reading's, which
    /// the whole reading runs on again. A carried component's proof moves
    /// with its carrier ([`LocusCertificate::chart_proof_moved`]), between
    /// the one of `pairs` that it names, as it stands in the world, in the
    /// search's order.
    ///
    /// # Errors
    ///
    /// The refusal of a carried component whose proof does not move exactly
    /// ([`crate::ssi::pose::PROOF_NOT_MOVED`]), mapped as the whole
    /// reading's ([`whole_reading_refused`]).
    pub(super) fn written_back(
        self,
        world: PairPose<f64>,
        pairs: &[[Surface<f64>; 2]],
        grid: crate::ssi::pose::Anchor,
    ) -> Result<Self, SectionError> {
        let world = match (world, &self.pose) {
            (PairPose::SplineImplicit(mut w), PairPose::SplineImplicit(posed)) => {
                w.pass = posed.pass.clone();
                PairPose::SplineImplicit(w)
            }
            (w @ PairPose::SplinePair(_), PairPose::SplinePair(_)) => w,
            _ => unreachable!("a spline pose is written back to its own kind"),
        };
        let point = |p: Point3<f64>| grid.written_back(p);
        let corner = |c: [f64; 3]| point(Point3::from_array(c)).to_array();
        let carried = |c: CarriedComponent<f64>| -> Result<_, SectionError> {
            let locus = c
                .certificate
                .as_ref()
                .and_then(|held| {
                    pairs
                        .iter()
                        .find_map(|pair| held.chart_proof_moved(grid, pair.clone()))
                })
                .ok_or(SsiError::UnsupportedCertificate {
                    what: crate::ssi::pose::PROOF_NOT_MOVED,
                })
                .map_err(whole_reading_refused)?;
            let carrier = locus.carrier().clone();
            let witness = carrier.mid_point(c.span.0, c.span.1);
            Ok(CarriedComponent {
                carrier: StatedCurve::new(carrier),
                witness,
                certificate: Some(locus),
                boxes: c
                    .boxes
                    .into_iter()
                    .map(|b| PadBox {
                        lo: corner(b.lo),
                        hi: corner(b.hi),
                        ..b
                    })
                    .collect(),
                runs: c
                    .runs
                    .into_iter()
                    .map(|r| TubeRun {
                        lo: corner(r.lo),
                        hi: corner(r.hi),
                        ..r
                    })
                    .collect(),
                ..c
            })
        };
        let component = |c: SectionComponent<f64>| -> Result<_, SectionError> {
            Ok(SectionComponent {
                witness: c.witness.map(point),
                cut_ends: match c.cut_ends {
                    None => None,
                    Some(_) => unreachable!(
                        "a spline section is no ruling sweep's, which alone lists cut ends"
                    ),
                },
                carrier: match c.carrier {
                    ClassCarrier::Fitted(f) => ClassCarrier::Fitted(Box::new(match *f {
                        Ok(c) => Ok(carried(c)?),
                        Err(unminted) => Err(unminted),
                    })),
                    c @ (ClassCarrier::General | ClassCarrier::Unminted(_)) => c,
                    ClassCarrier::Closed(_)
                    | ClassCarrier::Span { .. }
                    | ClassCarrier::ArcRefused { .. }
                    | ClassCarrier::Touching { .. }
                    | ClassCarrier::Tangent(_) => {
                        unreachable!("a spline × implicit section lists no closed form")
                    }
                },
                ..c
            })
        };
        let components = match self.components {
            Components::Counted(listed) => Components::Counted(
                listed
                    .into_iter()
                    .map(component)
                    .collect::<Result<_, _>>()?,
            ),
            c @ (Components::Marched | Components::Reaching(_)) => c,
        };
        Ok(Self {
            lever: world.ball().lever(),
            pose: world,
            components,
            nodes: self
                .nodes
                .into_iter()
                .map(|n| SectionNode {
                    point: point(n.point),
                    ..n
                })
                .collect(),
            ..self
        })
    }

    /// **The section with each carried proof naming `plane`**, the plane it
    /// was asked of, where the search read it from another origin
    /// ([`LocusCertificate::naming`]); a proof that cannot is kept as it is,
    /// and covers what it read.
    pub(super) fn naming(mut self, plane: &Surface<f64>, band: Band) -> Self {
        if let Components::Counted(listed) = &mut self.components {
            for component in listed {
                if let ClassCarrier::Fitted(fitted) = &mut component.carrier
                    && let Ok(carried) = &mut **fitted
                    && let Some(named) =
                        (carried.certificate.as_ref()).and_then(|c| c.naming(plane, band))
                {
                    carried.certificate = Some(named);
                }
            }
        }
        self
    }
}

impl<T: Decide> PairSection<T> {
    /// The pose the arm decided.
    pub fn pose(&self) -> &PairPose<T> {
        &self.pose
    }

    /// Every `Zero` verdict that chose the arm, less a tangency whose
    /// locus the arm does not list because the region is decided clear of
    /// it: the locus itself where the arm lists over the region, or the
    /// ball that holds it where the arm lists over a bounded side's ball
    /// (`locus_listed`; module docs).
    pub fn decided(&self) -> &[ZeroVerdict] {
        &self.decided
    }

    /// **Whether a pole of the pair's spline wall is on its plane**: the
    /// section is then whole lines of the wall's chart that end at the pole, or
    /// the pole alone (`spline_implicit::pole_lines`).
    pub fn through_a_pole(&self) -> bool {
        matches!(&self.pose, PairPose::SplineImplicit(pose) if pose.through_a_pole())
    }

    /// The components, as classified.
    pub fn components(&self) -> &Components<T> {
        &self.components
    }

    /// **The lever a direction's angle to the section is read at**
    /// ([`CarriedSection::lever`]).
    pub fn lever(&self) -> geom_core::Lever<T> {
        self.lever
    }

    /// **The nodes the value lists** (C5, [`SectionNode`]): points where
    /// branches of the section cross, each decided on the pose as a `Zero`
    /// tangency whose section still has carriers, or a cone's apex on the
    /// other surface, listed where the domain holds it. An open component
    /// names the ones it ends at ([`ComponentEnds::nodes`]).
    pub fn nodes(&self) -> &[SectionNode<T>] {
        &self.nodes
    }

    /// **The node-joined sets of the counted components** ([`NodeSet`]):
    /// every arc that ends at a node is in exactly one.
    pub fn node_sets(&self) -> &[NodeSet] {
        &self.node_sets
    }

    /// **The section's points on the seams of a closed wall**
    /// ([`SectionJoint`]).
    pub fn joints(&self) -> &[SectionJoint<T>] {
        &self.joints
    }

    /// The components a closed form counts, where one does.
    pub fn counted(&self) -> Option<&[SectionComponent<T>]> {
        match &self.components {
            Components::Counted(listed) => Some(listed),
            Components::Marched | Components::Reaching(_) => None,
        }
    }

    /// **The march's seeds a counted section states**: its general
    /// components' witnesses, each a point of its component.
    pub fn seeds(&self) -> Vec<Point3<T::Value>> {
        self.counted()
            .into_iter()
            .flatten()
            .filter(|c| matches!(c.carrier, ClassCarrier::General))
            .filter_map(|c| c.witness)
            .collect()
    }

    /// The coincidence among [`Self::decided`], where the arm stands on
    /// one, with its margin: the record its consumer keeps.
    pub fn coincidence(&self) -> Option<(Coincident, MarginDiag)> {
        self.decided.iter().find_map(|z| match z.decision {
            SectionDecision::Coincidence(c) => Some((c, z.margin)),
            SectionDecision::Tangency(_) => None,
        })
    }

    /// Every coincidence among [`Self::decided`], with its margin: a
    /// node pose of two cylinders stands on two.
    pub fn coincidences(&self) -> impl Iterator<Item = (Coincident, MarginDiag)> + '_ {
        self.decided.iter().filter_map(|z| match z.decision {
            SectionDecision::Coincidence(c) => Some((c, z.margin)),
            SectionDecision::Tangency(_) => None,
        })
    }

    /// The tangency among [`Self::decided`], where the arm stands on one
    /// and the region reaches its locus.
    pub fn tangency(&self) -> Option<ZeroVerdict> {
        self.decided
            .iter()
            .copied()
            .find(|z| z.decision.kind() == ZeroKind::Tangency)
    }

    /// **The section carried** (module docs): every component holding a
    /// carrier. Marched, the components are the march's closed branches,
    /// in the march's order. Counted, they are the classification's, in
    /// its order: a closed form as classified, the general rung's
    /// marched, the march's branches matched to them ([`Self::matched`]),
    /// and a whole reading's as it fitted them ([`ClassCarrier::Fitted`]).
    /// A section whose classification reaches is carried from its whole
    /// reading ([`Self::read_whole`]), never from the classification.
    ///
    /// # Errors
    ///
    /// [`CarryError`].
    pub fn carry(
        &self,
        lane: Option<impl SsiLaneOf<T>>,
        band: Band,
    ) -> Result<CarriedSection<T>, CarryError>
    where
        T: geom::StoresFoot + Decide<Value: geom::StoresFoot>,
    {
        let marched = || {
            let lane = lane.ok_or(CarryError::Refused(CarryRefusal::NoLane {
                scalar: T::NAME,
            }))?;
            lane.march(self, band)
        };
        self.listed(marched, band)
    }

    /// **The section read whole, where its classification lists no
    /// component** ([`Components::Reaching`]): the pose's whole reading
    /// through `lane`, every component listed. Any other section is
    /// already its listing.
    ///
    /// # Errors
    ///
    /// [`SectionError::NoMarch`] with no `lane`, and the whole reading's
    /// refusal ([`spline_implicit`]).
    pub fn read_whole(
        &self,
        lane: Option<impl SsiLaneOf<T>>,
        band: Band,
    ) -> Result<Self, SectionError> {
        if !matches!(self.components, Components::Reaching(_)) {
            return Ok(self.clone());
        }
        let PairPose::SplineImplicit(pose) = &self.pose else {
            unreachable!("only a spline × implicit pose's classification reaches")
        };
        let lane = lane.ok_or(SectionError::NoMarch { scalar: T::NAME })?;
        lane.whole(pose, band)
    }

    /// **The components listed from the march's branches** as
    /// [`Self::carry`] lists them, `branches` asked for only where a
    /// component is the general rung's.
    fn listed(
        &self,
        branches: impl FnOnce() -> Marched<T>,
        band: Band,
    ) -> Result<CarriedSection<T>, CarryError>
    where
        T: geom::StoresFoot + Decide<Value: geom::StoresFoot>,
    {
        let components = match &self.components {
            Components::Marched => distinct(
                branches()?
                    .into_iter()
                    .map(FittedCarrier::component)
                    .collect::<Result<_, _>>()?,
                band,
            )?,
            Components::Reaching(_) => {
                return Err(CarryError::Desync(
                    "a section whose classification reaches is carried from its whole reading",
                ));
            }
            Components::Counted(listed) => {
                for c in listed {
                    // A refused arc carries its own cause, which `matched`
                    // answers.
                    if matches!(c.carrier, ClassCarrier::ArcRefused { .. }) {
                        continue;
                    }
                    if let Some(why) = c.carrier.unminted() {
                        return Err(CarryError::Refused(CarryRefusal::Unminted(why)));
                    }
                }
                let general = listed
                    .iter()
                    .any(|c| matches!(c.carrier, ClassCarrier::General));
                let fitted = if general { branches()? } else { Vec::new() };
                let carried = Self::matched(listed, fitted, band)?;
                held_per_set(&self.node_sets, listed, &carried)?;
                carried
            }
        };
        let touching = self.counted().map_or_else(Vec::new, |listed| {
            let touches =
                |c: &SectionComponent<T>| matches!(c.carrier, ClassCarrier::Touching { .. });
            (0..listed.len()).filter(|&k| touches(&listed[k])).collect()
        });
        Ok(CarriedSection {
            components,
            touching,
            nodes: self.nodes.clone(),
            joints: self.joints.clone(),
            lever: self.lever,
        })
    }

    /// **The march's branches matched to the listed components**, one
    /// to one: the march finds exactly as many distinct branches as the
    /// classification lists general components ([`distinct`]); a listed
    /// component's two cut ends are the two ends of exactly one branch,
    /// an open one, which holds its witness too ([`Self::ended_by`]); any
    /// other listed witness lies on exactly one branch, which is its
    /// component's, and closed where
    /// the component is a loop; and the components named by neither take the
    /// rest, each a branch winding at least as it claims, by a matching
    /// that does not depend on the list's order. Anything else is a
    /// desync, but for a cut component that two branches hold at all it
    /// lists, which refuses ([`CarryRefusal::CutEndsOnTwoArcs`]). Where the ruling sweep
    /// counted the section this match is its exhaustiveness: no cell
    /// sweep runs.
    fn matched(
        listed: &[SectionComponent<T>],
        branches: Vec<FittedCarrier<T>>,
        band: Band,
    ) -> Result<Vec<CarriedComponent<T>>, CarryError>
    where
        T: geom::StoresFoot + Decide<Value: geom::StoresFoot>,
    {
        let general: Vec<usize> = (0..listed.len())
            .filter(|&i| matches!(listed[i].carrier, ClassCarrier::General))
            .collect();
        if branches.len() != general.len() {
            return Err(CarryError::Desync(
                "the march found a different number of branches than the classification counts",
            ));
        }
        let branches = distinct(
            branches
                .into_iter()
                .map(FittedCarrier::component)
                .collect::<Result<_, _>>()?,
            band,
        )?;
        let claims = |listed: [bool; 2], marched: [bool; 2]| {
            listed.iter().zip(marched).all(|(&l, m)| !l || m)
        };
        // `owner[j]`: the listed component branch `j` is matched to.
        let mut owner: Vec<Option<usize>> = vec![None; branches.len()];
        // Which branch a listed point lies on is a selection off found
        // places, read on the value channel.
        let on_values = T::view::<Branches>(&branches);
        for &i in &general {
            if let Some(ends) = listed[i].cut_ends {
                let j =
                    PairSection::<T::Value>::ended_by(&on_values, ends, listed[i].witness, band)?;
                if owner[j].is_some() {
                    return Err(CarryError::Desync(
                        "two listed components' cut ends end one branch",
                    ));
                }
                owner[j] = Some(i);
                continue;
            }
            let Some(w) = listed[i].witness else {
                continue;
            };
            let mut on = None;
            for (j, b) in on_values.iter().enumerate() {
                if b.holds(w, band)? {
                    if on.is_some() {
                        return Err(CarryError::Desync(
                            "a listed component's witness lies on two of the march's branches",
                        ));
                    }
                    on = Some(j);
                }
            }
            let j = on.ok_or(CarryError::Desync(
                "a listed component's witness lies on no branch the march found",
            ))?;
            if owner[j].is_some() {
                return Err(CarryError::Desync(
                    "two listed components' witnesses lie on one branch",
                ));
            }
            if listed[i].shape == ComponentShape::Loop && !branches[j].closed() {
                return Err(CarryError::Desync(
                    "a listed loop's witness lies on a branch that does not close",
                ));
            }
            if !claims(listed[i].winds, branches[j].winds) {
                return Err(CarryError::Desync(
                    "a branch does not wind as the listed component it holds the witness of",
                ));
            }
            if !same_node_ends(listed[i].shape, branches[j].shape) {
                return Err(CarryError::Desync(
                    "a branch does not end at the nodes and rays of the listed component it \
                     holds the witness of",
                ));
            }
            owner[j] = Some(i);
        }
        // The witnessless components against the branches left, by
        // augmenting paths: a matching exists exactly where this finds
        // one, whatever order the components are listed in.
        let free: Vec<usize> = (0..branches.len())
            .filter(|&j| owner[j].is_none())
            .collect();
        let edge = |i: usize, j: usize| claims(listed[i].winds, branches[j].winds);
        fn augment(
            i: usize,
            free: &[usize],
            edge: &dyn Fn(usize, usize) -> bool,
            seen: &mut [bool],
            owner: &mut [Option<usize>],
        ) -> bool {
            for &j in free {
                if seen[j] || !edge(i, j) {
                    continue;
                }
                seen[j] = true;
                if owner[j].is_none_or(|k| augment(k, free, edge, seen, owner)) {
                    owner[j] = Some(i);
                    return true;
                }
            }
            false
        }
        for &i in general
            .iter()
            .filter(|&&i| listed[i].witness.is_none() && listed[i].cut_ends.is_none())
        {
            let mut seen = vec![false; branches.len()];
            if !augment(i, &free, &edge, &mut seen, &mut owner) {
                return Err(CarryError::Desync(
                    "the march's branches do not wind as the listed components claim",
                ));
            }
        }
        let mut slot: Vec<Option<CarriedComponent<T>>> = vec![None; listed.len()];
        for (j, b) in branches.into_iter().enumerate() {
            if let Some(i) = owner[j] {
                slot[i] = Some(b);
            }
        }
        listed
            .iter()
            .zip(slot)
            .map(|(c, fitted)| match (&c.carrier, fitted) {
                (ClassCarrier::Closed(curve), _) => CarriedComponent::closed_loop(curve, c.winds)
                    .ok_or(CarryError::Desync(
                        "a component the classification closes on a carrier that does not repeat",
                    )),
                (
                    ClassCarrier::Span { curve, span } | ClassCarrier::Touching { curve, span },
                    _,
                ) => Ok(CarriedComponent {
                    line: None,
                    carrier: StatedCurve::new(curve.clone()),
                    span: *span,
                    shape: c.shape,
                    certificate: None,
                    winds: c.winds,
                    pad: 0.0,
                    reach: 0.0,
                    witness: curve.eval(geom::mid_param(span.0, span.1)),
                    boxes: Vec::new(),
                    runs: Vec::new(),
                }),
                (ClassCarrier::Fitted(fitted), _) => fitted.as_ref().clone(),
                (ClassCarrier::General, Some(f)) => Ok(f),
                (ClassCarrier::General, None) => Err(CarryError::Desync(
                    "the march found no branch on a component the classification names",
                )),
                (ClassCarrier::Unminted(why), _) => {
                    Err(CarryError::Refused(CarryRefusal::Unminted(*why)))
                }
                (ClassCarrier::ArcRefused { conic, source }, _) => Err(match source {
                    crate::ConicArcError::Escalated(diag) => CarryError::undecided(*diag),
                    refused => CarryError::Refused(CarryRefusal::OpenArc {
                        conic: *conic,
                        source: refused.clone(),
                    }),
                }),
                (ClassCarrier::Tangent(_), _) => Err(CarryError::Refused(CarryRefusal::Unminted(
                    NoCarrier::Tangent,
                ))),
            })
            .collect()
    }

    /// **The one branch a listed component's two cut ends end**: the one
    /// branch that holds both cut ends and, where the component lists
    /// one, its `witness` ([`CarriedComponent::holds`]); an open one, its
    /// nearer end within the band (padded by the branch's pad) of each cut
    /// end, the two at its two ends.
    ///
    /// Why the branch is that one: every point of a component lies within
    /// its branch's pad, in its pieces ([`CarriedComponent::pad`],
    /// closeness), and each cut end and the witness is a point of the
    /// component (the witness decided inside the ball, a cut end within the
    /// band's escalation edge of its boundary, where an open branch's end
    /// box holds the section run on past its carrier's end). So a branch
    /// that does not hold one of them is not the component's, and the
    /// component's holds all three: where one branch survives, it is the
    /// component's. Nothing here leans on where the march placed its ends,
    /// which nothing certifies; they are read only after, as the check that
    /// the branch ends where its component does. Where two branches hold
    /// all the component lists (near a grazing crossing, where the ball
    /// cuts the section twice within a branch's pad), the carry refuses,
    /// naming the cut ends ([`CarryRefusal::CutEndsOnTwoArcs`]). A cut end
    /// on no branch, a component whose points no one branch holds, and a
    /// branch that does not end at both cut ends are desyncs; a reading in
    /// the band escalates.
    fn ended_by(
        branches: &[CarriedComponent<T>],
        ends: [Point3<T>; 2],
        witness: Option<Point3<T>>,
        band: Band,
    ) -> Result<usize, CarryError>
    where
        T: geom::StoresFoot,
    {
        // The branches each cut end lies on, in order.
        let mut held = [Vec::new(), Vec::new()];
        for (on, &p) in held.iter_mut().zip(&ends) {
            for (j, b) in branches.iter().enumerate() {
                if b.holds(p, band)? {
                    on.push(j);
                }
            }
            if on.is_empty() {
                return Err(CarryError::Desync(
                    "a listed cut end lies on no branch the march found",
                ));
            }
        }
        let mut on: Vec<usize> = held[0]
            .iter()
            .copied()
            .filter(|j| held[1].contains(j))
            .collect();
        if on.is_empty() {
            return Err(CarryError::Desync(
                "a listed component's two cut ends lie on two branches",
            ));
        }
        // The witness, where the component lists one, on every candidate:
        // the component's branch holds it, so a candidate that misses it is
        // not the component's, one candidate or more.
        if let Some(w) = witness {
            let mut by_witness = Vec::new();
            for &j in &on {
                if branches[j].holds(w, band)? {
                    by_witness.push(j);
                }
            }
            if by_witness.is_empty() {
                return Err(CarryError::Desync(
                    "no branch holding a listed component's two cut ends holds its witness",
                ));
            }
            on = by_witness;
        }
        if let [first, second, ..] = on[..] {
            let at = |p: Point3<T>| [p.x, p.y, p.z].map(|c| c.point_value().unwrap_or(f64::NAN));
            return Err(CarryError::Refused(CarryRefusal::CutEndsOnTwoArcs {
                ends: ends.map(at),
                pads: [branches[first].pad, branches[second].pad],
            }));
        }
        let j = on[0];
        let b = &branches[j];
        if b.closed() {
            return Err(CarryError::Desync(
                "a listed cut end lies on a closed branch",
            ));
        }
        let (start, end) = (b.carrier.eval(b.span.0), b.carrier.eval(b.span.1));
        let mut at = [false; 2];
        for (slot, &p) in at.iter_mut().zip(&ends) {
            // Which end: the nearer of the carrier's two ends, decided;
            // a tie in the band escalates.
            // question-mark: not-a-search — both cut ends must be placed on the branch.
            let side = geom_core::k_stats::decide_reported(
                SectionSiteRead::CutEndSide,
                Margin::of((p - end).norm() - (p - start).norm()),
                band,
            )
            .map_err(|e| CarryError::undecided(e.erased()))?;
            let at_start = match side.sign {
                Sign::Positive => true,
                Sign::Negative => false,
                Sign::Zero => {
                    return Err(CarryError::undecided(
                        geom_core::k_stats::gate_rejection(
                            SectionSiteRead::CutEndSide,
                            side,
                            band,
                            geom_core::SizedPass::NonZero,
                        )
                        .erased(),
                    ));
                }
            };
            // And the branch ends there: its end stands within the
            // band, padded by the branch's pad, of the cut end. A
            // branch that runs on past the cut end is not its arc's.
            let padded = band
                .padded(b.pad)
                .map_err(|_| CarryError::Desync(TUBE_PADS_NO_BAND))?;
            let there = if at_start { start } else { end };
            // question-mark: not-a-search — both cut ends must stand at the branch's ends.
            let gap = geom_core::k_stats::decide_reported(
                SectionSiteRead::CutEndAtEnd,
                Margin::of((p - there).norm()),
                padded,
            )
            .map_err(|e| CarryError::undecided(e.erased()))?;
            if gap.sign != Sign::Zero {
                return Err(CarryError::Desync(
                    "a listed cut end lies on its branch, not at the branch's end",
                ));
            }
            *slot = at_start;
        }
        if at[0] == at[1] {
            return Err(CarryError::Desync(
                "a listed component's two cut ends lie at one end of its branch",
            ));
        }
        Ok(j)
    }

    /// **A closed component, seated at the parameter `at`** of its
    /// carrier, so that no chord cut from it straddles its span's ends:
    /// the span is `at` to `at` plus a turn, and the carrier is as it
    /// is. A circle, an ellipse or a spiric, whose parameter is an angle,
    /// takes its witness at the new span's middle; a fitted loop, a periodic
    /// spline with no start, keeps its own, which its reach is read about. A
    /// component that is open is returned as it is.
    ///
    /// # Errors
    ///
    /// A desync for a closed component on a carrier with no period.
    pub fn seat(
        &self,
        component: &CarriedComponent<T>,
        at: T,
    ) -> Result<CarriedComponent<T>, CarryError> {
        if !component.closed() {
            return Ok(component.clone());
        }
        let (lo, hi) = component.span;
        let turn = hi - lo;
        match component.carrier.curve() {
            Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
                let span = (at, at + turn);
                Ok(CarriedComponent {
                    line: None,
                    span,
                    witness: component.carrier.mid_point(span.0, span.1),
                    ..component.clone()
                })
            }
            // Read in the loop's base turn, so the span and every chord
            // of it lie in the two turns a clamped view is cut from
            // ([`geom::PeriodicNurbs3::view_window`]).
            Curve3::Periodic(p) => {
                let (base, _) = p.base_span_in();
                let at = geom_core::period::Period::new(p.period()).at_or_above(at, base);
                Ok(CarriedComponent {
                    line: None,
                    span: (at, at + turn),
                    ..component.clone()
                })
            }
            Curve3::Line(_) | Curve3::Nurbs(_) => Err(CarryError::Desync(
                "a closed component's carrier has no period to be seated by",
            )),
        }
    }
}

// ---------------------------------------------------------------------
// The carried section
// ---------------------------------------------------------------------

/// **A carrier over a span with its certificate, in the shape the scalar
/// holds a record in** ([`Real::Carries`]): the carrier and the span are
/// the certificate's own ([`Proved::of`]), so none stands beside another
/// curve's, and a dual holds none by type.
#[derive(Clone, Debug)]
struct Proved<T: Real> {
    carrier: Curve3<T>,
    span: (T, T),
    certificate: T::Carries<LocusCertificate<T>>,
}

impl Proved<f64> {
    /// What `locus` certifies, with it.
    fn of(locus: LocusCertificate<f64>) -> Self {
        Self {
            carrier: locus.carrier().clone(),
            span: locus.span(),
            certificate: locus,
        }
    }
}

/// One branch the general rung fitted ([`SsiLane`]).
#[derive(Clone, Debug)]
pub struct FittedCarrier<T: Real> {
    /// The fitted carrier, its span and the three-limb certificate over
    /// them.
    proved: Proved<T>,
    /// How the march ended it: closed on itself, cut by the
    /// region, or ended at a node.
    pub end: BranchEnd,
    /// A point of it (`carrier(mid)`).
    pub witness: Point3<T>,
    /// How it winds about each operand, in the order the section was
    /// asked of ([`winds`]).
    pub winding: [Winding; 2],
    /// How far from its carrier a point of the loop is read, in metres
    /// ([`CarriedComponent::pad`]).
    pub pad: f64,
    /// How far the witness may stand from the loop, in metres
    /// ([`CarriedComponent::reach`]).
    pub reach: f64,
    /// Its pieces with the carrier's run over each
    /// ([`CarriedComponent::runs`]).
    pub runs: Vec<TubeRun>,
    /// The node ends of a branch the march ended at a node
    /// ([`BranchEnd::Node`]), each with the ray it names (C5); none
    /// otherwise.
    pub nodes: NodeEnds,
}

impl<T: Real> FittedCarrier<T> {
    /// The fitted carrier.
    #[must_use]
    pub fn carrier(&self) -> &Curve3<T> {
        &self.proved.carrier
    }

    /// Its parameter span.
    #[must_use]
    pub fn span(&self) -> (T, T) {
        self.proved.span
    }

    /// The three-limb certificate, as the scalar holds one.
    #[must_use]
    pub fn certificate(&self) -> &T::Carries<LocusCertificate<T>> {
        &self.proved.certificate
    }
}

impl<T: Decide> FittedCarrier<T> {
    /// The branch as a carried component, its ends the march's: an open
    /// one is cut by the operation's region or ends at a node, and only a
    /// march in a region that cuts the section has a cut end to give
    /// (`ssi::march`'s exits).
    fn component(self) -> Result<CarriedComponent<T>, CarryError> {
        let open = |cut, nodes| ComponentShape::Open {
            ends: ComponentEnds {
                cut,
                nodes,
                ..ComponentEnds::default()
            },
        };
        let shape = match self.end {
            BranchEnd::Closed => ComponentShape::Loop,
            BranchEnd::Cut => open(true, NodeEnds::default()),
            BranchEnd::Node { from, to } => {
                open([from, to].contains(&crate::ssi::BranchTip::Cut), self.nodes)
            }
            BranchEnd::Rim { .. } => {
                return Err(CarryError::Desync(
                    "an ℝ³ march ended on a chart's side, which it does not trace",
                ));
            }
        };
        Ok(CarriedComponent {
            line: None,
            carrier: StatedCurve::new(self.proved.carrier),
            span: self.proved.span,
            shape,
            certificate: Some(self.proved.certificate),
            winds: self.winding.map(Winding::essential),
            pad: self.pad,
            reach: self.reach,
            witness: self.witness,
            boxes: Vec::new(),
            runs: self.runs,
        })
    }
}

/// **The general rung's door** (module docs): the ℝ³ march of a
/// decided pose over its ball, a spline and an implicit surface's
/// classification and a plane and a spline's whole reading,
/// written at `f64`. Holding one is the statement that the scalar may
/// march; [`SsiLane::marched`], at `f64`, is its one constructor.
#[derive(Clone, Copy, Debug)]
pub struct SsiLane<T: geom_core::Certifies> {
    /// One march of a classified section's pose, each branch's winding
    /// read.
    march: fn(&PairSection<T>, Band) -> Marched<T>,
    /// A spline wall and an implicit surface's classification past what
    /// the scalar reads ([`spline_implicit`]): a curved partner's hull and
    /// door, the boundary pass, the regularity sweep, and where it
    /// declines the whole reading.
    spline: fn(SplineImplicitPose<T>, Band) -> Result<PairSection<T>, SectionError>,
    /// A spline wall and an implicit surface's section read whole: a
    /// plane's on the pass its classification carried, a curved
    /// partner's on the 1×2 trace.
    whole: fn(&SplineImplicitPose<T>, Band) -> Result<PairSection<T>, SectionError>,
    /// Two spline walls' section, read whole ([`spline_pair`]).
    spline_pair: fn(SplinePairPose<T>, Band) -> Result<PairSection<T>, SectionError>,
    /// Whether a closed loop of a spline wall and an implicit surface's
    /// section can lie inside both faces ([`FacesRead`]).
    faces: fn(&SplineImplicitPose<T>, &FaceEnds<T>, Band) -> FacesRead,
    /// [`Self::faces`] of two implicit surfaces' faces.
    implicit_faces: fn(TwoFaces<'_, T>, Band) -> FacesRead,
    /// How far a tube's boxes reach along a direction.
    extents_along: ExtentsAlong<T>,
}

/// Two faces on implicit surfaces, as [`SsiLaneOf::implicit_faces`] reads
/// them.
type TwoFaces<'a, T> = [(&'a geom::Surface<T>, &'a ImplicitFace<T>); 2];

/// [`SsiLaneOf::extents_along`]'s body.
type ExtentsAlong<T> = fn((Point3<T>, Vec3<T>), &[TubeBox]) -> Vec<(f64, f64)>;

/// A box of a marched tube by its least and greatest corners
/// ([`TubeRun`]).
pub type TubeBox = ([f64; 3], [f64; 3]);

/// What one march of a pose answers: its fitted branches.
type Marched<T> = Result<Vec<FittedCarrier<T>>, CarryError>;

impl SsiLane<f64> {
    /// The march.
    #[must_use]
    pub fn marched() -> Self {
        Self {
            march: march_over_the_ball,
            spline: spline_implicit::section,
            whole: spline_implicit::whole,
            spline_pair: spline_pair::section,
            faces: spline_implicit::faces_read,
            implicit_faces: spline_implicit::implicit_faces_read,
            extents_along,
        }
    }
}

/// Each box's extent along `along` from `from`: certified bounds on
/// `along·(q − from)` over the box's points `q`, NaN where they do not
/// certify.
fn extents_along((from, along): (Point3<f64>, Vec3<f64>), boxes: &[TubeBox]) -> Vec<(f64, f64)> {
    use geom_core::Interval;
    boxes
        .iter()
        .map(|&(lo, hi)| {
            let axes = [
                (along.x, from.x, lo[0], hi[0]),
                (along.y, from.y, lo[1], hi[1]),
                (along.z, from.z, lo[2], hi[2]),
            ];
            let extent = axes.into_iter().fold(
                Interval::from_bounds(0.0, 0.0),
                |sum, (along, from, lo, hi)| {
                    let side = Interval::from_bounds(lo, hi) - Interval::from_certified(from);
                    sum + Interval::from_certified(along) * side
                },
            );
            crate::certify::certified_ends(extent)
        })
        .collect()
}

/// **An [`SsiLane`] as a pass that runs at every scalar holds it**: the
/// lane at a scalar that certifies, [`geom_core::NoLane`] (no values)
/// at one that does not (`geom-core` README, DL5.3). Sealed (`NurbsLaneOf`'s
/// seal); every method is written out below, so the seal is what
/// refuses it:
///
/// ```compile_fail,E0277
/// use geom_brep::{
///     CarryError, FaceEnds, FacesRead, FittedCarrier, ImplicitFace, PairSection, SectionError,
///     SplineImplicitPose, SplinePairPose,
/// };
/// use geom_core::Band;
/// #[derive(Clone, Copy, Debug)]
/// struct Mine;
/// impl geom_brep::SsiLaneOf<f64> for Mine {
///     fn march(self, _s: &PairSection<f64>, _b: Band) -> Result<Vec<FittedCarrier<f64>>, CarryError> {
///         unimplemented!()
///     }
///     fn spline(self, _p: SplineImplicitPose<f64>, _b: Band) -> Result<PairSection<f64>, SectionError> {
///         unimplemented!()
///     }
///     fn whole(self, _p: &SplineImplicitPose<f64>, _b: Band) -> Result<PairSection<f64>, SectionError> {
///         unimplemented!()
///     }
///     fn spline_pair(self, _p: SplinePairPose<f64>, _b: Band) -> Result<PairSection<f64>, SectionError> {
///         unimplemented!()
///     }
///     fn faces(self, _p: &SplineImplicitPose<f64>, _f: &FaceEnds<f64>, _b: Band) -> FacesRead {
///         unimplemented!()
///     }
///     fn implicit_faces(self, _p: [(&geom::Surface<f64>, &ImplicitFace<f64>); 2], _b: Band) -> FacesRead {
///         unimplemented!()
///     }
///     fn extents_along(
///         self,
///         _along: (geom_core::Point3<f64>, geom_core::Vec3<f64>),
///         _boxes: &[geom_brep::TubeBox],
///     ) -> Vec<(f64, f64)> {
///         unimplemented!()
///     }
/// }
/// ```
pub trait SsiLaneOf<T: Real>:
    crate::lane_seal::Sealed + Copy + Send + Sync + core::fmt::Debug
{
    /// The march over a section's ball.
    ///
    /// # Errors
    /// The march's own.
    fn march(
        self,
        section: &PairSection<T>,
        band: Band,
    ) -> Result<Vec<FittedCarrier<T>>, CarryError>;

    /// A spline × implicit pose's section.
    ///
    /// # Errors
    /// The section's own.
    fn spline(
        self,
        pose: SplineImplicitPose<T>,
        band: Band,
    ) -> Result<PairSection<T>, SectionError>;

    /// A spline × implicit pose's section, read whole.
    ///
    /// # Errors
    /// The section's own.
    fn whole(
        self,
        pose: &SplineImplicitPose<T>,
        band: Band,
    ) -> Result<PairSection<T>, SectionError>;

    /// A spline × spline pose's section.
    ///
    /// # Errors
    /// The section's own.
    fn spline_pair(
        self,
        pose: SplinePairPose<T>,
        band: Band,
    ) -> Result<PairSection<T>, SectionError>;

    /// Whether a closed loop of a spline × implicit pose's section can lie
    /// inside both faces, `face` the implicit one's ends.
    fn faces(self, pose: &SplineImplicitPose<T>, face: &FaceEnds<T>, band: Band) -> FacesRead;

    /// Whether a closed loop of two implicit surfaces' section can lie
    /// inside both faces.
    fn implicit_faces(
        self,
        pair: [(&geom::Surface<T>, &ImplicitFace<T>); 2],
        band: Band,
    ) -> FacesRead;

    /// **How far each box of a tube the march found reaches** along the
    /// direction `along.1` from the point `along.0`: certified bounds on
    /// `along.1·(q − along.0)` over the box's points `q`, to decide
    /// against ([`geom_core::Margin::between`]); NaN where they do not
    /// certify.
    fn extents_along(self, along: (Point3<T>, Vec3<T>), boxes: &[TubeBox]) -> Vec<(f64, f64)>;
}

impl<T: geom_core::Certifies> SsiLaneOf<T> for SsiLane<T> {
    fn march(
        self,
        section: &PairSection<T>,
        band: Band,
    ) -> Result<Vec<FittedCarrier<T>>, CarryError> {
        (self.march)(section, band)
    }

    fn spline(
        self,
        pose: SplineImplicitPose<T>,
        band: Band,
    ) -> Result<PairSection<T>, SectionError> {
        (self.spline)(pose, band)
    }

    fn whole(
        self,
        pose: &SplineImplicitPose<T>,
        band: Band,
    ) -> Result<PairSection<T>, SectionError> {
        (self.whole)(pose, band)
    }

    fn spline_pair(
        self,
        pose: SplinePairPose<T>,
        band: Band,
    ) -> Result<PairSection<T>, SectionError> {
        (self.spline_pair)(pose, band)
    }

    fn faces(self, pose: &SplineImplicitPose<T>, face: &FaceEnds<T>, band: Band) -> FacesRead {
        (self.faces)(pose, face, band)
    }

    fn implicit_faces(
        self,
        pair: [(&geom::Surface<T>, &ImplicitFace<T>); 2],
        band: Band,
    ) -> FacesRead {
        (self.implicit_faces)(pair, band)
    }

    fn extents_along(self, along: (Point3<T>, Vec3<T>), boxes: &[TubeBox]) -> Vec<(f64, f64)> {
        (self.extents_along)(along, boxes)
    }
}

impl<T: Real> SsiLaneOf<T> for geom_core::NoLane {
    fn march(
        self,
        _section: &PairSection<T>,
        _band: Band,
    ) -> Result<Vec<FittedCarrier<T>>, CarryError> {
        match self {}
    }

    fn spline(
        self,
        _pose: SplineImplicitPose<T>,
        _band: Band,
    ) -> Result<PairSection<T>, SectionError> {
        match self {}
    }

    fn whole(
        self,
        _pose: &SplineImplicitPose<T>,
        _band: Band,
    ) -> Result<PairSection<T>, SectionError> {
        match self {}
    }

    fn spline_pair(
        self,
        _pose: SplinePairPose<T>,
        _band: Band,
    ) -> Result<PairSection<T>, SectionError> {
        match self {}
    }

    fn faces(self, _pose: &SplineImplicitPose<T>, _face: &FaceEnds<T>, _band: Band) -> FacesRead {
        match self {}
    }

    fn implicit_faces(
        self,
        _pair: [(&geom::Surface<T>, &ImplicitFace<T>); 2],
        _band: Band,
    ) -> FacesRead {
        match self {}
    }

    fn extents_along(self, _along: (Point3<T>, Vec3<T>), _boxes: &[TubeBox]) -> Vec<(f64, f64)> {
        match self {}
    }
}

/// **The ℝ³ march of `section`'s pose over its ball**
/// ([`PairPose::ball`]). Where the ball holds every component of the
/// section a branch closes or ends at a node, having no boundary to
/// meet; a pose the ruling sweep counts is marched from the
/// count's witnesses ([`PairSection::seeds`]), its branches ending at the
/// ball the sweep cut the section by. Each closed
/// branch's winding about each operand is read over its narrow chain
/// ([`winds`]), the narrowest rung limb 3 proves one arc over, which
/// the carry asks of each branch ([`LocusCertificate::narrowed`]).
fn march_over_the_ball(
    section: &PairSection<f64>,
    band: Band,
) -> Result<Vec<FittedCarrier<f64>>, CarryError> {
    let pose = section.pose();
    if let PairPose::CylinderTorus(p) = pose
        && let Some(meridian) = p.shared_meridian()
    {
        return shared_meridian_arcs(p, meridian, section.nodes(), band);
    }
    let branches = |o: crate::ssi::SsiOutcome| o.branches;
    let swept = matches!(
        pose,
        PairPose::SphereTorus(_)
            | PairPose::CylinderTorus(_)
            | PairPose::TorusTorus(_)
            | PairPose::ConeTorus(_)
            | PairPose::PlaneTorus(_)
    );
    let mut out = match pose {
        PairPose::CylinderSphere(p) => crate::ssi::march_cylinder_sphere(p, &section.seeds(), band),
        PairPose::SphereTorus(p) => crate::ssi::march_sphere_torus(p, band).map(branches),
        PairPose::CylinderTorus(p) => crate::ssi::march_cylinder_torus(p, band).map(branches),
        PairPose::TorusTorus(p) => crate::ssi::march_torus_torus(p, band).map(branches),
        PairPose::EllipticMarched(p) => crate::ssi::march_elliptic(p, band).map(branches),
        PairPose::ConeTorus(p) => crate::ssi::march_cone_torus(p, band).map(branches),
        PairPose::PlaneTorus(p) => crate::ssi::march_plane_torus(p, band).map(branches),
        PairPose::CylinderCylinder(p) => {
            crate::ssi::march_cylinder_cylinder(p, &section.seeds(), band)
        }
        // The ℝ³ march ends a branch at the section's nodes: the apex's,
        // its closed form, where the apex is one, and each crossing
        // tangency's, about the point the section lists it at.
        PairPose::ConeCylinder(p) | PairPose::ConeCone(p) | PairPose::ConeSphere(p) => {
            let nodes: Vec<Point3<f64>> = section.nodes().iter().map(|n| n.point).collect();
            crate::ssi::march_cone_ruled(p, (section.tangency(), &nodes), &section.seeds(), band)
        }
        // Its whole reading marches it and lists every component with
        // its carrier or why it has none, so no component asks the march.
        PairPose::SplineImplicit(_) | PairPose::SplinePair(_) => {
            return Err(CarryError::Desync(
                "a spline section's march asked past its whole reading",
            ));
        }
        // Every component is a closed form, so none asks the march.
        PairPose::PlaneSphere(_)
        | PairPose::PlaneSpheroid(_)
        | PairPose::SphereSphere(_)
        | PairPose::PlaneCylinder(_)
        | PairPose::PlaneElliptic(_)
        | PairPose::PlaneCone(_)
        | PairPose::Door(_) => {
            return Err(CarryError::Desync(
                "a conic pair's march asked past its closed forms",
            ));
        }
    }
    .map_err(CarryRefusal::March)?;
    let (a, b) = pose.operands();
    let lever = match pose {
        PairPose::ConeCylinder(p) | PairPose::ConeCone(p) | PairPose::ConeSphere(p) => {
            Some(p.region().certified_diameter())
        }
        _ => None,
    };
    let carry = |br: &crate::ssi::SsiBranch| -> Result<FittedCarrier<f64>, CarryError> {
        let closed = matches!(br.end, BranchEnd::Closed);
        // The carry is the reader of the narrow rung, so it asks it.
        let locus = br.locus().narrowed().ok_or(CarryError::Desync(
            "an ℝ³ march's certificate proved no spatial tube",
        ))?;
        let certificate = locus.limbs().ok_or(CarryError::Desync(
            "an ℝ³ march's certificate left no limbs' numbers",
        ))?;
        let (carrier, params) = (br.carrier(), br.params());
        let net = locus.net();
        let tube = Tube::of(
            (&net, closed),
            (a, b),
            certificate,
            geom::mid_param(params.0, params.1),
        )?;
        let winding = if closed {
            let read = |s| winds::winding(s, carrier, params, &tube.narrow, &[]);
            [read(a), read(b)]
                .into_iter()
                .collect::<Result<Vec<_>, _>>()
                .map_err(CarryRefusal::Winds)?
                .try_into()
                .map_err(|_| CarryError::Desync("a branch's winding is read per operand"))?
        } else {
            [Winding::default(); 2]
        };
        let nodes = match (br.end, lever) {
            (BranchEnd::Node { from, to }, Some(lever)) => carried_node_ends(
                (carrier, params),
                (a, b),
                (&net, certificate),
                ([from, to], section.nodes()),
                (lever, band),
            )?,
            (BranchEnd::Node { .. }, None) => {
                return Err(CarryError::Desync(
                    "a march ended a branch at a node of a pose that lists none",
                ));
            }
            _ => NodeEnds::default(),
        };
        Ok(FittedCarrier {
            proved: Proved::of(locus),
            end: br.end,
            witness: br.witness,
            winding,
            pad: tube.pad,
            reach: tube.reach,
            runs: tube.runs,
            nodes,
        })
    };
    // A branch a reading here refuses is read again on shorter spans, and
    // the refusal stands once it has none left to halve (`ssi::refine`).
    // It is marched over the ball that the section was listed over, whose sphere
    // is where its listed cut ends stand.
    loop {
        let carried: Vec<_> = out.iter().map(carry).collect();
        let refused = |k: usize| matches!(&carried[k], Err(e) if e.spans_may_answer());
        if (0..carried.len()).any(refused)
            // question-mark: not-a-search — every refused branch is asked, and one that does
            //   not certify on shorter spans leaves no section to carry.
            && let Some(finer) =
                crate::ssi::finer_marched(out.clone(), refused, (a, b), (pose.domain(), swept), band)
                    .map_err(CarryRefusal::March)?
        {
            out = finer;
            continue;
        }
        return carried.into_iter().collect();
    }
}

/// **The branch of a cylinder and a torus tangent along a meridian**
/// ([`shared_meridian`]), its two arcs as the carry takes a march's.
fn shared_meridian_arcs(
    pose: &CylinderTorusPose<f64>,
    meridian: &shared_meridian::SharedMeridian<f64>,
    nodes: &[SectionNode<f64>],
    band: Band,
) -> Result<Vec<FittedCarrier<f64>>, CarryError> {
    use crate::ssi::BranchTip;
    let cofactor = meridian.cofactor(band).map_err(|_| {
        CarryError::Desync("a shared meridian's cofactor radius, a sum of squares, is no size")
    })?;
    let pair = (pose.cylinder(), pose.torus());
    let arcs = meridian.march(pair, &cofactor, nodes, band)?;
    arcs.into_iter()
        .map(|arc| {
            let locus = arc.locus.narrowed().ok_or(CarryError::Desync(
                "an ℝ³ march's certificate proved no spatial tube",
            ))?;
            let certificate = locus.limbs().ok_or(CarryError::Desync(
                "an ℝ³ march's certificate left no limbs' numbers",
            ))?;
            let (t0, t1) = locus.span();
            let mid = geom::mid_param(t0, t1);
            let tube = Tube::of(
                // Past either node the branch is its other arc, listed by
                // itself.
                (&locus.net(), true),
                (pose.cylinder(), &cofactor),
                certificate,
                mid,
            )?;
            let [from, to] = arc
                .nodes
                .nodes()
                .map(|n| n.map_or(BranchTip::Cut, BranchTip::Node));
            Ok(FittedCarrier {
                end: BranchEnd::Node { from, to },
                witness: locus.carrier().mid_point(t0, t1),
                proved: Proved::of(locus),
                winding: [Winding::default(); 2],
                pad: tube.pad,
                reach: tube.reach,
                runs: tube.runs,
                nodes: arc.nodes,
            })
        })
        .collect()
}

/// Whether a listed component and the branch holding its witness end
/// at the same node ends (C5): the same node and ray at each end, read
/// either way along the branch, whose carrier may run against the
/// listing's. A component with no node end on either side passes.
fn same_node_ends(listed: ComponentShape, marched: ComponentShape) -> bool {
    let ends = |shape: ComponentShape| match shape {
        ComponentShape::Open { ends } => ends.nodes.both(),
        ComponentShape::Loop | ComponentShape::Point => [None, None],
    };
    let ([a, b], [c, d]) = (ends(listed), ends(marched));
    ([a, b] == [c, d]) || ([a, b] == [d, c])
}

/// **The node ends of a marched branch** (C5), start first, each the
/// node its tip names among `nodes` and the ray it leaves the node along
/// ([`spline_implicit::named_ray`]): the ray whose sector holds the
/// tube's last box before the node's cube, which must be the carrier's
/// end tangent's nearest, decided. A tip at a node is an end the
/// certificate read a node's ([`crate::ssi::SsiTube::Spatial`]'s
/// `nodes`), its chain's box there the node's cube with a box of the
/// arc's own before it.
///
/// # Errors
///
/// [`CarryError::Desync`] where a tip names no listed node, its end is
/// no node end of the certificate's, or the end names another ray than
/// its tube's sector; [`CarryError::Escalated`] where the end tangent's
/// lead reads in the band.
fn carried_node_ends(
    (carrier, span): (&Curve3<f64>, (f64, f64)),
    pair: (&Surface<f64>, &Surface<f64>),
    (net, certificate): (&NurbsCurve3<f64>, &SsiCertificate),
    (tips, nodes): ([crate::ssi::BranchTip; 2], &[SectionNode<f64>]),
    (lever, band): (geom_core::Lever<geom_core::Interval>, Band),
) -> Result<NodeEnds, CarryError> {
    let crate::ssi::SsiTube::Spatial {
        radius,
        nodes: cubes,
        ..
    } = certificate.tube
    else {
        return Err(CarryError::Desync(
            "an ℝ³ march's certificate proved no spatial tube",
        ));
    };
    let chain =
        crate::ssi::certify::counted_chain(net, pair, (radius, certificate.tube_boxes), cubes)
            .ok_or(CarryError::Desync(
                "a marched branch's tube is not the chain its certificate counted",
            ))?;
    let mut ends = [None, None];
    for (e, tip) in tips.into_iter().enumerate() {
        let crate::ssi::BranchTip::Node(n) = tip else {
            continue;
        };
        let node = nodes.get(n).ok_or(CarryError::Desync(
            "a march ended a branch at a node the section does not list",
        ))?;
        let before = match e {
            0 => chain.get(1),
            _ => chain.len().checked_sub(2).and_then(|k| chain.get(k)),
        };
        let (Some(_), Some(&(image, _, _))) = (cubes[e], before) else {
            return Err(CarryError::Desync(
                "a march's node end is no node end its certificate read",
            ));
        };
        if chain.len() <= cubes.iter().flatten().count() {
            return Err(CarryError::Desync(
                "an arc between two nodes holds no box of its own between their cubes",
            ));
        }
        let (t, sense) = if e == 0 {
            (span.0, 1.0)
        } else {
            (span.1, -1.0)
        };
        let tangent = carrier.ders1(t).1 * sense;
        let ray = spline_implicit::named_ray(
            spline_implicit::along_box(image, node.point),
            tangent,
            node,
            lever,
            band,
        )
        .map_err(|e| match e {
            SectionError::Escalated(cause) => CarryError::undecided(cause.reading()),
            _ => CarryError::Desync(
                "a marched arc's end names another ray than its tube's last box's sector",
            ),
        })?;
        let (line, sense) = SectionNode::<f64>::RAYS[ray];
        ends[e] = Some(NodeEnd {
            node: n,
            line,
            sense,
        });
    }
    Ok(NodeEnds {
        start: ends[0],
        end: ends[1],
    })
}

/// **A marched branch's two claims of limb 3** (C2), each a chain limb 3
/// proved one arc and a reader re-derives from the certificate's rung
/// at the count it recorded (`ssi::certify::counted_chain`):
///
/// - **the tube**, the widest rung's chain: the cover the march's
///   exhaustiveness accounts the section to. Every point of the section
///   in it is on this arc, but in a node's cube at an end (C2's node
///   end), where the node's other arcs meet it. Its boxes are as long as
///   the carrier's spans, so no reader takes them for where the arc is;
/// - **the narrow chain**, the narrowest proving rung's: the same arc,
///   a piece of it in every box, from one end of the carrier to the
///   other. The witness's reach ([`CarriedComponent::reach`]) is read
///   off it, its boxes are the winding's pieces ([`winds`]), which read
///   a loop whose boxes meet only their neighbours. It and, on an open
///   arc, the tube's two end boxes with it hold every point of the
///   component: the pad ([`CarriedComponent::pad`]) is read off them, and
///   they are the runs a site's foot is sought over
///   ([`CarriedComponent::runs`]).
struct Tube {
    /// The narrow chain, the winding's pieces.
    narrow: Vec<winds::Piece>,
    pad: f64,
    reach: f64,
    /// The boxes that hold the component, with the carrier's span over
    /// each ([`CarriedComponent::runs`]).
    runs: Vec<TubeRun>,
}

impl Tube {
    /// The tube of a branch, between the surfaces `pair`, whose component
    /// ends where its carrier does where `whole` (a loop, or an arc whose
    /// run past its end is another component): certified by `certificate`, its narrow rung asked
    /// ([`LocusCertificate::narrowed`]), on `net`, the net the certificate
    /// was proved on, with the branch's witness at `net(at)`.
    ///
    /// The pad and reach are [`pad_and_reach`]'s over the pieces that
    /// hold the component, each read against [`PAD_SAMPLES`] carrier
    /// points: the narrow chain's boxes, each its own piece over its
    /// span, which hold the arc between the carrier's ends; and, unless the
    /// component is `whole` there, the tube's first and last boxes. An open arc runs on
    /// past its carrier's ends, and what the tube holds of it there lies
    /// in the piece of the tube's end box (limb 3: one piece a box), so
    /// those two boxes bound it where the narrow chain does not reach.
    fn of(
        (net, whole): (&NurbsCurve3<f64>, bool),
        pair: (&Surface<f64>, &Surface<f64>),
        certificate: &SsiCertificate,
        at: f64,
    ) -> Result<Self, CarryError> {
        use crate::ssi::certify::{counted_chain, counted_narrow};
        let crate::ssi::SsiTube::Spatial {
            radius,
            narrow: Some(narrow),
            nodes,
        } = certificate.tube
        else {
            return Err(CarryError::Desync(
                "a carried branch's certificate holds no narrow rung of a spatial tube",
            ));
        };
        let chain = counted_chain(net, pair, (radius, certificate.tube_boxes), nodes).ok_or(
            CarryError::Desync("a marched branch's tube is not the chain its certificate counted"),
        )?;
        // One rung, one chain: no narrower rung proved.
        let narrow = if narrow.rung == radius && narrow.boxes == certificate.tube_boxes {
            None
        } else {
            Some(
                counted_narrow(net, pair, narrow, nodes).ok_or(CarryError::Desync(
                    "a marched branch's narrow chain is not the one its certificate counted",
                ))?,
            )
        };
        let narrow = winds::of_chain(narrow.as_deref().unwrap_or(&chain));
        let end = |b: Option<&(crate::ssi::enclose::Box3, _, (f64, f64))>| {
            b.filter(|_| !whole).map(|&(b, _, span)| (b, span))
        };
        let held: Vec<_> = end(chain.first())
            .into_iter()
            .chain(narrow.iter().map(|&(b, _, span)| (b, span)))
            .chain(end(chain.last()))
            .collect();
        let pieces: Vec<TubePiece> = held
            .iter()
            .copied()
            .map(|(b, span)| TubePiece {
                boxes: vec![b],
                span,
                samples: PAD_SAMPLES,
            })
            .collect();
        let TubeRead { pad, reach } = pad_and_reach(net, &pieces, certificate.hull_sup, at)?;
        let runs = held
            .iter()
            .map(|&(b, span)| TubeRun::of(b, span))
            .collect::<Option<Vec<_>>>()
            .ok_or(CarryError::Refused(CarryRefusal::TubeUnread(
                LoopTubeRefusal::NotFinite,
            )))?;
        Ok(Self {
            narrow,
            pad,
            reach,
            runs,
        })
    }
}

/// **A piece of a component's tube**: boxes covering a region limb 3
/// puts a piece of the component in, the carrier's span over that piece,
/// and how many carrier points over the span its boxes are read against.
struct TubePiece {
    boxes: Vec<crate::ssi::enclose::Box3>,
    span: (f64, f64),
    samples: usize,
}

/// **A tube's pad and its witness's reach** ([`CarriedComponent::pad`],
/// [`CarriedComponent::reach`]), read over `pieces` that cover every
/// point of the component, the witness at `carrier(at)`.
///
/// - **The pad** is the farthest any point of a piece's boxes stands
///   from the carrier: each box is halved [`PAD_SPLITS`] times
///   (`Box3::split`), and a part's every point is no farther from the
///   carrier than from the nearest of the piece's carrier points, evenly
///   over its span with its ends among them ([`farthest`]). The
///   carrier's limb-2 bound `hull_sup` must lie within it too, so the
///   carrier lies within the pad of each surface; otherwise it refuses
///   [`CarryRefusal::PadShort`].
/// - **The reach** bounds the witness's distance from the component: a
///   piece whose span holds `at` holds a piece of the component, so the
///   farthest its boxes reach from the witness bounds it; the least over
///   such pieces. The pieces tile the carrier's span, so one holds `at`.
///
/// # Errors
///
/// [`CarryRefusal::TubeUnread`] for no piece, or a box or carrier point
/// that is refused ([`LoopTubeRefusal`]); [`CarryRefusal::PadShort`];
/// and a desync where no piece's span holds `at`.
fn pad_and_reach(
    carrier: &geom::NurbsCurve3<f64>,
    pieces: &[TubePiece],
    hull_sup: f64,
    at: f64,
) -> Result<TubeRead, CarryError> {
    let unread = |why| CarryError::Refused(CarryRefusal::TubeUnread(why));
    if pieces.is_empty() {
        return Err(unread(LoopTubeRefusal::Empty));
    }
    // from_f64: concrete — a parameter of an f64 carrier, held exactly
    let lift = geom_core::Interval::from_f64;
    let lifted = geom_core::scalar_map::Included::included::<geom_core::Interval>(carrier);
    let each = pieces.iter().map(|piece| {
        let (lo, hi) = piece.span;
        let last = piece.samples.max(2) - 1;
        #[allow(clippy::cast_precision_loss)]
        let samples: Vec<Point3<geom_core::Interval>> = (0..=last)
            .map(|j| lifted.eval(lift(lo + (hi - lo) * j as f64 / last as f64)))
            .collect();
        piece
            .boxes
            .iter()
            .flat_map(|&b| parts(b))
            .try_fold(0.0f64, |acc, part| {
                let far = samples
                    .iter()
                    .map(|&p| farthest(part, p))
                    .fold(f64::INFINITY, f64::min);
                if far.is_finite() {
                    Ok(acc.max(far))
                } else {
                    Err(unread(LoopTubeRefusal::of(part, &samples)))
                }
            })
    });
    let each = each.collect::<Result<Vec<f64>, CarryError>>()?;
    let pad = each.iter().copied().fold(0.0f64, f64::max);
    if hull_sup.partial_cmp(&pad) == Some(core::cmp::Ordering::Greater) || hull_sup.is_nan() {
        return Err(CarryError::Refused(CarryRefusal::PadShort {
            pad,
            hull_sup,
        }));
    }
    let holding: Vec<&[crate::ssi::enclose::Box3]> = pieces
        .iter()
        .filter(|piece| piece.span.0 <= at && at <= piece.span.1)
        .map(|piece| piece.boxes.as_slice())
        .collect();
    let reach = witness_reach(lifted.eval(lift(at)), &holding)?;
    Ok(TubeRead { pad, reach })
}

/// **How far a witness may stand from its component**
/// ([`CarriedComponent::reach`]): `holding` is the boxes of each piece of
/// the tube whose span holds the witness's parameter. Each such piece
/// holds a piece of the component, so the farthest its boxes reach from
/// the witness bounds the distance; the least over the pieces.
///
/// # Errors
///
/// A desync where no piece holds the witness, though the pieces tile
/// the span; [`CarryRefusal::TubeUnread`] where every piece holding it
/// reads some box unread or has none.
fn witness_reach(
    witness: Point3<geom_core::Interval>,
    holding: &[&[crate::ssi::enclose::Box3]],
) -> Result<f64, CarryError> {
    let Some(first) = holding.first() else {
        return Err(CarryError::Desync(
            "no piece of a tube holds its witness, though the pieces tile its span",
        ));
    };
    let reach = holding
        .iter()
        .filter(|boxes| !boxes.is_empty())
        .map(|boxes| {
            boxes
                .iter()
                .map(|&b| farthest(b, witness))
                // `f64::max` drops a NaN, so an unread box reads infinite.
                .map(|r| if r.is_finite() { r } else { f64::INFINITY })
                .fold(0.0f64, f64::max)
        })
        .filter(|r| r.is_finite())
        .fold(f64::INFINITY, f64::min);
    if reach.is_finite() {
        return Ok(reach);
    }
    // Every piece holding the witness read some box unread: the first's,
    // or the first has no box at all.
    let unread = first
        .iter()
        .copied()
        .find(|&b| !farthest(b, witness).is_finite())
        .map_or(LoopTubeRefusal::Empty, |b| {
            LoopTubeRefusal::of(b, core::slice::from_ref(&witness))
        });
    Err(CarryError::Refused(CarryRefusal::TubeUnread(unread)))
}

/// What [`pad_and_reach`] reads of a tube: the pad and the witness's
/// reach.
struct TubeRead {
    pad: f64,
    reach: f64,
}

/// How many times [`pad_and_reach`] halves each tube box for the pad:
/// into `2³` parts.
// work-bound: unspendable — every halving is made, and how wide the pad reads turns on how many
const PAD_SPLITS: u32 = 3;

/// The carrier points [`Tube::of`] reads each chain box's parts against,
/// evenly over the box's span, its ends among them.
// work-bound: unspendable — every point is read, and how wide the pad reads turns on how many
const PAD_SAMPLES: usize = 9;

/// `b` halved [`PAD_SPLITS`] times along its widest axis
/// (`Box3::split`, which keeps a refused axis refused); the parts cover
/// it.
fn parts(b: crate::ssi::enclose::Box3) -> Vec<crate::ssi::enclose::Box3> {
    (0..PAD_SPLITS).fold(vec![b], |boxes, _| {
        boxes
            .into_iter()
            .flat_map(|b| {
                let (l, r) = b.split();
                [l, r]
            })
            .collect()
    })
}

/// An upper bound on the distance from any point of `b` to any point of
/// the enclosure `p`: the diagonal of the box of per-axis far gaps
/// (`carrier_net::diagonal`), rounded up by a relative `1e-12`, far past
/// its few roundings. `NaN` where either side is refused.
fn farthest(b: crate::ssi::enclose::Box3, p: Point3<geom_core::Interval>) -> f64 {
    use geom_core::{Bounds as _, Interval};
    let gap = |s: Interval, q: Interval| {
        let far = s
            .ends()
            .zip(q.ends())
            .map_or(f64::NAN, |(s, q)| (s.hi() - q.lo()).max(q.hi() - s.lo()));
        (0.0, far)
    };
    let gaps = [gap(b.x, p.x), gap(b.y, p.y), gap(b.z, p.z)];
    crate::carrier_net::diagonal(&gaps) * (1.0 + 1e-12)
}

/// **Why a section was not carried, decided**: the section's own
/// refusal, rendered with its one recourse — every arm states its
/// sentence and its ending in one exhaustive match, and the march's own
/// refusal is ended at the door that reads it. A reading in the band and a
/// broken invariant are not this: they are [`CarryError`]'s other arms.
#[derive(Clone, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::EnumDiscriminants))]
#[cfg_attr(
    any(test, feature = "test-support"),
    strum_discriminants(name(CarryRefusalKind), derive(strum::EnumIter))
)]
pub enum CarryRefusal {
    /// A component has no carrier: classification only.
    Unminted(NoCarrier),
    /// A plane × cone section is an open conic, and a branch's exact arc
    /// over the region did not mint ([`ClassCarrier::ArcRefused`]): the
    /// arc's refusal. An arc refused in band is
    /// [`CarryError::Escalated`].
    OpenArc {
        /// Which conic the section is.
        conic: crate::OpenConic,
        /// The arc's refusal.
        source: crate::ConicArcError,
    },
    /// The general rung is not marched at this scalar.
    NoLane {
        /// The scalar, by name.
        scalar: &'static str,
    },
    /// The march refused.
    March(SsiError),
    /// A spline × implicit section's `Side` region, its section running
    /// along a side of the wall's rectangle within the band, whose row
    /// was not certified as the arc along it
    /// ([`crate::ImplicitSection::region_rows`]): its certificate's
    /// refusal. Nothing is marched there.
    SideRow(SsiError),
    /// A branch's winding was not read.
    Winds(WindsRefusal),
    /// A fitted loop's limb-2 bound stands past the pad its points are
    /// read within ([`CarriedComponent::pad`]).
    PadShort {
        /// The pad, in metres.
        pad: f64,
        /// The certificate's limb-2 bound, in metres.
        hull_sup: f64,
    },
    /// A fitted loop's uniqueness tube could not be read ([`Tube::of`]).
    TubeUnread(LoopTubeRefusal),
    /// Two arcs of a spline × implicit section whose cells
    /// ([`CarriedComponent::boxes`]) still stand within the band of each
    /// other where their refinement stopped, so a point near both would
    /// read on both ([`CarriedSection::site`]).
    PadsMeet {
        /// The pads of the two arcs' nearest cells, in metres.
        pads: [f64; 2],
        /// The least the two arcs' cells stand apart along the axis
        /// they stand farthest apart on, in metres; `NaN` where a cell
        /// did not read.
        gap: f64,
        /// Which stop ended their refinement.
        stop: PadsStop,
    },
    /// A spline component's piece walk could not run
    /// ([`SiteRefusal::Unwalked`]), standing as the walk's refusal does
    /// ([`geom::PieceWalkRefusal::refusal`]).
    Unwalked(geom::PieceWalkRefusal),
    /// A listed component's two cut ends, and its witness where it lists
    /// one, lie on two marched arcs, each within its pad and in its
    /// pieces (`PairSection::ended_by`), so no reading tells which arc is
    /// the component's: near a grazing crossing the ball cuts the section
    /// twice within an arc's pad, and a component whose two cut ends both
    /// lie by such crossings, its witness near one of them or none listed,
    /// reads on both.
    CutEndsOnTwoArcs {
        /// The component's two cut ends, in metres; `NaN` where a
        /// coordinate is not a point the scalar holds.
        ends: [[f64; 3]; 2],
        /// The pads of the first two arcs that hold all the component
        /// lists, in metres.
        pads: [f64; 2],
    },
}

impl CarryRefusal {
    /// The refusal's sentence, then its one recourse.
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<crate::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use core::fmt::Display;
        let defect: &dyn Display = &geom_core::KERNEL_DEFECT_ENDING;
        match self {
            Self::March(e) => write!(f, "{}", crate::recourse::read_at(&*e.as_section(), at)),
            Self::SideRow(e) => write!(
                f,
                "the section runs along a side of a spline wall within the band, and that \
                 side's row was not certified as its arc: {}",
                crate::recourse::read_at(&*e.as_section(), at)
            ),
            Self::Unminted(why) => write!(f, "{}. {}", why.sentence(), why.recourse()),
            Self::OpenArc { conic, source } => write!(
                f,
                "the plane cuts the cone in {}: {source}. {}",
                conic.named(),
                source.recourse()
            ),
            Self::NoLane { scalar } => write!(
                f,
                "the section is marched on the general rung, which is written at f64 and not \
                 at {scalar}. {}",
                geom_core::Recourse("run the operation at f64")
            ),
            Self::Winds(why) => write!(
                f,
                "a marched loop's turns about an operand's axis or core could not be read: {}. \
                 {}",
                why.sentence(),
                why.recourse()
            ),
            Self::PadShort { pad, hull_sup } => write!(
                f,
                "a marched loop's carrier lies {hull_sup:e} m from the surfaces, past the {pad:e} \
                 m its points are read within. {}",
                // A NaN bound is unread by any row: limb 2 decides its sup
                // on a margin, and a poisoned margin refuses the limb
                // (`ssi::certify::hull_limb`) before any certificate holds
                // it. A number past the pad is a certified bound outrunning
                // what is read: the kernel's approximation limit.
                if hull_sup.is_nan() {
                    defect
                } else {
                    &geom_core::KERNEL_LIMIT_RECOURSE
                }
            ),
            Self::TubeUnread(why) => write!(
                f,
                "a marched loop's uniqueness tube could not be read: {}. {}",
                why.sentence(),
                why.recourse()
            ),
            Self::PadsMeet {
                pads: [a, b],
                gap,
                stop,
            } => write!(
                f,
                "two arcs of the section are read in regions {gap:e} m apart, each within \
                 {a:e} m and {b:e} m of its arc, {}, so a point near both could not be read \
                 on one. {}",
                stop.sentence(),
                geom_core::move_recourse!("so the section's arcs stand farther apart")
            ),
            Self::Unwalked(why) => write!(
                f,
                "whether a marched loop's points lie on its fitted carrier could not be read: \
                 {why}. {}",
                why.recourse()
            ),
            Self::CutEndsOnTwoArcs {
                ends: [[x0, y0, z0], [x1, y1, z1]],
                pads: [a, b],
            } => write!(
                f,
                "a component of the section cut at ({x0}, {y0}, {z0}) and ({x1}, {y1}, {z1}) \
                 lies, at its cut ends and any witness, within {a:e} m and {b:e} m of two \
                 marched arcs, so it could not be read on one. {}",
                geom_core::move_recourse!(
                    "so the region's boundary cuts the section clear of a grazing crossing"
                )
            ),
        }
    }
}

crate::ended_by_write!(CarryRefusal);

/// **Why a section was not carried**: decided ([`CarryRefusal`]), a
/// reading in the band, or an invariant of the carry that does not hold.
#[derive(Clone, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::EnumDiscriminants))]
#[cfg_attr(
    any(test, feature = "test-support"),
    strum_discriminants(name(CarryErrorKind), derive(strum::EnumIter))
)]
pub enum CarryError {
    /// The section's own refusal.
    Refused(CarryRefusal),
    /// A reading in the band or poisoned.
    Escalated(CarryMargin),
    /// An invariant the carry holds by construction does not hold — the
    /// march and the classification disagree, or a structure the carry
    /// built is not the one it reads: a kernel fault, the payload naming
    /// what broke.
    Desync(&'static str),
}

crate::door_margin::door_margin! {
    /// **What a section's carry left undecided** ([`CarryError::Escalated`]).
    CarryMargin
}

impl CarryError {
    /// The refusal of a carry an undecided reading leaves open.
    pub(crate) const fn undecided(reading: Indeterminate) -> Self {
        Self::Escalated(CarryMargin::of(reading))
    }

    /// **Whether a carrier on shorter spans may be carried where this one
    /// is refused**: a loop's boxes too wide to tell its turns, two arcs'
    /// too wide to stand apart, or a reading in the band. What a branch is
    /// read in is as wide as its spans are long; every other refusal is of
    /// the section, or a fault.
    pub(crate) const fn spans_may_answer(&self) -> bool {
        matches!(
            self,
            Self::Escalated(_)
                | Self::Refused(
                    CarryRefusal::Winds(WindsRefusal::Unseparated | WindsRefusal::Unordered)
                        | CarryRefusal::PadsMeet { .. }
                )
        )
    }
}

impl From<CarryRefusal> for CarryError {
    fn from(refusal: CarryRefusal) -> Self {
        Self::Refused(refusal)
    }
}

impl CarryError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<crate::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Refused(refusal) => write!(f, "{}", crate::recourse::read_at(refusal, at)),
            // The Indeterminate's Display carries the shared two-tolerance
            // recourse exactly once.
            Self::Escalated(margin) => write!(
                f,
                "whether a reading of the marched section clears the band is undecided: {}",
                margin.reading()
            ),
            Self::Desync(what) => write!(
                f,
                "the section's carry broke an invariant it holds by construction: {what}. {}",
                geom_core::KERNEL_DEFECT_ENDING
            ),
        }
    }
}

crate::ended_by_write!(CarryError);

impl CarryRefusal {
    /// **The cap this refusal stands on**, for a reader that tells a
    /// construction not written from one whose work ran out: the march's,
    /// or a side row's certificate's ([`SsiError::ran_out`]); `None` for
    /// every other cause.
    #[must_use]
    pub const fn ran_out(&self) -> Option<geom_core::work::RanOut> {
        match self {
            Self::March(e) | Self::SideRow(e) => e.ran_out(),
            Self::Unminted(_)
            | Self::OpenArc { .. }
            | Self::NoLane { .. }
            | Self::Winds(_)
            | Self::PadShort { .. }
            | Self::TubeUnread(_)
            | Self::PadsMeet { .. }
            | Self::Unwalked(_)
            | Self::CutEndsOnTwoArcs { .. } => None,
        }
    }
}

impl CarryError {
    /// [`CarryRefusal::ran_out`]; `None` for a reading in the band or a
    /// fault.
    #[must_use]
    pub const fn ran_out(&self) -> Option<geom_core::work::RanOut> {
        match self {
            Self::Refused(refusal) => refusal.ran_out(),
            Self::Escalated(_) | Self::Desync(_) => None,
        }
    }
}

/// **Which stop ended two arcs' refinement** ([`CarryRefusal::PadsMeet`],
/// `cells::apart`): the two a refining loop stops on
/// short of its target (`geom_core::descent`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::VariantArray))]
pub enum PadsStop {
    /// Halving stopped narrowing the regions the arcs meet in: over two
    /// cycles of halvings running no half was cleared and none parted,
    /// or no cell still meeting can be halved.
    Stall,
    /// The next round would pass the bound on the cells halved.
    Work,
}

impl PadsStop {
    /// **The clause this stop is rendered by.**
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::Stall => "which halving no longer narrows",
            Self::Work => "at the bound on the work spent narrowing them",
        }
    }
}

/// **Why a marched loop's uniqueness tube could not be read**
/// ([`CarryRefusal::TubeUnread`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "test-support"), derive(strum::VariantArray))]
pub enum LoopTubeRefusal {
    /// The box chain is empty.
    Empty,
    /// A box or carrier point is certified but not finite: a coordinate
    /// past the format's range.
    NotFinite,
    /// A box or carrier point is not certified (its decoration below
    /// `Def`).
    Uncertified,
    /// A box lies outside the reach of the anchor its door read the pair
    /// about (`ssi::pose`), so it cannot be put on the world's grid.
    OffAnchor,
}

impl LoopTubeRefusal {
    /// **The one sentence this refusal is rendered by.**
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::Empty => "its box chain is empty",
            Self::NotFinite => "a box or carrier point of it is not finite",
            Self::Uncertified => "a box or carrier point of it is not certified",
            Self::OffAnchor => {
                "a box of it lies outside the reach of the point its door read the pair about"
            }
        }
    }

    /// **The recourse every rendering of this refusal ends with.**
    #[must_use]
    pub const fn recourse(self) -> &'static str {
        match self {
            // Limb 3 certified the loop over the same cover of its
            // carrier, and refuses an empty one
            // (`ssi::certify::probe_tube_analytic`). No row reaches it.
            Self::Empty => geom_core::KERNEL_DEFECT_ENDING,
            Self::NotFinite => geom_core::RANGE_ENDING,
            // A certified fit's points come from finite control points and
            // positive weights; no path to an uncertified one is known, and
            // no row reaches it.
            Self::Uncertified => geom_core::KERNEL_DEFECT_ENDING,
            // The wall lies in its net's hull, which the anchor holds
            // with half its distance to spare (`ssi::pose`); a cell's
            // enclosure past that is no reading of the wall, and no row
            // reaches it.
            Self::OffAnchor => geom_core::KERNEL_DEFECT_ENDING,
        }
    }

    /// Why `points` read nothing from a box `part` of the tube: an
    /// enclosure among them that is not certified, or else one that is
    /// and overflowed.
    fn of(part: crate::ssi::enclose::Box3, points: &[Point3<geom_core::Interval>]) -> Self {
        let certified = |p: &Point3<geom_core::Interval>| {
            [p.x, p.y, p.z]
                .into_iter()
                .all(geom_core::Interval::is_certified)
        };
        let part_certified = [part.x, part.y, part.z]
            .into_iter()
            .all(geom_core::Interval::is_certified);
        if part_certified && points.iter().any(certified) {
            Self::NotFinite
        } else {
            Self::Uncertified
        }
    }
}

impl core::fmt::Display for LoopTubeRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.sentence())
    }
}

/// One component of a carried section. Its carrier, its span and the
/// certificate of the two are private: a component is made whole, by the
/// carry or as a closed form's loop ([`Self::closed_loop`]). A reader may
/// give one another span and keep its certificate, as
/// [`PairSection::seat`] does, since the certificate names the curve and
/// the span it was proved over and is asked of those
/// ([`LocusCertificate::covers_curve`]), never of the component's.
#[derive(Clone, Debug)]
pub struct CarriedComponent<T: Real> {
    /// Its carrier, which every chord on the component is a piece of.
    carrier: StatedCurve<T>,
    /// The carrier's parameter span over the component: a closed one's
    /// is one turn from its seat ([`PairSection::seat`]).
    span: (T, T),
    /// A loop, whose span's ends are one point, or a curve with ends.
    pub shape: ComponentShape,
    /// The certificate of the fitted carrier over its whole span: the
    /// general rung's, or the spline × implicit whole reading's
    /// ([`ClassCarrier::Fitted`]); `None` for a closed form, which lies on
    /// both surfaces to rounding. A closed form whose carrier is a spline
    /// is an exact smooth arc: a plane × cone parabola's or hyperbola's
    /// ([`crate::ConicBranch::arc`]).
    certificate: Option<T::Carries<LocusCertificate<T>>>,
    /// [`Self::chart_line`]'s answer.
    line: Option<(crate::ssi::ChartAxis, f64)>,
    /// Whether it winds about each surface's carrier, in the order the
    /// section was asked of: a closed form's as classified, a fitted
    /// loop's turns about each surface's axis and core read over its
    /// narrow chain, or over its chart tube's windows where it was
    /// certified on a spline's chart ([`winds`]). An arc of a node-joined set claims
    /// nothing here (`[false, false]`): its set does
    /// ([`PairSection::node_sets`]), so a reader of a carried arc asks the
    /// set.
    pub winds: [bool; 2],
    /// **How far from its carrier a point of this component is read**,
    /// in metres; zero for a closed form. Every reading of a point
    /// against the component pads its band by it ([`Self::witness`]), and
    /// the certificate's W3 rests on it. A marched branch's is
    /// [`pad_and_reach`]'s over the boxes of its narrow chain, the
    /// narrowest rung limb 3 proves one arc over, and for an open arc
    /// over its tube's two end boxes as well ([`Tube::of`]). A fitted
    /// arc's, of a section with a spline wall, is the widest of its cells'
    /// ([`Self::boxes`]): the farthest from its carrier that the cells of
    /// its chart tube's windows stand, cut to the knot rectangles, less
    /// those cleared because the two surfaces stand past the band there,
    /// each read against the whole carrier (`cells`).
    /// Two facts make it the pad, each a limb of the C2 certificate.
    ///
    /// - **Closeness**: every point of the component lies within `pad`
    ///   of the carrier, the component being the arc limb 3's tube
    ///   holds: the exhaustiveness receipt accounts each cell of the
    ///   domain to a branch's uniqueness tube, which holds exactly one
    ///   arc, the branch's own. A marched branch's arc lies in its narrow
    ///   chain from one end of its carrier to the other (limb 3 proves
    ///   that chain one arc spanning the carrier), so a marched loop,
    ///   which has no other part, lies in the narrow chain's boxes, and
    ///   the pad is the farthest any of them stands from the carrier. An
    ///   open arc runs on past its carrier's two ends; what the tube
    ///   holds of it there lies in the tube's first and last boxes, one
    ///   piece a box, and the pad is read over those two as well. It
    ///   does not bound the rest of the tube, which is wider, and need
    ///   not: no point of the component lies there. A fitted spline ×
    ///   implicit arc's pad bounds every point of its chart tube the
    ///   partner's form does not clear, which the section's points are
    ///   among. And limbs 1 and 2 put the carrier within `hull_sup` of
    ///   each surface, which the pad holds, so a point of the carrier
    ///   lies within the pad of each surface too. A marched branch's
    ///   pad is at least its narrow chain's rung, so a limb-2 bound past
    ///   it is a certificate outrunning its own proof, and refuses
    ///   ([`CarryRefusal::PadShort`]). A
    ///   cell's is read off what the partner's form leaves of the tube
    ///   and narrows as the cell is halved, so it can fall under a
    ///   limb-2 bound that is sound and merely loose (the bound is on
    ///   the carrier's distance from the surfaces, not on the section's
    ///   from the carrier): a cell reads the larger of the two.
    /// - **Uniqueness**: limb 3's tube holds this component's arc alone,
    ///   but in a node's cube at an end, which the node's other arcs meet
    ///   (C2's node end), and a point is read on an arc by its cells, not
    ///   by its tube. Two
    ///   fitted spline × implicit arcs' cells are refined until they
    ///   stand apart by more than the band they are read within, or the
    ///   arcs carry neither ([`CarryRefusal::PadsMeet`]); a point read
    ///   on two components is not chosen between: it desyncs. A listed
    ///   component's cut end is read with the component's other points
    ///   instead (`PairSection::ended_by`).
    pub pad: f64,
    /// **How far the witness may stand from the component**, in metres;
    /// zero for a closed form. It is the farthest a piece whose span
    /// holds the witness's parameter reaches from the witness
    /// ([`pad_and_reach`]): limb 3 puts a piece of the component in every
    /// piece, a box of a marched branch's narrow chain or the cells of a
    /// fitted arc's chart window, so for an arc whose pcurve is one span
    /// it is about half the arc. The certificate's W3 reads the witness
    /// within it.
    pub reach: f64,
    /// A point of the carrier, `carrier(mid)`: the witness the component
    /// is read by.
    pub witness: Point3<T>,
    /// **The cells a site is read in** (C5's carry), empty for a marched
    /// loop and a closed form, which are read whole: a fitted
    /// arc's surviving cells (`cells`), each an
    /// enclosure of the cell's image on the wall with the farthest it
    /// stands from the carrier. Every point of the component lies in one,
    /// so a site reads the pad of the boxes it lies in, and a site in
    /// none is not on the component ([`Self::witness`]); they are the
    /// regions the carry holds the section's arcs apart by. A node's own
    /// box is marked with the node ([`PadBox::node`]): a site in it and
    /// not at the node escalates ([`CarriedSection::site`]).
    /// [`Self::pad`] is the widest of them.
    pub boxes: Vec<PadBox>,
    /// **The pieces that hold the component, with the carrier's run over
    /// each** (C2 limb 3), in the carrier's order: a marched branch's narrow
    /// chain, with an open arc's two end boxes of the tube; empty for a closed form,
    /// whose foot is found in closed form. A site's foot is read over the run
    /// of every piece it lies in, the least gap kept, and a site in none is
    /// not on the component ([`Self::witness`]), so its parameter is the
    /// certificate's place for it and the sites' order along the component
    /// follows from the pieces'.
    pub runs: Vec<TubeRun>,
}

/// **A march's branches as the carry matches them**, a geometry over a
/// scalar ([`geom_core::OverScalar`]): what says which branch a point lies
/// on. The projection holds no certificate, which no match reads. It runs only
/// where a scalar with a tangent holds branches, and none does today: a
/// dual's carry refuses before it marches any.
struct Branches;

impl geom_core::OverScalar for Branches {
    type At<S: Real> = Vec<CarriedComponent<S>>;

    fn projected<S: Real>(x: &Vec<CarriedComponent<S>>) -> Vec<CarriedComponent<S::Value>> {
        x.iter()
            .map(|c| CarriedComponent {
                carrier: c.carrier.projected(),
                span: c.span.projected(),
                shape: c.shape,
                certificate: None,
                line: c.line,
                winds: c.winds,
                pad: c.pad,
                reach: c.reach,
                witness: c.witness.projected(),
                boxes: c.boxes.clone(),
                runs: c.runs.clone(),
            })
            .collect()
    }
}

/// **One cell of a component and the pad a site in it reads**
/// ([`CarriedComponent::boxes`]): an enclosure of the cell's image on
/// the wall, in metres, the farthest a point of it stands from the
/// carrier, and the node it holds, where it is a node's box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadBox {
    /// The image's least corner.
    pub lo: [f64; 3],
    /// The image's greatest corner.
    pub hi: [f64; 3],
    /// The farthest a point of the image stands from the carrier.
    pub pad: f64,
    /// The node, by its index among the section's, whose box this is
    /// (C2's node end); `None` for a box of the arc's own.
    pub node: Option<usize>,
}

impl PadBox {
    /// Whether `p` lies in the box widened by `by` along each axis.
    ///
    /// # Errors
    ///
    /// [`SiteRefusal::Desync`] where a coordinate of `p` is not a point
    /// the scalar holds: the boxes are read at `f64`, where a site read
    /// box by box stands.
    fn holds<T: Decide>(&self, p: Point3<T>, by: f64) -> Result<bool, SiteRefusal> {
        box_holds((self.lo, self.hi), p, by)
    }
}

/// The least and greatest corners of the enclosure `b`, `None` where a
/// side of it is not a certified interval.
fn box_corners(b: crate::ssi::enclose::Box3) -> Option<([f64; 3], [f64; 3])> {
    use geom_core::Bounds;
    let [x, y, z] = [b.x.ends()?.pair(), b.y.ends()?.pair(), b.z.ends()?.pair()];
    Some(([x.0, y.0, z.0], [x.1, y.1, z.1]))
}

impl PadBox {
    /// The box of an enclosure `b` whose points stand within `pad` of
    /// the carrier, `None` where a side of `b` is not a certified
    /// interval.
    fn of(b: crate::ssi::enclose::Box3, pad: f64, node: Option<usize>) -> Option<Self> {
        let (lo, hi) = box_corners(b)?;
        Some(Self { lo, hi, pad, node })
    }
}

/// Whether `p` lies in the box `(lo, hi)` widened by `by` along each
/// axis ([`PadBox::holds`], [`TubeRun::holds`]).
fn box_holds<T: Decide>(
    (lo, hi): ([f64; 3], [f64; 3]),
    p: Point3<T>,
    by: f64,
) -> Result<bool, SiteRefusal> {
    let mut inside = true;
    for ((c, lo), hi) in [p.x, p.y, p.z].into_iter().zip(lo).zip(hi) {
        let x = c.point_value().ok_or(SiteRefusal::Desync(
            "a site read box by box is not a point the scalar holds",
        ))?;
        inside &= lo - by <= x && x <= hi + by;
    }
    Ok(inside)
}

/// **Where a component's carrier passes a site** ([`CarriedComponent::witness`]):
/// a place to seek the site's foot from.
#[derive(Clone, Copy, Debug)]
enum Witness<T: Real> {
    /// The foot itself, on a carrier read in closed form or by its own foot,
    /// which moves as that says.
    Foot(T),
    /// A foot searched over a tube piece's run, which may be the run's end: a
    /// selection, that the site's foot is settled from
    /// ([`CarriedComponent::polished`]).
    Searched(T::Value),
}

/// A witness, with how far along another candidate could lie.
type Reaching<T> = (Witness<T>, Option<Reach>);

/// A tube run's ends, places a foot is searched between. The runs cover the
/// component wherever they are cut, and the foot is read by its gap from the
/// carrier, so its reader decides alike wherever a cut had been.
fn run_window<T: Real>(r: &TubeRun) -> (T, T) {
    (T::from_place(r.run.0), T::from_place(r.run.1))
}

/// **One piece of a component's tube and the carrier's run over it**
/// ([`CarriedComponent::runs`]): an enclosure of the piece in metres (a
/// marched loop's chain box, the hull of a fitted arc's cells in one
/// chart window), and
/// the carrier's parameter run over that piece (C2 limb 3: the piece holds
/// a piece of the component, the carrier's over the run). It is where on
/// the carrier a site in the box lies: [`CarriedComponent::witness`] reads
/// its foot over the run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TubeRun {
    /// The piece's least corner.
    pub lo: [f64; 3],
    /// The piece's greatest corner.
    pub hi: [f64; 3],
    /// The carrier's parameter run over the piece.
    pub run: (f64, f64),
}

impl TubeRun {
    /// The run of a piece whose enclosure is `b`, `None` where a side of
    /// it is not a certified interval.
    fn of(b: crate::ssi::enclose::Box3, run: (f64, f64)) -> Option<Self> {
        let (lo, hi) = box_corners(b)?;
        Some(Self { lo, hi, run })
    }

    /// Whether `p` lies in the piece widened by `by` along each axis.
    ///
    /// # Errors
    ///
    /// As [`PadBox::holds`].
    fn holds<T: Decide>(&self, p: Point3<T>, by: f64) -> Result<bool, SiteRefusal> {
        box_holds((self.lo, self.hi), p, by)
    }
}

impl<T: Real> CarriedComponent<T> {
    /// **Whether the component is a closed form**, on both surfaces to
    /// rounding and owing no certificate: it holds none, and none of the
    /// tube's pieces or cells that only a fitted carrier is read by. A
    /// component with those and no certificate is one stripped of its
    /// evidence, and is not exact.
    #[must_use]
    pub fn is_exact(&self) -> bool {
        self.certificate.is_none() && self.runs.is_empty() && self.boxes.is_empty()
    }

    /// Its carrier.
    #[must_use]
    pub fn carrier(&self) -> &StatedCurve<T> {
        &self.carrier
    }

    /// The carrier's parameter span over the component.
    #[must_use]
    pub fn span(&self) -> (T, T) {
        self.span
    }

    /// The certificate of a fitted carrier, as the scalar holds one, for
    /// an edge door to read ([`crate::Kept::Component`]); `None` for a
    /// closed form.
    #[must_use]
    pub fn certificate(&self) -> Option<&T::Carries<LocusCertificate<T>>> {
        self.certificate.as_ref()
    }

    /// **The line of a spline wall's chart that the component is**, where it was
    /// known as one ([`crate::screw_stand`], and a plane through a pole): the parameter
    /// that it holds, and where. Its carrier runs along it at the chart's
    /// own parameter.
    #[must_use]
    pub fn chart_line(&self) -> Option<(crate::ssi::ChartAxis, f64)> {
        self.line
    }

    /// **The carrier, where the component's certificate covers it over
    /// `span`** ([`LocusCertificate::covers_curve`]): the evidence that
    /// the piece lies on both surfaces. Refused for a closed form, which
    /// needs none, and for a span outside what was proved. A dual holds no
    /// certificate to ask, and no fitted component either: no scalar but
    /// `f64` marches one ([`SsiLane::marched`]).
    ///
    /// # Errors
    ///
    /// [`PieceUncovered`].
    pub fn certified_piece(&self, span: (T, T)) -> Result<&Curve3<T>, PieceUncovered> {
        let held = self.certificate.as_ref().ok_or(PieceUncovered)?;
        T::certified(Piece {
            held,
            carrier: &self.carrier,
            span,
        })?;
        Ok(&self.carrier)
    }
}

/// Whether a component's certificate covers its carrier over a span, as a
/// certify half ([`CarriedComponent::certified_piece`]).
struct Piece<'a, T: Real> {
    held: &'a T::Carries<LocusCertificate<T>>,
    carrier: &'a Curve3<T>,
    span: (T, T),
}

/// No certificate of the component's covers its carrier over the span
/// asked ([`CarriedComponent::certified_piece`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceUncovered;

impl<T: Real> geom_core::CertifyHalf<T> for Piece<'_, T> {
    type Record = ();
    type Finding = PieceUncovered;

    // bounds: certify-half — PR 8100's clause: Piece's run restates what CertifyHalf declares to
    // read a certificate's own containment; it reads no bracket itself
    fn run(self) -> Result<(), PieceUncovered>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        if T::held(self.held).covers_curve(self.carrier, self.span) {
            Ok(())
        } else {
            Err(PieceUncovered)
        }
    }
}

impl<T: Decide> CarriedComponent<T> {
    /// **A closed form's loop: the whole of `curve`**, one period of it
    /// from parameter zero, read by its closed-form foot (no pad, no
    /// pieces, no certificate), winding about each surface as `winds`
    /// says. `None` where `curve` does not repeat. The classification's
    /// closed components are these; so is a closed conic a reader orders
    /// sites along by foot parameter with no section behind it (`topo`'s
    /// join, a germ along a conic edge).
    #[must_use]
    pub fn closed_loop(curve: &Curve3<T>, winds: [bool; 2]) -> Option<Self> {
        let turn = curve.period()?;
        Some(CarriedComponent {
            line: None,
            carrier: StatedCurve::new(curve.clone()),
            span: (T::zero(), turn.length()),
            shape: ComponentShape::Loop,
            certificate: None,
            winds,
            pad: 0.0,
            reach: 0.0,
            witness: curve.eval(turn.half()),
            boxes: Vec::new(),
            runs: Vec::new(),
        })
    }

    /// **A row's component on a stated curve**, with no certificate, no
    /// pads and no pieces: what a closed form's is, of any `shape`.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn uncertified(carrier: Curve3<T>, span: (T, T), shape: ComponentShape) -> Self {
        CarriedComponent {
            line: None,
            witness: carrier.mid_point(span.0, span.1),
            carrier: StatedCurve::new(carrier),
            span,
            shape,
            certificate: None,
            winds: [false, false],
            pad: 0.0,
            reach: 0.0,
            boxes: Vec::new(),
            runs: Vec::new(),
        }
    }

    /// A row's component with the pads a fitted one is read by.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn with_boxes(self, boxes: Vec<PadBox>) -> Self {
        CarriedComponent { boxes, ..self }
    }

    /// Whether it is a loop.
    #[must_use]
    pub fn closed(&self) -> bool {
        self.shape == ComponentShape::Loop
    }

    /// **Where the point `p` of the section lies against this
    /// component**: its foot on the carrier where `p` is within the band
    /// padded by [`Self::pad`] ([`Curve3::on_carrier`], [`Band::padded`]),
    /// `None` where it is past it. The foot is read over the carrier's run
    /// of every tube piece `p` lies in, each widened by the band's
    /// escalation, and the least gap kept ([`Self::runs`],
    /// [`Curve3::foot_within`], [`geom::Foot::least`]): the pieces are the
    /// certificate's place for a point of the component, so the sites'
    /// order follows from the pieces', not from which stationary point a
    /// search lands on. `On` certifies only a witness within the padded
    /// band, so the foot is certified too: its along-residual is decided
    /// zero ([`Self::foot_along`]), and the parameter returned is the
    /// site's orthogonal foot within the band's zero, its place along the
    /// component, or the span's end of an open one it stands past;
    /// otherwise the reading escalates. A point in no piece is not on the component: every point
    /// of it lies in its pieces. A component with no runs (a closed
    /// form) reads its foot on the whole carrier. Where the component is
    /// read by its cells ([`Self::boxes`]) the pad is the widest of the
    /// boxes `p` lies in, each widened by the band's escalation, and
    /// `None` where it lies in none: every point of the component lies in
    /// one. Which
    /// component a point lies on is [`Self::witness`]'s reading alone, the
    /// carry's and [`CarriedSection::site`]'s; this is the site's place on
    /// it.
    ///
    /// # Errors
    ///
    /// [`SiteRefusal`]: an undecided reading escalates.
    pub fn reads(&self, p: Point3<T>, band: Band) -> Result<Option<T>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        let Some(witness) = self.witness(p, band)? else {
            return Ok(None);
        };
        self.foot_along(p, witness, band).map(Some)
    }

    /// **Whether `p` lies on this component, and where the carrier
    /// passes within its padded band**: [`Self::reads`] short of the
    /// foot's certificate. The carry asks this alone ([`Self::holds`]):
    /// which component a point lies on, never its place along it.
    fn witness(&self, p: Point3<T>, band: Band) -> Result<Option<Reaching<T>>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        use geom::OnCarrier;
        let pad = if self.boxes.is_empty() {
            self.pad
        } else {
            let mut held: Option<f64> = None;
            for b in &self.boxes {
                if b.holds(p, band.escalate())? {
                    held = Some(held.map_or(b.pad, |a| a.max(b.pad)));
                }
            }
            match held {
                Some(pad) => pad,
                None => return Ok(None),
            }
        };
        let padded = band
            .padded(pad)
            .map_err(|_| SiteRefusal::Desync(TUBE_PADS_NO_BAND))?;
        // The foot over each tube piece `p` lies in, the least gap kept
        // (`geom::Foot::least`, ledger row F32).
        let mut foot: Option<geom::Foot<'_, T>> = None;
        for r in &self.runs {
            if !r.holds(p, band.escalate())? {
                continue;
            }
            let (r0, r1) = run_window(r);
            let at = self
                .carrier
                .foot_within(p, (r0, r1), geom::mid_param(r0, r1), padded);
            foot = Some(foot.map_or(at, |f| f.least(at)));
        }
        // Every point of the component lies in its pieces: a point
        // in none is not on it, as a point in none of its boxes is not.
        // A closed form has no pieces, and reads its foot on the whole
        // carrier, in closed form.
        let foot = match foot {
            Some(foot) => foot,
            None if !self.runs.is_empty() => return Ok(None),
            None => self.carrier.foot(p, self.span.0, padded),
        };
        match foot.on_carrier(padded) {
            Ok(OnCarrier::On { t, reach, .. }) => {
                let place = |t: T| {
                    if self.runs.is_empty() {
                        Witness::Foot(t)
                    } else {
                        Witness::Searched(t.without_tangent())
                    }
                };
                Ok(self
                    .within_span(t.recorded(), reach, band)?
                    .map(|t| (place(t), reach)))
            }
            Ok(OnCarrier::Off) => Ok(None),
            Err(refusal) => Err(SiteRefusal::on_carrier(refusal)),
        }
    }

    /// **The site `p`'s place on this component, from its witness `t`**:
    /// `t` where it is the site's orthogonal foot within the band's zero
    /// along the carrier (`SectionSiteRead::SiteFootAlong`), or the end of an
    /// open component that `p` stands past. `On` decides only that the
    /// carrier passes within the padded band of `p` at `t`, so a witness
    /// may stand along from the foot by up to the pad. The along-residual
    /// `a = t̂·(p − C(t))` is read instead: along the carrier
    /// `d/ds [t̂·(p − C)] = κ n̂·(p − C) − 1`, so within an arc `L` of
    /// `t`, where `p` stands within `r = |p − C(t)| + L` of the carrier
    /// and its curvature is at most `κ`
    /// ([`geom::carrier_speed::curvature_hi_over`]), the residual falls at
    /// least `1 − κ·r` per metre, and its zero, the orthogonal foot, lies
    /// within `|a| / (1 − κ·r)` of `t`. The fall is positive where `p`
    /// stands nearer the carrier than its curvature radius, `1/κ − r`
    /// decided positive (`SectionSiteRead::SiteFootBend`); the bound is then
    /// decided zero, with `L` the band's escalation, which a zero verdict
    /// lies inside. Otherwise the place is an end
    /// ([`Self::past_its_end`]), or the reading escalates.
    ///
    /// # Errors
    ///
    /// [`SiteRefusal::Escalated`] where neither holds: a site past the
    /// carrier's curvature radius (the bend's refusal), or the residual
    /// in the band or past it, a witness standing off its foot.
    fn foot_along(&self, p: Point3<T>, witness: Reaching<T>, band: Band) -> Result<T, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        self.polished(p, witness, band)?
            .read_by(|t, reach| self.foot_read_at(p, (t, reach), band))
    }

    /// [`Self::foot_along`]'s reading at the place `t`, for every candidate
    /// within `reach` of it.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the foot's decided step, then the carrier's end read where the step runs past it: one is spliced and the other superseded as the end decides"
    )]
    fn foot_read_at(
        &self,
        p: Point3<T>,
        (t, reach): (T, Option<Reach>),
        band: Band,
    ) -> Result<T, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        use geom::carrier_speed::{
            curvature_hi, curvature_hi_over, param_reach, speed_inf_between,
        };
        use geom_core::SizedPass;
        use geom_core::k_stats::{decide_reported, gate_rejection, sealed};
        let (at, d1) = self.carrier.ders1(t);
        let off = p - at;
        let along = d1.dot(off) / d1.norm();
        let arc = band.escalate_width().at::<T>();
        // Over the parameter run the arc spans at most, and over the whole
        // carrier where its least speed gives no such run. The arc stays
        // inside the run the whole carrier's least speed gives it, so the
        // least speed over that run alone bounds it too.
        let run = param_reach(&self.carrier, arc).map_or_else(
            || curvature_hi(&self.carrier),
            |w| {
                let w = arc / speed_inf_between(&self.carrier, t - w, t + w).get();
                curvature_hi_over(&self.carrier, (t - w, t + w))
            },
        );
        // Raised to the least positive normal it is still a bound on the
        // curvature, and its reciprocal a finite radius at every scalar: a
        // straight carrier's `κ = 0` is a radius past any reach, where
        // `1 / [0, 0]` (or `1 / [0, k]`) is no enclosure at `Interval`. A
        // refused bound stays refused.
        let kappa = run.max(T::from_f64(f64::MIN_POSITIVE));
        let r = off.norm() + arc;
        let decided = sealed(|| {
            // The curvature radius less the site's reach, a length.
            let bend = decide_reported(
                SectionSiteRead::SiteFootBend,
                Margin::of(T::one() / kappa - r),
                band,
            )?;
            if bend.sign != Sign::Positive {
                return Err(gate_rejection(
                    SectionSiteRead::SiteFootBend,
                    bend,
                    band,
                    SizedPass::Positive,
                ));
            }
            let fall = T::one() - kappa * r;
            // The arc to the foot in metres: the residual, a projection
            // onto the unit tangent, lengthened by the pure number
            // `1 / fall ≥ 1`. A length scaled by a dimensionless factor.
            // Another candidate's differs by the reach to first order alone,
            // since its fall is another too: in the band, by some 1e-8 of the
            // reach at a metre's radius.
            let to_foot = geom_core::solved::decide_lengthened(
                SectionSiteRead::SiteFootAlong,
                Margin::of(along.abs() / fall),
                if geom::one_foot::mutant("foot-along-without-reach") {
                    None
                } else {
                    reach
                },
                band,
            )?;
            if to_foot.sign == Sign::Zero {
                return Ok(());
            }
            Err(gate_rejection(
                SectionSiteRead::SiteFootAlong,
                to_foot,
                band,
                SizedPass::Zero,
            ))
        });
        if decided.look().is_ok() {
            return decided
                .splice()
                .map(|()| t)
                .map_err(|e| SiteRefusal::undecided(e.erased()));
        }
        let end = sealed(|| self.past_its_end(t, along, band));
        if let Some(at) = *end.look() {
            let (_foot, _end) = (decided.superseded(), end.splice());
            return Ok(at);
        }
        let _no_end = end.superseded();
        decided
            .splice()
            .map(|()| t)
            .map_err(|e| SiteRefusal::undecided(e.erased()))
    }

    /// **The witness `t` settled on the site's orthogonal foot**
    /// ([`geom::one_foot`]): searched at `f64` from the witness, held to
    /// an open component's span, admitted at `T`, and kept where every
    /// candidate the admission and the witness allow stands within the
    /// pad and the band's escalation of each other, the farthest a
    /// witness stands from its foot (`SectionSiteRead::SiteFootWindow`). With
    /// how far along another candidate could lie: the admission's reach
    /// where it is kept, the witness's own otherwise. A place and no
    /// verdict, so neither the search nor the choice is on the record
    /// ([`Curve3::seek_foot`]; ledger row F66): [`Self::foot_along`] decides
    /// what it returns, for every candidate within its reach. It frees a
    /// foot the tube piece's run clamped, and one the carrier's own foot
    /// left short. A closed form (no pad) keeps its witness: its foot is
    /// found on the exact carrier, in closed form or by that carrier's
    /// own foot. A witness searched over a tube piece becomes a parameter here
    /// and moves as the site's foot, by the step of the foot's equation where
    /// the witness stands. It stands off the foot by up to the pad, so that
    /// rate is the foot's to the order of the pad times the carrier's
    /// curvature. It is handed on only where no foot is found or the foot is
    /// past the window, and [`Self::foot_along`] answers with it only where it
    /// is the foot within the band's zero.
    ///
    /// # Errors
    ///
    /// [`SiteRefusal::Escalated`] where the foot is admitted at the base
    /// and its slope's enclosure straddles zero at a dual
    /// ([`geom::one_foot::FootRefusal::FlatSlope`]).
    fn polished(
        &self,
        p: Point3<T>,
        (witness, reach): Reaching<T>,
        band: Band,
    ) -> Result<geom::Sought<T>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        use geom::one_foot::{FootRefusal, FootUnsettled};
        use geom_core::SpanLocate as _;
        use geom_core::k_stats::Pick;
        let t = match witness {
            Witness::Foot(t) => t,
            Witness::Searched(t) => {
                let [t] = T::found([t], |[t]| {
                    let (c, d) = self.carrier.ders1(t);
                    [geom::one_foot::foot_step(p, (c, d, self.carrier.deriv2(t)))]
                });
                t
            }
        };
        let witness = geom::Sought::at(t, reach);
        if self.pad <= 0.0 {
            return Ok(witness);
        }
        let place = |x: T| x.without_tangent().middle().unwrap_or(f64::NAN);
        let ascending = place(self.span.0) <= place(self.span.1);
        let hold = (!self.closed()).then_some(if ascending {
            (self.span.0, self.span.1)
        } else {
            (self.span.1, self.span.0)
        });
        // A section site holds only a band: the session box stands for the
        // run's `R` until a `Tol` reaches it.
        let box_reach = geom_core::tolerance::SESSION_BOX_EXTENT;
        let foot = match self.carrier.seek_foot(p, t, hold, band, box_reach) {
            Ok(foot) => foot,
            // A foot admitted at the base whose tangent has no bound: the
            // slope's enclosure straddles zero, and the site's place has
            // no derivative to carry. The slope decided zero is a site at
            // the carrier's centre of curvature, which the bend refuses
            // (`SectionSiteRead::SiteFootBend`): the witness stands for it.
            Err(FootUnsettled::Refused(FootRefusal::FlatSlope(Some(why)))) => {
                return Err(SiteRefusal::undecided(why));
            }
            // No foot: the witness stands, its own reach with it, and
            // `foot_along` decides what it reads there.
            Err(_) => return Ok(witness),
        };
        // A smaller box may have a shorter pad: a steer refuses nothing, so
        // whether its refusal is final is not read.
        let window = Room::at_every_box(self.pad + band.escalate());
        // Either place is read by `foot_along`, so which one is no reading.
        let pick = foot.read_by(|at, along| {
            let moved = Margin::of(-(self.carrier.eval(at) - self.carrier.eval(t)).norm());
            geom_core::k_stats::steer(
                SectionSiteRead::SiteFootWindow,
                moved.less_reach_in(
                    window,
                    if geom::one_foot::mutant("window-without-reach") {
                        None
                    } else {
                        Reach::both(along, reach)
                    },
                ),
                "F66",
            )
        });
        Ok(match pick {
            Pick::Positive => foot,
            Pick::Negative | Pick::Tie => witness,
        })
    }

    /// **The end of this open component that the site stands past**,
    /// `t` its witness: the along-residual `along` decided pointing out
    /// of the span (`SectionSiteRead::SiteFootPastEnd`), and `t` within the
    /// zero of that end (`SectionSiteRead::SiteFootAtEnd`, metered at the
    /// speed's sup between them). There the end is the component's
    /// nearest point to the site, its foot on the arc: a cut end or a
    /// node a march stops short of reads there. `None` otherwise.
    fn past_its_end(&self, t: T, along: T, band: Band) -> Option<T> {
        use geom_core::k_stats::decide;
        if self.closed() {
            return None;
        }
        let end = match decide(SectionSiteRead::SiteFootPastEnd, Margin::of(along), band) {
            Ok(Sign::Positive) => self.span.1,
            Ok(Sign::Negative) => self.span.0,
            _ => return None,
        };
        let sup = geom::carrier_speed::speed_sup_between(&self.carrier, t, end);
        matches!(
            decide(
                SectionSiteRead::SiteFootAtEnd,
                Margin::metered_sup((end - t).abs(), sup),
                band
            ),
            Ok(Sign::Zero)
        )
        .then_some(end)
    }

    /// **Whether the foot parameter `t` lies within the span**, where
    /// that is a question: on an open arc of a circle or an ellipse,
    /// whose carrier runs on past the span's ends round the whole conic,
    /// and on an open component on a line with an end at a node, read at
    /// each end as below ([`clear_of`]). The test is the node end, not the
    /// pair: today only plane × cone's apex node mints a line component
    /// with one (its rays, `pair_section::plane_cone::apex_node`). Any
    /// other line component reads no span: its foot is its own wherever
    /// it falls on the line.
    /// `t` is read in the turn the span starts, and decided under its
    /// last end by its gap from that end in metres
    /// ([`Span::end_gap`](crate::curve_pair::Span::end_gap), at the inf of
    /// the carrier's speed over the gap: `SectionSiteRead::SiteInSpan`); a closed
    /// form's other component on its
    /// conic takes the rest. A foot at the span's end stands within the
    /// band of its end's node, which every reading of a site tests first
    /// ([`at_node`]): one decided off the node and reaching here lies
    /// within the band of two arcs crossing there, and escalates, as an
    /// undecided one does. Any other component's foot is its own.
    ///
    /// **`t` is a witness** ([`Self::witness`]): a parameter where the
    /// carrier passes within the zero of the site, which
    /// [`Self::reads`] then certifies as its foot. Any point of the
    /// carrier within the zero of the site lies within twice the zero of
    /// the witness's, the foot among them, so a site is excluded only
    /// where its witness stands past the span's end by the band's
    /// escalation and that twice the zero more
    /// (`SectionSiteRead::SiteInSpanPast`, the overshoot metered at the inf over
    /// the gap, so "farther than that" is sound), whatever the band's ratio
    /// of the two. The desync, a witness past the end by less than that
    /// reach, is read at the sup (`SectionSiteRead::SiteInSpanPastNear`), so
    /// "nearer than that" is sound; where the two meters disagree the
    /// site escalates on both bounds. That reach is the zero's because a
    /// conic component is a closed form, which carries no pad: a pad would
    /// widen the carrier's points within the reading of the site by twice
    /// itself, and only a fitted component has one, on a spline carrier,
    /// which returns above. A conic component with a pad is a desync.
    ///
    /// `along` is the foot's reach along the carrier, read at both ends;
    /// `None` where the foot has no other candidate, and each end is then
    /// read by `t`'s gap alone.
    /// At the stop it widens the inside reading and the past reach. At
    /// the start, `t` is read in the turn at or above it (`at_or_above`),
    /// so `t` itself is never past it; but a candidate within `along`
    /// below it is, and where the gap to the start is not decided past
    /// `along` (`SectionSiteRead::SiteInSpan`), the site straddles the start:
    /// inside by its own gap, outside by its reach
    /// (`SectionSiteRead::SiteInSpanPastStraddle`).
    fn within_span(
        &self,
        t: T,
        along: Option<Reach>,
        band: Band,
    ) -> Result<Option<T>, SiteRefusal> {
        use crate::curve_pair::{Span, SpanEnd};
        // A ray on a line from a node, read against both ends: it
        // shares its line with the ray leaving the node the other way
        // (plane × cone's apex), so the line alone does not say which a
        // site is on. A line component with no node end reads no span.
        let from_a_node = matches!(
            self.shape,
            ComponentShape::Open { ends } if ends.nodes.start.is_some() || ends.nodes.end.is_some()
        );
        if self.carrier.as_line().is_some() && from_a_node {
            let span = Span::new(&self.carrier, self.span);
            let clear = clear_of(&span, t, SpanEnd::Start, along, band)?
                && clear_of(&span, t, SpanEnd::Stop, along, band)?;
            return Ok(clear.then_some(t));
        }
        // An open conic component, read in its carrier's own period.
        let (Some(_), Some(turn), false) =
            (self.carrier.conic(), self.carrier.period(), self.closed())
        else {
            return Ok(Some(t));
        };
        if self.pad > 0.0 {
            return Err(SiteRefusal::Desync(
                "a conic component carries a pad, which a closed form never does",
            ));
        }
        let t = turn.at_or_above(t, self.span.0);
        use crate::curve_pair::GapMeter;
        use geom_core::NonzeroSign;
        use geom_core::k_stats::{decide_nonzero_reported, straddle};
        // The gap to the last end, metered over the gap itself
        // (`Span::end_gap`). Each acted-on side is read under the meter
        // that makes it sound: inside, and past by more than twice the
        // zero, at the inf (`Clear`); nearer than twice the zero, the
        // desync, at the sup (`Within`).
        let span = Span::new(&self.carrier, self.span);
        let along = if geom::one_foot::mutant("within-span-without-along") {
            None
        } else {
            along
        };
        if let Some(along) = along {
            let gap = span.end_gap(t, SpanEnd::Start, GapMeter::Clear);
            let past_start =
                decide_nonzero_reported(SectionSiteRead::SiteInSpan, gap.less_reach(along), band)
                    .map_err(|e| SiteRefusal::undecided(e.erased()))?;
            if past_start.0 == NonzeroSign::Negative {
                // `t` at or above the start: its own gap, less the reach
                // read the other way, is no reading past it.
                let own = decide_nonzero_reported(
                    SectionSiteRead::SiteInSpan,
                    gap.plus_reach(along),
                    band,
                )
                .map_err(|e| SiteRefusal::undecided(e.erased()))?;
                return Err(SiteRefusal::undecided(
                    straddle(
                        SectionSiteRead::SiteInSpanPastStraddle,
                        settled_of(past_start),
                        settled_of(own),
                        band,
                    )
                    .erased(),
                ));
            }
        }
        Ok(clear_of(&span, t, SpanEnd::Stop, along, band)?.then_some(t))
    }

    /// **This component's end at the node `n`** ([`ArcPlace::AtEnd`]),
    /// the one leaving along `ray` where the germ reading it names one
    /// (its line and sense, [`NodeEnd`]): an arc with both ends at one
    /// node is read at it by the end its germ leaves along, and a germ
    /// naming a ray reads an arc's one end there only where it is that
    /// end's own.
    ///
    /// # Errors
    ///
    /// [`SiteRefusal::Desync`] where it has no end at `n`; where both are
    /// at `n` and `ray` names neither, or none is named; and where `ray`
    /// is named and the one end at `n` leaves along another.
    pub fn end_at(
        &self,
        n: usize,
        ray: Option<(NodeLine, RaySense)>,
    ) -> Result<ArcPlace<T>, SiteRefusal> {
        let ComponentShape::Open { ends } = self.shape else {
            return Err(SiteRefusal::Desync(
                "a site at a node lies on a component with no end there",
            ));
        };
        let at = |end: Option<NodeEnd>| end.filter(|e| e.node == n);
        let named = |end: NodeEnd| ray.is_none_or(|r| r == (end.line, end.sense));
        let start = ArcPlace::AtEnd {
            t: self.span.0,
            end: SpanEnd::Start,
        };
        let finish = ArcPlace::AtEnd {
            t: self.span.1,
            end: SpanEnd::End,
        };
        match (at(ends.nodes.start), at(ends.nodes.end)) {
            (Some(a), Some(b)) => match ray {
                Some(_) if named(a) && !named(b) => Ok(start),
                Some(_) if named(b) && !named(a) => Ok(finish),
                _ => Err(SiteRefusal::Desync(
                    "an arc with both ends at one node is read at it by the end its germ \
                     leaves along, and the germ names neither",
                )),
            },
            (Some(a), None) if named(a) => Ok(start),
            (None, Some(b)) if named(b) => Ok(finish),
            (Some(_), None) | (None, Some(_)) => Err(SiteRefusal::Desync(
                "a site at a node is read off the end its germ does not leave along",
            )),
            (None, None) => Err(SiteRefusal::Desync(
                "a site at a node lies on a component with no end there",
            )),
        }
    }

    /// **Where the site `p` stands on this component**, the section's
    /// reading of a site ([`CarriedSection::site`]) asked of a component
    /// already named: the node among `nodes` it stands at, tested first,
    /// read as this component's end there; otherwise its foot.
    ///
    /// # Errors
    ///
    /// [`SiteRefusal`]: a site off this component, or at a node it has no
    /// single end at, is a desync.
    pub fn place(
        &self,
        nodes: &[SectionNode<T>],
        p: Point3<T>,
        band: Band,
    ) -> Result<ArcPlace<T>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        self.place_leaving(nodes, p, |_, _| Ok(None), band)
    }

    /// [`Self::place`], where a site at a node is read as the end `ray`
    /// names there ([`Self::end_at`]): `ray` is asked of the node and its
    /// index, and names the ray the reader leaves or arrives along.
    ///
    /// # Errors
    ///
    /// [`Self::place`]'s, and `ray`'s.
    pub fn place_leaving(
        &self,
        nodes: &[SectionNode<T>],
        p: Point3<T>,
        ray: impl FnOnce(usize, &SectionNode<T>) -> Result<Option<(NodeLine, RaySense)>, SiteRefusal>,
        band: Band,
    ) -> Result<ArcPlace<T>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        if let (Some(n), _) = at_node(nodes, p, band)? {
            return self.end_at(n, ray(n, &nodes[n])?);
        }
        self.reads(p, band)?
            .map(ArcPlace::At)
            .ok_or(SiteRefusal::Desync(
                "a site lies off the component it was read on",
            ))
    }

    /// **The foot of a site that stands beside this arc's end `end`**, a
    /// joint's, `beside` its open distance from the joint. A site in the band
    /// of a joint may be the joint or a point beside it, and where it lies on
    /// the arc its germ leaves the joint along, both readings name that arc
    /// and this one place, so nothing rests on which it is. Where the site
    /// stands past the arc's end instead, one of them runs a stretch of the
    /// other arc and one does not.
    ///
    /// The place is by `end`: an arc that goes once round has both its ends
    /// at one joint, and a site by its other end lies on it as well.
    ///
    /// **The direction picks the end, and the foot is read by that end.** Two
    /// readers keep that order, each with its own decision of the direction:
    /// [`CarriedSection::left`] for a germ (`SectionSiteRead::JointHeading`),
    /// and `topo`'s `chord_join` for a chord's end, through
    /// [`EndsAt::foot`] (`ChordJoinRead::CarriedLeave`). A change to the one
    /// is owed to the other.
    ///
    /// # Errors
    ///
    /// `beside`, where the arc does not hold the site by `end`; a desync of
    /// its reading.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the arc's reading of the site is spliced where it answers, and superseded where the site refuses by its distance from the joint"
    )]
    fn beside_end(
        &self,
        p: Point3<T>,
        end: SpanEnd,
        beside: BesideJoint,
        band: Band,
    ) -> Result<T, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        use geom_core::k_stats::{BandSide, decide_past, sealed};
        let read = sealed(|| {
            let Some(t) = self.reads(p, band)? else {
                return Ok(None);
            };
            let from = match end {
                SpanEnd::Start => self.span.0,
                SpanEnd::End => self.span.1,
            };
            let sup = geom::carrier_speed::speed_sup_between(&self.carrier, t, from);
            let along = Margin::metered_sup((t - from).abs(), sup);
            let by_end = decide_past(SectionSiteRead::SiteByJointEnd, along, band)
                .map_err(|e| SiteRefusal::undecided(e.erased()))?;
            Ok(matches!(by_end, BandSide::Within(_)).then_some(t))
        })
        .splice_where(|read| matches!(read, Ok(Some(_))));
        match read {
            Ok(Some(t)) => Ok(t),
            Ok(None) | Err(SiteRefusal::Escalated(_)) => Err(beside.refuse()),
            Err(desync) => Err(desync),
        }
    }

    /// **Whether `w` lies on this component, as the carry reads it**
    /// ([`Self::witness`]): within its pad and in its pieces. The
    /// carry matches a listed component's cut ends and witness to a
    /// marched branch by this reading alone.
    ///
    /// # Errors
    ///
    /// [`CarryError`]: an undecided reading escalates.
    pub fn holds(&self, w: Point3<T>, band: Band) -> Result<bool, CarryError>
    where
        T: geom::StoresFoot,
    {
        Ok(self.witness(w, band)?.is_some())
    }
}

/// **Each node-joined set's claimed winding held by its arcs** (C5):
/// where every arc of a set is marched, the arcs' carried windings together
/// wind at least as the set claims. A set that holds a closed form's arc
/// is the classification's own claim, read as made.
fn held_per_set<T: Real>(
    sets: &[NodeSet],
    listed: &[SectionComponent<T>],
    carried: &[CarriedComponent<T>],
) -> Result<(), CarryError> {
    for set in sets {
        let marched = set
            .arcs
            .iter()
            .all(|&i| matches!(listed[i].carrier, ClassCarrier::General));
        if !marched {
            continue;
        }
        let held = set.arcs.iter().fold([false, false], |acc, &i| {
            let w = carried[i].winds;
            [acc[0] || w[0], acc[1] || w[1]]
        });
        if set
            .winds
            .iter()
            .zip(held)
            .any(|(&claim, held)| claim && !held)
        {
            return Err(CarryError::Desync(
                "a node-joined set's arcs do not wind as the set claims",
            ));
        }
    }
    Ok(())
}

/// **The march's branches, each a distinct loop**: each branch's
/// witness, `carrier(mid)`, lies on that branch alone
/// ([`CarriedComponent::witness`]). A march that found one loop twice
/// holds a witness on two branches, which the count cannot see: a desync.
/// The tube's uniqueness is what makes this a test of identity: no point
/// of another loop lies within a branch's tube.
fn distinct<T: geom::StoresFoot>(
    branches: Vec<CarriedComponent<T>>,
    band: Band,
) -> Result<Vec<CarriedComponent<T>>, CarryError> {
    for (i, b) in branches.iter().enumerate() {
        let w = b.witness;
        for (j, other) in branches.iter().enumerate() {
            if i != j && other.holds(w, band)? {
                return Err(CarryError::Desync(
                    "the march found one loop of the section twice",
                ));
            }
        }
    }
    Ok(branches)
}

/// **A section whose every component holds a carrier** (module docs),
/// made only by [`PairSection::carry`], with the nodes the value lists.
#[derive(Clone, Debug)]
pub struct CarriedSection<T: Real> {
    components: Vec<CarriedComponent<T>>,
    /// The components the surfaces only touch along, by index.
    touching: Vec<usize>,
    nodes: Vec<SectionNode<T>>,
    joints: Vec<SectionJoint<T>>,
    lever: geom_core::Lever<T>,
}

/// A site's place on its component: the component, the foot parameter,
/// and the carrier's tangent there.
#[derive(Clone, Copy, Debug)]
pub struct SiteFoot<T: Real> {
    /// The component's index.
    pub component: usize,
    /// The foot parameter.
    pub t: T,
    /// `C′(t)`.
    pub tangent: Vec3<T>,
}

/// **What a site of a carried section is** (C5): a node, which names no
/// arc, or a point of one component off every node.
#[derive(Clone, Copy, Debug)]
pub enum SiteReading<T: Real> {
    /// The node with this index ([`CarriedSection::nodes`]).
    AtNode(usize),
    /// The point two arc ends are joined at ([`SectionJoint`]): which of
    /// them a germ there rides is the direction it leaves in
    /// ([`CarriedSection::left`]).
    AtJoint(JoinedEnds<T>),
    /// A point of one component, off every node.
    OnArc(SiteFoot<T>),
}

/// A site as [`CarriedSection::site_or_beside`] reads it.
enum Placed<T: Real> {
    /// Its reading.
    Read(SiteReading<T>),
    /// Beside one joint, decided off every other: the arcs' ends there, and
    /// the open distance.
    Beside(JoinedEnds<T>, BesideJoint),
}

/// **A pick of one branch of a face pair's section**: which loop or
/// component a site rides. It selects and holds no geometry: the branch
/// itself is a [`CarriedComponent`], or the loop the reader's own
/// reading of the pair returns.
///
/// It is decided once, at the site, and every reader of that site
/// selects by the value rather than deciding again. So a reader selects
/// with the reading the pick was made with: the same carried section,
/// or the same margin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SectionPick {
    /// Nothing to choose: the section is one loop, loops that one frame
    /// serves, or one line; or the site runs along an edge and rides
    /// that edge's own curve.
    Only,
    /// The component with this index in [`CarriedSection::components`]:
    /// the one the site has its foot on ([`SiteFoot::component`]). At a
    /// node, which is on several, the arc whose end the site was read
    /// from.
    Component(usize),
}

/// **One end of a component's span**: its first parameter or its last
/// ([`NodeEnds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanEnd {
    /// The span's first parameter: the component leaves it forward.
    Start,
    /// Its last: the component leaves it backward.
    End,
}

/// **Where a site stands on one component** ([`CarriedComponent::place`]):
/// at one of its ends at a node, or at a foot parameter off every node.
#[derive(Clone, Copy, Debug)]
pub enum ArcPlace<T: Real> {
    /// At an end standing at a node: the span's parameter there, and
    /// which end it is.
    AtEnd {
        /// The span's end parameter.
        t: T,
        /// Which end.
        end: SpanEnd,
    },
    /// At the foot parameter `t`.
    At(T),
}

/// `sign` as a [`geom_core::SettledSign`]'s sign, with its margin.
fn settled_of(
    (sign, margin): (geom_core::NonzeroSign, geom_core::MarginDiag),
) -> geom_core::SettledSign {
    geom_core::SettledSign {
        sign: match sign {
            geom_core::NonzeroSign::Positive => Sign::Positive,
            geom_core::NonzeroSign::Negative => Sign::Negative,
        },
        margin,
    }
}

/// **Whether the witness `t` stands clear inside `span` from its `end`**
/// ([`CarriedComponent::within_span`]): `true` where its gap from the end,
/// less the foot's reach `along` where it has one, is decided inside
/// (`SectionSiteRead::SiteInSpan`); `false` where it stands past the end by more
/// than twice the zero and `along` (`SectionSiteRead::SiteInSpanPast`). Past by
/// less is a desync (`SectionSiteRead::SiteInSpanPastNear`), and the two
/// meters disagreeing escalates on both bounds.
///
/// Inside and past are two questions and no two ends of one quantity, so
/// they are not one decision over a gap between two bounds
/// ([`Margin::less_between`]): past asks for twice the zero more than
/// `along`, and its near side is read at the other meter.
fn clear_of<T: Decide>(
    span: &crate::curve_pair::Span<'_, T>,
    t: T,
    end: crate::curve_pair::SpanEnd,
    along: Option<Reach>,
    band: Band,
) -> Result<bool, SiteRefusal> {
    use crate::curve_pair::GapMeter;
    use geom_core::NonzeroSign;
    use geom_core::k_stats::{decide_nonzero, decide_nonzero_reported, straddle};
    let gap = span.end_gap(t, end, GapMeter::Clear);
    let inside = match along {
        Some(along) => decide_nonzero(SectionSiteRead::SiteInSpan, gap.less_reach(along), band),
        None => decide_nonzero(SectionSiteRead::SiteInSpan, gap, band),
    };
    match inside {
        Ok(NonzeroSign::Positive) => return Ok(true),
        Ok(NonzeroSign::Negative) => {}
        Err(diag) => return Err(SiteRefusal::undecided(diag.erased())),
    }
    // The foot the witness stands for lies within twice the zero of it, and
    // the foot's own candidates within their reach of that.
    let of_witness = Room::at_every_box(2.0 * band.zero());
    // Metered at the greatest speed over the gap, a gap moves by the reach to
    // first order alone: in the band, some 1e-8 of it more at a metre's radius.
    let past = |meter| span.end_gap(t, end, meter).plus_reach_in(of_witness, along);
    let far = decide_nonzero_reported(SectionSiteRead::SiteInSpanPast, past(GapMeter::Clear), band)
        .map_err(|e| SiteRefusal::undecided(e.erased()))?;
    if far.0 == NonzeroSign::Negative {
        return Ok(false);
    }
    let near = decide_nonzero_reported(
        SectionSiteRead::SiteInSpanPastNear,
        past(GapMeter::Within),
        band,
    )
    .map_err(|e| SiteRefusal::undecided(e.erased()))?;
    match near.0 {
        NonzeroSign::Positive => Err(SiteRefusal::Desync(
            "a witness read past the span reads inside it nearer by twice the zero",
        )),
        // Past by more than the reach at the sup, nearer at the inf:
        // the carrier's speed over the gap leaves the site undecided.
        NonzeroSign::Negative => Err(SiteRefusal::undecided(
            straddle(
                SectionSiteRead::SiteInSpanPastStraddle,
                settled_of(near),
                settled_of(far),
                band,
            )
            .erased(),
        )),
    }
}

/// **The node `p` stands at**, among `nodes`, the first test of every
/// reading of a site (C5): `p`'s distance from each node against the
/// band. The decided distances come back with it, the margins an
/// in-band reading near a node escalates on.
fn at_node<T: Decide>(
    nodes: &[SectionNode<T>],
    p: Point3<T>,
    band: Band,
) -> Result<(Option<usize>, Vec<Decided>), SiteRefusal> {
    let mut found = None;
    let mut apart = Vec::with_capacity(nodes.len());
    for (n, node) in nodes.iter().enumerate() {
        // question-mark: which — the answer names the node the site stands at.
        let d = geom_core::k_stats::decide_reported(
            SectionSiteRead::SiteAtNode,
            Margin::norm3(p - node.point),
            band,
        )
        .map_err(|e| SiteRefusal::undecided(e.erased()))?;
        match d.sign {
            Sign::Zero if found.is_some() => {
                return Err(SiteRefusal::Desync(
                    "a site stands at two nodes of its section",
                ));
            }
            Sign::Zero => found = Some(n),
            Sign::Positive | Sign::Negative => {}
        }
        apart.push(d);
    }
    Ok((found, apart))
}

/// **How a site stands to a joint**, or an arc's end at one
/// ([`joint_stand`]).
#[derive(Clone, Debug)]
enum JointStand {
    /// It is the joint.
    At,
    /// Within the band of it and not decided at it.
    Beside(BesideJoint),
    /// Decided off it, or there is no joint.
    Off,
}

/// The open sign of a site's distance from a joint, for a reader that finds
/// the site no other place to refuse with ([`Self::refuse`]).
#[derive(Clone, Debug)]
struct BesideJoint(geom_core::k_stats::InBandSign);

impl BesideJoint {
    /// The refusal of a site that may be the joint or a point beside it,
    /// where the two readings differ.
    fn refuse(self) -> SiteRefusal {
        self.0.escalate().map_or(
            SiteRefusal::Desync("a site decided at a joint is read beside it"),
            SiteRefusal::undecided,
        )
    }
}

/// How `p` stands to the joint at `point`: the one reading of whether a site
/// stands at a joint. It asks only whether the two are within the band of
/// each other, and leaves an open sign to its reader.
fn joint_stand<T: Decide>(
    point: Point3<T>,
    p: Point3<T>,
    band: Band,
) -> Result<JointStand, SiteRefusal> {
    use geom_core::k_stats::{BandSide, decide_past};
    let off = Margin::norm3(p - point);
    match decide_past(SectionSiteRead::SiteAtJoint, off, band)
        .map_err(|e| SiteRefusal::undecided(e.erased()))?
    {
        BandSide::Past => Ok(JointStand::Off),
        BandSide::Within(sign) if sign.is_zero() => Ok(JointStand::At),
        BandSide::Within(sign) => Ok(JointStand::Beside(BesideJoint(sign))),
    }
}

/// How far `p` and `q` stand apart by their values, last where a scalar holds
/// none: the order a refusal names the nearest of several points by. It
/// decides nothing.
fn apart_by_value<T: Decide>(p: Point3<T>, q: Point3<T>) -> f64 {
    (p - q).norm().point_value().unwrap_or(f64::INFINITY)
}

/// **The refusal of a site read on both arcs `(i, j)` of a joint and not at
/// it**: the distance of the site `p` from the nearest such joint, rejected,
/// of `off`, the points of the joints it is decided off. `None` where the two
/// are joined nowhere.
fn beside_joint<T: Decide>(
    p: Point3<T>,
    off: &[(Point3<T>, JoinedEnds<T>)],
    (i, j): (usize, usize),
    band: Band,
) -> Option<SiteRefusal> {
    let joins = |ends: &JoinedEnds<T>| {
        let [(a, _), (b, _)] = ends.ends;
        (a, b) == (i, j) || (b, a) == (i, j)
    };
    let (nearest, _) = (off.iter().filter(|(_, ends)| joins(ends)))
        .min_by(|(a, _), (b, _)| apart_by_value(p, *a).total_cmp(&apart_by_value(p, *b)))?;
    let nearest = geom_core::k_stats::decide_reported(
        SectionSiteRead::SiteAtJoint,
        Margin::norm3(p - *nearest),
        band,
    );
    let nearest = match nearest {
        Ok(decided) => decided,
        Err(e) => return Some(SiteRefusal::undecided(e.erased())),
    };
    let rejected = geom_core::k_stats::gate_rejection(
        SectionSiteRead::SiteAtJoint,
        nearest,
        band,
        geom_core::SizedPass::Zero,
    );
    Some(SiteRefusal::undecided(rejected.erased()))
}

/// The joints a component's start and its end stand at, where they do
/// ([`CarriedSection::joints_of`]).
#[derive(Clone, Copy, Debug)]
pub struct EndJoints<T: Real>([Option<Point3<T>>; 2]);

impl<T: Decide> EndJoints<T> {
    /// Of a component neither of whose ends is joined.
    #[must_use]
    pub const fn none() -> Self {
        Self([None; 2])
    }

    /// How the component's start and its end stand to the site `p`.
    ///
    /// # Errors
    ///
    /// A distance that is not decided past the band or within it.
    pub fn at(&self, p: Point3<T>, band: Band) -> Result<EndsAt, SiteRefusal> {
        let stands = |joint: Option<Point3<T>>| {
            joint.map_or(Ok(JointStand::Off), |q| joint_stand(q, p, band))
        };
        let [start, end] = self.0;
        Ok(EndsAt([stands(start)?, stands(end)?]))
    }
}

/// **How a component's two ends stand to one site** ([`EndJoints::at`]).
#[derive(Clone, Debug)]
pub struct EndsAt([JointStand; 2]);

impl EndsAt {
    /// Whether the start and whether the end stand at the site.
    #[must_use]
    pub fn at(&self) -> [bool; 2] {
        [0, 1].map(|i| matches!(self.0[i], JointStand::At))
    }

    /// The first end in the band of the site and not decided at it.
    #[must_use]
    pub fn beside(&self) -> Option<SpanEnd> {
        let beside = |i: usize| matches!(self.0[i], JointStand::Beside(_));
        match [beside(0), beside(1)] {
            [true, _] => Some(SpanEnd::Start),
            [false, true] => Some(SpanEnd::End),
            [false, false] => None,
        }
    }

    /// **The foot on `component` of a site beside a joint**, which a germ
    /// leaves `up` the component or down it: the site's own place by the end
    /// that such a germ leaves a joint from
    /// ([`CarriedComponent::beside_end`]).
    ///
    /// # Errors
    ///
    /// The site's distance from the joint, where it has no such place: the
    /// joint is the component's other end, or the site stands off the arc.
    pub fn foot<T: geom::StoresFoot>(
        self,
        component: &CarriedComponent<T>,
        p: Point3<T>,
        up: bool,
        band: Band,
    ) -> Result<T, SiteRefusal> {
        let [start, end] = self.0;
        let (own, other, which) = if up {
            (start, end, SpanEnd::Start)
        } else {
            (end, start, SpanEnd::End)
        };
        match (own, other) {
            (JointStand::Beside(beside), JointStand::Off | JointStand::Beside(_)) => {
                component.beside_end(p, which, beside, band)
            }
            (_, JointStand::Beside(beside)) | (JointStand::Beside(beside), _) => {
                Err(beside.refuse())
            }
            _ => Err(SiteRefusal::Desync(
                "a site beside no joint is read beside one",
            )),
        }
    }
}

/// **The arc a germ leaves its site along** ([`CarriedSection::left`]).
#[derive(Clone, Copy, Debug)]
pub enum LeftAlong<T: Real> {
    /// The site is the node with this index, whose arcs its rays tell
    /// apart ([`CarriedSection::end_at`]).
    Node(usize),
    /// One arc, and the site's foot on it.
    Arc {
        /// The foot: at a joint, the end of the arc that leaves it.
        foot: SiteFoot<T>,
        /// Whether the arc leaves a joint forward, at a site at the joint or
        /// in the band of it; `None` off every joint, where the caller reads
        /// it ([`CarriedSection::heading`]).
        up: Option<bool>,
    },
}

impl<T: Decide> CarriedSection<T> {
    /// The components.
    pub fn components(&self) -> &[CarriedComponent<T>] {
        &self.components
    }

    /// **Whether the surfaces only touch along the component `k`**
    /// ([`ClassCarrier::Touching`]): a site on it is a touch and no
    /// crossing, so a reader that wants the curve they cross along refuses
    /// it as a tangency.
    #[must_use]
    pub fn touches(&self, k: usize) -> bool {
        self.touching.contains(&k)
    }

    /// The nodes the value lists ([`PairSection::nodes`]).
    pub fn nodes(&self) -> &[SectionNode<T>] {
        &self.nodes
    }

    /// **The lever a direction's angle to a component is read at**: the
    /// scale every component of the section turns on, a curvature radius
    /// for the analytic pairs (the cylinder's for cylinder × sphere, the
    /// smaller cylinder's for two cylinders, a torus's minor radius, the
    /// smaller of two, for a torus pair) and the net ball's radius for a
    /// spline pair.
    pub fn lever(&self) -> geom_core::Lever<T> {
        self.lever
    }

    /// **The site `p`, read** (C5): the node it stands at, tested first,
    /// and otherwise the one component it lies on, with its foot there
    /// and the carrier's tangent at it ([`CarriedComponent::reads`]). Which
    /// component is decided on every component first
    /// ([`CarriedComponent::witness`]), and only then is the one foot
    /// certified, so a site on two components is that refusal whichever
    /// order they are listed in. A site at a node names no arc.
    ///
    /// # Errors
    ///
    /// [`SiteRefusal`]: a site on no component, or on two that share no
    /// node and no joint, is a desync; one on two arcs that share a node or
    /// a joint it is not decided at escalates on its distance from that
    /// point, an in-band reading near a crossing, and so does one in a node's
    /// own box ([`PadBox::node`]) that it is not decided at.
    pub fn site(&self, p: Point3<T>, band: Band) -> Result<SiteReading<T>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        match self.site_or_beside(p, band)? {
            Placed::Read(read) => Ok(read),
            Placed::Beside(_, beside) => Err(beside.refuse()),
        }
    }

    /// [`Self::site`], a site beside a joint handed back for a reader that
    /// knows which way it leaves.
    fn site_or_beside(&self, p: Point3<T>, band: Band) -> Result<Placed<T>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        let (node, apart) = at_node(&self.nodes, p, band)?;
        if let Some(n) = node {
            return Ok(Placed::Read(SiteReading::AtNode(n)));
        }
        let mut off_joints = Vec::new();
        let mut beside_one = None;
        for joint in &self.joints {
            let Ok(ends) = joint.joined else {
                continue;
            };
            // question-mark: which — the answer names the joint the site stands at.
            match joint_stand(joint.point, p, band)? {
                JointStand::At => return Ok(Placed::Read(SiteReading::AtJoint(ends))),
                JointStand::Beside(beside) => {
                    // No section known to be carried has two joints this
                    // near: the arc between them is too short to march, or
                    // the two arcs stand too near to be held apart.
                    if beside_one.replace((ends, beside.clone())).is_some() {
                        return Err(beside.refuse());
                    }
                }
                JointStand::Off => off_joints.push((joint.point, ends)),
            }
        }
        if let Some((ends, beside)) = beside_one {
            // No section known to be carried has a node this near a joint:
            // the listing refuses the pose.
            self.off_node_boxes(p, &apart, band)?;
            return Ok(Placed::Beside(ends, beside));
        }
        let mut found: Option<(usize, Reaching<T>)> = None;
        for (k, c) in self.components.iter().enumerate() {
            let Some(t) = c.witness(p, band)? else {
                continue;
            };
            if let Some((first, _)) = found {
                // The nearest node the two arcs share.
                let shared = self.components[first]
                    .shape
                    .nodes()
                    .into_iter()
                    .flatten()
                    .filter(|n| c.shape.nodes().contains(&Some(*n)))
                    .min_by(|&m, &n| {
                        let d = |k: usize| apart_by_value(p, self.nodes[k].point);
                        d(m).total_cmp(&d(n))
                    });
                return Err(match shared {
                    // The site's distance from the node, decided off
                    // it, rejected: the reading near the crossing needs
                    // the site at it.
                    Some(n) => SiteRefusal::undecided(
                        geom_core::k_stats::gate_rejection(
                            SectionSiteRead::SiteAtNode,
                            apart[n],
                            band,
                            geom_core::SizedPass::Zero,
                        )
                        .erased(),
                    ),
                    None => beside_joint(p, &off_joints, (first, k), band).unwrap_or(
                        SiteRefusal::Desync("a site lies on two components of its section"),
                    ),
                });
            }
            found = Some((k, t));
        }
        let (component, witness) = found.ok_or(SiteRefusal::Desync(
            "a site lies on no component of its section",
        ))?;
        self.off_node_boxes(p, &apart, band)?;
        let on = &self.components[component];
        let t = on.foot_along(p, witness, band)?;
        Ok(Placed::Read(SiteReading::OnArc(SiteFoot {
            component,
            t,
            tangent: on.carrier.ders1(t).1,
        })))
    }

    /// Refuses a site off every node, `apart` its distances from them, that
    /// lies in a node's own box.
    fn off_node_boxes(
        &self,
        p: Point3<T>,
        apart: &[Decided],
        band: Band,
    ) -> Result<(), SiteRefusal> {
        // A site in a node's own box and not at the node: within the
        // node's settle reach of it, where no reading at the band tells
        // its arcs apart (C2's node end), though it read on one arc alone.
        let mut in_box = None;
        for b in self.components.iter().flat_map(|c| &c.boxes) {
            // question-mark: not-a-search — `PadBox::holds` widens each box by the band's
            // escalation and refuses only a site whose coordinate the scalar holds as no point, a
            // desync, no band reading.
            if let Some(n) = b.node
                && b.holds(p, band.escalate())?
            {
                in_box = Some(n);
                break;
            }
        }
        if let Some(n) = in_box {
            let at = apart.get(n).copied().ok_or(SiteRefusal::Desync(
                "a node's box names a node not in its section",
            ))?;
            return Err(SiteRefusal::undecided(
                geom_core::k_stats::gate_rejection(
                    SectionSiteRead::SiteAtNode,
                    at,
                    band,
                    geom_core::SizedPass::Zero,
                )
                .erased(),
            ));
        }
        Ok(())
    }

    /// **Which way `dir`, a direction the section leaves the site of
    /// `foot` in, runs along its component**: the sign of its cosine
    /// against the carrier's tangent there, levered at the section's own
    /// scale ([`Self::lever`]), as the caller's decision `read`. `Zero`
    /// is a direction across the component, not along it.
    ///
    /// # Errors
    ///
    /// The decision's escalation.
    pub fn heading<N: geom_core::decision::Names>(
        &self,
        read: N,
        foot: &SiteFoot<T>,
        dir: Vec3<T::Value>,
        band: Band,
    ) -> Result<Sign, N::Escalation> {
        let tangent = foot.tangent.map(Real::without_tangent);
        let cos = dir.dot(tangent) / tangent.norm();
        geom_core::k_stats::decide(read, Margin::levered(cos, self.lever.projected()), band)
    }

    /// The joints component `k`'s start and its end stand at, where they
    /// do ([`SectionJoint`]).
    #[must_use]
    pub fn joints_of(&self, k: usize) -> EndJoints<T> {
        EndJoints([SpanEnd::Start, SpanEnd::End].map(|end| {
            self.joints.iter().find_map(|joint| {
                let ends = joint.joined.as_ref().ok()?;
                ends.ends.contains(&(k, end)).then_some(joint.point)
            })
        }))
    }

    /// **The line of a wall's chart that leaves `p` along `dir`**, where two
    /// or more of them end at `p`, a pole of the wall on the plane: its foot
    /// there, and whether it leaves `p` forward. At a pole with a tangent
    /// plane the lines in one plane leave opposite ways, so the sign of `dir`
    /// against each tells them apart. `None` anywhere else, and where the
    /// signs name no one line.
    ///
    /// # Errors
    ///
    /// Whether `p` is on a line, or at an end of it, and which way it leaves,
    /// undecided.
    fn leaving_a_pole(
        &self,
        p: Point3<T>,
        dir: Vec3<T::Value>,
        band: Band,
    ) -> Result<Option<(SiteFoot<T>, bool)>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        // Which of the lines hold `p` is asked of every one, and a line that
        // the band does not place leaves the site unread.
        let mut here = Vec::new();
        for (k, c) in self.components.iter().enumerate() {
            if c.chart_line().is_some() && c.witness(p, band)?.is_some() {
                here.push((k, c));
            }
        }
        if here.len() < 2 {
            return Ok(None);
        }
        let mut leaving = None;
        for (component, c) in here {
            let (lo, hi) = c.span();
            let end = |t: T| {
                let off = Margin::norm3(p - c.carrier().eval(t));
                geom_core::k_stats::decide(SectionSiteRead::SiteFootAtEnd, off, band)
                    .map(|s| s == Sign::Zero)
                    .map_err(|e| SiteRefusal::undecided(e.erased()))
            };
            let (t, up) = if end(lo)? {
                (lo, true)
            } else if end(hi)? {
                (hi, false)
            } else {
                return Ok(None);
            };
            let tangent = c.carrier.ders1(t).1;
            let along = (if up { tangent } else { -tangent }).map(Real::without_tangent);
            let cos = Margin::levered(dir.dot(along) / along.norm(), self.lever.projected());
            // question-mark: not-a-search — every line's heading is needed: a site is on the one
            // that leaves its way only where the others do not.
            let heads = geom_core::k_stats::decide(SectionSiteRead::NodeRaySense, cos, band)
                .map_err(|e| SiteRefusal::undecided(e.erased()))?;
            if heads == Sign::Positive {
                if leaving.is_some() {
                    return Ok(None);
                }
                let foot = SiteFoot {
                    component,
                    t,
                    tangent,
                };
                leaving = Some((foot, up));
            }
        }
        Ok(leaving)
    }

    /// **The arc a germ at `p` leaves along**, in the direction `dir`: the
    /// one the site lies on ([`Self::site`]), and at a joint, where two
    /// arc ends are one point, the one `dir` leaves it along, as at a pole
    /// that lines of a wall's chart run from. The one place a joint, or a
    /// pole, is told from a point of an arc for a reader of germs.
    ///
    /// A site in the band of a joint may be the joint or a point beside it.
    /// Where it stands on the arc that `dir` leaves the joint along, the two
    /// readings name one arc and one place, and that is the answer
    /// ([`CarriedComponent::beside_end`]).
    ///
    /// # Errors
    ///
    /// [`Self::site`]'s; at a joint or beside one, the direction's side of
    /// the seam undecided, or the direction across the section (a desync);
    /// beside one, the site's distance from it where the site does not stand
    /// on that arc, or stands on a third as well.
    pub fn left(
        &self,
        p: Point3<T>,
        dir: Vec3<T::Value>,
        band: Band,
    ) -> Result<LeftAlong<T>, SiteRefusal>
    where
        T: geom::StoresFoot,
    {
        if let Some((foot, up)) = self.leaving_a_pole(p, dir, band)? {
            return Ok(LeftAlong::Arc { foot, up: Some(up) });
        }
        let (ends, beside) = match self.site_or_beside(p, band)? {
            Placed::Read(SiteReading::AtNode(n)) => return Ok(LeftAlong::Node(n)),
            Placed::Read(SiteReading::OnArc(foot)) => {
                return Ok(LeftAlong::Arc { foot, up: None });
            }
            Placed::Read(SiteReading::AtJoint(ends)) => (ends, None),
            Placed::Beside(ends, beside) => (ends, Some(beside)),
        };
        let (mut foot, up) = self.leaving(&ends, dir, band)?;
        if let Some(beside) = beside {
            let joined = ends.ends.map(|(k, _)| k);
            // No section known to be carried has a third arc this near: the
            // carry holds an arc that shares neither joint nor node with
            // these two apart from them, and one that shares another joint
            // comes this near only past an arc too short to march.
            for (k, c) in self.components.iter().enumerate() {
                if !joined.contains(&k) && c.witness(p, band)?.is_some() {
                    return Err(beside.refuse());
                }
            }
            let on = &self.components[foot.component];
            let end = if up { SpanEnd::Start } else { SpanEnd::End };
            foot.t = on.beside_end(p, end, beside, band)?;
            foot.tangent = on.carrier.ders1(foot.t).1;
        }
        Ok(LeftAlong::Arc { foot, up: Some(up) })
    }

    /// **The arc end of `ends` that leaves the joint along `dir`**, a
    /// direction the section leaves it in: the end's foot, and whether the
    /// arc leaves it forward.
    ///
    /// # Errors
    ///
    /// [`SiteRefusal`]: the direction's side of the seam undecided, or the
    /// direction across the section (a desync).
    pub(crate) fn leaving(
        &self,
        ends: &JoinedEnds<T>,
        dir: Vec3<T::Value>,
        band: Band,
    ) -> Result<(SiteFoot<T>, bool), SiteRefusal> {
        let along = Margin::levered(
            dir.dot(ends.dir.map(Real::without_tangent)),
            self.lever.projected(),
        );
        let which = match geom_core::k_stats::decide(SectionSiteRead::JointHeading, along, band)
            .map_err(|e| SiteRefusal::undecided(e.erased()))?
        {
            Sign::Positive => 0,
            Sign::Negative => 1,
            Sign::Zero => {
                return Err(SiteRefusal::Desync(
                    "a germ leaves a joint across the section, not along it",
                ));
            }
        };
        let (component, end) = ends.ends[which];
        let c = self
            .components
            .get(component)
            .ok_or(SiteRefusal::Desync("a joint's arc is not in its section"))?;
        let t = match end {
            SpanEnd::Start => c.span.0,
            SpanEnd::End => c.span.1,
        };
        Ok((
            SiteFoot {
                component,
                t,
                tangent: c.carrier.ders1(t).1,
            },
            end == SpanEnd::Start,
        ))
    }

    /// **Component `k`'s end at the node `n`** ([`ArcPlace::AtEnd`]),
    /// the one leaving along `ray` where the germ names it
    /// ([`CarriedComponent::end_at`]).
    ///
    /// # Errors
    ///
    /// [`SiteRefusal::Desync`] as [`CarriedComponent::end_at`] reads it,
    /// and for a component not in the section.
    pub fn end_at(
        &self,
        k: usize,
        n: usize,
        ray: Option<(NodeLine, RaySense)>,
    ) -> Result<ArcPlace<T>, SiteRefusal> {
        let c = self.components.get(k).ok_or(SiteRefusal::Desync(
            "a site's component is not in its section",
        ))?;
        c.end_at(n, ray)
    }

    /// **The ray of node `n` a germ leaving along `dir` names**, by its
    /// line and sense ([`SectionNode::RAYS`]): the ray nearest `dir`
    /// ([`SectionNode::nearest_ray`]), as a germ minted from an arc end
    /// there leaves along that end's ray, exactly. `None` for a node not
    /// in the section, and where a dot is not a point the scalar holds: a
    /// germ whose ray is not read names none, and [`Self::end_at`] reads
    /// it so.
    pub fn ray_along(&self, n: usize, dir: Vec3<T::Value>) -> Option<(NodeLine, RaySense)> {
        let node = self.nodes.get(n)?;
        let rays = node.rays();
        let dots = [0, 1, 2, 3].map(|i| {
            geom_core::SpanLocate::point_value(dir.dot(rays[i].map(Real::without_tangent)))
        });
        let dots = [dots[0]?, dots[1]?, dots[2]?, dots[3]?];
        Some(SectionNode::<T>::RAYS[SectionNode::<T>::nearest_ray(dots)])
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]
mod wiring {
    use super::{SsiLane, march_over_the_ball};

    /// **A tube box that reads nothing names why**: a point that overflowed
    /// is the format's range, and an enclosure that is not certified is
    /// the kernel's, whichever of the box or the points holds it.
    #[test]
    fn an_unread_tube_box_names_overflow_apart_from_an_uncertified_read() {
        use super::LoopTubeRefusal;
        use geom_core::{Interval, Point3};
        let unit = Interval::from_bounds(0.0, 1.0);
        let nai = Interval::from_bounds(f64::NAN, f64::NAN);
        let huge = Interval::from_bounds(1e308, f64::INFINITY);
        let part = crate::ssi::enclose::Box3 {
            x: unit,
            y: unit,
            z: unit,
        };
        let bad_part = crate::ssi::enclose::Box3 { x: nai, ..part };
        let far = Point3::new(huge, unit, unit);
        let poison = Point3::new(nai, unit, unit);
        assert!(
            huge.is_certified() && !nai.is_certified(),
            "the fixtures' decorations"
        );
        assert_eq!(
            LoopTubeRefusal::of(part, &[far]),
            LoopTubeRefusal::NotFinite,
            "an overflowed point"
        );
        assert_eq!(
            LoopTubeRefusal::of(part, &[poison]),
            LoopTubeRefusal::Uncertified,
            "every point uncertified"
        );
        assert_eq!(
            LoopTubeRefusal::of(bad_part, &[far]),
            LoopTubeRefusal::Uncertified,
            "an uncertified box"
        );
    }

    /// `Ok(())` when the lane holds its march; otherwise the field that
    /// does not.
    fn holds_the_ssi_lane() -> Result<(), &'static str> {
        if !std::ptr::fn_addr_eq(
            SsiLane::marched().march,
            march_over_the_ball as fn(_, _) -> _,
        ) {
            return Err("march is not `march_over_the_ball`");
        }
        if !std::ptr::fn_addr_eq(
            SsiLane::marched().spline,
            super::spline_implicit::section as fn(_, _) -> _,
        ) {
            return Err("spline is not `spline_implicit::section`");
        }
        if !std::ptr::fn_addr_eq(
            SsiLane::marched().whole,
            super::spline_implicit::whole as fn(_, _) -> _,
        ) {
            return Err("whole is not `spline_implicit::whole`");
        }
        if !std::ptr::fn_addr_eq(
            SsiLane::marched().spline_pair,
            super::spline_pair::section as fn(_, _) -> _,
        ) {
            return Err("spline_pair is not `spline_pair::section`");
        }
        if !std::ptr::fn_addr_eq(
            SsiLane::marched().faces,
            super::spline_implicit::faces_read as fn(_, _, _) -> _,
        ) {
            return Err("faces is not `spline_implicit::faces_read`");
        }
        if !std::ptr::fn_addr_eq(
            SsiLane::marched().implicit_faces,
            super::spline_implicit::implicit_faces_read as fn(_, _) -> _,
        ) {
            return Err("implicit_faces is not `spline_implicit::implicit_faces_read`");
        }
        Ok(())
    }

    /// **A spline component whose walk cannot run refuses on a limit**: a
    /// point off a spline whose control points coincide has no foot gap
    /// in the band, and the carrier's zero speed bound gives its piece
    /// walk no reach to clear by, so [`super::CarriedComponent::reads`]
    /// refuses `Unwalked`, never a desync.
    #[test]
    fn a_component_whose_walk_cannot_run_refuses_unwalked() {
        use geom_core::{Band, Point3, Tol};
        let at = Point3::new(0.3, -0.2, 0.1);
        let net = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![at, at],
            vec![1.0; 2],
        )
        .unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        let component = super::CarriedComponent {
            line: None,
            witness: at,
            boxes: Vec::new(),
            runs: Vec::new(),
            carrier: crate::StatedCurve::new(carrier),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Loop,
            certificate: None,
            winds: [false, false],
            pad: 0.0,
            reach: 0.0,
        };
        let band = Band::linear(Tol::witness()).unwrap();
        assert_eq!(
            component.reads(Point3::new(1.0, 0.0, 0.0), band),
            Err(super::SiteRefusal::Unwalked(
                geom::PieceWalkRefusal::Unbounded
            )),
            "a walk with no speed bound is a limit of the reading"
        );
    }

    /// **A site past its arc's stop is excluded only past its foot's reach
    /// of it** ([`super::clear_of`]): a foot 50 nm past the stop of a unit
    /// circle's arc, another candidate for which may lie 100 nm off, inside.
    /// With no other candidate it is off the arc. Red where the reading past
    /// the end leaves the foot's reach out.
    #[test]
    fn a_site_past_its_arcs_stop_is_excluded_only_past_its_foots_reach() {
        let (component, ..) = a_shallow_foot_on_the_unit_circle(0.0, 0.5);
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let read = |reach| component.within_span(1.0 + 5e-8, reach, band);
        let reach = Some(geom_core::solved::Reach::metres(1e-7));
        assert!(read(reach).is_err(), "{:?}", read(reach));
        assert_eq!(read(None), Ok(None));
    }

    /// **A site past an arc's end is excluded only past the witness's
    /// reach, at any band ratio**: a unit circle's arc over `(0, 1)`, a
    /// band of ratio `K = 1.5` (zero `10⁻⁹`, escalation `1.5·10⁻⁹`), and a
    /// point on the circle `2·10⁻⁹` past the arc's end. Its witness reads
    /// past the end by more than the escalation, but within twice the zero
    /// more, where the witness of an ellipse's site could stand on the
    /// other side of the end: the reading escalates. `5·10⁻⁹` past, it is
    /// off the arc; `2·10⁻⁹` inside, it is on it. Red where the exclusion
    /// reads the witness's margin alone, which at `K < 2` excludes the
    /// first.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_site_past_an_arcs_end_is_excluded_only_past_the_witness_reach() {
        use geom_core::{Band, Point3, Vec3};
        let component = super::CarriedComponent {
            line: None,
            witness: Point3::new(1.0, 0.0, 0.0),
            boxes: Vec::new(),
            runs: Vec::new(),
            carrier: crate::StatedCurve::new(geom::Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::cut(),
            },
            certificate: None,
            winds: [false, false],
            pad: 0.0,
            reach: 0.0,
        };
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let at = |theta: f64| Point3::new(theta.cos(), theta.sin(), 0.0);
        assert!(
            matches!(
                component.reads(at(1.0 + 2e-9), band),
                Err(super::SiteRefusal::Escalated(_))
            ),
            "2e-9 past: within the witness's reach of the end, it escalates"
        );
        assert_eq!(
            component.reads(at(1.0 + 5e-9), band),
            Ok(None),
            "5e-9 past: off the arc"
        );
        // And what an undecided site is about: its gap off the carrier, or
        // its place along it.
        let about = |p| match component.reads(p, band) {
            Err(super::SiteRefusal::Escalated(margin)) => Some(margin.about()),
            _ => None,
        };
        let off = 1.0 + 1.25e-9;
        assert_eq!(
            about(Point3::new(off * 0.5_f64.cos(), off * 0.5_f64.sin(), 0.0)),
            Some(super::SiteQuestion::CarrierGap),
            "1.25e-9 off the circle: the gap"
        );
        assert_eq!(
            about(at(1.0 + 2e-9)),
            Some(super::SiteQuestion::Place),
            "2e-9 past the end: the place"
        );
        assert!(
            matches!(component.reads(at(1.0 - 2e-9), band), Ok(Some(_))),
            "2e-9 inside: on the arc"
        );
    }

    /// **A site on a ruling decides its foot at every scalar**: a plane ×
    /// cylinder ruling, a line along `z` cut to `(0, 1)`, and a site on it
    /// and one a quarter of the band's zero off it. Its curvature bound is zero, so its radius
    /// is past any reach and the bend decides: at `f64` the reciprocal is
    /// `+∞`, at `Interval` `1 / [0, 0]` is no enclosure and the bend read
    /// `Invalid`, refusing every straight section a built cut of a
    /// cylinder by a box carries (`SectionSiteRead::SiteFootBend`).
    #[test]
    fn a_site_on_a_ruling_decides_its_foot_at_every_scalar() {
        fn on_a_ruling<T: geom::StoresFoot>(scalar: &str) {
            use geom_core::{Band, Point3, Tol};
            let component = super::CarriedComponent {
                line: None,
                witness: Point3::new(T::zero(), T::zero(), T::from_f64(0.5)),
                boxes: Vec::new(),
                runs: Vec::new(),
                carrier: crate::StatedCurve::new(geom::Curve3::line(
                    Point3::origin(),
                    geom_core::UnitVec3::exact_z(),
                )),
                span: (T::zero(), T::one()),
                shape: super::ComponentShape::Open {
                    ends: super::ComponentEnds::cut(),
                },
                certificate: None,
                winds: [false, false],
                pad: 0.0,
                reach: 0.0,
            };
            let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("{e}"));
            for (what, p) in [
                (
                    "on it",
                    Point3::new(T::zero(), T::zero(), T::from_f64(0.25)),
                ),
                (
                    "a quarter of the zero off it",
                    Point3::new(
                        T::from_f64(band.zero() * 0.25),
                        T::zero(),
                        T::from_f64(0.25),
                    ),
                ),
            ] {
                let t = match component.reads(p, band) {
                    Ok(Some(t)) => t.point_value(),
                    other => panic!("{scalar}, a site {what}: {other:?}"),
                };
                assert!(
                    t.is_some_and(|t| (t - 0.25).abs() <= 1e-12),
                    "{scalar}, a site {what}: its foot is its place along the ruling, {t:?}"
                );
            }
        }
        on_a_ruling::<f64>("f64");
        on_a_ruling::<geom_core::Interval>("Interval");
    }

    /// **A site in a node's box that reads on one arc alone escalates**
    /// (C2's node end): an arc along `+x` from a node at the origin, its
    /// pad read box by box, its last box the node's, `10⁻³` wide. A site
    /// on the arc inside that box reads on that arc alone (no other arc is
    /// carried), and escalates on its distance from the node, there being
    /// no reading at the band that tells the node's arcs apart; one past
    /// the box reads on the arc; one off every box reads on nothing, a
    /// desync. Red against the node's box read as the arc's own.
    #[test]
    fn a_site_in_a_nodes_box_on_one_arc_escalates() {
        use geom_core::{Point3, Vec3};
        let node = super::SectionNode {
            point: Point3::origin(),
            normal: Vec3::unit_z(),
            lines: [Vec3::unit_x(), Vec3::unit_y()],
            sides: super::NodeSides::Alternate(super::PairSide::First),
        };
        let pad_box = |lo: f64, hi: f64, node: Option<usize>| super::PadBox {
            lo: [lo, -1e-3, -1e-3],
            hi: [hi, 1e-3, 1e-3],
            pad: 1e-3,
            node,
        };
        let component = super::CarriedComponent {
            line: None,
            witness: Point3::new(0.5, 0.0, 0.0),
            boxes: vec![
                pad_box(-1e-3, 1e-3, Some(0)),
                pad_box(5e-4, 0.5, None),
                pad_box(0.5, 1.0, None),
            ],
            runs: Vec::new(),
            carrier: crate::StatedCurve::new(geom::Curve3::line(
                Point3::origin(),
                geom_core::UnitVec3::exact_x(),
            )),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::default(),
            },
            certificate: None,
            winds: [false, false],
            pad: 1e-3,
            reach: 0.0,
        };
        let carried = super::CarriedSection {
            touching: Vec::new(),
            components: vec![component],
            nodes: vec![node],
            joints: Vec::new(),
            lever: geom_core::test_support::fixture_lever(1.0),
        };
        let at = |x: f64, y: f64| carried.site(Point3::new(x, y, 0.0), band());
        assert!(
            matches!(at(5e-4, 0.0), Err(super::SiteRefusal::Escalated(_))),
            "in the node's box: {:?}",
            at(5e-4, 0.0)
        );
        assert!(
            matches!(at(0.25, 0.0), Ok(super::SiteReading::OnArc(f)) if f.component == 0),
            "past the box: {:?}",
            at(0.25, 0.0)
        );
        assert!(
            matches!(at(0.25, 0.1), Err(super::SiteRefusal::Desync(_))),
            "off every box: {:?}",
            at(0.25, 0.1)
        );
    }

    /// **A site on two arcs of one node, off it, escalates on its distance
    /// from the node** ([`super::CarriedSection::site`]): two straight
    /// arcs from a node at the origin, along `+x` and turned from it by
    /// the band's zero in radians, a crossing no classified pair lists. A
    /// site halfway along, midway between them, is a quarter of the band's
    /// zero from each, so it reads on both, and it escalates on
    /// `SectionSiteRead::SiteAtNode`, whichever arc is listed first. The same two
    /// arcs naming no node in common are a desync, and at the node the
    /// site names the node. Red against the last arc read being kept (the
    /// site then reads on it).
    #[test]
    fn a_site_on_two_arcs_of_one_node_off_it_escalates() {
        use super::{
            ComponentEnds, NodeEnd, NodeEnds, NodeLine, RaySense, SiteReading, SiteRefusal,
        };
        use geom_core::{Point3, Vec3};
        let turn = band().zero();
        let arc = |along: Vec3<f64>, node: usize| super::CarriedComponent {
            line: None,
            witness: Point3::origin() + along * 0.5,
            boxes: Vec::new(),
            runs: Vec::new(),
            carrier: crate::StatedCurve::new(geom::Curve3::line(
                Point3::origin(),
                geom::stated_direction(along),
            )),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: ComponentEnds {
                    nodes: NodeEnds {
                        start: Some(NodeEnd {
                            node,
                            line: NodeLine::First,
                            sense: RaySense::Along,
                        }),
                        end: None,
                    },
                    ..ComponentEnds::default()
                },
            },
            certificate: None,
            winds: [false, false],
            pad: 0.0,
            reach: 0.0,
        };
        let node = |point: Point3<f64>| super::SectionNode {
            point,
            normal: Vec3::unit_z(),
            lines: [Vec3::unit_x(), Vec3::unit_y()],
            sides: super::NodeSides::Alternate(super::PairSide::First),
        };
        let rays = [Vec3::unit_x(), Vec3::new(turn.cos(), turn.sin(), 0.0)];
        let section = |order: [usize; 2], nodes: [usize; 2]| super::CarriedSection {
            touching: Vec::new(),
            components: order.map(|k| arc(rays[k], nodes[k])).to_vec(),
            nodes: vec![node(Point3::origin()), node(Point3::new(0.0, 0.0, 1.0))],
            joints: Vec::new(),
            lever: geom_core::test_support::fixture_lever(1.0),
        };
        let site = Point3::new(0.5, 0.25 * turn, 0.0);
        for order in [[0, 1], [1, 0]] {
            let shared = section(order, [0, 0]);
            let read = shared.site(site, band());
            assert!(
                matches!(&read, Err(SiteRefusal::Escalated(e))
                    if e.predicate == super::SectionSiteRead::SiteAtNode.erased()),
                "{order:?}: between two arcs of one node: {read:?}"
            );
            let at = shared.site(Point3::origin(), band());
            assert!(
                matches!(at, Ok(SiteReading::AtNode(0))),
                "{order:?}: at the node: {at:?}"
            );
            let apart = section(order, [0, 1]).site(site, band());
            assert!(
                matches!(apart, Err(SiteRefusal::Desync(_))),
                "{order:?}: between two arcs that share no node: {apart:?}"
            );
        }
    }

    /// **A site on a carrier past the session box is read for every
    /// candidate its foot admits**: an arc along `+x` 2 km out, carried
    /// with a pad. Its foot holds only a band, so it is posed against the
    /// box standing in for the run's rounding reach `R`, and is shallow:
    /// its reach is about twice the band's escalation, and the site's
    /// along-residual with that reach is not in the zero
    /// (`SectionSiteRead::SiteFootAlong`), so a site on the arc escalates rather
    /// than read at the one foot drawn. Red under
    /// `ONE_FOOT_MUTANT=foot-along-without-reach`. `R` is owed to this
    /// path (`work/scalar/the-run-s-rounding-reach-reaches-the-band-only-foot-readers.md`).
    #[test]
    fn a_site_on_a_carrier_past_the_box_is_read_for_every_candidate() {
        use geom_core::Point3;
        let origin = Point3::new(2000.0, 0.0, 0.0);
        let component = super::CarriedComponent {
            line: None,
            witness: Point3::new(2000.5, 0.0, 0.0),
            boxes: vec![super::PadBox {
                lo: [2000.4, -1e-2, -1e-2],
                hi: [2000.6, 1e-2, 1e-2],
                pad: 1e-3,
                node: None,
            }],
            runs: Vec::new(),
            carrier: crate::StatedCurve::new(geom::Curve3::line(
                origin,
                geom_core::UnitVec3::exact_x(),
            )),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::default(),
            },
            certificate: None,
            winds: [false, false],
            pad: 1e-3,
            reach: 0.0,
        };
        let got = component.reads(Point3::new(2000.5, 0.0, 0.0), band());
        assert!(
            matches!(&got, Err(super::SiteRefusal::Escalated(d)) if d.predicate == crate::pair_section::SectionSiteRead::SiteFootAlong.erased()),
            "{got:?}"
        );
    }

    /// The unit circle about the origin cut to `(0, 1)`, with `pad`, and
    /// the shallow foot of a point a millimetre from its centre at angle
    /// `theta`: in the box, shallow by its slope `s = 10⁻³` alone
    /// (`L ÷ s ≈ 2·10³` past `R = 10³`), its reach along the carrier
    /// about the band's zero over `s`, a micrometre. Returns the foot's
    /// place and that reach.
    fn a_shallow_foot_on_the_unit_circle(
        pad: f64,
        theta: f64,
    ) -> (
        super::CarriedComponent<f64>,
        geom_core::Point3<f64>,
        f64,
        f64,
    ) {
        use geom_core::{Point3, Vec3};
        let component = super::CarriedComponent {
            line: None,
            witness: Point3::new(1.0, 0.0, 0.0),
            boxes: Vec::new(),
            runs: Vec::new(),
            carrier: crate::StatedCurve::new(geom::Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::cut(),
            },
            certificate: None,
            winds: [false, false],
            pad,
            reach: 0.0,
        };
        let q = Point3::new(1e-3 * theta.cos(), 1e-3 * theta.sin(), 0.0);
        let Ok(geom::one_foot::Settled::Admitted { t, along }) = component.carrier.settle_foot(
            q,
            theta,
            Some((0.0, 1.0)),
            band(),
            geom_core::tolerance::SESSION_BOX_EXTENT,
        ) else {
            panic!("the in-box shallow foot is admitted")
        };
        let along = geom_core::test_support::metres_of(along);
        assert!(
            along > 100.0 * band().escalate(),
            "the foot's reach matters against the band: {along:e}"
        );
        (component, q, t, along)
    }

    /// **A polished foot is taken only where the window holds it with its
    /// reach** ([`super::CarriedComponent::polished`],
    /// `SectionSiteRead::SiteFootWindow`): an in-box shallow foot (reach `a`,
    /// about a micrometre) on a padded arc whose window is `2a`, its seed
    /// `1.5a` from it. The seed moved within the window, but the foot and
    /// whatever lies within its reach need not be: the seed stands, its
    /// reach with it.
    ///
    /// Red against: the window read without the foot's reach
    /// (`ONE_FOOT_MUTANT=window-without-reach`).
    #[test]
    fn a_polished_foot_is_taken_only_where_its_window_holds_its_reach() {
        let (mut component, q, t, along) = a_shallow_foot_on_the_unit_circle(1.0, 0.5);
        component.pad = 2.0 * along - band().escalate();
        let seed = t + 1.5 * along;
        let got = component.polished(q, (super::Witness::Searched(seed), None), band());
        assert_eq!(
            got,
            Ok(geom::Sought::at(seed, None)),
            "the foot at {t} (reach {along:e})"
        );
    }

    /// **The window counts the seed's own reach too**: the same foot and
    /// window, the seed a fifth of `a` from it, so the seed moved and the
    /// foot's reach are well inside. A seed whose other candidates lie `a`
    /// away may stand for a point past the window, and it stands with its
    /// reach; one with none gives way to the foot.
    ///
    /// Red against: the window read without the seed's reach.
    #[test]
    fn a_polished_foot_is_taken_only_where_its_window_holds_its_seeds_reach() {
        let (mut component, q, t, along) = a_shallow_foot_on_the_unit_circle(1.0, 0.5);
        component.pad = 2.0 * along - band().escalate();
        let seed = t + 0.2 * along;
        let far = component.polished(
            q,
            (
                super::Witness::Searched(seed),
                Some(geom_core::solved::Reach::metres(along)),
            ),
            band(),
        );
        assert_eq!(
            far,
            Ok(geom::Sought::at(
                seed,
                Some(geom_core::solved::Reach::metres(along))
            )),
            "the foot at {t}"
        );
        let taken = component
            .polished(q, (super::Witness::Searched(seed), None), band())
            .unwrap();
        assert!(
            taken.read_by(|at, along| along.is_some() && at != seed),
            "{taken:?}"
        );
    }

    /// **A foot whose admission reaches past the band's zero is no place
    /// to stand** ([`super::CarriedComponent::foot_along`],
    /// `SectionSiteRead::SiteFootAlong`): an in-box shallow foot (reach about a
    /// micrometre) on the unit circle, read from the site it is the foot
    /// of. At the foot itself the along-residual is within rounding of
    /// zero, but another candidate within its reach could stand off it
    /// by the reach: the reading escalates rather than place the site.
    ///
    /// Red against: the residual read without the foot's reach
    /// (`ONE_FOOT_MUTANT=foot-along-without-reach`).
    #[test]
    fn a_foot_reaching_past_the_zero_does_not_place_its_site() {
        let (component, q, t, along) = a_shallow_foot_on_the_unit_circle(0.0, 0.5);
        let got = component.foot_along(
            q,
            (
                super::Witness::Searched(t),
                Some(geom_core::solved::Reach::metres(along)),
            ),
            band(),
        );
        assert!(
            matches!(&got, Err(super::SiteRefusal::Escalated(d)) if d.predicate == crate::pair_section::SectionSiteRead::SiteFootAlong.erased()),
            "{got:?}: the foot at {t} (reach {along:e})"
        );
    }

    /// **A site beside its arc's stop is placed over a box that moves the
    /// two together**: a unit circle's arc over `(0, e)`, `e` in a box of
    /// real width, and a closed foot a millimetre before the stop or a
    /// millimetre past it at every member. A closed foot has no reach, so
    /// it reads inside by its gap alone (`SectionSiteRead::SiteInSpan`,
    /// `clear_of`), and past by its gap against twice the band's zero
    /// (`SectionSiteRead::SiteInSpanPast`), a bound read at its number.
    ///
    /// Red against: a bound entered as an unknown (`Allowance::apply`
    /// through `from_computed`), which leaves each reading as wide as the
    /// box.
    #[test]
    fn a_site_moving_with_its_arcs_stop_is_placed_over_a_box() {
        use geom_core::sym::with_session;
        use geom_core::{Interval, ParamSymbol, Point3, Real, Size, Sym, SymBudget, Vec3};
        type Boxed = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        for (before, inside) in [(1e-3, true), (-1e-3, false)] {
            let got = with_session(budget, || {
                let e = Boxed::param_over(
                    ParamSymbol::new(test_utils::symbol_id("arc_stop")),
                    Interval::from_bounds(0.99, 1.01),
                    0.99,
                    1.01,
                );
                let component = super::CarriedComponent {
                    line: None,
                    witness: Point3::new(Boxed::one(), Boxed::zero(), Boxed::zero()),
                    boxes: Vec::new(),
                    runs: Vec::new(),
                    carrier: crate::StatedCurve::new(geom::Curve3::circle(
                        Point3::origin(),
                        Vec3::unit_z(),
                        Size::fixture(Boxed::one()),
                        Vec3::unit_x(),
                    )),
                    span: (Boxed::zero(), e),
                    shape: super::ComponentShape::Open {
                        ends: super::ComponentEnds::cut(),
                    },
                    certificate: None,
                    winds: [false, false],
                    pad: 0.0,
                    reach: 0.0,
                };
                component
                    .within_span(e - Boxed::from_f64(before), None, band())
                    .map(|t| t.is_some())
            })
            .0;
            assert_eq!(got, Ok(inside), "{before:e} before the stop");
        }
    }

    /// **A site at its arc's start is inside it when its foot has no reach**:
    /// `t` is read in the turn at or above the start, so with no other
    /// candidate the start asks nothing. Red where the start is read at a
    /// reach of zero too: a site on the start reads neither side of it.
    #[test]
    fn a_site_at_its_arcs_start_with_no_reach_is_inside() {
        use geom_core::{Point3, Size, Vec3};
        let component = super::CarriedComponent {
            line: None,
            witness: Point3::new(1.0, 0.0, 0.0),
            boxes: Vec::new(),
            runs: Vec::new(),
            carrier: crate::StatedCurve::new(geom::Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::cut(),
            },
            certificate: None,
            winds: [false, false],
            pad: 0.0,
            reach: 0.0,
        };
        let got = component
            .within_span(0.0, None, band())
            .map(|t| t.is_some());
        assert_eq!(got, Ok(true), "at the start, no reach");
    }

    /// **A site that moves along its arc is placed over the whole of its
    /// box, where its foot has no reach and under a reach of zero alike**
    /// ([`super::CarriedComponent::foot_along`],
    /// `SectionSiteRead::SiteFootAlong`): a unit circle's arc and a site turned
    /// round it with its foot, by an angle in a box. The residual along
    /// the circle is zero by `sin² + cos² = 1`. Read alone, the identity test
    /// proves it at any width. Under a bound nothing is proved, and the
    /// answer is a measured zero: the residual's early form is zero, and so
    /// is that form's enclosure (`geom_core`'s `sym::read`, its third method).
    ///
    /// Red against: the read door without its third method, whose enclosures
    /// of the residual are second order in the box, under the reach of zero.
    /// The two answers still part where only a retry's form is zero
    /// (`geom_core`'s
    /// `a_zero_that_only_a_retry_shows_is_no_answer_under_a_reach`).
    #[test]
    fn a_site_turned_along_its_arc_is_placed_over_its_whole_box() {
        use geom_core::sym::with_session;
        use geom_core::{Interval, ParamSymbol, Point3, Real, Size, Sym, SymBudget, Vec3};
        type Boxed = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 64,
        };
        let placed = |w: f64, reach: Option<geom_core::solved::Reach>| {
            with_session(budget, || {
                let turn = Boxed::param_over(
                    ParamSymbol::new(test_utils::symbol_id("site_turn")),
                    Interval::from_bounds(0.3 - w, 0.3 + w),
                    0.3 - w,
                    0.3 + w,
                );
                let (s, c) = turn.sin_cos();
                let site = Point3::new(c, s, Boxed::zero());
                let component = super::CarriedComponent {
                    line: None,
                    witness: site,
                    boxes: Vec::new(),
                    runs: Vec::new(),
                    carrier: crate::StatedCurve::new(geom::Curve3::circle(
                        Point3::origin(),
                        Vec3::unit_z(),
                        Size::fixture(Boxed::one()),
                        Vec3::unit_x(),
                    )),
                    span: (Boxed::zero(), Boxed::one()),
                    shape: super::ComponentShape::Open {
                        ends: super::ComponentEnds::cut(),
                    },
                    certificate: None,
                    winds: [false, false],
                    pad: 0.0,
                    reach: 0.0,
                };
                match component.foot_along(site, (super::Witness::Foot(turn), reach), band()) {
                    Ok(_) => Ok(()),
                    Err(super::SiteRefusal::Escalated(e)) => Err(e.predicate),
                    Err(e) => unreachable!("the reading decides or escalates: {e:?}"),
                }
            })
            .0
        };
        for w in [1e-6, 1e-3, 1e-1] {
            assert_eq!(placed(w, None), Ok(()), "±{w:e}, no reach");
            let zero = Some(geom_core::solved::Reach::metres(0.0));
            assert_eq!(placed(w, zero), Ok(()), "±{w:e}, a reach of zero");
        }
    }

    /// **A site is inside an arc's span only past its foot's reach of the
    /// stop** ([`super::CarriedComponent::within_span`]): an in-box
    /// shallow foot (reach `a`, about a micrometre) on an arc whose stop
    /// is `a/2` past the foot. The foot reads inside by `a/2`, but a
    /// candidate within its reach lies past the stop: it is not read
    /// inside.
    ///
    /// Red against: the span read without the foot's reach
    /// (`ONE_FOOT_MUTANT=within-span-without-along`).
    #[test]
    fn a_site_is_inside_a_span_only_past_its_foots_reach() {
        let (mut component, _, t, along) = a_shallow_foot_on_the_unit_circle(0.0, 0.5);
        component.span = (0.0, t + 0.5 * along);
        let got = component.within_span(t, Some(geom_core::solved::Reach::metres(along)), band());
        assert!(
            !matches!(got, Ok(Some(_))),
            "{got:?}: the foot at {t} (reach {along:e})"
        );
    }

    /// **A site is inside an arc's span only past its foot's reach of the
    /// start** ([`super::CarriedComponent::within_span`]): the same
    /// in-box shallow foot on an arc whose start is `a/2` below it. The
    /// foot is at or above the start, but a candidate within its reach
    /// lies below: the site straddles the start and escalates.
    ///
    /// Red against: the span read without the foot's reach
    /// (`ONE_FOOT_MUTANT=within-span-without-along`).
    #[test]
    fn a_site_is_inside_a_span_only_past_its_foots_reach_of_the_start() {
        let (mut component, _, t, along) = a_shallow_foot_on_the_unit_circle(0.0, 0.5);
        component.span = (t - 0.5 * along, 1.0);
        let got = component.within_span(t, Some(geom_core::solved::Reach::metres(along)), band());
        assert!(
            matches!(&got, Err(super::SiteRefusal::Escalated(d)) if d.predicate == crate::pair_section::SectionSiteRead::SiteInSpanPastStraddle.erased()),
            "{got:?}: the foot at {t} (reach {along:e})"
        );
    }

    /// **A site read box by box reads the widest pad of the boxes it lies
    /// in, each widened by the band's escalation**
    /// ([`super::CarriedComponent::reads`]): an arc along `+x` read over
    /// two boxes about `x = ½`, of pads `10⁻³` and `5·10⁻³`. A site
    /// `3·10⁻³` off the carrier inside both reads on the arc, by the wider
    /// pad; a site past the box's end by half the band's escalation reads
    /// on it, the box widened; one past the box by a millimetre reads on
    /// nothing.
    ///
    /// Red against: the narrowest pad read, and the boxes read unwidened.
    #[test]
    fn a_site_reads_the_widest_pad_of_its_widened_boxes() {
        use geom_core::Point3;
        let pad_box = |lo: f64, hi: f64, pad: f64| super::PadBox {
            lo: [lo, -1e-2, -1e-2],
            hi: [hi, 1e-2, 1e-2],
            pad,
            node: None,
        };
        let component = super::CarriedComponent {
            line: None,
            witness: Point3::new(0.5, 0.0, 0.0),
            boxes: vec![pad_box(0.4, 0.6, 1e-3), pad_box(0.45, 0.55, 5e-3)],
            runs: Vec::new(),
            carrier: crate::StatedCurve::new(geom::Curve3::line(
                Point3::origin(),
                geom_core::UnitVec3::exact_x(),
            )),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::default(),
            },
            certificate: None,
            winds: [false, false],
            pad: 5e-3,
            reach: 0.0,
        };
        let at = |x: f64, y: f64| component.reads(Point3::new(x, y, 0.0), band());
        assert!(
            matches!(at(0.5, 3e-3), Ok(Some(_))),
            "within the wider pad: {:?}",
            at(0.5, 3e-3)
        );
        let past = 0.6 + 0.5 * band().escalate();
        assert!(
            matches!(at(past, 0.0), Ok(Some(_))),
            "past the box within the widening: {:?}",
            at(past, 0.0)
        );
        assert_eq!(at(0.601, 0.0), Ok(None), "past the box by a millimetre");
    }

    /// **The hairpin with two tube pieces**: a cubic hairpin whose two
    /// branches lie 0.2 apart, carried with a pad of 0.3, and two tube
    /// pieces with the carrier's run over each, `(0, 0.3)` on the near
    /// branch and `(0.7, 1)` on the far; the pieces and the component.
    fn hairpin_with_two_pieces() -> (super::TubeRun, super::TubeRun, super::CarriedComponent<f64>) {
        use geom_core::{Point3, spline::KnotVector};
        let net = geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.4, 0.0, 0.0),
                Point3::new(1.4, 0.2, 0.0),
                Point3::new(0.0, 0.2, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        // Each piece's box: the hull of its run's points, widened a hair.
        let piece = |(r0, r1): (f64, f64)| {
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for k in 0..=64 {
                let q = carrier.eval(r0 + (r1 - r0) * f64::from(k) / 64.0);
                for (i, x) in [q.x, q.y, q.z].into_iter().enumerate() {
                    lo[i] = lo[i].min(x - 1e-3);
                    hi[i] = hi[i].max(x + 1e-3);
                }
            }
            super::TubeRun {
                lo,
                hi,
                run: (r0, r1),
            }
        };
        let (near, far) = (piece((0.0, 0.3)), piece((0.7, 1.0)));
        let component = super::CarriedComponent {
            line: None,
            witness: carrier.eval(0.5),
            boxes: Vec::new(),
            runs: vec![near, far],
            carrier: crate::StatedCurve::new(carrier.clone()),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::default(),
            },
            certificate: None,
            winds: [false, false],
            pad: 0.3,
            reach: 0.0,
        };
        (near, far, component)
    }

    /// **A site's parameter is its tube piece's place** (O1 of fork 275's
    /// step 3b): a cubic hairpin whose two branches lie 0.2 apart, carried
    /// with a pad of 0.3, wider than the branches' gap, and two tube pieces
    /// with the carrier's run over each, one per branch. A site on the far
    /// branch at `t = 0.92`, inside the far piece only, reads on the
    /// component at `0.92`: its foot is read over its piece's run. Red
    /// against the foot seeded at the span's start and held to the whole
    /// carrier: it polishes onto the near branch, whose gap (0.2) reads
    /// within the padded zero, and the site reads `t ≈ 0.08`.
    #[test]
    fn a_sites_parameter_is_its_tube_pieces_place() {
        let (near, far, component) = hairpin_with_two_pieces();
        let carrier = component.carrier.clone();
        let p = carrier.eval(0.92);
        let lies_in = |r: &super::TubeRun| r.holds(p, band().escalate()).unwrap();
        assert!(
            lies_in(&far) && !lies_in(&near),
            "the site lies in the far piece alone"
        );
        let got = component.reads(p, band());
        assert!(
            matches!(got, Ok(Some(t)) if (t - 0.92).abs() < 1e-6),
            "the site's parameter is its piece's place: {got:?}"
        );
    }

    /// **A point in no tube piece is off the component**: on the hairpin
    /// whose pieces run over `(0, 0.3)` and `(0.7, 1)`, the carrier's
    /// point at `t = 0.5` lies in neither, so it is not on the component,
    /// though it is on the carrier: every point of the component lies in
    /// its pieces. Red where a point in no piece falls back to the
    /// foot on the whole carrier, seeded at the span's start: the walk's
    /// restart reads it on, at `0.5`.
    #[test]
    fn a_point_in_no_tube_piece_is_off_the_component() {
        let (near, far, component) = hairpin_with_two_pieces();
        let p = component.carrier.eval(0.5);
        let lies_in = |r: &super::TubeRun| r.holds(p, band().escalate()).unwrap();
        assert!(
            !lies_in(&near) && !lies_in(&far),
            "the point lies in no piece"
        );
        assert_eq!(component.reads(p, band()), Ok(None));
    }

    /// **A site's foot is its orthogonal foot, not a witness**: a spline
    /// along `+x`, `t` its `x`, carried with a pad of `10⁻³` over two tube
    /// pieces, the carrier's run `(0, ½)` under a piece of the component
    /// reaching `x = ½ + 4·10⁻⁴` and `(½, 1)` under the rest. Two sites
    /// `5·10⁻⁴` off the carrier at `x = ½ + 10⁻⁴` and `½ + 3·10⁻⁴` lie in
    /// the first piece alone, whose run holds the foot at its end `½`:
    /// the carrier passes within the pad of each there, so `On` reads
    /// both at `½`. Each is read at its own foot within the band's zero or
    /// escalates, so two sites `2·10⁻⁴` apart along the component never
    /// read one place, nor an order the band does not support. A site
    /// inside the run reads its foot. Red against the witness kept as the
    /// foot: both read `½`.
    #[test]
    fn a_sites_foot_is_its_orthogonal_foot_not_a_witness() {
        use geom_core::{Point3, spline::KnotVector};
        let net = geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point3::origin(), Point3::new(1.0, 0.0, 0.0)],
            vec![1.0; 2],
        )
        .unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        let piece = |(x0, x1): (f64, f64), run: (f64, f64)| super::TubeRun {
            lo: [x0, -1e-3, -1e-3],
            hi: [x1, 1e-3, 1e-3],
            run,
        };
        let joint = 0.5 + 4e-4;
        let (first, second) = (
            piece((-1e-3, joint), (0.0, 0.5)),
            piece((joint, 1.0 + 1e-3), (0.5, 1.0)),
        );
        let component = super::CarriedComponent {
            line: None,
            witness: carrier.eval(0.25),
            boxes: Vec::new(),
            runs: vec![first, second],
            carrier: crate::StatedCurve::new(carrier),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::default(),
            },
            certificate: None,
            winds: [false, false],
            pad: 1e-3,
            reach: 0.0,
        };
        let zero = band().zero();
        let got = component.reads(Point3::new(0.25, 5e-4, 0.0), band());
        assert!(
            matches!(got, Ok(Some(t)) if (t - 0.25).abs() <= zero),
            "a site inside the run reads its foot: {got:?}"
        );
        let mut read = Vec::new();
        for x in [0.5 + 1e-4, 0.5 + 3e-4] {
            let p = Point3::new(x, 5e-4, 0.0);
            assert!(
                first.holds(p, band().escalate()).unwrap()
                    && !second.holds(p, band().escalate()).unwrap(),
                "x {x}: the site lies in the first piece alone"
            );
            match component.reads(p, band()) {
                Ok(Some(t)) => {
                    assert!(
                        (t - x).abs() <= zero,
                        "x {x}: read at {t}, not its foot within the zero"
                    );
                    read.push(t);
                }
                Err(super::SiteRefusal::Escalated(_)) => {}
                other => panic!("x {x}: neither its foot nor an escalation: {other:?}"),
            }
        }
        assert!(
            read.len() < 2 || read[0] < read[1],
            "the two sites read in their order along the component: {read:?}"
        );
    }

    /// **A witness kept for want of a foot moves as the site's foot**
    /// ([`super::CarriedComponent::polished`]): a spline along `+x` that
    /// slides along itself at rate 1, and a still site whose foot is `10⁻⁴`
    /// past a tube run's end, more than the window. The end is a value the
    /// search chose, and the place handed on falls back at rate 1, as the
    /// foot does. The component is built by hand: no dual marches one.
    /// Red where the kept witness is handed on still.
    #[test]
    fn a_kept_witness_moves_as_the_sites_foot() {
        use geom_core::{Dual, Point3, spline};
        let c = Dual::<f64>::constant;
        let p = Dual::new(0.0, 1.0);
        let vector = spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let net = geom::NurbsCurve3::new(
            spline::Knots::from(vector).fixture_at(c),
            vec![
                Point3::new(p, c(0.0), c(0.0)),
                Point3::new(p + c(1.0), c(0.0), c(0.0)),
            ],
            vec![c(1.0); 2],
        )
        .unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        let component = super::CarriedComponent {
            line: None,
            witness: carrier.eval(c(0.25)),
            boxes: Vec::new(),
            runs: vec![super::TubeRun {
                lo: [-1e-3; 3],
                hi: [1.1, 1e-3, 1e-3],
                run: (0.0, 0.5),
            }],
            carrier: crate::StatedCurve::new(carrier),
            span: (c(0.0), c(1.0)),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::default(),
            },
            certificate: None,
            winds: [false, false],
            pad: 1e-5,
            reach: 0.0,
        };
        let site = Point3::new(c(0.5 + 1e-4), c(0.0), c(0.0));
        let kept = component
            .polished(site, (super::Witness::Searched(0.5), None), band())
            .unwrap();
        kept.read_by(|t, _| {
            assert_eq!(t.value.to_bits(), 0.5f64.to_bits(), "kept: {t:?}");
            assert!((t.deriv + 1.0).abs() <= 1e-12, "the foot's rate: {t:?}");
        });
    }

    /// An open spline component over `(0, 1)` through `points`, of
    /// `degree`, carried with a pad of `10⁻³` over one tube piece, the
    /// carrier's run `run` under a box about the whole carrier.
    fn one_piece(
        points: Vec<geom_core::Point3<f64>>,
        degree: usize,
        run: (f64, f64),
    ) -> super::CarriedComponent<f64> {
        use geom_core::spline::KnotVector;
        let n = points.len();
        let mut knots = vec![0.0; degree + 1];
        knots.extend(vec![1.0; degree + 1]);
        assert_eq!(knots.len(), n + degree + 1, "a single-span net");
        let net = geom::NurbsCurve3::new(
            KnotVector::clamped(knots, degree).unwrap(),
            points.clone(),
            vec![1.0; n],
        )
        .unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for q in &points {
            for (i, x) in [q.x, q.y, q.z].into_iter().enumerate() {
                lo[i] = lo[i].min(x - 1e-2);
                hi[i] = hi[i].max(x + 1e-2);
            }
        }
        super::CarriedComponent {
            line: None,
            witness: carrier.eval(0.5),
            boxes: Vec::new(),
            runs: vec![super::TubeRun { lo, hi, run }],
            carrier: crate::StatedCurve::new(carrier),
            span: (0.0, 1.0),
            shape: super::ComponentShape::Open {
                ends: super::ComponentEnds::default(),
            },
            certificate: None,
            winds: [false, false],
            pad: 1e-3,
            reach: 0.0,
        }
    }

    /// **A site past an open component's end reads at that end**:
    /// straight splines along `+x` over `(0, 1)` at speeds `0.1` and `10`,
    /// the tube's run stopping short of the span's last end, and a site
    /// past the carrier's end by `2·10⁻⁴` and `3·10⁻⁴` off it, so its
    /// witness is the run's end and its along-residual points out of the
    /// span. The polish carries the witness to the span's end, where the
    /// residual still points out: the site reads at `1`, exactly. A site
    /// inside reads its own foot. Red against the span's ends swapped (the
    /// end the residual points past is then `0`, the span away), and
    /// against the witness returned in place of the end.
    #[test]
    fn a_site_past_an_open_end_reads_at_that_end() {
        use geom_core::Point3;
        let zero = band().zero();
        let line = |speed: f64, delta: f64| {
            one_piece(
                vec![Point3::origin(), Point3::new(speed, 0.0, 0.0)],
                1,
                (0.0, 1.0 - delta),
            )
        };
        let slow = line(0.1, 5.0 * zero);
        let past = |speed: f64| Point3::new(speed + 2e-4, 3e-4, 0.0);
        assert_eq!(
            slow.reads(past(0.1), band()),
            Ok(Some(1.0)),
            "five zeros short of the end in parameter: the site reads at the end"
        );
        let inside = slow.reads(Point3::new(0.05, 3e-4, 0.0), band());
        assert!(
            matches!(inside, Ok(Some(t)) if (0.1 * (t - 0.5)).abs() <= zero),
            "a site inside reads its foot: {inside:?}"
        );
        let fast = line(10.0, 1e-5);
        assert_eq!(
            fast.reads(past(10.0), band()),
            Ok(Some(1.0)),
            "the run a hundred microns short of the end in metres: the site reads at the end"
        );
    }

    /// **A curved component certifies its foot**: a quadratic arch, its
    /// curvature positive, so the along-residual falls slower than one per
    /// metre, and sites `5·10⁻⁴` off it along its normal at several
    /// parameters. Each reads at its own foot within the zero: the bound
    /// is read through the curvature, not refused for it. Red against a
    /// reading that escalates wherever the carrier bends.
    #[test]
    fn a_curved_components_foot_is_certified() {
        use geom_core::Point3;
        let arch = one_piece(
            vec![
                Point3::origin(),
                Point3::new(0.5, 0.5, 0.0),
                Point3::new(1.0, 0.0, 0.0),
            ],
            2,
            (0.0, 1.0),
        );
        for s in [0.15, 0.3, 0.5, 0.8] {
            let (at, d1) = arch.carrier.ders1(s);
            let normal = geom_core::Vec3::new(-d1.y, d1.x, 0.0).normalize();
            let p = at + normal * 5e-4;
            let got = arch.reads(p, band());
            assert!(
                matches!(got, Ok(Some(t)) if (arch.carrier.eval(t) - at).norm() <= band().zero()),
                "s {s}: the site reads its foot: {got:?}"
            );
        }
    }

    fn band() -> geom_core::Band {
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band")
    }

    /// The cylinder `radius 0.5` about `z`, and the sphere `radius` at
    /// `center`.
    fn wall_and_ball(
        center: (f64, f64, f64),
        radius: f64,
    ) -> (geom::Surface<f64>, geom::Surface<f64>) {
        use geom_core::{Point3, Vec3};
        (
            geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, -3.0),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
            },
            geom::Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(center.0, center.1, center.2),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            },
        )
    }

    /// The germ row's ball (radius `1/2` at the origin) against its donut
    /// (`R = 0.6`, `r = 0.2` about `y`) turned 0.9 rad about `(1, 1, 0)`
    /// and moved to `(0.05, 0.1, 0.02)`: the sphere cuts both tube
    /// circles of its meridian, two loops about the torus axis that no
    /// witness names.
    fn ball_round_the_axis() -> (geom::Surface<f64>, geom::Surface<f64>) {
        use geom_core::{Point3, Vec3};
        let k = Vec3::new(1.0, 1.0, 0.0).normalize();
        let (sn, cs) = 0.9f64.sin_cos();
        let y = Vec3::unit_y();
        let axis = y * cs + k.cross(y) * sn + k * (k.dot(y) * (1.0 - cs));
        let u_ref = axis.orthonormal_basis().0;
        (
            geom::Surface::Sphere {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
            },
            geom::Surface::Torus {
                frame: geom::Frame::new(Point3::new(0.05, 0.1, 0.02), axis, u_ref),
                ring: geom::RingTorus::fixture(0.6, 0.2, geom_core::Tol::witness()),
            },
        )
    }

    fn built(a: &geom::Surface<f64>, b: &geom::Surface<f64>) -> super::PairSection<f64> {
        match super::pair_section(a, b, None, None::<geom_core::NoLane>, band()) {
            Ok(super::SectionRead::Built(s)) => s,
            other => panic!("the value builds the pair: {other:?}"),
        }
    }

    /// The march with its first branch in its second's place: one loop
    /// found twice, the other dropped.
    fn doubled(
        section: &super::PairSection<f64>,
        band: geom_core::Band,
    ) -> Result<Vec<super::FittedCarrier<f64>>, super::CarryError> {
        let mut out = march_over_the_ball(section, band)?;
        assert!(out.len() >= 2, "a section of two loops at least");
        out[1] = out[0].clone();
        Ok(out)
    }

    /// **A doubled ring is caught** (R1): two general rings of a sphere
    /// past a wall's far ruling, and the ball round the donut's axis,
    /// listed from a march that found one loop twice, read counted and
    /// read marched. The count agrees. The wall's rings are each
    /// witnessed by the ruling sweep, so the counted listing sees it as a
    /// witness on no branch; the donut's are witnessless, and there, as
    /// in every marched listing, only the loops' identity can see it: each
    /// branch's witness lies on the other branch. (The lane is the door's
    /// own: its fields are written by its constructor alone, so the
    /// doubled march is handed to the listing `carry` hands its march
    /// to.)
    #[test]
    fn a_doubled_ring_is_caught() {
        use super::{CarryError, ClassCarrier, Components, SsiLane};
        for (what, (a, b), witnessed) in [
            (
                "two rings round the wall",
                wall_and_ball((0.1, 0.0, 0.2), 0.7),
                true,
            ),
            (
                "the ball round the donut's axis",
                ball_round_the_axis(),
                false,
            ),
        ] {
            let section = built(&a, &b);
            let listed = section
                .counted()
                .unwrap_or_else(|| panic!("{what}: counted"));
            assert!(
                listed.len() == 2
                    && listed.iter().all(|c| {
                        c.witness.is_some() == witnessed
                            && matches!(c.carrier, ClassCarrier::General)
                    }),
                "{what}: two general loops, witnessed: {witnessed}"
            );
            assert!(
                section.carry(Some(SsiLane::marched()), band()).is_ok(),
                "{what}: the march carries"
            );
            let marched = super::PairSection {
                components: Components::Marched,
                ..section.clone()
            };
            for (read, s) in [("counted", &section), ("marched", &marched)] {
                // The counted section's march, doubled: a marched cylinder ×
                // sphere section states no seeds to march from.
                let got = s.listed(|| doubled(&section, band()), band());
                assert!(
                    matches!(got, Err(CarryError::Desync(_))),
                    "{what}, {read}: one loop marched twice: {:?}",
                    got.map(|c| c.components().len())
                );
            }
        }
    }

    /// **A doubled loop among witnessless components is a desync** (R2),
    /// read on the matching itself, in either list order; and a listed
    /// witness on no branch the march found (a lone loop's, against
    /// another pose's march) is one too.
    #[test]
    #[allow(clippy::panic)]
    fn a_doubled_loop_among_witnessless_components_is_a_desync() {
        use super::{CarryError, PairSection};
        let (a, b) = ball_round_the_axis();
        let section = built(&a, &b);
        let mut listed = section.counted().expect("counted").to_vec();
        let fitted = march_over_the_ball(&section, band()).expect("the march");
        assert_eq!(fitted.len(), 2, "two loops");
        for (order, branch) in fitted.iter().enumerate() {
            let twice = vec![branch.clone(), branch.clone()];
            assert!(
                matches!(
                    PairSection::matched(&listed, twice, band()),
                    Err(CarryError::Desync(_))
                ),
                "branch {order} twice"
            );
            assert!(
                PairSection::matched(&listed, fitted.clone(), band()).is_ok(),
                "the march's own two, listed in order {order}"
            );
            listed.reverse();
        }
        let (wall, here) = wall_and_ball((0.5, 0.0, 0.2), 0.3);
        let (_, there) = wall_and_ball((0.5, 0.0, 1.2), 0.3);
        let lone = built(&wall, &here);
        let elsewhere = built(&wall, &there);
        let listed = lone.counted().expect("counted");
        assert!(listed[0].witness.is_some(), "a lone loop's witness");
        let theirs = march_over_the_ball(&elsewhere, band()).expect("the march");
        assert!(
            matches!(
                PairSection::matched(listed, theirs, band()),
                Err(CarryError::Desync(_))
            ),
            "a witness on no branch the march found"
        );
    }

    /// Two walls of radius `0.5`, about `z` and `0.3` rad off it `0.1`
    /// apart, over a region of radius `1.5` about the origin, which cuts
    /// their section in two arcs: the section, and the march's two
    /// branches.
    fn two_cut_arcs() -> (super::PairSection<f64>, Vec<super::FittedCarrier<f64>>) {
        use geom_core::{Point3, Vec3};
        let wall = |origin: Point3<f64>, axis: Vec3<f64>| geom::Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let a = wall(Point3::origin(), Vec3::unit_z());
        let b = wall(
            Point3::new(0.1, 0.0, 0.0),
            Vec3::new(0.0, 0.3f64.sin(), 0.3f64.cos()),
        );
        let region = crate::ExtentBall::fixture(Point3::origin(), 1.5);
        let section =
            match super::pair_section(&a, &b, Some(region), None::<geom_core::NoLane>, band()) {
                Ok(super::SectionRead::Built(s)) => s,
                other => panic!("the value builds the pair: {other:?}"),
            };
        let fitted = march_over_the_ball(&section, band()).expect("the march");
        (section, fitted)
    }

    /// `branch` cut at its parameter midpoint into two branches, each
    /// witnessed at its own midpoint: two different branches over one arc.
    fn halves(branch: &super::FittedCarrier<f64>) -> [super::FittedCarrier<f64>; 2] {
        let net = branch
            .carrier()
            .clamped_net(branch.span())
            .expect("a fitted branch is a spline")
            .expect("over its own span");
        let (lo, hi) = net.domain();
        let (before, after) = net.split_at(0.5 * (lo + hi)).expect("a knot edit");
        [before, after].map(|half| {
            let span = half.domain();
            let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(half));
            super::FittedCarrier {
                witness: carrier.eval(0.5 * (span.0 + span.1)),
                proved: super::Proved {
                    carrier,
                    span,
                    certificate: branch.certificate().clone(),
                },
                ..branch.clone()
            }
        })
    }

    /// **One cut arc found as two branches and the other missed is a
    /// desync** (PR 6137's shape), in either arc's place: the march's
    /// branches are two different halves of one arc, so the count agrees
    /// and no branch's witness lies on another ([`super::distinct`]). The
    /// listing names its arcs by their cut ends alone, no witness, so only
    /// the cut-end match can see it: one arc's two cut ends lie on two
    /// branches and the other's on none. The march's own two branches,
    /// in either order, match.
    #[test]
    fn a_cut_arc_found_twice_and_one_missed_is_a_desync() {
        use super::{CarryError, PairSection};
        let (section, fitted) = two_cut_arcs();
        let listed: Vec<_> = section
            .counted()
            .expect("counted")
            .iter()
            .cloned()
            .map(|c| super::SectionComponent { witness: None, ..c })
            .collect();
        assert_eq!(listed.len(), 2, "two arcs");
        assert!(
            listed.iter().all(|c| c.cut_ends.is_some()),
            "each names its cut ends"
        );
        assert_eq!(fitted.len(), 2, "two branches");
        for (k, branch) in fitted.iter().enumerate() {
            let twice = halves(branch).to_vec();
            let got = PairSection::matched(&listed, twice, band());
            assert!(
                matches!(got, Err(CarryError::Desync(_))),
                "arc {k} as two branches, the other missed: {:?}",
                got.map(|c| c.len())
            );
        }
        let mut reversed = fitted.clone();
        reversed.reverse();
        for (order, branches) in [("in order", fitted), ("reversed", reversed)] {
            let got = PairSection::matched(&listed, branches, band());
            assert!(
                got.is_ok(),
                "the march's own two, {order}: {:?}",
                got.map(|c| c.len())
            );
        }
    }

    /// The boxes of `branches`' tubes, as the march counted them.
    fn tubes(
        branches: &[super::FittedCarrier<f64>],
        pair: (&geom::Surface<f64>, &geom::Surface<f64>),
    ) -> Vec<crate::ssi::enclose::Box3> {
        branches
            .iter()
            .flat_map(|b| {
                let (Some(Ok(net)), crate::ssi::SsiTube::Spatial { radius, .. }) = (
                    b.carrier().clamped_net(b.span()),
                    b.certificate().limbs().unwrap().tube,
                ) else {
                    panic!("a fitted ℝ³ branch");
                };
                crate::ssi::certify::counted_chain(
                    &net,
                    pair,
                    (radius, b.certificate().limbs().unwrap().tube_boxes),
                    [None, None],
                )
                .expect("the chain the certificate counted")
                .into_iter()
                .map(|(bx, _, _)| bx)
            })
            .collect()
    }

    /// **The coverage keeps its calibrated headroom** (the row-5
    /// `debug_assert` in `ssi::march_cylinder_cylinder`): over the two
    /// cut arcs and the march's own branches it covers the ruling angle
    /// within a third of its halvings and a sixty-fourth of its cells,
    /// and with one branch's tubes dropped a meeting is missed.
    #[test]
    fn the_ruling_coverage_keeps_its_headroom() {
        use super::ruling::{COVERAGE_CELLS, COVERAGE_DEPTH, coverage};
        let (section, fitted) = two_cut_arcs();
        let super::PairPose::CylinderCylinder(pose) = section.pose() else {
            panic!("a cylinder pair");
        };
        let (a, b) = pose.operands();
        let read = coverage(a, b, pose.region(), &tubes(&fitted, (a, b))).expect("covered");
        assert!(
            read.depth <= COVERAGE_DEPTH / 3 && read.cells <= COVERAGE_CELLS / 64,
            "headroom: {read:?}"
        );
        assert!(
            matches!(
                coverage(a, b, pose.region(), &tubes(&fitted[..1], (a, b))),
                Err(super::ruling::Uncovered::Missed(_))
            ),
            "a branch's tubes dropped: its meetings missed"
        );
    }

    /// **A thin drill along a wide wall's flat is covered on the drill**
    /// ([`super::ruling::coverage_of_either`]): a wall eight times as wide as
    /// thick, elliptic, and a round one as wide, each with a drill of 0.15 of
    /// the half thickness, 0.87 of it off the axis. The coverage closes within
    /// the headroom, in either order, and with one loop's tubes dropped a
    /// meeting is missed.
    ///
    /// Mutant, red: the wide wall ruled first, whose cells have to be cut to
    /// the drill's breadth over the wall's.
    #[test]
    fn a_thin_drill_through_a_wide_wall_is_covered_on_the_drill() {
        use super::ruling::{COVERAGE_CELLS, Uncovered, coverage_of_either};
        use geom_core::{Point3, Vec3};
        let tol = geom_core::Tol::witness();
        let (half, r) = (0.125, 0.15 / 8.0);
        let (up, along) = (Vec3::unit_z(), Vec3::unit_x());
        let across = Vec3::new(0.7f64.cos(), 0.7f64.sin(), 0.0);
        let frame = geom::Frame::new(Point3::origin() - along * 5.0, along, up);
        let flat = geom::Surface::EllipticCylinder {
            frame,
            section: geom::SectionAxes::fixture(half, 1.0, tol),
        };
        let round = geom::Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(1.0, tol),
        };
        for (what, wall, reach) in [("elliptic", flat, half), ("round", round, 1.0)] {
            let drill = geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::origin() + up * (reach - r + 0.02 * half) - across * 5.0,
                    across,
                    up,
                ),
                radius: geom::Radius::fixture(r, tol),
            };
            let region = crate::ExtentBall::fixture(Point3::origin(), 8.0);
            let section = match super::pair_section(
                &wall,
                &drill,
                Some(region),
                None::<geom_core::NoLane>,
                band(),
            ) {
                Ok(super::SectionRead::Built(s)) => s,
                other => panic!("{what}: {other:?}"),
            };
            let super::PairPose::CylinderCylinder(pose) = section.pose() else {
                panic!("{what}: a cylinder pair");
            };
            let fitted = march_over_the_ball(&section, band())
                .unwrap_or_else(|e| panic!("{what}: the march: {e:?}"));
            let (a, b) = pose.operands();
            for pair in [(a, b), (b, a)] {
                let read = coverage_of_either(pair, pose.domain(), &tubes(&fitted, (a, b)))
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                assert!(read.cells <= COVERAGE_CELLS / 64, "{what}: {read:?}");
                let missed = coverage_of_either(pair, pose.domain(), &tubes(&fitted[1..], (a, b)));
                assert!(
                    matches!(missed, Err(Uncovered::Missed(_))),
                    "{what}: {missed:?}"
                );
            }
        }
    }

    /// **A thin rod thirty `ε` off a tangency with a cone carries**, turned in
    /// the tangent plane: its arcs run beside a ruling of the cone tangent to
    /// the rod, where the rod's rulings meet the cone all but twice at one point
    /// and their discriminant is read off its slope.
    ///
    /// The gap is never under 3e-8. *Not yet*: nearer than that the section's
    /// own sweep can run out of cells, which is not what this row asks
    /// (`work/lathe/a-cones-sweep-runs-out-of-cells-beside-a-tangency.md`).
    ///
    /// Mutants, each red: the discriminant's two terms read by their own hulls
    /// alone, and so on the rod's rulings alone.
    ///
    /// Pinned red at the least ε, where the walk takes more cells than the row
    /// allows: `work/sectarms/main-red-a-thin-rod-beside-a-cones-tangency-takes-more-cells-than-its-row-allows-at-the-least-eps.md`.
    #[test]
    fn a_thin_rod_beside_a_cones_tangency_carries() {
        test_utils::pinned_red::row(
            geom_core::Tol::witness().eps(),
            &[test_utils::least_eps()],
            "a_thin_rod_beside_a_cones_tangency_carries",
            &["Coverage { cells: 76558, depth: 13 }"],
            a_thin_rod_beside_a_cones_tangency_carries_row,
        );
    }

    fn a_thin_rod_beside_a_cones_tangency_carries_row() {
        use geom_core::{Point3, Vec3};
        let tol = geom_core::Tol::witness();
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::new(0.0, 2.0, 0.0), -Vec3::unit_y(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5f64.atan()),
        ));
        let normal = Vec3::new(1.0, 0.5, 0.0).normalize();
        let generator = Vec3::new(1.0, -2.0, 0.0).normalize();
        let axis = Vec3::unit_z() * 0.6f64.cos() + generator * 0.6f64.sin();
        let r = 0.05;
        let foot = Point3::new(0.5, 1.0, 0.0) - normal * (r + (30.0 * tol.eps()).max(3e-8));
        let rod = geom::Surface::Cylinder {
            frame: geom::Frame::new(foot - axis, axis, axis.orthonormal_basis().0),
            radius: geom::Radius::fixture(r, tol),
        };
        let region = crate::ExtentBall::fixture(Point3::new(0.0, 1.0, 0.0), 1.5);
        let section =
            match super::pair_section(&cone, &rod, Some(region), None::<geom_core::NoLane>, band())
            {
                Ok(super::SectionRead::Built(s)) => s,
                other => panic!("{other:?}"),
            };
        let fitted = march_over_the_ball(&section, band()).expect("the march");
        let super::PairPose::ConeCylinder(pose) = section.pose() else {
            panic!("a cone and a rod");
        };
        let pair = pose.operands();
        let got = super::ruling::coverage_of_either(pair, pose.domain(), &tubes(&fitted, pair));
        let read = got.unwrap_or_else(|e| panic!("covered: {e:?}"));
        assert!(read.cells <= super::ruling::COVERAGE_CELLS / 4, "{read:?}");
        // Neither wall's rulings leave it to the other's.
        for (ruled, partner) in [pair, (pair.1, pair.0)] {
            let got = super::ruling::coverage(ruled, partner, pose.region(), &tubes(&fitted, pair));
            let read = got.unwrap_or_else(|e| panic!("covered on {ruled:?}: {e:?}"));
            assert!(read.cells <= super::ruling::COVERAGE_CELLS / 4, "{read:?}");
        }
    }

    /// **The cylinder × sphere coverage keeps its headroom** (the row-5
    /// `debug_assert` in `ssi::march_cylinder_sphere`): over a sphere
    /// crossing the wall in one loop, in two, centred on it, and on a
    /// turned wall, read in both orders, each march's coverage closes
    /// within a third of `COVERAGE_DEPTH`'s halvings and a sixty-fourth of
    /// `COVERAGE_CELLS`'s cells, and with any one branch's tubes dropped
    /// a meeting is missed: no meeting lies outside the sphere's ball, so
    /// every one needs a tube. The calibration it measures is printed.
    #[test]
    fn the_cylinder_sphere_coverage_keeps_its_headroom() {
        use super::ruling::{COVERAGE_CELLS, COVERAGE_DEPTH, coverage};
        use geom_core::{Point3, Vec3};
        let turned = Vec3::new(0.3, -0.2, 1.0).normalize();
        let turned_wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.1, -0.2, 0.3),
                turned,
                turned.orthonormal_basis().0,
            ),
            radius: geom::Radius::fixture(0.4, geom_core::Tol::witness()),
        };
        let ball = |c: (f64, f64, f64), radius: f64| geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::new(c.0, c.1, c.2), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let (wall, _) = wall_and_ball((0.0, 0.0, 0.0), 1.0);
        let (mut deepest, mut most) = (0, 0);
        for (what, a, b) in [
            ("one loop", wall.clone(), ball((0.7, 0.1, 0.2), 0.4)),
            ("two loops", wall.clone(), ball((0.1, 0.0, 0.2), 0.7)),
            (
                "centred on the wall",
                wall.clone(),
                ball((0.0, 0.5, -0.1), 0.4),
            ),
            (
                "turned, one loop",
                turned_wall.clone(),
                ball((0.6, 0.1, 0.5), 0.35),
            ),
            (
                "turned, two loops",
                turned_wall.clone(),
                ball((0.2, -0.1, 0.0), 0.9),
            ),
        ] {
            for (order, x, y) in [("cylinder, sphere", &a, &b), ("sphere, cylinder", &b, &a)] {
                let label = format!("{what} ({order})");
                let section = built(x, y);
                let super::PairPose::CylinderSphere(pose) = section.pose() else {
                    panic!("{label}: a cylinder × sphere pose");
                };
                let fitted = march_over_the_ball(&section, band())
                    .unwrap_or_else(|e| panic!("{label}: the march: {e:?}"));
                assert_eq!(
                    fitted.len(),
                    section.seeds().len(),
                    "{label}: one branch per witness"
                );
                let read = coverage(
                    pose.cylinder(),
                    pose.sphere(),
                    pose.ball(),
                    &tubes(&fitted, (pose.cylinder(), pose.sphere())),
                )
                .unwrap_or_else(|cell| panic!("{label}: uncovered at {cell:?}"));
                assert!(
                    read.depth <= COVERAGE_DEPTH / 3 && read.cells <= COVERAGE_CELLS / 64,
                    "{label}: headroom: {read:?}"
                );
                (deepest, most) = (deepest.max(read.depth), most.max(read.cells));
                for k in 0..fitted.len() {
                    let mut kept = fitted.clone();
                    kept.remove(k);
                    let missed = coverage(
                        pose.cylinder(),
                        pose.sphere(),
                        pose.ball(),
                        &tubes(&kept, (pose.cylinder(), pose.sphere())),
                    );
                    assert!(
                        matches!(missed, Err(super::ruling::Uncovered::Missed(_))),
                        "{label}: branch {k}'s tubes dropped: {missed:?}"
                    );
                }
            }
        }
        println!("cylinder × sphere coverage: deepest {deepest} halvings, at most {most} cells");
    }

    /// **Cut ends matched one to one, not by count or by witness**: each
    /// arc's witness and count unchanged, but its two cut ends swapped
    /// with the other arc's one at a time, or both set to one end, or a
    /// cut arc listed as a loop, is a desync.
    #[test]
    fn cut_ends_that_do_not_end_one_branch_are_a_desync() {
        use super::{CarryError, ComponentShape, PairSection};
        let (section, fitted) = two_cut_arcs();
        let listed = section.counted().expect("counted").to_vec();
        let ends = |k: usize| listed[k].cut_ends.expect("cut ends");
        let with = |first: [geom_core::Point3<f64>; 2], second: [geom_core::Point3<f64>; 2]| {
            let mut out = listed.clone();
            out[0].cut_ends = Some(first);
            out[1].cut_ends = Some(second);
            out
        };
        let (a, b) = (ends(0), ends(1));
        let loop_listed = {
            let mut out = listed.clone();
            out[0].shape = ComponentShape::Loop;
            out[0].cut_ends = None;
            out
        };
        for (what, bad) in [
            (
                "ends crossed between the arcs",
                with([a[0], b[1]], [b[0], a[1]]),
            ),
            ("one arc's two ends at one end", with([a[0], a[0]], b)),
            ("a cut arc listed as a loop", loop_listed),
        ] {
            let got = PairSection::matched(&bad, fitted.clone(), band());
            assert!(
                matches!(got, Err(CarryError::Desync(_))),
                "{what}: {:?}",
                got.map(|c| c.len())
            );
        }
        assert!(
            PairSection::matched(&listed, fitted, band()).is_ok(),
            "the arcs as listed"
        );
    }

    /// **A node-joined set's winding is held by its arcs or the carry
    /// desyncs**: the two rings of a sphere past a wall's far ruling,
    /// read as one node-joined set, carry where the set claims the
    /// winding about the wall the rings hold, and desync where it claims
    /// one about the sphere they do not.
    #[test]
    fn a_node_sets_claimed_winding_is_held_by_its_arcs() {
        use super::{CarryError, NodeSet, SsiLane};
        let (a, b) = wall_and_ball((0.1, 0.0, 0.2), 0.7);
        let section = built(&a, &b);
        let with = |winds| super::PairSection {
            node_sets: vec![NodeSet {
                arcs: vec![0, 1],
                winds,
            }],
            ..section.clone()
        };
        assert!(
            with([true, false])
                .carry(Some(SsiLane::marched()), band())
                .is_ok(),
            "the rings wind about the wall"
        );
        assert!(
            matches!(
                with([false, true]).carry(Some(SsiLane::marched()), band()),
                Err(CarryError::Desync(_))
            ),
            "the rings do not wind about the sphere"
        );
    }

    /// **The witnessless matching is not first fit** (an order that
    /// defeats it): the ball round the donut's axis with its two
    /// components claiming `[true, false]` and `[false, true]` against
    /// branches winding `[true, true]` and `[true, false]`, listed in the
    /// order where first fit gives the first component the `[true, true]`
    /// branch and leaves the second none. The matching takes the
    /// `[true, false]` branch for the first and carries.
    #[test]
    fn the_witnessless_matching_is_not_first_fit() {
        use super::{PairSection, Winding};
        let (a, b) = ball_round_the_axis();
        let section = built(&a, &b);
        let mut listed = section.counted().expect("counted").to_vec();
        listed[0].winds = [true, false];
        listed[1].winds = [false, true];
        let mut fitted = march_over_the_ball(&section, band()).expect("the march");
        let turn = Winding {
            about_axis: 1,
            about_core: 0,
        };
        fitted[0].winding = [turn, turn];
        fitted[1].winding = [turn, Winding::default()];
        let carried = PairSection::matched(&listed, fitted, band())
            .unwrap_or_else(|e| panic!("a matching exists: {e:?}"));
        assert_eq!(
            carried.iter().map(|c| c.winds).collect::<Vec<_>>(),
            [[true, false], [true, true]],
            "each component on the branch its claim needs"
        );
    }

    /// The farthest a corner or centre of any of `boxes` stands from
    /// the nearest of `dense`, carrier points.
    fn farthest_sampled<E>(
        boxes: &[(crate::ssi::enclose::Box3, E, (f64, f64))],
        dense: &[geom_core::Point3<f64>],
    ) -> f64 {
        use geom_core::Point3;
        use geom_core::test_support::RawEnds as _;
        let mut worst = 0.0f64;
        for (bx, _, _) in boxes {
            let [x, y, z] = [bx.x, bx.y, bx.z].map(|s| [s.lo(), s.hi()]);
            let centre = Point3::new(
                0.5 * (x[0] + x[1]),
                0.5 * (y[0] + y[1]),
                0.5 * (z[0] + z[1]),
            );
            let corners = (0..8).map(|k| Point3::new(x[k & 1], y[(k >> 1) & 1], z[(k >> 2) & 1]));
            for q in corners.chain([centre]) {
                let d = dense
                    .iter()
                    .map(|&c| (q - c).norm())
                    .fold(f64::INFINITY, f64::min);
                worst = worst.max(d);
            }
        }
        worst
    }

    /// `br`'s carrier at 4097 even parameters of its span, and the
    /// widest gap between neighbours.
    fn dense_carrier(br: &super::FittedCarrier<f64>) -> (Vec<geom_core::Point3<f64>>, f64) {
        let (lo, hi) = br.span();
        let dense: Vec<_> = (0..=4096)
            .map(|i| br.carrier().eval(lo + (hi - lo) * f64::from(i) / 4096.0))
            .collect();
        let spacing = dense
            .windows(2)
            .map(|w| (w[1] - w[0]).norm())
            .fold(0.0, f64::max);
        (dense, spacing)
    }

    /// A box's sides as bounds, with its span: what two chains are
    /// compared by.
    fn sides<E>(l: &(crate::ssi::enclose::Box3, E, (f64, f64))) -> ([(f64, f64); 3], (f64, f64)) {
        use geom_core::test_support::RawEnds as _;
        ([l.0.x, l.0.y, l.0.z].map(|s| (s.lo(), s.hi())), l.2)
    }

    /// **Closeness is checked, and the pad is not the tube**: every
    /// marched loop's limb-2 bound and its narrow rung lie within its
    /// pad; every corner and centre of every box of the narrow rung's
    /// chain lies within the pad of the carrier (read against `4096`
    /// carrier points, within their spacing), and the pad stands well
    /// inside the hull-diameter bound; the witness lies in every such
    /// box whose span holds it, and its reach is no wider than one. The
    /// winding's pieces are that chain, box for box, and so are a loop's
    /// runs. The tube is a
    /// second claim: its chain is the one the certificate counted, its
    /// rung is wider than the narrow one, and read off it the pad would
    /// be wider. A certificate whose limb-2 bound stands past the pad
    /// refuses `PadShort`, and one whose count of either chain is off,
    /// or whose narrow rung was not asked, desyncs.
    #[test]
    fn a_marched_loops_pad_holds_its_narrow_chain_and_its_limb_two_bound() {
        use super::{CarryError, Tube};
        use crate::ssi::certify::{counted_chain, counted_narrow};
        use crate::ssi::{NarrowRung, SsiTube};

        use geom_core::test_support::RawEnds as _;
        for (what, (a, b)) in [
            (
                "two rings round the wall",
                wall_and_ball((0.1, 0.0, 0.2), 0.7),
            ),
            ("the ball round the donut's axis", ball_round_the_axis()),
        ] {
            let section = built(&a, &b);
            let pair = section.pose().operands();
            for br in march_over_the_ball(&section, band()).expect("the march") {
                let SsiTube::Spatial {
                    radius,
                    narrow: Some(narrow),
                    ..
                } = br.certificate().limbs().unwrap().tube
                else {
                    panic!("{what}: a spatial tube, its narrow rung asked");
                };
                assert!(
                    br.certificate().limbs().unwrap().hull_sup <= br.pad
                        && narrow.rung < br.pad
                        && narrow.rung < radius,
                    "{what}: limb 2 {:e}, narrow rung {:e}, tube {radius:e}, pad {:e}",
                    br.certificate().limbs().unwrap().hull_sup,
                    narrow.rung,
                    br.pad
                );
                let (lo, hi) = br.span();
                let mid = 0.5 * (lo + hi);
                let net = br
                    .carrier()
                    .clamped_net(br.span())
                    .expect("a spline")
                    .expect("its net");
                let of = |certificate: &super::SsiCertificate| {
                    Tube::of((&net, true), pair, certificate, mid)
                };
                let tube = of(br.certificate().limbs().unwrap()).expect("the tube");
                assert_eq!((tube.pad, tube.reach), (br.pad, br.reach), "{what}");
                let wide = counted_chain(
                    &net,
                    pair,
                    (radius, br.certificate().limbs().unwrap().tube_boxes),
                    [None, None],
                )
                .expect("the tube's chain is the one the certificate counted");
                let chain = counted_narrow(&net, pair, narrow, [None, None])
                    .expect("the narrow chain is the one the certificate counted");
                assert_eq!(tube.runs.len(), chain.len(), "{what}: a run a narrow box");
                assert_eq!(
                    tube.narrow.iter().map(sides).collect::<Vec<_>>(),
                    chain.iter().map(sides).collect::<Vec<_>>(),
                    "{what}: the winding's pieces are the narrow chain, box for box"
                );
                let (dense, spacing) = dense_carrier(&br);
                let worst = farthest_sampled(&chain, &dense);
                assert!(
                    worst <= br.pad + spacing,
                    "{what}: a narrow-chain point {worst:e} from the carrier, pad {:e}",
                    br.pad
                );
                // The tube reaches past the pad: the pad is the narrow
                // rung's claim, not the tube's.
                let reach = farthest_sampled(&wide, &dense);
                assert!(
                    br.pad + spacing < reach,
                    "{what}: the pad {:e} stands below the tube's reach {reach:e} (rungs \
                     {:e}, {radius:e})",
                    br.pad,
                    narrow.rung
                );
                let diag = |bx: &crate::ssi::enclose::Box3| {
                    crate::carrier_net::diagonal(&[bx.x, bx.y, bx.z].map(|s| (s.lo(), s.hi())))
                };
                let held: Vec<_> = chain
                    .iter()
                    .filter(|(_, _, (l, h))| *l <= mid && mid <= *h)
                    .collect();
                assert!(
                    !held.is_empty()
                        && held.iter().all(|(bx, _, _)| {
                            let w = br.witness;
                            [(bx.x, w.x), (bx.y, w.y), (bx.z, w.z)]
                                .iter()
                                .all(|(s, v)| s.lo() <= *v && *v <= s.hi())
                        }),
                    "{what}: the witness lies in the boxes whose span holds it"
                );
                assert!(
                    br.reach
                        <= held
                            .iter()
                            .map(|(bx, _, _)| diag(bx))
                            .fold(f64::INFINITY, f64::min),
                    "{what}: the reach {:e} is no wider than a box holding the witness",
                    br.reach
                );
                // Tight as well as sound: within 1.5 times the farthest
                // corner or centre read on the dense carrier.
                assert!(
                    br.pad <= 1.5 * worst + spacing,
                    "{what}: pad {:e} against the chain's farthest sampled point {worst:e}",
                    br.pad
                );
                let mut loose = *br.certificate().limbs().unwrap();
                loose.hull_sup = 2.0 * br.pad;
                assert!(
                    matches!(
                        of(&loose),
                        Err(CarryError::Refused(super::CarryRefusal::PadShort { .. }))
                    ),
                    "{what}: a limb-2 bound past the pad refuses"
                );
                let mut miscounted = *br.certificate().limbs().unwrap();
                miscounted.tube_boxes += 1;
                let mut narrow_miscounted = *br.certificate().limbs().unwrap();
                narrow_miscounted.tube = SsiTube::Spatial {
                    radius,
                    narrow: Some(NarrowRung {
                        boxes: narrow.boxes + 1,
                        ..narrow
                    }),
                    nodes: [None, None],
                };
                let mut unasked = *br.certificate().limbs().unwrap();
                unasked.tube = SsiTube::Spatial {
                    radius,
                    narrow: None,
                    nodes: [None, None],
                };
                for (which, certificate) in [
                    ("the tube's count off", miscounted),
                    ("the narrow chain's count off", narrow_miscounted),
                    ("no narrow rung asked", unasked),
                ] {
                    assert!(
                        matches!(of(&certificate), Err(CarryError::Desync(_))),
                        "{what}: {which} desyncs"
                    );
                }
            }
        }
    }

    /// **An open arc's pad holds what the tube holds of it past its
    /// carrier's ends** (W3's closeness). Two walls' section cut by the
    /// region in arcs: each arc's tube reaches past its carrier's two
    /// ends, where the narrow chain does not, and every corner and
    /// centre of the tube's first and last boxes lies within the pad of
    /// the carrier; read as a loop's, off the narrow chain alone, the
    /// pad is narrower than those boxes reach.
    #[test]
    fn an_open_arcs_pad_holds_its_tubes_end_boxes() {
        use super::Tube;
        use crate::ssi::SsiTube;
        use crate::ssi::certify::counted_chain;
        let (section, fitted) = two_cut_arcs();
        let pair = section.pose().operands();
        assert!(!fitted.is_empty(), "arcs the region cuts");
        for br in &fitted {
            assert!(
                !matches!(br.end, super::BranchEnd::Closed),
                "an arc cut by the domain"
            );
            let SsiTube::Spatial { radius, .. } = br.certificate().limbs().unwrap().tube else {
                panic!("a spatial tube");
            };
            let net = br
                .carrier()
                .clamped_net(br.span())
                .expect("a spline")
                .expect("its net");
            let wide = counted_chain(
                &net,
                pair,
                (radius, br.certificate().limbs().unwrap().tube_boxes),
                [None, None],
            )
            .expect("the counted tube");
            let ends = [wide[0], wide[wide.len() - 1]];
            let (dense, spacing) = dense_carrier(br);
            let reach = farthest_sampled(&ends, &dense);
            assert!(
                reach <= br.pad + spacing,
                "the tube's end boxes reach {reach:e}, within the pad {:e}",
                br.pad
            );
            let mid = 0.5 * (br.span().0 + br.span().1);
            let as_a_loop = Tube::of((&net, true), pair, br.certificate().limbs().unwrap(), mid)
                .expect("the narrow chain alone");
            assert!(
                as_a_loop.pad + spacing < reach,
                "the narrow chain's pad {:e} does not hold the end boxes' reach {reach:e}",
                as_a_loop.pad
            );
        }
    }

    /// **What a reader banks is what limb 3 proved, where its cover was
    /// halved** (C2). The ball round the donut's axis at a band of
    /// `1e-6`, where the march's samples are coarse: each loop's tube is
    /// proved over a cover with more boxes than the carrier has spans.
    /// The chain a reader re-derives at the certificate's rung is that
    /// cover: it has the boxes the certificate counted, its spans tile
    /// the carrier's without a gap, and it is the same chain with the
    /// pair in either order. The march's accounting closed on it. A site
    /// is sought over the narrow rung's boxes, which the certificate
    /// counted beside it.
    #[test]
    fn a_halved_cover_is_the_chain_its_readers_bank() {
        use super::Tube;
        use crate::ssi::SsiTube;
        use crate::ssi::certify::{counted_chain, tube_chain};
        let coarse = geom_core::Band::new(1e-6, 1e-5).expect("a band");
        let (a, b) = ball_round_the_axis();
        let section = match super::pair_section(&a, &b, None, None::<geom_core::NoLane>, coarse) {
            Ok(super::SectionRead::Built(s)) => s,
            other => panic!("the pair's section: {other:?}"),
        };
        let pair = section.pose().operands();
        let fitted = march_over_the_ball(&section, coarse).expect("the march");
        assert_eq!(fitted.len(), 2, "two loops");
        for br in &fitted {
            let SsiTube::Spatial {
                radius,
                narrow: Some(narrow),
                ..
            } = br.certificate().limbs().unwrap().tube
            else {
                panic!("a spatial tube, its narrow rung asked");
            };
            let net = br
                .carrier()
                .clamped_net(br.span())
                .expect("a spline")
                .expect("its net");
            // No box is ten metres wide, so nothing is halved at that rung.
            let first = tube_chain(&net, pair, 10.0).len();
            let chain = counted_chain(
                &net,
                pair,
                (radius, br.certificate().limbs().unwrap().tube_boxes),
                [None, None],
            )
            .expect("the chain the certificate counted");
            assert!(
                chain.len() > first && narrow.rung < radius,
                "the tube's cover was halved: {} boxes of {first}, rungs {:e}, {radius:e}",
                chain.len(),
                narrow.rung
            );
            assert!(
                chain.windows(2).all(|w| w[0].2.1 == w[1].2.0)
                    && chain.first().map(|l| l.2.0) == Some(br.span().0)
                    && chain.last().map(|l| l.2.1) == Some(br.span().1),
                "the halves tile the carrier's span"
            );
            let swapped = tube_chain(&net, (pair.1, pair.0), radius);
            assert_eq!(
                chain.iter().map(sides).collect::<Vec<_>>(),
                swapped.iter().map(sides).collect::<Vec<_>>(),
                "the pair's order does not move the cover"
            );
            let mid = 0.5 * (br.span().0 + br.span().1);
            let tube = Tube::of((&net, true), pair, br.certificate().limbs().unwrap(), mid)
                .expect("the carry reads the tube");
            assert_eq!(
                tube.runs.len(),
                narrow.boxes as usize,
                "and seats a site on the narrow rung's boxes"
            );
        }
    }

    /// **The accounting banks only the chain a certificate counted, and
    /// a search asks no narrow rung.** A wall against a ball, marched as
    /// its door marches it: each branch's certificate records its tube
    /// and no narrow rung; the accounting banks that tube's boxes at the
    /// count recorded, and none where the count is off.
    #[test]
    fn the_accounting_banks_only_the_chain_its_certificate_counted() {
        use crate::ssi::SsiTube;
        let coarse = geom_core::Band::new(1e-6, 1e-5).expect("a band");
        let (a, b) = wall_and_ball((0.1, 0.0, 0.2), 0.7);
        let section = match super::pair_section(&a, &b, None, None::<geom_core::NoLane>, coarse) {
            Ok(super::SectionRead::Built(s)) => s,
            other => panic!("the pair's section: {other:?}"),
        };
        let super::PairPose::CylinderSphere(pose) = section.pose() else {
            panic!("a cylinder × sphere pose");
        };
        let pair = pose.operands();
        let branches =
            crate::ssi::march_cylinder_sphere(pose, &section.seeds(), coarse).expect("the march");
        assert_eq!(branches.len(), 2, "two rings");
        for branch in branches {
            assert!(
                matches!(
                    branch.certificate().tube,
                    SsiTube::Spatial { narrow: None, .. }
                ),
                "a search's certificate asks no narrow rung: {:?}",
                branch.certificate().tube
            );
            let banked = crate::ssi::branch_tubes(&branch, pair);
            assert!(
                !banked.is_empty() && banked.len() == branch.certificate().tube_boxes as usize,
                "the tube's boxes, at the count recorded"
            );
            let mut miscounted = branch;
            let mut limbs = *miscounted.certificate();
            limbs.tube_boxes += 1;
            miscounted.relimb(limbs);
            assert!(
                crate::ssi::branch_tubes(&miscounted, pair).is_empty(),
                "a chain that is not the one counted banks nothing"
            );
        }
    }

    /// **Close loops carry**: the wall of radius `1/2` against a sphere at
    /// `(0.1, 0, 0.2)` of radius `0.6 + δ`, its two rings `δ` from
    /// meeting at the far ruling, carry as counted, two loops, from
    /// `δ = 3e-2` down to `3e-4`. (The pair is always counted, and its
    /// march starts from the count's witnesses, so it has no marched
    /// reading.)
    #[test]
    fn close_rings_carry_counted() {
        use super::SsiLane;
        for delta in [3e-2, 1e-2, 3e-3, 1e-3, 3e-4] {
            let (wall, ball) = wall_and_ball((0.1, 0.0, 0.2), 0.6 + delta);
            let got = built(&wall, &ball)
                .carry(Some(SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("δ {delta:e}, counted: {e:?}"));
            assert_eq!(got.components().len(), 2, "δ {delta:e}, counted");
        }
    }

    /// **A count the march disagrees with is a desync**: the two loops of
    /// a sphere reaching past a wall's far ruling, listed as three. As
    /// counted, they carry; read as marched, the march of the counted
    /// section is listed as its two (the pair's march starts from the
    /// count's witnesses, so a section restated as marched states none).
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_count_the_march_disagrees_with_refuses() {
        use super::{CarryError, Components, SsiLane};
        let (wall, ball) = wall_and_ball((0.1, 0.0, 0.2), 0.7);
        let section = built(&wall, &ball);
        let lane = Some(SsiLane::marched());
        let listed = section.counted().unwrap().to_vec();
        assert_eq!(listed.len(), 2, "two loops");
        assert!(
            section.carry(lane, band()).is_ok(),
            "as counted, it carries"
        );
        let restated = |components| super::PairSection {
            components,
            ..section.clone()
        };
        let three = restated(Components::Counted(
            listed.iter().chain(&listed[..1]).cloned().collect(),
        ));
        assert!(
            matches!(three.carry(lane, band()), Err(CarryError::Desync(_))),
            "three listed, two marched"
        );
        let marched = restated(Components::Marched)
            .listed(|| march_over_the_ball(&section, band()), band())
            .unwrap();
        assert_eq!(marched.components().len(), 2, "marched, the march's two");
    }

    #[test]
    fn f64_is_wired_to_the_ssi_lane() {
        assert_eq!(
            holds_the_ssi_lane(),
            Ok(()),
            "`SsiLane::marched()` holds something other than its march"
        );
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]
mod whole_reading_rows {
    use super::{CarryError, CarryRefusal, SectionError, whole_reading_refused};
    use crate::{ConeTorusRefusal, SsiError, TorusPoseRefusal, WallImageStop};
    use geom_core::work::{Allowed, Cap, Counted};

    /// Two walls' boundary pass out of its `pieces`.
    fn face_pieces(pieces: usize) -> SsiError {
        SsiError::PairBoundaryUnresolved {
            pieces,
            cause: crate::ssi::PairBoundaryCause::Budget,
        }
    }

    /// **A cap that ran out under a section's reading or its march is that
    /// cap**, by its token, and neither the reading's incapacity nor a
    /// construction not written.
    #[test]
    fn a_cap_that_ran_out_under_a_section_stays_that_cap() {
        const CAP: Cap = Cap::new(
            &Counted {
                name: "a_rows_rounds",
                unit: "rounds",
            },
            4,
        );
        let out = Allowed::fixed(CAP).ran_out(4);
        for e in [
            SsiError::WallImage(WallImageStop::Spent(out)),
            SsiError::SectionSpent(out),
        ] {
            assert!(
                matches!(whole_reading_refused(e.clone()), SectionError::Spent(got) if got == out),
                "{e:?}"
            );
            for held in [CarryRefusal::March(e.clone()), CarryRefusal::SideRow(e)] {
                assert_eq!(CarryError::Refused(held).ran_out(), Some(out));
            }
        }
        // A pose's sweep out of its cells is the section's cap and the
        // march's.
        let (torus, cone) = (TorusPoseRefusal::Spent(out), ConeTorusRefusal::Spent(out));
        for said in [torus.clone().into(), cone.clone().into()] {
            assert!(
                matches!(&said, SectionError::Spent(got) if *got == out),
                "{said:?}"
            );
        }
        for said in [
            SsiError::of_torus_pose(crate::ssi::TorusPair::TorusTorus, torus),
            SsiError::of_cone_torus_pose(cone),
        ] {
            assert_eq!(said.ran_out(), Some(out), "{said:?}");
        }
        // The search's counts are the kernel's to a reader of a section.
        for (e, name) in [
            (SsiError::CellBudget { budget: 7 }, "section_search_cells"),
            (face_pieces(7), "pair_boundary_pieces"),
        ] {
            let SectionError::Spent(got) = whole_reading_refused(e) else {
                panic!("{name} spent are a cap")
            };
            assert_eq!((got.cap().name(), got.allowed()), (name, 7));
        }
        let off = SsiError::WallImage(WallImageStop::AmbiguousBranch { t: 0.0, apart: 1.0 });
        assert_eq!(off.ran_out(), None);
        assert!(matches!(
            whole_reading_refused(off),
            SectionError::Unaccounted { .. }
        ));
    }

    /// **A carried section whose march ran out of the search's cells says
    /// that cap**, as the section itself does (`whole_reading_refused`),
    /// and ends on it: neither's reader names the domain.
    #[test]
    fn a_march_out_of_the_searchs_cells_is_a_spent_cap_to_its_carrier() {
        let cells = SsiError::CellBudget { budget: 7 };
        let carried = CarryError::Refused(CarryRefusal::March(cells)).ran_out();
        assert_eq!(carried.map(|out| out.allowed()), Some(7));
        for held in [
            CarryRefusal::March(SsiError::CellBudget { budget: 7 }),
            CarryRefusal::SideRow(SsiError::CellBudget { budget: 7 }),
            CarryRefusal::March(face_pieces(7)),
        ] {
            let text = held.render(crate::recourse::Reading::Build);
            assert!(
                text.contains("the kernel's bound of 7 ")
                    && text.ends_with(geom_core::KERNEL_LIMIT_RECOURSE),
                "{text}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]
mod end_at_rows {
    use geom::{Curve3, Line};
    use geom_core::{Point3, Vec3};

    use super::{
        ArcPlace, CarriedComponent, ComponentEnds, ComponentShape, NodeEnd, NodeEnds, NodeLine,
        PairSide, RaySense, SectionNode, SiteRefusal, SpanEnd,
    };
    use geom_core::{Band, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The node at the origin whose lines are `x` and `y`, its normal `z`:
    /// its rays in their turn `+x`, `+y`, `−x`, `−y`.
    fn node() -> SectionNode<f64> {
        SectionNode {
            point: Point3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            lines: [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)],
            sides: super::NodeSides::Alternate(PairSide::First),
        }
    }

    /// An arc over `[0, 1]` with both ends at node 0: it starts along
    /// `+lines[0]` and ends along `+lines[1]`.
    fn loop_at_node() -> CarriedComponent<f64> {
        let ends = NodeEnds {
            start: Some(NodeEnd {
                node: 0,
                line: NodeLine::First,
                sense: RaySense::Along,
            }),
            end: Some(NodeEnd {
                node: 0,
                line: NodeLine::Second,
                sense: RaySense::Along,
            }),
        };
        CarriedComponent {
            line: None,
            carrier: crate::StatedCurve::new(Curve3::Line(Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
            })),
            span: (0.0, 1.0),
            shape: ComponentShape::Open {
                ends: ComponentEnds {
                    nodes: ends,
                    ..ComponentEnds::default()
                },
            },
            certificate: None,
            winds: [false, false],
            pad: 0.0,
            reach: 0.0,
            witness: Point3::new(0.5, 0.0, 0.0),
            boxes: Vec::new(),
            runs: Vec::new(),
        }
    }

    /// **An arc with both ends at one node is read by the end its germ
    /// names** (D2): the ray `(First, Along)` reads the start, `(Second,
    /// Along)` the end, no ray or another ray neither; an arc with one end
    /// there is read at it with no ray named or its own, and refused on
    /// another. Red against the start read whatever the ray, and against
    /// a single end read whatever the ray.
    #[test]
    fn an_arc_with_both_ends_at_one_node_is_read_by_its_ray() {
        let c = loop_at_node();
        assert!(matches!(
            c.end_at(0, Some((NodeLine::First, RaySense::Along))),
            Ok(ArcPlace::AtEnd {
                end: SpanEnd::Start,
                ..
            })
        ));
        assert!(matches!(
            c.end_at(0, Some((NodeLine::Second, RaySense::Along))),
            Ok(ArcPlace::AtEnd {
                end: SpanEnd::End,
                ..
            })
        ));
        for ray in [None, Some((NodeLine::First, RaySense::Against))] {
            assert!(
                matches!(c.end_at(0, ray), Err(SiteRefusal::Desync(_))),
                "{ray:?}"
            );
        }
        assert!(matches!(c.end_at(1, None), Err(SiteRefusal::Desync(_))));
        // The arc's end alone at the node, and its start alone.
        let mut one = loop_at_node();
        if let ComponentShape::Open { ends } = &mut one.shape {
            ends.nodes.start = None;
        }
        let mut first = loop_at_node();
        if let ComponentShape::Open { ends } = &mut first.shape {
            ends.nodes.end = None;
        }
        for ray in [None, Some((NodeLine::First, RaySense::Along))] {
            assert!(
                matches!(
                    first.end_at(0, ray),
                    Ok(ArcPlace::AtEnd {
                        end: SpanEnd::Start,
                        ..
                    })
                ),
                "{ray:?}"
            );
        }
        assert!(matches!(
            first.end_at(0, Some((NodeLine::First, RaySense::Against))),
            Err(SiteRefusal::Desync(_))
        ));
        for ray in [None, Some((NodeLine::Second, RaySense::Along))] {
            assert!(
                matches!(
                    one.end_at(0, ray),
                    Ok(ArcPlace::AtEnd {
                        end: SpanEnd::End,
                        ..
                    })
                ),
                "{ray:?}"
            );
        }
        for ray in [
            Some((NodeLine::Second, RaySense::Against)),
            Some((NodeLine::First, RaySense::Along)),
        ] {
            assert!(
                matches!(one.end_at(0, ray), Err(SiteRefusal::Desync(_))),
                "{ray:?}"
            );
        }
    }

    /// **A site at a node is read as the end the reader's ray names**
    /// ([`CarriedComponent::place_leaving`]): the ray is asked of the node
    /// the site stands at, by its index and itself, and `end_at` reads
    /// the end it names; its refusal is the placing's; a site at no node
    /// never asks it. Red against a `place_leaving` that hands `end_at`
    /// no ray (the arc with both ends there then refuses), against one
    /// that asks with another node, and against one that drops the
    /// ray's refusal.
    #[test]
    fn a_site_at_a_node_is_placed_by_the_ray_its_reader_names() {
        let c = loop_at_node();
        let nodes = [node()];
        let at = Point3::new(0.0, 0.0, 0.0);
        let asked = |want: (NodeLine, RaySense)| {
            move |n: usize, node: &SectionNode<f64>| {
                assert_eq!(n, 0, "the ray is asked of the node the site stands at");
                assert!(
                    node.point.x == 0.0 && node.point.y == 0.0,
                    "and of that node"
                );
                Ok(Some(want))
            }
        };
        assert!(matches!(
            c.place_leaving(
                &nodes,
                at,
                asked((NodeLine::First, RaySense::Along)),
                band()
            ),
            Ok(ArcPlace::AtEnd {
                end: SpanEnd::Start,
                ..
            })
        ));
        assert!(matches!(
            c.place_leaving(
                &nodes,
                at,
                asked((NodeLine::Second, RaySense::Along)),
                band()
            ),
            Ok(ArcPlace::AtEnd {
                end: SpanEnd::End,
                ..
            })
        ));
        assert!(matches!(
            c.place_leaving(
                &nodes,
                at,
                |_, _| Err(SiteRefusal::Desync("the reader's own refusal")),
                band()
            ),
            Err(SiteRefusal::Desync("the reader's own refusal"))
        ));
        // `place` names no ray: the arc with both ends at the node refuses.
        assert!(matches!(
            c.place(&nodes, at, band()),
            Err(SiteRefusal::Desync(_))
        ));
        // A site off the node never asks.
        let off = c.place_leaving(
            &nodes,
            Point3::new(0.5, 0.0, 0.0),
            |_, _| panic!("a site at no node asks no ray"),
            band(),
        );
        assert!(!matches!(off, Ok(ArcPlace::AtEnd { .. })), "{off:?}");
    }

    /// **The ray a direction runs along, decided**
    /// ([`SectionNode::ray_running`]): the ray whose sine with it is
    /// decided Zero and whose dot is Positive, `None` where none runs
    /// along it; a sine in band escalates, and two rays along it are a
    /// desync. Red against a reading that drops the sense (`−x` would name
    /// `+x`'s ray), against the nearest ray in place of a decided one (the
    /// bisector would name one), and against a sine read past its band.
    #[test]
    fn a_direction_names_the_ray_it_runs_along_decided() {
        let n = node();
        let lever = geom_core::test_support::fixture_lever(1.0);
        let reads = |d: Vec3<f64>| n.ray_running(d, lever, band());
        for (i, d) in [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(reads(d).unwrap(), Some(i), "ray {i}");
        }
        // The offsets are read off the run's band, so the row holds at
        // every ε: far inside its zero, and between its zero and its
        // escalation.
        let (zero, escalate) = (
            band().zero_width().at::<f64>(),
            band().escalate_width().at::<f64>(),
        );
        // Off a ray by far less than the band at the lever: that ray.
        assert_eq!(reads(Vec3::new(1.0, 1e-3 * zero, 0.0)).unwrap(), Some(0));
        // Between the rays: none.
        assert_eq!(reads(Vec3::new(1.0, 1.0, 0.0).normalize()).unwrap(), None);
        // Off a ray by a sine in the band's sliver: escalated.
        assert!(matches!(
            reads(Vec3::new(1.0, (zero * escalate).sqrt(), 0.0)),
            Err(SiteRefusal::Escalated(_))
        ));
        // Two lines one: two rays along `+x`.
        let mut one = node();
        one.lines[1] = one.lines[0];
        assert!(matches!(
            one.ray_running(Vec3::new(1.0, 0.0, 0.0), lever, band()),
            Err(SiteRefusal::Desync(_))
        ));
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]
mod ended_by_rows {
    //! **Which marched branch a listed component's cut ends end**
    //! (`PairSection::ended_by`), on hand-built branches whose tubes
    //! overlap at their ends as a grazing crossing's do: a straight arc
    //! `A` along `x` over `[0, 1]`, its tube's end pieces `0.06` wide
    //! about its ends and its middle pieces `0.01`, and arcs a hair beside
    //! it, each read within its pad of about `0.05` (told apart by the
    //! thousandth, so a refusal's pads name which arcs it read).

    use geom::{Curve3, Line};
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{
        CarriedComponent, CarryError, CarryRefusal, ComponentEnds, ComponentShape, PairSection,
        TubeRun,
    };

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn p(x: f64, y: f64) -> Point3<f64> {
        Point3::new(x, y, 0.0)
    }

    /// The piece `[lo, hi]` of the line from `origin` along the unit
    /// `dir`, its box `half` wide about the segment.
    fn piece(origin: Point3<f64>, dir: Vec3<f64>, (lo, hi): (f64, f64), half: f64) -> TubeRun {
        let (a, b) = (origin + dir * lo, origin + dir * hi);
        TubeRun {
            lo: [a.x.min(b.x) - half, a.y.min(b.y) - half, -half],
            hi: [a.x.max(b.x) + half, a.y.max(b.y) + half, half],
            run: (lo, hi),
        }
    }

    /// An open arc on the line from `origin` along the unit `dir` over
    /// `[0, len]`: its tube's end pieces a tenth of it long and `0.06`
    /// wide, the rest `0.01`, read within a pad of `0.05`.
    fn arc(origin: Point3<f64>, dir: Vec3<f64>, len: f64) -> CarriedComponent<f64> {
        let end = len / 10.0;
        CarriedComponent {
            line: None,
            carrier: crate::StatedCurve::new(Curve3::Line(Line {
                origin,
                dir: geom::stated_direction(dir),
            })),
            span: (0.0, len),
            shape: ComponentShape::Open {
                ends: ComponentEnds {
                    cut: true,
                    ..ComponentEnds::default()
                },
            },
            certificate: None,
            winds: [false, false],
            pad: 0.05,
            reach: 0.0,
            witness: origin + dir * (len / 2.0),
            boxes: Vec::new(),
            runs: vec![
                piece(origin, dir, (0.0, end), 0.06),
                piece(origin, dir, (end, len - end), 0.01),
                piece(origin, dir, (len - end, len), 0.06),
            ],
        }
    }

    /// `A`, and beside it `B`, `0.03` off along `−x`: each end of `A`
    /// lies within `B`'s pad and in its end pieces, and `A`'s middle in
    /// none of `B`'s pieces. Their pads are `0.051` and `0.052`.
    fn alongside() -> Vec<CarriedComponent<f64>> {
        let mut two = vec![
            arc(p(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 1.0),
            arc(p(1.0, 0.03), Vec3::new(-1.0, 0.0, 0.0), 1.0),
        ];
        two[0].pad = 0.051;
        two[1].pad = 0.052;
        two
    }

    /// `A`, `B` and `C` `0.03` below `A`, its pad `0.053`.
    fn three_alongside() -> Vec<CarriedComponent<f64>> {
        let mut three = alongside();
        three.push(arc(p(1.0, -0.03), Vec3::new(-1.0, 0.0, 0.0), 1.0));
        three[2].pad = 0.053;
        three
    }

    /// The refusal's cut ends and pads, or the reading whole.
    fn refused(got: Result<usize, CarryError>) -> [f64; 2] {
        match got {
            Err(CarryError::Refused(CarryRefusal::CutEndsOnTwoArcs { ends, pads })) => {
                assert_eq!(ends, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
                pads
            }
            other => panic!("{other:?}"),
        }
    }

    fn ended_by(
        branches: &[CarriedComponent<f64>],
        witness: Option<Point3<f64>>,
    ) -> Result<usize, CarryError> {
        PairSection::<f64>::ended_by(branches, [p(0.0, 0.0), p(1.0, 0.0)], witness, band())
    }

    /// **Both cut ends on two branches are read on the one that holds the
    /// witness too**, and refused by name where none or two hold it. `A`'s
    /// cut ends lie on both `A` and `B`; its middle `(0.5, 0)` on `A` alone,
    /// so the component is `A`'s, whichever order the march found them in.
    /// With no witness, or a witness by an end, on both, the carry refuses
    /// naming both cut ends (`CutEndsOnTwoArcs`), never a desync; a witness
    /// on neither is a desync. Red against a carry that reads a tie by the
    /// first branch holding it, refuses every tie, or desyncs on one.
    #[test]
    fn a_tie_at_both_cut_ends_is_read_by_the_witness() {
        let branches = alongside();
        assert_eq!(ended_by(&branches, Some(p(0.5, 0.0))).unwrap(), 0);
        let swapped: Vec<_> = branches.iter().rev().cloned().collect();
        assert_eq!(ended_by(&swapped, Some(p(0.5, 0.0))).unwrap(), 1);
        // `B`'s own middle: the component is `B`'s, whose ends stand
        // `0.03` from the cut ends, within its pad.
        assert_eq!(ended_by(&branches, Some(p(0.5, 0.03))).unwrap(), 1);
        for witness in [None, Some(p(0.04, 0.015))] {
            assert_eq!(refused(ended_by(&branches, witness)), [0.051, 0.052]);
            assert_eq!(refused(ended_by(&swapped, witness)), [0.052, 0.051]);
        }
        assert!(matches!(
            ended_by(&branches, Some(p(0.5, 0.3))),
            Err(CarryError::Desync(_))
        ));
        // Three arcs, every cut end on all three: the witness keeps those
        // it lies on, and a refusal names the arcs it kept, not the first
        // two the cut ends lie on.
        let three = three_alongside();
        assert_eq!(ended_by(&three, Some(p(0.5, 0.0))).unwrap(), 0);
        assert_eq!(ended_by(&three, Some(p(0.5, 0.03))).unwrap(), 1);
        assert_eq!(ended_by(&three, Some(p(0.5, -0.03))).unwrap(), 2);
        assert_eq!(refused(ended_by(&three, None)), [0.051, 0.052]);
        assert_eq!(
            refused(ended_by(&three, Some(p(0.04, 0.0)))),
            [0.051, 0.052]
        );
        // By an end, `0.035` below `A`: within `A`'s and `C`'s pads, not
        // `B`'s (`0.065` off).
        assert_eq!(
            refused(ended_by(&three, Some(p(0.04, -0.035)))),
            [0.051, 0.053]
        );
        let reversed: Vec<_> = three.iter().rev().cloned().collect();
        assert_eq!(
            refused(ended_by(&reversed, Some(p(0.04, -0.035)))),
            [0.053, 0.051]
        );
    }

    /// **A cut end on two branches is read on the one its other cut end
    /// lies on**, with no witness asked: `B` leaves `A`'s end at `(1, 0)`
    /// along `y`, so that end lies on both and `(0, 0)` on `A` alone. Red
    /// against a carry that reads each cut end apart and desyncs or
    /// refuses on the first, or reads it by the first branch holding it.
    #[test]
    fn a_tie_at_one_cut_end_is_read_by_the_other() {
        let branches = vec![
            arc(p(1.0, 0.03), Vec3::new(0.0, 1.0, 0.0), 1.0),
            arc(p(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 1.0),
        ];
        assert!(branches[0].holds(p(1.0, 0.0), band()).unwrap());
        assert!(!branches[0].holds(p(0.0, 0.0), band()).unwrap());
        assert_eq!(ended_by(&branches, None).unwrap(), 1);
        assert_eq!(
            PairSection::<f64>::ended_by(&branches, [p(1.0, 0.0), p(0.0, 0.0)], None, band())
                .unwrap(),
            1
        );
    }

    /// **A cut component's witness is read on its branch, one candidate
    /// or more**: `A` alone holds both cut ends (`B` leaves `A`'s end at
    /// `(1, 0)` along `y`), and a witness on `A` reads `A`; a witness off
    /// every branch, or on `B` alone, is a desync, as a listed witness on
    /// no branch of its own is. Red against a carry that reads the witness
    /// only where two branches hold both cut ends.
    #[test]
    fn a_cut_components_witness_off_its_branch_desyncs() {
        let branches = vec![
            arc(p(1.0, 0.03), Vec3::new(0.0, 1.0, 0.0), 1.0),
            arc(p(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 1.0),
        ];
        assert_eq!(ended_by(&branches, Some(p(0.5, 0.0))).unwrap(), 1);
        for off in [p(0.5, 0.3), p(1.0, 0.53)] {
            assert!(!branches[1].holds(off, band()).unwrap(), "{off:?}");
            assert!(
                matches!(ended_by(&branches, Some(off)), Err(CarryError::Desync(_))),
                "{off:?}"
            );
        }
        assert!(branches[0].holds(p(1.0, 0.53), band()).unwrap());
    }

    /// **Cut ends on no one branch, or not at its ends, desync**: a cut
    /// end on no branch; two cut ends each on a branch of its own; and two
    /// on one branch at one of its ends.
    #[test]
    fn cut_ends_no_one_branch_ends_desync() {
        let a = vec![arc(p(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 1.0)];
        let read = |branches: &[CarriedComponent<f64>], ends| {
            PairSection::<f64>::ended_by(branches, ends, None, band())
        };
        assert!(matches!(
            read(&a, [p(0.0, 0.0), p(2.0, 0.0)]),
            Err(CarryError::Desync(_))
        ));
        let apart = vec![
            arc(p(0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 1.0),
            arc(p(0.0, 1.0), Vec3::new(1.0, 0.0, 0.0), 1.0),
        ];
        assert!(matches!(
            read(&apart, [p(0.0, 0.0), p(1.0, 1.0)]),
            Err(CarryError::Desync(_))
        ));
        assert!(matches!(
            read(&a, [p(1.0, 0.0), p(0.99, 0.0)]),
            Err(CarryError::Desync(_))
        ));
    }
}

/// A component listed with a refused arc.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod arc_refused_rows {
    use super::*;
    use crate::{ConicArcError, OpenConic};
    use geom_core::{Point3, Tol, Vec3};

    /// **An arc that does not mint refuses the carry with its own cause**:
    /// a hyperbola's first branch listed with its arc refused, beside one
    /// that minted. A reading in band escalates. Red where the carry answers
    /// that the kernel mints no such carrier ([`NoCarrier`]).
    #[test]
    fn a_refused_arc_refuses_the_carry_with_its_cause() {
        let band = Band::linear(Tol::witness()).unwrap();
        let axis = Vec3::unit_z();
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), axis, Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.3, 0.0, 0.0), Vec3::unit_x(), axis),
        };
        let region = ExtentBall::fixture(Point3::origin(), 3.0);
        let read = pair_section(&plane, &cone, Some(region), None::<geom_core::NoLane>, band);
        let Ok(SectionRead::Built(section)) = read else {
            panic!("the hyperbola lists")
        };
        let with = |source: ConicArcError| {
            let mut section = section.clone();
            let Components::Counted(listed) = &mut section.components else {
                panic!("a closed form counts")
            };
            assert_eq!(listed.len(), 2, "both branches");
            listed[0].carrier = ClassCarrier::ArcRefused {
                conic: OpenConic::Hyperbola,
                source,
            };
            section.carry(None::<geom_core::NoLane>, band)
        };
        assert!(matches!(
            with(ConicArcError::SpansUnsettled),
            Err(CarryError::Refused(CarryRefusal::OpenArc {
                conic: OpenConic::Hyperbola,
                source: ConicArcError::SpansUnsettled,
            }))
        ));
        let diag = geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(2.0 * band.zero()),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        assert!(matches!(
            with(ConicArcError::Escalated(diag)),
            Err(CarryError::Escalated(_))
        ));
    }
}
