//! **The curve × face pose** ([`super::pose()`]): how a span sits against a
//! surface before any root is found, decided once, here, for every door
//! (C5's curve × face paragraph, `crates/geom-brep/README.md`).
//!
//! A door's pose rungs decide the CLASS of the pair: the span lies on
//! the surface ([`Pose::Lies`]), is apart from it ([`Pose::Apart`]),
//! touches it at one nondegenerate double root ([`Pose::Tangent`]),
//! passes through a singular point of it ([`Pose::Through`]), or meets
//! it at isolated roots its door's one method places
//! ([`Pose::Isolated`]). Every rung is a `curve_face_pose_*` row decided
//! in this module, and no door decides one: a door keeps only its
//! method, which reads the [`Form`] the pose computed and re-decides
//! nothing of it.
//!
//! - **`Lies` is the within-band reader's** ([`crate::within_band`]),
//!   reached through the scalar's value channel
//!   ([`crate::ValueLanes::within_band`]). A rung that reads the span on
//!   the surface hands it to the reader, and an arm with no rung that
//!   excludes `Lies` (a definite discriminant, a definite swing, a
//!   definite second harmonic) asks the reader before it answers
//!   `Isolated`. The closed-form quantities the reader's first stage
//!   reads are this module's ([`crate::within_band`]): the pose reads each
//!   for its other classes, and only the reader turns it into `Lies`.
//! - **`Tangent` is decided on the relative curvature** across the double
//!   root ([`PoseRung::Kappa`]): definitely positive is a nondegenerate
//!   double root, and in the zero band is a higher-order contact, which
//!   escalates ([`PoseRefusal::InBand`], the gate's rejection of the
//!   zero reading, [`zero_band`]). It is read only where it decides: a
//!   double root past the span whose reach stands clear of it leaves the
//!   span `Apart`. Its arc ([`Touch::arc`]) encloses every parameter on
//!   the span, or between it and the touch, whose point is within the
//!   band of the surface, and never understates it there.
//! - **A singular point is not a meeting.** A cone's apex on the span is
//!   [`Pose::Through`]: the pose's datum, which a consumer reads before
//!   any meeting.

use geom::Conic;
use geom_core::SizedPass;
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    self, Answer, Answered, AttemptEnd, Says, decide, decide_nonzero, straddle,
};
use geom_core::{
    Band, Decide, Indeterminate, Margin, MarginDiag, NonzeroSign, Point3, Real, Rounded, Sign, Vec3,
};

use super::carrier_distance::Run;
use super::{Door, Route, Undecided, route};
use crate::ScalarLanes;
use crate::circle_distance::{Axes, axes};
use crate::curve_pair::{RootGap, RootUnplaced, Span};
use crate::within_band::{BandReading, BandRefusal};

geom_core::decisions! {
    /// How an edge's carrier stands to a face's: apart, on it, touching
    /// it, or crossing it.
    pub enum EdgeFacePose {
        /// The run stands clear of the face: by a bound read ahead of the
        /// arm's rungs, or by an answer of theirs that has no point of the
        /// run on it.
        Clearance,
        /// A line is parallel to the face's axis.
        AxisParallel,
        /// A parallel line's one distance from the face is zero.
        AxisOffset,
        /// A line's run lies along the plane.
        PlaneRun,
        /// The span lies within the stored frame's reach.
        StoredFrameReach,
        /// The span reaches the graze.
        GrazeReach,
        /// A graze bends away at second order.
        Kappa,
        /// A conic's nearest and farthest stand clear of the plane.
        BellyGraze,
        /// A conic's plane is parallel to the plane.
        PlaneParallel,
        /// A conic's plane does not stand off the plane.
        PlaneOffset,
        /// Which side of the plane a grazing conic lies on.
        GrazeSide,
        /// A line crosses the face, touches it, or misses it.
        Disc,
        /// A line meets the cone over its span only by crossing it.
        ConeAcross,
        /// A line climbs steeper or shallower than the cone.
        ConeLead,
        /// A line lies on the cone over its span; or a conic on the cone or
        /// the spheroid, its residual over the floor.
        ConeOnSurface,
        /// A line passes through the cone's apex.
        ConeApex,
        /// A line's two roots stand apart from the apex.
        ConeApexSpread,
        /// How deep a line's vertex sits in the cone.
        ConeDepth,
        /// A line touches the cone at its vertex; or a conic the cone or the
        /// spheroid at an extreme, its residual over the floor.
        ConeGraze,
        /// A line touches the spheroid at its vertex.
        SpheroidGraze,
        /// The residual has a second harmonic.
        SecondHarmonic,
        /// The residual's rounding is within the band.
        Noise,
        /// The residual has no first harmonic.
        Coaxial,
        /// The residual's constant is zero.
        Constant,
        /// Which side of the face the residual's extremes lie on.
        Extreme,
        /// A conic passes through the cone's apex.
        ConicApex,
        /// A conic's roots stand apart from the apex.
        ConicApexSpread,
        /// A circle's plane is square to the torus's axis.
        TorusTilt,
        /// A circle's centre is on the torus's axis.
        TorusOffset,
        /// A coaxial circle's one distance from the torus is zero.
        TorusConstant,
        /// A circle is one of the torus's tube circles.
        Meridian,
        /// The circle's plane cuts the tube, touches it, or misses
        /// it.
        TorusPlaneHeight,
        /// The circle touches the contour the plane cuts.
        ContourResidual,
        /// Which side of the centre circle a touch lies on.
        ContourSide,
    }
}

/// **How a span sits against a surface** ([`super::pose()`]; module docs).
///
/// An [`Apart`](Self::Apart) and an [`Isolated`](Self::Isolated) whose method
/// finds no root on the span are one answer: which of them a run clear of a
/// surface gets turns on which reading was decided, and the record does not
/// say it ([`RunOnPlane`]). A reader may part them only where no closed box gets
/// the one and a member of it the other. `topo`'s planar lane does: a line has
/// no bound against a plane ahead of its rungs, and a conic's
/// ([`arc_off_the_plane`]) stays open beside an `Isolated` with no root on the
/// run ([`Answers::Unsaid`]) wherever a member may show it. So does its curved
/// arm for an edge with an end on the face, which is no farther off than that
/// end.
#[derive(Clone, Copy, Debug)]
pub enum Pose<T: Real> {
    /// The span lies on the surface over its whole length: a reading of
    /// values only, with the margin the within-band reader decided it by
    /// ([`within`]).
    Lies(MarginDiag),
    /// The span and the surface do not meet: it is read more than `Kε` off,
    /// and so no point of it is within the zero, `ε`, of the surface. The room
    /// between the two holds a reading's rounding at every `ε` admitted
    /// ([`geom_core::tolerance::ADMISSION_FLOOR`]), and over a box the
    /// enclosure holds it.
    Apart,
    /// The span touches the surface at one nondegenerate double root
    /// ([`Touch`]), the pose's decided special case of an isolated
    /// meeting.
    Tangent(Touch<T>),
    /// The span passes through a singular point of the surface, a cone's
    /// apex ([`Singular`]).
    Through(Singular<T>),
    /// The span meets the surface at isolated roots, which the door's
    /// method finds from what the pose computed ([`Form`]).
    Isolated(Form<T>),
}

impl<T: Decide> Pose<T> {
    /// **Whether no member can be read clear where the pose is this**
    /// ([`Answers::Moot`]). A conic's `Tangent` says so: where its bound is the
    /// whole turn's, the touch is on that turn; and its touch over a plane is on
    /// the run, or joined to an end of it by a stretch read off the plane
    /// ([`reaches`]), where the run, which climbs on from there, was read clear
    /// ahead of the arm. A line's does not, as a line's reach is read wider than
    /// `Kε` ([`arc`]) and may cover part of a run that is clear. `Isolated` says
    /// no: its roots are not found yet, and there may be none.
    pub(super) fn meets(&self, span: &Span<'_, T>) -> bool {
        match self {
            Self::Lies(_) | Self::Through(_) => true,
            Self::Tangent(_) => span.carrier().conic().is_some(),
            Self::Apart | Self::Isolated(_) => false,
        }
    }
}

/// **A double root the pose decided** ([`Pose::Tangent`]).
#[derive(Clone, Copy, Debug)]
pub struct Touch<T: Real> {
    /// The root's parameter on the carrier, within half a turn of the
    /// span's middle on a conic.
    pub at: T,
    /// Its point.
    pub point: Point3<T>,
    /// An arc of carrier parameters about `at` that holds every
    /// parameter on the span, or between the span and `at`, whose point
    /// is within the band of the surface: it never understates that arc
    /// there. Past both (a line × cone's arc is read through the run's
    /// reach from the apex) it claims nothing.
    pub arc: (T, T),
    /// The same arc at the band's escalation `Kε`: every parameter there
    /// whose point is within `Kε` of the surface. A touch past the span
    /// is not `Apart` only where this reach covers part of the span, and
    /// that part is all it says anything of.
    pub reach: (T, T),
}

/// **A singular point of the surface on the span** ([`Pose::Through`]).
#[derive(Clone, Copy, Debug)]
pub struct Singular<T: Real> {
    /// The point's parameter on the carrier.
    pub at: T,
    /// The singular point itself (a cone's apex).
    pub point: Point3<T>,
    /// How far from `at`, in the carrier's parameter, a root of the
    /// residual near the point can lie.
    pub spread: T,
}

/// **What the pose computed for the door's method** ([`Pose::Isolated`]):
/// private to the arms, so the method reads it without re-deciding it.
#[derive(Clone, Copy, Debug)]
pub struct Form<T: Real>(pub(super) Formed<T>);

/// The arms' forms ([`Form`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum Formed<T: Real> {
    /// A line across a plane: its one root.
    PlaneLine { root: T },
    /// A conic across a plane: its two roots, each within half a turn of
    /// the span's middle.
    PlaneConic { roots: [T; 2] },
    /// A line across a wall or a sphere: its two roots and a bound on
    /// either's rounding in the line's parameter.
    LineQuadratic { roots: [T; 2] },
    /// A line against a cone, off the apex.
    LineCone(LineConeForm<T>),
    /// A line against a torus, which it never lies on.
    LineTorus,
    /// A spline span against an analytic face: the method reads the ring
    /// composite on its pieces ([`super::composite`]).
    SplineComposite,
    /// A line against a spline chart: the method reads its cells
    /// ([`super::line_patch`]).
    LinePatch,
    /// A conic on the first-harmonic lane, crossing: its extremes read
    /// definitely on either side.
    FirstHarmonic(super::circle_roots::FirstHarmonic<T>),
    /// A conic on the ladder lane, `Lies` excluded.
    Ladder,
    /// A circle against a torus whose axis it is parallel to, off the
    /// axis, its extremes placed.
    TorusParallel {
        far: super::circle_torus::Band3,
        near: super::circle_torus::Band3,
    },
    /// A conic against a torus on the general walk, `Lies` excluded.
    TorusWalk,
    /// A spiric across a plane not parallel to its own: the line where
    /// the two planes meet, a unit direction from its point nearest the
    /// spiric's foot ([`super::spiric_plane`]), `across`, the unit in
    /// the spiric's plane square to the line, and `sine`, the planes' tilt
    /// sine as the line's own form reads it, `√(α² + β²)`: a move `d`
    /// along `across` is a height `d·sine` off the plane. It is the
    /// `|û × n̂|` the parallel rung decides to a rounding, not that value.
    SpiricPlane {
        line: geom::Line<T>,
        across: geom_core::Vec3<T>,
        sine: T,
    },
}

/// **How a line crosses a cone off the apex** ([`Formed::LineCone`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum LineConeForm<T: Real> {
    /// One way over the run, so at one point of it at most
    /// ([`ConeRead::OneWay`]).
    OneWay(super::line_quadric::Across<T>),
    /// Twice, on its whole line, by this discriminant ([`ConeRead::Two`]).
    Twice { disc: T },
    /// Parallel to a generator, and not shown to go one way: the method
    /// cannot read it.
    Parallel,
}

/// **Which pose rung read in the band** ([`PoseRefusal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseRung {
    /// Whether a conic's plane is parallel to the plane, and its offset.
    PlaneParallel,
    /// Whether a conic reaches a plane, grazes it or misses it.
    BellyGraze,
    /// Whether a line runs parallel to a wall's axis or to a plane over
    /// the span, and its offset.
    AxisParallel,
    /// Whether a line crosses a wall or a sphere, grazes it or misses it.
    Discriminant,
    /// A first harmonic's noise meter.
    Noise,
    /// Whether a residual is constant along the carrier, and its value.
    Coaxial,
    /// A first harmonic's extremes, and a round span's distance from an
    /// elliptic wall.
    Extreme,
    /// The relative curvature across a double root.
    Kappa,
    /// Whether the span reaches a cone's apex.
    Apex,
    /// The spread of the residual's roots about a cone's apex the span
    /// reaches.
    ApexSpread,
    /// Whether a line turns off a cone's generator over the span, and,
    /// along one, its run's whole reach through the cone's floor
    /// (`EdgeFacePose::ConeOnSurface`), whose gap refuses here.
    ConeLead,
    /// Whether a circle is a torus's meridian.
    Meridian,
    /// A torus's contour reached by a circle parallel to its axis.
    Contour,
    /// Whether the span stays within the band of the surface, read by the
    /// within-band reader ([`crate::within_band`]), whose measured
    /// distance fell in the band's gap.
    WithinBand,
    /// Whether a spiric span is in its two-oval convention,
    /// `0 < |offset| < R − r`.
    SpiricRegime,
}

/// **Why [`super::pose()`] gave no class**, the why of its window
/// ([`Undecided`]). A graze rung in band ([`PoseRung::BellyGraze`],
/// [`PoseRung::Discriminant`] on a wall or a sphere, [`PoseRung::Extreme`],
/// [`PoseRung::Kappa`]) is a window over the graze's reach at the band's
/// escalation `Kε` about its extreme, clipped to the span; a line's
/// [`PoseRung::Apex`] or [`PoseRung::ApexSpread`] in band is a window over
/// the roots' spread about the apex, widened by `Kε`. Every other refusal,
/// and a conic's apex rungs (whose residual has roots the spread does not
/// hold), is one window over the whole span.
#[derive(Clone, Copy, Debug)]
pub enum PoseRefusal {
    /// A rung's reading fell in the band: in its escalation gap, or in
    /// its zero band where the class needs it definite (a higher-order
    /// contact, a carrier no point of which reads off the surface), whose
    /// `diag` is the gate's rejection of the zero reading
    /// ([`PoseRefusal::zero_band`]).
    InBand {
        /// The rung.
        rung: PoseRung,
        /// Its reading.
        diag: PoseMargin,
    },
    /// A meter the rung reads refused: the reading's own error is not
    /// definitely inside the band. No margin says how far it was.
    Meter {
        /// The rung.
        rung: PoseRung,
        /// The meter's row.
        row: geom_core::Predicate,
    },
    /// An arm the table has not built ([`Route::implemented`]), or one
    /// `cross` does not read yet ([`CONIC_OR_SPLINE_ON_A_SPLINE_FACE`]).
    Unbuilt(Route),
    /// The within-band reader stopped at the kernel's limit
    /// ([`BandRefusal::Limit`]): no stage of it decides whether the span
    /// lies on the surface at this tolerance. The input is not ambiguous
    /// there, so this is never [`PoseRefusal::InBand`].
    KernelLimit(crate::AnalyticRung3Refusal),
    /// A carrier or surface the arm does not read, or readings that
    /// contradict: a kernel fault.
    Fault(&'static str),
}

crate::door_margin::door_margin! {
    /// **The reading a pose rung left in band** ([`PoseRefusal::InBand`]).
    PoseMargin
}

impl PoseRefusal {
    /// A rung's escalation.
    pub(super) const fn in_band(rung: PoseRung) -> impl Fn(Indeterminate) -> Self {
        move |diag| Self::InBand {
            rung,
            diag: PoseMargin::of(diag),
        }
    }

    /// Whether a rung read in its zero band where the class needs it
    /// definite: its refusal is the gate's rejection of a zero reading,
    /// no margin of a gap.
    #[must_use]
    pub fn zero_band(&self) -> bool {
        matches!(self, Self::InBand { diag, .. } if diag.margin.rejected_sign() == Some(Sign::Zero))
    }

