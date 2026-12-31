//! **The curve × face meeting table**: how a carrier span and a face
//! meet (C5's curve × face clause, `crates/geom-brep/README.md`).
//!
//! - **One total table** ([`route`]): one exhaustive match over the
//!   span's [`CurveKind`] and the face's [`SurfaceKind`], with no
//!   wildcard arm, naming the door that reads the span against the
//!   face's interior. An arm that is not built says so
//!   ([`Route::implemented`]) and names what it lacks, and its caller
//!   refuses typed with that routing.
//! - **The boundary first** ([`read`], and [`boundary`] its answer for
//!   the span's interior): before any arm, the span is
//!   read against each of the face's boundary edges through the
//!   curve-pair table ([`crate::curve_pair::meet`]), each boundary
//!   edge's start vertex on the span before its meeting. A shared run
//!   along a boundary edge is a coincidence, decided by that reading and
//!   never by surface arithmetic; a point meeting there is a meeting on
//!   the face's boundary. Only a span the boundary leaves undecided
//!   ([`Boundary::Clear`]) is read against the face's interior.
//! - **The boundary, located** ([`located`]): the same pass read past
//!   each member it cannot read, which is then undecided over the window
//!   of the span it can meet ([`Undecided`]). A reader that cuts the
//!   span takes the meetings and the windows' ends together
//!   ([`Located::cuts`]), and asks which window a run reaches
//!   ([`Located::undecided_over`]).
//! - **A meeting's stretch** ([`stretch::stretch`]): the run of the span
//!   about a meeting nowhere read off its cell, out to the first probe
//!   read off. A reader of the span against the face's trim reads the pass
//!   with each meeting carrying it ([`located_stretched`]): an end's
//!   meeting takes its stretch.
//!
//! The pass is given no topology and no surface: the boundary is its
//! spans, in the face's walk order, and its lone vertices, so it serves
//! every face kind alike.

pub use carrier_distance::EndRunRead;
pub use carrier_distance::WallRead;
pub use circle_torus::CircleTorusRead;
pub use composite::CompositeRead;
pub use conic_quadric::ConicQuadricRead;
pub use cross::CrossRead;
pub use ellipse_torus::EllipseTorusRead;
pub use end_root::EndRootRead;
use geom::{CurveKind, SurfaceKind};
use geom_core::SizedPass;
use geom_core::decision::Decision;
use geom_core::{Band, Decide, Indeterminate, Point3};
pub use line_patch::LinePatchRead;
pub use line_quadric::LineQuadricRead;
pub use pose::EdgeFacePose;
pub use spiric_plane::SpiricOvalRead;
pub use spline_face::SplineFaceRead;
pub use store::LiftRead;
pub use stretch::StretchRead;

use crate::curve_pair::{Hit, MeetFault, MeetKind, Span, meet};

geom_core::decisions! {
    /// How two windows of a meeting, or a window and a span, stand along
    /// the carrier.
    pub enum WindowRead {
        /// The two stand apart.
        Gap,
    }
}

/// The door that reads a span against a face's interior, once its
/// boundary has left the span undecided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    /// A line or a conic against a plane: the pose's plane arm and its
    /// closed-form roots (`plane_crossing`'s rows).
    PlaneCrossing,
    /// A line against a cylinder, a cone, a sphere or a torus: the
    /// certified roots of the surface's residual along the line
    /// ([`line_quadric`]).
    LineRoots,
    /// A circle or an ellipse against a cylinder, a cone or a sphere: the
    /// residual's trigonometric polynomial in the conic's angle
    /// ([`conic_quadric`]).
    ConicQuadric,
    /// A circle or an ellipse against a torus ([`circle_torus`],
    /// [`ellipse_torus`]).
    ConicTorus,
    /// A spline span against an analytic face: the face's residual
    /// composed along the span (the ring composite).
    SplineComposite,
    /// Any span against a spline face. [`cross()`] reads a line by the
    /// signs of its two planes' residuals on the chart's Bernstein cells
    /// ([`line_patch`]); the boolean's door reads any span by enclosures
    /// on its pieces and the surface's cells, a Krawczyk contraction for
    /// one meeting ([`spline_face`]).
    SplineFace,
    /// A spiric span against a plane: the section reduction, the line
    /// where the two planes meet read against the spiric's own torus
    /// ([`spiric_plane`]).
    SpiricPlane,
    /// A spiric span against a curved analytic face: its section by the
    /// face has no torus lane yet.
    Spiric,
    /// Any span against a spindle sheet's face: no lane yet.
    Sheet,
    /// Any span but a line's against a spheroid's face: no lane yet.
    Spheroid,
    /// A span on any carrier but a line against an elliptic cylinder's
    /// face: a conic's shown clear of it, and the rest with no lane yet.
    EllipticCylinder,
}

/// How [`route`] reads a pair of kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    /// The door.
    pub door: Door,
    /// Whether the door reads the pair.
    pub implemented: bool,
    /// What the door is, or, unbuilt, what it lacks.
    pub note: &'static str,
}

