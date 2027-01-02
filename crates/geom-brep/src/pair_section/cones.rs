//! **A cone against a cylinder of either kind, another cone or a sphere on the
//! section value** (C5): the pose decided once on closed-form margins
//! over the operation's region (a sphere's pair over the sphere's own
//! ball, which holds its whole section), and the section's components
//! the ruling sweep along the cone's rulings counts and cuts by that
//! region, save a coaxial cylinder's or cone's circles, which the closed
//! form lists whole, save one the region is decided clear of along the
//! cone's axis or whose ball lies outside the region.
//!
//! The pose reads, in order: each operand's convention (a cone's
//! half-angle strictly inside a right angle, a cylinder's radius
//! positive); for two cones, whether their apexes are one point (their
//! section is their shared rulings, which the value does not build: read
//! where it was read before) and whether their axes are parallel with one
//! aperture (one plane's conic, read elsewhere and listed through its
//! door, [`super::door_value`]), or parallel with two and one axis (the
//! coaxial circles, two crossings in closed form, [`coaxial_cone_circles`],
//! each radius decided off the band of a point; a pose whose coaxial
//! reading is in band, or whose region lists no circle, swept as any
//! parallel pose of two apertures); for a cylinder, whether it
//! shares the cone's axis (the coaxial circles,
//! [`crate::cone_cylinder_section`]'s, read over the region from the
//! apex and listed in closed form, [`ClassCarrier::Closed`]), then
//! whether a generator runs along its axis (refused,
//! [`SectionError::Pinched`]: the clearance has no divisor there); for a
//! sphere, its radius positive
//! and whether its centre lies on the cone's axis (the coaxial circles,
//! [`crate::cone_sphere_section`]'s, read elsewhere and listed through
//! the door);
//! then the **apex margin**, the partner's residual at the ruled cone's
//! apex in metres.
//!
//! A sphere's tangencies are decided in closed form past a clear apex:
//! the sphere's centre `c` stands `(ρ, h)` from the apex across and along
//! the axis, and its distance from the double cone is critical only at
//! its feet on the two whole lines of the cone in its meridian plane,
//! `g± = ρ cos α ∓ h sin α` from it (each line lies on the double cone,
//! so each foot is on the surface). So `|g±| − R` (`ConeDecision::SphereTangency`)
//! decides each tangency. These with the apex margin are every critical
//! value of the sweep's clearance `R − δ(φ)` (`δ` the ruling's distance
//! from `c`, critical on the two meridian rulings and where the foot of
//! `c` is the apex), so the sweep past them decides no double root of its
//! own, and the least of them is the sphere's distance from the double
//! cone. A `Zero` line is a touch at its foot, the section's whole, only
//! where every other critical value is decided positive (the other line
//! farther than `R`, the apex outside): one point, or two where both lines
//! are `Zero`. A `Zero` line beside a crossing (the other line nearer, or
//! the apex inside) is a touch beside other components or a node, a shape
//! the pose does not prove, and refuses ([`SectionError::Pinched`]).
//!
//! - Off the partner, the ruling sweep reads both sheets ([`ruling::sweep`]),
//!   a double root of its discriminant decided a tangency on the rulings'
//!   clearance ceiling, which stands among the verdicts only where the
//!   region is not decided clear of it (`where_reached`): an
//!   isolated touch's point listed there, a crossing's node where the
//!   arcs that reach it are.
//! - On it (`Zero`, a coincidence of the apex with the partner), the
//!   cone's own quadratic form read on the partner's tangent plane there
//!   decides the apex: indefinite, a **node** whose lines are the two
//!   rulings in that plane; definite, a **touch**, an isolated point of
//!   the section; degenerate, refused. A `Zero` here is never read as a
//!   tangency. The sweep divides the apex root out ([`ruling::sweep_divided`]).
//!
//! Of two cones, the one ruled is the one whose apex lies on the other,
//! if either does: the other apex must stand off the ruled cone, or its
//! ruling meets the partner doubly there. Both apexes on the other cone
//! refuse.
//!
//! A loop the region holds whole claims its winding about both carriers:
//! about the ruled cone where it is one sheet over the whole turn, and
//! about the partner's axis as the sweep reads it, walking the loop's own
//! cells ([`ruling::sweep_about`]). A coaxial cylinder's or cone's circle
//! claims both, whether or not the region holds it whole.
//!
//! Every component is the general rung's ([`ClassCarrier::General`]),
//! marched from its witness by [`PairSection::carry`]
//! (`ssi::march_cone_ruled`), save the points a tangency or a touch
//! lists and a coaxial cylinder's or cone's circles. A crossing tangency is a node
//! (C5), its arcs ending at it, one node-joined set; the apex on the
//! partner is another. The ℝ³ march ends an arc at each node
//! (C2's node end, `ssi::march::NodeExit`): at the apex's, the apex's
//! closed form its box; at a crossing's, a cube about the zero of the
//! pair's tangency system that the Krawczyk operator proves alone
//! there (`ssi::crossing`), which the certificate reads again about the
//! carrier's end; and the carry names each end's ray.

use geom::Surface;
use geom_core::k_stats::{decide_across_reported, decide_reported};
use geom_core::scalar_map::MapScalar as _;
use geom_core::{Band, Decide, Decided, Margin, MarginDiag, Point3, Real, Sign, Vec3};

use super::cylinders::RegionPlacement;
use super::ruling::{self, End, Form, FormKind, RuledCone, RulingRead, Swept};
use super::{
    ClassCarrier, Coincident, ComponentEnds, ComponentShape, Components, NoCarrier, NodeEnd,
    NodeEnds, NodeLine, PairPose, PairSection, PairSide, RaySense, SectionComponent,
    SectionDecision, SectionNode, ZeroVerdict, node_joined,
};
use crate::aperture::decided_open;
use crate::intersect::SectionError;
use crate::{ExtentBall, SectionDomain};

geom_core::decisions! {
    /// **The questions a cone pair's pose decides.**
    pub enum ConeDecision {
        /// A cone's `sin α` levered across the region, definitely
        /// positive.
        ApertureSin,
        /// Its `cos α`, likewise.
        ApertureCos,
        /// `|d·â| − cos α` levered across the region, a generator
        /// along the cylinder's axis at `Zero`.
        GeneratorAlongAxis,
        /// The least angle between a cone's rulings and its partner's,
        /// levered across the region: positive, their section is bounded.
        RulingsApart,
        /// Two cones' apexes' distance.
        ApexesApart,
        /// Two cones' `‖â₁ × â₂‖` levered across the region.
        AxesParallel,
        /// Parallel axes, `cos²α₁ − cos²α₂` levered.
        ApertureEquality,
        /// The partner's residual at the ruled cone's apex, in
        /// metres.
        ApexOnPartner,
        /// The ruled cone's residual at the partner cone's apex.
        PartnerApexOnCone,
        /// The determinant of the cone's form on the partner's
        /// tangent plane at the apex, levered.
        ApexForm,
        /// The sphere's centre's distance from the cone's axis,
        /// the coaxial pose at `Zero`.
        SphereOnAxis,
        /// `|g±| − R`, the sphere's centre's distance from each
        /// of the cone's two lines in its meridian plane, less
        /// the radius.
        SphereTangency,
        /// `ρ cos α − |h| sin α`, the sphere's centre's elevation
        /// off the double cone, positive between the nappes.
        SphereBetweenNappes,
        /// Two cones of one aperture on parallel axes, the first
        /// apex's stand-off from their common plane, read across the
        /// plane's rounding: `Zero` puts both apexes on it, the cones
        /// sharing the ruling through both ([`parallel_plane`]).
        ParallelApexGap,
        /// [`ConeDecision::ParallelApexGap`]'s reading across the
        /// swing, from below.
        ParallelApexGapFloor,
        /// The common plane's conic-type discriminant on the first
        /// cone, `sin α·‖â×n̂‖ − cos α·|â·n̂|`, levered across the region
        /// and read across the plane's rounding: negative, an ellipse
        /// ([`parallel_plane`]).
        ParallelConicType,
        /// [`ConeDecision::ParallelConicType`]'s reading across the
        /// swing, from below.
        ParallelConicTypeFloor,
        /// Two cones of two apertures on parallel axes, the second
        /// apex's distance from the first cone's axis, read across what
        /// the axes' tilt moves the second cone over the circles listed:
        /// `Zero` is the coaxial pose, whose circles are closed form
        /// ([`coaxial_cone_circles`]); off it, or in band, the sweep's.
        ConesCoaxial,
        /// [`ConeDecision::ConesCoaxial`]'s reading across the swing,
        /// from below.
        ConesCoaxialFloor,
        /// A coaxial cone pair's circle's radius, `m₁·|h|`: `Zero` is a
        /// circle shrunk into the band of a point on the axis, refused
        /// ([`SectionError::Pinched`]).
        CoaxialCircleRadius,
    }
}

impl ConeDecision {
    /// The floor row of a decision read across its rounding
    /// (`decide_across_reported`), which decides its definite side.
    #[must_use]
    pub const fn floor(self) -> Self {
        match self {
            Self::ParallelApexGap => Self::ParallelApexGapFloor,
            Self::ParallelConicType => Self::ParallelConicTypeFloor,
            Self::ConesCoaxial => Self::ConesCoaxialFloor,
            other => other,
        }
    }
}

/// **How the ruled cone's apex stands to the partner**, decided.
#[derive(Clone, Copy, Debug)]
pub enum ConeStance<T: Real> {
    /// Off it: the rulings' two sheets.
    Sheets,
    /// On it, the cone's form indefinite on the partner's tangent plane
    /// there: a node at the apex.
    Node {
        /// The partner's unit normal at the apex, outward.
        normal: Vec3<T>,
        /// The two rulings in the tangent plane, unit, each along its
        /// generator's opening direction.
        rulings: [Vec3<T>; 2],
    },
    /// On it, the form definite there: the apex is an isolated point of
    /// the section.
    Touch {
        /// The partner's unit normal at the apex, outward.
        normal: Vec3<T>,
    },
}

/// **A cone pair's pose, decided once** over the region it was asked
/// across ([`Self::decide`]).
#[derive(Clone, Debug)]
pub struct ConeRuledPose<T: Real> {
    first: Surface<T>,
    second: Surface<T>,
    /// The ruled cone is the first operand.
    ruled_first: bool,
    ruled: RuledCone<T>,
    region: ExtentBall<T>,
    domain: SectionDomain<T>,
    apex: Decided,
    stance: ConeStance<T>,
    /// A sphere partner's closed-form tangency, where one is decided.
    tangent: Option<SphereTangency<T>>,
    /// A cylinder partner on the cone's axis, or a cone of another
    /// aperture on it: the circles the pair meets in, closed form
    /// ([`Self::coaxial_wall`], [`coaxial_cone_circles`]).
    coaxial_circles: Option<Vec<geom::Curve3<T>>>,
    /// Each whole loop whose winding about the partner did not settle,
    /// by the margin that failed ([`Self::unclaimed_windings`]).
    unclaimed: Vec<&'static str>,
}

/// **What a cone pair's pose answers**: the pose, or a pose whose
/// section the value does not build.
#[derive(Clone, Debug)]
pub enum ConeRead<T: Real> {
    /// The pose.
    Pose(ConeRuledPose<T>),
    /// A sphere on the cone's axis (its circles,
    /// [`super::ClosedDoor::ConeSphereCoaxial`]), two cones of one aperture
    /// on parallel axes (one plane's conic,
    /// [`super::ClosedDoor::ConeConeParallel`]), or two cones through one
    /// apex, which no reading classifies ([`CONES_UNCLASSIFIED`]).
    Elsewhere(super::ClosedDoor),
}