    /// **What a zero-band refusal is, in the root doors' shape** (read by
    /// the root doors' readers here, `line_quadric`, `conic_quadric` and
    /// `circle_torus`, and by topo's `boolean::reduce`):
    /// a rung's zero reading is a graze the class cannot call,
    /// [`crate::roots::Unsettled::Tangency`]. `None` for a refusal that
    /// is not a zero-band one.
    #[must_use]
    pub fn unsettled(&self) -> Option<crate::roots::Unsettled> {
        self.zero_band()
            .then_some(crate::roots::Unsettled::Tangency)
    }
}

/// **A rung read in its zero band where the class needs it definite**:
/// the gate's rejection of the zero reading `decided`
/// ([`geom_core::k_stats::gate_rejection`]), passing only a definite
/// sign.
fn zero_band<N: geom_core::decision::Names>(
    rung: PoseRung,
    name: N,
    decided: geom_core::Decided,
    band: Band,
) -> PoseRefusal {
    PoseRefusal::InBand {
        rung,
        diag: PoseMargin::of(N::erase(geom_core::k_stats::gate_rejection(
            name,
            decided,
            band,
            geom_core::SizedPass::NonZero,
        ))),
    }
}

/// **A conic or a spline span against a spline face, as `cross` reads
/// it**: unbuilt. The table routes the pair to the spline-face door
/// ([`route`]), which the boolean's sweep reads by its boxes; the
/// crossing reading waits for the arm that decides it by the signs of
/// Bernstein coefficients, as a line's is decided
/// (`work/inside/cross-answers-a-spline-arm-with-a-whole-span-window`).
pub const CONIC_OR_SPLINE_ON_A_SPLINE_FACE: Route = Route {
    door: Door::SplineFace,
    implemented: false,
    note: "a conic or a spline span against a spline face has no crossing reading: its \
           Bernstein arm is unbuilt \
           (work/inside/cross-answers-a-spline-arm-with-a-whole-span-window)",
};

/// **An arm's refusal, and the stretch of the span it confines**: `None`
/// is the whole span ([`PoseRefusal`]'s rung list).
pub(super) struct Refused<T> {
    pub(super) why: PoseRefusal,
    window: Option<(T, T)>,
}

impl<T> Refused<T> {
    /// `why`, over the stretch `window` of the span.
    pub(super) const fn over(why: PoseRefusal, window: Option<(T, T)>) -> Self {
        Self { why, window }
    }
}

impl<T> From<PoseRefusal> for Refused<T> {
    fn from(why: PoseRefusal) -> Self {
        Self { why, window: None }
    }
}

/// **The pose of `span` against `surface`** ([`super::pose()`]): the arm
/// [`route`] names, read by its rungs.
///
/// # Errors
///
/// [`Undecided`]: the stretch of the span not read, ascending, and its
/// [`PoseRefusal`].
pub fn pose<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Undecided<T, PoseRefusal>> {
    readable(span, surface, band)?;
    clear_first(
        span,
        surface,
        band,
        || Ok(Pose::Apart),
        || arm(span, surface, band),
        |read| match read {
            Ok(Pose::Apart) => Answers::Shown,
            Ok(pose) if pose.meets(span) => Answers::Moot,
            _ => Answers::Unsaid,
        },
    )
}

/// **What a reading says of the clearance asked ahead of it** ([`clear_first`]).
/// It speaks of what the clearance bounds: the run, for a line against a wall
/// ([`off_the_wall`]) and a spiric or a conic against a plane
/// ([`off_the_plane`], [`arc_off_the_plane`]); the whole turn, for a conic
/// against a curved surface ([`culled`]).
pub(super) enum Answers {
    /// What the bound shows holds of every member, and each finds so where the
    /// box does. Of a clearance: no point of the run is on the surface. So a
    /// closed form's empty answer, and an `Apart`; not a conic's empty answer,
    /// whose roots are searched: another member's search may refuse where this
    /// one found none.
    Shown,
    /// Nothing rests on the bound. No member can be shown it (of a clearance: the
    /// pose says so, [`Pose::meets`], or each has a meeting on the run), or the
    /// reader answers alike whichever its member was shown.
    Moot,
    /// Neither.
    Unsaid,
}

/// **A run against a surface, asked first whether it stands clear**
/// ([`off_the_surface`]): `clear` where it does, else what `read` reads, whose
/// answer `says` what it is.
///
/// **A run that meets the surface nowhere is one answer on the record**
/// (`EdgeFacePose::Clearance`), whichever reading shows it: over a box the
/// rungs may answer, or the door's method find no root on the span, where a
/// member stands clear by its bound. What they read is definite where nothing
/// is left open on their record, so there the answer holds of every member and
/// the record says it once. A rung left open stays, the clearance beside it.
///
/// **Whether anything rests on a clearance that did not show.** Where every
/// member has a point on the surface of what the clearance bounds
/// ([`Answers::Moot`]), nothing rests on the reading and it leaves nothing.
/// Anywhere else a member may have been shown clear, and an undecided reading
/// goes on the record, the box's cue to split. Decided not clear, it holds of
/// every member and leaves nothing: the answer is what `read` reads.
pub(super) fn clear_first<T: ScalarLanes, R>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
    clear: impl FnOnce() -> R,
    read: impl FnOnce() -> R,
    says: impl FnOnce(&R) -> Answers,
) -> R {
    match off_the_surface(span, surface, band) {
        Some(clearance) => past_a_clearance(clearance, clear, read, says),
        None => read(),
    }
}

/// [`clear_first`]'s one body, on a clearance already read.
pub(super) fn past_a_clearance<R>(
    clearance: geom_core::k_stats::OneSided,
    clear: impl FnOnce() -> R,
    read: impl FnOnce() -> R,
    says: impl FnOnce(&R) -> Answers,
) -> R {
    past_a_bound((EdgeFacePose::Clearance, clearance), clear, read, says)
}

/// **An answer that a bound shows ahead of the rungs, said once on the record
/// whichever finds it**: `row`'s, positive. `shown` where the bound shows it,
/// else what `read` reads, whose answer `says` whether it is the same one
/// ([`Answers`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: the reading behind the bound, whose record gives way to the one answer where it finds the same with nothing left open, and is spliced whole anywhere else"
)]
fn past_a_bound<R>(
    (row, bound): (EdgeFacePose, geom_core::k_stats::OneSided),
    shown: impl FnOnce() -> R,
    read: impl FnOnce() -> R,
    says: impl FnOnce(&R) -> Answers,
) -> R {
    if bound.prunes(SizedPass::Positive).is_some() {
        // The reading just shown: its one verdict goes on the record.
        let _ = bound.rests();
        return shown();
    }
    let read = geom_core::k_stats::sealed(read);
    let says = says(read.look());
    if matches!(says, Answers::Shown) && read.recorded().escalations.is_empty() {
        let read = read.stepped("the rungs find what the bound shows, which the record says once");
        geom_core::k_stats::answered(row, Sign::Positive);
        return read;
    }
    // Ahead of the reading behind it, as it was asked: a leaf is split or refused
    // by the first question that it leaves open (`editor_core::drive`), and a
    // split may show the bound where that reading is a sliver at every width.
    if !matches!(says, Answers::Moot) && bound.undecided().is_some() {
        let _ = bound.rests();
    }
    read.splice()
}

/// **Whether the run stands clear of the surface, by a bound that holds
/// whichever way it leans** (`EdgeFacePose::Clearance`), read off the record:
/// a conic's by its ball ([`culled`]), and from a plane by its run's own
/// heights ([`arc_off_the_plane`]); a line's from a wall ([`off_the_wall`]);
/// a spiric's from a plane ([`off_the_plane`]). `None` where the arm has no
/// such bound.
fn off_the_surface<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Option<geom_core::k_stats::OneSided> {
    let way = route(span.carrier().kind(), surface.kind());
    if !way.implemented {
        return None;
    }
    match way.door {
        Door::ConicQuadric | Door::ConicTorus => {
            culled(span, span.carrier().conic()?, surface, band)
        }
        Door::LineRoots => match (span.carrier(), surface) {
            (&geom::Curve3::Line(line), &geom::Surface::Cylinder { frame, radius, .. }) => {
                let axis = geom::Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                };
                Some(off_the_wall(
                    line,
                    (axis, radius.get()),
                    span.params(),
                    band,
                ))
            }
            (&geom::Curve3::Line(line), &geom::Surface::EllipticCylinder { frame, section }) => {
                Some(off_the_elliptic_wall(
                    line,
                    (&frame, section),
                    span.params(),
                    band,
                ))
            }
            (&geom::Curve3::Line(line), &geom::Surface::Cone(cone)) => {
                let axis = geom::Line {
                    origin: cone.apex(),
                    dir: cone.axis_unit(),
                };
                Some(off_the_cone(
                    line,
                    (axis, cone.slope()),
                    span.params(),
                    band,
                ))
            }
            _ => None,
        },
        Door::SpiricPlane => off_the_plane(span, surface, band),
        Door::PlaneCrossing => arc_off_the_plane(span, surface, band),
        _ => None,
    }
}

/// **Whether a run stands off a surface by at least `by`**, its bound whichever
/// way it leans (`EdgeFacePose::Clearance`): what [`Pose::Apart`] says.
fn stands_off<T: Decide>(by: T, band: Band) -> geom_core::k_stats::OneSided {
    k_stats::one_sided(
        EdgeFacePose::Clearance,
        Margin::of(by),
        band,
        "a proof: a run not shown clear is read by the arm's rungs, and the reading is put back \
         unless their answer holds of every member shown clear",
    )
}

/// **A line's run against a wall, about its middle.**
struct WallOffset<T> {
    /// How far outside the wall the run's middle stands.
    at_mid: T,
    /// `|d⊥|`, the line's speed off the axis.
    speed: T,
    /// The run of the line's parameter.
    run: T,
}

impl<T: Decide> WallOffset<T> {
    fn of(line: geom::Line<T>, (wall, radius): (geom::Line<T>, T), (t0, t1): (T, T)) -> Self {
        let d = line.dir.get();
        let mid = geom::mid_param(t0, t1);
        Self {
            at_mid: wall.distance(line.origin + d * mid) - radius,
            // `|d⊥|` as `|d × â|`, kept for the lines whose drift is asked:
            // near parallel it holds more digits at `f64` than
            // `|d − â(d·â)|`, and at a value the read door does not narrow
            // (`Real::meet_readings`) it reads a turned parallel line's drift
            // as zero at a fine band where that one does not.
            speed: d.cross(wall.dir.get()).norm(),
            run: (t1 - t0).abs(),
        }
    }

    /// [`Self::of`] an elliptic cylinder's wall. `at_mid` is no more in
    /// size than how far the middle stands from the wall
    /// ([`crate::elliptic_stand_off`]).
    fn of_elliptic(
        line: geom::Line<T>,
        (frame, section): (&geom::Frame<T>, geom::SectionAxes<T>),
        (t0, t1): (T, T),
    ) -> Self {
        let at = line.at(geom::mid_param(t0, t1));
        Self {
            at_mid: crate::elliptic_stand_off(*frame, section, at),
            speed: line.dir.get().cross(frame.axis()).norm(),
            run: (t1 - t0).abs(),
        }
    }

    /// The most the run's distance from the axis, or from an elliptic wall,
    /// parts from its middle's.
    fn half_drift(&self) -> T {
        self.speed * self.run / T::from_f64(2.0)
    }

    /// Whether the run keeps its side of the wall however it leans: by at
    /// least its middle's distance less half the drift.
    fn stands_off(&self, band: Band) -> geom_core::k_stats::OneSided {
        stands_off(self.at_mid.abs() - self.half_drift(), band)
    }
}

/// **Whether a line's run stands clear of a wall** ([`off_the_surface`]): its
/// distance from the axis changes along it no faster than the line leaves
/// the axis's direction, so the run keeps its side of the wall by at least
/// its middle's distance less half the drift, however it leans.
pub(super) fn off_the_wall<T: Decide>(
    line: geom::Line<T>,
    wall: (geom::Line<T>, T),
    run: (T, T),
    band: Band,
) -> geom_core::k_stats::OneSided {
    WallOffset::of(line, wall, run).stands_off(band)
}

/// [`off_the_wall`] of an elliptic cylinder's wall, whose distance from a
/// line changes along it no faster than the line leaves the axis's
/// direction either.
pub(super) fn off_the_elliptic_wall<T: Decide>(
    line: geom::Line<T>,
    wall: (&geom::Frame<T>, geom::SectionAxes<T>),
    run: (T, T),
    band: Band,
) -> geom_core::k_stats::OneSided {
    WallOffset::of_elliptic(line, wall, run).stands_off(band)
}

/// **Whether `span` may be read against `surface` at all**, asked ahead of the
/// clearance and the rungs: a line against a cone, whose apex
/// [`beside_the_apex`] asks. Every other pair may.
///
/// # Errors
///
/// The whole span, unread, with [`beside_the_apex`]'s refusal.
pub(super) fn readable<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<(), Undecided<T, PoseRefusal>> {
    let (&geom::Curve3::Line(line), Some(cone)) = (span.carrier(), surface.cone()) else {
        return Ok(());
    };
    beside_the_apex(line, cone, span.params(), band).map_err(|why| Undecided {
        window: super::ascending(span.params()),
        why,
    })
}

/// **Whether a line may be read against a cone over its run**: the cone's apex
/// stands within the rounding reach of the run
/// ([`crate::implicit::apex_within_reach`]). It is asked ahead of the
/// clearance and the rungs, each of which reads the residual across that
/// distance.
///
/// # Errors
///
/// [`PoseRefusal::KernelLimit`] where it is not shown to.
pub(super) fn beside_the_apex<T: Decide>(
    line: geom::Line<T>,
    cone: &geom::Cone<T>,
    run: (T, T),
    band: Band,
) -> Result<(), PoseRefusal> {
    let nearest = line.at(line.param_within(cone.apex(), super::ascending(run)));
    crate::implicit::apex_within_reach(cone, nearest, band).map_err(|past| {
        PoseRefusal::KernelLimit(crate::AnalyticRung3Refusal::PastReach {
            operand: geom::SurfaceKind::Cone,
            reach: past.reach,
        })
    })
}

/// **Whether a line's run stands clear of a cone** ([`off_the_surface`]): by
/// the least its residual is over the run (`super::line_quadric`'s
/// `cone_stand_off`), whichever way it leans, along a generator's direction
/// too.
pub(super) fn off_the_cone<T: Decide>(
    line: geom::Line<T>,
    cone: (geom::Line<T>, geom::ConeSlope<T>),
    run: (T, T),
    band: Band,
) -> geom_core::k_stats::OneSided {
    stands_off(super::line_quadric::cone_stand_off(line, cone, run), band)
}

/// **Whether a spiric section stands clear of a plane** ([`off_the_surface`]): its
/// height at the span's cover ball less what the two planes' tilt moves it
/// over the ball ([`height_and_tilt`]). `None` where the span's convention is
/// not read, which the arm refuses.
fn off_the_plane<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Option<geom_core::k_stats::OneSided> {
    let (&geom::Curve3::Spiric { frame, offset, .. }, &geom::Surface::Plane { frame: plane, .. }) =
        (span.carrier(), surface)
    else {
        return None;
    };
    // Off the record: outside the convention the arm refuses, and says so.
    let ring = span.carrier().spiric_torus()?;
    let (regime, _) = k_stats::Wanting::reading(
        "a section outside its convention is left to the arm, which reads it again",
        || spiric_convention((ring, offset), band),
    );
    if !matches!(regime, Ok(geom::SpiricRegime::TwoOvals)) {
        return None;
    }
    let u = frame.u_ref();
    let foot = frame.origin() + u * offset;
    let (height, levered) = height_and_tilt(span, (foot, u), (plane.origin(), plane.axis()))?;
    Some(stands_off(height.abs() - levered, band))
}

/// **Whether a conic's run stands clear of a plane** ([`off_the_surface`]):
/// how far the lower or the higher of its heights over the plane stands from
/// it, over the run alone ([`run_heights`]). The rest of the turn
/// is no part of it: a circle that grazes the plane or crosses it off the run
/// leaves the run clear. `None` for a line, whose run the arm reads by its two
/// ends.
///
/// Where the run holds the conic's point nearest the plane, its height is the
/// belly as the arm reads it ([`conic_extremes`]), so the bound shows the miss that
/// the arm would, and no other. It is asked first, so it has to be right for a
/// conic of any size: two heights of the conic's size part by the band's order at a
/// graze, and no point that the run could be read from is near both of its far
/// ends.
fn arc_off_the_plane<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Option<geom_core::k_stats::OneSided> {
    let &geom::Surface::Plane { frame, .. } = surface else {
        return None;
    };
    let conic = span.carrier().conic()?;
    let (low, high) = run_heights(conic, span.params(), (frame.origin(), frame.axis()));
    Some(stands_off(low.max(-high), band))
}

/// The arm [`route`] names, read by its rungs.
pub(super) fn arm<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Undecided<T, PoseRefusal>> {
    let carrier = span.carrier();
    let way = route(carrier.kind(), surface.kind());
    let read = if way.implemented {
        match way.door {
            Door::PlaneCrossing => plane(span, surface, band),
            Door::LineRoots => line(span, surface, band),
            Door::ConicQuadric => conic_quadric(span, surface, band),
            Door::ConicTorus => conic_torus(span, surface, band).map_err(Refused::from),
            Door::SpiricPlane => spiric_plane(span, surface, band).map_err(Refused::from),
            Door::SplineComposite => Ok(spline_composite(span, surface, band)),
            // A line against a spline chart is read by its method alone
            // (`super::line_patch`): no pose is decided ahead of its cells.
            Door::SplineFace if matches!(carrier, geom::Curve3::Line(_)) => {
                Ok(Pose::Isolated(Form(Formed::LinePatch)))
            }
            Door::SplineFace => Err(PoseRefusal::Unbuilt(CONIC_OR_SPLINE_ON_A_SPLINE_FACE).into()),
            Door::Spiric | Door::Sheet | Door::EllipticCylinder | Door::Spheroid => {
                Err(PoseRefusal::Unbuilt(way).into())
            }
        }
    } else {
        Err(PoseRefusal::Unbuilt(way).into())
    };
    read.map_err(|Refused { why, window }| Undecided {
        window: window.unwrap_or_else(|| super::ascending(span.params())),
        why,
    })
}

/// The end rule's run, read on the arm's surface ([`reaches`]): whether
/// the carrier over these parameters is everywhere decided on it, a point
/// of it decided off it, or neither
/// ([`super::carrier_distance::run_reading`]).
pub(super) type OnRun<'a, T> = &'a dyn Fn(Run<T>) -> super::carrier_distance::RunReading;

// ----------------------------------------------- a conic's clearance

