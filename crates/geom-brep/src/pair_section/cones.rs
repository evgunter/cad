//! **A cone against a cylinder of either kind, another cone or a sphere on the
//! section value** (C5): the pose decided once on closed-form margins
//! over the region its reader hands (a sphere's pair over the sphere's own
//! ball, which holds its whole section, cut by that region where it is a
//! cover), and the section's components the ruling sweep along the cone's
//! rulings counts and cuts by that region, save a coaxial cylinder's or
//! cone's circles, which the closed form lists whole, save one the region
//! is decided clear of along the cone's axis or whose ball lies outside
//! the region.
//!
//! **The region** (C3, [`Over`]). The section table hands the region the
//! pair's own faces can share, as a cover ([`Reach::Region`],
//! [`super::pair_section_over`]), and the pose reads it as plane × cone
//! does: every clause is levered at the cover's own reach from its pivot,
//! and the sweep and its march are cut by the cover's window along the
//! ruled cone's axis from its apex, at the ends that bound it toward the
//! apex, together with the cover's ball ([`ruling::Window`],
//! [`Over::window`]), so a sheet on the far nappe of a cone whose face
//! holds one nappe, or beside an apex no face reaches, is no section of
//! the pair's. The apex's form is read wherever that domain is not decided
//! to exclude the apex ([`ConeStance::Clear`] where it is: a frustum's
//! virtual apex, which no face reaches), on the same measure that cuts it.
//! The window's end away from the apex, where the faces end, is left to
//! the ball. At a node at the apex, whose arcs leave it on both nappes and
//! whose window's end on the apex's side stands within the band of it, the
//! sheet is cut by the ball alone. A caller with a ball ([`Reach::Ball`],
//! [`super::pair_section`]) reads the ball for all of it, with no window,
//! and reads the apex's form wherever its margin reads zero, as before a
//! cover was read.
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
use super::ruling::{self, End, Form, FormKind, RuledCone, RulingRead, Swept, Window};
use super::{
    ClassCarrier, Coincident, ComponentEnds, ComponentShape, Components, NoCarrier, NodeEnd,
    NodeEnds, NodeLine, PairPose, PairSection, PairSide, RaySense, SectionComponent,
    SectionDecision, SectionNode, ZeroVerdict, node_joined,
};
use crate::aperture::decided_open;
use crate::intersect::SectionError;
use crate::{ExtentBall, Reach, SectionDomain};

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
    /// On it, where the sweep's domain, the ball and the cover's window
    /// along the axis, is decided to exclude the apex
    /// ([`Over::excludes_apex`]): no face of the pair reaches it (a
    /// frustum's), so its form is not read (C3). The sweep divides the
    /// apex root out as at a node or a touch, and lists nothing at the
    /// apex: no node, nor any point of the apex.
    Clear,
}

/// **The region a cone pair's pose is read over** (C3): the ball its
/// clauses are levered across, the ball its sweep cuts the section by and
/// its march ends at (its domain: that ball, or a wider one,
/// [`crate::section_domain`]), and, where its reader
/// holds the region the pair's own faces can share
/// ([`Reach::Region`], [`super::pair_section_over`]), that cover, read as
/// plane × cone reads it. Each clause is levered at the cover's own
/// reach from its pivot ([`Self::lever_from`]: the lesser of the ball's
/// and the cover's), the sweep is cut by the cover's window along the
/// ruled cone's axis from its apex with the ball ([`Self::window`],
/// [`ruling::Window`]), and the apex's form is read wherever that domain
/// is not decided to exclude the apex ([`Self::excludes_apex`]). Over a
/// ball alone every reading is the ball's, as before a cover was read.
#[derive(Clone, Debug)]
pub(crate) struct Over<T: Real> {
    ball: ExtentBall<T>,
    /// The ball the section is listed over.
    domain: SectionDomain<T>,
    /// The cover, as a [`Reach::Region`].
    cover: Option<Reach<T>>,
}

impl<T: Decide> Over<T> {
    /// Over `reach`: a ball's own, or a cover with its ball
    /// ([`Reach::ball`]), the section listed over `domain`.
    fn of(reach: &Reach<T>, domain: SectionDomain<T>) -> Self {
        Self {
            ball: reach.ball(),
            domain,
            cover: (matches!(reach, Reach::Region(_)) && !crate::lane_mutant("cover-as-ball"))
                .then(|| reach.clone()),
        }
    }

    /// Over the ball `ball`, cut by `reach` where its reader holds a cover
    /// there: a sphere's pose, read over its own ball.
    fn cut(ball: ExtentBall<T>, reach: Option<&Reach<T>>) -> Self {
        Self {
            ball,
            domain: ball.into(),
            cover: reach
                .filter(|r| matches!(r, Reach::Region(_)) && !crate::lane_mutant("cover-as-ball"))
                .cloned(),
        }
    }