/// **The table**: the door every pair of kinds is read by. Exhaustive,
/// with no wildcard arm: a new [`CurveKind`] or [`SurfaceKind`] is a
/// compile error here until it has a door.
#[must_use]
pub fn route(curve: CurveKind, surface: SurfaceKind) -> Route {
    use CurveKind::{Circle, Ellipse, Line, Nurbs, Periodic, Spiric};
    use SurfaceKind::{
        Approx, Cone, Cylinder, EllipticCylinder, Plane, Sphere, Spheroid, Spindle, Torus,
    };
    let built = |door, note| Route {
        door,
        implemented: true,
        note,
    };
    let unbuilt = |door, note| Route {
        door,
        implemented: false,
        note,
    };
    match (curve, surface) {
        (Line | Circle | Ellipse, Plane) => built(
            Door::PlaneCrossing,
            "the roots of the plane's residual along the carrier",
        ),
        (Line, Cylinder | EllipticCylinder | Cone | Sphere | Spheroid | Torus) => built(
            Door::LineRoots,
            "the certified roots of the surface's residual along the line",
        ),
        (Circle | Ellipse, Cylinder | EllipticCylinder | Cone | Sphere) => built(
            Door::ConicQuadric,
            "the residual's trigonometric polynomial in the conic's angle",
        ),
        (Circle | Ellipse, Torus) => built(
            Door::ConicTorus,
            "the torus residual along the conic, of degree two on a circle and four on an ellipse",
        ),
        (Nurbs, Plane | Cylinder | Cone | Sphere | Torus) => built(
            Door::SplineComposite,
            "the face's residual composed along the spline span, read on its pieces",
        ),
        (Line | Circle | Ellipse | Nurbs, SurfaceKind::Nurbs | Approx) => built(
            Door::SplineFace,
            "a line by the signs of its planes' residuals on the chart's Bernstein cells; \
             any span by boxes of the span's parameter and the chart's, cleared past the \
             band or proved one transverse meeting by a Krawczyk contraction",
        ),
        (Spiric, SurfaceKind::Nurbs | Approx) => unbuilt(
            Door::SplineFace,
            "enclosures of a spiric span's pieces against the surface's cells, \
             deferred until its first producer \
             (work/reachhold/spiric-operand-edges-reopen-with-their-first-producer)",
        ),
        (Spiric, Plane) => built(
            Door::SpiricPlane,
            "the line where the spiric's plane meets the plane, read against the spiric's \
             torus on the oval's side of the axis",
        ),
        (Spiric, Cylinder | Cone | Sphere | Torus) => unbuilt(
            Door::Spiric,
            "the face's section by the spiric's plane against the spiric's torus, a lane \
             deferred until its first producer \
             (work/reachhold/spiric-operand-edges-reopen-with-their-first-producer)",
        ),
        (Line | Circle | Ellipse | Spiric | Nurbs | Periodic, Spindle) => unbuilt(
            Door::Sheet,
            "a span against a spindle sheet's face, which has no lane yet",
        ),
        (Spiric | Nurbs | Periodic, EllipticCylinder) => unbuilt(
            Door::EllipticCylinder,
            "a spline or a spiric span against an elliptic cylinder's face, which has no lane yet",
        ),
        (Circle | Ellipse | Spiric | Nurbs | Periodic, Spheroid) => unbuilt(
            Door::Spheroid,
            "a curved span against a spheroid's face, which has no lane yet",
        ),
        (Periodic, Plane | Cylinder | Cone | Sphere | Torus) => {
            unbuilt(Door::SplineComposite, PERIODIC_READS_ITS_VIEW)
        }
        (Periodic, SurfaceKind::Nurbs | Approx) => {
            unbuilt(Door::SplineFace, PERIODIC_READS_ITS_VIEW)
        }
    }
}

/// Why no door takes a periodic spline: an edge on one is read on its
/// clamped view over the edge's span (`EdgeCurve::carrier`), which is a
/// spline and routes as one.
const PERIODIC_READS_ITS_VIEW: &str = "a periodic spline's span is read on its clamped view, \
     which routes as a spline";

/// Whether `predicate` is decided by the curve × face table or one of
/// its doors in this crate: a name of a family declared in this module
/// or under it.
#[must_use]
pub fn decided_by_curve_face(predicate: geom_core::Predicate) -> bool {
    fn of<D: Decision>(predicate: geom_core::Predicate) -> bool {
        D::of(predicate).is_some()
    }
    [
        of::<WindowRead>,
        of::<EdgeFacePose>,
        of::<CrossRead>,
        of::<EndRootRead>,
        of::<EndRunRead>,
        of::<WallRead>,
        of::<LiftRead>,
        of::<StretchRead>,
        of::<LineQuadricRead>,
        of::<LinePatchRead>,
        of::<ConicQuadricRead>,
        of::<CircleTorusRead>,
        of::<EllipseTorusRead>,
        of::<CompositeRead>,
        of::<SplineFaceRead>,
        of::<SpiricOvalRead>,
    ]
    .iter()
    .any(|decided| decided(predicate))
        // The pose's re-reading of a spiric's regime, whose sites `geom`
        // names.
        || matches!(
            geom::SpiricSite::of(predicate),
            Some(geom::SpiricSite::CurveFaceOffAxis | geom::SpiricSite::CurveFaceTwoOvals)
        )
}