/// **A conic's clearance: the ball cull** ([`off_the_surface`]), one-sided.
/// Shown, the span is `Apart` from `surface`; not shown, in band and short of
/// clear alike, it hands on to the arm's rungs, which answer whole
/// ([`clear_first`]). `None` where the surface has no such bound.
///
/// The whole conic lies in the ball about its centre `m` whose radius
/// `ℓ` is its larger semi-axis, so the cull is the carrier's, sound for
/// any span of it, and a span's `Apart` is the turn's (the closed rungs
/// behind it read the turn too). Each kind has a signed function `g`,
/// 1-Lipschitz in space up to the stated constant `L`, whose sign is the
/// residual's ([`crate::implicit_residual`]), so over the ball `g` keeps
/// the sign of `g(m)` wherever `|g(m)| > L·ℓ`, and the conic meets no
/// point of the surface. `Apart` claims more: the conic stands past `Kε`
/// of the surface (a conic within `Kε` is a window, W2), so the question
/// is the bound less `Kε`, `|g(m)| − L·ℓ − escalate`, in metres:
///
/// - **sphere**: `|p − S| − R`, the distance to the centre less a
///   constant: 1-Lipschitz, and the residual `(|p − S|² − R²)/2R` is it
///   times the positive `(|p − S| + R)/2R`.
/// - **cylinder**: `ρ − R`, `ρ` the distance to the axis line: 1-Lipschitz
///   as a distance to a set, `n` unit by type (`UnitVec3`), and the
///   residual `(ρ² − R²)/2R` is it times a positive factor.
/// - **cone**: `ρ cos α − |h| sin α`, the residual itself
///   ([`crate::cone_elevation`] on the double cone): the smaller of the
///   two forms `ρ cos α ∓ h sin α`, each with gradient
///   `cos α ∇ρ ∓ sin α ∇h`, `∇ρ ⊥ ∇h` unit off the axis, so of norm
///   `L = √(sin²α + cos²α)` at the pair read off the stored slope; a
///   minimum of `L`-Lipschitz forms is `L`-Lipschitz, both nappes and the
///   axis included (`ρ` and `|h|` are 1-Lipschitz there too).
/// - **torus**: `√((ρ − R)² + h²) − r`, the distance to the spine circle
///   less the tube radius: 1-Lipschitz as a distance to a set, and the
///   residual `((ρ − R)² + h² − r²)/2r` is it times the positive
///   `(√(·) + r)/2r` for `r > 0`. Nothing in that reads `R > r`: a
///   spindle's zero set is the same `√(·) = r`, and its `g` the same.
///   The cull reads a ring all the same, which a torus holds
///   ([`geom::RingTorus`]): a tube radius at or below zero would break
///   the factor's sign.
///
/// **Re-posed** (standing claim 1, `[simple.conditioned]`): `m` is read
/// through the conic's points ([`Conic::point_at`]), the midpoint of two
/// antipodal ones (`P(θ) + P(θ + π) = 2c` on a circle and an ellipse
/// alike), never its stored or derived centre; `g(m)` is read from
/// `e = m − origin`, the surface's stored origin, never as harmonic
/// extremes `c₀ ± A` (which cancel for a far-centred pair at `u·|e|²/2R`):
/// an axis's offset as `|e × n|`, never `e − (e·n)n`, which cancels far
/// along it. It charges nothing.
///
/// **Why the question is past `Kε`, not past zero.** `|g(m)| − L·ℓ`
/// bounds the conic's distance from the surface; deciding it alone asks
/// whether that distance is past zero, the wrong question for `Apart`,
/// and the band then reads the bound against `Kε` with no room for its
/// own rounding: a circle of radius 363 m grazing a wall of radius
/// 0.0094 m at 0.999·`Kε` (`ε` = 1e-12) read past `Kε` and answered
/// `Apart` (`cull_rows`'
/// `a_large_circle_grazing_a_wall_within_the_escalation_is_not_culled`).
/// Asked past `Kε`, a `Positive` reading puts the computed bound at
/// `2Kε` or more, and its rounding is bounded by the session box (D4,
/// 1 km a coordinate, so no length past its diagonal `2√3` km): the
/// conic's points, their midpoint, `e`, `|e × n|` or `|e|`, `g`, `L·ℓ`
/// and the two differences take about sixteen ulps of that diagonal (one
/// ulp of 3.46 km is 4.5e-13 m), 7.3e-12 m, against `Kε` = 1e-11 m at
/// `ε` = 1e-12, the least `ε` the kernel runs. So the true bound stands
/// past `2Kε − 7.3e-12 > Kε`, and the conic past `Kε`.
///
/// **The room is `Kε`, and not the rounding alone**, since the rungs behind it
/// read the residual, which inside a wall of radius `r` falls short of the
/// distance `d` by `d²/2r`: a conic a little past `Kε` of a small wall reads
/// within `Kε` there, and is theirs.
pub(super) fn culled<T: Decide>(
    span: &Span<'_, T>,
    conic: &dyn Conic<T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Option<geom_core::k_stats::OneSided> {
    let (t0, t1) = span.params();
    let (a, b) = conic.semi_axes();
    let reach = a.abs().max(b.abs());
    let at = geom::mid_param(t0, t1);
    let half_turn = geom::conic_period::<T>().length() / T::from_f64(2.0);
    let (p, q) = (conic.point_at(at), conic.point_at(at + half_turn));
    let m = p.mid(q);
    // `m`'s height along the unit axis `n` and its distance from the axis
    // line, `|e × n|`.
    let split = |origin: Point3<T>, n: geom_core::UnitVec3<T>| {
        let e = m - origin;
        (e.dot(n.get()), e.cross(n.get()).norm())
    };
    let (g, lipschitz) = match *surface {
        geom::Surface::Sphere { frame, radius, .. } => {
            ((m - frame.origin()).norm() - radius.get(), T::one())
        }
        // The image's distance from its sphere, at most the point's.
        geom::Surface::Spheroid { frame, radii } => {
            let onto = geom::ToSphere::of(frame, radii);
            (
                onto.vector(m - onto.centre()).norm() - onto.radius(),
                T::one(),
            )
        }
        geom::Surface::Cylinder { frame, radius, .. } => {
            let (_, rho) = split(frame.origin(), frame.axis_unit());
            (rho - radius.get(), T::one())
        }
        geom::Surface::Cone(cone) => {
            let (h, rho) = split(cone.apex(), cone.axis_unit());
            let (sin, cos) = cone.slope().sin_cos();
            (
                rho * cos - h.abs() * sin,
                (sin.powi(2) + cos.powi(2)).sqrt(),
            )
        }
        geom::Surface::Torus { frame, .. } | geom::Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = surface.revolved_radii();
            let (h, rho) = split(frame.origin(), frame.axis_unit());
            (
                ((rho - major_radius).powi(2) + h.powi(2)).sqrt() - minor_radius,
                T::one(),
            )
        }
        _ => return None,
    };
    let room = band.escalate_width().at::<T>();
    Some(stands_off(g.abs() - reach * lipschitz - room, band))
}

/// Whether the ball cull shows `span` clear of `surface` ([`culled`]).
#[cfg(test)]
pub(super) fn shown_clear<T: Decide>(
    span: &Span<'_, T>,
    conic: &dyn Conic<T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> bool {
    culled(span, conic, surface, band)
        .is_some_and(|clear| clear.prunes(SizedPass::Positive).is_some())
}

// ------------------------------------------------------------- shared

/// **The axis-parallel rung's drift** (`EdgeFacePose::AxisParallel`):
/// how far a line's residual moves over the span, a length. `true` in the
/// zero band, where the residual reads as one value: a wall's reader goes on
/// to its offset ([`axis_offset`]). `false` past the band, where the line is
/// not parallel: a wall's next rung reads it, and against a plane it has its
/// one root ([`plane_line`]).
///
/// # Errors
///
/// The rung's diagnostics in band ([`PoseRung::AxisParallel`]).
pub(super) fn axis_drift<T: Decide>(drift: Margin<T>, band: Band) -> Result<bool, Indeterminate> {
    Ok(
        match decide(EdgeFacePose::AxisParallel, drift, band).map_err(Escalation::erased)? {
            Sign::Zero => true,
            Sign::Positive | Sign::Negative => false,
        },
    )
}

/// **The axis-parallel rung's offset** (C5's "decided like
/// `EdgePairPose::Parallel`", `EdgeFacePose::AxisOffset`): a line
/// whose drift read zero, its residual `at_mid` at the span's middle to
/// within `half_drift` everywhere on the span: on the surface where that
/// is in the zero band all round, apart where it is definitely
/// one-signed.
///
/// # Errors
///
/// [`PoseRung::AxisParallel`] in band.
fn axis_offset<T: Decide>(at_mid: T, half_drift: T, band: Band) -> Result<Constant, PoseRefusal> {
    constant_residual_as(
        EdgeFacePose::AxisOffset,
        PoseRung::AxisParallel,
        (at_mid, half_drift),
        band,
    )
}

/// **A residual read as one value** on `name`: `value` to within `spread`
/// everywhere on the span ([`crate::roots::spread_readings`]), decided as
/// `curve_pair`'s two extremes are ([`crate::curve_pair::pose::TwoEnds`]).
pub(crate) use crate::curve_pair::pose::TwoEnds as Constant;

/// The one reading of a constant residual ([`Constant`]) decided as
/// `name`, the spread's gap refusing on `rung`.
fn constant_residual_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    rung: PoseRung,
    (value, spread): (T, T),
    band: Band,
) -> Result<Constant, PoseRefusal> {
    extremes_residual_as(name, rung, (value - spread, value + spread), band)
}

/// [`constant_residual_as`] for a residual whose least and greatest are
/// read apart, `(lo, hi)`: the one reading of two extremes
/// ([`crate::curve_pair::pose::ends_as`]), a gap refusing on `rung`.
///
/// # Errors
///
/// [`PoseRefusal::InBand`] on `rung` where either is in the band's gap.
fn extremes_residual_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    rung: PoseRung,
    ends: (T, T),
    band: Band,
) -> Result<Constant, PoseRefusal> {
    crate::curve_pair::pose::ends_as(name, ends, band)
        .map_err(N::erase)
        .map_err(PoseRefusal::in_band(rung))
}

impl Constant {
    /// The class, a straddle refusing on `rung`, and a reading on the
    /// surface the reader's ([`on_surface`]).
    fn pose<T: ScalarLanes>(
        self,
        rung: PoseRung,
        span: &Span<'_, T>,
        surface: &geom::Surface<T>,
        band: Band,
    ) -> Result<Pose<T>, PoseRefusal> {
        match self {
            Self::Apart => Ok(Pose::Apart),
            Self::Lies(_) => on_surface(span, surface, band),
            Self::Straddle(diag) => Err(PoseRefusal::in_band(rung)(diag)),
        }
    }
}

/// **The within-band reader on the span** ([`crate::within_band`]),
/// through the scalar's value channel: the margin it decided by within
/// the band, `None` off it.
///
/// # Errors
///
/// The reader's gap on [`PoseRung::WithinBand`]; its kernel limit as
/// [`PoseRefusal::KernelLimit`].
pub(super) fn within<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Option<MarginDiag>, PoseRefusal> {
    within_reach(span, surface)?;
    let (t0, t1) = span.params();
    match T::within_band(
        crate::within_band::Reader::Pose,
        &span.carrier().value_view(),
        (t0.without_tangent(), t1.without_tangent()),
        &surface.value_view(),
        band,
    ) {
        Ok(BandReading::Within { margin, .. }) => Ok(Some(margin)),
        Ok(BandReading::Off { .. }) => Ok(None),
        Err(BandRefusal::Gap(diag)) => Err(PoseRefusal::in_band(PoseRung::WithinBand)(diag)),
        Err(BandRefusal::Limit(limit)) => Err(PoseRefusal::KernelLimit(limit)),
    }
}

/// **The reach within which a surface's stored frame is read**: past it,
/// the frame's own rounding (its rotation's at the lever) can move the
/// surface by more than the band, so a reading on or off it reads that
/// rounding. The session box's diagonal: the farthest two points of the box
/// stand apart, and the least rounding reach of an admitted run
/// (`geom_core::tolerance::rounding_reach`), so it holds at every one. A cone's
/// apex is asked against the run's own reach instead, where a line is read
/// beside it ([`crate::implicit::apex_within_reach`]). A
/// lever is read from above, off the span's cover, so a conic or a spiric
/// whose cover stands past its points can be refused short of the reach. A
/// surface stored farther off than that is admitted at a larger ε and is
/// refused here all the same, until the run's own reach is handed down
/// (`work/curve/the-reach-doors-read-the-session-box-until-the-rounding-reach-is-handed-down.md`).
/// The one place it is compared.
pub(crate) const STORED_FRAME_REACH: f64 = geom_core::tolerance::SESSION_BOX_DIAGONAL;

/// **Whether the within-band reader may read `span` against `surface`'s
/// stored frame**: the span's lever from the point the surface stores, the
/// farthest its cover stands from it ([`crate::extent::cover_far`]), decided
/// within [`STORED_FRAME_REACH`] (`EdgeFacePose::StoredFrameReach`). A
/// surface that stores no frame reads nothing here.
///
/// # Errors
///
/// [`PoseRefusal::KernelLimit`] ([`crate::AnalyticRung3Refusal::PastReach`])
/// where the reach less the lever is not decided positive or zero.
pub(crate) fn within_reach<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
) -> Result<(), PoseRefusal> {
    let Some(frame) = surface.frame() else {
        return Ok(());
    };
    // The conic doors read a cone about its apex.
    let origin = surface.cone().map_or(frame.origin(), geom::Cone::apex);
    let lever = crate::extent::cover_far(span.carrier(), span.params(), origin);
    let reach = T::from_f64(STORED_FRAME_REACH);
    match geom_core::k_stats::prove(EdgeFacePose::StoredFrameReach, Margin::of(reach - lever)) {
        Ok(Sign::Positive | Sign::Zero) => Ok(()),
        Ok(Sign::Negative) | Err(_) => Err(PoseRefusal::KernelLimit(
            crate::AnalyticRung3Refusal::PastReach {
                operand: surface.kind(),
                reach: STORED_FRAME_REACH,
            },
        )),
    }
}

/// **A rung read the span on the surface**: `Lies` where the reader
/// reads it within the band ([`within`]). The reader reading it off
/// contradicts the rung, a fault.
///
/// # Errors
///
/// [`within`]'s, or that fault.
fn on_surface<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, PoseRefusal> {
    within(span, surface, band)?
        .map(Pose::Lies)
        .ok_or(PoseRefusal::Fault(
            "the within-band reader read off its surface a span a rung read on it",
        ))
}

/// **`Lies` excluded where no rung excludes it**: the reader's *off*
/// hands on, its *within* is `Lies` (`Some`).
///
/// # Errors
///
/// [`within`]'s.
fn unless_lies<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Option<Pose<T>>, PoseRefusal> {
    Ok(within(span, surface, band)?.map(Pose::Lies))
}

/// **A double root an arm read** in the zero band ([`kappa`]).
#[derive(Clone, Copy, Debug)]
struct Graze<T: Real> {
    /// Its parameter on the carrier, within half a turn of the span's
    /// middle on a conic.
    at: T,
    /// The arm's form there (in band), with the bound on its error.
    form: Rounded<T>,
    /// The magnitude of the form's second derivative in the carrier's
    /// parameter there.
    bend: T,
    /// The carrier's speed there.
    speed: T,
    /// The carrier's own scale at the touch, the lever the curvature is
    /// read over: a conic's diameter there (twice its speed, over which
    /// the sagitta is the residual's whole swing `2A₁` above the touch),
    /// a wall's or a sphere's radius, the touch's distance from a cone's
    /// apex.
    scale: T,
    /// Whether the form is exactly `value + bend·(1 − cos(t − at))` in the
    /// carrier's angle, a first harmonic with no error term (a conic's
    /// height above a plane): its in-band arc is read in closed form
    /// ([`arc`]).
    harmonic: bool,
    /// Whether the carrier's parameter is an angle (a conic's), so no arc
    /// about the root holds more than half a turn either way.
    turn: bool,
    /// Whether the root is the residual's, where the arm's form is not
    /// the residual (a cone's `F`, read through its floor). Read only
    /// once the root is known to reach the span ([`Reaching::confirmed`]):
    /// past it a definite form, whose sign is the residual's, is read
    /// alone.
    confirm: Result<(), PoseRefusal>,
}

/// A [`Graze`] whose reach covers part of the span ([`reaches`]): the
/// only way to its confirmation.
struct Reaching<T: Real>(Graze<T>, (T, T));

/// A [`Reaching`] graze the arm confirmed the residual's: the only thing
/// the curvature is read on ([`curvature`]).
struct Confirmed<T: Real>(Graze<T>, (T, T));

impl<T: Real> Reaching<T> {
    /// The arm's confirmation, read now that the root reaches the span.
    fn confirmed(self) -> Result<Confirmed<T>, PoseRefusal> {
        self.0.confirm?;
        Ok(Confirmed(self.0, self.1))
    }
}

/// The arc about `g.at` holding every parameter whose form is within
/// `width` of zero: `(π/2)·√(2z/bend)`, `z` that width plus the extreme's
/// own reading. A form that falls from its extreme no faster than a first
/// harmonic of that curvature leaves the band no nearer than that
/// (`1 − cos ψ ≥ 2ψ²/π²`), and a quadratic's exactly there. A form that
/// is exactly that first harmonic ([`Graze::harmonic`]) leaves the band at
/// `2·asin(√(z/2·bend))`, read in closed form with no subtraction. Only an
/// angle's arc is held to half a turn ([`Graze::turn`]): a line's runs as
/// far as its quadratic does.
fn arc<T: Real>(g: &Graze<T>, width: T) -> T {
    let z = width + g.form.magnitude();
    if g.harmonic {
        let two = T::from_f64(2.0);
        return two * (z / (two * g.bend.abs())).min(T::one()).sqrt().asin();
    }
    let quadratic =
        T::from_f64(core::f64::consts::FRAC_PI_2) * (T::from_f64(2.0) * z / g.bend.abs()).sqrt();
    if g.turn {
        quadratic.min(T::pi())
    } else {
        quadratic
    }
}

/// **The relative-curvature rung** at a double root `g` the arm read in
/// the zero band: where it is ([`reaches`]), the arm's confirmation
/// ([`Reaching::confirmed`]), then its curvature ([`curvature`]).
///
/// # Errors
///
/// [`PoseRung::Kappa`] in band, from [`reaches`] or [`curvature`]; the
/// arm's own refusal where it could not confirm the root.
/// Every refusal is a window over the reach ([`graze_reach`]).
fn kappa<T: Decide>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    g: Graze<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    let local = |why| Refused {
        why,
        window: local(span, graze_reach(&g, band), band),
    };
    match reaches(span, on, g, band).map_err(local)? {
        Ok(reaching) => reaching
            .confirmed()
            .and_then(|confirmed| curvature(span, confirmed, band))
            .map_err(local),
        Err(apart) => Ok(apart),
    }
}

/// **A refusal's window**, where it meets the span ([`super::on_span`])
/// in one piece: one that meets it in two, across the turn's seam, or
/// that the reading has no piece of, is the whole span's.
fn local<T: Decide>(span: &Span<'_, T>, window: (T, T), band: Band) -> Option<(T, T)> {
    match super::on_span(span, window, band)[..] {
        [piece] => Some(piece),
        _ => None,
    }
}

