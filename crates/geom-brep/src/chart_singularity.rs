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
use geom_core::ladder::{Answering, Climb, Refusal, Rung, climb};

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
/// `Approx` read through its fitted net; none for a plane, a cylinder or
/// a ring torus.
pub fn singular_points<T: Real>(surface: &Surface<T>) -> Vec<(Singularity, Point3<T>)> {
    match surface {
        Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Torus { .. } => Vec::new(),
        Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Cone { .. }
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
        ChartArm::Cone { .. } => vec![(Singularity::Apex, axis.origin)],
        ChartArm::Spindle { major, minor } => sheet_apexes(axis, major, minor).to_vec(),
        ChartArm::Plane | ChartArm::Cylinder { .. } | ChartArm::Torus { .. } => Vec::new(),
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
    /// question, never this one: tier 3 exempts a pole an unsettled edge
    /// or an unread walk meets ([`Undecided::of`]), and the import pass
    /// refuses both.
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
/// The edges are a search ([`asked`]).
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
        let near = asked(EDGES_THROUGH, [l, k], || {
            if under_a_side {
                Near::Unsettled(CarrierUnread::RationalUnderASide)
            } else {
                nearest_on_edge(e, x, band)
            }
        });
        match near {
            Near::Off => Rung::Passes,
            Near::On { t } => Rung::Answers(Lies::InsideEdge {
                r#loop: l,
                edge: k,
                t,
            }),
            Near::InBand { cause, distance } => Unread::Boundary { cause, distance }.rung(),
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

/// The edges of a loop that a singular point of its chart lies on, at an end
/// or inside ([`walk_loop`]).
const EDGES_ON_LOOP: SearchSite = SearchSite::new(
    "chart_singularity_loop_edges",
    "the edges of a loop that a chart's singular point lies on",
);

/// **Whether a point is on an edge, asked as one candidate of a search**
/// ([`read_candidate`]): the one way that a reader asks [`nearest_on_edge`].
///
/// An edge that the point is off leaves nothing on the record, whichever
/// reading said so, since at every member of a box the point is off it. Which
/// one says so is not every member's: a point on a circle's axis has no nearest
/// point there, and one a rounding off it has. Any other leaves its name and
/// all that `near` read, and one that is off over a reading left open is
/// undecided by its name.
fn asked<T>(site: SearchSite, place: [usize; 2], near: impl FnOnce() -> Near<T>) -> Near<T> {
    read_candidate(site, place, || {
        let near = near();
        (near.read(), near)
    })
}

/// Where a point lies against one edge's carrier.
enum Near<T> {
    /// No interior point of the edge is within the band's escalation.
    Off,
    /// On the edge's interior point at carrier parameter `t`.
    On { t: T },
    /// The distance to its nearest interior point is in band.
    InBand { cause: Indeterminate, distance: T },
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
            Self::InBand { .. } | Self::Unsettled(_) | Self::EveryPoint => CandidateRead::Unread,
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
/// ([`on_boundary`]), inside its caller's search ([`asked`]): the closed-form
/// [`foot`] where there is one; a circle
/// every point of which is equally near `x` on that one distance, naming no
/// parameter; any other carrier by [`sampled_near`].
///
/// A foot's distance is read first. Clear of the band, the edge is off,
/// wherever on its carrier the foot stands. Otherwise the edge is off where the
/// foot is at an end of its interval or past it: the ends are vertices, which
/// [`place_on_boundary`] reads before any edge. An end decided so is off at
/// every member of a box, whatever the distance reads there, and the distance's
/// escalation is dropped. An end left open keeps its escalation, which has the
/// box split; at a point scalar none is, the order being exact.
///
/// The one distance of a point on a circle's axis, decided zero, would put
/// every point of the edge, its vertices among them, within the band of `x`,
/// and a vertex on its carrier is then read at `x` first
/// ([`place_on_boundary`]). So it refuses [`Near::EveryPoint`], naming that
/// premise, rather than name one point of the edge as the place.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, door: the distance and the two ends are one question, whether the point is off the edge; one that decides it off drops the other's escalation"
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
    let near = sealed(|| decide_near(t, (e.carrier.eval(t) - x).norm(), band));
    if matches!(near.look(), Near::Off) {
        return near.splice();
    }
    let span = Span::new(&e.carrier, (t0, t1));
    let ends = sealed(|| {
        [SpanEnd::Start, SpanEnd::Stop]
            .map(|end| strictly_inside(span.end_gap(t, end, GapMeter::Clear)))
    });
    if ends.look().contains(&Some(false)) {
        near.superseded();
        ends.superseded();
        return Near::Off;
    }
    let near = near.splice();
    if ends.splice().contains(&None) {
        return Near::Off;
    }
    near
}

/// **Whether a gap from an edge's end is strictly positive**, an exact order
/// (`ChartSingularityRead::InSpan`), or `None` where the enclosure holds zero:
/// the edge's interval ends at its vertices, read before it
/// ([`place_on_boundary`]). The gap is the span's
/// ([`Span::end_gap`]), metered at the least speed over it, under which a
/// decided `Positive` is sound. [`foot`] names the parameter at or past
/// the edge's first end, the door's premise for reading no period.
fn strictly_inside<T: Decide>(gap: Margin<T>) -> Option<bool> {
    let read = geom_core::k_stats::prove(ChartSingularityRead::InSpan, gap);
    read.ok().map(|side| side == Sign::Positive)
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
    walks: Vec<Option<Option<LoopWalk<T>>>>,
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
        let walk = (*self.walks[l].get_or_insert_with(|| walk_loop(chart, points, edges, band)))
            .ok_or(Unread::Loop { r#loop: l })?;
        loop_holds_on_left(&walk, singularity).map_err(side)
    }

    /// **Whether the singular point lies on the face's side of every
    /// loop**; a loop that places it on its other side settles it
    /// outside, whatever any other loop reads.
    fn holds(
        &mut self,
        singularity: Singularity,
        x: Point3<T>,
        sense: crate::FaceSense,
    ) -> Result<bool, Unread<T>> {
        // The ladder ([`climb`]) whose answer is a loop that leaves `x`
        // outside: any one does, alike ([`Answering::Any`]).
        let bounding: Vec<usize> = (0..self.loops.len())
            .filter(|&l| crate::chart_image::bounds_area(self.loops[l]))
            .collect();
        // The face is on the left of its loops, under the chart normal,
        // where its polygon is counter-clockwise.
        let face_is_left = crate::PolygonOrientation::of_face(sense).interior_is_left();
        // A loop whose side does not read (a side or a walk: `left_holds`
        // reads nothing else) is ranked as its reading states.
        // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
        let outside = climb(Answering::Any, bounding, |l| {
            match self.left_holds(l, singularity, x) {
                Ok(left) if left != face_is_left => Rung::Answers(()),
                Ok(_) => Rung::Passes,
                Err(why) => why.rung(),
            }
        });
        match outside {
            Climb::Answered { .. } => Ok(false),
            Climb::Undecided(why) => Err(why),
            Climb::Passed => Ok(true),
        }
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
    nappe_v: T,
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
///   chart's area element: `a² cos v` on the sphere, `sin α · |v|` on a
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
    // Each edge is asked with the vertex that it leaves, as one candidate
    // ([`asked`]), and the first that is not off the point ends the search.
    mark_search(EDGES_ON_LOOP);
    let on_loop: Vec<Point3<T>> = points
        .iter()
        .enumerate()
        .filter(|&(i, &(_, x))| {
            edges.iter().enumerate().any(|(k, e)| {
                let near = asked(EDGES_ON_LOOP, [i, k], || {
                    let leaves = if e.forward { e.t0 } else { e.t1 };
                    match decide_near(leaves, (e.traversal_ends().0 - x).norm(), band) {
                        Near::Off => nearest_on_edge(e, x, band),
                        at_vertex => at_vertex,
                    }
                });
                !matches!(near, Near::Off)
            })
        })
        .map(|(_, &(_, x))| x)
        .collect();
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
enum ShapeKind<T> {
    /// A sphere of its radius.
    Sphere(T),
    /// A cone of half-angle `α`: `sin α`, `cos α`.
    Cone(T, T),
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
            ChartArm::Cone { slope } => ShapeKind::Cone(slope.sin(), slope.cos()),
            ChartArm::Spindle { major, minor } => ShapeKind::Sheet(major, minor),
            ChartArm::Spheroid { .. } => return None,
            ChartArm::Plane | ChartArm::Cylinder { .. } | ChartArm::Torus { .. } => {
                ShapeKind::Other
            }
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
            ShapeKind::Cone(sin, _) => sin * v.abs() * v * T::from_f64(0.5),
            ShapeKind::Sheet(major, minor) => minor * (major * v + minor * v.sin()),
            ShapeKind::Other => T::zero(),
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
                (true, Some(height), ShapeKind::Cone(_, cos)) => dv.min(height / cos),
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
        ShapeKind::Cone(sin, _) => {
            let v = |w: WalkSample<T>| w.uv.map_or(T::zero(), |uv| uv.y.abs());
            sin * (v(s).max(v(q)) + span)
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
    nappe_v: T,
}

impl<T: Real> WalkSum<T> {
    fn walk(&self) -> LoopWalk<T> {
        LoopWalk {
            winding: self.winding,
            area: self.area,
            error: self.error,
            nappe_v: self.nappe_v,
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
        nappe_v: v_lo + v_hi,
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
/// samples' slant (`ChartSingularityRead::Nappe`). Every step of the walk is
/// certified off the axis, so the loop stays on one nappe and every
/// sample's slant has its sign: an exact order.
///
/// # Errors
///
/// [`SideUnread::Straddle`] for a slant range that reads no sign.
pub fn nappe<T: Decide>(walk: &LoopWalk<T>) -> Result<NonzeroSign, SideUnread> {
    decide_nonzero(
        ChartSingularityRead::Nappe,
        Margin::sign_of(walk.nappe_v),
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

/// [`Unread::refusal`], the one ranking of what [`place_on_boundary`]
/// and [`Sides::holds`] keep, stated on the type.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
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

/// Review probe (PR 11855): whole records, a box against its members.
#[cfg(test)]
#[allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
mod rv_hunt {
    use super::*;
    use geom_core::interval::Interval;
    use geom_core::k_stats::Recorded;
    use geom_core::{Point3, Size, Vec3};
    use std::collections::BTreeMap;

    fn band() -> Band { Band::new(1e-9, 1e-8).unwrap() }

    struct Rng(u64);
    impl Rng {
        fn u(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        }
        fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
        fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
        fn dir(&mut self) -> Vec3<f64> {
            loop {
                let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
                let n = v.norm();
                if n > 0.1 && n < 1.0 { return v / n; }
            }
        }
    }

    /// One edge, its centre or origin the only thing a box moves.
    #[derive(Clone, Debug)]
    enum Kind {
        Line { o: Point3<f64>, d: Vec3<f64> },
        Circle { o: Point3<f64>, axis: Vec3<f64>, u: Vec3<f64>, r: f64 },
        Ellipse { o: Point3<f64>, axis: Vec3<f64>, u: Vec3<f64>, a: f64, b: f64 },
        Spline { c: Vec<Point3<f64>> },
    }
    #[derive(Clone, Debug)]
    struct Spec { kind: Kind, t0: f64, t1: f64, fwd: bool }

    fn k<T: Real>(x: f64) -> T { T::from_f64(x) }
    fn kv<T: Real>(v: Vec3<f64>) -> Vec3<T> { Vec3::new(k(v.x), k(v.y), k(v.z)) }
    fn kp<T: Real>(v: Point3<f64>) -> Point3<T> { Point3::new(k(v.x), k(v.y), k(v.z)) }

    fn edge<T: Decide>(s: &Spec, by: Vec3<T>) -> LoopEdge<T> {
        let c: Curve3<T> = match &s.kind {
            Kind::Line { o, d } => Curve3::line(kp::<T>(*o) + by, geom_core::UnitVec3::along(kv(*d))),
            Kind::Circle { o, axis, u, r } => Curve3::circle(
                kp::<T>(*o) + by, kv(*axis), Size::<f64>::fixture(*r).rv_lift(), kv(*u)),
            Kind::Ellipse { o, axis, u, a, b } => Curve3::ellipse(
                kp::<T>(*o) + by, kv(*axis), Size::<f64>::fixture(*a).rv_lift(),
                Size::<f64>::fixture(*b).rv_lift(), kv(*u)).ok().unwrap(),
            Kind::Spline { c } => {
                let net = geom::NurbsCurve3::new(
                    geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                    c.clone(),
                    vec![1.0; 3],
                ).unwrap();
                Curve3::Nurbs(std::sync::Arc::new(net.fixture_at(|x: f64| T::from_f64(x))))
            }
        };
        LoopEdge::hand_built(c, k(s.t0), k(s.t1), s.fwd, 0, 1)
    }
    trait RvLift<T: Real> { fn rv_lift(self) -> Size<T>; }
    impl<T: Real> RvLift<T> for Size<f64> {
        fn rv_lift(self) -> Size<T> { Size::fixture(T::from_f64(self.get())) }
    }

    /// An edge from `a` to `b` of a drawn kind.
    fn join(g: &mut Rng, a: Point3<f64>, b: Point3<f64>, coord: bool) -> Spec {
        let d = b - a;
        let len = d.norm();
        let which = g.n(10);
        if which < 2 {
            return Spec { kind: Kind::Line { o: a, d: d / len }, t0: 0.0, t1: len, fwd: true };
        }
        if which == 2 {
            let m = a + d * 0.5 + g.dir() * (len * g.r(0.1, 1.0));
            return Spec { kind: Kind::Spline { c: vec![a, m, b] }, t0: 0.0, t1: 1.0, fwd: true };
        }
        // A circle through both: the centre on the bisector plane.
        let w = if coord { Vec3::unit_z() } else { g.dir() };
        let e = d / len;
        let side = e.cross(w);
        let side = side / side.norm();
        let h = len * g.r(0.0, 1.2) * if g.u() < 0.5 { -1.0 } else { 1.0 };
        let o = a + d * 0.5 + side * h;
        let axis = e.cross(side);
        let axis = axis / axis.norm() * if g.u() < 0.5 { -1.0 } else { 1.0 };
        let r = (a - o).norm();
        // The seam anywhere, or at the start.
        let ua = (a - o) / r;
        let va = axis.cross(ua);
        let phase = if g.u() < 0.5 { 0.0 } else { g.r(-3.1, 3.1) };
        let u = ua * phase.cos() - va * phase.sin();
        let q = b - o;
        let mut sweep = q.dot(va).atan2(q.dot(ua));
        if sweep <= 0.0 { sweep += core::f64::consts::TAU; }
        let turn = [0.0, 0.0, core::f64::consts::TAU, -core::f64::consts::TAU][g.n(4)];
        let (t0, t1) = (phase + turn, phase + turn + sweep);
        if which == 3 {
            // An ellipse on the same centre, its ends not the loop's points.
            return Spec { kind: Kind::Ellipse { o, axis, u, a: r, b: r * g.r(0.4, 0.95) }, t0, t1, fwd: true };
        }
        Spec { kind: Kind::Circle { o, axis, u, r }, t0, t1, fwd: true }
    }

    fn flip(g: &mut Rng, s: Spec) -> Spec {
        // The same edge run backwards: only a circle, by its other axis.
        if let (Kind::Circle { o, axis, u, r }, true) = (&s.kind, g.u() < 0.4) {
            return Spec { kind: Kind::Circle { o: *o, axis: -*axis, u: *u, r: *r }, t0: -s.t1, t1: -s.t0, fwd: false };
        }
        s
    }

    fn draw_loop(g: &mut Rng, coord: bool, far: f64) -> Vec<Spec> {
        let c = Point3::new(far, -far, far);
        if g.u() < 0.08 {
            // One edge closed on itself, or a hair short of a turn with a chord.
            let axis = if coord { Vec3::unit_z() } else { g.dir() };
            let w = g.dir();
            let u = axis.cross(w); let u = u / u.norm();
            let r = g.r(0.3, 3.0);
            let t0 = g.r(-3.0, 3.0);
            let gap = [0.0, 1e-7, 1e-3][g.n(3)];
            let s = Spec { kind: Kind::Circle { o: c, axis, u, r }, t0, t1: t0 + core::f64::consts::TAU - gap, fwd: true };
            if gap == 0.0 { return vec![s]; }
            let e = edge::<f64>(&s, Vec3::new(0.0, 0.0, 0.0));
            let (a, b) = (e.carrier.eval(s.t0), e.carrier.eval(s.t1));
            let len = (a - b).norm();
            return vec![s, Spec { kind: Kind::Line { o: b, d: (a - b) / len }, t0: 0.0, t1: len, fwd: true }];
        }
        let n = 2 + g.n(3);
        let v: Vec<_> = (0..n).map(|_| c + g.dir() * g.r(0.3, 2.0)).collect();
        (0..n).map(|i| { let s = join(g, v[i], v[(i + 1) % n], coord); flip(g, s) }).collect()
    }

    fn draw_point(g: &mut Rng, lp: &[Spec]) -> (usize, Point3<f64>) {
        let s = &lp[g.n(lp.len())];
        let e = edge::<f64>(s, Vec3::new(0.0, 0.0, 0.0));
        let near = [0.0, 1e-16, 2e-10, 1e-9, 3e-9, 9e-9, 1.1e-8, 1e-7, 1e-5];
        let off = near[g.n(near.len())];
        let by = g.dir() * off;
        let pick = g.n(7);
        match (pick, &s.kind) {
            (0, Kind::Circle { o, axis, .. } | Kind::Ellipse { o, axis, .. }) => {
                let h = [0.0, 1e-9, 0.5, -2.0, 4.0][g.n(5)];
                (0, *o + *axis * h + by)
            }
            (1, Kind::Circle { .. } | Kind::Ellipse { .. }) => {
                // On the carrier past an end.
                let past = [1e-9, 5e-9, 2e-8, 1e-6, 1e-2, 1.0][g.n(6)];
                let t = if g.u() < 0.5 { s.t1 + past } else { s.t0 - past };
                (1, e.carrier.eval(t) + by)
            }
            (2, _) => (2, e.carrier.eval(if g.u() < 0.5 { s.t0 } else { s.t1 }) + by),
            (3, _) => {
                let past = [1e-9, 5e-9, 2e-8, 1e-6, 1e-2][g.n(5)];
                let t = if g.u() < 0.5 { s.t1 - past } else { s.t0 + past };
                (3, e.carrier.eval(t) + by)
            }
            (4 | 5, _) => (4, e.carrier.eval(g.r(s.t0, s.t1)) + by),
            _ => (6, e.carrier.eval(g.r(s.t0, s.t1)) + g.dir() * g.r(0.0, 1.0)),
        }
    }

    /// The answer and the record of each reader.
    fn run<T: Decide>(which: usize, lp: &[Spec], by: Vec3<T>, x: Point3<T>) -> (String, Recorded) {
        let edges: Vec<_> = lp.iter().map(|s| edge::<T>(s, by)).collect();
        if which == 0 {
            let corners: Vec<_> = edges.iter().flat_map(|e| { let (a, b) = e.traversal_ends(); [a, b] }).collect();
            let loops = [FaceLoop { edges: &edges, corners: &corners }];
            let (r, rec) = geom_core::k_stats::detached(|| place_on_boundary(&loops, (Singularity::Apex, x), band()));
            let name = match r {
                Ok(None) => "off".into(),
                Ok(Some(Lies::AtVertex { edge, .. })) => format!("vertex {edge}"),
                Ok(Some(Lies::InsideEdge { edge, .. })) => format!("inside {edge}"),
                Ok(Some(_)) => "?".into(),
                Err(Unread::Boundary { .. }) => "inband".into(),
                Err(Unread::Carrier { edge, why, .. }) => format!("carrier {edge} {:?}", core::mem::discriminant(&why)),
                Err(Unread::EveryPoint { edge, .. }) => format!("every {edge}"),
                Err(_) => "unread".into(),
            };
            (name, rec.recorded().clone())
        } else {
            // A spheroid far off: no sample is singular, and the walk ends at its shape.
            let ball = geom::Surface::<T>::Spheroid {
                frame: geom::Frame::new(kp(Point3::new(37.0, 1e9, 41.0)), Vec3::unit_z(), Vec3::unit_x()),
                radii: geom::SpheroidRadii::<f64>::fixture(2.0, 0.5, geom_core::Tol::witness()).rv(),
            };
            let chart = ChartInverse::of(&ball).ok().unwrap();
            let (r, rec) = geom_core::k_stats::detached(|| walk_loop(&chart, &[(Singularity::North, x)], &edges, band()));
            (format!("{}", r.is_some()), rec.recorded().clone())
        }
    }
    trait Rv<T: Real> { fn rv(self) -> geom::SpheroidRadii<T>; }
    impl<T: Decide> Rv<T> for geom::SpheroidRadii<f64> {
        fn rv(self) -> geom::SpheroidRadii<T> { geom::SpheroidRadii::<T>::fixture(k(2.0), k(0.5), geom_core::Tol::witness()) }
    }

    fn over(c: f64, w: f64) -> Interval { if w == 0.0 { Interval::from_f64(c) } else { Interval::from_bounds(c - w, c + w) } }

    /// A box is open where an escalation stands, or a name says unread.
    fn open(r: &Recorded) -> bool {
        !r.escalations.is_empty() || r.marks.iter().any(|m| m.candidate().is_some_and(|(c, _)| !c.answered()))
    }

    #[test]
    fn rv_hunt_boxes_against_members() {
        let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
        let seed: u64 = std::env::var("RV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
        let mut g = Rng(seed);
        let widths = [0.0, 1e-12, 1e-9, 1e-8, 1e-5, 1e-2, 0.3];
        let mut tally: BTreeMap<(usize, usize, &'static str), usize> = BTreeMap::new();
        let mut kinds: BTreeMap<(usize, usize, usize), usize> = BTreeMap::new();
        let mut shown = 0;
        for i in 0..n {
            let coord = g.u() < 0.3;
            let far = [0.0, 0.0, 1e3, 1e6][g.n(4)];
            let lp = draw_loop(&mut g, coord, far);
            let (kind, x) = draw_point(&mut g, &lp);
            for (wi, &w) in widths.iter().enumerate() {
                for which in 0..2 {
                    // The point's box, or the loop's, or both, each coordinate or one.
                    let mode = g.n(3);
                    let only = g.n(4);
                    let wide = |c: usize, on: bool| if on && (only == 3 || only == c) { w } else { 0.0 };
                    let mode = if lp.iter().any(|s| matches!(s.kind, Kind::Spline { .. })) { 0 } else { mode };
                    let (px, pl) = (mode != 1, mode != 0);
                    let bx = Point3::new(over(x.x, wide(0, px)), over(x.y, wide(1, px)), over(x.z, wide(2, px)));
                    let bl = Vec3::new(over(0.0, wide(0, pl)), over(0.0, wide(1, pl)), over(0.0, wide(2, pl)));
                    let (ans, rec) = run::<Interval>(which, &lp, bl, bx);
                    let is_open = open(&rec);
                    *tally.entry((which, wi, if is_open { "open" } else { "shut" })).or_default() += 1;
                    let mut bad = false;
                    let mut wrong = false;
                    let mut memopen = false;
                    let tries = if w == 0.0 { 1 } else { 9 };
                    let mut parts = String::new();
                    for m in 0..tries {
                        let mut s = |g: &mut Rng, w: f64| if m == 0 { 0.0 } else if m < 5 { if g.u() < 0.5 { -w } else { w } } else { g.r(-w, w) };
                        let mx = Point3::new(x.x + s(&mut g, wide(0, px)), x.y + s(&mut g, wide(1, px)), x.z + s(&mut g, wide(2, px)));
                        let ml = Vec3::new(s(&mut g, wide(0, pl)), s(&mut g, wide(1, pl)), s(&mut g, wide(2, pl)));
                        let (a, r) = run::<f64>(which, &lp, ml, mx);
                        memopen |= open(&r);
                        if !is_open {
                            if r.verdicts != rec.verdicts || r.marks != rec.marks || open(&r) {
                                bad = true;
                                if parts.is_empty() {
                                    let at = r.verdicts.iter().zip(&rec.verdicts).position(|(p, q)| p != q);
                                    let one = |r: &Recorded| at.and_then(|i| r.verdicts.get(i)).map(|v| format!("{:?} {:?}", v.predicate, v.sign));
                                    let names = |r: &Recorded| r.marks.iter().filter_map(|m| m.candidate()).collect::<Vec<_>>();
                                    parts = format!("m{m} {a} at {mx:?} {ml:?}\n   first parting {at:?} f64 {:?} box {:?}; lens {} {}; names {:?} {:?} open {}", one(&r), one(&rec), r.verdicts.len(), rec.verdicts.len(), names(&r), names(&rec), open(&r));
                                }
                            }
                            wrong |= a != ans;
                        }
                    }
                    if bad { *tally.entry((which, wi, "shut-parts")).or_default() += 1; *kinds.entry((which, wi, kind)).or_default() += 1; }
                    if wrong && w > 0.0 && shown < 40 { shown += 1; println!("ANSWER i{i} which{which} w{w:e} box={ans}"); }
                    if wrong { *tally.entry((which, wi, "shut-answer-parts")).or_default() += 1; }
                    if is_open && !memopen { *tally.entry((which, wi, "open-members-shut")).or_default() += 1; }
                    if bad && shown < std::env::var("RV_SHOW").ok().and_then(|s| s.parse().ok()).unwrap_or(4) {
                        shown += 1;
                        println!("PART i{i} which{which} w{w:e} kind{kind} box={ans} far{far:e} mode{mode} only{only}\n  x {x:?}\n  {lp:?}\n  {parts}");
                    }
                }
            }
        }
        for (key, v) in &tally { println!("TALLY {key:?} {v}"); }
        for (key, v) in &kinds { println!("KIND {key:?} {v}"); }
    }

    /// The f64 answers alone, for a digest compared across heads.
    #[test]
    fn rv_f64_answers() {
        use std::hash::{Hash, Hasher};
        let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(20000);
        let mut g = Rng(77);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        for i in 0..n {
            let coord = g.u() < 0.3;
            let far = [0.0, 0.0, 1e3, 1e6][g.n(4)];
            let lp = draw_loop(&mut g, coord, far);
            let (_, x) = draw_point(&mut g, &lp);
            let edges: Vec<_> = lp.iter().map(|s| edge::<f64>(s, Vec3::new(0.0, 0.0, 0.0))).collect();
            let corners: Vec<_> = edges.iter().flat_map(|e| { let (a, b) = e.traversal_ends(); [a, b] }).collect();
            let r = place_on_boundary(&[FaceLoop { edges: &edges, corners: &corners }], (Singularity::Apex, x), band());
            let text = format!("{r:?}");
            (i, &text).hash(&mut h);
            *tally.entry(text.chars().take(22).collect()).or_default() += 1;
        }
        println!("DIGEST {:x} {tally:?}", h.finish());
    }

    /// A point standing exactly at a loop's vertex, and one beside it off every
    /// edge: what each reader leaves open over a box of no width.
    #[test]
    fn rv_a_point_at_a_vertex() {
        let mut g = Rng(5);
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..2000 {
            let n = 2 + g.n(3);
            let v: Vec<_> = (0..n).map(|_| Point3::origin() + g.dir() * g.r(0.3, 2.0)).collect();
            let lp: Vec<_> = (0..n).map(|i| { let s = join(&mut g, v[i], v[(i + 1) % n], false); flip(&mut g, s) }).collect();
            if lp.iter().any(|s| matches!(s.kind, Kind::Spline { .. } | Kind::Ellipse { .. })) { continue; }
            let at = g.n(n);
            let zero = Vec3::new(0.0, 0.0, 0.0);
            let thin = Point3::new(over(v[at].x, 0.0), over(v[at].y, 0.0), over(v[at].z, 0.0));
            let tz = Vec3::new(over(0.0, 0.0), over(0.0, 0.0), over(0.0, 0.0));
            for which in 0..2 {
                let (_, f) = run::<f64>(which, &lp, zero, v[at]);
                let (_, b) = run::<Interval>(which, &lp, tz, thin);
                let key = format!("which{which} at{} f64open={} boxopen={} same={}", usize::from(at > 0), open(&f), open(&b), f.verdicts == b.verdicts && f.marks == b.marks);
                *t.entry(key).or_default() += 1;
            }
        }
        for (k, n) in t { println!("VERTEX {k} {n}"); }
    }

    /// A spline or an ellipse that a point is off, read at `f64`: whether a span
    /// in band leaves an open reading under an answer that is off.
    #[test]
    fn rv_off_a_sampled_edge_over_an_open_span() {
        let mut g = Rng(9);
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..20000 {
            let lp = draw_loop(&mut g, false, 0.0);
            let lp: Vec<_> = lp.into_iter().filter(|s| matches!(s.kind, Kind::Spline { .. } | Kind::Ellipse { .. })).take(1).collect();
            if lp.is_empty() { continue; }
            let e = edge::<f64>(&lp[0], Vec3::new(0.0, 0.0, 0.0));
            let off = [2e-8, 5e-8, 1e-7, 1e-6, 1e-4, 1e-2, 1.0][g.n(7)];
            let x = e.carrier.eval(g.r(lp[0].t0, lp[0].t1)) + g.dir() * off;
            let (a, r) = run::<f64>(0, &lp, Vec3::new(0.0, 0.0, 0.0), x);
            let names: Vec<_> = r.marks.iter().filter_map(|m| m.candidate()).map(|c| c.0).collect();
            *t.entry(format!("off={off:e} {a} esc={} names={names:?}", r.escalations.len().min(1))).or_default() += 1;
        }
        for (k, n) in t { println!("SAMPLED {k} {n}"); }
    }

    /// The counterexample drawn at seed 1, case 9851: a box that reads the point off an arc
    /// that its middle member stands on.
    fn drawn() -> (Spec, Point3<f64>) {
        let e = Spec { kind: Kind::Circle {
            o: Point3::new(0.5919366876430088, 0.026103753577751132, 0.3088440368859355),
            axis: Vec3::new(-0.21536090654257348, -0.7124096279528958, -0.66790134146682),
            u: Vec3::new(-0.2598960116130459, -0.6174693165136167, 0.7424188213615269),
            r: 0.6376131468587161 }, t0: -8.514103621686612, t1: -6.486703631513446, fwd: false };
        (e, Point3::new(0.9019653044434701, -0.40196899506300454, 0.6654762054747965))
    }
    #[test]
    fn rv_drawn_9851() {
        let (s, x) = drawn();
        let e = edge::<f64>(&s, Vec3::new(0.0, 0.0, 0.0));
        let Nearest::At(t) = foot(&e.carrier, x, e.t0) else { panic!() };
        println!("DRAWN member t {t} in ({}, {}) distance {:e}", e.t0, e.t1, (e.carrier.eval(t) - x).norm());
        for w in [0.3, 0.29, 0.25, 0.2, 0.1, 0.01] {
            let by = Vec3::new(over(0.0, w), over(0.0, 0.0), over(0.0, 0.0));
            let bx = Point3::new(over(x.x, w), over(x.y, 0.0), over(x.z, 0.0));
            let ei = edge::<Interval>(&s, by);
            let raw = match ei.carrier.nearest(bx, ei.t0) { Nearest::At(t) => format!("At {t:?}"), Nearest::Every { clearance } => format!("Every {clearance:?}"), _ => "unread".into() };
            let lifted = match foot(&ei.carrier, bx, ei.t0) { Nearest::At(t) => format!("At {t:?} d {:?}", (ei.carrier.eval(t) - bx).norm()), _ => "-".into() };
            let (mut lo, mut hi) = (f64::MAX, f64::MIN);
            let mut on = 0;
            let mut g = Rng(3);
            for _ in 0..4000 {
                let m = edge::<f64>(&s, Vec3::new(g.r(-w, w), 0.0, 0.0));
                let q = Point3::new(x.x + g.r(-w, w), x.y, x.z);
                if let Nearest::At(t) = foot(&m.carrier, q, m.t0) { lo = lo.min(t); hi = hi.max(t); on += usize::from(t > m.t0 && t < m.t1); }
            }
            for which in 0..2 {
                let (a, r) = run::<Interval>(which, core::slice::from_ref(&s), by, bx);
                println!("DRAWN w{w} which{which} {a} open {} esc {} raw {raw} lifted {lifted} members [{lo}, {hi}] inside {on}/4000 names {:?}", open(&r), r.escalations.len(), r.marks.iter().filter_map(|m| m.candidate()).collect::<Vec<_>>());
            }
        }
    }

    /// The same arc, the box's middle member a little off its circle: nothing is open, the middle
    /// member's record is the box's, and a member of the box stands on the arc.
    #[test]
    fn rv_a_box_certifies_a_point_off_an_arc_that_a_member_stands_on() {
        let (s, on) = drawn();
        let zero = Vec3::new(0.0, 0.0, 0.0);
        for aside in [0.0, 0.02, 0.05] {
            let mid = Point3::new(on.x + aside, on.y, on.z);
            let w = 0.3;
            let by = Vec3::new(over(0.0, w), over(0.0, 0.0), over(0.0, 0.0));
            let bx = Point3::new(over(mid.x, w), over(mid.y, 0.0), over(mid.z, 0.0));
            for which in 0..2 {
                let lp = core::slice::from_ref(&s);
                let (ab, b) = run::<Interval>(which, lp, by, bx);
                let (am, m) = run::<f64>(which, lp, zero, mid);
                let (ao, o) = run::<f64>(which, lp, zero, on);
                let same = |p: &Recorded, q: &Recorded| p.verdicts == q.verdicts && p.marks == q.marks;
                println!("CERT aside {aside} which{which}: box {ab} open {} | witness {am} same as box {} | member {ao} same as box {}", open(&b), same(&m, &b), same(&o, &b));
            }
        }
    }

    /// Wide boxes about one arc: what a leaf that would certify (nothing open, the middle member's
    /// record the box's) holds of members that record otherwise.
    #[test]
    fn rv_wide_boxes_about_an_arc() {
        let n: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(40000);
        let mut g = Rng(11);
        let mut t: BTreeMap<(String, &'static str), usize> = BTreeMap::new();
        for _ in 0..n {
            let axis = g.dir();
            let u = axis.cross(g.dir()); let u = u / u.norm();
            let t0 = g.r(-6.0, 6.0);
            let sweep = g.r(0.3, 6.2);
            let s = Spec { kind: Kind::Circle { o: Point3::origin(), axis, u, r: 1.0 }, t0, t1: t0 + sweep, fwd: true };
            let e = edge::<f64>(&s, Vec3::new(0.0, 0.0, 0.0));
            let mid = e.carrier.eval(g.r(t0, t0 + sweep)) + g.dir() * g.r(0.0, 0.5);
            let w = [0.01, 0.03, 0.1, 0.2, 0.3, 0.5][g.n(6)];
            let bx = Point3::new(over(mid.x, w), over(mid.y, w), over(mid.z, w));
            let z = Vec3::new(over(0.0, 0.0), over(0.0, 0.0), over(0.0, 0.0));
            let lp = core::slice::from_ref(&s);
            let (_, b) = run::<Interval>(0, lp, z, bx);
            let key = format!("{w}");
            if open(&b) { *t.entry((key, "open")).or_default() += 1; continue; }
            *t.entry((key.clone(), "shut")).or_default() += 1;
            let zf = Vec3::new(0.0, 0.0, 0.0);
            let (_, m) = run::<f64>(0, lp, zf, mid);
            let would = m.verdicts == b.verdicts && m.marks == b.marks;
            if would { *t.entry((key.clone(), "certifies")).or_default() += 1; }
            // Members on the arc itself that the box holds.
            let mut held = false;
            for k in 1..400 {
                let q = e.carrier.eval(t0 + sweep * f64::from(k) / 400.0);
                if (q.x - mid.x).abs() < w && (q.y - mid.y).abs() < w && (q.z - mid.z).abs() < w { held = true; break; }
            }
            if held { *t.entry((key.clone(), if would { "certifies-over-a-member-on-the-arc" } else { "shut-over-a-member-on-the-arc" })).or_default() += 1; }
        }
        for (k, n) in t { println!("WIDE {k:?} {n}"); }
    }
}