/// Why two cones through one apex are not classified.
pub const CONES_UNCLASSIFIED: &str = "two cones through one apex are classified by no reading \
                                      of the section value";

/// Why two cones of one aperture on parallel axes are read through their
/// door ([`super::ClosedDoor::ConeConeParallel`]) and restated by no closed
/// form.
pub const CONES_PARALLEL: &str = "two cones of one aperture on parallel axes meet in one \
                                  plane's conic, which the section value lists through the \
                                  pair's door, and no closed form restates an edge on it";

/// A cone's carrier read once: apex, unit axis, slope, `(sin α, cos α)`.
#[derive(Clone, Copy)]
struct Carrier<T: Real> {
    cone: geom::Cone<T>,
    apex: Point3<T>,
    axis: Vec3<T>,
    /// The axis as the frame holds it, a witness.
    axis_unit: geom_core::UnitVec3<T>,
    /// The cone's own seam, square to its axis by its frame.
    seam: Vec3<T>,
    /// The frame the cone is held on, a coaxial circle's
    /// ([`coaxial_cone_circles`]).
    frame: geom::Frame<T>,
    slope: geom::ConeSlope<T>,
    sc: (T, T),
}

/// [`read`] of a length `datum` across its rounding `swing`, the
/// decision's floor row deciding the side where its far row is clear.
fn read_across<T: Decide>(
    decision: ConeDecision,
    datum: T,
    swing: T,
    band: Band,
) -> Result<Decided, SectionError> {
    decide_across_reported([decision, decision.floor()], datum, swing, band)
        .map(|(sign, margin)| Decided {
            sign,
            margin,
            predicate: decision.erased(),
        })
        .map_err(SectionError::undecided)
}

/// `Ok` where the margin decides, the predicate named.
fn read<T: Decide>(
    decision: ConeDecision,
    margin: Margin<T>,
    band: Band,
) -> Result<Decided, SectionError> {
    decide_reported(decision, margin, band).map_err(SectionError::undecided)
}

/// **A cone's convention**, its half-angle strictly inside a right angle,
/// each clause levered across the region from its apex.
fn carrier<T: Decide>(
    s: &Surface<T>,
    region: ExtentBall<T>,
    band: Band,
) -> Result<Option<Carrier<T>>, SectionError> {
    let &Surface::Cone(cone) = s else {
        return Ok(None);
    };
    let slope = cone.slope();
    let apex = cone.apex();
    let sc = decided_open(
        [ConeDecision::ApertureSin, ConeDecision::ApertureCos],
        slope,
        region.lever_from(apex),
        band,
    )?;
    Ok(Some(Carrier {
        cone,
        apex,
        axis: cone.axis(),
        axis_unit: cone.axis_unit(),
        seam: cone.u_ref(),
        frame: cone.held_frame(),
        slope,
        sc,
    }))
}

/// **The ball about a cone's apex that holds its whole section with a
/// cylinder of either kind or another cone** ([`super::whole_section_ball`]):
/// `None` where a ruling of the one is not decided to stand off every ruling
/// of the other's direction, levered across `reach`.
///
/// With the lines of the axes at `β ≤ π/2` and the half-angles `α₁` and `α₂`,
/// `0` for a cylinder, the least angle between the two walls' rulings is
/// `β − α₁ − α₂` where the walls open apart, `|α₁ − α₂| − β` where the one
/// opens inside the other, and nothing where neither is positive. A point `t`
/// along a ruling from the apex stands `t·sin δ` or more off the line through
/// the apex along any ruling of the partner, and within the partner's reach
/// from there: its radius and its axis's distance from the apex for a
/// cylinder, the apexes' distance for a cone.
pub(super) fn whole_ball<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    reach: &crate::extent::Reach<T>,
    band: Band,
) -> Option<ExtentBall<T>> {
    let (cone, partner) = match (a, b) {
        (Surface::Cone(cone), partner) | (partner, Surface::Cone(cone)) => (cone, partner),
        _ => return None,
    };
    let half_angle = |c: &geom::Cone<T>| {
        let (sin, cos) = c.slope().sin_cos();
        // atan2: turn — a ruling's angle from the axis
        sin.atan2(cos)
    };
    let apex = cone.apex();
    let (axis, open, beside) = match partner {
        Surface::Cone(other) => (other.axis(), half_angle(other), other.apex().distance(apex)),
        Surface::Cylinder { frame, radius } => (
            frame.axis(),
            T::zero(),
            radius.get() + (apex - frame.origin()).cross(frame.axis()).norm(),
        ),
        Surface::EllipticCylinder { frame, section } => (
            frame.axis(),
            T::zero(),
            section.greatest() + (apex - frame.origin()).cross(frame.axis()).norm(),
        ),
        _ => return None,
    };
    let own = half_angle(cone);
    // An arc cosine near one loses half its digits, and a small angle with them.
    // atan2: turn — between the lines of the two axes
    let between = (cone.axis().cross(axis).norm()).atan2(cone.axis().dot(axis).abs());
    let apart = (between - own - open).max((own - open).abs() - between);
    let lever = reach.ball().lever_from(apex);
    let decided = read(
        ConeDecision::RulingsApart,
        Margin::levered(apart, lever),
        band,
    )
    .ok()?;
    if decided.sign != Sign::Positive {
        return None;
    }
    Some(ExtentBall::of_rulings_apart(apex, beside, apart.sin()))
}

/// **A place along an axis beside a point**: a choice, which nothing read from
/// it depends on, so over an enclosure it is one number.
fn beside_step<T: Decide>(x: T) -> T {
    x.middle().map_or(x, |m| T::from_place(m))
}

/// **How many times the circle's length an apex's may be and still be the
/// start** ([`Carrier::ruled_beside`]). The reading from the apex rounds as
/// that many times the circle's does at most, and the part of a section about
/// the apex is read to its own size.
const APEX_LEAN: f64 = 4.0;

impl<T: Decide> Carrier<T> {
    /// **The cone's circle beside `p`**, its centre and its signed radius: the
    /// one through the foot of `p` on the ruling nearest it, so that it is as
    /// near `p` as the cone comes at any half-angle. It is read from where the
    /// cone is held.
    fn circle_beside(&self, p: Point3<T>) -> (Point3<T>, T) {
        let held = self.cone.held_point();
        let (sin, cos) = self.sc;
        let w = p - held;
        let h = w.dot(self.axis);
        let out = (w - self.axis * h).norm();
        let radius = self.cone.radius_at(h);
        // The ruling on `p`'s own side of the axis: the opening nappe's where
        // the radius at `p`'s height is positive, and else the mirror's.
        let up = h + (out - radius) * (sin * cos);
        let down = h - (out + radius) * (sin * cos);
        let h = beside_step(radius.select_le_zero(down, up));
        (held + self.axis * h, self.cone.radius_at(h))
    }

    /// **The apex within the run's rounding reach of every place the section is
    /// listed over**: past it the circle beside the region stands no nearer its place
    /// than the apex's own rounding. It is asked of the distance of the farthest
    /// place, since a ball can be centred on the apex itself
    /// ([`whole_ball`]). It goes with the apex, once a cone is held at a circle
    /// of the piece it serves.
    ///
    /// # Errors
    ///
    /// [`SectionError::ApexPastReach`] where it is not shown within.
    fn within_reach(&self, domain: SectionDomain<T>, band: Band) -> Result<(), SectionError> {
        let farthest = (domain.center() - self.apex).norm() + domain.radius();
        crate::implicit::apex_within_reach(&self.cone, self.apex + self.axis * farthest, band)
            .map_err(|past| SectionError::ApexPastReach { reach: past.reach })
    }

    /// The cone as a partner's form, about its circle beside `p`.
    fn form_beside(&self, p: Point3<T>) -> Form<T> {
        let (centre, rho) = self.circle_beside(p);
        let axis = geom::Line {
            origin: centre,
            // The cone's frame axis, its witness.
            dir: self.axis_unit,
        };
        Form::cone(axis, rho, self.slope, self.apex)
    }

    /// The cone's rulings against `partner`, measured from `circle`, the
    /// ruling angle from the cone's own seam.
    fn ruled(
        &self,
        circle: (Point3<T>, T),
        partner: Form<T>,
        region: ExtentBall<T>,
    ) -> RuledCone<T> {
        RuledCone {
            apex: self.apex,
            axis: self.axis,
            n: self.seam,
            m: self.axis.cross(self.seam),
            sc: self.sc,
            circle,
            partner,
            lever: region.lever_from(self.apex),
        }
    }

    /// **The cone's rulings against `partner` from the better of two starts**:
    /// the apex and the circle beside the region. Every reading is formed of the
    /// start's [`RuledCone::size`], in its rounding and in its width over a cell,
    /// so the start is the one whose size is the lesser, leaning to the apex by
    /// [`APEX_LEAN`].
    ///
    /// A slender cone's apex is far from the region and from the partner, and
    /// the circle is the better. An apex beside the partner, or beside the
    /// partner's own apex, has a part of the section about it that is as small as
    /// their gap, and a circle off the apex reads that part only to its own
    /// length: that is what the lean is for. Either start gives one section, so
    /// the choice is a place's and not a verdict.
    fn ruled_beside(
        &self,
        partner: impl Fn(Point3<T>) -> Form<T>,
        region: ExtentBall<T>,
    ) -> RuledCone<T> {
        let from = |place: Point3<T>| self.ruled(self.circle_beside(place), partner(place), region);
        let c = region.center();
        let past = beside_step(from(self.apex).size() - T::from_f64(APEX_LEAN) * from(c).size());
        let pick = |apex: T, centre: T| past.select_le_zero(apex, centre);
        from(Point3::new(
            pick(self.apex.x, c.x),
            pick(self.apex.y, c.y),
            pick(self.apex.z, c.z),
        ))
    }

    /// **The cone's rulings against a partner**, `partner` giving its form
    /// about a point of its axis beside the one handed: measured from the better
    /// start ([`Self::ruled_beside`]), or, where the apex is decided on the
    /// partner and is divided out of every ruling, from the apex.
    fn against(
        &self,
        partner: impl Fn(Point3<T>) -> Form<T>,
        region: ExtentBall<T>,
        band: Band,
    ) -> Result<(RuledCone<T>, Decided), SectionError> {
        let ruled = self.ruled_beside(&partner, region);
        let apex = read(
            ConeDecision::ApexOnPartner,
            Margin::of(ruled.partner_residual(ruled.apex)),
            band,
        )?;
        Ok(if apex.sign == Sign::Zero {
            let at_apex = (self.apex, T::zero());
            (self.ruled(at_apex, partner(self.apex), region), apex)
        } else {
            (ruled, apex)
        })
    }
}

/// **The partner's unit normal at the ruled cone's apex, outward**: from
/// the cylinder's axis, or away from the partner cone's solid (the
/// gradient of `−q`, `q` the partner's form).
fn normal_at<T: Real>(ruled: &RuledCone<T>) -> Vec3<T> {
    let outward = ruled.partner.half_gradient(ruled.apex - ruled.partner.at);
    match ruled.partner.kind {
        FormKind::Sphere(_) | FormKind::Cylinder(_) | FormKind::Elliptic(_) => outward.normalize(),
        FormKind::Cone { .. } => (-outward).normalize(),
    }
}

/// **Which of two cones is ruled** ([`ConeRuledPose::against_cone`]):
/// whether it is the first, its rulings against the other, and its apex
/// margin.
type RuledSide<T> = (bool, RuledCone<T>, Decided);

/// **Two cones' ruled side** ([`ConeRuledPose::against_cone`]), and the
/// circles two apertures on one axis meet in ([`coaxial_cone_circles`]).
struct ConeSide<T: Real> {
    ruled: RuledSide<T>,
    circles: Option<Vec<geom::Curve3<T>>>,
}