/// **A graze's reach**: `arc(Kε)` about it. A rung that read `g` has
/// excluded `Lies`, so outside the reach its form, and the residual, is
/// past `Kε`: no meeting lies there.
fn graze_reach<T: Real>(g: &Graze<T>, band: Band) -> (T, T) {
    let r = arc(g, band.escalate_width().at::<T>());
    (g.at - r, g.at + r)
}

/// **A graze rung read in its gap** at the extreme `g`, refusing `why`:
/// `Apart` where the reach definitely misses the span ([`reaches`]),
/// otherwise a window over the reach, clipped to the span.
fn graze_window<T: Decide>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    g: Graze<T>,
    why: PoseRefusal,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    match reaches(span, on, g, band) {
        Ok(Err(apart)) => Ok(apart),
        Ok(Ok(_)) | Err(_) => Err(Refused {
            why,
            window: local(span, graze_reach(&g, band), band),
        }),
    }
}

/// **Where the root is**: its reach `arc(Kε)`, the one arc the touch is
/// read by against the span. Inside the span, at an end or an end's by a
/// run on the surface (the span's end rule, [`Span::place_root`], `on`
/// its certificate; an endless span has no end), it reaches the span.
/// Past it, the reach's overlap with the span, `min(t₁, at + r) −
/// max(t₀, at − r)` metered at the span's least speed
/// (`EdgeFacePose::GrazeReach`): definitely negative, every span point
/// stands past `Kε` and the span is `Apart` (`Err`), the curvature
/// deciding nothing; definitely positive, the touch reaches that part of
/// the span; in the zero band, the overlap is the band's to call and
/// refuses.
///
/// # Errors
///
/// [`PoseRung::Kappa`] in band: the root's place against an end, or the
/// overlap, in the gap or in the zero band, or the place turning on a run
/// read in the gap; its meter where it turns on a run not certified
/// within its budget ([`super::carrier_distance::uncertified`]).
fn reaches<T: Decide>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    g: Graze<T>,
    band: Band,
) -> Result<Result<Reaching<T>, Pose<T>>, PoseRefusal> {
    let in_band = PoseRefusal::in_band(PoseRung::Kappa);
    let reach = graze_reach(&g, band);
    // The end rule, its runs read three ways (`Span::place_root`): a root
    // whose place turns on a run the band neither certifies nor decides
    // off refuses, as one whose chord to an end is in the gap.
    let place = span
        .place_root(g.at, |_, run| on(run), band)
        .map_err(|why| match why {
            RootUnplaced::Band(gap) => in_band(gap.diag()),
            RootUnplaced::Run(gap, _) => {
                super::carrier_distance::uncertified(gap.map(RootGap::diag)).map_or_else(
                    |row| PoseRefusal::Meter {
                        rung: PoseRung::Kappa,
                        row,
                    },
                    &in_band,
                )
            }
        })?;
    if matches!(place, crate::curve_pair::RootPlace::Past) {
        // The reach's overlap with the span, `h + r − |at − m|` where it
        // is partial (`m`, `h` the span's middle and half-length): largest
        // at the copy of the reach nearest the middle, which is where a
        // conic's graze is reported (`Period::near`), so no other turn of
        // it meets the span where this one misses.
        let (t0, t1) = super::ascending(span.params());
        let overlap = t1.min(reach.1) - t0.max(reach.0);
        return match geom_core::k_stats::decide_reported(
            EdgeFacePose::GrazeReach,
            Margin::metered(overlap, span.speed_inf()),
            band,
        ) {
            Ok(read) if read.sign == Sign::Positive => Ok(Ok(Reaching(g, reach))),
            Ok(read) if read.sign == Sign::Zero => Err(zero_band(
                PoseRung::Kappa,
                EdgeFacePose::GrazeReach,
                read,
                band,
            )),
            Ok(_) => Ok(Err(Pose::Apart)),
            Err(diag) => Err(in_band(diag.erased())),
        };
    }
    Ok(Ok(Reaching(g, reach)))
}

/// **`κ = bend/speed²`** levered by the carrier's own scale at the touch
/// (`Graze::scale`), a sagitta (`Margin::sagitta`): how far the carrier
/// departs from the surface's tangent plane over its own scale, the
/// span's length no part of it. Definitely positive is [`Pose::Tangent`],
/// its arc `arc(ε)` and its reach `arc(Kε)`.
///
/// # Errors
///
/// [`PoseRung::Kappa`] in band: in the gap, or in the zero band (a
/// higher-order contact).
fn curvature<T: Decide>(
    span: &Span<'_, T>,
    Confirmed(g, reach): Confirmed<T>,
    band: Band,
) -> Result<Pose<T>, PoseRefusal> {
    let decided = geom_core::k_stats::decide_reported(
        EdgeFacePose::Kappa,
        // Unsourced lever: the carrier's own scale at the touch
        // (`Graze::scale`), each arm's stated where it builds the graze.
        Margin::sagitta(
            g.bend / g.speed.powi(2),
            geom_core::Lever::unsourced(g.scale),
        ),
        band,
    )
    .map_err(|e| PoseRefusal::in_band(PoseRung::Kappa)(e.erased()))?;
    if decided.sign == Sign::Zero {
        return Err(zero_band(
            PoseRung::Kappa,
            EdgeFacePose::Kappa,
            decided,
            band,
        ));
    }
    let half = arc(&g, band.zero_width().at::<T>());
    Ok(Pose::Tangent(Touch {
        at: g.at,
        point: span.carrier().eval(g.at),
        arc: (g.at - half, g.at + half),
        reach,
    }))
}

// ------------------------------------------------------------- spline

/// **A spline span against an analytic face**
/// ([`Door::SplineComposite`]): in a plane where its cover is
/// ([`lies_in_plane`]), and otherwise its method's to read, piece by piece.
fn spline_composite<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Pose<T> {
    let in_plane = match *surface {
        geom::Surface::Plane { frame, .. } => {
            lies_in_plane(span, (frame.origin(), frame.axis()), band)
        }
        _ => None,
    };
    in_plane.map_or(Pose::Isolated(Form(Formed::SplineComposite)), Pose::Lies)
}

geom_core::decisions! {
    /// Whether a spline's span lies in a plane, read off its cover
    /// ([`lies_in_plane`]).
    pub(super) enum SplinePlaneRead {
        /// The question.
        InPlane,
        /// Its one reading: the cover's farthest support stands off the
        /// plane.
        Cover,
    }
}

/// The answer of [`lies_in_plane`]'s question: where the cover stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CoverStands {
    /// Within the band's zero of the plane, all of it.
    InPlane,
    /// Past the band off it, somewhere. It says nothing of the curve.
    Off,
}

impl Answer for CoverStands {
    fn says(self) -> Says {
        Says {
            sign: match self {
                Self::InPlane => Sign::Zero,
                Self::Off => Sign::Positive,
            },
            beside: [None, None],
        }
    }

    /// The margin the cover lies in the plane by.
    fn carries(self) -> bool {
        self == Self::InPlane
    }
}

/// **Whether `span` lies in the plane `(origin, n)`, by its cover**: the
/// margin it was decided by, `None` where the cover does not show it.
///
/// **Why the cover decides it.** Every point of the span is in its cover
/// ([`geom::Curve3::cover_over`]: a spline's net met with its pieces'),
/// so none stands off the plane by more than the cover's farthest support
/// does. The converse does not hold (a net may stand off a plane its curve
/// comes near), so a cover that is not decided within the band's zero
/// claims nothing, and refuses nothing of its own. One decided off the plane
/// is an answer of the cover at every member of a box, so the record holds it
/// as one: a question left without an answer there would be one that every
/// spline across a plane leaves.
fn lies_in_plane<T: Decide>(
    span: &Span<'_, T>,
    (origin, n): (Point3<T>, geom_core::Vec3<T>),
    band: Band,
) -> Option<MarginDiag> {
    let (t0, t1) = span.params();
    let cover = span
        .carrier()
        .cover_over(geom::cover::ParamWindow::new(t0, t1))
        .ok()?;
    let (least, most) = cover.range_along(origin, n);
    let farthest = least.abs().max(most.abs());
    k_stats::ask(
        SplinePlaneRead::InPlane,
        || {
            let read = k_stats::decide_reported(SplinePlaneRead::Cover, Margin::of(farthest), band)
                .map_err(|e| AttemptEnd::Undecided(e.erased()))?;
            Ok::<_, AttemptEnd>(match read.sign {
                Sign::Zero => Answered::with(CoverStands::InPlane, read.margin),
                Sign::Positive | Sign::Negative => Answered::bare(CoverStands::Off),
            })
        },
        |&ending| ending,
    )
    .ok()?
    .value
}

// ------------------------------------------------------------- plane

/// **The plane arm** ([`Door::PlaneCrossing`]).
fn plane<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    let on: OnRun<'_, T> =
        &|run| super::carrier_distance::run_reading(surface, span.carrier(), run, band);
    let geom::Surface::Plane { frame, .. } = *surface else {
        return Err(
            PoseRefusal::Fault("the plane arm was handed a surface that is not a plane").into(),
        );
    };
    let (origin, normal) = (frame.origin(), frame.axis());
    let carrier = span.carrier();
    match (carrier.conic(), carrier) {
        (Some(conic), _) => plane_conic(span, on, &conic, (surface, (origin, normal)), band),
        (None, &geom::Curve3::Line(line)) => {
            Ok(plane_line(span, line, (surface, (origin, normal)), band)?)
        }
        (None, _) => Err(PoseRefusal::Fault(
            "the plane arm was handed a carrier that is not a line or a conic",
        )
        .into()),
    }
}

/// **How a line's run sits against a plane** ([`plane_line`]), as its
/// heights at the run's two ends and its drift over the run decide it.
///
/// `Clear` and `Turned` say one thing on the record, because every reader
/// takes them for one: a [`Pose::Apart`] and a [`Pose::Isolated`] with no
/// root on the span are one answer ([`Pose`]). A box with an end in the
/// band's gap is `Turned` where a member of it is `Clear`. Where the root is
/// on the span or an end is open, [`super::cross()`] says so itself: from
/// `Isolated` it records what it reads of the root and the ends, and from
/// `Apart` it records nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RunOnPlane {
    /// Both ends stand past the band on one side, so all of the run does.
    Clear,
    /// Both ends lie within the band's zero, so all of the run does.
    Along,
    /// Neither, and the run drifts past the band: the line has one root, on
    /// the run or off it.
    Turned,
}

impl Answer for RunOnPlane {
    fn says(self) -> Says {
        Says {
            sign: match self {
                Self::Along => Sign::Zero,
                Self::Clear | Self::Turned => Sign::Positive,
            },
            beside: [None, None],
        }
    }
}

/// **A line against a plane** over the span: one question
/// (`EdgeFacePose::PlaneRun`), whether the run lies along the plane, asked
/// through the reader door ([`RunOnPlane`]). The line's height over the plane
/// ([`crate::within_band::line_height`]) is affine along it, so its two ends'
/// heights bound it all along the run, and they are read first: a run clear
/// of the plane, or within the band of it, is answered whichever way it
/// drifts. The drift `|d·n̂|·run` ([`axis_drift`]) is asked only of a run that
/// its ends do not settle, and past the band the line has its one root.
///
/// Each end is read as [`super::cross()`] reads it
/// ([`super::carrier_distance::end_reading`]): the same height, under the
/// same name. A run along the plane is read again by the within-band reader
/// ([`on_surface`]), the one reader of `Lies`, whose heights are certified at
/// a scalar whose own are rounded.
///
/// # Errors
///
/// [`PoseRung::AxisParallel`] in band, where neither settles it.
fn plane_line<T: ScalarLanes>(
    span: &Span<'_, T>,
    line: geom::Line<T>,
    (surface, (origin, normal)): (&geom::Surface<T>, (Point3<T>, geom_core::Vec3<T>)),
    band: Band,
) -> Result<Pose<T>, PoseRefusal> {
    use super::carrier_distance::EndRunRead;
    use geom_core::k_stats::{Ended, Unanswered, read_in_turn_with};
    let (t0, t1) = span.params();
    let lead = line.dir.get().dot(normal);
    let from_plane = [line.origin - origin, line.dir.get(), normal];
    let height = |t: T| crate::within_band::line_height(from_plane, t);
    // The same height, with the way that meets the normal once as the
    // expression kept: what is built at the root is read against this plane
    // again, and over a box it is decided there more often than from the
    // other way.
    let height_kept_whole = |t: T| {
        let [start, along, normal] = from_plane;
        T::meet_readings((start + along * t).dot(normal), || height(t))
    };
    let ends = || {
        let side =
            |t: T| decide(EndRunRead::At, Margin::of(height(t)), band).map_err(Escalation::erased);
        Ok(match (side(t0)?, side(t1)?) {
            (Sign::Positive, Sign::Positive) | (Sign::Negative, Sign::Negative) => {
                Some(RunOnPlane::Clear)
            }
            (Sign::Zero, Sign::Zero) => Some(RunOnPlane::Along),
            _ => None,
        })
    };
    let drift = || {
        let run = (t1 - t0).abs();
        let drift = Margin::metered(run, geom_core::InfSpeed::new(lead.abs()));
        axis_drift(drift, band).map(|parallel| (!parallel).then_some(RunOnPlane::Turned))
    };
    let attempts: [&dyn Fn() -> Result<Option<RunOnPlane>, Indeterminate>; 2] = [&ends, &drift];
    let read = read_in_turn_with(EdgeFacePose::PlaneRun, attempts, |attempt, _| {
        let ending = match attempt() {
            Ok(Some(answer)) => return Ok(Ok(Answered::<_, ()>::bare(answer))),
            Ok(None) => AttemptEnd::Unread,
            Err(open) => open.into(),
        };
        Ok::<_, core::convert::Infallible>(Err(Ended { ending, report: () }))
    });
    match read {
        Ok(Ok(Answered { answer, .. })) => match answer {
            RunOnPlane::Clear => Ok(Pose::Apart),
            RunOnPlane::Along => on_surface(span, surface, band),
            RunOnPlane::Turned => {
                let mid = geom::mid_param(t0, t1);
                Ok(Pose::Isolated(Form(Formed::PlaneLine {
                    root: mid - height_kept_whole(mid) / lead,
                })))
            }
        },
        Ok(Err(Unanswered::Escalated { escalation, .. })) => {
            Err(PoseRefusal::in_band(PoseRung::AxisParallel)(escalation))
        }
        // At a `K` of two or more, one end past the band and the other in its
        // zero differ by more than the zero, which a drift in it denies. A
        // band of a smaller `K` comes here with nothing wrong.
        Ok(Err(Unanswered::Unrecorded { .. })) => Err(PoseRefusal::Fault(
            "a line's ends read apart against a plane by more than it drifts between them",
        )),
        Err(never) => match never {},
    }
}

/// **The least and the greatest height of a conic's run over the plane
/// `(origin, normal)`**: at its ends, and at the whole conic's extremes
/// ([`conic_extremes`]) where the run holds them. The arm's own height read over the
/// run, and no region's bound: a cover adds the run's range to where it is read
/// from, two numbers of the conic's size.
fn run_heights<T: Decide>(
    conic: &dyn geom::Conic<T>,
    (t0, t1): (T, T),
    plane: (Point3<T>, geom_core::Vec3<T>),
) -> (T, T) {
    let height = conic.height_along(plane.0, plane.1);
    let run = geom::curves::boxes::ArcWindow::new(t0, t1);
    height.extent_from(&run, conic_extremes(conic, &height, plane))
}

/// **A conic's least and greatest height over the plane `(origin, normal)`**, the
/// whole conic's, `height` its height there. The one nearer the plane is read by the
/// belly `R − |d₀|` ([`geom::Conic::belly_along`]), to its own digits and not as the
/// difference of two terms of the conic's size; the far one is the sum, which
/// cancels nothing.
fn conic_extremes<T: Decide>(
    conic: &dyn geom::Conic<T>,
    height: &geom::ConicPoly<T>,
    (origin, normal): (Point3<T>, geom_core::Vec3<T>),
) -> (T, T) {
    crate::curve_pair::pose::nearer_by_belly(height.extremes(), conic.belly_along(origin, normal))
}

/// **A conic against a plane**: its height above the plane,
/// `d₀ + R cos(θ − φ)` ([`geom::ConicPoly`], read from the point the conic
/// stores), on its rungs: the belly (`R − |d₀|`, read to its own digits
/// by [`geom::Conic::belly_along`]: negative, apart), the parallel gate
/// (`R` in the zero band: the height's own extremes decide on the
/// plane, for the reader, or apart, [`plane_conic_offset_as`]), then the
/// belly's two roots ([`geom::ConicPoly::roots`],
/// posed per placement) or its graze, whose side its far extreme decides
/// and whose curvature [`kappa`] reads. A belly in its gap is a window
/// over the graze's reach ([`graze_window`]).
pub(super) fn plane_conic<T: ScalarLanes>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    conic: &dyn geom::Conic<T>,
    (surface, (origin, normal)): (&geom::Surface<T>, (Point3<T>, geom_core::Vec3<T>)),
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    let (t0, t1) = span.params();
    let near = geom::mid_param(t0, t1);
    let height = conic.height_along(origin, normal);
    let r = height.swing();
    let (lo, hi) = conic_extremes(conic, &height, (origin, normal));
    // The belly as the nearer extreme read it (at an enclosure, its meet
    // with the height's own reach).
    let depth = hi.min(T::zero() - lo);
    // The miss first: a conic wholly on one side never meets the plane,
    // whatever its tilt reads.
    let belly = decide(EdgeFacePose::BellyGraze, Margin::of(depth), band);
    if let Ok(Sign::Negative) = belly {
        return Ok(Pose::Apart);
    }
    if let Some(offset) = plane_conic_offset_as(
        EdgeFacePose::PlaneParallel,
        EdgeFacePose::PlaneOffset,
        conic,
        (origin, normal),
        band,
    )? {
        return Ok(offset.pose(PoseRung::PlaneParallel, span, surface, band)?);
    }
    let turn = geom_core::period::Period::angle();
    // The graze's one root is the extremum nearest the plane: the crest
    // where it is nearer than the trough (the conic below the plane), the
    // trough where farther. Its side is the sign of the far extreme, the
    // trough's `lo` below the plane or the crest's `hi` above it, a
    // reading of the height at its own magnitude (about the diameter's
    // reach, `2R`). At a point scalar it is at least `R` past the plane,
    // which the parallel gate decided past the band, so it never refuses
    // there; at an enclosure it is the constant's enclosure plus the
    // swing's, and the constant's width (about `u` of the plane's offset
    // from the stored point, `1e-10` m at a megametre) is not bounded by
    // `R`'s margin, so the refusal stays.
    let extreme = || -> Result<T, PoseRefusal> {
        let crest = height.crest();
        let at = match decide_nonzero(
            EdgeFacePose::GrazeSide,
            Margin::of((hi.abs() - lo.abs()).select_le_zero(lo, hi)),
            band,
        )
        .map_err(|e| PoseRefusal::in_band(PoseRung::BellyGraze)(e.erased()))?
        {
            NonzeroSign::Negative => crest,
            NonzeroSign::Positive => crest + T::pi(),
        };
        Ok(turn.near(at, near))
    };
    let graze = |at: T| Graze {
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        at,
        form: Rounded::exact(depth),
        bend: r,
        speed: conic.speed_at(at),
        // The conic's diameter at the touch.
        scale: T::from_f64(2.0) * conic.speed_at(at),
        harmonic: true,
        turn: true,
        confirm: Ok(()),
    };
    match belly {
        Ok(Sign::Negative) => Ok(Pose::Apart),
        Ok(Sign::Positive) => {
            // Posed from the extremes as read, the nearer through the
            // belly, so a shallow crossing of a far-centred conic reads its
            // half-chord to the belly's digits ([`geom::ConicPoly::roots_from`]).
            let [falling, rising] = height.roots_from(T::zero(), (lo, hi));
            Ok(Pose::Isolated(Form(Formed::PlaneConic {
                roots: [turn.near(falling, near), turn.near(rising, near)],
            })))
        }
        Ok(Sign::Zero) => kappa(span, on, graze(extreme()?), band),
        Err(diag) => graze_window(
            span,
            on,
            graze(extreme()?),
            PoseRefusal::in_band(PoseRung::BellyGraze)(diag.erased()),
            band,
        ),
    }
}

