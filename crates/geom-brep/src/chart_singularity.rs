//! **Where a chart singularity lies against a face**: a sphere's pole, a
//! cone's apex, a spindle sheet's apex or a spline net's collapsed side
//! read against the face's region, at one of its vertices, inside one of
//! its edges, in its interior, or outside its closure ([`locate`]). A
//! collapsed side is placed on the boundary like the others; off it, no
//! side of a loop is read through a spline chart yet
//! ([`Unread::SplineSide`]).
//!
//! Every chart singularity in a face's closure is a vertex of it (DESIGN
//! `[topology.tiers]`, tier 3). Two doors read that statement:
//! `step-import`'s normalization, through [`locate`], which makes each
//! such point a vertex of the face it lies in; and tier 3, which refuses
//! a face where one is not, placing the point on the boundary by
//! [`place_on_boundary`] (the one incidence reading, [`locate`]'s first)
//! and its side by the face's point-in-face door, the one reading of a
//! point's place in a face. The reading is form-neutral: it never asks whether
//! a loop has a meridian, since a tilted cap holds a pole with none and
//! a meridian spur that stops short of the pole has one and still holds
//! it.
//!
//! **The singular points** are [`singular_points`], the one home every
//! reader asks: a sphere's or a spheroid's two poles ([`sphere_poles`],
//! at the radius along the axis), a cone's apex
//! and a spindle sheet's two apexes ([`sheet_apexes`]), from the chart's
//! own frame; and a spline net's collapsed sides ([`collapsed_sides`]),
//! each boundary iso whose control points are all one stored point,
//! decided on the stored values with no band (DESIGN `[extensibility]`).
//!
//! **On the boundary.** A point is at a vertex of the face where its
//! distance to the vertex's stored point decides zero
//! ([`vertex_at_singular_point`], the one reading of that incidence,
//! which the loop walk's joint decision reads too), and inside an edge where
//! its distance to the edge's nearest interior point does
//! ([`on_boundary`]), both at the caller's band and each decided once; a
//! distance the
//! band cannot call is undecided and carries its margin
//! ([`Unread::Boundary`]). Lines and circles are read in closed form
//! ([`foot`]): a circle every point of which is equally near the point
//! (the point on its axis as its offset is computed) on that one
//! distance, naming no parameter ([`geom::Nearest::Every`]); any other
//! carrier by samples refined against its
//! certified speed bound, whose every span is cleared of the point past
//! the band or read to the sample nearest it ([`Unread::Carrier`] where
//! neither settles, with why: [`CarrierUnread`]).
//!
//! **Inside the face.** Off the boundary, the point is in the face where
//! it lies on the face's side of every loop. A loop's side is read from
//! a quantity whose error is bounded, and a reading that does not clear
//! its bound is undecided ([`SideUnread`]), never folded to a side:
//!
//! - **A sphere loop of circle arcs** is read in closed form, by the
//!   turning of its stereographic image from the pole
//!   (`crate::props`' pole reading, on the premises props reads a sphere
//!   face's side on): a whole turn, its sign the side. A premise of the
//!   loop in band, a junction whose cusp premise is Zero or in band, or a
//!   pole in band of an arc, leaves the side unread ([`SideUnread::Cusp`],
//!   [`SideUnread::InBand`], [`SideUnread::Banded`]); it is not walked.
//!   A premise of the loop decided past the band, Zero among them (an
//!   edge shorter than the band's zero), leaves the closed form, and the
//!   loop is walked.
//! - **Any other loop** is walked through the chart ([`walk_loop`]):
//!   its winding about the surface axis, and the signed metric area of
//!   its chart image with a certified bound on the walk's error, from
//!   each carrier's speed bound. A loop that winds separates the
//!   sphere's poles, the north on its left when it winds positively,
//!   and rings the cone's apex, which it holds on its left exactly when
//!   it winds positively on the negative nappe; one that does not wind
//!   leaves the singular points on the side its chart image does not
//!   enclose, which is its left exactly when that image runs clockwise
//!   (`ChartSingularityRead::LoopSide`, the area against its bound).
//!
//! The face's side of each loop is its left under the outward normal,
//! the chart normal turned by the face's sense. Sides are read on each
//! loop's chart image, its spurs taken out by the caller from the
//! face's structure (`topo::surface_boundary`): this home sees no keys.

use geom::carrier_speed::ProvedSpeed;
use geom::{ChartArm, ChartInverse, Curve3, Nearest, Surface};
use geom_core::NonzeroSign;
use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    CandidateRead, SearchSite, decide, decide_nonzero, mark_search, read_candidate, sealed,
};
use geom_core::predicate::Band;
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};
use geom_core::{Decide, Indeterminate, Margin, Point2, Point3, Real, Sign, SizedPass, Vec3};

use crate::curve_pair::{GapMeter, Span, SpanEnd};
use crate::props::{LoopEdge, PoleLeft, sphere_pole_left};
use crate::recourse::{Classified, ReadAt, RefusedArm, RefusedSide, SizedDecision};
use geom_core::ladder::{Answering, Refusal, Rung, climb, climb_every};

geom_core::decisions! {
    /// Where a chart's singular point lies against a face's boundary, and
    /// which side of a loop it is on.
    pub enum ChartSingularityRead {
        /// The point is on an edge, at the edge's nearest.
        OnBoundary,
        /// The point is a vertex's.
        AtVertex,
        /// A foot stands inside its edge's end.
        InSpan,
        /// One candidate is nearer than another.
        Nearer,
        /// A sampled span is clear of the point.
        SampledClear,
        /// A walk's sample stands off the singular point.
        Sample,
        /// A walk's area clears its error.
        LoopSide,
        /// A carrier's speed bound is positive.
        SampledSpeed,
        /// A walk's step is short enough to be certified.
        WalkStep,
        /// How many turns a walk makes, by the half-turn marks.
        Winding,
        /// Which nappe a loop runs on.
        Nappe,
        /// Which of a sheet's two apexes a chart end names.
        SheetApexCopy,
        /// The point is on the face's side of every loop, asked of the loops
        /// together.
        InFace,
    }
}

/// **Whether a chart singularity lies on a face's boundary**, a sized
/// decision: the distance from the point to a vertex or an edge of the
/// face. Zero (on it) and a clear distance (off it) both pass; only a
/// distance the band cannot call refuses, and a smaller tolerance calls
/// any nonzero one. The one ending of every refusal of it, at import
/// and at rest.
pub const ON_BOUNDARY: SizedDecision = SizedDecision {
    lever: "move the face's boundary, or its vertex, onto that point or clear of it",
    size: "distance",
    passes: SizedPass::AnySign,
    side: RefusedSide::Lever,
    no_size: None,
};