/// **The plane two cones of one aperture on parallel axes meet in**
/// ([`super::ClosedDoor::ConeConeParallel`]), and where it stands.
#[derive(Clone, Copy, Debug)]
pub(super) struct ParallelPlane<T: Real> {
    /// The plane, through the midpoint of the two apexes.
    pub(super) site: crate::intersect::PlaneSite<T>,
    /// `ConeDecision::ParallelApexGap`, decided across the plane's rounding.
    pub(super) apex_gap: Decided,
    /// `ConeDecision::ParallelConicType`, decided across the plane's rounding.
    pub(super) conic: Decided,
}

/// **Two cones of one aperture on parallel axes, their common plane**
/// (the pose [`ConeRuledPose::decide`] read elsewhere). With
/// `Q(w) = cos²α|w|² − (â·w)²`, the difference of the two cones' forms
/// `Q(p − k₁) − Q(p − k₂)` is linear in `p`: it vanishes on the plane
/// `n·(p − m) = 0`, `n = cos²α·Δ − â(â·Δ)`, `Δ = k₁ − k₂`, `m` the
/// midpoint of the apexes, so the two cones meet in that plane's conic on
/// either (read on `a`, the first). `n` is never zero: `cos²α I − ââᵀ` is
/// invertible on the cone's convention and the pose has its apexes apart.
/// The apex stands `Q(Δ)/(2|n|)` off the plane.
///
/// The plane is computed, so its normal and its point carry rounding,
/// charged here as a swing: the apex's gap (`ConeDecision::ParallelApexGap`) and
/// the conic-type discriminant levered across the region
/// (`ConeDecision::ParallelConicType`) are each read across it, so the conic the
/// plane × cone reading then lists on `a` is the one the two cones share
/// wherever these rows decide. The aperture and the axes' parallelism are
/// the pose's own `Zero` decisions, already read.
///
/// # Errors
///
/// A cone's convention refused ([`carrier`]); a row in band.
pub(super) fn parallel_plane<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    region: ExtentBall<T>,
    band: Band,
) -> Result<ParallelPlane<T>, SectionError> {
    let (Some(one), Some(two)) = (carrier(a, region, band)?, carrier(b, region, band)?) else {
        return Err(SectionError::WrongLane {
            expected: "two cones of one aperture on parallel axes",
        });
    };
    let delta = one.apex - two.apex;
    let (axis, cos2) = (one.axis, one.slope.squares().1);
    let n = delta * cos2 - axis * axis.dot(delta);
    let (normal, length) = n.direction_and_length();
    let mid = two.apex + delta * T::from_f64(0.5);
    let site = crate::intersect::PlaneSite::new(
        mid,
        // `n / |n|`, a normalization.
        geom_core::UnitVec3::along(normal),
    );
    // The normal is computed from the apexes' coordinates, at most `scale`
    // in size, and its rounding over its length tilts the plane; the
    // midpoint carries its own. Twice each charge bounds the chain.
    let scale = (one.apex - Point3::origin()).norm() + (two.apex - Point3::origin()).norm();
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let offset = geom_core::rounding_charge(scale) * T::from_f64(2.0);
    let tilt = offset / length;
    let apex_gap = read_across(
        ConeDecision::ParallelApexGap,
        site.offset(one.apex),
        offset + tilt * delta.norm(),
        band,
    )?;
    let lever = region.lever_from(one.apex);
    let discr = one.sc.0 * axis.cross(normal).norm() - one.sc.1 * axis.dot(normal).abs();
    let conic = read_across(
        ConeDecision::ParallelConicType,
        Margin::levered(discr, lever).value(),
        Margin::levered(tilt * T::from_f64(2.0), lever).value(),
        band,
    )?;
    Ok(ParallelPlane {
        site,
        apex_gap,
        conic,
    })
}

impl<T: Decide> ConeRuledPose<T> {
    /// **Decides the pose of `a` and `b`** across `region` (module docs).
    /// `None` for a pair that is not a cone against a cylinder of either kind
    /// or a cone.
    ///
    /// # Errors
    ///
    /// [`SectionError::ConeAtTheBand`] for a cone at an end of its
    /// convention;
    /// [`SectionError::Pinched`] for a generator along the cylinder's
    /// axis, both cones' apexes on the other, a degenerate form at the
    /// apex, or a coaxial cone pair's circle shrunk into the band of a
    /// point (`ConeDecision::CoaxialCircleRadius`);
    /// [`SectionError::Escalated`] for a question in the band, that
    /// circle's radius among them. A coaxial cone pair in band is not
    /// refused: the sweep reads it ([`coaxial_cone_circles`]).
    pub fn decide(
        a: &Surface<T>,
        b: &Surface<T>,
        region: ExtentBall<T>,
        band: Band,
    ) -> Option<Result<ConeRead<T>, SectionError>> {
        Self::decide_over(a, b, region, region.into(), band)
    }