/// What the boundary pass makes of a span ([`boundary`]).
#[derive(Clone, Copy, Debug)]
pub enum Boundary<T: geom_core::Real> {
    /// The span meets the boundary strictly inside itself, at `t` and
    /// `point`: a meeting on the face's boundary, where both edges are
    /// split. Of several, a lone vertex's first, else the one the walk
    /// reaches first, which need not be the least `t`.
    Meets {
        /// The parameter on the span.
        t: T,
        /// The point.
        point: Point3<T>,
        /// Where it sits on the boundary.
        at: OnBoundary<T>,
    },
    /// The span lies along the boundary: a boundary edge shares a run of
    /// positive length with it, and no boundary edge or vertex meets the
    /// span strictly inside it, so the run is the whole span.
    Along {
        /// The boundary edge, by its index in the walk.
        edge: usize,
    },
    /// Certified: the span's interior meets the boundary nowhere. The
    /// span's interior is the interior door's.
    Clear,
}

/// Why [`boundary`] gave no answer.
#[derive(Clone, Copy, Debug)]
pub enum BoundaryRefusal {
    /// Where a boundary vertex sits on the span fell in the band's gap.
    /// Ranked by its margin.
    Escalated(Indeterminate),
    /// The meeting reading of the span and a boundary edge refused, as
    /// its group ([`MeetKind`]): in band, a touch, a reading that did not
    /// run (nothing is known of where the member meets the span, outside
    /// its window ([`located`]) or in it), or a kernel fault.
    Met(MeetKind),
}

/// Where a meeting of the span sits on the face's boundary
/// ([`BoundaryMeeting`]).
#[derive(Clone, Copy, Debug)]
pub enum OnBoundary<T: geom_core::Real> {
    /// The start vertex of the edge at this index in the walk.
    Vertex(usize),
    /// The lone vertex at this index.
    Lone(usize),
    /// On the edge at this index in the walk, where its span reads the
    /// meeting: inside it, or at one of its ends.
    Edge(usize, Hit<T>),
}

/// A meeting of the span with the face's boundary: its point, where it
/// sits on the span, where on the boundary, and at a span end its stretch.
#[derive(Clone, Copy, Debug)]
pub struct BoundaryMeeting<T: geom_core::Real> {
    /// The point.
    pub point: Point3<T>,
    /// Where it sits on the span.
    pub on_span: Hit<T>,
    /// Where it sits on the boundary.
    pub on_boundary: OnBoundary<T>,
    /// What the span and the boundary edge do there; `None` for a vertex's
    /// meeting, which is of no edge.
    pub kind: Option<crate::curve_pair::MeetingKind<T>>,
    /// The meeting's stretch along the span, where the pass read it
    /// ([`located_stretched`]); `None` from a pass that reads no stretch
    /// ([`read`], [`located`]).
    pub stretch: Option<stretch::Stretch<T>>,
}

/// **Every meeting of a span with a face's boundary** ([`read`]), in the
/// order the pass reads them.
#[derive(Clone, Debug)]
pub struct BoundaryReading<T: geom_core::Real> {
    /// The meetings: each vertex read on the span, then each edge's point
    /// meetings, those beside the run where the span shares one with it
    /// ([`crate::curve_pair::Meetings::beside`]).
    pub meetings: Vec<BoundaryMeeting<T>>,
    /// The edges, by index in the walk, that the meeting reader read as one
    /// curve with the span ([`crate::curve_pair::Meetings::shared`]: over
    /// both, or over the run they share and no farther), each with
    /// whether they share a run of positive length
    /// ([`crate::curve_pair::Meetings::shares_a_run`]). The points
    /// listed along a run are not in `meetings`.
    pub shared: Vec<(usize, bool)>,
}

/// **A stretch of the span a reading could not read**, and why: outside
/// it the reading is exact, inside it says nothing. The boundary pass's
/// is a member it could not read and the stretch outside which that
/// member meets nothing ([`located`], [`located_closely`]); the crossing
/// reading's is a stretch of the span against the surface
/// ([`CrossWhy`]).
#[derive(Clone, Copy, Debug)]
pub struct Undecided<T: geom_core::Real, W = BoundaryRefusal> {
    /// The span's parameters, `(lo, hi)`, the unread meetings lie
    /// within.
    pub window: (T, T),
    /// Why the stretch was not read.
    pub why: W,
}

/// **The boundary pass read past its members' refusals** ([`located`]):
/// the meetings of every member it read, and every member it did not.
#[derive(Clone, Debug)]
pub struct Located<T: geom_core::Real> {
    /// The members read, as [`read`] gives them. Private: a meeting is read
    /// through a door that says what was not read ([`Located::cuts`],
    /// [`Located::with_edge`]), or beside [`Located::undecided`].
    reading: BoundaryReading<T>,
    /// The members not read, in the pass's order.
    undecided: Vec<Undecided<T>>,
    /// Which member each of them is, in the same order.
    unread: Vec<UnreadMember<T>>,
    /// The edges whose meetings with the span are not known to be all read,
    /// by index in the walk: those among them, and one that shares a run with
    /// the span with an end left undecided beside it
    /// ([`crate::curve_pair::Meetings::undecided`]).
    unsettled: Vec<usize>,
}