/// **A conic's offset from a plane it is parallel to**, decided as
/// `parallel`, then as `offset`: its height's swing `R` in the zero band,
/// and its height's own extremes ([`crate::curve_pair::pose::own_extremes`])
/// read as one value ([`Constant`]); `None` where `R` is definitely past
/// the band, the conic's plane tilted to the plane's. One function for the
/// pose's plane arm ([`plane_conic`], as `EdgeFacePose::PlaneParallel`
/// and `EdgeFacePose::PlaneOffset`) and the within-band reader's first
/// stage ([`crate::within_band`], under its own names).
///
/// # Errors
///
/// [`PoseRung::PlaneParallel`] in band.
pub(crate) fn plane_conic_offset_as<N: geom_core::decision::Names, T: Decide>(
    parallel: N,
    offset: N,
    conic: &dyn geom::Conic<T>,
    (origin, normal): (Point3<T>, geom_core::Vec3<T>),
    band: Band,
) -> Result<Option<Constant>, PoseRefusal> {
    let height = conic.height_along(origin, normal);
    let swing = geom_core::k_stats::decide_reported(parallel, Margin::of(height.swing()), band)
        .map_err(N::erase)
        .map_err(PoseRefusal::in_band(PoseRung::PlaneParallel))?;
    match swing.sign {
        Sign::Zero => Ok(Some(
            match extremes_residual_as(
                offset,
                PoseRung::PlaneParallel,
                crate::curve_pair::pose::own_extremes(&height, T::zero()),
                band,
            )? {
                Constant::Lies(ends) => Constant::Lies(ends.worst(swing.margin)),
                other => other,
            },
        )),
        Sign::Positive | Sign::Negative => Ok(None),
    }
}

// ------------------------------------------------------------ spiric

/// **The spiric × plane arm** ([`Door::SpiricPlane`]). The span's
/// convention first (`curve_face_pose_spiric_*`, read at no swing: the
/// spiric's own data): outside its two-oval regime, or in its band, the
/// arm refuses on [`PoseRung::SpiricRegime`] with the regime's margin, as
/// for a span spelled past the mint. Then whether the two planes are parallel, by
/// their tilt `|û × n̂|` levered by the radius of the span's cover ball
/// (`EdgeFacePose::PlaneParallel`): parallel, the spiric's plane's
/// height off the plane at that ball's centre, to within that levered
/// tilt, reads it on the plane, for the reader, or `Apart`
/// (`EdgeFacePose::PlaneOffset`); a tilt in its gap escalates, whether the
/// section stands clear whatever the tilt being asked ahead of it
/// ([`off_the_plane`]). Past the band, the planes meet in a line, and the
/// span meets the plane where that line meets the oval: `Lies` is
/// excluded, and the line is the method's ([`super::spiric_plane`]).
fn spiric_plane<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, PoseRefusal> {
    let (
        &geom::Curve3::Spiric {
            frame: spiric_frame,
            offset,
            ..
        },
        &geom::Surface::Plane {
            frame: plane_frame, ..
        },
    ) = (span.carrier(), surface)
    else {
        return Err(PoseRefusal::Fault(
            "the spiric × plane arm was handed a pair that is not a spiric and a plane",
        ));
    };
    let ring = span
        .carrier()
        .spiric_torus()
        .ok_or(PoseRefusal::Fault("a spiric carrier that names no torus"))?;
    match spiric_convention((ring, offset), band)
        .map_err(|why| PoseRefusal::in_band(PoseRung::SpiricRegime)(why.erased()))?
    {
        geom::SpiricRegime::TwoOvals => {}
        regime @ (geom::SpiricRegime::ThroughAxis | geom::SpiricRegime::PastInnerEquator) => {
            // Data a span spelled past the mint can carry, so a refusal,
            // not a fault: the regime's margin read as its rejection.
            let in_band = PoseRefusal::in_band(PoseRung::SpiricRegime);
            let (name, margin) = match regime {
                geom::SpiricRegime::ThroughAxis => {
                    (geom::SpiricSite::CurveFaceOffAxis, Margin::of(offset.abs()))
                }
                _ => (
                    geom::SpiricSite::CurveFaceTwoOvals,
                    Margin::of((ring.major_radius() - ring.minor_radius()) - offset.abs()),
                ),
            };
            let read = geom_core::k_stats::decide_reported(name, margin, band)
                .map_err(|e| in_band(e.erased()))?;
            return Err(PoseRefusal::InBand {
                rung: PoseRung::SpiricRegime,
                diag: PoseMargin::of(
                    geom_core::k_stats::gate_rejection(
                        name,
                        read,
                        band,
                        geom_core::SizedPass::Positive,
                    )
                    .erased(),
                ),
            });
        }
    }
    let (center, u) = (spiric_frame.origin(), spiric_frame.u_ref());
    let (origin, n) = (plane_frame.origin(), plane_frame.axis());
    let foot = center + u * offset;
    let Some((height, levered)) = height_and_tilt(span, (foot, u), (origin, n)) else {
        return Err(PoseRefusal::Fault(
            "a spiric span in its convention with no cover",
        ));
    };
    let tilt = decide(EdgeFacePose::PlaneParallel, Margin::of(levered), band)
        .map_err(Escalation::erased)
        .map_err(PoseRefusal::in_band(PoseRung::PlaneParallel))?;
    if tilt == Sign::Zero {
        return constant_residual_as(
            EdgeFacePose::PlaneOffset,
            PoseRung::PlaneParallel,
            (height, levered),
            band,
        )?
        .pose(PoseRung::PlaneParallel, span, surface, band);
    }
    // The line `P ∩ Q`, read in `P`'s own frame (`m = â × û`, `â`): a
    // point `foot + m·x + â·z` of `P` is on `Q` where `α·x + β·z + γ = 0`,
    // `α = m·n̂`, `β = â·n̂`, `γ` the foot's height off `Q`. Its point
    // nearest the foot is `foot − across·γ/s`, `s = √(α² + β²)` the
    // planes' tilt and `across = (α·m + β·â)/s`, and it runs along
    // `(α·â − β·m)/s`. Built from `P`'s own data, it lies in `P` to a
    // rounding of the foot's scale at any tilt. A change `δ` in `α`, `β`
    // or `γ` moves it, at a point of `P` a distance `d` from the foot, by
    // `(|δγ| + d·|δ(α, β)|)/s` to first order: the two planes' own
    // conditioning, `1/s`, and no worse, where the closest-point form
    // `((o − h·k)·û + (h − o·k)·n̂)/(1 − k²)`, `k = û·n̂`, cancels to
    // `1/s²` in both `1 − k²` and its numerators. A meeting's height off
    // `Q` is read along the oval to a rounding of its scale, and its place
    // to that over the crossing's slope.
    let axis = spiric_frame.axis();
    let m = axis.cross(u);
    let (alpha, beta) = (m.dot(n), axis.dot(n));
    let s = (alpha.powi(2) + beta.powi(2)).sqrt();
    let gamma = (foot - origin).dot(n);
    let across = (m * alpha + axis * beta) / s;
    let along = (axis * alpha - m * beta) / s;
    let to_line = gamma / s;
    Ok(Pose::Isolated(Form(Formed::SpiricPlane {
        line: geom::Line {
            origin: foot - across * to_line,
            // `(a·α − m·β)/s` over the orthonormal `a`, `m` with
            // `s = √(α² + β²)`: unit by its construction.
            dir: geom_core::UnitVec3::along(along),
        },
        across,
        sine: s,
    })))
}

/// Whether a spiric of `(ring, offset)` is in the span's convention.
fn spiric_convention<T: Decide>(
    (ring, offset): (geom::RingTorus<T>, T),
    band: Band,
) -> Result<geom::SpiricRegime, Escalation<geom::SpiricSite>> {
    let sites = geom::SpiricReader::CurveFace.sites();
    geom::spiric_regime(ring, offset, T::zero(), sites, band)
}

/// **A planar span's height off a plane `(origin, n)`, and the most it parts
/// from it over the span**: the planes' tilt levered over the radius the
/// height holds to ([`span_in_plane`]). `None` where the span has no cover.
fn height_and_tilt<T: Decide>(
    span: &Span<'_, T>,
    (through, u): (Point3<T>, geom_core::Vec3<T>),
    (origin, n): (Point3<T>, geom_core::Vec3<T>),
) -> Option<(T, T)> {
    let (height, arm) = span_in_plane(span, (through, u), (origin, n))?;
    Some((height, u.cross(n).norm() * arm))
}

/// **A planar span's height off a plane `(origin, n)`, and the radius it
/// holds to**: the span's cover ball, its centre read onto the span's own
/// plane `(through, u)`. Every point of the span lies in that plane within
/// the ball's radius of the centre's foot there, so its height off the
/// other plane is the foot's to within that radius times the planes' tilt.
/// `None` where the span has no cover.
fn span_in_plane<T: Decide>(
    span: &Span<'_, T>,
    (through, u): (Point3<T>, geom_core::Vec3<T>),
    (origin, n): (Point3<T>, geom_core::Vec3<T>),
) -> Option<(T, T)> {
    let (t0, t1) = span.params();
    let cover = span
        .carrier()
        .cover_over(geom::cover::ParamWindow::new(t0, t1))
        .ok()?;
    let (ball, radius) = cover.ball();
    let at = ball - u * (ball - through).dot(u);
    Some(((at - origin).dot(n), radius))
}

// -------------------------------------------------------------- line

/// **The line arm** ([`Door::LineRoots`]).
fn line<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    let on: OnRun<'_, T> =
        &|run| super::carrier_distance::run_reading(surface, span.carrier(), run, band);
    let &geom::Curve3::Line(line) = span.carrier() else {
        return Err(
            PoseRefusal::Fault("the line arm was handed a carrier that is not a line").into(),
        );
    };
    match *surface {
        geom::Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            line_wall(
                span,
                on,
                line,
                (geom::Line { origin, dir: axis }, radius.get()),
                surface,
                band,
            )
        }
        geom::Surface::EllipticCylinder { frame, section } => {
            line_elliptic_read(line, (&frame, section), span.params(), span.params(), band)
                .map_err(PoseRefusal::in_band(PoseRung::AxisParallel))?
                .pose(span, on, surface, band)
        }
        geom::Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            line_sphere(span, on, line, (center, radius.get()), surface, band)
        }
        geom::Surface::Spheroid { frame, radii } => {
            line_spheroid_read(line, (frame, radii), band).pose(span, on, surface, band)
        }
        geom::Surface::Cone(cone) => {
            let slope = cone.slope();
            let (apex, axis) = (cone.apex(), cone.axis_unit());
            line_cone(
                span,
                on,
                line,
                (
                    geom::Line {
                        origin: apex,
                        dir: axis,
                    },
                    slope,
                ),
                surface,
                band,
            )
        }
        // A line never lies on a torus: no ruling of a ring torus is a
        // line.
        geom::Surface::Torus { .. } => Ok(Pose::Isolated(Form(Formed::LineTorus))),
        _ => Err(PoseRefusal::Fault(
            "the line arm was handed a surface that is not a wall, a sphere, a cone or a torus",
        )
        .into()),
    }
}

/// **What the wall's and the sphere's rungs read of a line** ([`line_wall`],
/// [`line_sphere`]), before a graze's curvature: the span-free half the
/// ray lane's wrappers read too.
#[derive(Clone, Copy, Debug)]
pub(super) enum LineQuadric<T: Real> {
    /// The axis-parallel rung's drift in the zero band: the residual at
    /// the run's middle, to within the half drift everywhere on it.
    Parallel {
        /// The residual at the run's middle.
        at_mid: T,
        /// Half the drift.
        half_drift: T,
    },
    /// A definitely negative discriminant.
    Apart,
    /// Two roots, ascending.
    Two([T; 2]),
    /// A discriminant in its gap: the graze it would be, a crossing or a
    /// miss the band cannot call.
    Undecided {
        /// The discriminant's diagnostics.
        diag: Indeterminate,
        /// The vertex, as [`LineQuadric::Graze`] reads it.
        at: T,
        /// The residual there.
        value: T,
        /// `|F″|` in the line's parameter.
        bend: T,
        /// As [`LineQuadric::Graze`] states it.
        scale: T,
    },
    /// A discriminant in the zero band: the vertex, the residual there,
    /// and the residual's second derivative in the line's parameter.
    Graze {
        /// The vertex's parameter.
        at: T,
        /// The residual there.
        value: T,
        /// `|F″|` in the line's parameter.
        bend: T,
        /// The surface's own scale at the touch: the wall's or the sphere's
        /// radius, half the spheroid's width along the line.
        scale: T,
        /// Whether the vertex is on the surface, where the discriminant's
        /// zero does not show it ([`line_spheroid_read`]).
        confirm: Result<(), PoseRefusal>,
    },
}

impl<T: Decide> LineQuadric<T> {
    /// The pose, a graze's curvature read on `span`, a discriminant in its
    /// gap a window over the graze's reach ([`graze_window`]).
    fn pose(
        self,
        span: &Span<'_, T>,
        on: OnRun<'_, T>,
        surface: &geom::Surface<T>,
        band: Band,
    ) -> Result<Pose<T>, Refused<T>>
    where
        T: ScalarLanes,
    {
        let graze = |at, value, bend, scale, confirm| Graze {
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            at,
            form: Rounded::exact(value),
            bend,
            speed: span.speed_sup().get(),
            scale,
            harmonic: false,
            turn: false,
            confirm,
        };
        match self {
            Self::Parallel { at_mid, half_drift } => Ok(axis_offset(at_mid, half_drift, band)?
                .pose(PoseRung::AxisParallel, span, surface, band)?),
            Self::Apart => Ok(Pose::Apart),
            Self::Two(roots) => Ok(Pose::Isolated(Form(Formed::LineQuadratic { roots }))),
            Self::Graze {
                at,
                value,
                bend,
                scale,
                confirm,
            } => kappa(span, on, graze(at, value, bend, scale, confirm), band),
            Self::Undecided {
                diag,
                at,
                value,
                bend,
                scale,
            } => graze_window(
                span,
                on,
                graze(at, value, bend, scale, Ok(())),
                PoseRefusal::in_band(PoseRung::Discriminant)(diag),
                band,
            ),
        }
    }
}

/// **A line against a cylinder wall**: the axis-parallel rung
/// ([`axis_drift`], the line's drift off its distance from the axis
/// over the span, `|d⊥|·(t₁ − t₀)`, about that distance less the radius
/// at the span's middle), then the discriminant ([`discriminant`]).
fn line_wall<T: ScalarLanes>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    line: geom::Line<T>,
    wall: (geom::Line<T>, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    line_wall_read(line, wall, span.params(), span.params(), band)
        .map_err(PoseRefusal::in_band(PoseRung::AxisParallel))?
        .pose(span, on, surface, band)
}

/// [`line_wall`]'s span-free half, over the line's run `(t0, t1)`, its quadratic
/// read about the line's closest approach to the axis held to `clamp`.
/// Whether the run stands clear whatever it drifts is asked ahead of it
/// ([`off_the_wall`]).
///
/// # Errors
///
/// The axis-parallel rung's diagnostics in band
/// ([`PoseRung::AxisParallel`]).
pub(super) fn line_wall_read<T: Decide>(
    line: geom::Line<T>,
    (wall, radius): (geom::Line<T>, T),
    (t0, t1): (T, T),
    clamp: (T, T),
    band: Band,
) -> Result<LineQuadric<T>, Indeterminate> {
    let d = line.dir;
    let dp = d.get() - wall.dir.get() * d.get().dot(wall.dir.get());
    let offset = WallOffset::of(line, (wall, radius), (t0, t1));
    line_ruled_read(&offset, band, || {
        let centred = super::line_quadric::wall_quadratic(line, (wall, radius), clamp);
        round_discriminant(&centred, (dp.norm_squared(), radius), band)
    })
}

/// **The axis-parallel rung on a ruled wall**, then the `disc`riminant.
///
/// # Errors
///
/// As [`line_wall_read`].
fn line_ruled_read<T: Decide>(
    offset: &WallOffset<T>,
    band: Band,
    disc: impl FnOnce() -> LineQuadric<T>,
) -> Result<LineQuadric<T>, Indeterminate> {
    let drift = Margin::metered(offset.run, geom_core::InfSpeed::new(offset.speed));
    if axis_drift(drift, band)? {
        return Ok(LineQuadric::Parallel {
            at_mid: offset.at_mid,
            half_drift: offset.half_drift(),
        });
    }
    Ok(disc())
}