    /// [`Self::decide`], the section listed over `domain` and the pose
    /// levered across `region` all the same.
    ///
    /// # Errors
    ///
    /// As [`Self::decide`].
    pub(crate) fn decide_over(
        a: &Surface<T>,
        b: &Surface<T>,
        region: ExtentBall<T>,
        domain: SectionDomain<T>,
        band: Band,
    ) -> Option<Result<ConeRead<T>, SectionError>> {
        match (a, b) {
            (
                Surface::Cone(_),
                Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } | Surface::Cone(_),
            )
            | (Surface::Cylinder { .. } | Surface::EllipticCylinder { .. }, Surface::Cone(_)) => {}
            _ => return None,
        }
        Some(Self::decide_read(a, b, (region, domain), band))
    }

    /// **Decides the pose of a cone and a sphere**, `a` and `b` in either
    /// order (module docs), over the ball the sweep reads a sphere's
    /// section against (`CylinderSpherePose::sweep_ball`'s: every meeting
    /// lies on the sphere, the boundary of its own ball, where no leaf
    /// decides a side, so its ball is padded). `None` for any other pair.
    ///
    /// # Errors
    ///
    /// As [`Self::decide`].
    pub fn decide_sphere(
        a: &Surface<T>,
        b: &Surface<T>,
        band: Band,
    ) -> Option<Result<ConeRead<T>, SectionError>> {
        let (sphere, radius) = match (a, b) {
            (Surface::Cone(_), &Surface::Sphere { radius, .. }) => (b, radius),
            (&Surface::Sphere { radius, .. }, Surface::Cone(_)) => (a, radius),
            _ => return None,
        };
        let ball = super::sphere_sweep_ball(sphere, radius.get(), band);
        Some(Self::decide_read(a, b, (ball, ball.into()), band))
    }

    fn decide_read(
        a: &Surface<T>,
        b: &Surface<T>,
        (region, domain): (ExtentBall<T>, SectionDomain<T>),
        band: Band,
    ) -> Result<ConeRead<T>, SectionError> {
        let (one, two) = (carrier(a, region, band)?, carrier(b, region, band)?);
        let sphere_door = |cone| ConeRead::Elsewhere(super::ClosedDoor::ConeSphereCoaxial { cone });
        let mut tangent = None;
        let mut circles = None;
        let mut sphere = |cone, s: &Surface<T>| -> Result<_, SectionError> {
            match Self::against_sphere(cone, s, region, band)? {
                Some((ruled, apex, touch)) => {
                    tangent = touch;
                    Ok(Some((ruled, apex)))
                }
                None => Ok(None),
            }
        };
        let (ruled_first, (ruled, apex)) = match (one, two) {
            (Some(cone), None) if matches!(b, Surface::Sphere { .. }) => match sphere(cone, b)? {
                Some(read) => (true, read),
                None => return Ok(sphere_door(super::PairSide::First)),
            },
            (None, Some(cone)) if matches!(a, Surface::Sphere { .. }) => match sphere(cone, a)? {
                Some(read) => (false, read),
                None => return Ok(sphere_door(super::PairSide::Second)),
            },
            (Some(cone), None) => {
                circles = Self::coaxial_wall(a, b, region, band)?;
                (true, Self::against_wall(cone, b, region, band)?)
            }
            (None, Some(cone)) => {
                circles = Self::coaxial_wall(b, a, region, band)?;
                (false, Self::against_wall(cone, a, region, band)?)
            }
            (Some(one), Some(two)) => match Self::against_cone(one, two, region, band)? {
                Ok(ConeSide {
                    ruled: (first, ruled, apex),
                    circles: coaxial,
                }) => {
                    circles = coaxial;
                    (first, (ruled, apex))
                }
                Err(door) => return Ok(ConeRead::Elsewhere(door)),
            },
            (None, None) => unreachable!("`decide` admits only pairs with a cone"),
        };
        // The circles a closed form lists are read from no apex's rounding.
        if circles.is_none() {
            for cone in [one, two].iter().flatten() {
                cone.within_reach(domain, band)?;
            }
        }
        let stance = match apex.sign {
            Sign::Positive | Sign::Negative => ConeStance::Sheets,
            Sign::Zero => Self::apex_stance(&ruled, region, band)?,
        };
        Ok(ConeRead::Pose(Self {
            first: a.clone(),
            second: b.clone(),
            ruled_first,
            ruled,
            region,
            domain,
            apex,
            stance,
            tangent,
            coaxial_circles: circles,
            unclaimed: Vec::new(),
        }))
    }

    /// **A cylinder on the cone's axis**: where the closed form
    /// ([`crate::cone_cylinder_section`]) decides it coaxial, its two
    /// circles less each the region is decided clear of; `None` where it
    /// routes the pose to the sweep. In band, its rows escalate.
    ///
    /// A circle left out claims the region holds no point of the section
    /// on that nappe. With the axes up to the band's zero `ε` apart the
    /// section stands up to `ε·cot α` along the axis from the circle, so
    /// the region is decided clear of that whole span.
    ///
    /// A circle listed is listed whole; one whose ball lies outside the
    /// region is not listed. The circle on the far nappe of a slender cone
    /// stands twice the apex's distance off, so leaving it out here is what
    /// keeps a piece at one nappe from holding an edge at the other.
    fn coaxial_wall(
        cone: &Surface<T>,
        wall: &Surface<T>,
        region: ExtentBall<T>,
        band: Band,
    ) -> Result<Option<Vec<geom::Curve3<T>>>, SectionError> {
        // An elliptic wall shares no circle with a cone on its axis, whose
        // rulings the sweep reads as any other's.
        if matches!(wall, Surface::EllipticCylinder { .. }) {
            return Ok(None);
        }
        match crate::intersect::cone_cylinder_section(cone, wall, region, band) {
            Ok(crate::intersect::ConeCylinderSection::CoaxialCircles(circles)) => Ok(Some(
                circles
                    .into_iter()
                    .filter(|circle| {
                        super::locus_listed(
                            Some(region),
                            super::cylinders::closed_form_ball(circle),
                            band,
                        )
                    })
                    .collect(),
            )),
            Err(SectionError::RoutesToGeneralRung { .. }) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// **The cone's rulings against the sphere `ball`**, the apex margin
    /// and, past a clear apex, the closed-form tangency (module docs):
    /// `None` where the centre lies on the cone's axis.
    fn against_sphere(
        cone: Carrier<T>,
        ball: &Surface<T>,
        region: ExtentBall<T>,
        band: Band,
    ) -> Result<Option<SphereRead<T>>, SectionError> {
        let &Surface::Sphere { frame, radius } = ball else {
            unreachable!("`decide_sphere` pairs a cone with a sphere")
        };
        let c = frame.origin();
        let (w, h, out, rho) = off_the_cone_axis(c, cone.apex, cone.axis);
        if read(ConeDecision::SphereOnAxis, Margin::of(rho), band)?.sign == Sign::Zero {
            return Ok(None);
        }
        let (ruled, apex) =
            cone.against(|_| Form::sphere(c, cone.axis, radius.get()), region, band)?;
        if apex.sign == Sign::Zero {
            return Ok(Some((ruled, apex, None)));
        }
        let (s, co) = cone.sc;
        let mut zeros = Vec::new();
        let mut crossed = apex.sign == Sign::Negative;
        for side in [T::one(), T::zero() - T::one()] {
            // The line `apex + t·v`, `v = cos α·â ± sin α·ê`, at distance
            // `|ρ cos α ∓ h sin α|` from the centre.
            let g = generator_stand_off((rho, h), (s, co), side);
            let decided = read(
                ConeDecision::SphereTangency,
                Margin::of(g.abs() - radius.get()),
                band,
            )?;
            match decided.sign {
                Sign::Zero => {
                    let v = cone.axis * co + out * (side * s);
                    zeros.push((decided.margin, cone.apex + v * w.dot(v)));
                }
                Sign::Negative => crossed = true,
                Sign::Positive => {}
            }
        }
        // Both lines `Zero` are the least distance at both feet only where the
        // centre stands between the nappes, each line's foot a minimum of
        // `δ`; inside a nappe one is the most, `δ` within the band of `R`
        // round the whole turn, which no two points describe.
        if zeros.len() == 2
            && read(
                ConeDecision::SphereBetweenNappes,
                Margin::of(generator_stand_off((rho, h.abs()), (s, co), T::one())),
                band,
            )?
            .sign
                != Sign::Positive
        {
            crossed = true;
        }
        let tangent = match zeros.first() {
            None => None,
            // Every critical value of the clearance off the band is
            // positive, so the distance from the centre to the double cone
            // is least, `R`, at each Zero foot alone: the section is those
            // points.
            Some(_) if !crossed => Some(SphereTangency::Touches(zeros)),
            Some(&(margin, _)) => Some(SphereTangency::Crossing(margin)),
        };
        Ok(Some((ruled, apex, tangent)))
    }

    /// **The cone's rulings against the cylinder `wall`**, and the apex
    /// margin. The wall's axis is read from a point of it beside the region,
    /// so the read does not turn on where the wall's frame stands along its
    /// axis.
    fn against_wall(
        cone: Carrier<T>,
        wall: &Surface<T>,
        region: ExtentBall<T>,
        band: Band,
    ) -> Result<(RuledCone<T>, Decided), SectionError> {
        let frame = match wall {
            Surface::Cylinder { frame, .. } | Surface::EllipticCylinder { frame, .. } => *frame,
            _ => unreachable!("`decide` pairs a cone with a cylinder of either section or a cone"),
        };
        let d = frame.axis();
        let along = d.dot(cone.axis).abs() - cone.sc.1;
        let lever = region.twice_lever_from(cone.apex);
        if read(
            ConeDecision::GeneratorAlongAxis,
            Margin::levered(along, lever),
            band,
        )?
        .sign
            == Sign::Zero
        {
            return Err(SectionError::Pinched {
                predicate: ConeDecision::GeneratorAlongAxis.erased(),
            });
        }
        let o = frame.origin();
        cone.against(
            |p| {
                let axis = geom::Line {
                    origin: o + d * beside_step(d.dot(p - o)),
                    dir: frame.axis_unit(),
                };
                match *wall {
                    Surface::EllipticCylinder { section, .. } => {
                        Form::elliptic(axis.origin, &frame, section)
                    }
                    Surface::Cylinder { radius, .. } => Form::cylinder(axis, radius.get()),
                    _ => unreachable!("read as a cylinder of either kind above"),
                }
            },
            region,
            band,
        )
    }

    /// **Two cones' ruled side**: the door where the value does not
    /// sweep the pose ([`ConeRead::Elsewhere`]: through one apex, or of one
    /// aperture on parallel axes); else which is ruled, the first unless
    /// only the second's apex lies on the other, and, for two apertures on
    /// one axis, the circles they meet in ([`coaxial_cone_circles`]).
    fn against_cone(
        one: Carrier<T>,
        two: Carrier<T>,
        region: ExtentBall<T>,
        band: Band,
    ) -> Result<Result<ConeSide<T>, super::ClosedDoor>, SectionError> {
        let apart = (one.apex - two.apex).norm();
        if read(ConeDecision::ApexesApart, Margin::of(apart), band)?.sign == Sign::Zero {
            return Ok(Err(super::ClosedDoor::Unclassified {
                which: "cone×cone",
                why: CONES_UNCLASSIFIED,
            }));
        }
        let lever = region
            .twice_lever_from(one.apex)
            .max(region.twice_lever_from(two.apex));
        let tilt = one.axis.cross(two.axis).norm();
        let mut circles = None;
        if read(
            ConeDecision::AxesParallel,
            Margin::levered(tilt, lever),
            band,
        )?
        .sign
            == Sign::Zero
        {
            let gap = one.slope.cosine_squares_less(two.slope);
            if read(
                ConeDecision::ApertureEquality,
                Margin::levered(gap, lever),
                band,
            )?
            .sign
                == Sign::Zero
            {
                return Ok(Err(super::ClosedDoor::ConeConeParallel));
            }
            circles = coaxial_cone_circles((one, two), tilt, region, band)?
                .map(|listed| listed.into_iter().map(geom::Curve3::Circle).collect());
        }
        let (on_two, first_on) = one.against(|p| two.form_beside(p), region, band)?;
        let second_on = read(
            ConeDecision::PartnerApexOnCone,
            Margin::of(ruling::residual(&one.form_beside(two.apex), two.apex)),
            band,
        )?;
        let side = match (first_on.sign, second_on.sign) {
            (Sign::Zero, Sign::Zero) => {
                return Err(SectionError::Pinched {
                    predicate: ConeDecision::PartnerApexOnCone.erased(),
                });
            }
            (_, Sign::Zero) => {
                let on_one = two.ruled((two.apex, T::zero()), one.form_beside(two.apex), region);
                (false, on_one, second_on)
            }
            _ => (true, on_two, first_on),
        };
        Ok(Ok(ConeSide {
            ruled: side,
            circles,
        }))
    }

    /// **The apex on the partner** (C5): the cone's form
    /// `Q(x) = (â·x)² − cos²α|x|²` on the partner's tangent plane at the
    /// apex, in an orthonormal pair `e₁, e₂` of it. Its determinant
    /// `Q₁₁Q₂₂ − Q₁₂²` negative is a node, its null lines the rulings in
    /// the plane; positive a touch (the form is never positive definite
    /// there: the plane meets `â⊥`); `Zero` is a contact of higher order,
    /// refused.
    fn apex_stance(
        ruled: &RuledCone<T>,
        region: ExtentBall<T>,
        band: Band,
    ) -> Result<ConeStance<T>, SectionError> {
        let normal = normal_at(ruled);
        // A unit pair spanning the plane: the cone's axis or its seam
        // projected onto it, whichever stands longer there (they are
        // square, so one does), a selection the form's determinant and
        // null lines do not depend on.
        let onto = |x: Vec3<T>| x - normal * normal.dot(x);
        let (pa, pn) = (onto(ruled.axis), onto(ruled.n));
        let pick = pa.norm() - pn.norm();
        let e1 = Vec3::new(
            pick.select_le_zero(pn.x, pa.x),
            pick.select_le_zero(pn.y, pa.y),
            pick.select_le_zero(pn.z, pa.z),
        )
        .normalize();
        let e2 = normal.cross(e1);
        let (a, cos) = (ruled.axis, ruled.sc.1);
        let form = |x: Vec3<T>, y: Vec3<T>| a.dot(x) * a.dot(y) - cos.powi(2) * x.dot(y);
        let (q11, q12, q22) = (form(e1, e1), form(e1, e2), form(e2, e2));
        let det = q11 * q22 - q12.powi(2);
        let decided = read(
            ConeDecision::ApexForm,
            Margin::levered(det, region.lever_from(ruled.apex)),
            band,
        )?;
        match decided.sign {
            Sign::Positive => Ok(ConeStance::Touch { normal }),
            Sign::Zero => Err(SectionError::Pinched {
                predicate: ConeDecision::ApexForm.erased(),
            }),
            Sign::Negative => {
                // `Q(cos θ e₁ + sin θ e₂) = h + b cos 2θ + s₂ sin 2θ`, `h`
                // the trace's half, `b = (Q₁₁ − Q₂₂)/2`, `s₂ = Q₁₂`; its
                // zeros are `2θ = ψ ± acos(−h/R)`, `R = √(b² + s₂²)`,
                // `ψ` the angle of `(b, s₂)`. Indefinite, `R > |h|`, so
                // nothing divides by a diagonal entry that may vanish.
                let half = T::from_f64(0.5);
                let (h, b, s2) = ((q11 + q22) * half, (q11 - q22) * half, q12);
                let r = (b.powi(2) + s2.powi(2)).sqrt();
                let psi = (b / r)
                    .max(T::zero() - T::one())
                    .min(T::one())
                    .acos()
                    // copysign-mint: owed — the angle ψ takes the sign of s2; the nominal census
                    // not re-asked since it arrived;
                    // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
                    .copysign(s2);
                let open = ((T::zero() - h) / r)
                    .max(T::zero() - T::one())
                    .min(T::one())
                    .acos();
                let line = |theta: T| {
                    let (sn, cs) = theta.sin_cos();
                    (e1 * cs + e2 * sn).turned_toward(a)
                };
                Ok(ConeStance::Node {
                    normal,
                    rulings: [line((psi + open) * half), line((psi - open) * half)],
                })
            }
        }
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        (&self.first, &self.second)
    }

    /// **The region the pose was read across**: the ball its angles are
    /// levered at.
    pub fn region(&self) -> ExtentBall<T> {
        self.region
    }

    /// **The ball the section is listed over**, which the sweep cuts it by
    /// and the march ends at: the region, or a wider one
    /// ([`crate::section_domain`]).
    pub fn domain(&self) -> SectionDomain<T> {
        self.domain
    }

    /// How the ruled cone's apex stands to the partner.
    pub fn stance(&self) -> ConeStance<T> {
        self.stance
    }

    /// The apex margin's decision.
    pub fn apex(&self) -> Decided {
        self.apex
    }

    /// **The tangency the pose decided**, if any: a sphere partner's
    /// closed-form `ConeDecision::SphereTangency` decided `Zero`. A cylinder or cone
    /// partner's tangency is the sweep's, on the section.
    pub fn tangency(&self) -> Option<ZeroVerdict> {
        let margin = match self.tangent.as_ref()? {
            SphereTangency::Touches(points) => points.first()?.0,
            SphereTangency::Crossing(margin) => *margin,
        };
        Some(ZeroVerdict {
            decision: SectionDecision::Tangency(ConeDecision::SphereTangency.erased()),
            margin,
        })
    }

    /// The sphere partner, where the partner is one.
    pub fn sphere(&self) -> Option<&Surface<T>> {
        [&self.first, &self.second]
            .into_iter()
            .find(|s| matches!(s, Surface::Sphere { .. }))
    }

    /// **Each whole loop whose winding about the partner did not settle**,
    /// by the margin that failed: such a loop claims no winding on the
    /// partner, which is weaker than its true class and never wrong. Empty
    /// on a pose not yet swept ([`Self::decide`]'s).
    pub fn unclaimed_windings(&self) -> &[&'static str] {
        &self.unclaimed
    }

    /// The side the ruled cone is, in the order the pose was asked of.
    pub fn ruled_side(&self) -> PairSide {
        if self.ruled_first {
            PairSide::First
        } else {
            PairSide::Second
        }
    }

    /// `[on the ruled cone, on the partner]` in the order asked of.
    fn order<X>(&self, [on_ruled, on_partner]: [X; 2]) -> [X; 2] {
        if self.ruled_first {
            [on_ruled, on_partner]
        } else {
            [on_partner, on_ruled]
        }
    }
}

impl<T: Real> RuledCone<T> {
    /// **The partner's residual at `p`, in metres** ([`ruling::residual`]).
    pub(crate) fn partner_residual(&self, p: Point3<T>) -> T {
        ruling::residual(&self.partner, p)
    }
}

/// **The circles two cones of two apertures on one axis meet in**
/// (module docs), on the first cone's frame, each listed whole: those
/// whose plane the region's window along the axis holds, widened by the
/// circle's pad, and whose ball meets the region. `None` where the sweep
/// reads the pose, as it reads any parallel pose of two apertures: where
/// the second apex is decided off the first cone's axis, where that
/// reading is in band, and where no circle is listed, which no reading is
/// asked for. The axes are decided parallel and the apertures and apexes
/// apart before this.
///
/// The first cone's apex at the origin of its axis, the second's at
/// station `c` along it, the meridians are `ρ = m₁|h|` and `ρ = m₂|h − c|`
/// (`m` each slope, `tan α`), which meet at `h = m₂c/(m₂ − m₁)` and at
/// `h = m₂c/(m₁ + m₂)`, the second between the apexes: two circles of
/// radius `m₁|h|`, each crossing, since the meridians cross at the angle
/// the apertures part by.
///
/// The coaxial pose is read on the second apex's distance from the first
/// axis, across what the axes' tilt moves the second cone over the listed
/// circles (`ConeDecision::ConesCoaxial`): a point of a circle stands off
/// the second cone by at most that distance and the tilt times its own
/// distance from the second apex. It is read off the first operand's
/// axis, so on a pose that is not coaxial to rounding the two orders read
/// two margins, and one may list the circles where the other sweeps; both
/// are the section.
///
/// **The pad.** Decided coaxial, the second cone stands within
/// `d + tilt·|x − apex₂|` of its image on the first axis at each point `x`
/// of the region: `d ≤ ε`, the band's zero (this row's `Zero`), and
/// `tilt·|x − apex₂| ≤ ε/2` (`ConeDecision::AxesParallel`'s `Zero`, levered
/// over twice the region's reach from either apex). In the meridian plane
/// through a point of the section in the region, that point is on the
/// first cone's meridian, which crosses each of the image's at a circle's
/// point at the angle `θ` the two meridians part by, so it stands within
/// `(3/2)·ε / sin θ` of one of those points. A circle whose plane is clear
/// of the region's window by that pad holds no point of the section the
/// region holds. The ball's test carries no pad: it reads the circle's own
/// ball, as a coaxial wall's does
/// (`work/sectcone/a-coaxial-cone-pairs-circle-pad-grows-without-bound-as-its-apertures-close.md`).
/// A station at the first apex (`c = 0`, its radius no
/// length) stands the second apex its whole distance off the first axis,
/// which [`ConeDecision::ApexesApart`] decided past the band: the sweep's
/// pose.
fn coaxial_cone_circles<T: Decide>(
    (one, two): (Carrier<T>, Carrier<T>),
    tilt: T,
    region: ExtentBall<T>,
    band: Band,
) -> Result<Option<Vec<geom::Circle<T>>>, SectionError> {
    let c = (two.apex - one.apex).dot(one.axis);
    let (m1, m2) = (one.slope.get(), two.slope.get());
    let ((s1, c1), (s2, c2)) = (one.sc, two.sc);
    let window = region.range_along(one.apex, one.axis);
    // `(3/2)·ε`, the most a point of the section stands off the image cone
    // (the pad, above).
    let off_image = band.zero_width().times(geom_core::lit!(1.5)).at::<T>();
    let mut circles = Vec::new();
    // Each station with the sine of the angle its meridians cross at: the
    // same way round, `α₁ − α₂`; opposite, `α₁ + α₂`.
    for (h, crossing) in [
        (m2 * c / (m2 - m1), s1 * c2 - c1 * s2),
        (m2 * c / (m1 + m2), s1 * c2 + c1 * s2),
    ] {
        let pad = off_image / crossing.abs();
        if super::SectionChoice::station_clear(window, h, pad, band) {
            continue;
        }
        let Ok(radius) = geom_core::Size::new(m1 * h.abs()) else {
            return Ok(None);
        };
        let circle = geom::Circle::new(one.frame.with_origin(one.apex + one.axis * h), radius);
        let ball = super::cylinders::closed_form_ball(&geom::Curve3::Circle(circle));
        if super::locus_listed(Some(region), ball, band) {
            circles.push((
                circle,
                (one.apex + one.axis * h - two.apex).norm() + m1 * h.abs(),
            ));
        }
    }
    if circles.is_empty() {
        return Ok(None);
    }
    let off = geom::Line {
        origin: one.apex,
        dir: one.axis_unit,
    }
    .distance(two.apex);
    // The farthest a listed circle's point stands from the second apex.
    let reach = circles.iter().map(|&(_, r)| r).fold(T::zero(), T::max);
    match read_across(ConeDecision::ConesCoaxial, off, tilt * reach, band) {
        Ok(coaxial) if coaxial.sign == Sign::Zero => {}
        // Off the axis, or in band: the sweep's, as before the closed form.
        // The closed form is a second reading of a pose the sweep reads
        // whole, so a margin it cannot decide hands the pose back, no
        // search's kept reading.
        Ok(_) | Err(SectionError::Escalated(_)) => return Ok(None),
        Err(e) => return Err(e),
    }
    let circles: Vec<geom::Circle<T>> = circles.into_iter().map(|(circle, _)| circle).collect();
    coaxial_radii(&circles, band)?;
    Ok(Some(circles))
}

/// **Each coaxial circle's radius decided off the band**
/// (`ConeDecision::CoaxialCircleRadius`): one decided `Zero` has shrunk
/// into the band of a point on the axis and refuses
/// ([`SectionError::Pinched`]). The near radius, `c·m₁m₂/(m₁ + m₂)`, is at
/// least half the nearer apex's stand-off from the other cone, so a pose
/// with an apex in the band of the other cone refuses here, by the
/// circle, before the apex margins are read.
fn coaxial_radii<T: Decide>(circles: &[geom::Circle<T>], band: Band) -> Result<(), SectionError> {
    for circle in circles {
        let radius = read(
            ConeDecision::CoaxialCircleRadius,
            Margin::of(circle.radius()),
            band,
        )?;
        if radius.sign == Sign::Zero {
            return Err(SectionError::Pinched {
                predicate: ConeDecision::CoaxialCircleRadius.erased(),
            });
        }
    }
    Ok(())
}

/// A cone's rulings against a sphere, the apex margin, and the tangency.
type SphereRead<T> = (RuledCone<T>, Decided, Option<SphereTangency<T>>);

/// **A sphere partner's tangency, decided in closed form** (module docs):
/// how the sphere stands where a line of the cone in its centre's
/// meridian plane is decided `R` from the centre.
#[derive(Clone, Debug)]
enum SphereTangency<T: Real> {
    /// Every other critical value of the clearance is decided positive
    /// (the other line farther than `R`, the apex outside the sphere): the
    /// sphere comes nearest the double cone at each `Zero` foot, and the
    /// section is those isolated points, one or two (two only with the
    /// centre decided between the nappes), each with its margin.
    Touches(Vec<(MarginDiag, Point3<T>)>),
    /// A `Zero` line beside a crossing (the other line nearer than `R`,
    /// or the apex inside the sphere): the section is a touch beside other
    /// components, or a node, whose shape the pose does not prove. It
    /// refuses, by its margin.
    Crossing(MarginDiag),
}

/// **The section of a cone pair's pose** (module docs).
///
/// # Errors
///
/// [`SectionError::Escalated`] where the sweep escalates, or a
/// crossing's ruling, turn or side is in band
/// ([`RulingRead::TangencyRuling`], [`crossing_turn`],
/// [`crossing_side`]); [`SectionError::Unordered`] where one is decided
/// `Zero`; and [`SectionError::Unaccounted`] where its readings
/// disagree or the passes through the apex are not the stance's.
pub(crate) fn cone_ruled<T: Decide>(
    mut pose: ConeRuledPose<T>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let region = pose.region;
    let apex = pose.ruled.apex.projected();
    let mut decided = Vec::new();
    let mut listed = Vec::new();
    let within = pose.domain.projected();
    let held = |p: Point3<T::Value>| {
        super::cylinders::placement(super::cylinders::Occupant::point(p), within, band)
            != RegionPlacement::Outside
    };
    let point = |at: Point3<T::Value>, why: NoCarrier| {
        SectionComponent::witnessed(
            ComponentShape::Point,
            [false, false],
            Some(at),
            ClassCarrier::Unminted(why),
        )
    };
    let partner = if pose.ruled_first {
        &pose.second
    } else {
        &pose.first
    };
    // The axis a loop winds about on the partner: a cylinder's or a
    // cone's. A partner with no essential channel claims none.
    let about = match partner {
        Surface::Cylinder { frame, .. } | Surface::EllipticCylinder { frame, .. } => Some(*frame),
        Surface::Cone(cone) => Some(cone.held_frame()),
        _ => None,
    };
    let unclaimed;
    let (arcs, found): (Vec<Swept<T::Value>>, _) = match pose.stance {
        // The coaxial circles, winding about both axes.
        // Each was listed against the region where its pose was read.
        ConeStance::Sheets if let Some(circles) = &pose.coaxial_circles => {
            for circle in circles {
                listed.push(SectionComponent::closed_form(
                    ComponentShape::Loop,
                    [true, true],
                    Some(circle.eval(T::zero())),
                    ClassCarrier::Closed(circle.clone()),
                ));
            }
            unclaimed = Vec::new();
            (Vec::new(), Found::Crossings)
        }
        ConeStance::Sheets if pose.tangent.is_some() => {
            let Some(SphereTangency::Touches(points)) = &pose.tangent else {
                return Err(SectionError::Pinched {
                    predicate: ConeDecision::SphereTangency.erased(),
                });
            };
            for &(margin, at) in points {
                decided.push(ZeroVerdict {
                    decision: SectionDecision::Tangency(ConeDecision::SphereTangency.erased()),
                    margin,
                });
                listed.push(point(at.projected(), NoCarrier::Tangent));
            }
            unclaimed = Vec::new();
            (Vec::new(), Found::Crossings)
        }
        ConeStance::Sheets => {
            let swept = ruling::sweep_about(
                &pose.ruled.projected(),
                within,
                band,
                about.map(|f| f.projected()),
            )?;
            // A touch the region is decided clear of lies past every face
            // the operation holds: neither its point nor its tangency is
            // the section's. That holds for a crossing touch as well: its
            // verdict follows `held` too, while its node is the sweep's
            // to list, on the arcs that reach it.
            for t in &swept.touches {
                let at = pose.ruled.double_root(t.phi, band)?.point.projected();
                let reached = held(at);
                decided.extend(super::where_reached(
                    Some(ZeroVerdict {
                        decision: SectionDecision::Tangency(RulingRead::Tangency.erased()),
                        margin: t.margin,
                    }),
                    reached,
                ));
                if reached && !t.crossing {
                    listed.push(point(at, NoCarrier::Tangent));
                }
            }
            unclaimed = swept.unclaimed;
            (swept.components, Found::Crossings)
        }
        ConeStance::Node { .. } | ConeStance::Touch { .. } => {
            decided.push(ZeroVerdict {
                decision: SectionDecision::Coincidence(Coincident::ConeApex),
                margin: pose.apex.margin,
            });
            let divided = ruling::sweep_divided(
                &pose.ruled.projected(),
                within,
                band,
                about.map(|f| f.projected()),
            )?;
            let node = matches!(pose.stance, ConeStance::Node { .. });
            let passes = if node && held(apex) { 2 } else { 0 };
            if divided.nodes.len() != passes {
                return Err(SectionError::Unaccounted {
                    cause: format!(
                        "the divided sweep read {} passes of the sheet through the apex where the \
                         apex's form and the region give {passes}",
                        divided.nodes.len()
                    ),
                });
            }
            if !node && held(apex) {
                listed.push(point(apex, NoCarrier::ApexTouch));
            }
            let found = match pose.stance {
                ConeStance::Node { normal, rulings } => Found::Apex { normal, rulings },
                // A touch's sheet passes no node: the count above holds it
                // to none.
                ConeStance::Touch { .. } | ConeStance::Sheets => Found::Crossings,
            };
            unclaimed = divided.unclaimed;
            (divided.arcs, found)
        }
    };
    let partner_arm = match partner {
        Surface::Cylinder { .. } | Surface::Sphere { .. } => crate::uniform_curvature_arm(partner),
        Surface::EllipticCylinder { section, .. } => crate::curvature_arm::section_arm(*section),
        _ => region.lever_from(pose.ruled.partner.centre()),
    };
    let lever = pose.ruled.lever.min(partner_arm);
    let nodes = Nodes::read(&pose, arcs.iter(), found, lever, band)?;
    for arc in &arcs {
        let Some([from, to]) = arc.ends else {
            listed.push(SectionComponent::witnessed(
                ComponentShape::Loop,
                pose.order([arc.encircles, arc.winds_partner]),
                Some(arc.witness),
                ClassCarrier::General,
            ));
            continue;
        };
        let end = |e: End<T::Value>, start: bool| match e {
            End::Node(pass) => nodes.end(&pose, pass, start, arc.witness, band).map(Some),
            End::Cut(_) => Ok(None),
        };
        if pose.sphere().is_some() && arc.cut_ends().is_some() {
            return Err(SectionError::Unaccounted {
                cause: "the ruling sweep cut a cone × sphere component, which the sphere's own \
                        ball holds whole"
                    .to_owned(),
            });
        }
        listed.push(SectionComponent {
            cut_ends: arc.cut_ends(),
            ..SectionComponent::witnessed(
                ComponentShape::Open {
                    ends: ComponentEnds {
                        cut: matches!(from, End::Cut(_)) || matches!(to, End::Cut(_)),
                        nodes: NodeEnds {
                            start: end(from, true)?,
                            end: end(to, false)?,
                        },
                        ..ComponentEnds::default()
                    },
                },
                [false, false],
                Some(arc.witness),
                ClassCarrier::General,
            )
        });
    }
    let nodes = nodes.listed;
    let node_sets = node_joined(&listed, nodes.len(), [false, false]);
    pose.unclaimed = unclaimed;
    let pose = match (&pose.first, &pose.second) {
        (Surface::Cone(_), Surface::Cone(_)) => PairPose::ConeCone(pose),
        (Surface::Sphere { .. }, _) | (_, Surface::Sphere { .. }) => PairPose::ConeSphere(pose),
        _ => PairPose::ConeCylinder(pose),
    };
    Ok(PairSection {
        lever,
        nodes,
        node_sets,
        joints: Vec::new(),
        decided,
        components: Components::Counted(listed),
        pose,
    })
}

/// What the sweep's passes through nodes pass: crossing tangencies, or
/// the apex with its two rulings in the partner's tangent plane (each
/// along its generator's opening direction).
#[derive(Clone, Copy)]
enum Found<T: Real> {
    Crossings,
    Apex {
        normal: Vec3<T>,
        rulings: [Vec3<T>; 2],
    },
}

/// **The nodes the sweep's arcs end at** (C5, [`SectionNode`]), each with
/// what an arc end there reads: the raw lines its rays run along (before
/// the second is turned counterclockwise from the first about the
/// normal), and whether that turn reversed the second.
struct Nodes<T: Real> {
    listed: Vec<SectionNode<T>>,
    /// Per node: the pass angle it was found at (a crossing's; the apex's
    /// arcs name their passes by the ruling, so none), its raw lines, and
    /// whether `lines[1]` is the second reversed.
    keys: Vec<(Option<f64>, [Vec3<T>; 2], bool)>,
    found: Found<T>,
}

impl<T: Decide> Nodes<T> {
    /// The nodes `arcs` end at: one per crossing angle they pass, or the
    /// apex where they pass it.
    fn read<'a>(
        pose: &ConeRuledPose<T>,
        arcs: impl Iterator<Item = &'a Swept<T::Value>>,
        found: Found<T>,
        lever: geom_core::Lever<T>,
        band: Band,
    ) -> Result<Self, SectionError> {
        let mut out = Self {
            listed: Vec::new(),
            keys: Vec::new(),
            found,
        };
        let passes = arcs
            .flat_map(|a| a.ends.into_iter().flatten())
            .filter_map(|e| match e {
                End::Node(pass) => Some(pass.phi),
                End::Cut(_) => None,
            });
        match found {
            Found::Crossings => {
                for phi in passes {
                    if out.keys.iter().any(|k| k.0 == Some(phi)) {
                        continue;
                    }
                    let x = pose.ruled.crossing(phi, band)?;
                    let [a, b, c] = x.form;
                    let (flip, l1) = crossing_turn(x.lines, x.normal, lever, band)?;
                    // The sector from `lines[0]` to `lines[1]` holds the
                    // image of `(1, m+) + (±1, ±m−)`; the form's sign on it
                    // is the partner's residual on the cone there, and the
                    // cone lies on the normal's side where that residual
                    // grows outward.
                    let sign = if flip { T::zero() - T::one() } else { T::one() };
                    let (cphi, ct) = (T::one() + sign, x.slopes[0] + sign * x.slopes[1]);
                    let h = a * cphi.powi(2) + T::from_f64(2.0) * b * cphi * ct + c * ct.powi(2);
                    let step = x.steps[0] * cphi + x.steps[1] * ct;
                    let above = crossing_side(
                        Bend {
                            form: h,
                            outward: x.outward,
                            gradient: x.gradient,
                            step,
                        },
                        pose.ruled_side(),
                        lever,
                        band,
                    )?;
                    out.listed.push(SectionNode {
                        point: x.point,
                        normal: x.normal,
                        lines: [x.lines[0], l1],
                        above: Some(above),
                    });
                    out.keys.push((Some(phi), x.lines, flip));
                }
            }
            Found::Apex { normal, rulings } => {
                if passes.count() > 0 {
                    let (flip, l1) = turned(rulings, normal)?;
                    // The apex is the pierce's, not the node pass's (`topo` `NodePair::mints`).
                    out.listed.push(SectionNode {
                        point: pose.ruled.apex,
                        normal,
                        lines: [rulings[0], l1],
                        above: None,
                    });
                    out.keys.push((None, rulings, flip));
                }
            }
        }
        Ok(out)
    }

    /// **An arc's end at the node it passes at `pass`**, `start` the end
    /// its walk leaves from: the line its ray runs along and the sense.
    /// At a crossing, the sheet leaves toward the side `e` of the angle
    /// (the walk's direction past a start, against it before an end)
    /// along the line of `m` of sign `σe` ([`ruling::Crossing`]); at the
    /// apex, the ruling the pass is at, read by azimuth against the two
    /// closed-form rulings, toward the nappe the arc lies on (`t` keeps
    /// its sign between the arc's ends: it changes only through the apex
    /// or past every bound, where the region cuts it).
    fn end(
        &self,
        pose: &ConeRuledPose<T>,
        pass: ruling::Pass,
        start: bool,
        witness: Point3<T::Value>,
        band: Band,
    ) -> Result<NodeEnd, SectionError> {
        let unread = |what: &'static str| SectionError::Unaccounted {
            cause: what.to_owned(),
        };
        let (node, k, along) = match self.found {
            Found::Crossings => {
                let node = self
                    .keys
                    .iter()
                    .position(|key| key.0 == Some(pass.phi))
                    .ok_or_else(|| unread("an arc passes a crossing no node lists"))?;
                let e_forward = start != pass.backward;
                let sigma = pass.sheet == ruling::Sheet::Plus;
                // `σe > 0` takes `m+`, the first raw line.
                let k = usize::from(sigma != e_forward);
                (node, k, e_forward)
            }
            Found::Apex { .. } => {
                let (_, rulings, _) = self
                    .keys
                    .first()
                    .ok_or_else(|| unread("an arc passes the apex no node lists"))?;
                // The pass is a place, so the ruling it picks is read on the
                // value channel.
                let r = pose.ruled.projected();
                let rulings = rulings.map(|l| l.projected());
                let v = r.dir(&ruling::Cell::at(pass.phi)).mid() - Point3::origin();
                let azimuth = |l: Vec3<T::Value>| {
                    let (x, y) = (v - r.axis * r.axis.dot(v), l - r.axis * r.axis.dot(l));
                    x.dot(y) / (x.norm() * y.norm())
                };
                let nearer = azimuth(rulings[1]) - azimuth(rulings[0]);
                let k = usize::from(told(RulingRead::ApexRuling, Margin::sign_of(nearer))?);
                let nappe = Margin::of((witness - r.apex).dot(r.axis));
                let up = match geom_core::k_stats::decide(RulingRead::ApexNappe, nappe, band)
                    .map_err(SectionError::undecided)?
                {
                    Sign::Positive => true,
                    Sign::Negative => false,
                    Sign::Zero => return Err(unread("an arc's witness reads on neither nappe")),
                };
                (0, k, up)
            }
        };
        let flip = self.keys[node].2;
        // The ray is `±raw[k]`, `+` where `along`; `lines[1]` is `raw[1]`
        // reversed where `flip`.
        let reversed = k == 1 && flip;
        Ok(NodeEnd {
            node,
            line: if k == 0 {
                NodeLine::First
            } else {
                NodeLine::Second
            },
            sense: if along != reversed {
                RaySense::Along
            } else {
                RaySense::Against
            },
        })
    }
}