/// A member that the boundary pass did not read ([`Located::unread`]).
#[derive(Clone, Copy, Debug)]
pub enum UnreadMember<T: geom_core::Real> {
    /// A vertex, as the pass names it.
    Vertex(OnBoundary<T>),
    /// The edge at this index in the walk, and the part of it that its window
    /// is of, by its span's parameters.
    Edge(usize, (T, T)),
}

/// The span against one edge of the boundary ([`Located::with_edge`]).
#[derive(Clone, Debug)]
pub struct WithEdge<T: geom_core::Real> {
    /// What the two do at each point where they meet, the span first. Of
    /// two on one curve, at those beside the run that they share.
    pub kinds: Vec<crate::curve_pair::MeetingKind<T>>,
    /// Whether `kinds` is known to hold every touch of the two. Two on one
    /// curve touch over no arc, so an end left undecided beside their run is
    /// none: what it leaves open is a meeting at that end.
    pub settled: bool,
    /// Whether the two read as one curve ([`BoundaryReading::shared`]).
    pub curve: OneCurve,
}

/// Whether a span and an edge of the boundary read as one curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OneCurve {
    /// They do not.
    No,
    /// They do, and share points of it at most.
    Points,
    /// They do, and share a run of positive length, decided
    /// ([`crate::curve_pair::Meetings::shares_a_run`]).
    Run,
}