/// **[`line_wall_read`] on an elliptic cylinder's wall**, its quadratic
/// read about the line's deepest point held to `clamp`.
///
/// Every line across the axis has two parallel tangents of the section,
/// `h` from the axis, `h` the section's support along the line's normal
/// ([`super::line_quadric::elliptic_quadratic`]). The wall pulled back to
/// the circular cylinder of radius `h` keeps the line's roots and, along
/// that normal, its distances: `h` less the line's distance from the axis
/// is the depth the line reaches inside its tangent. So the circular
/// wall's margins read here in metres with `h` for the radius.
///
/// The mid-run distance of the axis-parallel rung is a floor on the
/// distance and that distance to first order beside the wall
/// ([`WallOffset::of_elliptic`]), so a line read apart is, and one read on
/// the wall goes to the within-band reader.
///
/// # Errors
///
/// As [`line_wall_read`].
pub(super) fn line_elliptic_read<T: Decide>(
    line: geom::Line<T>,
    (frame, section): (&geom::Frame<T>, geom::SectionAxes<T>),
    run: (T, T),
    clamp: (T, T),
    band: Band,
) -> Result<LineQuadric<T>, Indeterminate> {
    let offset = WallOffset::of_elliptic(line, (frame, section), run);
    line_ruled_read(&offset, band, || {
        let (centred, support) =
            super::line_quadric::elliptic_quadratic(line, (frame, section), clamp);
        round_discriminant(&centred, (centred.coeffs[0], support), band)
    })
}

/// **A line against a sphere**: the discriminant alone ([`discriminant`]):
/// a line never lies on a sphere.
fn line_sphere<T: ScalarLanes>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    line: geom::Line<T>,
    sphere: (Point3<T>, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    let (center, radius) = sphere;
    line_sphere_read((line.origin - center, line.dir.get()), radius, band)
        .pose(span, on, surface, band)
}

/// [`line_sphere`]'s span-free half, the line stated from the sphere's
/// centre ([`super::line_quadric::sphere_quadratic`]).
pub(super) fn line_sphere_read<T: Decide>(
    line: (Vec3<T>, Vec3<T>),
    radius: T,
    band: Band,
) -> LineQuadric<T> {
    let centred = super::line_quadric::sphere_quadratic(line, radius);
    round_discriminant(&centred, (line.1.norm_squared(), radius), band)
}

/// **A line against a spheroid**, read on the sphere that
/// [`geom::ToSphere`] maps it onto: the image is a line in the same
/// parameter, so its two roots are the line's own. The depth is not the
/// image's, which may be as little as the lesser radius over the greater of
/// the body's own.
///
/// The depth decided (`EdgeFacePose::Disc`) is the line's below the tangent
/// plane `P` of the spheroid on the ray from the centre to its vertex, the
/// point whose image is nearest the centre. With `M` the map and `w` the
/// vertex from the centre, `P` is square to `M·Mw` and the line runs along
/// it, so the image's depth over `|M·Mw|/|Mw|` is its depth below `P`. Read
/// here over `|M·Mw|/r`, `r` the sphere's radius, and over no less than the
/// lesser radius over the greater, it has the depth's sign and is
///
/// - of a line outside, no more than its distance from the spheroid, which
///   lies on the far side of `P`: a miss is certified;
/// - of a line inside and no deeper than the lesser radius over the
///   greater can read, no less than the depth of any of its points, since
///   past `P` is outside: a zero is certified. A line through the depths
///   may read shallower than it is, and is no zero either way;
/// - equal to both at first order.
///
/// What it does not show is how far off a line outside is at most, which a
/// touch needs: that is the vertex's distance, read from above
/// ([`geom::cover::to_spheroid`], `EdgeFacePose::SpheroidGraze`).
pub(super) fn line_spheroid_read<T: Decide>(
    line: geom::Line<T>,
    (frame, radii): (geom::Frame<T>, geom::SpheroidRadii<T>),
    band: Band,
) -> LineQuadric<T> {
    let onto = geom::ToSphere::of(frame, radii);
    let (w0, d) = onto.line(line);
    let centred = super::line_quadric::sphere_quadratic((w0, d), onto.radius());
    let [a, b, _] = centred.coeffs;
    let vertex = centred.shift - b / a;
    // The radius that makes the image's depth the spheroid's.
    let radius = onto.radius() * onto.depth_factor((w0, d), vertex);
    // Half the spheroid's chord through its centre along the line.
    let scale = onto.radius() * line.dir.get().norm() / a.sqrt();
    let on = |at, depth| {
        let above = geom::cover::to_spheroid(frame, radii, line.at(at));
        match decide(EdgeFacePose::SpheroidGraze, Margin::of(above), band) {
            Ok(Sign::Zero) => Ok(()),
            Ok(Sign::Positive | Sign::Negative) => Err(zero_band(
                PoseRung::Discriminant,
                EdgeFacePose::Disc,
                depth,
                band,
            )),
            Err(diag) => Err(PoseRefusal::in_band(PoseRung::Discriminant)(diag.erased())),
        }
    };
    discriminant(&centred, (a, radius, scale), on, band)
}

/// [`discriminant`] of a surface whose curvature across the line is its
/// radius's, where the discriminant's zero shows the vertex on it.
fn round_discriminant<T: Decide>(
    centred: &super::line_quadric::Centred<T>,
    (a2, radius): (T, T),
    band: Band,
) -> LineQuadric<T> {
    discriminant(centred, (a2, radius, radius), |_, _| Ok(()), band)
}

/// **The wall's and the sphere's discriminant** (`EdgeFacePose::Disc`):
/// `disc/a` over `2r`, the depth the line reaches inside the circle
/// across the axis or the sphere, a length. Positive: two roots; Zero: a
/// graze at the vertex, its residual `(|w⊥|² − r²)/2r` exactly quadratic
/// along the line with second derivative `a/r`, `scale` the lever its
/// curvature is read over and `confirm` whether the vertex is on the
/// surface; Negative: apart; in the gap, that graze undecided. A
/// spheroid's is its image sphere's, over a radius that makes the depth its
/// own ([`line_spheroid_read`]).
fn discriminant<T: Decide>(
    centred: &super::line_quadric::Centred<T>,
    (a2, radius, scale): (T, T, T),
    confirm: impl FnOnce(T, geom_core::Decided) -> Result<(), PoseRefusal>,
    band: Band,
) -> LineQuadric<T> {
    let two_r = T::from_f64(2.0) * radius;
    let disc = centred.disc();
    let [a, b, c] = centred.coeffs;
    let (at, value, bend) = (
        (T::zero() - b) / a + centred.shift,
        (c - b.powi(2) / a) / two_r,
        a / radius,
    );
    let depth = k_stats::decide_reported(
        EdgeFacePose::Disc,
        Margin::over_lever(disc / a2, two_r),
        band,
    );
    match depth.map(|read| (read.sign, read)) {
        Ok((Sign::Positive, _)) => LineQuadric::Two(centred.roots(disc)),
        Ok((Sign::Negative, _)) => LineQuadric::Apart,
        Ok((Sign::Zero, read)) => LineQuadric::Graze {
            at,
            value,
            bend,
            scale,
            confirm: confirm(at, read),
        },
        Err(diag) => LineQuadric::Undecided {
            diag: diag.erased(),
            at,
            value,
            bend,
            scale,
        },
    }
}

/// **What the cone's rungs read of a line's run** ([`line_cone_read`]),
/// before a graze's curvature: the span-free half the ray lane's
/// wrapper reads too.
#[derive(Clone, Copy, Debug)]
pub(super) enum ConeRead<T: Real> {
    /// The run lies on the cone: the within-band reader read it within
    /// the band, at this margin, whether the rungs read a generator first
    /// or not.
    Lies(MarginDiag),
    /// Off the apex, one way across the cone over the whole run: the
    /// quadratic is monotone there, with one root on the run at most, the
    /// one nearer the point the quadratic is read from, and which way it goes.
    /// The line may be parallel to a generator, or not told from one that is.
    OneWay(super::line_quadric::Across<T>),
    /// Off the apex, parallel to a generator, and shown neither to go one way
    /// nor to stand clear: the method's own degenerate form.
    Parallel,
    /// Through the apex at `at`, the line's roots within `reach` of it
    /// along the line's parameter.
    Through {
        /// The apex's parameter: the end it is decided at, else the
        /// line's foot from it.
        at: T,
        /// The roots' spread about it, in the line's parameter.
        reach: T,
    },
    /// The run may reach the apex, a reading of the apex or of the roots'
    /// spread in band, `Lies` excluded: its roots lie within `reach` of
    /// `at` along the line's parameter, the quadratic's own two
    /// ([`super::line_quadric`]'s `apex_root_spread`), and `why` is the
    /// rung that read in band.
    ApexUndecided {
        /// The point the spread is read about: the end the apex is decided
        /// at, else the line's foot from it.
        at: T,
        /// The roots' spread about it.
        reach: T,
        /// The rung in band.
        why: PoseRefusal,
    },
    /// Off the cone: clear of it by a bound, or a definitely negative depth.
    Apart,
    /// A definitely positive depth: two roots, the method's.
    Two {
        /// The quadratic's discriminant, which the depth was decided on.
        disc: T,
    },
    /// A depth in the zero band: the run's line touches the cone at its
    /// vertex. Where the run holds the vertex each length is the residual's.
    Graze {
        /// The vertex's parameter.
        at: T,
        /// How deep it stands in the cone.
        value: T,
        /// The residual's second derivative there in the line's parameter,
        /// in magnitude.
        bend: T,
        /// The vertex's distance from the apex.
        scale: T,
    },
}

/// **A line against a cone**: its quadratic read beside the run
/// (`super::line_quadric`'s `line_cone_quadratic`), on its rungs, each a length:
///
/// - **the apex** (`EdgeFacePose::ConeApex`), the run's distance from
///   it: not definitely positive, the run reaches the apex, at the end
///   the apex is decided at, else at its foot. With the lead in the zero
///   band and the run's whole reach through the cone's floor
///   (`EdgeFacePose::ConeOnSurface`) in it too, the rungs read the line
///   on the cone; otherwise, `Lies` excluded by the reader `lies`, it
///   passes through the apex, its roots
///   within the spread (`EdgeFacePose::ConeApexSpread`, which must be
///   in the zero band: past it, a meter that refused);
/// - **across it** off the apex (`EdgeFacePose::ConeAcross`): the run meets the
///   cone only by crossing it. Shown by `super::line_quadric`'s `one_way`, the
///   least slope that the residual has at a root on the run, over the run, less
///   what the slope changes by: the run then crosses once at most, whichever way
///   the lead's sign falls, so a line parallel to a generator that crosses the
///   cone is read like any other. Not shown, the lead and the depth read the run.
///   Two roots, or a miss, are the same answer, and the record says it once: over
///   a box some members may be shown it and others not. Anything else the rungs
///   find leaves the test open ahead of what they leave;
/// - **the lead** off the apex, `A/|d|²` levered by the run's reach
///   from the apex's foot: Zero, a
///   generator's segment off the apex lies on the cone (its reach through
///   the floor in the zero band), and otherwise, `Lies` excluded by
///   `lies`, the line runs parallel to a generator, the method's
///   degenerate form;
/// - **the depth** (`EdgeFacePose::ConeDepth`), `disc/(|A|·f)`, `f` the
///   quadratic's factor over the residual at the run's nearest point to the
///   line's vertex: how deep the vertex stands in the cone, a distance where
///   the run holds it. Positive, two roots; negative, apart; Zero, a graze at
///   the vertex.
///
/// `lies` is the within-band reader on the run, its margin within the
/// band ([`within`]).
///
/// # Errors
///
/// [`PoseRung::Apex`], [`PoseRung::ApexSpread`], [`PoseRung::ConeLead`]
/// or [`PoseRung::Discriminant`] in band; [`PoseRefusal::Meter`] for a
/// spread definitely past the band; `lies`' refusal.
pub(super) fn line_cone_read<T: Decide>(
    line: geom::Line<T>,
    (cone, slope): (geom::Line<T>, geom::ConeSlope<T>),
    (t0, t1): (T, T),
    lies: &dyn Fn() -> Result<Option<MarginDiag>, PoseRefusal>,
    band: Band,
) -> Result<ConeRead<T>, PoseRefusal> {
    use super::line_quadric::{apex_root_spread, line_cone_quadratic};
    let geom::Line { origin, dir } = line;
    let geom::Line {
        origin: apex,
        dir: axis,
    } = cone;
    let w0 = origin - apex;
    let dd = dir.get().norm_squared();
    let at = |t: T| w0 + dir.get() * t;
    let (lo, hi) = super::ascending((t0, t1));
    let foot = line.param_within(apex, (lo, hi));
    let centred = line_cone_quadratic(line, cone, slope, (lo, hi));
    let [a2, b2, _] = centred.coeffs;
    // The lead is the quadratic's wherever it is read from, so what it moves
    // the run by is levered at the run's reach from where the line passes
    // nearest to the apex; a line's cover is its own, so that reach is exact,
    // as both of the lead's signs, acted on, need.
    // cover-reader: two-sided — the line run's reach from the apex's foot levers the cone lead, both of whose signs are acted on: a line's cover is exact, so the one reading is both bounds
    let crate::LeverBounds::Exact(run) =
        crate::span_reach_bounds(&geom::Curve3::Line(line), (lo, hi), line.at(foot))
    else {
        unreachable!("a line's reach from a point is read off its own cover")
    };
    let lead = || {
        decide(EdgeFacePose::ConeLead, Margin::levered(a2 / dd, run), band)
            .map_err(|e| PoseRefusal::in_band(PoseRung::ConeLead)(e.erased()))
    };
    // `Lies` on the run's whole reach through the cone's floor
    // (`EdgeFacePose::ConeOnSurface`), never on the apex's and the
    // lead's readings apart (each `F`'s, not the residual's): the residual
    // `ρ cos α − |h| sin α` is 1-Lipschitz, so against the line through
    // the apex parallel to this one it moves at most `e`, the line's
    // distance from the apex; on that line `Q = A·s²` and
    // `Q = res·(ρ cos α + |h| sin α)`, the factor at least `m·|q|`,
    // `m = min(sin α, cos α)`, so `|res| ≤ |A|·|s|/(m·|d|)`. The run's
    // reach is `e + (|A|/|d|²)·L/m`, `L` the farther end's distance
    // from the line's foot. In the zero band the run reads on the cone;
    // past it nothing is decided, and `lies` excludes `Lies`.
    let on_surface = || -> Result<bool, PoseRefusal> {
        let star = line.param(apex);
        let e = at(star).norm();
        let far = (lo - star).abs().max((hi - star).abs()) * dir.get().norm();
        let (sin, cos) = slope.sin_cos();
        let reach = e + a2.abs() / dd * far / sin.min(cos);
        match decide(EdgeFacePose::ConeOnSurface, Margin::of(reach), band)
            .map_err(|e| PoseRefusal::in_band(PoseRung::ConeLead)(e.erased()))?
        {
            Sign::Zero => Ok(true),
            Sign::Positive | Sign::Negative => Ok(false),
        }
    };
    // A generator the rungs read on the cone is `Lies` only as the
    // within-band reader reads it: off is a fault, the two contradicting.
    let confirmed = |within: Option<MarginDiag>| {
        within.map(ConeRead::Lies).ok_or(PoseRefusal::Fault(
            "the within-band reader read off the cone a generator the rungs read on it",
        ))
    };
    // The apex's rung in its gap: the run may reach it, which only a
    // reading past `Lies` may answer locally ([`ConeRead::ApexUndecided`]).
    let mut apex_gap = None;
    let near_apex = match decide(EdgeFacePose::ConeApex, Margin::norm3(at(foot)), band) {
        Ok(Sign::Positive) => false,
        Ok(Sign::Zero | Sign::Negative) => true,
        Err(diag) => {
            apex_gap = Some(PoseRefusal::in_band(PoseRung::Apex)(diag.erased()));
            true
        }
    };
    if near_apex {
        // The end the apex is decided at, else the foot: WHICH, not a
        // search a later end may answer past, an end in band ahead
        // refusing.
        let mut at_apex = foot;
        if apex_gap.is_none() {
            for end in [t0, t1] {
                match decide(EdgeFacePose::ConeApex, Margin::norm3(at(end)), band) {
                    Ok(Sign::Zero) => {
                        at_apex = end;
                        break;
                    }
                    Ok(Sign::Positive | Sign::Negative) => {}
                    Err(diag) => {
                        apex_gap = Some(PoseRefusal::in_band(PoseRung::Apex)(diag.erased()));
                        break;
                    }
                }
            }
        }
        if lead()? == Sign::Zero && on_surface()? {
            return confirmed(lies()?);
        }
        // `Lies` unexcluded, the apex's gap refuses the whole run.
        match lies() {
            Ok(Some(margin)) => return Ok(ConeRead::Lies(margin)),
            Ok(None) => {}
            Err(refusal) => return Err(apex_gap.unwrap_or(refusal)),
        }
        let spread = apex_root_spread(at(at_apex), dir.get(), (axis.get(), slope));
        let reach = spread / dir.get().norm();
        return match decide(EdgeFacePose::ConeApexSpread, Margin::of(spread), band) {
            Ok(Sign::Zero) => Ok(apex_gap.map_or(
                ConeRead::Through { at: at_apex, reach },
                |why| ConeRead::ApexUndecided {
                    at: at_apex,
                    reach,
                    why,
                },
            )),
            Err(diag) => Ok(ConeRead::ApexUndecided {
                at: at_apex,
                reach,
                why: apex_gap.unwrap_or(PoseRefusal::in_band(PoseRung::ApexSpread)(diag.erased())),
            }),
            Ok(Sign::Positive | Sign::Negative) => Err(PoseRefusal::Meter {
                rung: PoseRung::ApexSpread,
                row: EdgeFacePose::ConeApexSpread.erased(),
            }),
        };
    }
    let factor = super::line_quadric::cone_factor(line, (cone, slope), (lo, hi));
    let one_way = super::line_quadric::one_way(&centred, (lo, hi), factor);
    let across = geom_core::k_stats::one_sided(
        EdgeFacePose::ConeAcross,
        Margin::of(one_way.clear),
        band,
        "a proof: a run shown to go one way meets the cone only by crossing it, once at most, \
         and the rungs find the same where they find two roots or none",
    );
    let past = || {
        if lead()? == Sign::Zero {
            // A segment of a generator off the apex lies on the cone too.
            if on_surface()? {
                return confirmed(lies()?);
            }
            return Ok(lies()?.map_or(ConeRead::Parallel, ConeRead::Lies));
        }
        // How deep the vertex stands in the cone, `−G` there, over the
        // factor between `G` and the residual: the residual itself where the
        // run holds the vertex. Past the run the factor is its nearest
        // point's, which the apex's rung holds off zero, where a vertex at
        // the apex has none.
        let vertex = centred.shift - b2 / a2;
        let held = vertex.max(lo).min(hi);
        let factor = super::line_quadric::factor_at(line, (cone, slope), held);
        let (size, disc) = (a2.abs(), centred.disc());
        let deep = disc / (size * factor);
        match decide(EdgeFacePose::ConeDepth, Margin::of(deep), band)
            .map_err(|e| PoseRefusal::in_band(PoseRung::Discriminant)(e.erased()))?
        {
            Sign::Positive => Ok(ConeRead::Two { disc }),
            Sign::Negative => Ok(ConeRead::Apart),
            Sign::Zero => Ok(ConeRead::Graze {
                at: vertex,
                value: deep,
                bend: T::from_f64(2.0) * size / factor,
                scale: at(vertex).norm(),
            }),
        }
    };
    past_a_bound(
        (EdgeFacePose::ConeAcross, across),
        || {
            one_way
                .across()
                .map(ConeRead::OneWay)
                .ok_or(PoseRefusal::Fault(
                    "a run shown to go one way across a cone, whose slope has no sign",
                ))
        },
        past,
        |read| match read {
            Ok(ConeRead::Two { .. } | ConeRead::Apart) => Answers::Shown,
            Ok(ConeRead::Lies(_)) => Answers::Moot,
            _ => Answers::Unsaid,
        },
    )
}