/// `lines[1]` turned counterclockwise from `lines[0]` about `normal` by
/// less than a half turn: whether that reversed it, and the line.
///
/// # Errors
///
/// [`told`]'s, where a box does not say which way the two turn: its members
/// would name the second line's rays apart.
pub(super) fn turned<T: Decide>(
    lines: [Vec3<T>; 2],
    normal: Vec3<T>,
) -> Result<(bool, Vec3<T>), SectionError> {
    let turn = lines[0].cross(lines[1]).dot(normal);
    let flip = !told(RulingRead::ApexTurn, Margin::sign_of(turn))?;
    Ok((flip, if flip { -lines[1] } else { lines[1] }))
}

/// **Which of two an apex's reading takes**, on the sign of `margin` alone:
/// whether it is positive. The two are no two spellings of one thing, so it
/// is decided on the log.
///
/// # Errors
///
/// [`SectionError::Escalated`] where the sign is not told, and
/// [`SectionError::Unordered`] where it is zero.
fn told<T: Decide, A: geom_core::MarginTerms>(
    row: RulingRead,
    margin: Margin<T, A>,
) -> Result<bool, SectionError> {
    match geom_core::k_stats::prove(row, margin).map_err(SectionError::undecided)? {
        Sign::Positive => Ok(true),
        Sign::Negative => Ok(false),
        Sign::Zero => Err(SectionError::Unordered {
            predicate: row.erased(),
        }),
    }
}