    /// **The lever a reading pinned at `pivot` is metered at**: the
    /// ball's farthest reach from it, or the cover's where that is less.
    fn lever_from(&self, pivot: Point3<T>) -> geom_core::Lever<T> {
        let ball = self.ball.lever_from(pivot);
        self.cover
            .as_ref()
            .map_or(ball, |c| ball.min(c.lever_from(pivot)))
    }

    /// [`Self::lever_from`], doubled ([`ExtentBall::twice_lever_from`]).
    fn twice_lever_from(&self, pivot: Point3<T>) -> geom_core::Lever<T> {
        let ball = self.ball.twice_lever_from(pivot);
        self.cover
            .as_ref()
            .map_or(ball, |c| ball.min(c.twice_lever_from(pivot)))
    }

    /// How far the region reaches from `pivot` along `dir`: the ball's
    /// range, met with the cover's where there is one.
    fn range_along(&self, pivot: Point3<T>, dir: Vec3<T>) -> (T, T) {
        let (lo, hi) = self.ball.range_along(pivot, dir);
        self.cover.as_ref().map_or((lo, hi), |c| {
            let (a, b) = c.range_along(pivot, dir);
            (lo.max(a), hi.min(b))
        })
    }

    /// **Whether the sweep's domain is decided to exclude the ruled cone's
    /// `apex`** (its `axis` unit), read on the measure that cuts the domain
    /// ([`Self::window`]): where a cover is held, its ball is decided clear
    /// of the apex, or the cover's window along the axis has an end the apex
    /// stands past ([`Self::stations`]). Then no face of the pair reaches the
    /// apex and the sweep reads no point of it, so its form is not read
    /// ([`ConeStance::Clear`]). A cover clear of the apex in space whose
    /// window along the axis still reaches it is not read so: the apex lies
    /// inside the domain, and its form is read as over a ball. Over a ball
    /// alone, false: the apex's form is read wherever its margin reads zero,
    /// as it was before a cover was read. A choice of listing
    /// ([`super::SectionChoice::Listing`]).
    fn excludes_apex(&self, apex: Point3<T>, axis: Vec3<T>, band: Band) -> bool {
        let outside = || {
            super::cylinders::placement(super::cylinders::Occupant::point(apex), self.domain, band)
                == RegionPlacement::Outside
        };
        if crate::lane_mutant("apex-regardless") {
            return self.cover.is_some() && outside();
        }
        if crate::lane_mutant("stance-by-nearest") {
            if outside() {
                return true;
            }
            let Some(Reach::Region(cover)) = &self.cover else {
                return false;
            };
            let near = cover.nearest_from(&geom::cover::Site::Point(apex));
            return super::SectionChoice::Listing.by_length(near, band)
                == geom_core::k_stats::Pick::Positive;
        }
        if self.cover.is_none() {
            return false;
        }
        let point = super::cylinders::Occupant::point(apex);
        super::cylinders::placement(point, self.domain, band) == RegionPlacement::Outside
            || self
                .stations(apex, axis, band)
                .is_some_and(|[lo, hi]| lo.apex_past || hi.apex_past)
    }

    /// **The cover's window along a cone's `axis` (unit) from its `apex`**,
    /// `[lo, hi]` in stations from the apex, each end read against the apex
    /// ([`Station`]): `None` over a ball alone.
    fn stations(&self, apex: Point3<T>, axis: Vec3<T>, band: Band) -> Option<[Station<T>; 2]> {
        use geom_core::k_stats::Pick;
        let Some(Reach::Region(cover)) = &self.cover else {
            return None;
        };
        let (lo, hi) = cover.range_along(apex, axis);
        let reach = at_apex_reach::<T>(band);
        let choice = super::SectionChoice::Listing;
        let station = |at: T, toward_apex: T| Station {
            at,
            apex_past: choice.by_length(toward_apex, band) == Pick::Positive,
            at_apex: choice.by_length(at.abs() - reach, band) != Pick::Positive,
        };
        Some([station(lo, lo), station(hi, T::zero() - hi)])
    }