/// **Whether a wrap edge's tip lies on its face's chart singularity**,
/// a sized decision passing zero alone: the tip has to sit on the pole
/// or the apex, so no tolerance keeps it a nonzero distance off, and
/// the one ending of every refusal of it is the lever.
pub const WRAP_TIP: SizedDecision = SizedDecision {
    lever: "move the wrap edge's tip onto its face's pole or apex",
    size: "distance",
    passes: SizedPass::Zero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// **Which side of a face's loop a chart singularity lies on**, a
/// decision whose reading is the loop's own geometry rather than a
/// distance a tolerance is held against: it refuses where the reading
/// does not clear its own error bound ([`SideUnread::Straddle`], no
/// tolerance decides it) or a band decision of it is in band
/// ([`SideUnread::Banded`]). The one ending of those refusals, at import
/// and at rest; a premise of the loop or of a junction, in band or read
/// zero, ends on its own lever ([`SLIVER_JUNCTION`], [`TANGENT_JUNCTION`],
/// [`LOOP_PREMISE`]).
pub const LOOP_SIDE: SizedDecision = SizedDecision {
    lever: "move the face's boundary clear of that point, or widen the face where its \
            boundary passes it",
    size: "distance",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// **A sliver the band holds at a junction of a face's loop**, the
/// closed form's cusp premise read zero on the two arcs' distance
/// ([`CuspKind::Sliver`]): a sized decision on that distance, which
/// passes only clear of zero, and whose lever is the sliver itself.
pub const SLIVER_JUNCTION: SizedDecision = SizedDecision {
    lever: "widen the sliver the two edges bound there past the tolerance, or remove it",
    size: "distance",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// **A tangent junction of a face's loop**, the closed form's cusp
/// premise read zero on the two arcs' turn ([`CuspKind::Tangent`]): its
/// lever reshapes the corner, the recourse the Boolean names for the same
/// junction, since the point whose side is asked is not near it.
pub const TANGENT_JUNCTION: SizedDecision = SizedDecision {
    lever: "reshape the corner so its edges are clearly not in line, or move a face off the \
            line they are tangent along",
    size: "distance",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// **A premise of a face's loop the band holds**: an arc's span, the
/// loop's closure or a circle's fit to its sphere, in band
/// ([`InBand::Loop`]). Its lever is the loop's edges, which the point
/// whose side is asked is not near.
pub const LOOP_PREMISE: SizedDecision = SizedDecision {
    lever: "state each edge of the loop as a circle on the sphere, clearly longer than the \
            tolerance, meeting the next clearly end to end",
    size: "distance",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The one ending of [`Undecided::SplineSide`]: the kernel reads no
/// side of a face through a spline chart, so the point must be placed on
/// the boundary.
pub const SPLINE_SIDE_RECOURSE: &str = "Recourse: make the collapsed side's point a vertex of \
    the face, or trim the face clear of it";

/// The one ending of [`Undecided::EveryPoint`]: the point lies within
/// the band of every point of a circle edge whose vertices stand off it.
pub const EVERY_POINT_RECOURSE: &str = "Recourse: put the edge's vertices on its circle, or \
    make the point a vertex of the face";

/// Which singular point of its chart a point is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Singularity {
    /// A sphere's pole along its axis.
    North,
    /// A sphere's pole against its axis.
    South,
    /// A cone's apex.
    Apex,
    /// A spindle sheet's apex at the end of its `v` window along its
    /// axis (`v = v*`); a horn's one cusp.
    SheetApexUp,
    /// A spindle sheet's apex at the end of its `v` window against its
    /// axis (`v = −v*`); on a horn, the same cusp as
    /// [`Self::SheetApexUp`].
    SheetApexDown,
    /// A spline net's side whose control points are all one stored
    /// point ([`collapsed_sides`]): the whole boundary iso is that point.
    Side(crate::ssi::ChartSide),
}

/// **A spindle sheet's two apexes**, the one along its axis first: its
/// centre plus and minus its unit `axis` times `√(r² − R²)`, the height
/// at which the meridian circle crosses the axis ([`geom::sheet_apex`],
/// its one home). On a horn (`R = r`, or a hair past it in band) the two
/// are its one cusp, the centre.
pub fn sheet_apexes<T: Real>(
    axis: geom::Line<T>,
    major: T,
    minor: T,
) -> [(Singularity, Point3<T>); 2] {
    let geom::Line {
        origin: center,
        dir: axis,
    } = axis;
    let height = geom::sheet_apex(major, minor).height;
    [
        (Singularity::SheetApexUp, center + axis.get() * height),
        (Singularity::SheetApexDown, center - axis.get() * height),
    ]
}

/// **Which copy of a spindle sheet's apex a chart end at it names, the
/// one home**: a sheet's tube angle is named in `(−π, π]`
/// ([`geom::Window::Sheet`]), so its images lie in its window `[−v*, v*]`
/// and an end at an apex reads `±v*`. The copy is the sign of the end's
/// `v`, metred at the polar radius `minor` (`ChartSingularityRead::SheetApexCopy`), a
/// margin of `r·v*`: positive for the copy at `+v*`
/// ([`Singularity::SheetApexUp`]), negative for `−v*`. On a horn the two
/// are one cusp, so only the face's own chart ends say which it reaches: the
/// joint decision reads it there (`topo::pcurves`), and a reader of a
/// face's loop reads it off the stored lift's ends the same way
/// ([`crate::props::LiftedEnd`]). `Ok(None)` where `v` decides zero.
///
/// # Errors
///
/// The escalation of a `v` in the band: a sheet whose apexes lie within
/// the band of its centre's plane.
pub fn sheet_apex_copy<T: Decide>(
    v: T,
    minor: geom_core::SupSpeed<T>,
    band: Band,
) -> Result<Option<NonzeroSign>, Indeterminate> {
    Ok(
        match decide(
            ChartSingularityRead::SheetApexCopy,
            Margin::metered_sup(v, minor),
            band,
        )
        .map_err(geom_core::Escalation::erased)?
        {
            Sign::Positive => Some(NonzeroSign::Positive),
            Sign::Negative => Some(NonzeroSign::Negative),
            Sign::Zero => None,
        },
    )
}

/// **A sphere's two poles**, north first: its centre plus and minus its
/// unit `axis` times its radius. The one spelling of them, which
/// [`singular_points`] states for a sphere's chart, and for a spheroid's
/// at its polar radius.
pub fn sphere_poles<T: Real>(axis: geom::Line<T>, radius: T) -> [(Singularity, Point3<T>); 2] {
    let geom::Line {
        origin: center,
        dir: axis,
    } = axis;
    [
        (Singularity::North, center + axis.get() * radius),
        (Singularity::South, center - axis.get() * radius),
    ]
}

/// **A surface's singular points, the one home**: a sphere's or a
/// spheroid's two poles, north first ([`sphere_poles`]), a cone's apex,
/// and a spindle sheet's two apexes ([`sheet_apexes`]), from the chart's
/// own frame; a spline net's collapsed sides ([`collapsed_sides`]), an
/// `Approx` read through its fitted net; none for a plane, a cylinder of
/// either kind or a ring torus.
pub fn singular_points<T: Real>(surface: &Surface<T>) -> Vec<(Singularity, Point3<T>)> {
    match surface {
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Torus { .. } => Vec::new(),
        Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Cone(_)
        | Surface::Spindle { .. } => ChartInverse::of(surface)
            .map(|chart| analytic_points(&chart))
            .unwrap_or_default(),
        Surface::Nurbs(_) | Surface::Approx(_) => surface
            .spline_chart()
            .map(|net| {
                collapsed_sides(net)
                    .into_iter()
                    .map(|(side, p)| (Singularity::Side(side), p))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// The analytic arm of [`singular_points`], off the chart's frame.
fn analytic_points<T: Real>(chart: &ChartInverse<T>) -> Vec<(Singularity, Point3<T>)> {
    let axis = chart.frame().axis_line();
    match chart.arm() {
        ChartArm::Sphere { radius } => sphere_poles(axis, radius).to_vec(),
        ChartArm::Spheroid { polar, .. } => sphere_poles(axis, polar).to_vec(),
        ChartArm::Cone(cone) => vec![(Singularity::Apex, cone.apex())],
        ChartArm::Spindle { major, minor } => sheet_apexes(axis, major, minor).to_vec(),
        ChartArm::Plane
        | ChartArm::Cylinder { .. }
        | ChartArm::EllipticCylinder { .. }
        | ChartArm::Torus { .. } => Vec::new(),
    }
}

/// **A spline net's collapsed sides**, in the order `u` low, `u` high,
/// `v` low, `v` high: each side of the knot rectangle whose row of
/// control points is all one stored point, with that point. Decided on
/// the stored values, with no band (DESIGN `[extensibility]`): a side a
/// constructor decides collapsed at its band it builds exactly one
/// point, and a side that is tiny but not one point is a regular side of
/// the chart, a short edge. With positive weights a clamped boundary iso
/// is one point exactly when its control points are. A net that describes
/// no surface has none ([`spline_collapsed_row`]).
#[must_use]
pub fn collapsed_sides<T: Real>(
    net: &geom::NurbsSurface<T>,
) -> Vec<(crate::ssi::ChartSide, Point3<T>)> {
    crate::ssi::boundary::SIDES
        .into_iter()
        .filter_map(|side| {
            spline_collapsed_row(net, side)
                .and_then(|row| row.first().and_then(|&i| net.control().get(i)).copied())
                .map(|p| (side, p))
        })
        .collect()
}

/// **Whether a row of points is one stored point**: every point the
/// first by the scalar's identity channel
/// ([`geom_core::bit_identity::one_stored_point`]), and `false` for an
/// empty row. The one reading of a collapsed side
/// ([`spline_collapsed_row`]), and of a skin's pinned row, which the loft
/// writes as one point so that the wall's side is collapsed.
#[must_use]
pub fn one_stored_row<T: Real>(row: &[Point3<T>]) -> bool {
    row.first().is_some_and(|first| {
        row.iter()
            .all(|p| geom_core::bit_identity::one_stored_point(p, first))
    })
}

/// **One loop of a face**, as [`locate`] reads it: its edges in
/// traversal order, and the stored point of the vertex each one starts
/// at, edge for edge. "At a vertex" reads the stored point, which is
/// what the vertex is, not where a carrier's evaluation ends.
#[derive(Clone, Copy, Debug)]
pub struct FaceLoop<'a, T: Real> {
    /// The loop's edges.
    pub edges: &'a [LoopEdge<T>],
    /// `corners[k]` is the stored point of the vertex `edges[k]`'s
    /// traversal starts at.
    pub corners: &'a [Point3<T>],
}

/// **The corners of a loop built by hand**, with no stored vertices:
/// each edge's traversal start, for a [`FaceLoop`] whose vertices are
/// where its carriers end.
#[must_use]
pub fn traversal_corners<T: Decide>(edges: &[LoopEdge<T>]) -> Vec<Point3<T>> {
    edges.iter().map(|e| e.traversal_ends().0).collect()
}

/// Where a singular point lies against a face ([`locate`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lies<T> {
    /// At the vertex `loops[r#loop][edge]`'s traversal starts at, which
    /// the rule admits.
    AtVertex {
        /// The loop, in the order given.
        r#loop: usize,
        /// The edge whose traversal start it is.
        edge: usize,
    },
    /// Inside `loops[r#loop][edge]`, at its carrier parameter `t`.
    InsideEdge {
        /// The loop, in the order given.
        r#loop: usize,
        /// The edge.
        edge: usize,
        /// The carrier parameter of the edge's point nearest it.
        t: T,
    },
    /// In the face's interior.
    Interior,
    /// Outside the face's closure.
    Outside,
}

/// A loop side [`locate`] could not read ([`LOOP_SIDE`]).
///
/// **Not on a curated `pncad` list, argued** (with [`Undecided`]):
/// `pncad` re-exports `topo` and `step_import` whole, so a Rust caller
/// matches it already, and a Python caller reads the finding's word
/// (`chart_singularity_undecided`, `singularity_side_undecided`) and its
/// sentence, which ends in the one recourse each arm has. **The
/// falsifier is a caller who must act differently on a side that
/// straddles its bound and one a band decision left in band** without
/// reading the sentence; then the prelude carries this type and Python a
/// word beside the variant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SideUnread {
    /// The reading does not clear its own error bound: a winding-free
    /// loop's chart area within the bound on its walk's error, or a
    /// sphere loop's closed-form turning that is no whole turn past its
    /// rounding. No single margin states it, and no tolerance decides it.
    Straddle,
    /// A band decision of the reading is in band: by the closed form, the
    /// point's distance to an arc's circle over the arc; or, at tier 3,
    /// any reading of the face's point-in-face door in band. Carried with
    /// its escalation; it ends on the point's lever ([`LOOP_SIDE`]).
    Banded(Indeterminate),
    /// The closed form's cusp premise decided zero at a junction of the
    /// loop, so the turning that reads the side has no sign there: which
    /// premise, and its margin and band. A tolerance below the margin
    /// reads it, where one is admitted; an exact tangency's margin is its
    /// tangents' rounding, which none is.
    Cusp(CuspKind, Classified),
    /// A premise of the closed form other than the point's own place is in
    /// band: a junction's cusp premise, or one of the loop's own
    /// ([`InBand`]). Carried with its escalation; it ends on that premise's
    /// lever, not the point's.
    InBand(InBand, Indeterminate),
}

/// Which premise of the closed form is in band ([`SideUnread::InBand`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InBand {
    /// A junction's cusp premise: a sliver ([`SLIVER_JUNCTION`]) or a
    /// tangent junction ([`TANGENT_JUNCTION`]).
    Junction(CuspKind),
    /// A premise of the loop: an arc's span, the loop's closure or a
    /// circle's fit to its sphere ([`LOOP_PREMISE`]).
    Loop,
}

/// Which cusp premise of a loop's junction decided zero
/// ([`SideUnread::Cusp`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CuspKind {
    /// Two arcs lie within the band of each other past the vertex they
    /// share: a sliver the band holds ([`SLIVER_JUNCTION`]).
    Sliver,
    /// Two arcs leave the vertex along one direction to within the band:
    /// a tangent junction ([`TANGENT_JUNCTION`]).
    Tangent,
}

/// **Why a sampled carrier was not settled against a point**
/// ([`Unread::Carrier`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierUnread {
    /// The carrier states no speed bound to refine against.
    NoSpeedBound,
    /// A rational spline under a spline net's collapsed side, which is not
    /// read against one (`work/restfront/a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt.md`).
    RationalUnderASide,
    /// A span at the refinement's floor stays unclear, while the interior
    /// sample nearest the point decides clear of it.
    Floor,
    /// The refinement's bisections ran out with a span it could still cut,
    /// whatever span came to the floor before it: a sample not read can
    /// stand on the point. The kernel's limit.
    Spent(RanOut),
}

/// A reading that does not place the point ([`locate`]).
#[derive(Clone, Debug)]
pub enum Unread<T> {
    /// Its distance to a vertex or an edge is in band
    /// ([`on_boundary`]). Ranked by its margin ([`Refusal::Margin`]).
    Boundary {
        /// The escalation, carrying the margin.
        cause: Indeterminate,
        /// The distance.
        distance: T,
    },
    /// The side of `loops[r#loop]` it lies on is undecided. Ranked by its
    /// margin where a band decision escalated; a side that straddles its
    /// own bound, which no tolerance decides, is a limit.
    Side {
        /// The loop.
        r#loop: usize,
        /// Why.
        why: SideUnread,
    },
    /// `loops[r#loop][edge]` rides a carrier read by samples that
    /// neither clear the point past the band nor bring it within reach of
    /// one of them, for the reason `why` ([`CarrierUnread`]). No other edge
    /// places the point on the boundary, and none is undecided. UNSETTLED
    /// ([`Refusal::Unsettled`]): it moves with the band (a coarser one
    /// can settle the edge on the point) and carries no margin to rank
    /// by, so a margin in band, which says how far the point is, is
    /// reported ahead of it.
    Carrier {
        /// The loop.
        r#loop: usize,
        /// The edge.
        edge: usize,
        /// Why.
        why: CarrierUnread,
    },
    /// Every point of `loops[r#loop][edge]`, a circle about whose axis
    /// the point lies (its one distance, [`geom::Nearest::Every`]), is
    /// within the band's zero of it. Its vertices would then be too, and
    /// a vertex on its carrier is read at the point first, so this is
    /// reached only where a vertex stands off its edge's carrier by more
    /// than the band. No parameter is named: every point is the place.
    /// UNSETTLED ([`Refusal::Unsettled`]): a finer band can clear the
    /// circle, and there is no margin to rank by.
    EveryPoint {
        /// The loop.
        r#loop: usize,
        /// The edge.
        edge: usize,
    },
    /// `loops[r#loop]`'s chart image does not state a winding about the
    /// surface axis: a sample reads no chart point away from every
    /// singular point, a step of its walk cannot be certified to turn
    /// less than a sixteenth of a turn about the axis within the
    /// refinement's budget, or the loop winds more than once. The area
    /// refinement's own bisections are held to the same certificate: a
    /// walk one of them left uncertified is read only where its area
    /// clears ([`walk_loop`]). A limit: no band moves a winding count.
    Loop {
        /// The loop.
        r#loop: usize,
    },
    /// A spline net's collapsed side off the face's boundary: no loop's
    /// side is read through a spline chart yet, so where the point lies
    /// is not read. A limit.
    SplineSide,
}

impl<T> Unread<T> {
    /// What this reading is to a ladder ([`Refusal`]), as each variant's
    /// docs state it. Whether a reading is EXEMPT is a consumer's
    /// question, never this one: tier 3 exempts a point that an unsettled
    /// edge leaves unplaced ([`Undecided::of`]), and refuses a sheet's apex
    /// whose walk is unread; the import pass refuses both.
    #[must_use]
    pub const fn refusal(&self) -> Refusal {
        match self {
            Self::Boundary { cause, .. }
            | Self::Side {
                // reader_door: refusal — the chart singularity's own SideUnread (not the side reader's), ranked or rendered into its refusal
                why: SideUnread::Banded(cause) | SideUnread::InBand(_, cause),
                ..
            } => Refusal::Margin(*cause),
            Self::Side {
                why: SideUnread::Cusp(..),
                ..
            } => Refusal::InBand,
            Self::Side {
                why: SideUnread::Straddle,
                ..
            }
            | Self::Loop { .. }
            | Self::SplineSide => Refusal::Limit,
            Self::Carrier { .. } | Self::EveryPoint { .. } => Refusal::Unsettled,
        }
    }

    /// This reading as a ladder's rung ([`Refusal::rung`]).
    pub(crate) fn rung<A>(self) -> Rung<A, Self> {
        self.refusal().rung(self)
    }
}

/// **A reading in band**, owned: what import refuses a point [`locate`]
/// could not place on its boundary or a side of it, and tier 3 one
/// [`place_on_boundary`] or the face's point-in-face door could not, and
/// the one ending each refusal carries ([`Undecided::recourse`]). The
/// exempt readings ([`Unread::Carrier`], [`Unread::Loop`]) are not one;
/// [`Unread::EveryPoint`] is, so no reading that refuses to name a place
/// passes validation silently.
/// Not on a curated `pncad` list, argued at [`SideUnread`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Undecided {
    /// Its distance to a vertex or an edge is in band ([`ON_BOUNDARY`]).
    Boundary(Indeterminate),
    /// The side of one of its loops is undecided ([`LOOP_SIDE`]).
    Side(SideUnread),
    /// A spline net's collapsed side off the face's boundary, whose side
    /// no reading through a spline chart states yet ([`Unread::SplineSide`]).
    SplineSide,
    /// Every point of a circle edge is within the band of it, at no
    /// vertex ([`Unread::EveryPoint`]): it lies on that edge at no one
    /// place, the edge's vertices off its circle.
    EveryPoint,
}

impl Undecided {
    /// The undecided reading `why` is, or `None` for an exempt one.
    #[must_use]
    pub fn of<T>(why: &Unread<T>) -> Option<Self> {
        match why {
            Unread::Boundary { cause, .. } => Some(Self::Boundary(*cause)),
            Unread::Side { why, .. } => Some(Self::Side(*why)),
            Unread::SplineSide => Some(Self::SplineSide),
            Unread::EveryPoint { .. } => Some(Self::EveryPoint),
            Unread::Carrier { .. } | Unread::Loop { .. } => None,
        }
    }

    /// The escalation it carries, where a band decision escalated; none
    /// for a side straddling its own bound.
    #[must_use]
    pub fn cause(&self) -> Option<&Indeterminate> {
        match self {
            Self::Boundary(cause)
            // reader_door: refusal — the chart singularity's own SideUnread (not the side reader's), ranked or rendered into its refusal
            | Self::Side(SideUnread::Banded(cause) | SideUnread::InBand(_, cause)) => Some(cause),
            Self::Side(SideUnread::Straddle | SideUnread::Cusp(..))
            | Self::SplineSide
            | Self::EveryPoint => None,
        }
    }

    /// **The one ending of its refusal**, read at `at`: a distance in
    /// band as [`ON_BOUNDARY`] ends it, a side as [`LOOP_SIDE`] does —
    /// through the margin's class where a band decision escalated, and
    /// in its lever alone where the reading straddles its bound.
    #[must_use]
    pub fn recourse(&self, at: impl Into<ReadAt>) -> String {
        self.end().render(at)
    }

    /// **[`Self::recourse`]'s ending, as the decision that picks it**,
    /// which a reader at rest stands the refusal by
    /// ([`crate::recourse::End::standing`]). A spline net's collapsed side
    /// is a reading not built yet (row 2), beside the lever that avoids it.
    #[must_use]
    pub fn end(&self) -> crate::recourse::End<'_> {
        use crate::recourse::End;
        match self {
            Self::Boundary(cause) => End::Sized(ON_BOUNDARY, RefusedArm::Undecided(cause)),
            Self::Side(SideUnread::Banded(cause)) => {
                End::Sized(LOOP_SIDE, RefusedArm::Undecided(cause))
            }
            Self::Side(SideUnread::Straddle) => End::Sized(LOOP_SIDE, RefusedArm::Straddle),
            // reader_door: refusal — the chart singularity's own SideUnread (not the side reader's), ranked or rendered into its refusal
            Self::Side(SideUnread::InBand(at, cause)) => End::Sized(
                match at {
                    InBand::Junction(CuspKind::Sliver) => SLIVER_JUNCTION,
                    InBand::Junction(CuspKind::Tangent) => TANGENT_JUNCTION,
                    InBand::Loop => LOOP_PREMISE,
                },
                RefusedArm::Undecided(cause),
            ),
            Self::Side(SideUnread::Cusp(CuspKind::Sliver, zero)) => {
                End::Sized(SLIVER_JUNCTION, RefusedArm::Zero(*zero))
            }
            Self::Side(SideUnread::Cusp(CuspKind::Tangent, zero)) => {
                End::Sized(TANGENT_JUNCTION, RefusedArm::Zero(*zero))
            }
            Self::SplineSide => End::Text(SPLINE_SIDE_RECOURSE.into(), Ok(Refusal::Limit)),
            Self::EveryPoint => End::Text(EVERY_POINT_RECOURSE.into(), Ok(Refusal::Unsettled)),
        }
    }
}

/// One singular point of the face's surface, located ([`locate`]).
#[derive(Clone, Debug)]
pub struct Located<T: Real> {
    /// Which singular point.
    pub singularity: Singularity,
    /// The point.
    pub point: Point3<T>,
    /// Where it lies.
    pub lies: Result<Lies<T>, Unread<T>>,
}

/// **Whether a distance `d` from a singular point to an edge's nearest
/// interior point puts it on that edge**, at `band`
/// (`ChartSingularityRead::OnBoundary`, [`ON_BOUNDARY`]): on it where `d`
/// decides zero, off it where it decides clear. The one site every
/// inside-an-edge decision of [`locate`] is taken at, once per distance.
///
/// # Errors
///
/// The escalation of a distance in the band.
fn on_boundary<T: Decide>(d: T, band: Band) -> Result<bool, Indeterminate> {
    decide(ChartSingularityRead::OnBoundary, Margin::of(d), band)
        .map(|s| s == Sign::Zero)
        .map_err(Escalation::erased)
}

/// **Whether the vertex whose stored point is `vertex` lies on the
/// singular point `point`** of its chart, at the caller's `band`
/// (`ChartSingularityRead::AtVertex`, [`ON_BOUNDARY`]): their 3-D distance
/// decided zero. The one reading of that incidence. [`locate`] places a
/// singular point at a face's vertex by it, and the loop walk decides a
/// joint at a vertex it reads on as the face's turn there
/// (`topo::pcurves`, `singular_at`), which is also where tier 3 reads a
/// wrap edge's tip. So a joint stored as a turn and a point
/// [`Lies::AtVertex`] cannot disagree on one vertex at one band.
///
/// # Errors
///
/// The escalation of a distance in the band.
pub fn vertex_at_singular_point<T: Decide>(
    vertex: Point3<T>,
    point: Point3<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    at_singular_point((vertex - point).norm(), band)
}

/// [`vertex_at_singular_point`] on the distance `d`.
fn at_singular_point<T: Decide>(d: T, band: Band) -> Result<bool, Indeterminate> {
    decide(ChartSingularityRead::AtVertex, Margin::of(d), band)
        .map(|s| s == Sign::Zero)
        .map_err(Escalation::erased)
}