/// **A crossing's two lines in their turn** ([`SectionNode::lines`]):
/// whether `lines[1]` must be reversed to stand counterclockwise of
/// `lines[0]` about `normal` by less than a half turn, and the line so
/// turned. The sine `(l₀ × l₁)·n̂` of the two unit lines is decided at
/// `lever` (`RulingRead::CrossingTurn`): the node pass orders the four rays
/// by it (`topo` `boolean::vtxfac::node_runs`).
///
/// # Errors
///
/// [`SectionError::Escalated`] where the sine is in band, and
/// [`SectionError::Unordered`] where it is decided `Zero`: two lines a
/// crossing's claim parted, which a tighter band may turn.
fn crossing_turn<T: Decide>(
    lines: [Vec3<T>; 2],
    normal: Vec3<T>,
    lever: geom_core::Lever<T>,
    band: Band,
) -> Result<(bool, Vec3<T>), SectionError> {
    let sine = lines[0].cross(lines[1]).dot(normal);
    match geom_core::k_stats::decide(RulingRead::CrossingTurn, Margin::levered(sine, lever), band)
        .map_err(SectionError::undecided)?
    {
        Sign::Positive => Ok((false, lines[1])),
        Sign::Negative => Ok((true, -lines[1])),
        Sign::Zero => Err(SectionError::Unordered {
            predicate: RulingRead::CrossingTurn.erased(),
        }),
    }
}