/// **The boundary pass**: `span` read against a face's boundary, given
/// as its edges in the face's walk order (each edge's start vertex and
/// its span) and its lone vertices. The members are read in order, and
/// the first that refuses refuses the pass ([`located`] reads on past
/// it). Each vertex is read on the
/// span ([`Span::contact`]); each edge's start vertex before the edge's
/// span, which is read through [`crate::curve_pair::meet`]. A shared run
/// is read through the points named in it, of which one strictly inside the span
/// is a run of positive length, and leaves the run's ends to the vertex
/// readings, since every end of a run strictly inside the span is a
/// vertex of the boundary.
///
/// # Errors
///
/// [`BoundaryRefusal`], as its variants say: the first member's refusal
/// in the pass's order. A refusal's meetings are not read: a stretch
/// that escalates holds meetings whose stretch is undecided.
pub fn read<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    edges: &[(Point3<T>, Span<'_, T>)],
    lone: &[Point3<T>],
    band: Band,
) -> Result<BoundaryReading<T>, BoundaryRefusal> {
    let pass = pass(span, edges, lone, band, None);
    pass.undecided
        .first()
        .map_or(Ok(pass.reading), |u| Err(u.why))
}

/// **The boundary pass, located** ([`read`]'s, read past each member's
/// refusal): a member it cannot read is [`Undecided`] over the window of
/// the span it can meet ([`Span::window_near`]), and every other member is
/// read as [`read`] reads it. So the reading is exact outside the
/// windows, and says nothing inside them.
pub fn located<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    edges: &[(Point3<T>, Span<'_, T>)],
    lone: &[Point3<T>],
    band: Band,
) -> Located<T> {
    pass(span, edges, lone, band, Some(Windows::Whole))
}

/// **[`located`], the window of an edge it cannot read no wider than the part
/// of the edge near the span** ([`Span::part_beside`]): for a reader that
/// turns on where the doubt is. The two decide the same members.
pub fn located_closely<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    edges: &[(Point3<T>, Span<'_, T>)],
    lone: &[Point3<T>],
    band: Band,
) -> Located<T> {
    pass(span, edges, lone, band, Some(Windows::Near))
}

/// How much of an edge that the pass cannot read its window is taken over.
#[derive(Clone, Copy)]
enum Windows {
    /// All of it.
    Whole,
    /// What of it may stand near the span.
    Near,
}

/// **The boundary pass, located, each meeting carrying its stretch**
/// ([`located`], and [`stretch::stretch`] for each meeting): the pass a
/// reader of the span against the face's trim reads, where an end's
/// meeting takes its stretch (C5's curve × face clause). A pass read only
/// for its meetings ([`read`], [`located`]) reads no stretch.
pub fn located_stretched<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    edges: &[(Point3<T>, Span<'_, T>)],
    lone: &[Point3<T>],
    band: Band,
) -> Located<T> {
    let mut pass = pass(span, edges, lone, band, Some(Windows::Whole));
    for i in 0..pass.reading.meetings.len() {
        let m = pass.reading.meetings[i];
        pass.reading.meetings[i].stretch = Some(stretch::stretch(span, edges, lone, &m, band));
    }
    pass
}

impl<T: Decide> Located<T> {
    /// **The meetings read**, in the pass's order ([`read`]'s), each at a
    /// span end with its stretch where the pass read them
    /// ([`located_stretched`]).
    #[must_use]
    pub fn meetings(&self) -> &[BoundaryMeeting<T>] {
        &self.reading.meetings
    }

    /// **What the pass read of the span against the edge at `edge` in the
    /// walk.**
    #[must_use]
    pub fn with_edge(&self, edge: usize) -> WithEdge<T> {
        let of_edge = |m: &BoundaryMeeting<T>| match m.on_boundary {
            OnBoundary::Edge(i, _) if i == edge => m.kind,
            OnBoundary::Edge(..) | OnBoundary::Vertex(_) | OnBoundary::Lone(_) => None,
        };
        let shared = |run| self.reading.shared.contains(&(edge, run));
        let curve = match (shared(true), shared(false)) {
            (true, _) => OneCurve::Run,
            (false, true) => OneCurve::Points,
            (false, false) => OneCurve::No,
        };
        WithEdge {
            kinds: self.reading.meetings.iter().filter_map(of_edge).collect(),
            settled: curve != OneCurve::No || !self.unsettled.contains(&edge),
            curve,
        }
    }

    /// **The members not read**, each over its window, in the pass's
    /// order.
    #[must_use]
    pub fn undecided(&self) -> &[Undecided<T>] {
        &self.undecided
    }

    /// **Which member each of [`Self::undecided`] is**, in its order.
    #[must_use]
    pub fn unread(&self) -> &[UnreadMember<T>] {
        &self.unread
    }

    /// **Where the span is cut**: each meeting's parameter strictly inside
    /// it, and each undecided window's two ends. No member crosses the
    /// open run between two cuts outside every window.
    #[must_use]
    pub fn cuts(&self) -> Vec<T> {
        let meetings = self
            .reading
            .meetings
            .iter()
            .filter_map(|m| match m.on_span {
                Hit::On { t, .. } => Some(t),
                Hit::End(_) => None,
            });
        let ends = self.undecided.iter().flat_map(|u| [u.window.0, u.window.1]);
        meetings.chain(ends).collect()
    }

    /// The first member whose reading faulted ([`MeetKind::Fault`]):
    /// a kernel fault no window confines.
    #[must_use]
    pub fn fault(&self) -> Option<BoundaryRefusal> {
        self.undecided
            .iter()
            .find(|u| matches!(u.why, BoundaryRefusal::Met(MeetKind::Fault { .. })))
            .map(|u| u.why)
    }

    /// **The first window the run `(a, b)` can reach into**
    /// ([`undecided_over`]), of `span`, the one the pass read. A run
    /// stands past a window it overlaps only where the overlap is no
    /// longer than the zero band, so the gaps are metred at the span's
    /// greatest speed: the speed at one parameter may be zero, and would
    /// read every overlap as none.
    #[must_use]
    pub fn undecided_over(
        &self,
        span: &Span<'_, T>,
        run: (T, T),
        band: Band,
    ) -> Option<&Undecided<T>> {
        if self.undecided.is_empty() {
            return None;
        }
        undecided_over(&self.undecided, run, span.speed_sup().get(), band)
    }
}

/// **The first window the run `(a, b)` can reach into**: one it does not
/// definitely end at or before, or start at or after
/// (`WindowRead::Gap`, the parameters metred at `speed`, a bound on the
/// span's). A window is the escalation wider than where its meetings
/// can lie, so a run past it by a zero gap misses them.
///
/// **What it leaves on the record.** A run is past a window where either gap
/// shows it, so the other gap leaves nothing then. Where neither does the
/// window stands, and a gap left undecided is on the record: some member's
/// run may miss it.
#[must_use]
pub(crate) fn undecided_over<T: Decide, W>(
    windows: &[Undecided<T, W>],
    (a, b): (T, T),
    speed: T,
    band: Band,
) -> Option<&Undecided<T, W>> {
    windows.iter().find(|u| {
        let gaps = [u.window.0 - b, a - u.window.1].map(|gap| gap_read(gap, speed, band));
        let past = gaps.iter().any(shows_past);
        if !past {
            for gap in gaps {
                leave_undecided(gap);
            }
        }
        !past
    })
}

/// **A gap between windows, or a window and a span, read as the band
/// reads it** (`WindowRead::Gap`, the parameter metred at `speed`):
/// the one reading every window comparison takes.
///
/// **A decided gap leaves nothing.** Where a window's edges stand, and how
/// many windows there are, is how a reader cut its curve, so a gap from one is
/// no fact of the pair (DESIGN `[verdicts.consumers]`). What it shows holds at
/// every member, since every member's meetings lie in the window. An undecided
/// gap goes on the record.
pub(crate) fn window_gap<T: Decide>(
    gap: T,
    speed: T,
    band: Band,
) -> Result<geom_core::Sign, Indeterminate> {
    let read = gap_read(gap, speed, band);
    match read.prunes(SizedPass::AnySign) {
        Some(sign) => Ok(sign),
        None => read.rests().map(|decided| decided.sign),
    }
}

/// [`window_gap`]'s reading, off the record.
fn gap_read<T: Decide>(gap: T, speed: T, band: Band) -> geom_core::k_stats::OneSided {
    geom_core::k_stats::one_sided(
        WindowRead::Gap,
        geom_core::Margin::of(gap * speed),
        band,
        "a proof: a decided gap is handed on as every member's, and an open one is on the record",
    )
}

/// Puts a gap left undecided on the record, and nothing of a decided one.
fn leave_undecided(gap: geom_core::k_stats::OneSided) {
    if gap.undecided().is_some() {
        let _ = gap.rests();
    }
}

/// A gap of zero or more, decided: what stands past it misses what it
/// holds, the window being the escalation wider than its meetings.
fn shows_past(gap: &geom_core::k_stats::OneSided) -> bool {
    gap.prunes(SizedPass::NonNegative).is_some()
}

/// A span's parameters, ascending.
pub fn ascending<T: geom_core::Real>((t0, t1): (T, T)) -> (T, T) {
    (t0.min(t1), t0.max(t1))
}

/// **The band's escalation along the span**: `Kε` as the span's own
/// parameter, at its least speed ([`geom::carrier_speed::param_reach`]).
/// The one widening a window takes, so a run past it by a gap in the zero
/// band misses every meeting it holds. `None` where the carrier's least
/// speed is not shown positive: no parameter step is then known to be
/// `Kε` long, no gap between parameters meters, and every window is the
/// whole span.
pub(crate) fn escalation_reach<T: Decide>(span: &Span<'_, T>, band: Band) -> Option<T> {
    geom::carrier_speed::param_reach(span.carrier(), band.escalate_width().at::<T>())
}

/// **The window `(lo, hi)` widened by the band's escalation**
/// ([`escalation_reach`]), or the whole span where there is none.
pub(crate) fn widened<T: Decide>(span: &Span<'_, T>, (lo, hi): (T, T), band: Band) -> (T, T) {
    escalation_reach(span, band).map_or_else(
        || ascending(span.params()),
        |reach| (lo - reach, hi + reach),
    )
}

/// **Where a window meets the span** (W3), the one reading of it: each
/// copy of the window that does not miss the span, held to it. On a
/// carrier whose parameter repeats ([`geom::Curve3::period`]: a conic, a
/// spiric oval, a periodic spline), the copies are the window renamed by
/// every whole period that can reach the span, however many turns the
/// span runs, so a window across the seam answers its piece at each end
/// of a span near a whole turn, and at each turn of a longer one; on any
/// other carrier, the window as spelled. A copy misses where the span
/// stands past it by a gap of zero or more (`WindowRead::Gap`, at the
/// span's least speed: a window is the escalation wider than its
/// meetings, but for the line × spline patch arm's, which is their reach
/// alone, so one that misses may hold a meeting within the band's zero of
/// an end); a gap in band keeps it, as that end's escalation on the
/// span. A window a period or wider is the whole span, and so is every
/// window where the span has no escalation ([`escalation_reach`]).
pub(crate) fn on_span<T: Decide>(span: &Span<'_, T>, (lo, hi): (T, T), band: Band) -> Vec<(T, T)> {
    let (t0, t1) = ascending(span.params());
    let Some(reach) = escalation_reach(span, band) else {
        return vec![(t0, t1)];
    };
    let speed = span.speed_inf().get();
    let held = |window: (T, T)| held_to((t0, t1), window, reach);
    let meets = |window: (T, T)| {
        let at = [Undecided { window, why: () }];
        undecided_over(&at, (t0, t1), speed, band).is_some()
    };
    let Some(period) = span.carrier().period() else {
        return [(lo, hi)]
            .into_iter()
            .filter(|&w| meets(w))
            .map(held)
            .collect();
    };
    let turn = period.length();
    let whole_turn = gap_read(hi - lo - turn, speed, band);
    if shows_past(&whole_turn) {
        return vec![(t0, t1)];
    }
    leave_undecided(whole_turn);
    // The copy whose end first reaches the span, and each a period on
    // until one stands definitely past the span's far end: a copy one
    // period short of the span is read too, which a gap in band keeps.
    // A span of more turns than the walk can count is refused whole
    // (W2: never understated).
    let first = period.at_or_above(hi, t0) - turn;
    let mut out = Vec::new();
    let mut shift = first - hi;
    for _ in 0..=MAX_TURNS_READ {
        let copy = (lo + shift, hi + shift);
        shift = shift + turn;
        // Undecided, `meets` reads the same gap of the same copy.
        if shows_past(&gap_read(copy.0 - t1, speed, band)) {
            return out;
        }
        if meets(copy) {
            out.push(held(copy));
        }
    }
    vec![(t0, t1)]
}

/// **A window that meets the span, held to it**: inside the span, and
/// never shorter than the escalation's `reach` at an end it touches or
/// stands past by a gap in band. A window inside the span stays where it
/// stands, one of no width too: a reader may pass over a stretch by where
/// its window is (`topo`'s `spline_crossings`), so a window moved is a
/// crossing lost. Each side is a bound, and no end is
/// chosen: over a box whose window stands on one end and past it at
/// different members, a choice would answer the hull of the two ends,
/// which is the whole span.
fn held_to<T: Decide>((t0, t1): (T, T), (lo, hi): (T, T), reach: T) -> (T, T) {
    (lo.min(t1 - reach).max(t0), hi.max(t0 + reach).min(t1))
}

/// The most copies of a window [`on_span`] reads along a span of many
/// turns: a span longer than this many periods is one window whole.
// work-bound: cap — the whole span is one undecided window, and the refusal states that one
const MAX_TURNS_READ: u32 = 64;

/// A member of the boundary as the pass reads it.
enum Member<'s, 'a, T: geom_core::Real> {
    /// A vertex's point, and where it sits on the boundary.
    Vertex(Point3<T>, OnBoundary<T>),
    /// The edge at this index in the walk, and its span.
    Edge(usize, &'s Span<'a, T>),
}

/// [`read`] and [`located`]'s one walk; `past` reads on past a member's
/// refusal.
fn pass<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    edges: &[(Point3<T>, Span<'_, T>)],
    lone: &[Point3<T>],
    band: Band,
    past: Option<Windows>,
) -> Located<T> {
    let (t0, t1) = span.params();
    let mid = geom::mid_param(t0, t1);
    let mut pass = Located {
        reading: BoundaryReading {
            meetings: Vec::new(),
            shared: Vec::new(),
        },
        undecided: Vec::new(),
        unread: Vec::new(),
        unsettled: Vec::new(),
    };
    let window = |cover: Option<geom::cover::Cover<T>>| span.window_near(cover.as_ref(), band);
    let vertex = |pass: &mut Located<T>, point: Point3<T>, on_boundary| match span
        .contact(point, mid, band)
    {
        Ok(Some(on_span)) => pass.reading.meetings.push(BoundaryMeeting {
            point,
            on_span,
            on_boundary,
            kind: None,
            stretch: None,
        }),
        Ok(None) => {}
        Err(refusal) => {
            pass.unread.push(UnreadMember::Vertex(on_boundary));
            pass.undecided.push(Undecided {
                window: window(geom::cover::Cover::points(vec![point])),
                why: carrier(refusal.refused()),
            });
        }
    };
    let mut met_edges = Vec::with_capacity(edges.len());
    // The members in the pass's order: the lone vertices, then each
    // edge's start vertex before the edge.
    let lone_members = lone
        .iter()
        .enumerate()
        .map(|(i, &point)| Member::Vertex(point, OnBoundary::Lone(i)));
    let walk_members = edges.iter().enumerate().flat_map(|(i, (start, edge))| {
        [
            Member::Vertex(*start, OnBoundary::Vertex(i)),
            Member::Edge(i, edge),
        ]
    });
    for member in lone_members.chain(walk_members) {
        if past.is_none() && !pass.undecided.is_empty() {
            break;
        }
        match member {
            Member::Vertex(point, on_boundary) => vertex(&mut pass, point, on_boundary),
            Member::Edge(i, edge) => match meet(span, edge, band) {
                Ok(met) => met_edges.push((i, met)),
                Err(refusal) => {
                    pass.unsettled.push(i);
                    let part = match past {
                        Some(Windows::Near) => span.part_beside(edge, band),
                        Some(Windows::Whole) | None => None,
                    };
                    let part = part.unwrap_or_else(|| edge.params());
                    let cover = edge
                        .carrier()
                        .cover_over(geom::cover::ParamWindow::new(part.0, part.1));
                    pass.unread.push(UnreadMember::Edge(i, part));
                    pass.undecided.push(Undecided {
                        window: window(cover.ok()),
                        why: BoundaryRefusal::of(refusal.fault),
                    });
                }
            },
        }
    }
    for (i, met) in met_edges {
        if met.shared.is_some() {
            pass.reading.shared.push((i, met.shares_a_run()));
        }
        // Along a run the points are the ends that meet, read as the walk's
        // vertices, and a point in the run; the meetings are those beside it.
        // An edge ends at its vertex, up to a zero from its carrier's end, so
        // the vertex's reading decides there, and an end left undecided
        // beside the run opens no window.
        if met.undecided.is_some() {
            pass.unsettled.push(i);
        }
        let points = if met.shared.is_some() {
            &*met.beside
        } else {
            &met.points
        };
        pass.reading
            .meetings
            .extend(points.iter().map(|m| BoundaryMeeting {
                point: m.point,
                on_span: m.on_a,
                on_boundary: OnBoundary::Edge(i, m.on_b),
                kind: Some(m.kind),
                stretch: None,
            }));
    }
    pass
}

/// **The boundary pass's answer for a span's interior** ([`read`]): the
/// first meeting strictly inside the span, a lone vertex's before the
/// walk's and the walk's in its order, else a run shared with a boundary
/// edge, else clear.
///
/// # Errors
///
/// [`read`]'s.
pub fn boundary<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    edges: &[(Point3<T>, Span<'_, T>)],
    lone: &[Point3<T>],
    band: Band,
) -> Result<Boundary<T>, BoundaryRefusal> {
    let reading = read(span, edges, lone, band)?;
    // Walk order: an edge's start vertex, then the edge's meetings, and
    // `meetings` holds every vertex before any edge's, the lone first.
    let first = reading
        .meetings
        .iter()
        .filter_map(|m| match m.on_span {
            Hit::On { t, .. } => Some(Boundary::Meets {
                t,
                point: m.point,
                at: m.on_boundary,
            }),
            Hit::End(_) => None,
        })
        .min_by_key(|b| match *b {
            Boundary::Meets {
                at: OnBoundary::Lone(_),
                ..
            } => 0,
            Boundary::Meets {
                at: OnBoundary::Vertex(edge) | OnBoundary::Edge(edge, _),
                ..
            } => edge + 1,
            Boundary::Along { .. } | Boundary::Clear => usize::MAX,
        });
    let along = reading.shared.iter().find(|(_, run)| *run).map(|&(i, _)| i);
    Ok(first.unwrap_or(along.map_or(Boundary::Clear, |edge| Boundary::Along { edge })))
}

impl BoundaryRefusal {
    /// What this refusal is to a ladder ([`geom_core::ladder::Refusal`]): a
    /// vertex's place ranked by its margin, and a meeting's as its group
    /// stands ([`MeetKind::refusal`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a kernel fault.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        match self {
            Self::Escalated(diag) => Ok(geom_core::ladder::Refusal::Margin(*diag)),
            Self::Met(kind) => kind.refusal(),
        }
    }

    /// A meeting reading's refusal, as the pass types it: its group.
    #[must_use]
    pub const fn of(fault: MeetFault) -> Self {
        Self::Met(fault.kind())
    }
}

/// A point-on-span refusal of a vertex reading.
fn carrier(refusal: geom::CarrierRefusal) -> BoundaryRefusal {
    refusal.escalation().map_or_else(
        |why| BoundaryRefusal::of(why.into()),
        BoundaryRefusal::Escalated,
    )
}

/// **The pose of `span` against `surface`** (C5's curve × face
/// paragraph): `Lies`, `Apart`, `Tangent`, `Through` or `Isolated`, read
/// by the rungs of the arm [`route`] names ([`pose::pose()`]).
///
/// # Errors
///
/// [`Undecided`]: the stretch of the span the pose could not read, and
/// its [`PoseRefusal`].
pub fn pose<T: crate::ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Undecided<T, PoseRefusal>> {
    pose::pose(span, surface, band)
}

/// **Where `span` meets `surface`** (C5's curve × face paragraph): the
/// pose, then the door's one method, matched on [`route`]'s door with no
/// wildcard ([`cross::cross()`]).
///
/// # Errors
///
/// [`CrossRefusal`]: its windows, and the meetings outside them.
pub fn cross<T: crate::ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Crossings<T>, CrossRefusal<T>> {
    cross::cross(span, surface, band)
}

pub(crate) use cross::Held;
pub use cross::{
    Along, BesideEnd, CrossRefusal, CrossWhy, Crossings, Each, Meeting, MeetingKind, OnChart,
    OnSpan, Place, Proposal, Selection, cross_read_of_windows, crossings_alone, ends_agree,
};
pub use pose::{Form, Pose, PoseMargin, PoseRefusal, PoseRung, Singular, Touch};
pub use store::{
    Candidates, Member as TrimMember, StoreRefusal, Stored, StoresCrossing, stored_beside,
};

#[cfg(test)]
mod bracket_rows;
pub mod carrier_distance;
pub mod circle_roots;
pub mod circle_torus;
pub mod composite;
pub mod stretch;
// The conic rows' shared test oracles (test builds, and through
// `test-support` this crate's integration tests, `topo`'s and `sweep`'s).
#[cfg(test)]
mod clear_run_rows;
#[cfg(test)]
mod cone_end_rows;
#[cfg(test)]
mod cone_run_rows;
pub mod conic_elliptic;
#[cfg(test)]
mod conic_elliptic_rows;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(
    clippy::disallowed_methods,
    reason = "test fixtures state their frames and circles raw (clippy.toml, the frame mints)"
)]
pub mod conic_oracle;
pub mod conic_quadric;
#[cfg(test)]
mod crest_box_rows;
pub mod cross;
#[cfg(test)]
mod cull_rows;
#[cfg(test)]
mod door_reach_rows;
pub mod ellipse_torus;
#[cfg(test)]
mod end_gap_edge_rows;
pub mod end_root;
#[cfg(test)]
mod end_rule_rows;
#[cfg(test)]
mod gap_end_rows;
#[cfg(test)]
mod line_clearance_fuzz;
pub mod line_patch;
pub mod line_quadric;
#[cfg(test)]
mod line_run_rows;
#[cfg(test)]
mod one_form_rows;
#[cfg(test)]
pub(crate) mod plane_crossing;
#[cfg(test)]
mod plane_run_rows;
pub mod pose;
#[cfg(test)]
mod pose_rows;
#[cfg(test)]
mod review_rows;
#[cfg(test)]
mod rows;
#[cfg(test)]
pub(crate) mod run_question_rows;
#[cfg(test)]
mod slack_end_rows;
pub mod spiric_plane;
pub mod spline_face;
mod store;
#[cfg(test)]
mod store_rows;
#[cfg(test)]
mod walk_record_rows;
#[cfg(test)]
mod wall_rows;
#[cfg(test)]
mod window_fuzz;
#[cfg(test)]
mod window_rows;