/// **A line against a cone** ([`line_cone_read`]), a graze's curvature
/// read on `span`. A reading of the apex in band, once `Lies` is excluded,
/// is a window over the line's two roots' spread about the apex
/// ([`ConeRead::ApexUndecided`], the read's own datum, so no meeting lies
/// past it), widened by `Kε`.
fn line_cone<T: ScalarLanes>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    line: geom::Line<T>,
    cone: (geom::Line<T>, geom::ConeSlope<T>),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    let lies = || within(span, surface, band);
    let read = line_cone_read(line, cone, span.params(), &lies, band)?;
    Ok(match read {
        ConeRead::Lies(margin) => Pose::Lies(margin),
        ConeRead::OneWay(across) => {
            Pose::Isolated(Form(Formed::LineCone(LineConeForm::OneWay(across))))
        }
        ConeRead::Parallel => Pose::Isolated(Form(Formed::LineCone(LineConeForm::Parallel))),
        ConeRead::Through { at, reach } => Pose::Through(Singular {
            at,
            point: cone.0.origin,
            spread: reach,
        }),
        ConeRead::ApexUndecided { at, reach, why } => {
            // A line along a generator has no quadratic: its spread is no
            // length, and its window the whole span.
            let window = geom_core::is_finite_length(reach)
                .then(|| {
                    local(
                        span,
                        super::widened(span, (at - reach, at + reach), band),
                        band,
                    )
                })
                .flatten();
            return Err(Refused { why, window });
        }
        ConeRead::Apart => Pose::Apart,
        ConeRead::Two { disc } => {
            Pose::Isolated(Form(Formed::LineCone(LineConeForm::Twice { disc })))
        }
        ConeRead::Graze {
            at,
            value,
            bend,
            scale,
        } => {
            let graze = Graze {
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                at,
                form: Rounded::exact(value),
                bend,
                speed: line.dir.get().norm(),
                // The vertex's distance from the apex.
                scale,
                harmonic: false,
                turn: false,
                confirm: Ok(()),
            };
            return kappa(span, on, graze, band);
        }
    })
}

// ------------------------------------------------- conic × quadric

/// **The pose of a conic that the walk reads** ([`Formed::Ladder`]).
pub(super) fn ladder<T: Real>() -> Pose<T> {
    Pose::Isolated(Form(Formed::Ladder))
}

/// **The conic × quadric arm** ([`Door::ConicQuadric`]): its lane choice
/// and the zero lane's rungs (`super::conic_quadric`'s module docs).
/// A circle against a sphere has `A₂ ≡ 0` by kind and takes the zero lane
/// with no decision; a cone reads its apex first, whole. An elliptic
/// cylinder has a reading of its own ([`super::conic_elliptic`]).
fn conic_quadric<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    let on: OnRun<'_, T> =
        &|run| super::carrier_distance::run_reading(surface, span.carrier(), run, band);
    use super::conic_quadric as door;
    let carrier = span.carrier();
    let conic = carrier.conic().ok_or(PoseRefusal::Fault(door::DESYNC))?;
    if let geom::Surface::EllipticCylinder { .. } = surface {
        return super::conic_elliptic::read(span, surface, band);
    }
    match quadric_harmonics(span, &conic, surface).ok_or(PoseRefusal::Fault(door::DESYNC))? {
        QuadricHarmonics::First(first) => {
            first_harmonic(span, on, &conic, first, None, surface, band)
        }
        QuadricHarmonics::Lane { h, cone } => {
            if let &geom::Surface::Cone(cone) = surface {
                let (apex, axis) = (cone.apex(), cone.axis_unit());
                if let Some(through) =
                    conic_apex(span, &conic, (apex, axis, cone.slope()), &h, band)?
                {
                    return Ok(through);
                }
            }
            lane(span, on, &conic, surface, &h, cone, band)
        }
    }
}

/// **What the conic × quadric arm reads its lanes from**
/// ([`quadric_harmonics`]).
pub(crate) enum QuadricHarmonics<T: Real> {
    /// The first harmonic itself: a circle against a sphere, whose
    /// second harmonic is zero by kind.
    First(super::circle_roots::FirstHarmonic<T>),
    /// The form the lane choice reads ([`lane_first_as`]), and on a cone
    /// and a spheroid its floor on `|F|/|res|`.
    Lane {
        h: crate::ConicForm<T>,
        cone: Option<T>,
    },
}

/// **A conic's residual against a quadric for the lane choice**: a circle
/// against a sphere by its closed form, a cone's form, any
/// other pair through its ladder (`super::conic_quadric`'s module docs).
/// `None` where the pair has no ladder.
pub(crate) fn quadric_harmonics<T: Decide>(
    span: &Span<'_, T>,
    conic: &dyn geom::Conic<T>,
    surface: &geom::Surface<T>,
) -> Option<QuadricHarmonics<T>> {
    use super::conic_quadric as door;
    Some(match (span.carrier(), surface) {
        (
            &geom::Curve3::Circle(circle),
            &geom::Surface::Sphere {
                frame: sphere_frame,
                radius: s_radius,
                ..
            },
        ) => QuadricHarmonics::First(sphere_first(&circle, sphere_frame.origin(), s_radius.get())),
        (_, &geom::Surface::Cone(cone)) => {
            let (apex, axis) = (cone.apex(), cone.axis_unit());
            let h = door::cone_form(conic, (apex, axis, cone.slope()));
            let floor = h.floor;
            QuadricHarmonics::Lane {
                h,
                cone: Some(floor),
            }
        }
        _ => {
            let ladder = door::quadric_ladder(conic, surface)?;
            let short = matches!(surface, geom::Surface::Spheroid { .. });
            QuadricHarmonics::Lane {
                h: ladder.h,
                cone: short.then_some(ladder.h.floor),
            }
        }
    })
}

/// A circle against a sphere's first harmonic: [`conic_quadric`]'s zero
/// lane there.
fn sphere_first<T: Decide>(
    circle: &geom::Circle<T>,
    center: Point3<T>,
    radius: T,
) -> super::circle_roots::FirstHarmonic<T> {
    let h = crate::circle_sphere_harmonic(circle, center, radius);
    super::circle_roots::FirstHarmonic {
        lo: h.lo,
        hi: h.hi,
        cos_part: h.e_u,
        sin_part: h.e_v,
    }
}

/// [`lane`]'s noise on the zero lane: the wider of the first degree's
/// extremes' bounds ([`geom::ConicPoly::extremes_rounded`]), with the
/// second harmonic's bound over the turn charged to it.
fn lane_noise<T: Decide>(h: &crate::ConicForm<T>) -> T {
    let (first, _, rest) = h.f.split_second();
    let (lo, hi) = first.extremes_rounded();
    lo.error.max(hi.error) + rest
}

/// **The noise the conic × quadric arm's meter reads**
/// (`EdgeFacePose::Noise`) for `span` against `surface`, computed as the
/// arm computes it ([`sphere_first`], [`lane_noise`],
/// [`super::circle_roots::FirstHarmonic::noise`]): a bound on the error of
/// the residual, in metres, at every point of the carrier. `None` where
/// the carrier is not a conic or the surface is not a quadric the arm
/// reads. A reader of a refusal by that meter compares a residual with
/// this, never with the band alone: past it, the residual's sign is the
/// representation's, not its noise.
#[must_use]
pub fn conic_quadric_noise<T: Decide>(span: &Span<'_, T>, surface: &geom::Surface<T>) -> Option<T> {
    use super::conic_quadric as door;
    let carrier = span.carrier();
    let conic = carrier.conic()?;
    match (carrier, surface) {
        (&geom::Curve3::Circle(circle), &geom::Surface::Sphere { frame, radius, .. }) => {
            Some(sphere_first(&circle, frame.origin(), radius.get()).noise())
        }
        (_, &geom::Surface::Cone(cone)) => {
            let h = door::cone_form(&conic, (cone.apex(), cone.axis_unit(), cone.slope()));
            Some(lane_noise(&h))
        }
        (_, geom::Surface::Sphere { .. } | geom::Surface::Cylinder { .. }) => {
            let ladder = door::quadric_ladder(&conic, surface)?;
            Some(lane_noise(&ladder.h))
        }
        (_, geom::Surface::Spheroid { .. }) => {
            let ladder = door::quadric_ladder(&conic, surface)?;
            Some(lane_noise(&ladder.h) / ladder.h.floor)
        }
        _ => None,
    }
}

/// **The lane choice** (`[verdicts.consumers]`, C5's conic × quadric
/// rule): `A₂ = |(c₂, s₂)|` in the zero band takes the first-harmonic
/// lane, with `A₂` charged to the extremes' noise; definite takes the
/// ladder, `Lies` excluded by it; in the gap takes the ladder once
/// the within-band reader has excluded `Lies` ([`unless_lies`]). It
/// records nothing: either lane is
/// sound on either reading (the forced-ladder row,
/// `conic_quadric::ladder_lane_fuzz`). `cone` is the floor on `|F|/|res|`
/// where `F` is a cone's form or a spheroid's.
fn lane<T: ScalarLanes>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    conic: &dyn geom::Conic<T>,
    surface: &geom::Surface<T>,
    h: &crate::ConicForm<T>,
    cone: Option<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    match lane_first_as(EdgeFacePose::SecondHarmonic, h, band) {
        Ok(Some(first)) => first_harmonic(span, on, conic, first, cone, surface, band),
        Ok(None) => Ok(Pose::Isolated(Form(Formed::Ladder))),
        Err(_) => {
            Ok(unless_lies(span, surface, band)?.unwrap_or(Pose::Isolated(Form(Formed::Ladder))))
        }
    }
}

/// **The lane choice's reading** ([`lane`]), `A₂` decided as
/// `second_harmonic`: the form's first degree
/// ([`geom::ConicPoly::split_second`]), its extremes read per placement
/// and charged with the second harmonic's bound over the turn, where `A₂`
/// is in the zero band; `None` for the ladder.
///
/// # Errors
///
/// `A₂` in its gap.
pub(crate) fn lane_first_as<N: geom_core::decision::Names, T: Decide>(
    second_harmonic: N,
    h: &crate::ConicForm<T>,
    band: Band,
) -> Result<Option<super::circle_roots::FirstHarmonic<T>>, N::Escalation> {
    let (first, second, rest) = h.f.split_second();
    Ok(match decide(second_harmonic, Margin::of(second), band)? {
        Sign::Zero if !ladder_lane::forced() => {
            let (lo, hi) = first.extremes_rounded();
            let (cos_part, sin_part) = first.pair();
            Some(super::circle_roots::FirstHarmonic {
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                lo: lo.with_charge(rest),
                hi: hi.with_charge(rest),
                cos_part,
                sin_part,
            })
        }
        Sign::Zero | Sign::Positive | Sign::Negative => None,
    })
}

/// **A first harmonic read as one value**: the noise meter (`names.0`),
/// then, with `A₁` in the zero band (`names.1`), the residual `c₀` to
/// within `A₁` plus the noise (`names.2`): definitely one-signed apart, in
/// the zero band all round on the surface (on a cone, once its whole
/// reach read through the floor `cone` is in band too, `names.3`). `None`
/// for any other reading, which the extremes decide. One function for the
/// pose ([`first_harmonic`], as `EdgeFacePose::Noise`, `_coaxial`,
/// `_constant` and `_cone_on_surface`) and the within-band reader's first
/// stage ([`crate::within_band`], under its own names).
///
/// # Errors
///
/// [`PoseRung::Noise`]'s meter refused; a cone's reach past the band
/// ([`PoseRung::Coaxial`]'s meter); [`PoseRung::Coaxial`] in band.
pub(crate) fn harmonic_constant_as<N: geom_core::Names, T: Decide>(
    names: (N, N, N, N),
    h: &super::circle_roots::FirstHarmonic<T>,
    cone: Option<T>,
    band: Band,
) -> Result<Option<Constant>, PoseRefusal> {
    let (noise_row, coaxial, constant, reach_row) = names;
    let two = T::from_f64(2.0);
    let noise = h.noise();
    match decide(noise_row, Margin::of(noise), band) {
        Ok(Sign::Zero | Sign::Negative) => {}
        Ok(Sign::Positive) | Err(_) => {
            return Err(PoseRefusal::Meter {
                rung: PoseRung::Noise,
                row: noise_row.predicate(),
            });
        }
    }
    let (c0, a1) = (
        (h.lo.value + h.hi.value) / two,
        (h.hi.value - h.lo.value) / two,
    );
    let coaxial = match geom_core::k_stats::decide_reported(coaxial, Margin::of(a1), band) {
        Ok(read) if read.sign == Sign::Zero => read.margin,
        Ok(_) | Err(_) => return Ok(None),
    };
    match constant_residual_as(constant, PoseRung::Coaxial, (c0, a1 + noise), band)? {
        Constant::Apart => Ok(Some(Constant::Apart)),
        Constant::Lies(ends) => {
            let lies = ends.worst(coaxial);
            let Some(floor) = cone else {
                return Ok(Some(Constant::Lies(lies)));
            };
            // `|res| ≤ |F| / floor`: a constant `F` in the band is the
            // carrier on the cone once its reach, read through the
            // floor, is in the band too.
            let reach = h.most() / floor;
            match geom_core::k_stats::decide_reported(reach_row, Margin::of(reach), band) {
                Ok(read) if read.sign == Sign::Zero => {
                    Ok(Some(Constant::Lies(lies.worst(read.margin))))
                }
                Ok(_) | Err(_) => Err(PoseRefusal::Meter {
                    rung: PoseRung::Coaxial,
                    row: reach_row.predicate(),
                }),
            }
        }
        Constant::Straddle(_) => Ok(None),
    }
}