/// **What a crossing reads of its sector 0's middle**, in the cone's
/// chart there ([`ruling::Crossing`]): the partner's form on the
/// middle's chart step, the sign it grows with outward (`±1`), the norm
/// of the partner's residual's gradient, and the step's image on the
/// cone (`t·v′·δφ + v·δt`).
#[derive(Clone, Copy, Debug)]
struct Bend<T: Real> {
    form: T,
    outward: T,
    gradient: T,
    step: Vec3<T>,
}

impl<T: Real> Bend<T> {
    /// The partner's relative curvature along the middle (1/m):
    /// `h·σ/(‖∇f‖·‖s‖²)`, the form's value signed outward, turned into
    /// metres off the partner by the gradient's norm, over the step's
    /// squared length. Positive puts the cone on the normal's side.
    fn curvature(self) -> T {
        self.form * self.outward / (self.gradient * self.step.norm_squared())
    }
}

/// **`above` at a crossing** ([`SectionNode::above`]): `cone` where the
/// cone stands on the normal's side of the partner in sector 0, the
/// partner otherwise. It reads the partner's relative curvature along
/// the sector's middle there ([`Bend::curvature`], 1/m), decided as the
/// sagitta `κ·L²/2` the two surfaces stand apart at `lever` along the
/// middle (`RulingRead::CrossingSide`): the node pass decides which sectors
/// of each surface lie in the other's material by it (`topo`
/// `boolean::vtxfac::node_run_sectors`).
///
/// # Errors
///
/// [`SectionError::Escalated`] where the sagitta is in band, and
/// [`SectionError::Unordered`] where it is decided `Zero`: the two
/// surfaces osculate along the middle of a sector their lines bound,
/// which a crossing's claim rules out to within a tighter band.
fn crossing_side<T: Decide>(
    bend: Bend<T>,
    cone: PairSide,
    lever: geom_core::Lever<T>,
    band: Band,
) -> Result<PairSide, SectionError> {
    match geom_core::k_stats::decide(
        RulingRead::CrossingSide,
        Margin::sagitta(bend.curvature(), lever),
        band,
    )
    .map_err(SectionError::undecided)?
    {
        Sign::Positive => Ok(cone),
        Sign::Negative => Ok(cone.other()),
        Sign::Zero => Err(SectionError::Unordered {
            predicate: RulingRead::CrossingSide.erased(),
        }),
    }
}

/// **A point against a cone's axis** (`ConeDecision::SphereOnAxis` and the chain
/// of `ConeDecision::SphereTangency`): `w` the point less the apex, its height `h`
/// on the axis, and its part off the axis as a unit direction and the
/// length `ρ`, as `(w, h, direction, ρ)`. The admission floor's family
/// rows read it at `f64` and at `Interval`.
pub(crate) fn off_the_cone_axis<T: Real>(
    point: Point3<T>,
    apex: Point3<T>,
    axis: Vec3<T>,
) -> (Vec3<T>, T, Vec3<T>, T) {
    let w = point - apex;
    let h = w.dot(axis);
    let (out, rho) = (w - axis * h).direction_and_length();
    (w, h, out, rho)
}

/// **A generator's stand-off from a point** (`ConeDecision::SphereTangency`,
/// `ConeDecision::SphereBetweenNappes`): the line `apex + t·v`, `v = cos α·â ±
/// sin α·ê`, stands `ρ cos α ∓ h sin α` from a point `ρ` off the axis and
/// `h` along it, the sign `side`'s. The admission floor's family rows
/// read it at `f64` and at `Interval`.
pub(crate) fn generator_stand_off<T: Real>((rho, h): (T, T), (sin, cos): (T, T), side: T) -> T {
    rho * cos - side * h * sin
}

#[cfg(test)]
mod crossing_rows {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use geom_core::{Band, Tol, Vec3};

    use super::{Bend, PairSide, RulingRead, SectionError};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The middle of the escalation band at a unit lever: decided neither
    /// way.
    fn in_band() -> f64 {
        0.5 * (band().zero() + band().escalate())
    }

    /// A middle whose chart reads the relative curvature `kappa` as it
    /// stands: the form `κ` on a unit step, growing outward, at a unit
    /// gradient.
    fn bend(kappa: f64) -> Bend<f64> {
        Bend {
            form: kappa,
            outward: 1.0,
            gradient: 1.0,
            step: Vec3::unit_x(),
        }
    }

    /// `l₁` at the sine `sine` counterclockwise of `x̂` about `ẑ`.
    fn near(sine: f64) -> Vec3<f64> {
        Vec3::new((1.0 - sine * sine).sqrt(), sine, 0.0)
    }

    /// **A crossing's lines are put in their turn, decided**
    /// ([`super::crossing_turn`]): `l₁` a quarter turn counterclockwise of
    /// `l₀` about `n` stays; clockwise it is reversed; a sine in band
    /// escalates `RulingRead::CrossingTurn`, and one decided `Zero` refuses
    /// `Unordered`. The sine is levered, each way: at a lever of `4` a
    /// sine of half the band's escalation is decided (either sense), where
    /// the bare sine is in band; at a lever of `¼` one of two zero
    /// thresholds is decided `Zero`, where the bare sine is in band. Red
    /// against a turn that never reverses the second line, reads an
    /// undecided sine as either side, or reads the sine unlevered
    /// (`Margin::of`).
    #[test]
    fn a_crossings_lines_are_turned_on_a_decided_sine() {
        let lever = geom_core::test_support::fixture_lever(1.0);
        let n = Vec3::unit_z();
        let (l0, l1) = (Vec3::unit_x(), Vec3::unit_y());
        let (flip, second) = super::crossing_turn([l0, l1], n, lever, band()).unwrap();
        assert!(!flip && (second - l1).norm() < 1e-15, "counterclockwise");
        let (flip, second) = super::crossing_turn([l0, -l1], n, lever, band()).unwrap();
        assert!(flip && (second - l1).norm() < 1e-15, "clockwise, reversed");
        assert!(
            matches!(
                super::crossing_turn([l0, near(in_band())], n, lever, band()),
                Err(SectionError::Escalated(why)) if why.predicate == RulingRead::CrossingTurn.erased()
            ),
            "a sine in band"
        );
        assert!(
            matches!(
                super::crossing_turn([l0, near(0.5 * band().zero())], n, lever, band()),
                Err(SectionError::Unordered { predicate }) if predicate == RulingRead::CrossingTurn.erased()
            ),
            "a sine decided Zero"
        );
        // The pins below part the levered sine from the bare one for any
        // band whose `K` passes `2`.
        assert!(band().k() > 2.0, "the run's K");
        let long = geom_core::test_support::fixture_lever(4.0);
        let sine = 0.5 * band().escalate();
        let (flip, _) = super::crossing_turn([l0, near(sine)], n, long, band()).unwrap();
        assert!(!flip, "a sine at four times the lever, counterclockwise");
        let (flip, _) = super::crossing_turn([l0, near(-sine)], n, long, band()).unwrap();
        assert!(flip, "a sine at four times the lever, clockwise");
        let short = geom_core::test_support::fixture_lever(0.25);
        assert!(
            matches!(
                super::crossing_turn([l0, near(2.0 * band().zero())], n, short, band()),
                Err(SectionError::Unordered { predicate }) if predicate == RulingRead::CrossingTurn.erased()
            ),
            "a sine at a quarter of the lever, decided Zero"
        );
    }

    /// **A crossing's sector 0 names the surface on the normal's side,
    /// decided** ([`super::crossing_side`]): a positive relative curvature
    /// is the cone, a negative one the partner, either side the cone is
    /// on; the sagitta `κ·L²/2` in band escalates `RulingRead::CrossingSide`,
    /// and one decided `Zero` refuses `Unordered`. The lever is squared,
    /// each way: at a lever of `4` a curvature of `3/16` of the band's
    /// escalation is decided (its sagitta is `1.5` of it), where `κ·L`
    /// and `κ·L/2` stay in band; at a lever of `¼` one of `16` zero
    /// thresholds is decided `Zero` (its sagitta is half of one), where
    /// `κ·L` and `κ·L/2` are in band. Red against a side swapped, the
    /// curvature read unlevered, or levered once (`κ·L`, `κ·L/2`).
    #[test]
    fn a_crossings_side_is_read_on_its_decided_sagitta() {
        let lever = geom_core::test_support::fixture_lever(1.0);
        for cone in [PairSide::First, PairSide::Second] {
            assert_eq!(
                super::crossing_side(bend(0.5), cone, lever, band()).unwrap(),
                cone
            );
            assert_eq!(
                super::crossing_side(bend(-0.5), cone, lever, band()).unwrap(),
                cone.other()
            );
        }
        assert!(
            matches!(
                super::crossing_side(bend(2.0 * in_band()), PairSide::First, lever, band()),
                Err(SectionError::Escalated(why)) if why.predicate == RulingRead::CrossingSide.erased()
            ),
            "a sagitta in band"
        );
        assert!(
            matches!(
                super::crossing_side(bend(band().zero()), PairSide::First, lever, band()),
                Err(SectionError::Unordered { predicate }) if predicate == RulingRead::CrossingSide.erased()
            ),
            "a sagitta decided Zero"
        );
        // The two pins below part the sagitta from a once-levered reading
        // for any band whose `K` passes `4`.
        assert!(band().k() > 4.0, "the run's K");
        let long = geom_core::test_support::fixture_lever(4.0);
        let decided = 3.0 / 16.0 * band().escalate();
        for cone in [PairSide::First, PairSide::Second] {
            assert_eq!(
                super::crossing_side(bend(decided), cone, long, band()).unwrap(),
                cone,
                "the sagitta at four times the lever, decided"
            );
        }
        let short = geom_core::test_support::fixture_lever(0.25);
        assert!(
            matches!(
                super::crossing_side(bend(16.0 * band().zero()), PairSide::First, short, band()),
                Err(SectionError::Unordered { predicate }) if predicate == RulingRead::CrossingSide.erased()
            ),
            "the sagitta at a quarter of the lever, decided Zero"
        );
    }