/// **Which of `corners` is at the singular point**, one of them decided to
/// be: the first whose own distance reads zero. Each is read off the log,
/// where the least of them has answered.
///
/// The name says one thing, that this corner is at the point, and it is
/// decided so of every member of a box. It need not be the nearest: another
/// that reads zero too is at the point as well, and naming it would be as
/// true. Mostly it is the same vertex, which the loops pass twice.
///
/// # Errors
///
/// [`Unread::Boundary`] where no one corner reads zero, on the log. At a
/// point or an enclosure one always does, since the upper end of the least
/// distance is some corner's own: the refusal is for a scalar that proves
/// the least by another road.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F53): which corner is at the point, where the least of their distances is decided at it; an untold one is read again on the log"
)]
fn corner_at<T: Decide>(
    corners: impl Iterator<Item = (usize, usize, T)>,
    band: Band,
) -> Result<Lies<T>, Unread<T>> {
    let mut untold = None;
    for (r#loop, edge, distance) in corners {
        match geom_core::k_stats::unlogged("F53", || at_singular_point(distance, band)) {
            Ok(true) => return Ok(Lies::AtVertex { r#loop, edge }),
            Ok(false) => {}
            Err(_) => untold = untold.or(Some(distance)),
        }
    }
    let read = untold.map(|distance| (at_singular_point(distance, band), distance));
    let Some((Err(cause), distance)) = read else {
        unreachable!("every corner reads clear of a point that the nearest is decided at")
    };
    Err(Unread::Boundary { cause, distance })
}

/// **Every singular point of `surface` against the face** whose loops
/// are `loops` (any order; every loop closed, each edge with its stored
/// interval and traversal, and each vertex's stored point), whose
/// loops' chart images are `images` (loop for loop, each with its spurs
/// taken out by the caller, `topo::surface_boundary::chart_image`; a spur
/// is boundary, read at a vertex or inside an edge, and bounds no area,
/// so no side reads it), and whose sense is `sense` (its outward normal
/// is the chart normal where `true`), on/off and side decided at `band`
/// (module docs). Empty for a surface with no singular point.
///
/// Each point is read in turn: at a vertex, else inside an
/// edge (the loops and edges in order, the first that decides on), else
/// inside the face or outside it. A distance in band, or a sampled edge
/// that does not settle, is that point's answer only where no other
/// vertex or edge places it on the boundary; a distance in band is
/// answered before an unsettled edge ([`Unread::refusal`]). A reading that
/// cannot place a
/// point ([`Unread`]) is that point's answer; the others are read
/// regardless.
pub fn locate<T: Decide>(
    surface: &Surface<T>,
    loops: &[FaceLoop<'_, T>],
    images: &[&[LoopEdge<T>]],
    sense: crate::FaceSense,
    band: Band,
) -> Vec<Located<T>> {
    let points = singular_points(surface);
    if points.is_empty() {
        return Vec::new();
    }
    let Ok(chart) = ChartInverse::of(surface) else {
        // A spline net's collapsed side: one off the boundary is unread.
        return points
            .iter()
            .map(|&(singularity, x)| Located {
                singularity,
                point: x,
                lies: place_on_boundary(loops, (singularity, x), band)
                    .and_then(|on| on.ok_or(Unread::SplineSide)),
            })
            .collect();
    };
    let mut sides = Sides::new(surface, &chart, &points, images, band);
    points
        .iter()
        .map(|&(singularity, x)| Located {
            singularity,
            point: x,
            lies: locate_one(loops, sense, singularity, x, band, &mut sides),
        })
        .collect()
}

fn locate_one<T: Decide>(
    loops: &[FaceLoop<'_, T>],
    sense: crate::FaceSense,
    singularity: Singularity,
    x: Point3<T>,
    band: Band,
    sides: &mut Sides<'_, T>,
) -> Result<Lies<T>, Unread<T>> {
    if let Some(on) = place_on_boundary(loops, (singularity, x), band)? {
        return Ok(on);
    }
    // Inside the face.
    Ok(if sides.holds(singularity, x, sense)? {
        Lies::Interior
    } else {
        Lies::Outside
    })
}

/// **Whether `x` lies on the boundary of the face whose loops are
/// `loops`** ([`locate`]'s first reading, and its only one of the
/// boundary): at a vertex, else inside an edge (the loops and
/// edges in order, the first that decides on, of either). `Some` of
/// [`Lies::AtVertex`] or [`Lies::InsideEdge`] on it, `None` definitely
/// off it, where only a side of its loops places it.
///
/// The edges are a search ([`EDGES_THROUGH`]). One whose nearest point is had in
/// closed form leaves nothing on the record where `x` is off it, whichever
/// reading said so: at every member of a box `x` is off it, and which reading
/// says so is not every member's. A sampled one that is off over a sample left in
/// band stays on the record by its name, undecided.
///
/// # Errors
///
/// A distance in band ([`Unread::Boundary`]), answered before a sampled
/// edge that does not settle ([`Unread::Carrier`]) as
/// [`Unread::refusal`] ranks them, and each only where no other vertex or edge places `x`
/// on the boundary.
pub fn place_on_boundary<T: Decide>(
    loops: &[FaceLoop<'_, T>],
    (point, x): (Singularity, Point3<T>),
    band: Band,
) -> Result<Option<Lies<T>>, Unread<T>> {
    // At a vertex: one question of every corner, decided on the least of
    // their distances. A vertex in band answers at once: the edges at it
    // pass within the band too, so whether the point is at the vertex or
    // inside one of them is what is undecided.
    let corners = || {
        loops.iter().enumerate().flat_map(|(l, lp)| {
            lp.corners
                .iter()
                .enumerate()
                .map(move |(k, &c)| (l, k, (c - x).norm()))
        })
    };
    if let Some(distance) = corners().map(|(_, _, d)| d).reduce(T::min) {
        match at_singular_point(distance, band) {
            Ok(true) => return corner_at(corners(), band).map(Some),
            Ok(false) => {}
            Err(cause) => return Err(Unread::Boundary { cause, distance }),
        }
    }
    // Inside an edge: the first that decides on, a ladder ([`climb`])
    // whose answering edge names where the point lies
    // (`Answering::First`). An edge that does not decide is ranked as its
    // reading states ([`Unread::refusal`]): a distance in band ahead of a
    // sampled edge that does not settle.
    mark_search(EDGES_THROUGH);
    let edges = loops
        .iter()
        .enumerate()
        .flat_map(|(l, lp)| lp.edges.iter().enumerate().map(move |(k, e)| (l, k, e)));
    climb(Answering::First, edges, |(l, k, e)| {
        // Read before the distance is, so an edge plainly clear of the side is
        // unread too: a pair read clear would go on to the side's own
        // reading, which refuses a cut that builds today
        // (`work/restfront/a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest.md`).
        let under_a_side = matches!(point, Singularity::Side(_))
            && matches!(&e.carrier, Curve3::Nurbs(n) if crate::props::is_rational(n));
        let near = read_candidate(EDGES_THROUGH, [l, k], || {
            let near = if under_a_side {
                Near::Unsettled(CarrierUnread::RationalUnderASide)
            } else {
                nearest_on_edge(e, x, band)
            };
            (near.read(), near)
        });
        match near {
            Near::Off => Rung::Passes,
            Near::On { t } => Rung::Answers(Lies::InsideEdge {
                r#loop: l,
                edge: k,
                t,
            }),
            Near::InBand { cause, distance } | Near::EndOpen { cause, distance } => {
                Unread::Boundary { cause, distance }.rung()
            }
            Near::Unsettled(why) => Unread::Carrier {
                r#loop: l,
                edge: k,
                why,
            }
            .rung(),
            Near::EveryPoint => Unread::EveryPoint { r#loop: l, edge: k }.rung(),
        }
    })
    .into_reading()
}

/// The edges of a face that a singular point of its chart lies inside
/// ([`place_on_boundary`]). One that stands touches the point, to the band.
const EDGES_THROUGH: SearchSite = SearchSite::new(
    "chart_singularity_edges",
    "the edges a chart's singular point lies inside",
);

/// Where a point lies against one edge's carrier.
enum Near<T> {
    /// No interior point of the edge is within the band's escalation.
    Off,
    /// On the edge's interior point at carrier parameter `t`.
    On { t: T },
    /// The distance to its nearest interior point is in band.
    InBand { cause: Indeterminate, distance: T },
    /// The box leaves open which side of an end of the edge the nearest point
    /// of its carrier is on, and that point is not clear of `x`. A smaller box
    /// decides it.
    EndOpen { cause: Indeterminate, distance: T },
    /// A sampled carrier whose refinement settles neither, and why.
    Unsettled(CarrierUnread),
    /// Every point of a circle edge is within the band's zero of the
    /// point, its vertices among them ([`nearest_on_edge`]).
    EveryPoint,
}

impl<T> Near<T> {
    /// What the search for the edges through the point has of this one.
    fn read(&self) -> CandidateRead {
        match self {
            Self::Off => CandidateRead::Clear,
            Self::On { .. } => CandidateRead::Stands,
            Self::InBand { .. } | Self::EndOpen { .. } | Self::Unsettled(_) | Self::EveryPoint => {
                CandidateRead::Unread
            }
        }
    }
}

/// **The point of `carrier` nearest `x`** ([`Curve3::nearest`] seeded
/// at `from`): a periodic carrier's parameter ([`Curve3::period`]) is
/// brought into `[from, from + τ)`, the turn at or past `from`
/// ([`geom_core::period::Period::at_or_above`]), so a point a hair behind
/// `from` whose lift rounds onto `from + τ` reads `from`. A point every
/// point of a circle is equally near names no parameter
/// ([`Nearest::Every`]), and a carrier with no closed-form nearest point
/// reads [`Nearest::Unread`].
pub fn foot<T: Decide>(carrier: &Curve3<T>, x: Point3<T>, from: T) -> Nearest<T> {
    match carrier.nearest(x, from) {
        Nearest::At(t) => Nearest::At(carrier.period().map_or(t, |p| p.at_or_above(t, from))),
        other => other,
    }
}

/// **The point of `e` nearest `x`**, decided once at `band`
/// ([`on_boundary`]): the closed-form [`foot`] where there is one; a circle
/// every point of which is equally near `x` on that one distance; any other
/// carrier by [`sampled_near`].
///
/// A foot clear of `x` is off wherever on its carrier it stands, so its distance
/// is read first. Otherwise the edge is off where the foot is at an end or past
/// it, the ends being vertices ([`place_on_boundary`] reads them first). The
/// gap from an end holds every copy the box names ([`Span::end_gap`]), so such an
/// answer is every member's.
///
/// A circle's one distance, decided zero, puts its vertices within the band of
/// `x` too, where they would have been read. So it refuses
/// [`Near::EveryPoint`] and names no point.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, door: the distance and the two ends are one question, whether the point is off the edge; an end that every member's foot is past answers it, whatever the distance reads at one of them"
)]
fn nearest_on_edge<T: Decide>(e: &LoopEdge<T>, x: Point3<T>, band: Band) -> Near<T> {
    let (t0, t1) = (e.t0, e.t1);
    let t = match foot(&e.carrier, x, t0) {
        Nearest::At(t) => t,
        Nearest::Every { clearance } => {
            return match on_boundary(clearance, band) {
                Ok(false) => Near::Off,
                Ok(true) => Near::EveryPoint,
                Err(cause) => Near::InBand {
                    cause,
                    distance: clearance,
                },
            };
        }
        Nearest::Unread => return sampled_near(e, x, band, Allowed::fixed(SAMPLED_CUTS)),
    };
    let distance = (e.carrier.eval(t) - x).norm();
    let near = sealed(|| decide_near(t, distance, band));
    if matches!(near.look(), Near::Off) {
        return near.splice();
    }
    let span = Span::new(&e.carrier, (t0, t1));
    let ends = sealed(|| {
        [SpanEnd::Start, SpanEnd::Stop]
            .map(|end| strictly_inside(span.end_gap(t, end, GapMeter::Clear)))
    });
    match *ends.look() {
        [Ok(false), _] | [_, Ok(false)] => {
            let _ = near.superseded();
            let _ = ends.superseded();
            Near::Off
        }
        [Ok(true), Ok(true)] => {
            let near = near.splice();
            let _ = ends.splice();
            near
        }
        [Err(cause), _] | [_, Err(cause)] => {
            let _ = near.splice();
            let _ = ends.splice();
            Near::EndOpen { cause, distance }
        }
    }
}

/// **Whether a gap from an edge's end is strictly positive**, an exact order
/// (`ChartSingularityRead::InSpan`), open only where an enclosure holds zero. The
/// gap is the span's ([`Span::end_gap`]), metered at the least speed over it,
/// under which a decided `Positive` is sound. [`foot`] names the parameter at or
/// past the edge's first end, that door's premise.
fn strictly_inside<T: Decide>(gap: Margin<T>) -> Result<bool, Indeterminate> {
    geom_core::k_stats::prove(ChartSingularityRead::InSpan, gap)
        .map(|side| side == Sign::Positive)
        .map_err(Escalation::erased)
}

/// The edge point at `t`, `distance` from the point, decided once.
fn decide_near<T: Decide>(t: T, distance: T, band: Band) -> Near<T> {
    match on_boundary(distance, band) {
        Ok(true) => Near::On { t },
        Ok(false) => Near::Off,
        Err(cause) => Near::InBand { cause, distance },
    }
}

/// Whether `a` is definitely below `b`, an exact order on the
/// enclosure's sign read outside the log (ledger row F53). It only steers
/// (the sample kept, a span halved or a step bisected), and each answer is
/// decided and logged on its own reading (`on_boundary`,
/// `ChartSingularityRead::SampledClear`, `ChartSingularityRead::LoopSide`).
/// So another order can change what is read, how far a walk refines, and
/// whether the site answers or refuses (a span settled unclear where
/// halving it again might clear it), never what a reading decides. A tie
/// is not below.
fn below<T: Decide>(a: T, b: T) -> bool {
    matches!(
        geom_core::k_stats::steer_at(
            ChartSingularityRead::Nearer,
            Margin::sign_of(a - b),
            "F53",
            Band::enclosure_sign()
        ),
        geom_core::k_stats::Pick::Negative
    )
}

/// The spans a sampled carrier starts from.
// work-bound: unspendable — every span is read, and the cuts made from them turn on how many
const SAMPLED_SPANS: u32 = 64;
/// The bisections one carrier's refinement may make.
// work-bound: unsettled — import and a sheet's apex refuse, and a pole at rest is passed without a word (work/restfront/a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt)
const SAMPLED_CUTS: Cap = Cap::new(
    &Counted {
        name: "sampled_carrier_cuts",
        unit: "bisections of a carrier",
    },
    1 << 14,
);
/// The depth past which a span is read at its samples: its
/// parameter step is then below every carrier's resolution.
// work-bound: floor — a span this deep is below the carrier's resolution, and is read at its samples
const SAMPLED_DEPTH: u32 = 60;

/// **A sampled carrier's point nearest `x`**, certified by the
/// carrier's speed bound `L` over it ([`speed_bound`]): every
/// point of a span `[a, b]` lies within `L·|b − a|/2` of the midpoint of
/// its end samples, so the span is clear of `x` where that midpoint's
/// distance less the reach decides past the band
/// (`ChartSingularityRead::SampledClear`). A span that is not clear is
/// bisected, down to a depth where its samples are its points.
///
/// On at the first interior sample whose distance decides zero. Off
/// where every span clears. A span whose reach is below half the band's
/// zero is resolved at its samples, which lie within that of its every
/// point; then the interior sample nearest `x` is decided
/// ([`on_boundary`]): in band, or — where it decides clear while a span
/// stays unclear — unsettled at the floor, as is a carrier with no finite
/// speed bound or a refinement that spent the bisections `allowed`
/// ([`CarrierUnread`]). Where any were wanted past those, the samples are
/// not all of the walk's, so none is decided, and the cap is said: a later
/// sample can stand on the point.
fn sampled_near<T: Decide>(e: &LoopEdge<T>, x: Point3<T>, band: Band, allowed: Allowed) -> Near<T> {
    let (t0, t1) = (e.t0, e.t1);
    let Some(speed) = speed_bound(&e.carrier) else {
        return Near::Unsettled(CarrierUnread::NoSpeedBound);
    };
    let n = T::integer(SAMPLED_SPANS);
    // Each sample with whether it is interior to the edge (its ends are
    // vertices, read before).
    let at = |i: u32| {
        let t = t0 + (t1 - t0) * T::integer(i) / n;
        (t, e.carrier.eval(t), i != 0 && i != SAMPLED_SPANS)
    };
    type Sample<T> = (T, Point3<T>, bool);
    // The last span first, and a span's later half before its earlier:
    // the order the walk has always read in, which `best` rests on.
    let roots = (0..SAMPLED_SPANS).rev().map(|i| (at(i), at(i + 1), 0u32));
    // argmin-fold: refusal-only — not the decided argmin: no definite answer rests on `best`. `On`
    // is a sample decided zero (`Step::Stop`), `Off` every span cleared; `best` only says which
    // refusal the walk reports where neither holds (in band, or unsettled), so a nearer sample the
    // walk did not keep could move the refusal's kind, never the answer.
    let mut best: Option<(T, T)> = None;
    let mut cuts = Counter::new(allowed);
    let mut unclear = false;
    let mut over_budget = false;
    let resolved = band.zero_width().times(geom_core::lit!(0.5)).at::<T>();
    // Past its halvings the walk degrades rather than refusing: each
    // piece it would halve is settled unread, and `over_budget` says so.
    let mut reads = Budget::implied_by_halvings(SAMPLED_SPANS as usize, allowed.limit());
    let walked = bisect_within(
        roots,
        &mut reads,
        |((a, pa, ia), (b, pb, ib), depth): (Sample<T>, Sample<T>, u32)| {
            for (t, p, interior) in [(a, pa, ia), (b, pb, ib)] {
                let d = (p - x).norm();
                if interior && best.is_none_or(|(_, bd)| below(d, bd)) {
                    if let Ok(true) = on_boundary(d, band) {
                        return Step::Stop(t);
                    }
                    best = Some((t, d));
                }
            }
            let mid = Point3::new(
                (pa.x + pb.x) * T::from_f64(0.5),
                (pa.y + pb.y) * T::from_f64(0.5),
                (pa.z + pb.z) * T::from_f64(0.5),
            );
            let reach = speed.sup_between(a, b).to_meters((b - a).abs()) * T::from_f64(0.5);
            if matches!(
                decide(
                    ChartSingularityRead::SampledClear,
                    Margin::of((x - mid).norm() - reach),
                    band
                ),
                Ok(Sign::Positive)
            ) {
                return Step::Settled;
            }
            if depth >= SAMPLED_DEPTH || below(reach, resolved) {
                unclear = true;
                return Step::Settled;
            }
            if !cuts.admits(1) {
                over_budget = true;
                return Step::Settled;
            }
            cuts.spend(1);
            let tm = geom::mid_param(a, b);
            let m = (tm, e.carrier.eval(tm), true);
            Step::Halve([(m, (b, pb, ib), depth + 1), ((a, pa, ia), m, depth + 1)])
        },
    );
    match walked {
        Ok(Some(t)) => return Near::On { t },
        Ok(None) => {}
        Err(Exhausted) => unreachable!("a sampled walk spends its halvings before its reads"),
    }
    if over_budget {
        return Near::Unsettled(CarrierUnread::Spent(cuts.ran_out()));
    }
    if !unclear {
        return Near::Off;
    }
    match best {
        Some((t, d)) => match decide_near(t, d, band) {
            Near::Off => Near::Unsettled(CarrierUnread::Floor),
            near => near,
        },
        None => Near::Unsettled(CarrierUnread::Floor),
    }
}

/// The sides of every loop of one face, read once per loop and point.
struct Sides<'a, T: Decide> {
    surface: &'a Surface<T>,
    chart: &'a ChartInverse<T>,
    points: &'a [(Singularity, Point3<T>)],
    /// Each loop's chart image, its spurs taken out by the caller.
    loops: &'a [&'a [LoopEdge<T>]],
    band: Band,
    /// Each loop's walk, kept once it is read, for the next point. Only
    /// [`locate`] asks two points of one of these, and its one caller is the
    /// STEP import, at `f64`; [`holds`] makes one for each point.
    ///
    /// **One left unread is walked again**, a guard for a caller over a box:
    /// what it left undecided is then on each point's question.
    ///
    /// **The two points of a kept walk belong on one record.** What a walk
    /// that read left open is on the first point's alone, so the second's
    /// answer on a record of its own may differ from a member's.
    walks: Vec<Option<LoopWalk<T>>>,
}

impl<'a, T: Decide> Sides<'a, T> {
    fn new(
        surface: &'a Surface<T>,
        chart: &'a ChartInverse<T>,
        points: &'a [(Singularity, Point3<T>)],
        loops: &'a [&'a [LoopEdge<T>]],
        band: Band,
    ) -> Self {
        Self {
            surface,
            chart,
            points,
            loops,
            band,
            walks: vec![None; loops.len()],
        }
    }

    /// Whether `loops[l]`'s left side, under the chart normal, holds the
    /// singular point `x` (module docs).
    fn left_holds(
        &mut self,
        l: usize,
        singularity: Singularity,
        x: Point3<T>,
    ) -> Result<bool, Unread<T>> {
        let side = |why| Unread::Side { r#loop: l, why };
        if let Surface::Sphere { frame, radius, .. } = *self.surface {
            let center = frame.origin();
            match sphere_pole_left(center, radius.get(), x, self.loops[l], self.band) {
                PoleLeft::Read(left) => return Ok(left),
                PoleLeft::Straddle => return Err(side(SideUnread::Straddle)),
                PoleLeft::Banded(cause) => return Err(side(SideUnread::Banded(cause))),
                PoleLeft::Held(at, cause) => return Err(side(SideUnread::InBand(at, cause))),
                PoleLeft::Cusp(kind, zero) => return Err(side(SideUnread::Cusp(kind, zero))),
                PoleLeft::NoClosedForm => {}
            }
        }
        let (chart, points, edges, band) = (self.chart, self.points, self.loops[l], self.band);
        let kept = &mut self.walks[l];
        if kept.is_none() {
            *kept = walk_loop(chart, points, edges, band);
        }
        let walk = kept.ok_or(Unread::Loop { r#loop: l })?;
        loop_holds_on_left(&walk, singularity).map_err(side)
    }

    /// **Whether the singular point lies on the face's side of every
    /// loop**; a loop that places it on its other side settles it
    /// outside, whatever any other loop reads ([`climb_every`]). One question,
    /// [`ChartSingularityRead::InFace`]: which loop left it outside is on no
    /// record, and its reader goes on from yes or no.
    fn holds(
        &mut self,
        singularity: Singularity,
        x: Point3<T>,
        sense: crate::FaceSense,
    ) -> Result<bool, Unread<T>> {
        let bounding: Vec<usize> = (0..self.loops.len())
            .filter(|&l| crate::chart_image::bounds_area(self.loops[l]))
            .collect();
        // The face is on the left of its loops, under the chart normal,
        // where its polygon is counter-clockwise.
        let face_is_left = crate::PolygonOrientation::of_face(sense).interior_is_left();
        // A loop whose side does not read (a side or a walk: `left_holds`
        // reads nothing else) is ranked as its reading states.
        // any-climb: pin — a_loop_that_leaves_a_pole_outside_answers_past_one_in_band
        climb_every(
            ChartSingularityRead::InFace,
            bounding,
            |l| Ok(self.left_holds(l, singularity, x)? == face_is_left),
            |why: &Unread<T>| Ok(why.refusal()),
        )
    }
}

/// **One loop walked through its surface's chart**, the reading a side
/// of a loop no closed form reads is decided from ([`walk_loop`]): only
/// the walk constructs one.
#[derive(Clone, Copy, Debug)]
pub struct LoopWalk<T> {
    winding: i8,
    area: T,
    error: T,
    nappe: T,
}

impl<T: Real> LoopWalk<T> {
    /// Its winding about the surface axis, in turns: `−1`, `0` or `1`.
    #[must_use]
    pub fn winding(&self) -> i8 {
        self.winding
    }

    /// The signed metric area of its chart image, positive where the
    /// image runs counter-clockwise, as the walk reads it; within
    /// [`Self::error`] of the loop's own. Read only for a loop that does
    /// not wind, whose image closes in the chart.
    #[must_use]
    pub fn area(&self) -> T {
        self.area
    }

    /// The certified bound on [`Self::area`]'s error.
    #[must_use]
    pub fn error(&self) -> T {
        self.error
    }
}

/// The samples one edge starts from, the bound on a refined walk's
/// samples, and the depth past which a step is not bisected.
// work-bound: unspendable — every sample is read, and the steps that are bisected turn on how many
const WALK_SAMPLES: u32 = 16;
// work-bound: cap — the loop is left unread, which import refuses, and so does a sheet's apex at rest
const WALK_BUDGET: usize = 1 << 15;
// work-bound: cap — the loop is left unread, which import refuses, and so does a sheet's apex at rest
const WALK_DEPTH: u32 = 50;

/// One sample of a loop's walk: its carrier parameter, its point, its
/// chart point (`None` on a singular point, which has none), the edge
/// it lies on, and its bisection depth.
#[derive(Clone, Copy)]
struct WalkSample<T: Real> {
    t: T,
    p: Point3<T>,
    uv: Option<Point2<T>>,
    edge: usize,
    depth: u32,
    /// The edge's traversal end: the step after it is a junction with
    /// the next edge's start (or, on a one-edge loop, its own).
    last: bool,
}

/// The `points` that are on the loop of `edges`, as [`place_on_boundary`] places
/// them against it. One that it refuses to place counts: a step past it is then
/// read as the detour round it, and the refusal is on the record.
fn points_on_loop<T: Decide>(
    points: &[(Singularity, Point3<T>)],
    edges: &[LoopEdge<T>],
    band: Band,
) -> Vec<Point3<T>> {
    let corners = traversal_corners(edges);
    let whole = [FaceLoop {
        edges,
        corners: &corners,
    }];
    points
        .iter()
        .filter(|&&point| !matches!(place_on_boundary(&whole, point, band), Ok(None)))
        .map(|&(_, x)| x)
        .collect()
}

/// **The walk of one loop through `chart`**, the reading its sides are
/// decided from where no closed form reads them ([`LoopWalk`]).
///
/// Each edge is sampled along its traversal and read through the chart
/// inverse at `band`. Every step between consecutive samples is held to
/// a certified bound from its carrier's speed `L` (the step's points lie
/// within `r = L·Δt/2` of its samples' midpoint, `m`; a step between two
/// edges is the straight gap between their stored ends):
///
/// - it stays off the surface axis where `ρ_min = ρ(m) − r` is positive,
///   and then turns about it through at most `2r/ρ_min` — a line's
///   exactly its principal step;
/// - its chart `v` moves by at most `2r/a` on a sphere of radius `a`
///   and on a spindle sheet of minor radius `a`, `2r` along a cone's
///   slant, and a circle's by its height range about the axis over
///   `ρ_min`;
/// - so its share of the metric area `−∮ g(v) du` is within
///   `1.5·sup|g′|·Δv·Δu` of the trapezoid the walk sums (`∂g/∂v` is the
///   chart's area element: `a² cos v` on the sphere, `|r + v·sin α|` on a
///   cone, and `a(R + a cos v)` on a spindle sheet of signed major
///   radius `R`. On the sheet `|v| ≤ v*`, where `R + a cos v` runs from
///   `0` at the apexes to `R + a` at `v = 0` for either sign of `R`, so
///   its sup is `a(R + a)`: the sheet's widest radius times `a`).
///
/// A step is bisected until it is certified to turn by less than a
/// sixteenth of a turn, so its principal step is its turn and the steps
/// of a closed loop sum to whole turns; then, for a loop that does not
/// wind, the steps carrying the most error are bisected until the summed
/// bound, rounding included, lies below the area's magnitude, or the
/// budget is spent. A sample on a singular point (one of `points`,
/// decided not clear of it at `band`) has no chart preimage and is
/// skipped: the step across it is read as the nearest representative,
/// which stands for a detour round that point on one side or the other,
/// and so leaves the side of every OTHER singular point as it is; its
/// turn is bounded by half a turn. So is a step within reach of a
/// singular point that lies on the loop (at its band, at a vertex or
/// inside an edge), which no refinement certifies off the axis.
///
/// A bisection of the area refinement can leave a step uncertified
/// (beside a singular point on the loop, the half a detour gave up), so
/// the walk is certified again after each one. Where that bisects, the
/// walk is read only if its area then clears at winding 0; one whose
/// budget is spent first is `None`. A walk that never needed certifying
/// again stands where the budget is spent, its area read against its
/// bound.
///
/// `None` where a sample reads no chart point away from every singular
/// point, fewer than three samples read, a step cannot be certified to
/// turn by less than a sixteenth of a turn (a step the area refinement
/// left included), an edge has no speed bound ([`speed_bound`]), the
/// loop winds more than once, or a walk certified
/// again does not clear its area at winding 0.
#[must_use]
pub fn walk_loop<T: Decide>(
    chart: &ChartInverse<T>,
    points: &[(Singularity, Point3<T>)],
    edges: &[LoopEdge<T>],
    band: Band,
) -> Option<LoopWalk<T>> {
    let shapes: Vec<EdgeShape<'_, T>> = edges
        .iter()
        .map(|e| EdgeShape::of(&e.carrier, chart.frame().axis()))
        .collect::<Option<_>>()?;
    let read = |e: usize, t: T, depth: u32, last: bool| -> Option<WalkSample<T>> {
        let p = edges[e].carrier.eval(t);
        let chart_read = chart.point(p, band);
        let uv = if chart_read.singular {
            let on_point = points.iter().any(|&(_, s)| {
                !matches!(
                    decide(
                        ChartSingularityRead::Sample,
                        Margin::of((s - p).norm()),
                        band
                    ),
                    Ok(Sign::Positive)
                )
            });
            if !on_point {
                return None;
            }
            None
        } else {
            Some(chart_read.uv)
        };
        Some(WalkSample {
            t,
            p,
            uv,
            edge: e,
            depth,
            last,
        })
    };
    let mut samples: Vec<WalkSample<T>> = Vec::new();
    for (k, e) in edges.iter().enumerate() {
        let (a, b) = if e.forward {
            (e.t0, e.t1)
        } else {
            (e.t1, e.t0)
        };
        let n = T::integer(WALK_SAMPLES);
        for i in 0..=WALK_SAMPLES {
            let t = a + (b - a) * T::integer(i) / n;
            samples.push(read(k, t, 0, i == WALK_SAMPLES)?);
        }
    }
    // The singular points on this loop: a step within reach of one is
    // read as the detour round it, as a sample on one is.
    let on_loop = points_on_loop(points, edges, band);
    let shape = Shape::of(chart, on_loop, band.escalate_width().at::<T>())?;
    // Certifies every step's turn, bisecting where it is not: whether it
    // bisected, or `None` where the depth or the budget is spent first.
    let certify = |samples: &mut Vec<WalkSample<T>>| {
        let mut bisected = false;
        loop {
            let wide: Vec<usize> = (0..samples.len())
                .filter(|&i| {
                    let (s, q) = (samples[i], samples[(i + 1) % samples.len()]);
                    !s.last && step_bound(&shape, &shapes, s, q).is_none()
                })
                .collect();
            if wide.is_empty() {
                return Some(bisected);
            }
            if !bisect(samples, &wide, &read) {
                return None;
            }
            bisected = true;
        }
    };
    certify(&mut samples)?;
    let mut reading = sum_walk(&shape, &shapes, &samples)?;
    if reading.winding != 0 {
        return Some(reading.walk());
    }
    // Bisect the steps carrying the most error until the area clears
    // its bound, certifying the walk again after each bisection; once
    // that has bisected, the walk stands only where its area clears.
    let mut recertified = false;
    loop {
        if area_clears(&reading.walk()) {
            return Some(reading.walk());
        }
        let total = reading.error;
        let share = total / T::integer(2 * samples.len());
        let heavy: Vec<usize> = reading
            .errors
            .iter()
            .enumerate()
            .filter(|&(i, &e)| !samples[i].last && !below(e, share))
            .map(|(i, _)| i)
            .collect();
        if heavy.is_empty() || !bisect(&mut samples, &heavy, &read) {
            break;
        }
        recertified |= certify(&mut samples)?;
        let next = sum_walk(&shape, &shapes, &samples)?;
        if recertified && next.winding != 0 {
            return None;
        }
        reading = next;
    }
    (!recertified).then(|| reading.walk())
}

/// Whether a winding-free walk's area clears its error bound, its
/// reading wholly on one side of zero (`ChartSingularityRead::LoopSide`).
fn area_clears<T: Decide>(walk: &LoopWalk<T>) -> bool {
    matches!(
        decide(
            ChartSingularityRead::LoopSide,
            Margin::sign_of(walk.area.abs() - walk.error),
            Band::enclosure_sign()
        ),
        Ok(Sign::Positive)
    )
}

/// Bisects the steps after the samples at `at` (each within one edge),
/// within the walk's depth and budget. Whether any was bisected.
fn bisect<T: Decide>(
    samples: &mut Vec<WalkSample<T>>,
    at: &[usize],
    read: &impl Fn(usize, T, u32, bool) -> Option<WalkSample<T>>,
) -> bool {
    let mut inserted = 0;
    for &i in at {
        let i = i + inserted;
        let (s, q) = (samples[i], samples[(i + 1) % samples.len()]);
        let depth = s.depth.max(q.depth);
        if depth >= WALK_DEPTH || samples.len() >= WALK_BUDGET {
            continue;
        }
        let Some(m) = read(s.edge, geom::mid_param(s.t, q.t), depth + 1, false) else {
            continue;
        };
        samples.insert(i + 1, m);
        inserted += 1;
    }
    inserted > 0
}

/// The chart a walk runs on, as its error bound reads it.
struct Shape<T: Real> {
    /// The chart's axis, from its frame. Only [`geom::Line::distance`]
    /// reads it, which is correct for any nonzero `dir`, so a unit `dir`
    /// is not a premise here
    /// (`an-axis-reads-its-direction-as-unit-by-convention-not-type`).
    axis: geom::Line<T>,
    kind: ShapeKind<T>,
    /// The singular points on the loop walked.
    on_loop: Vec<Point3<T>>,
    /// The band's escalation, the reach of "on the loop".
    escalate: T,
}

#[derive(Clone, Copy)]
enum ShapeKind<T: Real> {
    /// A sphere of its radius.
    Sphere(T),
    /// A cone.
    Cone(geom::Cone<T>),
    /// A spindle sheet of signed major radius `R` and minor radius `r`.
    Sheet(T, T),
    /// No singular point: no walk is read.
    Other,
}

impl<T: Decide> Shape<T> {
    /// `None` for a spheroid, whose area element has no closed `g` here
    /// yet: its walk is unread ([`Unread::Loop`]).
    fn of(chart: &ChartInverse<T>, on_loop: Vec<Point3<T>>, escalate: T) -> Option<Self> {
        let kind = match chart.arm() {
            ChartArm::Sphere { radius } => ShapeKind::Sphere(radius),
            ChartArm::Cone(cone) => ShapeKind::Cone(cone),
            ChartArm::Spindle { major, minor } => ShapeKind::Sheet(major, minor),
            ChartArm::Spheroid { .. } => return None,
            ChartArm::Plane
            | ChartArm::Cylinder { .. }
            | ChartArm::EllipticCylinder { .. }
            | ChartArm::Torus { .. } => ShapeKind::Other,
        };
        Some(Self {
            axis: chart.frame().axis_line(),
            kind,
            on_loop,
            escalate,
        })
    }

    /// `g(v)`, whose `v`-derivative is the chart's area element over
    /// `du dv`.
    fn g(&self, v: T) -> T {
        match self.kind {
            ShapeKind::Sphere(r) => r.powi(2) * v.sin(),
            // `∫₀ᵛ |r + s·sin α| ds` on the walk's one nappe.
            ShapeKind::Cone(cone) => {
                let rho = cone.radius_along(v);
                let area = (cone.radius() + rho) * v * T::from_f64(0.5);
                rho.select_le_zero(-area, area)
            }
            ShapeKind::Sheet(major, minor) => minor * (major * v + minor * v.sin()),
            ShapeKind::Other => T::zero(),
        }
    }

    /// The coordinate whose sign is the nappe's at `v`: a cone's signed
    /// radius, and `v` on a chart with no nappe.
    fn nappe_at(&self, v: T) -> T {
        match self.kind {
            ShapeKind::Cone(cone) => cone.radius_along(v),
            ShapeKind::Sphere(_) | ShapeKind::Sheet(..) | ShapeKind::Other => v,
        }
    }

    /// A point's distance from the axis.
    fn rho(&self, p: Point3<T>) -> T {
        self.axis.distance(p)
    }
}

/// **A carrier's speed bound** ([`ProvedSpeed`]: proved at every scalar on
/// a clamped spline, and at `f64` to rounding on any other), where
/// its sup over the whole carrier is positive and finite. A sampled arm
/// with no bound settles nothing ([`Unread::Carrier`], and a walk over
/// it [`Unread::Loop`]).
fn speed_bound<T: Decide>(carrier: &Curve3<T>) -> Option<ProvedSpeed<'_, T>> {
    let speed = ProvedSpeed::of(carrier)?;
    let sup = speed.sup().get();
    (geom_core::is_finite_length(sup)
        && matches!(
            decide(
                ChartSingularityRead::SampledSpeed,
                Margin::sign_of(sup),
                Band::enclosure_sign()
            ),
            Ok(Sign::Positive)
        ))
    .then_some(speed)
}

/// What a walk's error bound reads of one edge's carrier: its speed
/// bound ([`speed_bound`]), whether it is a line
/// (whose azimuth is monotone, so a step turns by its principal step),
/// and a circle's height range about the chart axis over its whole turn,
/// `2r·|â × n̂|` (zero for a parallel).
struct EdgeShape<'a, T: Decide> {
    speed: ProvedSpeed<'a, T>,
    line: bool,
    height: Option<T>,
}

impl<'a, T: Decide> EdgeShape<'a, T> {
    fn of(carrier: &'a Curve3<T>, axis: Vec3<T>) -> Option<Self> {
        let speed = speed_bound(carrier)?;
        Some(match *carrier {
            Curve3::Line(_) => Self {
                speed,
                line: true,
                height: None,
            },
            Curve3::Circle(circle) => {
                let n = circle.axis();
                let radius = circle.radius();
                Self {
                    speed,
                    line: false,
                    height: Some(radius * T::from_f64(2.0) * axis.cross(n.normalize()).norm()),
                }
            }
            _ => Self {
                speed,
                line: false,
                height: None,
            },
        })
    }
}

/// The certified error of one step's share of the area ([`walk_loop`]),
/// where the step is certified to turn by less than a sixteenth of a
/// turn, or crosses a skipped sample on a singular point; `None` where
/// it is not.
fn step_bound<T: Decide>(
    shape: &Shape<T>,
    edges: &[EdgeShape<'_, T>],
    s: WalkSample<T>,
    q: WalkSample<T>,
) -> Option<T> {
    let half = T::from_f64(0.5);
    let along = !s.last;
    let reach = if along {
        edges[s.edge]
            .speed
            .sup_between(s.t, q.t)
            .to_meters((q.t - s.t).abs())
            * half
    } else {
        (q.p - s.p).norm() * half
    };
    let positive = |m: T| {
        matches!(
            decide(
                ChartSingularityRead::WalkStep,
                Margin::sign_of(m),
                Band::enclosure_sign()
            ),
            Ok(Sign::Positive)
        )
    };
    let span = reach * T::from_f64(2.0);
    let mid = Point3::new(
        (s.p.x + q.p.x) * half,
        (s.p.y + q.p.y) * half,
        (s.p.z + q.p.z) * half,
    );
    // Within reach of a singular point on the loop: the detour round it.
    let detour = shape
        .on_loop
        .iter()
        .any(|&x| !positive((x - mid).norm() - reach - shape.escalate));
    let (turn, dv) = match (s.uv, q.uv) {
        (Some(a), Some(b)) if !detour => {
            let rho_min = shape.rho(mid) - reach;
            if !positive(rho_min) {
                return None;
            }
            let turn = if along && edges[s.edge].line {
                geom::separation(b.x, a.x)
            } else {
                span / rho_min
            };
            if !positive(T::pi() / T::from_f64(8.0) - turn) {
                return None;
            }
            let dv = match shape.kind {
                ShapeKind::Sphere(r) | ShapeKind::Sheet(_, r) => span / r,
                ShapeKind::Cone(..) | ShapeKind::Other => span,
            };
            let dv = match (along, edges[s.edge].height, shape.kind) {
                (true, Some(height), ShapeKind::Sphere(_)) => dv.min(height / rho_min),
                (true, Some(height), ShapeKind::Cone(cone)) => dv.min(height / cone.slope().cos()),
                _ => dv,
            };
            (turn, dv)
        }
        // Across a skipped sample on a singular point, or within reach
        // of one on the loop: its principal step, at most half a turn.
        _ => (
            T::pi(),
            match shape.kind {
                ShapeKind::Sphere(r) | ShapeKind::Sheet(_, r) => span / r,
                ShapeKind::Cone(..) | ShapeKind::Other => span,
            },
        ),
    };
    let slope = match shape.kind {
        ShapeKind::Sphere(r) => r.powi(2),
        // `R + r cos v ∈ [0, R + r]` on the sheet's window, for either
        // sign of `R` (the doc above).
        ShapeKind::Sheet(major, minor) => minor * (major + minor),
        ShapeKind::Cone(cone) => {
            let rho = |w: WalkSample<T>| w.uv.map_or(T::zero(), |uv| cone.radius_along(uv.y).abs());
            rho(s).max(rho(q)) + cone.slope().sin() * span
        }
        ShapeKind::Other => T::zero(),
    };
    Some(T::from_f64(1.5) * slope * dv * turn)
}

/// A walk's sums: its winding, its area, its bound, and each step's
/// share of the bound. No [`geom_core::Rounded`]: the bound is each
/// step's certified distance from the loop's own area, which the
/// bisection reweighs by step, not only the rounding of the sum's
/// expression.
struct WalkSum<T> {
    winding: i8,
    area: T,
    error: T,
    errors: Vec<T>,
    nappe: T,
}

impl<T: Real> WalkSum<T> {
    fn walk(&self) -> LoopWalk<T> {
        LoopWalk {
            winding: self.winding,
            area: self.area,
            error: self.error,
            nappe: self.nappe,
        }
    }
}

/// Sums a certified walk ([`walk_loop`]). `None` where fewer than three
/// samples read a chart point or the loop winds more than once.
fn sum_walk<T: Decide>(
    shape: &Shape<T>,
    edges: &[EdgeShape<'_, T>],
    samples: &[WalkSample<T>],
) -> Option<WalkSum<T>> {
    let charted: Vec<(usize, Point2<T>)> = samples
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.uv.map(|uv| (i, uv)))
        .collect();
    let m = charted.len();
    if m < 3 {
        return None;
    }
    let n = samples.len();
    let mut errors = vec![T::zero(); n];
    let mut total = T::zero();
    let mut magnitude = T::zero();
    let mut area = T::zero();
    let (mut v_lo, mut v_hi) = (charted[0].1.y, charted[0].1.y);
    for (j, &(i, uv)) in charted.iter().enumerate() {
        (v_lo, v_hi) = (v_lo.min(uv.y), v_hi.max(uv.y));
        let (k, next) = charted[(j + 1) % m];
        // A step is certified under a sixteenth of a turn, except one across
        // a skipped sample on a singular point or within reach of one on the
        // loop, which can be half a turn long ([`step_bound`]). That one
        // stands for a detour round the point on one side or the other. The
        // two sum to windings one apart, so the winding is not every
        // member's; which side of the loop any other point is on is the same
        // by either, and that is what the walk is read for.
        let step = geom_core::period::Period::angle().near(next.x - uv.x, T::zero());
        total = total + step;
        let term = -(shape.g(uv.y) + shape.g(next.y)) * T::from_f64(0.5) * step;
        area = area + term;
        magnitude = magnitude + term.abs();
        // The steps between the two charted samples, a skipped one among
        // them where `k` is not the next.
        let mut i0 = i;
        loop {
            let i1 = (i0 + 1) % n;
            errors[i0] = step_bound(shape, edges, samples[i0], samples[i1])?;
            if i1 == k {
                break;
            }
            i0 = i1;
        }
    }
    // Whole turns by construction: read at the half turns, exactly.
    let pi = T::pi();
    let past = |c: i32| {
        decide(
            ChartSingularityRead::Winding,
            Margin::sign_of(total - pi * T::integer(c)),
            Band::enclosure_sign(),
        )
    };
    let winding = match (past(1).ok()?, past(-1).ok()?) {
        (Sign::Positive, _) => match past(3).ok()? {
            Sign::Negative => 1,
            _ => return None,
        },
        (_, Sign::Negative) => match past(-3).ok()? {
            Sign::Positive => -1,
            _ => return None,
        },
        _ => 0,
    };
    // The sum's own rounding: not a short chain but `m` terms, each a
    // few roundings of a quantity its magnitude bounds, summed with one
    // rounding per addition — Higham's `γ_n·Σ|term|`, `n = m` additions
    // and a term's own four, at `2u` each with room (`u` the unit
    // roundoff, `geom_core::UNIT_ROUNDOFF`).
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let rounding =
        T::integer(2 * (m + 8)) * T::lit(geom_core::lit!(geom_core::UNIT_ROUNDOFF)) * magnitude;
    let error = errors.iter().fold(rounding, |a, &e| a + e);
    Some(WalkSum {
        winding,
        area,
        error,
        errors,
        nappe: shape.nappe_at(v_lo) + shape.nappe_at(v_hi),
    })
}

/// **Whether a walked loop's left side holds the singular point**, under
/// the chart normal (module docs): a winding loop by its winding and,
/// on a cone, its nappe; one that does not wind by its area's sign,
/// where the area clears its error bound (`ChartSingularityRead::LoopSide`).
///
/// # Errors
///
/// [`SideUnread::Straddle`] where the area, or a cone loop's nappe,
/// does not clear its bound.
pub fn loop_holds_on_left<T: Decide>(
    walk: &LoopWalk<T>,
    singularity: Singularity,
) -> Result<bool, SideUnread> {
    match walk.winding {
        0 => {
            if !area_clears(walk) {
                return Err(SideUnread::Straddle);
            }
            Ok(matches!(
                decide(
                    ChartSingularityRead::LoopSide,
                    Margin::sign_of(walk.area),
                    Band::enclosure_sign()
                ),
                Ok(Sign::Negative)
            ))
        }
        w => match singularity {
            Singularity::North | Singularity::SheetApexUp => Ok(w == 1),
            Singularity::South | Singularity::SheetApexDown => Ok(w == -1),
            Singularity::Apex => Ok((w == 1) == (nappe(walk)? == NonzeroSign::Negative)),
            // No walk runs through a spline chart, so none reads a side
            // of one of its collapsed sides.
            Singularity::Side(_) => Err(SideUnread::Straddle),
        },
    }
}

/// **The nappe a cone loop off the apex runs on**: the sign of its
/// samples' signed radius (`ChartSingularityRead::Nappe`). Every step of the walk is
/// certified off the axis, so the loop stays on one nappe and every
/// sample's has its sign: an exact order.
///
/// # Errors
///
/// [`SideUnread::Straddle`] for a slant range that reads no sign.
pub fn nappe<T: Decide>(walk: &LoopWalk<T>) -> Result<NonzeroSign, SideUnread> {
    decide_nonzero(
        ChartSingularityRead::Nappe,
        Margin::sign_of(walk.nappe),
        Band::enclosure_sign(),
    )
    .map_err(|_| SideUnread::Straddle)
}

/// **Whether the singular point lies on the face's side of every
/// loop** — in the face, for a point off its boundary (module docs),
/// read as [`locate`] reads it. A loop that places it on its other side
/// settles it outside, whatever any other loop reads. It answers a point
/// `locate` places at a vertex too, the side its loops leave it on
/// (import's strut tip reads that).
///
/// # Errors
///
/// [`Unread::Loop`] for a loop whose walk states no winding, and
/// [`Unread::Side`] for a side undecided, where no loop settles the point
/// outside. `loops` are the face's chart images, as [`locate`] reads its
/// sides.
pub fn holds<T: Decide>(
    surface: &Surface<T>,
    loops: &[&[LoopEdge<T>]],
    sense: crate::FaceSense,
    singularity: Singularity,
    band: Band,
) -> Result<bool, Unread<T>> {
    let points = singular_points(surface);
    let Some(&(_, x)) = points.iter().find(|(s, _)| *s == singularity) else {
        return Ok(false);
    };
    let Ok(chart) = ChartInverse::of(surface) else {
        return Err(Unread::SplineSide);
    };
    Sides::new(surface, &chart, &points, loops, band).holds(singularity, x, sense)
}

/// **Whether a side of a spline net's rectangle spans more than a
/// point** ([`spline_collapsed_row`] answers none).
#[must_use]
pub fn spline_side_spans<T: Real>(
    net: &geom::NurbsSurface<T>,
    side: crate::ssi::ChartSide,
) -> bool {
    spline_collapsed_row(net, side).is_none()
}

/// **The indices of a side's row of control points**, in the net's
/// storage order (`iu · nv + iv`).
#[must_use]
pub fn side_row<T: Real>(net: &geom::NurbsSurface<T>, side: crate::ssi::ChartSide) -> Vec<usize> {
    use crate::ssi::{ChartAxis, ChartEnd};
    let (nu, nv) = net.control_counts();
    match (side.fixed, side.end) {
        (ChartAxis::U, ChartEnd::Low) => (0..nv).collect(),
        (ChartAxis::U, ChartEnd::High) => {
            (0..nv).map(|iv| (nu.saturating_sub(1)) * nv + iv).collect()
        }
        (ChartAxis::V, ChartEnd::Low) => (0..nu).map(|iu| iu * nv).collect(),
        (ChartAxis::V, ChartEnd::High) => {
            (0..nu).map(|iu| iu * nv + nv.saturating_sub(1)).collect()
        }
    }
}

/// **The control points of the row beside `side`'s own** whose basis
/// functions a run along the side from `a` to `b` meets, the run given in
/// the side's own parameter, either way round. `None` where an end is
/// poison.
///
/// The surface's derivative across the side is, along the run, these
/// points' less the side's own, each by its basis function and its
/// weight and all by one positive factor: a clamped net's first span
/// across the side is not empty. Basis functions and weights are not
/// negative, so where the side's own row lies in a plane, and these
/// points stand to one side of it, the surface leaves the plane to that
/// side all along the run.
///
/// An end exactly at a knot asks nothing of the span past it.
pub fn row_beside<T: geom_core::spline::SpanLocate>(
    net: &geom::NurbsSurface<T>,
    side: crate::ssi::ChartSide,
    (a, b): (T, T),
) -> Option<Vec<geom_core::Point3<T>>> {
    use crate::ssi::{ChartAxis, ChartEnd};
    let (nu, nv) = net.control_counts();
    let (along, across) = match side.fixed {
        ChartAxis::U => (net.knot_values_v(), nu),
        ChartAxis::V => (net.knot_values_u(), nv),
    };
    let beside = match side.end {
        ChartEnd::Low => 1,
        ChartEnd::High => across.checked_sub(2)?,
    };
    let ends = [(a, along.locate(a)?), (b, along.locate(b)?)];
    let first = ends.iter().map(|(_, (lo, _))| lo.span().index()).min()?;
    let last = ends.iter().map(|(_, (_, hi))| hi.span().index()).max()?;
    // Whether both ends lie before span `i` or exactly on the knot that it
    // opens at: the run then has no more than an end in it, and that end is
    // in the span before it too.
    let opens = |i: usize| {
        ends.iter().all(|&(t, (_, hi))| {
            hi.span().index() < i || geom_core::is_exact_zero(t - along.values()[i])
        })
    };
    let last = (first..=last)
        .rev()
        .find(|&i| along.structure().span_is_nonempty(i) && !(i > first && opens(i)))?;
    let window = first - along.degree()..=last;
    Some(
        window
            .map(|k| match side.fixed {
                ChartAxis::U => beside * nv + k,
                ChartAxis::V => k * nv + beside,
            })
            .map(|i| net.control()[i])
            .collect(),
    )
}

/// **A collapsed side of a spline net's rectangle**: the indices of its
/// row's control points ([`side_row`]) where every one is the row's
/// first stored point, and `None` where some is not. The one reading of
/// a collapsed side ([`collapsed_sides`]): a pole a face may lie across
/// with no edge on it, which the section certificate's W1′ and the plane
/// × spline pose's door read before their sweeps.
#[must_use]
pub fn spline_collapsed_row<T: Real>(
    net: &geom::NurbsSurface<T>,
    side: crate::ssi::ChartSide,
) -> Option<Vec<usize>> {
    // A net that is not finite describes no surface, so it has no side
    // to read: its rows are one stored point because they are poison,
    // not because a side collapses. Every side reader asks here.
    if !net.is_finite() {
        return None;
    }
    let row = side_row(net, side);
    let control = net.control();
    let points: Vec<Point3<T>> = row
        .iter()
        .filter_map(|&i| control.get(i).copied())
        .collect();
    (points.len() == row.len() && one_stored_row(&points)).then_some(row)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod row_beside_rows {
    use super::row_beside;
    use crate::ssi::{ChartAxis, ChartEnd, ChartSide};
    use geom_core::Point3;
    use geom_core::spline::KnotVector;

    /// A net of `nu × nv` points, the one at `(iu, iv)` standing at
    /// `x = iu`, `y = iv`; three quadratic spans along each direction.
    fn net() -> geom::NurbsSurface<f64> {
        let knots = || KnotVector::clamped(vec![0., 0., 0., 1., 2., 3., 3., 3.], 2).unwrap();
        let points = (0..5)
            .flat_map(|iu| (0..5).map(move |iv| Point3::new(f64::from(iu), f64::from(iv), 0.0)))
            .collect();
        geom::NurbsSurface::new(knots(), knots(), points, vec![1.0; 25]).unwrap()
    }

    /// Which points along the side are asked, and that every one is of the
    /// row next to the side's own.
    fn asked(fixed: ChartAxis, end: ChartEnd, run: (f64, f64)) -> Vec<f64> {
        let row = match end {
            ChartEnd::Low => 1.0,
            ChartEnd::High => 3.0,
        };
        let points = row_beside(&net(), ChartSide { fixed, end }, run).unwrap();
        points
            .iter()
            .map(|q| {
                let (across, along) = match fixed {
                    ChartAxis::U => (q.x, q.y),
                    ChartAxis::V => (q.y, q.x),
                };
                assert_eq!(across, row, "a point of the next row");
                along
            })
            .collect()
    }

    /// **A run asks the next row's points whose basis functions it meets**,
    /// on each of the four sides, either way round: all five over the whole
    /// side, three inside one span, and none of the span past an end at a
    /// knot. Red where the whole side is asked of a part of it, where the
    /// side's own row or the wrong axis is read, and where an end at a knot
    /// asks the span past it.
    #[test]
    fn a_run_asks_the_points_its_spans_read() {
        for fixed in [ChartAxis::U, ChartAxis::V] {
            for end in [ChartEnd::Low, ChartEnd::High] {
                for ((a, b), want) in [
                    ((0.0, 3.0), 0..5),
                    ((0.2, 0.8), 0..3),
                    ((0.0, 1.0), 0..3),
                    ((1.0, 2.0), 1..4),
                    ((1.0, 2.5), 1..5),
                    ((2.0, 3.0), 2..5),
                ] {
                    let want: Vec<f64> = want.map(f64::from).collect();
                    assert_eq!(asked(fixed, end, (a, b)), want, "{fixed:?} {end:?} {a} {b}");
                    assert_eq!(asked(fixed, end, (b, a)), want, "{fixed:?} {end:?} {b} {a}");
                }
            }
        }
        let side = ChartSide {
            fixed: ChartAxis::U,
            end: ChartEnd::Low,
        };
        assert!(row_beside(&net(), side, (f64::NAN, 1.0)).is_none());
    }
}

/// [`Unread::refusal`], the one ranking of what [`place_on_boundary`]
/// and [`Sides::holds`] keep, stated on the type.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod refusal_rows {
    use geom_core::{Band, Indeterminate, MarginDiag};

    use super::{CarrierUnread, SideUnread, Unread};
    use geom_core::ladder::{Answering, Climb, Refusal, climb};

    fn cause(margin: MarginDiag) -> Indeterminate {
        Indeterminate {
            margin,
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        }
    }

    /// **A point within the band of every point of an edge is unsettled and
    /// undecided, never exempt**: it ranks as a reading a finer band can
    /// settle, and tier 3 reports it rather than passing it.
    #[test]
    fn every_point_of_an_edge_is_unsettled_and_undecided() {
        use super::Undecided;
        let why = Unread::<f64>::EveryPoint { r#loop: 0, edge: 0 };
        assert_eq!(why.refusal(), Refusal::Unsettled);
        assert_eq!(Undecided::of(&why), Some(Undecided::EveryPoint));
    }

    /// **A spheroid's singular points are its two poles**, north first,
    /// at its polar radius along the axis, where its chart's `u` partial
    /// vanishes.
    #[test]
    fn a_spheroids_singular_points_are_its_poles() {
        use super::Singularity;
        use geom::Surface;
        use geom_core::{Point3, Vec3};
        for (a, c) in [(2.5, 1.25), (1.25, 3.0)] {
            let s = Surface::Spheroid {
                frame: geom::Frame::new(
                    Point3::new(-0.5, 4.0, 1.25),
                    Vec3::new(2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0),
                    Vec3::new(1.0 / 3.0, -2.0 / 3.0, 2.0 / 3.0),
                ),
                radii: geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
            };
            let [(first, north), (second, south)] = super::singular_points(&s)[..] else {
                panic!("a spheroid has two poles")
            };
            assert_eq!((first, second), (Singularity::North, Singularity::South));
            let quarter = core::f64::consts::FRAC_PI_2;
            for (pole, v) in [(north, quarter), (south, -quarter)] {
                assert!(pole.distance(s.eval(0.3, v)) < 1e-14, "({a}, {c}) at {v}");
                assert!(s.deriv_u(0.3, v).norm() < 1e-14);
            }
            assert!((north.distance(south) - 2.0 * c).abs() < 1e-14);
        }
    }

    /// **A loop's walk about a spheroid's pole has no shape to read**: a
    /// sphere's at either radius would be another surface's area element.
    #[test]
    fn a_spheroids_walk_has_no_shape() {
        use geom_core::{Point3, Vec3};
        let s = geom::Surface::Spheroid {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radii: geom::SpheroidRadii::<f64>::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let Ok(chart) = super::ChartInverse::of(&s) else {
            panic!("a spheroid is an analytic chart")
        };
        assert!(super::Shape::of(&chart, Vec::new(), 1e-8).is_none());
    }

    /// **Each reading's refusal**: a margin is ranked by itself, a
    /// straddle and a walk that does not read are limits, and a sampled
    /// edge that does not settle is unsettled (it moves with the band and
    /// carries no margin).
    #[test]
    fn each_reading_refuses_as_its_variant_says() {
        let in_band = cause(MarginDiag::value(5e-9));
        let r = |why: Unread<f64>| why.refusal();
        assert_eq!(
            r(Unread::Boundary {
                cause: in_band,
                distance: 0.0
            }),
            Refusal::Margin(in_band)
        );
        assert_eq!(
            r(Unread::Side {
                r#loop: 0,
                why: SideUnread::Banded(in_band)
            }),
            Refusal::Margin(in_band)
        );
        assert_eq!(
            r(Unread::Side {
                r#loop: 0,
                why: SideUnread::Straddle
            }),
            Refusal::Limit
        );
        assert_eq!(r(Unread::Loop { r#loop: 0 }), Refusal::Limit);
        assert_eq!(
            r(Unread::Carrier {
                r#loop: 0,
                edge: 0,
                why: CarrierUnread::Floor
            }),
            Refusal::Unsettled
        );
    }

    /// **A ladder ranks a limit, then a margin, then an unsettled
    /// reading**, whatever order it read them in; an unsettled reading
    /// alone is the refusal.
    #[test]
    fn a_ladder_ranks_limit_then_margin_then_unsettled() {
        let rank =
            |readings: Vec<Unread<f64>>| climb(Answering::First, readings, Unread::rung::<()>);
        let banded = |l, m| Unread::Side {
            r#loop: l,
            why: SideUnread::Banded(cause(m)),
        };
        let got = rank(vec![
            banded(0, MarginDiag::value(5e-9)),
            banded(1, MarginDiag::INVALID),
        ]);
        assert!(
            matches!(got, Climb::Undecided(Unread::Side { r#loop: 1, .. })),
            "{got:?}"
        );
        let carrier = Unread::Carrier {
            r#loop: 0,
            edge: 0,
            why: CarrierUnread::Floor,
        };
        let got = rank(vec![
            carrier.clone(),
            Unread::Boundary {
                cause: cause(MarginDiag::value(5e-9)),
                distance: 5e-9,
            },
        ]);
        assert!(
            matches!(got, Climb::Undecided(Unread::Boundary { .. })),
            "{got:?}"
        );
        let got = rank(vec![carrier]);
        assert!(
            matches!(got, Climb::Undecided(Unread::Carrier { .. })),
            "{got:?}"
        );
    }
}

/// **A point is told off a face's corners by all of them** (ledger row
/// F53), over a box that does not say which is nearest.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod corner_rows {
    use geom::{Curve3, StoresFoot};
    use geom_core::k_stats::detached;
    use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};

    use super::{
        ChartSingularityRead, FaceLoop, Lies, LoopEdge, Singularity, Unread, place_on_boundary,
    };

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// Where a point lies on the loops, or what is left unread.
    type Place<T> = Result<Option<Lies<T>>, Unread<T>>;

    /// Where the origin lies on a right-angled triangle whose corner stands
    /// at `(p, 0)`, its two legs a unit long and leaving it away from the
    /// origin, the corner itself listed last (`2`); and how often a corner
    /// is read on the log, and whether anything is left open there.
    fn placed<T: StoresFoot>(p: T) -> (Place<T>, usize, bool) {
        let (o, h) = (T::zero(), T::from_f64(core::f64::consts::FRAC_1_SQRT_2));
        let at = |x: T, y: T| Point3::new(p + x, y, o);
        let (c, d, b) = (at(h, h), at(h, -h), at(o, o));
        let edge = |from: Point3<T>, along: Vec3<T>, length: T| {
            let line = Curve3::line(from, UnitVec3::along(along));
            LoopEdge::hand_built(line, o, length, true, 0, 1)
        };
        let edges = [
            edge(c, Vec3::new(o, -T::one(), o), h + h),
            edge(d, Vec3::new(-h, h, o), T::one()),
            edge(b, Vec3::new(h, h, o), T::one()),
        ];
        let loops = [FaceLoop {
            edges: &edges,
            corners: &[c, d, b],
        }];
        let (read, record) = detached(|| {
            place_on_boundary(&loops, (Singularity::Apex, Point3::new(o, o, o)), band())
        });
        let record = record.recorded();
        let row = ChartSingularityRead::AtVertex.erased();
        let corner = |of: geom_core::Predicate| row == of;
        (
            read,
            record
                .verdicts
                .iter()
                .filter(|v| corner(v.predicate))
                .count(),
            record.escalations.iter().any(|e| corner(e.predicate())),
        )
    }

    /// Over a box from half a zero to four units off, the far corners'
    /// distances overlap the near one's, and one of them is clear. A member
    /// is at the near corner, so the box is left open, on the record. Red
    /// where one corner that the box could not rank is asked for all: it
    /// answers that the point is at none.
    #[test]
    fn a_corner_not_told_farthest_is_not_passed_over() {
        let zero = band().zero_width().at::<f64>();
        let (member, asked, _) = placed(0.5 * zero);
        assert!(
            matches!(member, Ok(Some(Lies::AtVertex { r#loop: 0, edge: 2 }))) && asked == 1,
            "the member: {member:?}, asked {asked} times"
        );
        let (boxed, _, open) = placed(Interval::from_bounds(0.5 * zero, 4.0));
        assert!(
            matches!(boxed, Err(Unread::Boundary { .. })) && open,
            "the box: {boxed:?}, open {open}"
        );
    }

    /// Where every corner that ties is clear, the box is told off all of
    /// them by one verdict, as its members are.
    #[test]
    fn corners_that_tie_clear_are_clear() {
        for read in [placed(Interval::from_bounds(0.5, 4.0)).1, placed(2.0_f64).1] {
            assert_eq!(read, 1, "one verdict of the corners");
        }
        let (boxed, _, open) = placed(Interval::from_bounds(0.5, 4.0));
        assert!(matches!(boxed, Ok(None)) && !open, "{boxed:?}, open {open}");
    }

    /// A box all within the zero of one corner names it, by one verdict.
    #[test]
    fn a_box_at_a_corner_names_it() {
        let zero = band().zero_width().at::<f64>();
        let (boxed, asked, open) = placed(Interval::from_bounds(0.25 * zero, 0.5 * zero));
        assert!(
            matches!(boxed, Ok(Some(Lies::AtVertex { r#loop: 0, edge: 2 }))) && asked == 1 && !open,
            "{boxed:?}, asked {asked} times, open {open}"
        );
    }
}

/// **A loop through a singular point says which side the other one is on**,
/// at either way round the one it passes through.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod detour_rows {
    use geom::{Curve3, Frame, SpindleSheet, Surface};
    use geom_core::{Band, Decide, Interval, Point3, Size, Tol, Vec3};

    use super::{Singularity, holds};
    use crate::FaceSense;
    use crate::props::LoopEdge;

    /// Half the cap of a spindle sheet: two meridians half a turn apart that
    /// meet at its upper apex, closed by half a parallel. Whether the lower
    /// apex is on the face, each way round it.
    fn half_cap<T: Decide>() -> [Option<bool>; 2] {
        let (o, one, half) = (T::zero(), T::one(), T::from_f64(0.5));
        let z = Vec3::unit_z();
        let sheet = Surface::Spindle {
            frame: Frame::new(Point3::origin(), z, Vec3::unit_x()),
            sheet: SpindleSheet::fixture(-half, one, Tol::witness()),
        };
        let rise = T::pi() / T::from_f64(3.0);
        let meridian = |out: Vec3<T>, aligned, ends: (u32, u32)| {
            let arc = Curve3::circle(
                Point3::origin() - out * half,
                out.cross(z),
                Size::fixture(one),
                out,
            );
            LoopEdge::hand_built(arc, o, rise, aligned, ends.0, ends.1)
        };
        let rim = Curve3::circle(Point3::origin(), z, Size::fixture(half), Vec3::unit_x());
        let edges = [
            meridian(Vec3::unit_x(), true, (0, 1)),
            meridian(-Vec3::unit_x(), false, (1, 2)),
            LoopEdge::hand_built(rim, o, T::pi(), false, 2, 0),
        ];
        let band = Band::linear(Tol::witness()).unwrap();
        [FaceSense::ALONG, FaceSense::AGAINST]
            .map(|sense| holds(&sheet, &[&edges], sense, Singularity::SheetApexDown, band).ok())
    }

    /// The step across the apex is half a turn, which a box leaves astride
    /// the mark; the side it answers is the point's. The winding is not
    /// pinned: it is one more or less by the way the step is taken. Red where
    /// the step is held both ways round: the box then reads no side.
    #[test]
    fn a_half_turn_through_an_apex_leaves_the_other_ones_side_read() {
        let point = half_cap::<f64>();
        assert!(
            matches!(point, [Some(a), Some(b)] if a != b),
            "the far apex is on one side: {point:?}"
        );
        assert_eq!(half_cap::<Interval>(), point);
    }
}

/// **A cone's loops are walked to one answer wherever the cone is held**,
/// from its apex and from two circles of its wall.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod held_cone_rows {
    use geom::{ChartInverse, Cone, ConeSlope, Curve3, Frame, Radius, Surface};
    use geom_core::predicate::NonzeroSign;
    use geom_core::{Band, Point3, Size, Tol, Vec3};

    use super::{Singularity, loop_holds_on_left, nappe, walk_loop};
    use crate::props::LoopEdge;

    /// A rim of the wall, which winds, and a patch of it an eighth of a turn
    /// wide and half a metre high, which does not, on each nappe. The rim
    /// holds the apex on the side its nappe says. The patch does not hold
    /// it, and its area is the wall's own: `∫∫ ρ du dv`.
    #[test]
    fn a_cones_loops_walk_alike_wherever_it_is_held() {
        let band = Band::linear(Tol::witness()).unwrap();
        for k in [0.4_f64, 1e-3, 1.2e-7] {
            let slope = ConeSlope::fixture(k);
            let at = |h: f64| Frame::new(Point3::new(0.0, 0.0, h), Vec3::unit_z(), Vec3::unit_x());
            let circle = |h: f64| {
                let radius = Radius::fixture(1.0 + k * h, Tol::witness());
                Cone::at_circle(at(h), radius, slope)
            };
            // The wall's unit circle on the opening nappe is at the origin,
            // and its mirror image `2/k` under it.
            for (cone, foot) in [
                (Cone::at_apex(at(-1.0 / k), slope), 1.0 / k),
                (circle(0.0), 0.0),
                (circle(0.5), -0.5),
            ] {
                let surface = Surface::Cone(cone);
                let chart = ChartInverse::of(&surface).unwrap();
                for (side, sign) in [(NonzeroSign::Positive, 1.0), (NonzeroSign::Negative, -1.0)] {
                    let base = foot + if sign > 0.0 { 0.0 } else { -2.0 / k };
                    let v = |h: f64| (base + sign * h) / slope.cos();
                    let rim = |h: f64| {
                        let center = cone.held_point() + cone.axis() * (base + sign * h);
                        let radius = Size::fixture(1.0 + k * h);
                        Curve3::circle(center, Vec3::unit_z(), radius, Vec3::unit_x() * sign)
                    };
                    let whole = [LoopEdge::hand_built(
                        rim(0.0),
                        0.0,
                        core::f64::consts::TAU,
                        true,
                        0,
                        0,
                    )];
                    let walk = walk_loop(&chart, &[], &whole, band).unwrap();
                    assert_eq!(nappe(&walk).unwrap(), side, "k = {k:e}");
                    assert_eq!(
                        loop_holds_on_left(&walk, Singularity::Apex).unwrap(),
                        sign < 0.0,
                        "k = {k:e}, nappe {sign}: a rim"
                    );
                    let ruling = |u: f64| {
                        let (p, q) = (surface.eval(u, v(0.0)), surface.eval(u, v(0.5)));
                        (
                            Curve3::line(p, geom_core::UnitVec3::along(q - p)),
                            (q - p).norm(),
                        )
                    };
                    let turn = core::f64::consts::FRAC_PI_4;
                    let ((up, height), (down, _)) = (ruling(turn), ruling(0.0));
                    let patch = [
                        LoopEdge::hand_built(rim(0.0), 0.0, turn, true, 0, 1),
                        LoopEdge::hand_built(up, 0.0, height, true, 1, 2),
                        LoopEdge::hand_built(rim(0.5), 0.0, turn, false, 2, 3),
                        LoopEdge::hand_built(down, 0.0, height, false, 3, 0),
                    ];
                    let walk = walk_loop(&chart, &[], &patch, band).unwrap();
                    let area = sign * turn * height * (1.0 + 0.25 * k);
                    let near = walk.error + 1e-6;
                    assert!(
                        (walk.area - area).abs() <= near && walk.error < area.abs(),
                        "k = {k:e}, nappe {sign}: {} ± {} for {area}",
                        walk.area,
                        walk.error
                    );
                }
            }
        }
    }

    /// **A loop's area is bounded by the wall's radii, wherever the cone is
    /// held**: an oblique section, whose steps move in `u` and `v` at once,
    /// has one bound from the apex and from two circles.
    #[test]
    fn an_oblique_loops_bound_is_one_wherever_its_cone_is_held() {
        let band = Band::linear(Tol::witness()).unwrap();
        for k in [0.4_f64, 1e-3, 1.2e-7] {
            let slope = ConeSlope::fixture(k);
            let at = |h: f64| Frame::new(Point3::new(0.0, 0.0, h), Vec3::unit_z(), Vec3::unit_x());
            let circle = |h: f64| {
                let radius = Radius::fixture(1.0 + k * h, Tol::witness());
                Cone::at_circle(at(h), radius, slope)
            };
            let normal = geom::stated_direction(Vec3::unit_z() + Vec3::unit_x() * 0.5);
            let plane = Surface::Plane {
                frame: Frame::new(Point3::origin(), normal.get(), Vec3::unit_y()),
            };
            // The region itself, whose reach from the apex holds the apex's
            // distance: the cone's opening is read over that.
            let reach = crate::Reach::Ball(crate::ExtentBall::fixture(Point3::origin(), 4.0));
            let section = crate::intersect::plane_cone_section(
                &plane,
                &Surface::Cone(circle(0.0)),
                &reach,
                band,
            );
            let Ok(crate::intersect::PlaneConeSection::TiltedEllipse(ellipse)) = section else {
                panic!("k = {k:e}: an oblique plane cuts an ellipse, {section:?}")
            };
            let turn = core::f64::consts::TAU;
            let whole = [LoopEdge::hand_built(ellipse, 0.0, turn, true, 0, 0)];
            let bounds =
                [Cone::at_apex(at(-1.0 / k), slope), circle(0.0), circle(0.5)].map(|cone| {
                    let chart = ChartInverse::of(&Surface::Cone(cone)).unwrap();
                    walk_loop(&chart, &[], &whole, band).unwrap().error
                });
            assert!(
                bounds[0] > 1e-6 && bounds.iter().all(|b| (b / bounds[0] - 1.0).abs() < 1e-3),
                "k = {k:e}: {bounds:?}"
            );
        }
    }
}

#[cfg(test)]
mod order_rows {
    use geom_core::interval::Interval;

    use super::below;

    /// **The order that chooses what to read logs nothing, at either
    /// lane** (ledger row F53): two corners at one distance, a tie `f64`
    /// decides exactly and an enclosure straddles, leave no row in the
    /// record, and a definite order still orders. Red where `below`
    /// decides on a logged door (`f64` then logs
    /// `ChartSingularityRead::Nearer` Zero that the box lane cannot).
    #[test]
    fn the_order_that_chooses_what_to_read_logs_nothing() {
        let logged = |work: &dyn Fn() -> bool| {
            let (out, record) = geom_core::k_stats::detached(work);
            (out, record.recorded().verdicts.len())
        };
        let tie = Interval::from_bounds(0.25, 0.25 + 1e-16);
        assert_eq!(
            logged(&|| below(0.25_f64, 0.25)),
            (false, 0),
            "a tie at f64"
        );
        assert_eq!(
            logged(&|| below(tie, tie)),
            (false, 0),
            "a straddle at Interval"
        );
        assert_eq!(
            logged(&|| below(0.25_f64, 0.5)),
            (true, 0),
            "an order at f64"
        );
        assert_eq!(
            logged(&|| below(tie, Interval::from_bounds(0.5, 0.5))),
            (true, 0),
            "an order at Interval"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod axis_rows {
    use geom::Curve3;
    use geom_core::interval::Interval;
    use geom_core::lift::Embed;
    use geom_core::predicate::Band;
    use geom_core::{Decide, Point3, Real, Sign, Size, Vec3};

    use super::{
        CarrierUnread, FaceLoop, Lies, Near, Singularity, Unread, nearest_on_edge,
        place_on_boundary, sampled_near,
    };
    use crate::props::LoopEdge;

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// **A refinement out of its bisections says so, met floor or not.** A
    /// circle's arc read by samples against a point in the band of it: with
    /// too few bisections the cap is said, from 24 on with a span at the
    /// floor already; with enough, the nearest sample is decided, in band.
    /// Mutant: a floor met said over the cap.
    #[test]
    fn a_sampled_carrier_out_of_its_cap_says_so() {
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let edge = LoopEdge::hand_built(circle, -0.5, 0.5, true, 0, 1);
        let r = 1.0 + 5e-9;
        let x = Point3::new(r * 0.3_f64.cos(), r * 0.3_f64.sin(), 0.0);
        let cap = geom_core::work::Cap::new(
            &geom_core::work::Counted {
                name: "sampled_carrier_cuts",
                unit: "bisections of a carrier",
            },
            1,
        );
        let mut said = Vec::new();
        for cuts in 1..400 {
            let allowed = core::num::NonZeroU32::new(cuts).unwrap();
            let allowed = geom_core::work::WorkAllowance::times(allowed).of(cap);
            let name = match sampled_near(&edge, x, band(), allowed) {
                Near::Unsettled(CarrierUnread::Spent(out)) => {
                    assert_eq!(out.spent(), allowed.limit());
                    "cap"
                }
                Near::Unsettled(CarrierUnread::Floor) => "floor",
                Near::InBand { .. } => "in band",
                _ => "settled",
            };
            if said.last() != Some(&name) {
                said.push(name);
            }
        }
        assert_eq!(said, ["cap", "in band"]);
    }

    /// **A span at its floor does not answer for the cuts not made**: a
    /// point on the arc is refused at 24 cuts, with one span at its floor,
    /// and read on the arc by a few more, since the sample beside the point
    /// was not read yet.
    #[test]
    fn a_floor_met_before_the_cap_can_be_answered_by_more_cuts() {
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let edge = LoopEdge::hand_built(circle, -0.5, 0.5, true, 0, 1);
        let x = Point3::new(0.3_f64.cos(), 0.3_f64.sin(), 0.0);
        let read = |cuts: u32| {
            let cap = geom_core::work::Cap::new(
                &geom_core::work::Counted {
                    name: "sampled_carrier_cuts",
                    unit: "bisections of a carrier",
                },
                1,
            );
            let times = core::num::NonZeroU32::new(cuts).unwrap();
            let allowed = geom_core::work::WorkAllowance::times(times).of(cap);
            sampled_near(&edge, x, band(), allowed)
        };
        assert!(matches!(read(24), Near::Unsettled(CarrierUnread::Spent(_))));
        assert!(matches!(read(400), Near::On { .. }));
    }

    fn thin(p: Point3<f64>) -> Point3<Interval> {
        Point3::new(
            Interval::from_f64(p.x),
            Interval::from_f64(p.y),
            Interval::from_f64(p.z),
        )
    }

    /// An arc over `(t0, t1)` of the circle about `centre` with `axis`,
    /// `u_ref` and `radius`, at `f64` and at `Interval`.
    fn arcs(
        (centre, axis, u_ref): (Point3<f64>, Vec3<f64>, Vec3<f64>),
        radius: f64,
        (t0, t1): (f64, f64),
    ) -> (LoopEdge<f64>, LoopEdge<Interval>) {
        let c = Curve3::circle(centre, axis, Size::fixture(radius), u_ref);
        let ci = c.fixture_at(Embed);
        (
            LoopEdge::hand_built(c, t0, t1, true, 0, 1),
            LoopEdge::hand_built(
                ci,
                Interval::from_f64(t0),
                Interval::from_f64(t1),
                true,
                0,
                1,
            ),
        )
    }

    /// The reading's name and its record.
    fn read<T: Decide>(
        e: &LoopEdge<T>,
        x: Point3<T>,
    ) -> (&'static str, Vec<(geom_core::Predicate, Sign)>) {
        let (near, rec) = geom_core::k_stats::detached(|| nearest_on_edge(e, x, band()));
        let name = match near {
            Near::Off => "off",
            Near::On { .. } => "on",
            Near::InBand { .. } => "in band",
            Near::EndOpen { .. } => "an end open",
            Near::Unsettled(_) => "unsettled",
            Near::EveryPoint => "every point",
        };
        let logged = rec
            .recorded()
            .verdicts
            .iter()
            .map(|v| (v.predicate, v.sign))
            .collect();
        (name, logged)
    }

    /// **A point on an edge circle's axis is read on its one distance,
    /// alike at both lanes**: every point of the circle is `√(r² + h²)`
    /// from it (`r = 3`, `h = 4`: `5`), so the edge decides off on that
    /// distance alone (`ChartSingularityRead::OnBoundary`), naming no
    /// parameter and walking no sample, at `f64` and on the zero-width
    /// box, with centres out to `1e9`. An arc across the seam
    /// (`[τ − 0.5, τ + 1]`) reads the same: no end gap is read. Red where
    /// the reading takes a foot again (`ChartSingularityRead::InSpan`, or
    /// the sampled walk's `ChartSingularityRead::SampledClear`, is logged).
    #[test]
    fn a_point_on_an_edge_circles_axis_is_read_on_its_one_distance_alike() {
        let tau = core::f64::consts::TAU;
        for o in [0.0, 1e3, 1e6, 1e9] {
            let centre = Point3::new(o, -o, o);
            let x = Point3::new(o, -o, o + 4.0);
            for arc in [(0.5, 2.0), (tau - 0.5, tau + 1.0)] {
                let (e, ei) = arcs((centre, Vec3::unit_z(), Vec3::unit_x()), 3.0, arc);
                let at_f64 = read(&e, x);
                assert_eq!(
                    at_f64,
                    (
                        "off",
                        vec![(
                            crate::chart_singularity::ChartSingularityRead::OnBoundary.erased(),
                            Sign::Positive
                        )]
                    ),
                    "{o:e} {arc:?}: off on the one distance at f64"
                );
                assert_eq!(
                    at_f64,
                    read(&ei, thin(x)),
                    "{o:e} {arc:?}: the lanes read alike"
                );
            }
        }
    }

    /// **A point on the axis of a circle in any frame is read alike at both
    /// lanes.** The axis is `(1, 2, 3)/√14`, centres out to `1e6`, and the
    /// point is `centre + 4·axis` as doubles compute it, which stands about
    /// `1e-16` off the axis. At `f64` that offset has an angle, so the reading
    /// takes a foot, and on the zero-width box it reaches the axis and every
    /// point is as near. Both read the one distance and no end. Red where an
    /// end is read before the distance.
    #[test]
    fn a_point_on_a_tilted_circles_axis_reads_alike_at_both_lanes() {
        let axis = Vec3::new(1.0, 2.0, 3.0) / 14f64.sqrt();
        let u_ref = Vec3::new(2.0, -1.0, 0.0) / 5f64.sqrt();
        for o in [0.0, 1e3, 1e6] {
            let centre = Point3::new(o, -o, o);
            let x = centre + axis * 4.0;
            for arc in [(0.5, 2.0), (-1.0, 4.0), (2.5, 4.0)] {
                let (e, ei) = arcs((centre, axis, u_ref), 3.0, arc);
                let at_f64 = read(&e, x);
                assert_eq!(at_f64.0, "off", "{o:e} {arc:?}: off at f64");
                assert_eq!(at_f64, read(&ei, thin(x)), "{o:e} {arc:?}: alike");
            }
        }
    }

    /// What [`place_on_boundary`] answers of `x` against `e` and its two
    /// vertices, and all that it leaves on the record.
    fn placed<T: Decide>(e: &LoopEdge<T>, x: Point3<T>) -> (String, geom_core::k_stats::Recorded) {
        let corners = [e.t0, e.t1].map(|t| e.carrier.eval(t));
        let loops = [FaceLoop {
            edges: core::slice::from_ref(e),
            corners: &corners,
        }];
        let (lies, rec) = geom_core::k_stats::detached(|| {
            place_on_boundary(&loops, (Singularity::Apex, x), band())
        });
        let name = match lies {
            Ok(None) => "off",
            Ok(Some(Lies::AtVertex { .. })) => "at a vertex",
            Ok(Some(Lies::InsideEdge { .. })) => "inside",
            Err(Unread::Boundary { .. }) => "in band",
            Err(_) | Ok(Some(Lies::Interior | Lies::Outside)) => "unread",
        };
        (name.into(), rec.recorded().clone())
    }

    /// **An edge that a point is off leaves one record, whichever reading said
    /// so**: an arc's circle that passes the point at a distance that the box
    /// takes from the band's zero through the band and clear of it, its near part
    /// off the arc. The ends say off at every member and the distance does not, so
    /// the box leaves nothing open and each member's record is the box's. The
    /// same point beside the arc's middle is left open over the box. Red where the
    /// distance's escalation is kept, or where an edge that is off leaves what
    /// said so.
    #[test]
    fn an_edge_off_by_its_ends_reads_as_one_off_by_its_distance() {
        let axis = Vec3::new(1.0, 2.0, 3.0) / 14f64.sqrt();
        let u_ref = Vec3::new(2.0, -1.0, 0.0) / 5f64.sqrt();
        let side = axis.cross(u_ref);
        let far = 3.0 * band().escalate();
        let at = |angle: f64, by: f64| {
            Point3::origin() + (u_ref * angle.cos() + side * angle.sin()) * (3.0 + by)
        };
        let boxed = |angle: f64| {
            let (a, b) = (at(angle, 0.0), at(angle, far));
            let over = |a: f64, b: f64| Interval::from_bounds(a.min(b), a.max(b));
            Point3::new(over(a.x, b.x), over(a.y, b.y), over(a.z, b.z))
        };
        let (e, ei) = arcs((Point3::origin(), axis, u_ref), 3.0, (0.5, 2.0));
        let (answer, over_box) = placed(&ei, boxed(4.0));
        assert_eq!(answer, "off");
        assert!(
            over_box.escalations.is_empty(),
            "{:?}",
            over_box.escalations
        );
        for part in [0.0, 0.05, 0.2, 0.5, 1.0] {
            let (answer, member) = placed(&e, at(4.0, part * far));
            assert_eq!(answer, "off", "{part}");
            assert_eq!(member.verdicts, over_box.verdicts, "{part}");
            assert_eq!(member.marks, over_box.marks, "{part}");
            assert!(member.escalations.is_empty(), "{part}");
        }
        let (answer, beside) = placed(&ei, boxed(1.2));
        assert_eq!(answer, "in band");
        assert!(!beside.escalations.is_empty(), "the distance is open there");
        // In band of the arc's end, its vertex answers, and no edge is asked.
        let end = at(0.5, 0.15 * far);
        let (here, thinly) = (placed(&e, end), placed(&ei, thin(end)));
        assert_eq!((here.0.as_str(), thinly.0.as_str()), ("in band", "in band"));
        assert!(here.1.marks.is_empty() && thinly.1.marks.is_empty());
        assert_eq!(here.1.verdicts, thinly.1.verdicts);
        assert_eq!(placed(&e, at(1.2, 0.0)).0, "inside");
        assert_eq!(placed(&e, at(1.2, far)).0, "off");
    }

    /// **A loop's walk leaves one record of a point that no edge of it is on,
    /// whichever reading said so**: a quarter of a sphere's belt in a tilted
    /// frame, and a point beside the circle of one of its meridians, below its
    /// foot, at a distance that the box takes from the band's zero through the
    /// band and clear of it; and the pole, as doubles compute it, on the axis of
    /// its two parallels. Red where an edge that a point is off leaves what said
    /// so.
    #[test]
    fn a_loops_walk_reads_a_point_off_it_alike_at_every_member() {
        use super::{Singularity, walk_loop};
        let axis = Vec3::new(1.0, 2.0, 3.0) / 14f64.sqrt();
        let u = Vec3::new(2.0, -1.0, 0.0) / 5f64.sqrt();
        let v = axis.cross(u);
        let (wide, high) = (1.0f64, 0.7f64);
        let w = u * wide.cos() + v * wide.sin();
        let o = Point3::origin();
        let circle = |centre, axis, radius, u_ref| {
            Curve3::circle(centre, axis, Size::fixture(radius), u_ref)
        };
        let sides = [
            (circle(o, axis, 1.0, u), wide, true, (0, 1)),
            (circle(o, w.cross(axis), 1.0, w), high, true, (1, 2)),
            (
                circle(o + axis * high.sin(), axis, high.cos(), u),
                wide,
                false,
                (2, 3),
            ),
            (circle(o, u.cross(axis), 1.0, u), high, false, (3, 0)),
        ];
        let edges: Vec<LoopEdge<f64>> = (sides.iter())
            .map(|(c, end, forward, (a, b))| {
                LoopEdge::hand_built(c.clone(), 0.0, *end, *forward, *a, *b)
            })
            .collect();
        let boxed: Vec<LoopEdge<Interval>> = (sides.iter())
            .map(|(c, end, forward, (a, b))| {
                let (from, to) = (Interval::from_f64(0.0), Interval::from_f64(*end));
                LoopEdge::hand_built(c.fixture_at(Embed), from, to, *forward, *a, *b)
            })
            .collect();
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(o, axis, u),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        fn walked<T: Decide>(
            ball: &geom::Surface<T>,
            edges: &[LoopEdge<T>],
            x: Point3<T>,
        ) -> geom_core::k_stats::Recorded {
            let chart = geom::ChartInverse::of(ball).expect("a sphere has a chart");
            let (walk, rec) = geom_core::k_stats::detached(|| {
                walk_loop(&chart, &[(Singularity::North, x)], edges, band())
            });
            assert_eq!(walk.expect("the loop is walked").winding(), 0);
            rec.recorded().clone()
        }
        let far = 3.0 * band().escalate();
        let below = u * 0.5f64.cos() - axis * 0.5f64.sin();
        let at = |by: f64| o + below * (1.0 + by);
        let (a, b) = (at(0.0), at(far));
        let over = |a: f64, b: f64| Interval::from_bounds(a.min(b), a.max(b));
        let beside = Point3::new(over(a.x, b.x), over(a.y, b.y), over(a.z, b.z));
        let ball_in = ball.fixture_at(Embed);
        let over_box = walked(&ball_in, &boxed, beside);
        assert!(
            over_box.escalations.is_empty(),
            "{:?}",
            over_box.escalations
        );
        for part in [0.0, 0.05, 0.2, 0.5, 1.0] {
            for member in [
                walked(&ball, &edges, at(part * far)),
                walked(&ball_in, &boxed, thin(at(part * far))),
            ] {
                assert_eq!(member.verdicts, over_box.verdicts, "{part}");
                assert_eq!(member.marks, over_box.marks, "{part}");
                assert!(member.escalations.is_empty(), "{part}");
            }
        }
        let pole = o + axis;
        let (here, thinly) = (
            walked(&ball, &edges, pole),
            walked(&ball_in, &boxed, thin(pole)),
        );
        assert_eq!(here.verdicts, thinly.verdicts, "the pole");
        assert_eq!(here.marks, thinly.marks, "the pole");
    }

    /// An arc about whose circle a box is wide enough to read a whole turn: its
    /// spans as drawn, or a hair short of the whole circle.
    fn wide_arc<T: Decide>(near_whole: bool, by: T) -> LoopEdge<T> {
        let k = T::from_f64;
        let v = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
        let centre = Point3::new(
            k(0.591_936_687_643_008_8) + by,
            k(0.026_103_753_577_751_13),
            k(0.308_844_036_885_935_5),
        );
        let circle = Curve3::circle(
            centre,
            v(
                -0.215_360_906_542_573_5,
                -0.712_409_627_952_895_8,
                -0.667_901_341_466_82,
            ),
            Size::fixture(k(0.637_613_146_858_716_1)),
            v(
                -0.259_896_011_613_045_9,
                -0.617_469_316_513_616_7,
                0.742_418_821_361_526_9,
            ),
        );
        let t0 = -8.514_103_621_686_612;
        let t1 = if near_whole {
            t0 + core::f64::consts::TAU - 1e-3
        } else {
            -6.486_703_631_513_446
        };
        LoopEdge::hand_built(circle, k(t0), k(t1), false, 0, 1)
    }

    /// The point on that arc as drawn, `aside` of it.
    fn on_wide_arc<T: Decide>(aside: f64, by: T) -> Point3<T> {
        let k = T::from_f64;
        let (x, y, z) = (
            0.901_965_304_443_470_1,
            -0.401_968_995_063_004_54,
            0.665_476_205_474_796_5,
        );
        Point3::new(k(x + aside) + by, k(y), k(z))
    }

    /// What the walk of `edges` records of the point `x`, on a chart far off,
    /// whose walk ends once it has asked which points are on the loop.
    fn walked<T: Decide>(edges: &[LoopEdge<T>], x: Point3<T>) -> geom_core::k_stats::Recorded {
        let k = T::from_f64;
        let far = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(k(37.0), k(1e9), k(41.0)),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(k(2.0), geom_core::Tol::witness()),
        };
        let chart = geom::ChartInverse::of(&far).expect("a sphere has a chart");
        let (_, rec) = geom_core::k_stats::detached(|| {
            super::walk_loop(&chart, &[(super::Singularity::North, x)], edges, band())
        });
        rec.recorded().clone()
    }

    /// **No box says off over a member that stands on the edge**: the box moves
    /// the point and the circle apart by up to 0.6 of a radius of 0.64, so the
    /// foot's enclosure is a whole turn, past the edge's end by a turn's copy,
    /// while most members' feet are inside the arc. The box is left open, a
    /// smaller one settles it, and one of no width answers as its member. By
    /// both readers. Red where the gap from an end holds the one copy that the
    /// box is named on, and where an end left open answers off.
    #[test]
    fn a_box_a_turn_wide_says_no_point_off_that_a_member_has_on() {
        let open = |r: &geom_core::k_stats::Recorded| {
            let unread =
                |m: &geom_core::k_stats::Mark| m.candidate().is_some_and(|(c, _)| !c.answered());
            !r.escalations.is_empty() || r.marks.iter().any(unread)
        };
        let over = |w: f64| Interval::from_bounds(-w, w);
        for near_whole in [false, true] {
            for aside in [0.0, 0.02, 0.05] {
                let label = format!("{aside} aside, near a whole turn {near_whole}");
                let edge = wide_arc(near_whole, over(0.3));
                let x = on_wide_arc(aside, over(0.3));
                let (answer, rec) = placed(&edge, x);
                assert!(answer != "off", "{label}: {answer}");
                assert!(!rec.escalations.is_empty(), "{label}: what is open stands");
                let edges = core::slice::from_ref(&edge);
                assert!(open(&walked(edges, x)), "{label}: by the walk");
            }
        }
        // The member on the arc, and boxes of it.
        for near_whole in [false, true] {
            let member = placed(&wide_arc(near_whole, 0.0), on_wide_arc(0.0, 0.0));
            assert_eq!(member.0, "inside");
            let thin = placed(
                &wide_arc(near_whole, over(0.0)),
                on_wide_arc(0.0, over(0.0)),
            );
            assert_eq!(thin.0, "inside", "at no width");
            assert_eq!(thin.1.verdicts, member.1.verdicts);
            assert_eq!(thin.1.marks, member.1.marks);
            // Clear of the arc, a box a thirtieth as wide decides it.
            let small = placed(
                &wide_arc(near_whole, over(0.01)),
                on_wide_arc(0.2, over(0.01)),
            );
            assert!(
                small.0 == "off" && !open(&small.1),
                "a smaller box: {}",
                small.0
            );
        }
        // An edge that a point stands on is on the record by its name.
        let on = placed(&wide_arc(false, 0.0), on_wide_arc(0.0, 0.0)).1;
        let stands = on
            .marks
            .iter()
            .filter_map(geom_core::k_stats::Mark::candidate);
        assert_eq!(stands.count(), 1, "{:?}", on.marks);
    }

    /// **A point at a vertex is on its loop alike at a point and over a thin
    /// box**, whichever edge's start it is, by the walk as by the reader that it
    /// asks through: the corners are asked before any edge. Red where the walk
    /// asks an edge that arrives at the vertex, whose end the box then leaves
    /// open.
    #[test]
    fn a_point_at_any_vertex_is_on_the_walked_loop_and_nothing_is_open() {
        let axis = Vec3::new(1.0, 2.0, 3.0) / 14f64.sqrt();
        let u = Vec3::new(2.0, -1.0, 0.0) / 5f64.sqrt();
        let v = axis.cross(u);
        let corner = |k: usize| {
            let (sin, cos) = (2.1 * k as f64).sin_cos();
            Point3::origin() + u * cos + v * sin
        };
        let sides = [0, 1, 2].map(|k| {
            let (a, b) = (corner(k), corner((k + 1) % 3));
            let d = b - a;
            let line = Curve3::line(a, geom_core::UnitVec3::along(d));
            (line, d.norm())
        });
        let edges: Vec<LoopEdge<f64>> = (sides.iter().enumerate())
            .map(|(k, (c, end))| {
                LoopEdge::hand_built(c.clone(), 0.0, *end, true, k as u32, (k as u32 + 1) % 3)
            })
            .collect();
        let boxed: Vec<LoopEdge<Interval>> = (sides.iter().enumerate())
            .map(|(k, (c, end))| {
                let (from, to) = (Interval::from_f64(0.0), Interval::from_f64(*end));
                LoopEdge::hand_built(
                    c.fixture_at(Embed),
                    from,
                    to,
                    true,
                    k as u32,
                    (k as u32 + 1) % 3,
                )
            })
            .collect();
        for k in 0..3 {
            let x = corner(k);
            let read = |edges: &[LoopEdge<f64>]| {
                let corners = crate::chart_singularity::traversal_corners(edges);
                let whole = [FaceLoop {
                    edges,
                    corners: &corners,
                }];
                geom_core::k_stats::detached(|| {
                    place_on_boundary(&whole, (Singularity::Apex, x), band())
                })
            };
            let thinly = {
                let corners = crate::chart_singularity::traversal_corners(&boxed);
                let whole = [FaceLoop {
                    edges: &boxed,
                    corners: &corners,
                }];
                geom_core::k_stats::detached(|| {
                    place_on_boundary(&whole, (Singularity::Apex, thin(x)), band())
                })
            };
            let point = read(&edges);
            assert!(
                matches!(point.0, Ok(Some(Lies::AtVertex { .. }))),
                "vertex {k}"
            );
            assert!(
                matches!(thinly.0, Ok(Some(Lies::AtVertex { .. }))),
                "vertex {k}, boxed"
            );
            assert!(thinly.1.recorded().escalations.is_empty(), "vertex {k}");
            assert_eq!(
                point.1.recorded().verdicts,
                thinly.1.recorded().verdicts,
                "vertex {k}"
            );
            let (at, over) = (walked(&edges, x), walked(&boxed, thin(x)));
            assert!(over.escalations.is_empty(), "vertex {k}, by the walk");
            assert_eq!(at.verdicts, over.verdicts, "vertex {k}, by the walk");
            assert_eq!(at.marks, over.marks, "vertex {k}, by the walk");
        }
    }

    /// **A point that is not placed against a loop counts as on it**: beside an
    /// arc's middle, off it, in the band and on it. Red where a refusal to place
    /// it is taken for "off", which would let the walk step past a singular point.
    #[test]
    fn a_point_that_is_not_placed_against_a_loop_is_held_on_it() {
        let (arc, _) = arcs(
            (Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            1.0,
            (0.0, 2.0),
        );
        for (off, on) in [(0.0, 1), (4e-9, 1), (1e-3, 0)] {
            let out = 1.0 + off;
            let x = Point3::new(out * 1f64.cos(), out * 1f64.sin(), 0.0);
            let points = [(super::Singularity::North, x)];
            let held = super::points_on_loop(&points, core::slice::from_ref(&arc), band());
            assert_eq!(held.len(), on, "{off:e} off the arc");
        }
    }

    /// **A circle within the band of a point on its axis, whose vertex
    /// stands off it, refuses naming no place**: every point of the edge
    /// is on, so its vertex would be too were it on its carrier. Here the
    /// vertex is `1` away, read off, and the edge refuses
    /// [`Unread::EveryPoint`] at both lanes rather than name one point.
    #[test]
    fn every_point_of_an_edge_within_the_band_refuses_naming_no_place() {
        let x = Point3::new(1.0, 2.0, 3.0);
        let tau = core::f64::consts::TAU;
        let (e, ei) = arcs((x, Vec3::unit_z(), Vec3::unit_x()), 1e-10, (0.0, tau));
        let corner = Point3::new(2.0, 2.0, 3.0);
        let read = place_on_boundary(
            &[FaceLoop {
                edges: &[e],
                corners: &[corner],
            }],
            (Singularity::Apex, x),
            band(),
        );
        assert!(
            matches!(read, Err(Unread::EveryPoint { r#loop: 0, edge: 0 })),
            "f64: {read:?}"
        );
        let read = place_on_boundary(
            &[FaceLoop {
                edges: &[ei],
                corners: &[thin(corner)],
            }],
            (Singularity::Apex, thin(x)),
            band(),
        );
        assert!(
            matches!(read, Err(Unread::EveryPoint { r#loop: 0, edge: 0 })),
            "Interval: {read:?}"
        );
    }
}

#[cfg(test)]
#[path = "pole_question_rows.rs"]
mod pole_question_rows;