/// **The first-harmonic lane's rungs** on a residual
/// `c₀ + A₁ cos(θ − φ)` given by its extremes (`super::circle_roots`'
/// module docs): the noise meter, then the coaxial stage, then the
/// extremes, then a graze's curvature.
///
/// - **coaxial** ([`harmonic_constant_as`]): `Apart`, or on the surface for
///   the reader, or falling through to the extremes, which decide the
///   same carrier; a meter it reads that refuses is the pose's refusal
///   once the reader has excluded `Lies`;
/// - **extremes** (`EdgeFacePose::Extreme`), each the interval its
///   noise spans: one definitely past zero on the far side is `Apart`,
///   definitely straddling is `Isolated`, and one in the zero band is a
///   graze at that extreme, whose curvature `A₁` [`kappa`] reads; on a
///   cone, whose `F` bounds the residual only through its floor, once
///   that extreme read through the floor is in the zero band too
///   (`EdgeFacePose::ConeGraze`), its zero reading rejected
///   otherwise.
fn first_harmonic<T: ScalarLanes>(
    span: &Span<'_, T>,
    on: OnRun<'_, T>,
    conic: &dyn geom::Conic<T>,
    h: super::circle_roots::FirstHarmonic<T>,
    cone: Option<T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, Refused<T>> {
    match harmonic_constant_as(
        (
            EdgeFacePose::Noise,
            EdgeFacePose::Coaxial,
            EdgeFacePose::Constant,
            EdgeFacePose::ConeOnSurface,
        ),
        &h,
        cone,
        band,
    ) {
        Ok(Some(constant)) => return Ok(constant.pose(PoseRung::Coaxial, span, surface, band)?),
        Ok(None) => {}
        // A meter the closed form reads refused: the reader's later
        // stages may still read the span on the surface.
        Err(meter @ PoseRefusal::Meter { .. }) => {
            return match unless_lies(span, surface, band)? {
                Some(lies) => Ok(lies),
                None => Err(meter.into()),
            };
        }
        Err(other) => return Err(other.into()),
    }
    let a1 = (h.hi.value - h.lo.value) / T::from_f64(2.0);
    // Each extreme read as the interval its noise spans: ends that
    // disagree read zero, and the zero end is kept for a refusal.
    let extreme = |read: Rounded<T>| {
        let (below, above) = crate::roots::rounded_readings(EdgeFacePose::Extreme, read, band)
            .map_err(|e| PoseRefusal::in_band(PoseRung::Extreme)(e.erased()))?;
        Ok::<_, PoseRefusal>(if below.sign == above.sign {
            (below.sign, below)
        } else if above.sign == Sign::Zero {
            (Sign::Zero, above)
        } else {
            (Sign::Zero, below)
        })
    };
    let near = geom::mid_param(span.params().0, span.params().1);
    let phi = geom::Azimuth::of(h.sin_part, h.cos_part).near(near);
    let turn = geom_core::period::Period::angle();
    let at_extreme = |at: T, extreme: Rounded<T>, confirm| {
        extreme_graze(conic, turn.near(at, near), extreme, a1, confirm)
    };
    // An extreme in its gap, the other read definitely on the far side of
    // zero: the residual's roots, if any, lie in that extreme's reach
    // ([`graze_window`]). On a cone `|F| ≤ |res|` (the implicit's docs), so
    // wherever the residual is within `Kε` so is `F`: `F`'s reach holds
    // the residual's `Kε` reach, its roots with it (`window_rows`' cone
    // row).
    let (lo, lo_read) = match extreme(h.lo) {
        Ok(read) => read,
        Err(why) => {
            return match extreme(h.hi)? {
                (Sign::Negative, _) => Ok(Pose::Apart),
                (Sign::Positive, _) => {
                    graze_window(span, on, at_extreme(phi + T::pi(), h.lo, Ok(())), why, band)
                }
                (Sign::Zero, _) => Err(why.into()),
            };
        }
    };
    if lo == Sign::Positive {
        return Ok(Pose::Apart);
    }
    let (hi, hi_read) = match extreme(h.hi) {
        Ok(read) => read,
        Err(why) if lo == Sign::Negative => {
            return graze_window(span, on, at_extreme(phi, h.hi, Ok(())), why, band);
        }
        Err(why) => return Err(why.into()),
    };
    if hi == Sign::Negative {
        return Ok(Pose::Apart);
    }
    let graze = |at: T, extreme: Rounded<T>, read: geom_core::Decided| {
        // On a cone the extreme is `F`'s, `|res| ≤ |F| / floor`: an `F`
        // in the zero band is the residual's graze only once it reads in
        // the zero band through the floor too
        // (`EdgeFacePose::ConeGraze`). Past it the residual's extreme
        // is undecided, a crossing or a miss: the extreme's zero reading
        // is rejected, as any extreme the class needs definite.
        let confirm = cone.map_or(Ok(()), |floor| {
            match decide(
                EdgeFacePose::ConeGraze,
                Margin::of(extreme.magnitude() / floor),
                band,
            ) {
                Ok(Sign::Zero) => Ok(()),
                Ok(Sign::Positive | Sign::Negative) => Err(zero_band(
                    PoseRung::Extreme,
                    EdgeFacePose::Extreme,
                    read,
                    band,
                )),
                Err(diag) => Err(PoseRefusal::InBand {
                    rung: PoseRung::Extreme,
                    diag: PoseMargin::of(diag.erased()),
                }),
            }
        });
        let g = at_extreme(at, extreme, confirm);
        kappa(span, on, g, band)
    };
    match (lo, hi) {
        (Sign::Negative, Sign::Positive) => Ok(Pose::Isolated(Form(Formed::FirstHarmonic(h)))),
        (Sign::Zero, Sign::Positive) => graze(phi + T::pi(), h.lo, lo_read),
        (Sign::Negative, Sign::Zero) => graze(phi, h.hi, hi_read),
        _ => Err(zero_band(PoseRung::Extreme, EdgeFacePose::Extreme, lo_read, band).into()),
    }
}

/// **The graze at a first harmonic's extreme**, at `at` on `conic`: the
/// extreme as the form there, its bound with it, and the harmonic's
/// half-swing `bend` as its curvature.
fn extreme_graze<T: Real>(
    conic: &dyn geom::Conic<T>,
    at: T,
    extreme: Rounded<T>,
    bend: T,
    confirm: Result<(), PoseRefusal>,
) -> Graze<T> {
    Graze {
        at,
        form: extreme,
        bend,
        speed: conic.speed_at(at),
        // The conic's diameter at the touch.
        scale: T::from_f64(2.0) * conic.speed_at(at),
        harmonic: false,
        turn: true,
        confirm,
    }
}

/// **A conic through a cone's apex** (`super::conic_quadric`'s module
/// docs, "Through the apex"): the apex on the carrier at the anomaly of
/// its own in-plane coordinates (`EdgeFacePose::ConicApex`), then the
/// spread of the residual's roots about it
/// (`EdgeFacePose::ConicApexSpread`, a bound). Through the apex is
/// [`Pose::Through`]; definitely off it is `None`, the lane's to read.
fn conic_apex<T: Decide>(
    span: &Span<'_, T>,
    conic: &dyn geom::Conic<T>,
    cone: (Point3<T>, geom_core::UnitVec3<T>, geom::ConeSlope<T>),
    h: &crate::ConicForm<T>,
    band: Band,
) -> Result<Option<Pose<T>>, PoseRefusal> {
    let mid = geom::mid_param(span.params().0, span.params().1);
    let theta_a = conic.azimuth(cone.0).near(mid);
    let off_apex = conic.point_at(theta_a) - cone.0;
    match decide(EdgeFacePose::ConicApex, Margin::norm3(off_apex), band)
        .map_err(|e| PoseRefusal::in_band(PoseRung::Apex)(e.erased()))?
    {
        Sign::Positive => return Ok(None),
        Sign::Zero | Sign::Negative => {}
    }
    let spread_phi = super::conic_quadric::apex_spread(conic, cone, h, theta_a);
    match decide(
        EdgeFacePose::ConicApexSpread,
        Margin::of(spread_phi * conic.speed_hi()),
        band,
    ) {
        Ok(Sign::Zero) => Ok(Some(Pose::Through(Singular {
            at: theta_a,
            point: cone.0,
            spread: spread_phi,
        }))),
        Err(diag) => Err(PoseRefusal::InBand {
            rung: PoseRung::ApexSpread,
            diag: PoseMargin::of(diag.erased()),
        }),
        Ok(Sign::Positive | Sign::Negative) => Err(PoseRefusal::Meter {
            rung: PoseRung::ApexSpread,
            row: EdgeFacePose::ConicApexSpread.erased(),
        }),
    }
}

/// The lane choice's test-only switch: forced, a second harmonic in the
/// zero band takes the ladder, `Lies` unexcluded, so a row can judge the
/// ladder's certificate where the choice would not send it
/// (`conic_quadric::ladder_lane_fuzz`).
pub(super) mod ladder_lane {
    #[cfg(test)]
    std::thread_local! {
        static FORCED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    }

    /// Whether the ladder is forced on this thread: never outside a
    /// test.
    #[cfg(not(test))]
    pub(in crate::curve_face) const fn forced() -> bool {
        false
    }

    /// Whether the ladder is forced on this thread.
    #[cfg(test)]
    pub(in crate::curve_face) fn forced() -> bool {
        FORCED.with(core::cell::Cell::get)
    }

    /// `body` with the ladder forced.
    #[cfg(test)]
    pub(in crate::curve_face) fn forcing<R>(body: impl FnOnce() -> R) -> R {
        FORCED.with(|f| f.set(true));
        let out = body();
        FORCED.with(|f| f.set(false));
        out
    }
}

// ----------------------------------------------------- conic × torus

/// **The conic × torus arm** ([`Door::ConicTorus`]): the ring
/// convention first, then on a circle its shape against the ring
/// ([`circle_torus_shape_as`]: coaxial, its constant residual on the
/// surface for the reader, a rim or `Apart`; parallel to the axis, the
/// parallel arm's contour placements; or a meridian, for the reader);
/// past them, and on an ellipse, the walk, once the within-band reader
/// has excluded `Lies` ([`unless_lies`]). The contour placements decide
/// the class (a graze at an extreme is neither a crossing nor a miss), so
/// they are this module's rungs; the roots they bracket are the method's.
fn conic_torus<T: ScalarLanes>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Pose<T>, PoseRefusal> {
    let geom::Surface::Torus { ring, .. } = *surface else {
        return Err(PoseRefusal::Fault(
            "the conic × torus arm was handed a surface that is not a torus",
        ));
    };
    let (major_radius, minor_radius) = (ring.major_radius(), ring.minor_radius());
    if span.carrier().conic().is_none() {
        return Err(PoseRefusal::Fault(
            "the conic × torus arm was handed a carrier that is not a conic",
        ));
    }
    let walk = || -> Result<Pose<T>, PoseRefusal> {
        Ok(unless_lies(span, surface, band)?.unwrap_or(Pose::Isolated(Form(Formed::TorusWalk))))
    };
    let &geom::Curve3::Circle(circle) = span.carrier() else {
        return walk();
    };
    match circle_torus_shape_as(
        (
            EdgeFacePose::TorusTilt,
            EdgeFacePose::TorusOffset,
            EdgeFacePose::TorusConstant,
            EdgeFacePose::Meridian,
        ),
        &circle,
        surface,
        band,
    )? {
        CircleTorus::Coaxial(constant) => constant.pose(PoseRung::Coaxial, span, surface, band),
        CircleTorus::Parallel(axes) => torus_parallel(
            span,
            &circle,
            surface,
            (major_radius, minor_radius),
            &axes,
            band,
        ),
        CircleTorus::Meridian(_) => on_surface(span, surface, band),
        CircleTorus::Other => walk(),
    }
}

/// **A circle's shape against a ring torus** ([`circle_torus_shape_as`]).
pub(crate) enum CircleTorus<T: Real> {
    /// Coaxial: its residual read as one value.
    Coaxial(Constant),
    /// Parallel to the axis, off it: the contour placements' to read.
    Parallel(Axes<T>),
    /// A meridian: its deviation in the zero band, at this margin.
    Meridian(MarginDiag),
    /// None of these, its meridian deviation definitely positive.
    Other,
}

/// **A circle against a ring torus, by its closed forms**, decided as
/// `names`: its tilt to the axis (`names.0`) and, at zero tilt, its
/// centre's offset (`names.1`): on the axis, the coaxial constant residual
/// (`names.2`); off it, parallel. At any other tilt, the meridian
/// deviation (`names.3`, a sum of lengths). One function for the pose
/// ([`conic_torus`], as `EdgeFacePose::TorusTilt`, `_torus_offset`,
/// `_torus_constant` and `_meridian`) and the within-band reader's first
/// stage ([`crate::within_band`], under its own names).
///
/// # Errors
///
/// [`PoseRung::Coaxial`] or [`PoseRung::Meridian`] in band; a fault for
/// a surface that is not a torus, or a length read negative.
pub(crate) fn circle_torus_shape_as<N: geom_core::Names, T: Decide>(
    names: (N, N, N, N),
    circle: &geom::Circle<T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<CircleTorus<T>, PoseRefusal> {
    let (tilt, offset, constant, meridian) = names;
    use super::circle_torus as door;
    let geom::Surface::Torus { frame, ring, .. } = *surface else {
        return Err(PoseRefusal::Fault(
            "the circle × torus shape was handed a surface that is not a torus",
        ));
    };
    let (major_radius, minor_radius) = (ring.major_radius(), ring.minor_radius());
    let (t_center, t_axis) = (frame.origin(), frame.axis_unit());
    let axes = axes(circle, (t_center, t_axis));
    if let Ok(tilted) = geom_core::k_stats::decide_reported(tilt, Margin::of(axes.tilt), band)
        && tilted.sign == Sign::Zero
    {
        let centred = geom_core::k_stats::decide_reported(offset, Margin::of(axes.offset), band)
            .map_err(|e| PoseRefusal::in_band(PoseRung::Coaxial)(N::erase(e)))?;
        return match centred.sign {
            // Coaxial: on the surface on the constant's two ends and the
            // tilt and offset that made it coaxial.
            Sign::Zero => Ok(CircleTorus::Coaxial(
                match constant_residual_as(
                    constant,
                    PoseRung::Coaxial,
                    door::coaxial(circle, surface, minor_radius, &axes),
                    band,
                )? {
                    Constant::Lies(ends) => {
                        Constant::Lies(ends.worst(tilted.margin).worst(centred.margin))
                    }
                    other => other,
                },
            )),
            Sign::Positive => Ok(CircleTorus::Parallel(axes)),
            Sign::Negative => Err(PoseRefusal::Fault("a norm read a negative offset")),
        };
    }
    let deviation = door::meridian_deviation(
        circle.axis(),
        circle.radius(),
        axes.w_perp,
        axes.offset,
        axes.h0,
        t_axis.get(),
        major_radius,
        minor_radius,
    );
    let read = geom_core::k_stats::decide_reported(meridian, Margin::of(deviation), band)
        .map_err(|e| PoseRefusal::in_band(PoseRung::Meridian)(N::erase(e)))?;
    match read.sign {
        Sign::Zero => Ok(CircleTorus::Meridian(read.margin)),
        Sign::Positive => Ok(CircleTorus::Other),
        Sign::Negative => Err(PoseRefusal::Fault(
            "a meridian deviation, a sum of lengths, read negative",
        )),
    }
}

/// **The parallel arm's placements** (`super::circle_torus::Contours`):
/// the plane's depth into the tube (`EdgeFacePose::TorusPlaneHeight`,
/// a screen: definitely negative is apart, a graze defers to the
/// extremes), then each extreme placed by its own residual
/// (`EdgeFacePose::ContourResidual`) and, outside the tube, by its
/// side of the centre circle (`EdgeFacePose::ContourSide`). At a
/// graze both extremes outside the tube on one side keep the whole
/// carrier there: apart. Otherwise a crossed contour is `Isolated`, none
/// `Apart`, and an extreme in band refuses.
fn torus_parallel<T: Decide>(
    span: &Span<'_, T>,
    circle: &geom::Circle<T>,
    surface: &geom::Surface<T>,
    (major_radius, minor_radius): (T, T),
    axes: &Axes<T>,
    band: Band,
) -> Result<Pose<T>, PoseRefusal> {
    use super::circle_torus::Band3;
    let c =
        super::circle_torus::contours(circle, (major_radius, minor_radius), axes, span.params());
    let in_band = PoseRefusal::in_band(PoseRung::Contour);
    let height = EdgeFacePose::TorusPlaneHeight;
    let graze = match crate::roots::spread_readings(
        EdgeFacePose::TorusPlaneHeight,
        c.depth,
        c.charge_h,
        band,
    ) {
        Ok((below, _)) if below.sign == Sign::Positive => None,
        Ok((_, above)) if above.sign == Sign::Negative => return Ok(Pose::Apart),
        // A reading in the zero band is its gate's rejection; a definite
        // straddle is a straddle, no zero reading.
        Ok((below, _)) if below.sign == Sign::Zero => {
            Some(zero_band(PoseRung::Contour, height, below, band))
        }
        Ok((_, above)) if above.sign == Sign::Zero => {
            Some(zero_band(PoseRung::Contour, height, above, band))
        }
        Ok((below, above)) => Some(in_band(
            straddle(EdgeFacePose::TorusPlaneHeight, below, above, band).erased(),
        )),
        Err(diag) => Some(in_band(diag.erased())),
    };
    let residual = EdgeFacePose::ContourResidual;
    let side = EdgeFacePose::ContourSide;
    let place = |theta: T, rho: T| -> Result<Band3, PoseRefusal> {
        let res = crate::implicit_residual(surface, circle.point_at(theta));
        let (below, above) =
            crate::roots::spread_readings(EdgeFacePose::ContourResidual, res, c.charge, band)
                .map_err(|e| in_band(e.erased()))?;
        match (below.sign, above.sign) {
            (_, Sign::Negative) => return Ok(Band3::Tube),
            (Sign::Positive, _) => {}
            (Sign::Zero, _) => return Err(zero_band(PoseRung::Contour, residual, below, band)),
            (_, Sign::Zero) => return Err(zero_band(PoseRung::Contour, residual, above, band)),
            // A definite straddle of the extreme's value and its charge.
            (Sign::Negative, Sign::Positive) => {
                return Err(in_band(
                    straddle(EdgeFacePose::ContourResidual, below, above, band).erased(),
                ));
            }
        }
        let read = geom_core::k_stats::decide_reported(
            EdgeFacePose::ContourSide,
            Margin::of(rho - major_radius),
            band,
        )
        .map_err(|e| in_band(e.erased()))?;
        match read.sign {
            Sign::Positive => Ok(Band3::Beyond),
            Sign::Negative => Ok(Band3::Hole),
            Sign::Zero => Err(zero_band(PoseRung::Contour, side, read, band)),
        }
    };
    let far = place(c.theta0, c.rho.1)?;
    let near = place(c.theta0 + T::pi(), c.rho.0)?;
    if let Some(refusal) = graze {
        return if far == near && far != Band3::Tube {
            Ok(Pose::Apart)
        } else {
            Err(refusal)
        };
    }
    let crosses = (near == Band3::Hole && far != Band3::Hole)
        || (far == Band3::Beyond && near != Band3::Beyond);
    Ok(if crosses {
        Pose::Isolated(Form(Formed::TorusParallel { far, near }))
    } else {
        Pose::Apart
    })
}

#[cfg(test)]
mod graze_rows {
    use super::{Graze, arc, extreme_graze};
    use geom_core::{Point3, Rounded, Vec3};

    /// **An extreme's graze reads its arc past the extreme's bound.** An
    /// extreme `10⁻¹²` within `3·10⁻¹²` reads the arc of a form
    /// `4·10⁻¹²` from zero: the bound is in the form, and the arc is wider
    /// than the value alone would give.
    #[test]
    fn an_extremes_graze_reads_its_arc_past_its_bound() {
        let circle = geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
        );
        let at =
            |form: Rounded<f64>| -> Graze<f64> { extreme_graze(&circle, 0.3, form, 0.5, Ok(())) };
        let width = 1e-12;
        let carried = arc(
            &at(Rounded {
                value: 1e-12,
                error: 3e-12,
            }),
            width,
        );
        assert_eq!(
            carried,
            arc(&at(Rounded::exact(4e-12)), width),
            "the arc is the one past the value and its bound"
        );
        assert!(
            carried > arc(&at(Rounded::exact(1e-12)), width),
            "the bound widens the arc"
        );
    }
}