    /// **A crossing's side meters its chart's reading as a curvature**
    /// ([`super::Bend::curvature`], `h·σ/(‖∇f‖·‖s‖²)`): a form of `esc/16`
    /// on a step of squared length `⅛`, at a gradient of `⅛`, is a
    /// curvature of `4·esc` (its sagitta at a unit lever `2·esc`,
    /// decided), the cone's side where the form grows outward and the
    /// partner's where it shrinks, whichever operand the cone is. Read
    /// without the gradient's norm, or without the step's squared length,
    /// or over its length, the sagitta is `esc/4` or `0.71·esc`, in band
    /// wherever `K` passes `4`. Red against either factor dropped, the
    /// step's length unsquared, or the outward sign dropped.
    #[test]
    fn a_crossings_side_meters_its_chart_as_a_curvature() {
        assert!(band().k() > 4.0, "the run's K");
        let lever = geom_core::test_support::fixture_lever(1.0);
        let form = band().escalate() / 16.0;
        for (outward, sign) in [(1.0, 1.0), (-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0)] {
            let chart = Bend {
                form: sign * form,
                outward,
                gradient: 0.125,
                step: Vec3::new(0.25, -0.25, 0.0),
            };
            for cone in [PairSide::First, PairSide::Second] {
                let want = if outward * sign > 0.0 {
                    cone
                } else {
                    cone.other()
                };
                assert_eq!(
                    super::crossing_side(chart, cone, lever, band()).unwrap(),
                    want,
                    "the form {}, outward {outward}",
                    sign * form
                );
            }
        }
    }
}

#[cfg(test)]
mod wall_rows {
    use geom::Surface;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::ConeRuledPose;
    use crate::ExtentBall;

    /// **A wall framed far along its axis is read beside the region**, an
    /// elliptic one as a round one is: the point its form is about stands in
    /// the region, and off the axis by no more than the admission floor of the
    /// frame's own distance.
    ///
    /// Mutant, red: the form about the wall's frame origin.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_far_framed_wall_is_read_beside_the_region() {
        let tol = Tol::witness();
        let axis = Vec3::new(0.3, 0.1, 1.0).normalize();
        let far = Point3::origin() + axis * 1e6;
        let frame = geom::Frame::new(far, axis, Vec3::new(1.0, 0.4, 0.0));
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::new(0.1, -1.5, 0.1), Vec3::unit_y(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.1),
        ));
        let region = ExtentBall::fixture(Point3::origin(), 2.5);
        let band = Band::linear(tol).unwrap();
        let cone = super::carrier(&cone, region, band).unwrap().unwrap();
        for wall in [
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(0.3, tol),
            },
            Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::fixture(0.5, 0.3, tol),
            },
        ] {
            let (ruled, _) = ConeRuledPose::against_wall(cone, &wall, region, band).unwrap();
            let w = ruled.partner.at - Point3::origin();
            assert!(w.norm() < 2.5, "{wall:?}: {w:?}");
            let off = w.cross(axis).norm();
            assert!(off <= 32.0 * 0.5 * f64::EPSILON * 1e6, "{wall:?}: {off:e}");
        }
    }

    /// **A cone whose apex is past the run's rounding reach is refused by its
    /// section's sweep**, as a limit naming the apex, and one within it is
    /// read: an upright cone of radius 1 m at the region, leant on by a rod of
    /// half its radius through its axis, at the run's ε. A pair on one axis is
    /// listed in circles whatever the apex's distance.
    ///
    /// Mutants, red: `Carrier::within_reach` unasked, asked of the pair on one
    /// axis, or asked of the region's centre alone.
    #[test]
    #[allow(clippy::unwrap_used, clippy::panic)]
    fn a_cone_past_the_rounding_reach_is_refused_by_its_sweep() {
        use geom_core::ladder::Refusal;

        use crate::intersect::APEX_PAST_REACH_RECOURSE;
        use crate::{SectionError, SectionRead};

        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let bound = band.rounding_reach().get();
        let region = ExtentBall::fixture(Point3::origin(), 2.5);
        let read = |apex: f64, axis: Vec3<f64>| {
            let cone = Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::new(0.0, 0.0, -apex), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle((1.0 / apex).atan()),
            ));
            let rod = Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_y()),
                radius: geom::Radius::fixture(0.5, tol),
            };
            crate::pair_section(&cone, &rod, Some(region), None::<geom_core::NoLane>, band)
        };
        let level = Vec3::unit_x();
        match read(0.9 * bound, level) {
            Ok(SectionRead::Built(_)) | Err(SectionError::Escalated(_)) => {}
            other => panic!("within the reach: {other:?}"),
        }
        match read(1.1 * bound, level) {
            Err(e @ SectionError::ApexPastReach { reach }) => {
                assert!((reach - bound).abs() <= 0.0, "{reach}");
                assert_eq!(e.refusal(), Ok(Refusal::Limit));
                assert!(e.to_string().ends_with(APEX_PAST_REACH_RECOURSE), "{e}");
            }
            other => panic!("past the reach: {other:?}"),
        }
        // A region centred on the apex holds places as far from it as its rim.
        let [near, far] = [0.9, 1.1].map(|share| {
            let apex = Point3::new(0.0, 0.0, -1.0);
            let cone = Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(0.7),
            ));
            let rod = Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), level, Vec3::unit_y()),
                radius: geom::Radius::fixture(0.5, tol),
            };
            let whole = ExtentBall::fixture(apex, share * bound);
            crate::pair_section(&cone, &rod, Some(whole), None::<geom_core::NoLane>, band)
        });
        assert!(
            !matches!(near, Err(SectionError::ApexPastReach { .. })),
            "{near:?}"
        );
        assert!(
            matches!(far, Err(SectionError::ApexPastReach { .. })),
            "{far:?}"
        );
        let coaxial = read(1.1 * bound, Vec3::unit_z());
        assert!(
            !matches!(coaxial, Err(SectionError::ApexPastReach { .. })),
            "{coaxial:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod whole_ball_rows {
    use geom::{Cone, ConeSlope, Frame, Radius, Surface};
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::pair_section::whole_section_ball;
    use crate::{ExtentBall, Reach};

    /// A frame at `at`, its axis leaned `lean` from `z` toward `x`.
    fn frame(at: [f64; 3], lean: f64) -> Frame<f64> {
        let (s, c) = lean.sin_cos();
        let [x, y, z] = at;
        let axis = Vec3::new(s, 0.0, c);
        Frame::new(Point3::new(x, y, z), axis, Vec3::unit_y())
    }

    fn cone(at: [f64; 3], lean: f64, half_angle: f64) -> Surface<f64> {
        let slope = ConeSlope::fixture_half_angle(half_angle);
        Surface::Cone(Cone::at_apex(frame(at, lean), slope))
    }

    fn rod(at: [f64; 3], lean: f64, radius: f64) -> Surface<f64> {
        let radius = Radius::fixture(radius, Tol::witness());
        Surface::Cylinder {
            frame: frame(at, lean),
            radius,
        }
    }

    /// The ball for the pair, read about the origin over a unit region.
    fn ball(a: &Surface<f64>, b: &Surface<f64>) -> Option<ExtentBall<f64>> {
        let about = Reach::Ball(ExtentBall::fixture(Point3::origin(), 1.0));
        let band = Band::linear(Tol::witness()).expect("the witness band");
        whole_section_ball(a, b, &about, band)
    }

    /// Every point where a ruling of `a` meets `b`: each surface's form is a
    /// quadratic along a line, read off three of its values.
    fn meetings(a: &Surface<f64>, b: &Surface<f64>) -> Vec<Point3<f64>> {
        let form = |p: Point3<f64>| match b {
            Surface::Cone(c) => {
                let w = p - c.apex();
                w.dot(c.axis()).powi(2) - c.slope().cos().powi(2) * w.norm_squared()
            }
            Surface::Cylinder { frame, radius } => {
                let w = p - frame.origin();
                w.cross(frame.axis()).norm_squared() - radius.get().powi(2)
            }
            _ => unreachable!("a cone or a rod"),
        };
        let ruling = |phi: f64| {
            let (s, c) = phi.sin_cos();
            match a {
                Surface::Cone(w) => {
                    let (sin, cos) = w.slope().sin_cos();
                    let f = w.held_frame();
                    let out = f.u_ref() * c + f.v_ref() * s;
                    (w.apex(), w.axis() * cos + out * sin)
                }
                Surface::Cylinder { frame, radius } => {
                    let out = frame.u_ref() * c + frame.v_ref() * s;
                    (frame.origin() + out * radius.get(), frame.axis())
                }
                _ => unreachable!("a cone or a rod"),
            }
        };
        let mut met = Vec::new();
        for k in 0..720 {
            let (from, way) = ruling(core::f64::consts::TAU * f64::from(k) / 720.0);
            let at = |t: f64| form(from + way * t);
            let (less, here, more) = (at(-1.0), at(0.0), at(1.0));
            let (q, l) = (0.5 * (more + less) - here, 0.5 * (more - less));
            let under = l * l - 4.0 * q * here;
            if under >= 0.0 {
                met.extend([1.0, -1.0].map(|s| from + way * ((s * under.sqrt() - l) / (2.0 * q))));
            }
        }
        met
    }

    /// **The ball holds every meeting of the two walls**, in either order,
    /// and is not many times too wide: rods crossing at a slant and off each
    /// other, a slender cone through a rod with its apex far off, a rod
    /// inside a wide cone's opening, and two cones, side by side and one
    /// opening inside the other. Red where the angle between the walls'
    /// rulings leaves out a cone's own, or the partner's radius is left out.
    #[test]
    fn a_ball_holds_the_whole_section_of_two_ruled_walls() {
        for (label, a, b) in [
            (
                "rods",
                rod([0.0; 3], 0.0, 1.0),
                rod([0.0, 0.6, 0.0], 0.25, 0.3),
            ),
            (
                "a slender cone",
                cone([-6.0, 0.2, -9.0], 0.5, 0.04),
                rod([0.0; 3], 0.0, 1.0),
            ),
            (
                "a leaned cone",
                cone([0.0; 3], 0.0, 0.3),
                rod([0.4, 0.1, 0.0], 0.5, 0.5),
            ),
            (
                "a rod in a wide cone",
                cone([0.0; 3], 0.0, 0.7),
                rod([0.3, 0.2, 0.0], 0.3, 0.4),
            ),
            (
                "two cones",
                cone([0.0; 3], 0.0, 0.2),
                cone([1.0, 0.3, 0.5], 1.1, 0.4),
            ),
            (
                "a cone in a cone",
                cone([0.0; 3], 0.0, 0.9),
                cone([0.2, 0.1, 0.5], 0.2, 0.3),
            ),
        ] {
            let met = meetings(&a, &b);
            assert!(met.len() > 20, "{label}: the walls meet");
            for (a, b) in [(&a, &b), (&b, &a)] {
                let ball = ball(a, b).unwrap_or_else(|| panic!("{label}: it is bounded"));
                let far = met
                    .iter()
                    .map(|p| p.distance(ball.center()))
                    .fold(0.0, f64::max);
                let held = ball.radius() / 1.25;
                assert!(far <= held, "{label}: a meeting {far} off, held to {held}");
                assert!(held < 12.0 * far, "{label}: {held} about {far}");
            }
        }
    }

    /// **Walls that share a ruling's direction have no such ball**, nor does
    /// a pair with a plane, whose section is a closed form.
    #[test]
    fn a_section_that_runs_off_has_no_ball() {
        let still = [0.0; 3];
        for (label, a, b) in [
            (
                "parallel rods",
                rod(still, 0.2, 1.0),
                rod([0.5, 0.0, 0.0], 0.2, 0.7),
            ),
            (
                "a rod along a ruling",
                cone(still, 0.0, 0.3),
                rod([0.1, 0.2, 0.0], 0.3, 0.5),
            ),
            (
                "two cones that share one",
                cone(still, 0.0, 0.3),
                cone([1.0, 0.0, 0.0], 0.5, 0.2),
            ),
            (
                "cones that cross twice",
                cone(still, 0.0, 0.4),
                cone([1.0, 0.0, 0.0], 0.3, 0.4),
            ),
            (
                "a flat wall",
                rod(still, 0.0, 1.0),
                Surface::Plane {
                    frame: frame(still, 0.4),
                },
            ),
        ] {
            assert!(ball(&a, &b).is_none(), "{label}");
            assert!(ball(&b, &a).is_none(), "{label}, turned round");
        }
    }
}