    /// **The cover's window along a cone's `axis` (unit) from its `apex`,
    /// at the ends that bound it toward the apex**, which cut the cone's
    /// sweep with the ball ([`ruling::Window`]): `None` over a ball alone,
    /// or where neither end does. Of the window's ends ([`Self::stations`]),
    /// one is applied where it stands
    ///
    /// - with the apex past it (`lo` decided positive, or `hi` decided
    ///   negative: a frustum's faces, clear of the apex), so the apex and
    ///   what lies past it is not read ([`Self::excludes_apex`]);
    /// - within [`at_apex_reach`] of the apex, as the end of a cover padded
    ///   by the band does where its faces reach the apex: past it lies the
    ///   far nappe (or, both ends so, the pair's faces meet at the apex
    ///   alone), which no face reaches.
    ///
    /// An end the apex does not stand past, away from it, is where the
    /// faces end away from the apex, within the band: it is left to the
    /// ball, as over a ball. Cut there, every arc that crosses that rim
    /// would end within the band of it, and a crossing tangency beside the
    /// rim would leave its arc no room past the node's cube (the march
    /// refuses its seed there, `SsiError::SeedInNode`).
    fn window(&self, apex: Point3<T>, axis: Vec3<T>, band: Band) -> Option<Window<T>> {
        let [lo, hi] = self.stations(apex, axis, band)?;
        let applied = |s: Station<T>| {
            if crate::lane_mutant("window-both-ends") {
                return Some(s.at);
            }
            if s.apex_past && crate::lane_mutant("near-halved") {
                return Some(s.at * T::from_f64(0.5));
            }
            (s.apex_past || s.at_apex).then_some(s.at)
        };
        let (lo, hi) = (
            applied(lo).filter(|_| !(lo.apex_past && crate::lane_mutant("lo-dropped"))),
            applied(hi).filter(|_| !(hi.apex_past && crate::lane_mutant("hi-dropped"))),
        );
        (lo.is_some() || hi.is_some()).then_some(Window {
            at: apex,
            dir: axis,
            lo,
            hi,
        })
    }

    /// The region as a [`Reach`]: the cover where there is one, else the
    /// ball.
    fn reach(&self) -> Reach<T> {
        self.cover.clone().unwrap_or(Reach::Ball(self.ball))
    }
}

/// **How far from a cone's apex a cover's window end is read as at the
/// apex** ([`Over::window`]): twice the band's escalation edge. A pair's
/// cover is its faces' covers met and padded by the section table's door
/// (`topo`'s `sweep_pad_width`, the escalation edge and two of the band's
/// zeros), so where the faces reach the apex the window's end stands up to
/// that pad past it; the reach holds the pad with the band's zero `K − 2`
/// times over (`K` above `geom_core::tolerance::K_FLOOR`, two). `topo`'s row
/// `boxes::sphere_rect_rows::a_cone_windows_apex_reach_holds_the_doors_pad` holds the
/// two in step.
pub fn cone_window_apex_reach(band: Band) -> geom_core::BandWidth {
    band.escalate_width().times(geom_core::lit!(2.0))
}

fn at_apex_reach<T: Real>(band: Band) -> T {
    cone_window_apex_reach(band).at::<T>()
}

/// **One end of a cover's window along a cone's axis**, in stations from
/// the apex ([`Over::stations`]): whether the apex stands past it (decided
/// so: a frustum's faces), and whether it stands within
/// [`cone_window_apex_reach`] of the apex.
#[derive(Clone, Copy, Debug)]
struct Station<T: Real> {
    at: T,
    apex_past: bool,
    at_apex: bool,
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
    over: Over<T>,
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
    region: &Over<T>,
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

/// The cone's rulings against `partner`, the ruling angle from the
/// cone's own seam.
fn ruled<T: Decide>(
    cone: Carrier<T>,
    partner: Form<T>,
    region: &Over<T>,
    band: Band,
) -> RuledCone<T> {
    RuledCone {
        apex: cone.apex,
        axis: cone.axis,
        n: cone.seam,
        m: cone.axis.cross(cone.seam),
        sc: cone.sc,
        partner,
        lever: region.lever_from(cone.apex),
        window: region
            .window(cone.apex, cone.axis, band)
            .filter(|_| !crate::lane_mutant("no-window-sweep")),
    }
}

/// **The partner's unit normal at the ruled cone's apex, outward**: from
/// the cylinder's axis, or away from the partner cone's solid (the
/// gradient of `−q`, `q` the partner's form).
fn normal_at<T: Real>(ruled: &RuledCone<T>) -> Vec3<T> {
    let Form { at, d, .. } = ruled.partner;
    let w = ruled.apex - at;
    match ruled.partner.kind {
        FormKind::Sphere(_) => w.normalize(),
        FormKind::Cylinder(_) => (w - d * w.dot(d)).normalize(),
        FormKind::Cone(slope) => (w * slope.squares().1 - d * d.dot(w)).normalize(),
        FormKind::Elliptic(oval) => oval.half_gradient(w).normalize(),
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
    let over = Over::of(&Reach::Ball(region), region.into());
    let (Some(one), Some(two)) = (carrier(a, &over, band)?, carrier(b, &over, band)?) else {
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
        Self::decide_over(a, b, &Reach::Ball(region), region.into(), band)
    }

    /// **[`Self::decide`] over the region its reader holds** ([`Reach`]):
    /// a ball, or the cover of where the pair's own faces can share
    /// ([`super::pair_section_over`]), read as [`Over`] reads it, the
    /// section listed over `domain` ([`crate::section_domain`]).
    ///
    /// # Errors
    ///
    /// As [`Self::decide`].
    pub(crate) fn decide_over(
        a: &Surface<T>,
        b: &Surface<T>,
        region: &Reach<T>,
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
        Some(Self::decide_read(a, b, Over::of(region, domain), band))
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
        Self::decide_sphere_over(a, b, None, band)
    }

    /// **[`Self::decide_sphere`], cut by the region its reader holds**
    /// where that is a cover ([`Reach::Region`], [`Over::cut`]): the
    /// sphere's own ball still holds the whole section, and the cover
    /// levers each clause where its reach is the less, holds the apex,
    /// and cuts the sweep by its window along the cone's axis. A ball, or
    /// none, reads as [`Self::decide_sphere`].
    ///
    /// # Errors
    ///
    /// As [`Self::decide`].
    pub fn decide_sphere_over(
        a: &Surface<T>,
        b: &Surface<T>,
        region: Option<&Reach<T>>,
        band: Band,
    ) -> Option<Result<ConeRead<T>, SectionError>> {
        let (sphere, radius) = match (a, b) {
            (Surface::Cone(_), &Surface::Sphere { radius, .. }) => (b, radius),
            (&Surface::Sphere { radius, .. }, Surface::Cone(_)) => (a, radius),
            _ => return None,
        };
        let ball = super::sphere_sweep_ball(sphere, radius.get(), band);
        Some(Self::decide_read(
            a,
            b,
            Over::cut(
                ball,
                region.filter(|_| !crate::lane_mutant("cone-sphere-ball")),
            ),
            band,
        ))
    }

    fn decide_read(
        a: &Surface<T>,
        b: &Surface<T>,
        region: Over<T>,
        band: Band,
    ) -> Result<ConeRead<T>, SectionError> {
        let (one, two) = (carrier(a, &region, band)?, carrier(b, &region, band)?);
        let sphere_door = |cone| ConeRead::Elsewhere(super::ClosedDoor::ConeSphereCoaxial { cone });
        let mut tangent = None;
        let mut circles = None;
        let mut sphere = |cone, s: &Surface<T>| -> Result<_, SectionError> {
            match Self::against_sphere(cone, s, &region, band)? {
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
                circles = Self::coaxial_wall(a, b, &region, band)?;
                (true, Self::against_wall(cone, b, &region, band)?)
            }
            (None, Some(cone)) => {
                circles = Self::coaxial_wall(b, a, &region, band)?;
                (false, Self::against_wall(cone, a, &region, band)?)
            }
            (Some(one), Some(two)) => match Self::against_cone(one, two, &region, band)? {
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
        // The apex's form is read only where the sweep's domain may hold
        // the apex (C3): where it excludes the apex, no face of the pair
        // reaches it, and the sweep reads no point of it.
        let stance = match apex.sign {
            Sign::Positive | Sign::Negative => ConeStance::Sheets,
            Sign::Zero if region.excludes_apex(ruled.apex, ruled.axis, band) => ConeStance::Clear,
            Sign::Zero => Self::apex_stance(&ruled, &region, band)?,
        };
        // A node's arcs leave the apex on both nappes, and the window's end
        // on the apex's side stands within the band of it wherever the
        // region holds the apex: cut there, every pass through the node
        // would lie on the domain's boundary. So at a node the sheet is
        // cut by the ball alone, as over a ball. A touch's sheet passes
        // clear of the apex, and keeps the window.
        let mut ruled = ruled;
        if matches!(stance, ConeStance::Node { .. }) && !crate::lane_mutant("node-keeps-window") {
            ruled.window = None;
        }
        Ok(ConeRead::Pose(Self {
            first: a.clone(),
            second: b.clone(),
            ruled_first,
            ruled,
            over: region,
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
        region: &Over<T>,
        band: Band,
    ) -> Result<Option<Vec<geom::Curve3<T>>>, SectionError> {
        // An elliptic wall shares no circle with a cone on its axis, whose
        // rulings the sweep reads as any other's.
        if matches!(wall, Surface::EllipticCylinder { .. }) {
            return Ok(None);
        }
        match crate::intersect::cone_cylinder_section_over(cone, wall, &region.reach(), band) {
            Ok(crate::intersect::ConeCylinderSection::CoaxialCircles(circles)) => Ok(Some(
                circles
                    .into_iter()
                    .filter(|circle| {
                        super::locus_listed(
                            Some(region.ball),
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
        region: &Over<T>,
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
        let ruled = ruled(cone, Form::sphere(c, cone.axis, radius.get()), region, band);
        let apex = read(
            ConeDecision::ApexOnPartner,
            Margin::of(ruled.partner_residual(ruled.apex)),
            band,
        )?;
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
    /// margin. The wall's axis is read from the apex's foot on it, a point
    /// the geometry fixes, so the read does not move with where the wall's
    /// frame stands along its axis. The foot itself is computed from the
    /// frame's origin, and carries that origin's rounding off an oblique
    /// axis, of the size of its distance from the apex: that slack is
    /// charged wherever `u` enters ([`Form::with_slack`]).
    fn against_wall(
        cone: Carrier<T>,
        wall: &Surface<T>,
        region: &Over<T>,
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
        let axis = geom::Line {
            origin: o + d * d.dot(cone.apex - o),
            dir: frame.axis_unit(),
        };
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let slack =
            geom_core::rounding_charge((o - Point3::origin()).norm() + (cone.apex - o).norm());
        let form = match *wall {
            Surface::EllipticCylinder { section, .. } => {
                Form::elliptic(axis.origin, &frame, section)
            }
            Surface::Cylinder { radius, .. } => Form::cylinder(axis, radius.get()),
            _ => unreachable!("read as a cylinder of either kind above"),
        };
        let ruled = ruled(cone, form.with_slack(slack), region, band);
        let apex = read(
            ConeDecision::ApexOnPartner,
            Margin::of(ruled.partner_residual(ruled.apex)),
            band,
        )?;
        Ok((ruled, apex))
    }

    /// **Two cones' ruled side**: the door where the value does not
    /// sweep the pose ([`ConeRead::Elsewhere`]: through one apex, or of one
    /// aperture on parallel axes); else which is ruled, the first unless
    /// only the second's apex lies on the other, and, for two apertures on
    /// one axis, the circles they meet in ([`coaxial_cone_circles`]).
    fn against_cone(
        one: Carrier<T>,
        two: Carrier<T>,
        region: &Over<T>,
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
        let form = |c: Carrier<T>| {
            Form::cone(
                geom::Line {
                    origin: c.apex,
                    // The cone's frame axis, its witness.
                    dir: c.axis_unit,
                },
                c.slope,
            )
        };
        let (on_two, on_one) = (
            ruled(one, form(two), region, band),
            ruled(two, form(one), region, band),
        );
        let first_on = read(
            ConeDecision::ApexOnPartner,
            Margin::of(on_two.partner_residual(one.apex)),
            band,
        )?;
        let second_on = read(
            ConeDecision::PartnerApexOnCone,
            Margin::of(on_one.partner_residual(two.apex)),
            band,
        )?;
        let side = match (first_on.sign, second_on.sign) {
            (Sign::Zero, Sign::Zero) => {
                return Err(SectionError::Pinched {
                    predicate: ConeDecision::PartnerApexOnCone.erased(),
                });
            }
            (_, Sign::Zero) => (false, on_one, second_on),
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
        region: &Over<T>,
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
    /// levered at, with the cover where the pose was read over one.
    pub fn region(&self) -> ExtentBall<T> {
        self.over.ball
    }

    /// **The window that cuts the sweep with the ball**, where the pose
    /// was read over a cover: the cover's window along the ruled cone's
    /// axis from its apex ([`ruling::Window`]); `None` over a ball, and
    /// at a node at the apex, whose arcs leave it on both nappes.
    pub(crate) fn window(&self) -> Option<Window<T>> {
        self.ruled.window
    }

    /// **The ball the section is listed over**, which the sweep cuts it by
    /// and the march ends at: the region, or a wider one
    /// ([`crate::section_domain`]).
    pub fn domain(&self) -> SectionDomain<T> {
        self.over.domain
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
    /// **The partner's residual at `p`, in metres**: its distance from
    /// the cylinder's axis less the radius, its signed distance from
    /// the partner's double cone ([`crate::cone_elevation`]), or an elliptic
    /// wall's floor on it.
    pub(crate) fn partner_residual(&self, p: Point3<T>) -> T {
        let Form { at, d, .. } = self.partner;
        match self.partner.kind {
            FormKind::Sphere(r) => (p - at).norm() - r,
            // `d` is the partner line's own unit direction, as `Form`
            // took it ([`Form::cylinder`]).
            FormKind::Cylinder(r) => {
                geom::Line {
                    origin: at,
                    dir: geom_core::UnitVec3::along(d),
                }
                .distance(p)
                    - r
            }
            FormKind::Cone(slope) => {
                let axis = geom::Line {
                    origin: at,
                    dir: geom_core::UnitVec3::along(d),
                };
                crate::implicit::elevation_from_apex(axis, slope, None, p)
            }
            FormKind::Elliptic(oval) => oval.residual(p - at),
        }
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
    region: &Over<T>,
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
        if super::locus_listed(Some(region.ball), ball, band) {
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
    let apex = pose.ruled.apex.projected();
    let mut decided = Vec::new();
    let mut listed = Vec::new();
    let within = pose.over.domain.projected();
    let window = pose.ruled.window.map(|w| w.projected());
    // Inside the domain the sweep reads, its ball and its window: where a
    // point it finds (a touch, the apex's passes) stands among the arcs it
    // lists.
    let held = |p: Point3<T::Value>| {
        super::cylinders::placement(super::cylinders::Occupant::point(p), within, band)
            != RegionPlacement::Outside
            && window.is_none_or(|w| {
                super::SectionChoice::Listing.by_length(w.past_point(p), band)
                    != geom_core::k_stats::Pick::Positive
            })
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
        ConeStance::Node { .. } | ConeStance::Touch { .. } | ConeStance::Clear => {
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
            // An apex the region stands clear of is no point of the
            // section's there (`ConeStance::Clear`), and its sheet passes
            // no node: the count above holds it to none.
            if matches!(pose.stance, ConeStance::Touch { .. }) && held(apex) {
                listed.push(point(apex, NoCarrier::ApexTouch));
            }
            let found = match pose.stance {
                ConeStance::Node { normal, rulings } => Found::Apex { normal, rulings },
                // A touch's sheet passes no node: the count above holds it
                // to none.
                ConeStance::Touch { .. } | ConeStance::Clear | ConeStance::Sheets => {
                    Found::Crossings
                }
            };
            unclaimed = divided.unclaimed;
            (divided.arcs, found)
        }
    };
    let partner_arm = match partner {
        Surface::Cylinder { .. } | Surface::Sphere { .. } => crate::uniform_curvature_arm(partner),
        Surface::EllipticCylinder { section, .. } => crate::curvature_arm::section_arm(*section),
        _ => pose.over.lever_from(pose.ruled.partner.at),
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
        // The sphere's own ball holds its whole section: a cut end is the
        // window's, where the pose was read over a cover, and none else.
        if pose.sphere().is_some() && pose.ruled.window.is_none() && arc.cut_ends().is_some() {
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

    /// **A wall framed far along its axis is charged its foot's rounding**, an
    /// elliptic one as a round one is.
    ///
    /// Mutant, red: the elliptic wall's form left with no slack.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_far_frame_is_charged_on_either_wall() {
        let tol = Tol::witness();
        let axis = Vec3::new(0.3, 0.1, 1.0).normalize();
        let far = Point3::origin() + axis * 1e6;
        let frame = geom::Frame::new(far, axis, Vec3::new(1.0, 0.4, 0.0));
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::new(0.1, -1.5, 0.1), Vec3::unit_y(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.1),
        ));
        let ball = ExtentBall::fixture(Point3::origin(), 2.5);
        let region = super::Over::of(&crate::Reach::Ball(ball), ball.into());
        let band = Band::linear(tol).unwrap();
        let cone = super::carrier(&cone, &region, band).unwrap().unwrap();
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
            let (ruled, _) = ConeRuledPose::against_wall(cone, &wall, &region, band).unwrap();
            let charged = ruled.partner.slack;
            assert!(charged > 1e-10, "{wall:?}: {charged:e}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod cover_rows {
    use geom::Surface;
    use geom::cover::Cover;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::super::{ClassCarrier, ComponentShape, Components, NoCarrier};
    use super::{ConeRead, ConeRuledPose, ConeStance, cone_ruled};
    use crate::ExtentBall;
    use crate::extent::Reach;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The cone of half-angle 0.4 about `+z`, its apex at the origin.
    fn cone() -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.4),
        ))
    }

    /// The wall of radius `r` along `y` about `(x, 0, z)`.
    fn wall(x: f64, z: f64, r: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(x, 0.0, z), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, Tol::witness()),
        }
    }

    /// A cone face's stand-in cover, from `z = lo` to `z = hi` along the
    /// axis with a bar of half-width `w` across at `hi`, widened as the
    /// section table's door widens a pair's region, by the band's
    /// escalation edge and two of its zeros: its window along the axis is
    /// `[lo, hi]` so widened, and its ball reaches below `lo`.
    fn face(lo: f64, hi: f64, w: f64) -> Cover<f64> {
        let axis = Cover::segment(Point3::new(0.0, 0.0, lo), Point3::new(0.0, 0.0, hi)).unwrap();
        let bar = Cover::segment(Point3::new(-w, 0.0, hi), Point3::new(w, 0.0, hi)).unwrap();
        let band = band();
        axis.hull(bar)
            .within(band.escalate() + 2.0 * band.zero_width().at::<f64>())
    }

    fn pose(reach: &Reach<f64>, partner: &Surface<f64>) -> ConeRuledPose<f64> {
        match ConeRuledPose::decide_over(&cone(), partner, reach, reach.ball().into(), band()) {
            Some(Ok(ConeRead::Pose(pose))) => pose,
            other => panic!("a cone × wall pose: {other:?}"),
        }
    }

    /// **The cover's window along the cone's axis cuts the far nappe's
    /// sheet**: a wall of radius `½` under the apex, its top ruling through
    /// it, touches the near nappe at the apex alone and meets the far one in
    /// a loop, round `z ≈ −0.85`. A face's cover over `z ∈ [0, 1]` with a bar
    /// of half-width 2 holds the apex, and its ball (centre `z = ½`, radius
    /// past 2) holds that loop: read over the cover the section is the apex
    /// touch alone; over the cover's ball it is the touch and the loop.
    /// Red where the cover is read as its ball, or the window cuts no sheet.
    #[test]
    fn a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
        let cover = face(0.0, 1.0, 2.0);
        let rod = wall(0.0, -0.5, 0.5);
        let ball = ExtentBall::of_cover(&cover);
        assert!(
            ball.stand_off(Point3::new(0.36, 0.0, -0.85)) < -0.1,
            "the cover's ball holds the far loop: {ball:?}"
        );
        for (over, reach, loops) in [
            ("the cover", Reach::Region(cover.clone()), 0),
            ("its ball", Reach::Ball(ball), 1),
        ] {
            let pose = pose(&reach, &rod);
            assert!(
                matches!(pose.stance(), ConeStance::Touch { .. }),
                "{over}: the apex touches the wall: {:?}",
                pose.stance()
            );
            let section = cone_ruled(pose, band()).unwrap();
            let Components::Counted(listed) = section.components() else {
                panic!("{over}: the sweep counts its components");
            };
            let touches = listed
                .iter()
                .filter(|c| {
                    c.shape == ComponentShape::Point
                        && matches!(c.carrier, ClassCarrier::Unminted(NoCarrier::ApexTouch))
                })
                .count();
            let found = listed
                .iter()
                .filter(|c| c.shape == ComponentShape::Loop)
                .count();
            assert_eq!(
                (touches, found, listed.len()),
                (1, loops, 1 + loops),
                "{over}: the apex touch and {loops} loop(s): {listed:?}"
            );
        }
    }

    /// **An apex the cover stands clear of is not read**: a wall of radius
    /// `√½` about `(½, 0, ½)` runs through the apex, its tangent plane there
    /// tipped `45°` off the axis, so the cone's form on it is definite: a
    /// touch over a ball that holds the apex. A frustum's cover over
    /// `z ∈ [1, 2]` with a bar of half-width `2.5` stands clear of the apex
    /// while its ball holds it, and over the cover the pose is
    /// `ConeStance::Clear`, its section listing nothing at the apex and its
    /// arcs cut by the window's end toward the apex, the cover's own start
    /// (`Over::window`): the window's `lo` stands at `1` less the door's
    /// pad (within a thousandth of `1` at every ε), not halfway to the
    /// apex. Red where the apex's form is read
    /// whatever the cover, or the window's near end is moved toward the
    /// apex.
    #[test]
    fn an_apex_the_cover_stands_clear_of_is_not_read() {
        let cover = face(1.0, 2.0, 2.5);
        let rod = wall(0.5, 0.5, 0.5f64.sqrt());
        assert!(
            ExtentBall::of_cover(&cover).stand_off(Point3::origin()) < -0.1,
            "the cover's ball holds the apex"
        );
        let clear = pose(&Reach::Region(cover.clone()), &rod);
        assert!(
            matches!(clear.stance(), ConeStance::Clear),
            "the cover: {:?}",
            clear.stance()
        );
        let lo = clear.window().and_then(|w| w.lo);
        assert!(
            lo.is_some_and(|lo| (lo - 1.0).abs() < 1e-3),
            "the cover cuts the sweep at its own start: {lo:?}"
        );
        let held = pose(
            &Reach::Ball(ExtentBall::fixture(Point3::origin(), 3.0)),
            &rod,
        );
        assert!(
            matches!(held.stance(), ConeStance::Touch { .. }),
            "a ball holding the apex: {:?}",
            held.stance()
        );
        let section = cone_ruled(clear, band()).unwrap();
        assert!(section.nodes().is_empty(), "no node: {:?}", section.nodes());
        let Components::Counted(listed) = section.components() else {
            panic!("the sweep counts its components");
        };
        assert!(
            !listed.is_empty()
                && listed.iter().all(|c| {
                    c.shape != ComponentShape::Point && c.witness.is_some_and(|w| w.z >= 0.99)
                }),
            "the arcs past the window's end, none at the apex: {listed:?}"
        );
    }

    /// **A cover clear of the apex in space whose window along the axis
    /// reaches it reads the apex's form**: the meet of a cone face reaching
    /// its apex and a partner face ending beside it, stood in for by a
    /// segment along the axis `0.3` off it (along `y`) with a bar across at
    /// `z = 1`. Its nearest from the apex is `0.3` less the door's pad, but
    /// its window along the axis starts within the pad of the apex, so the
    /// sweep's domain holds the apex. A wall of radius `½` about `(½, 0, 0)`
    /// runs through the apex, its tangent plane there the one through the
    /// axis: a node. Read over the cover the pose is that node, as over its
    /// ball, the window dropped, and the section builds with the node.
    /// Red where the stance is read on the cover's nearest from the apex
    /// (it reads `ConeStance::Clear`, and the divided sweep escalates with
    /// the apex inside its domain, `RulingRead::BranchStraddle`).
    #[test]
    fn a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
        let beside = {
            let axis =
                Cover::segment(Point3::new(0.0, 0.3, 0.0), Point3::new(0.0, 0.3, 1.0)).unwrap();
            let bar =
                Cover::segment(Point3::new(-2.0, 0.3, 1.0), Point3::new(2.0, 0.3, 1.0)).unwrap();
            let band = band();
            axis.hull(bar)
                .within(band.escalate() + 2.0 * band.zero_width().at::<f64>())
        };
        let near = beside.nearest_from(&geom::cover::Site::Point(Point3::origin()));
        assert!(
            near > 0.29,
            "the cover stands clear of the apex in space: {near}"
        );
        let rod = wall(0.5, 0.0, 0.5);
        let ball = ExtentBall::of_cover(&beside);
        for (over, reach) in [
            ("the cover", Reach::Region(beside.clone())),
            ("its ball", Reach::Ball(ball)),
        ] {
            let pose = pose(&reach, &rod);
            assert!(
                matches!(pose.stance(), ConeStance::Node { .. }) && pose.window().is_none(),
                "{over}: a node at the apex, cut by the ball: {:?}, {:?}",
                pose.stance(),
                pose.window()
            );
            let section = cone_ruled(pose, band());
            assert!(
                section.as_ref().is_ok_and(|s| !s.nodes().is_empty()),
                "{over}: the section builds with its node: {section:?}"
            );
        }
    }

    #[cfg(test)]
    #[allow(non_snake_case)]
    mod lane_mut {
        #[test]
        fn mut__none__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__none__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__none__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__cone_ruled_operation__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("cone-ruled-operation");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__cone_ruled_operation__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("cone-ruled-operation");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__cone_ruled_operation__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node()
         {
            crate::set_lane_mutant("cone-ruled-operation");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__cone_sphere_ball__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("cone-sphere-ball");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__cone_sphere_ball__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("cone-sphere-ball");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__cone_sphere_ball__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("cone-sphere-ball");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__cover_as_ball__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("cover-as-ball");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__cover_as_ball__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("cover-as-ball");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__cover_as_ball__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("cover-as-ball");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__apex_regardless__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("apex-regardless");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__apex_regardless__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("apex-regardless");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__apex_regardless__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("apex-regardless");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__no_window_sweep__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("no-window-sweep");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__no_window_sweep__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("no-window-sweep");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__no_window_sweep__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("no-window-sweep");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__march_no_window__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("march-no-window");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__march_no_window__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("march-no-window");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__march_no_window__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("march-no-window");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__coverage_no_window__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("coverage-no-window");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__coverage_no_window__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("coverage-no-window");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__coverage_no_window__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node()
        {
            crate::set_lane_mutant("coverage-no-window");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__node_keeps_window__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("node-keeps-window");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__node_keeps_window__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("node-keeps-window");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__node_keeps_window__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node()
        {
            crate::set_lane_mutant("node-keeps-window");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__window_both_ends__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("window-both-ends");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__window_both_ends__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("window-both-ends");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__window_both_ends__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("window-both-ends");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__stance_by_nearest__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("stance-by-nearest");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__stance_by_nearest__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("stance-by-nearest");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__stance_by_nearest__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node()
        {
            crate::set_lane_mutant("stance-by-nearest");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__near_halved__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("near-halved");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__near_halved__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("near-halved");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__near_halved__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("near-halved");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__hi_dropped__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("hi-dropped");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__hi_dropped__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("hi-dropped");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__hi_dropped__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("hi-dropped");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
        #[test]
        fn mut__lo_dropped__a_covers_window_along_the_axis_cuts_the_far_nappes_sheet() {
            crate::set_lane_mutant("lo-dropped");
            super::a_covers_window_along_the_axis_cuts_the_far_nappes_sheet();
        }
        #[test]
        fn mut__lo_dropped__an_apex_the_cover_stands_clear_of_is_not_read() {
            crate::set_lane_mutant("lo-dropped");
            super::an_apex_the_cover_stands_clear_of_is_not_read();
        }
        #[test]
        fn mut__lo_dropped__a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node() {
            crate::set_lane_mutant("lo-dropped");
            super::a_cover_beside_the_apex_whose_window_reaches_it_reads_its_node();
        }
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
