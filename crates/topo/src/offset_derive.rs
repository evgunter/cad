//! **The offset door's derivations**: what an edge and a corner become
//! when charts move ([`crate::replace_faces_offset`],
//! [`crate::offset_surfaces_together`]).
//!
//! An edge between a moved surface and a distinct surface, held or
//! moved, is their **section** ([`section_closed`] through the section
//! value's closed forms, [`section_components`] through its components,
//! marched or an open conic's arcs, [`SectionLane`] for a plane against a spline wall), seeded by
//! the old carrier for branch and sense. A moved corner is a **root**
//! of a surface meeting it along an edge meeting it ([`analytic_root`],
//! [`SectionLane`]'s spline root): the corner lies on every surface
//! around it, and each edge there carries all but at most two of them.
//! Where no surface around it cuts an edge, the corner is where two of
//! its edges cross ([`line_crossing`]).
//!
//! **Transport is a decided shortcut, not a default.** A rigid image of
//! a moved edge is the section exactly where the held neighbour is
//! carried onto itself by the move ([`holds_the_move`]): a plane cap
//! moved along its normal beside a wall that contains that normal, a
//! cylinder's radius change beside a cap across its axis. There the
//! door transports, at every scalar; everywhere else it derives.

use core::cell::OnceCell;
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use std::collections::BTreeMap;

use geom_brep::ChartedNurbs;
use geom_brep::SectionAt;
use geom_brep::ssi::{
    BoundarySection, ChartAxis, ChartEnd, SsiBoundaryContact, SsiDomain, SsiError,
};
use geom_core::decision::Escalation;
use geom_core::ladder::{FreeOf, Uncarried, Undecided, argmin_decided};

use crate::SurfaceKey;
use geom_core::k_stats::{Answered, AttemptEnd, Wanting, decide, decide_reported};
use geom_core::{
    Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, SupSpeed, Vec3,
};

geom_core::decisions! {
    /// Whether a face's chart holds a move, and where a re-derived corner
    /// lands.
    pub enum OffsetDeriveRead {
        /// A plane's normal is along the move.
        PlanePlane,
        /// A plane's normal is square to a cylinder's axis.
        PlaneCylinder,
        /// A cylinder's axis does not move across itself.
        CylinderAcross,
        /// A cylinder's axis moves along itself.
        CylinderAlong,
        /// A cylinder's axis keeps its direction.
        CylinderAxis,
        /// A sphere's centre stays.
        SphereCentre,
        /// A cone's apex moves along its axis.
        ConeAlong,
        /// A cone's axis keeps its direction.
        ConeAxis,
        /// A torus's centre stays.
        TorusCentre,
        /// A torus's centre moves along its axis.
        TorusAlong,
        /// A torus's centre does not move across its axis.
        TorusAcross,
        /// A spline wall's first row is in the plane.
        RowAtStart,
        /// A spline wall's last row is in the plane.
        RowAtEnd,
        /// A row's step has a length.
        RowStep,
        /// A row's step is along the plane's normal.
        RowDirection,
        /// Which way a row steps along the normal.
        RowSense,
        /// A wall's step is off the move by nothing.
        WallStep,
        /// A wall's step is along the move.
        WallDirection,
        /// A section runs the way its edge ran.
        SectionSense,
        /// How much nearer one branch is known to come than another.
        SectionBranch,
        /// Which way a curve runs about the two surfaces of its section.
        SectionTurn,
        /// Which of two branches is the nearer, the one question of two.
        SectionNearer,
        /// An edge crosses the third face at the corner.
        CornerGraze,
        /// Which way the plane at a corner moves.
        CornerMove,
        /// Which way along a held edge its corner goes as the plane moves.
        CornerWay,
        /// Two moved planes at a corner cross in a line.
        CornerLine,
        /// How far a corner's walk along a held edge goes back through the
        /// old plane.
        CornerReturn,
        /// A corner found is on its surfaces.
        CornerOnSurface,
        /// Which way an edge crosses the third face at a corner, the old
        /// one or a place the moved corner may be.
        CornerSense,
        /// Which side of the third face the old corner is on after the
        /// move.
        CornerSide,
        /// Whether a point of a round edge is farther from the third face
        /// than anything at the corner moved, so that no corner has passed it.
        CornerBarrier,
        /// Whether the two faces of a round edge keep half their angle about a
        /// point of it, over a move.
        CornerFollowed,
        /// A carrier passes through the line it is crossed with.
        CrossingOnLine,
        /// A row is level with the plane.
        SectionLevelRow,
    }
}

/// Why an edge between a moved surface and its neighbour has no section
/// this door can state.
#[derive(Clone, Debug)]
pub enum SectionVerdict {
    /// A closed-form section arm refused, verbatim.
    Closed(geom_brep::SectionError),
    /// The plane × spline-wall march refused, verbatim.
    Ssi(SsiError),
    /// The section traced from the old edge's middle refused, verbatim:
    /// the middle is the trace's seed.
    FromMiddle(SsiError),
    /// The section has no branch near the edge: the moved surface no
    /// longer meets the neighbour there.
    NoBranch,
    /// Two branches of the section are decided equally near the edge: a
    /// precision limit (row 1), whose lever is `OffsetDeriveRead::SectionBranch`'s
    /// distance between them.
    BranchesTied,
    /// The old edge's quarter points lie nearest different components of
    /// the section: the edge continues as no one of them, as
    /// where a loop has parted in two ([`section_components`]).
    BranchesPart,
    /// The section value's components could not be carried,
    /// verbatim.
    Carry(geom_brep::CarryError),
    /// Of two branches of the section, neither was shown to pass nearer the
    /// edge than the other, by readings that decided or could not run: a
    /// limit of the reading, no margin says which.
    BranchUnfound,
    /// The section near the edge is a tangency, which is classification
    /// data rather than a curve an edge can carry.
    Tangent,
    /// The moved surface meets the neighbour within the band at a corner
    /// of the neighbour's window only: a point, which no edge carries.
    Corner {
        /// The corner.
        corner: geom_brep::ChartCorner,
    },
    /// The section reading answered this, and this lane does not carry
    /// it.
    Value(ValueAnswer),
    /// The section reading classifies no section of this pair in this
    /// pose, and no closed form serves it
    /// ([`geom_brep::ClosedDoor::Unclassified`]).
    Unclassified {
        /// The two kinds, in the order the section was asked of.
        kinds: (geom::SurfaceKind, geom::SurfaceKind),
        /// Why, in the reading's words.
        why: &'static str,
    },
    /// The door does not derive this section, in its own words.
    Unsupported {
        /// What the door could not do.
        what: &'static str,
    },
    /// The moved pair meets in a plane×cone parabola or hyperbola, which
    /// has no whole carrier, where the edge was read as a line: a line pair
    /// through the apex whose own span reads the conic (`replace_face`'s
    /// `pair_over_its_span`), or a reading of the closed forms alone
    /// ([`section_closed`]).
    OpenConic {
        /// The conic.
        conic: geom_brep::OpenConic,
    },
}

impl SectionVerdict {
    /// **What this refusal is to a ladder**, an edge's or a corner's path's:
    /// a march or an image that reached a cap of the kernel's is still open; a
    /// size past its range (DESIGN `[sizes]` Q6), a sweep out of cells and a
    /// cone's apex in band take the inner refusal's own standing; every
    /// other mixes classes.
    pub(crate) fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_brep::SectionError;
        match self {
            Self::Ssi(e) | Self::FromMiddle(e) if e.ran_out().is_some() => {
                Ok(geom_core::ladder::Refusal::Unsettled)
            }
            Self::Closed(
                refused @ (SectionError::Size { .. }
                | SectionError::Spent(_)
                | SectionError::ApexStandOff(_)),
            ) => refused.refusal(),
            Self::Closed(_)
            | Self::Ssi(_)
            | Self::FromMiddle(_)
            | Self::NoBranch
            | Self::BranchesTied
            | Self::BranchesPart
            | Self::Carry(_)
            | Self::BranchUnfound
            | Self::Tangent
            | Self::Corner { .. }
            | Self::Value(_)
            | Self::Unclassified { .. }
            | Self::Unsupported { .. }
            | Self::OpenConic { .. } => Err(geom_core::ladder::Aborts),
        }
    }

    /// Whether this is the march refusing on a margin in the band: a cut
    /// where the region ends the section, which another region may place
    /// elsewhere, or a step's own reading, which another region or, for a
    /// spline wall's section, another seed may.
    #[must_use]
    pub fn march_in_band(&self) -> bool {
        use geom_brep::{CarryError, CarryRefusal};
        matches!(
            self,
            Self::Ssi(SsiError::Escalated { cause, .. })
                | Self::FromMiddle(SsiError::Escalated { cause, .. })
                | Self::Carry(CarryError::Refused(CarryRefusal::March(SsiError::Escalated {
                    cause,
                    ..
                })))
                if !cause.margin.is_invalid()
        )
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Closed(e) => write!(
                f,
                "the closed-form section refused: {}",
                geom_brep::recourse::read_at(e, at)
            ),
            Self::Ssi(e) => write!(f, "the spline-wall section refused: {e}"),
            Self::FromMiddle(e) => write!(
                f,
                "the section traced from the old edge's middle refused (the middle is the \
                 trace's seed): {e}"
            ),
            Self::NoBranch => f.write_str("the moved surface no longer meets the neighbour there"),
            Self::BranchesTied => {
                f.write_str("two branches of the section lie equally near the edge")
            }
            Self::BranchesPart => f.write_str(
                "parts of the edge lie nearest different branches of the moved surfaces' section",
            ),
            Self::Carry(e) => write!(
                f,
                "the moved surfaces' section could not be carried: {}",
                geom_brep::recourse::read_at(e, at)
            ),
            Self::BranchUnfound => f.write_str(
                "which of two branches of the section the edge follows could not be told, since \
                 neither was shown to pass nearer the edge's middle; move the surface by a \
                 different distance, or split the edge so that its middle stands elsewhere",
            ),
            Self::Tangent => f.write_str("the moved surface only touches the neighbour there"),
            Self::Corner { corner } => write!(
                f,
                "the moved surface meets the neighbour only at {corner} of its window, a point \
                 rather than an edge"
            ),
            Self::Value(ValueAnswer::GeneralRung) => f.write_str(
                "the surfaces meet in a section the general rung marches, which this reading \
                 carries only in closed form",
            ),
            Self::Value(ValueAnswer::Unminted(why)) => write!(f, "{why}"),
            Self::Unclassified { kinds: (a, b), why } => {
                write!(f, "{}×{}: {why}", a.name(), b.name())
            }
            Self::Unsupported { what } => f.write_str(what),
            Self::OpenConic { conic } => write!(
                f,
                "the moved surfaces meet in {}, which the edge, read as a line, does not follow",
                conic.named()
            ),
        }
    }
}

geom_brep::ended_by_write!(SectionVerdict);

/// What an unread window met, in words: the finder's sentence for a
/// method's limit, the pose's otherwise.
fn unread_sentence(why: geom_brep::curve_face::CrossWhy) -> &'static str {
    match why {
        geom_brep::curve_face::CrossWhy::Method { fault, .. } => {
            geom_brep::curve_pair::MeetUnread::of(fault)
                .map_or("the reading did not run to an answer", |unread| {
                    unread.sentence()
                })
        }
        // A reading in the band escalates and is never `Unread`, and an
        // end's is always one: of these two only a pose's limit gets here.
        geom_brep::curve_face::CrossWhy::Pose(_) | geom_brep::curve_face::CrossWhy::End { .. } => {
            "the edge's pose against it was not read"
        }
    }
}

/// **What the section reading answered** where [`section_closed`] carries
/// none of it ([`SectionVerdict::Value`]): a section that is no closed
/// form's.
#[derive(Clone, Debug)]
pub enum ValueAnswer {
    /// The pose is the general rung's: a component marched or fitted by
    /// its own reading, components only the march lists, or a closed-form
    /// door routing the pose to the general rung. [`section_closed`]'s
    /// answer, which [`section_of`] serves through [`section_components`]
    /// where its scalar has the march.
    GeneralRung,
    /// A component the value mints no carrier for, for the reason given:
    /// any but a tangency, which is [`SectionVerdict::Tangent`].
    Unminted(geom_brep::NoCarrier),
}

/// Why a moved corner is not a root of a surface along an edge.
#[derive(Clone, Debug)]
pub enum CornerVerdict<T: Real> {
    /// The surface meets the edge's carrier at a vanishing angle: the
    /// sine between the carrier and the surface is decided zero.
    Graze {
        /// The sine at the root, dimensionless.
        sine: T,
    },
    /// The surface does not meet the carrier near the corner.
    NoRoot,
    /// The corner sets out along its edge, and the edge goes back through the
    /// face's old plane before it reaches the new one.
    ComesBack {
        /// The distance the face moves by, in meters.
        offset: T,
    },
    /// A stretch of the carrier the crossing table did not read, away
    /// from its ends, or meetings read beside an unread end: a limit of
    /// the reading, never a fault or a reading in the band.
    Unread {
        /// Why the stretch was not read.
        why: geom_brep::curve_face::CrossWhy,
    },
    /// The storing door refused the crossing the table proposed, for a
    /// reason that is neither a fault nor a reading in the band.
    Unstored {
        /// The door's refusal.
        why: geom_brep::curve_face::StoreRefusal,
    },
    /// The root's reading is in the band (the crossing table's or the
    /// storing door's): the band cannot tell it from a graze. On a derived
    /// section it contributes no root (the section is held to each corner
    /// within ε whatever roots it); on any other the corner refuses with
    /// it, a margin question a tighter ε decides; a reader of a vertex's
    /// root (`root_along`) decides on it as on a graze.
    Undecided {
        /// The reading.
        source: Indeterminate,
    },
    /// The curve a corner goes along as two planes at it move
    /// ([`common_line_shift`]) was not read.
    PathUnread {
        /// Why that section was not read.
        why: Box<SectionVerdict>,
    },
    /// Whether the edge goes back through the old plane before it reaches the
    /// moved one was not settled within the pieces that reading may take.
    ReturnUnread {
        /// The bound that ran out.
        spent: geom_core::work::RanOut,
    },
    /// A kernel fault the crossing table or the storing door met: no
    /// reader sets it aside.
    Fault {
        /// The fault, in words.
        what: &'static str,
    },
    /// The door does not solve this root, in its own words.
    Unsupported {
        /// What the door could not do.
        what: &'static str,
    },
}

impl<T: Real> core::fmt::Display for CornerVerdict<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Graze { sine } => write!(
                f,
                "the moved surface grazes the edge (the sine between them is {sine})",
                sine = geom_core::prose::computed(sine, geom_core::Dimension::Dimensionless)
            ),
            Self::NoRoot => f.write_str("the moved surface does not meet the edge near the corner"),
            Self::ComesBack { offset } => write!(
                f,
                "with an offset of {offset} the edge turns back through the face's old plane \
                 before it reaches the new one",
                offset = geom_core::prose::computed(offset, geom_core::Dimension::Length)
            ),
            Self::Unread { why } => write!(
                f,
                "the edge's crossing with the moved surface was not read: {}",
                unread_sentence(*why)
            ),
            Self::Unstored { why } => write!(
                f,
                "the edge's crossing with the moved surface could not be kept: {}",
                why.said()
            ),
            Self::Undecided { source } => write!(
                f,
                "the edge's crossing with the moved surface reads in the band ({})",
                source.predicate
            ),
            Self::PathUnread { why } => write!(
                f,
                "the way the corner goes as its two planes move was not read: {why}"
            ),
            Self::ReturnUnread { spent } => write!(
                f,
                "whether the edge comes back to the face before it meets the moved surface was \
                 not read: {spent}"
            ),
            Self::Fault { what } => write!(
                f,
                "the edge's crossing with the moved surface met a kernel fault: {what}"
            ),
            Self::Unsupported { what } => f.write_str(what),
        }
    }
}

/// A spline root's answer at the lane's scalar `T`: the crossing the
/// storing door admitted (`geom_brep::curve_face::StoresCrossing`), its
/// parameter held beside the reach its enclosure bounds, or where the
/// carrier stops short of the surface.
#[derive(Clone, Copy, Debug)]
pub enum SplineRoot<T: Real> {
    /// The surface meets the carrier at this stored crossing.
    At(geom_brep::curve_face::Stored<T>),
    /// No root on the carrier's domain. `near_gap` is the distance from
    /// the carrier's end nearer the seed to the surface, and `near` is
    /// whether that end is the closer of the two to it — the surface
    /// lies past the near end — or the far end is, the move having
    /// passed through the whole edge.
    Short {
        /// The near end's parameter: the carrier's own end knot.
        end: T,
        /// The near end's distance to the surface, in metres, measured at
        /// that end.
        near_gap: T,
        /// The near end is closer to the surface than the far end.
        near: bool,
    },
}

/// The plane × spline-wall section and the plane's root along a spline
/// carrier — the offset door's spline lane, at the one scalar its
/// march is written in (`geom_brep::ImplicitSection` traces in
/// `f64`). Where a scalar holds none
/// ([`crate::AtRestPolicy::section_lane`]), a slanted spline edge
/// refuses by name rather than transporting.
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)]
pub struct SectionLane<T: geom_core::Certifies> {
    section: for<'w, 's> fn(
        &'s Surface<T>,
        Wall<'w, 's, T>,
        &Curve3<T>,
        (T, T),
        geom_core::Lever<T>,
        Band,
    ) -> Result<Result<WallSection<T>, SectionVerdict>, Indeterminate>,
    root: fn(
        &Surface<T>,
        &std::sync::Arc<NurbsCurve3<T>>,
        Sought<'_, T>,
        Band,
    ) -> Result<Result<SplineRoot<T>, CornerVerdict<T>>, Indeterminate>,
    pair: for<'w, 's> fn(
        Wall<'w, 's, T>,
        Wall<'w, 's, T>,
        &Curve3<T>,
        (T, T),
        geom_core::Lever<T>,
        Band,
    ) -> Result<Result<NurbsCurve3<T>, SectionVerdict>, Indeterminate>,
}

/// **One offset's charted walls**: a slot per wall its sections may read,
/// each holding that wall's [`ChartedNurbs`] once it is minted. Built and
/// dropped by the operation's own frame, which owns the walls it borrows
/// (a moved chart's new surface, a held neighbour in the body); keyed by
/// structure alone, a moved wall by its chart's place in the operation's
/// charts and a held one by its [`SurfaceKey`], never by what a net holds.
/// So a wall is minted at most once an operation however many of its
/// edges are sectioned, and never across operations: no section reads a
/// chart its operation did not mint.
///
/// The slots hold `f64` charts, the one scalar whose section lane is
/// written ([`SectionLane::f64`]); an operation at any other scalar
/// builds none.
#[derive(Debug, Default)]
pub(crate) struct WallCharts<'s> {
    moved: Vec<OnceCell<ChartedNurbs<'s, f64>>>,
    held: BTreeMap<SurfaceKey, OnceCell<ChartedNurbs<'s, f64>>>,
}

impl<'s> WallCharts<'s> {
    /// Empty slots for `moved` moved charts and for every surface `held`
    /// names.
    pub(crate) fn new(moved: usize, held: impl IntoIterator<Item = SurfaceKey>) -> Self {
        Self {
            moved: (0..moved).map(|_| OnceCell::new()).collect(),
            held: held.into_iter().map(|k| (k, OnceCell::new())).collect(),
        }
    }

    /// The slot of the operation's `i`th moved chart's new surface.
    pub(crate) fn moved(&self, i: usize) -> WallSlot<'_, 's> {
        self.moved.get(i)
    }

    /// The slot of the held surface `key`.
    pub(crate) fn held(&self, key: SurfaceKey) -> WallSlot<'_, 's> {
        self.held.get(&key)
    }
}

/// A wall's chart slot as a section is handed it: the operation's
/// [`WallCharts`] entry, or `None` to mint the chart afresh.
pub(crate) type WallSlot<'w, 's> = Option<&'w OnceCell<ChartedNurbs<'s, f64>>>;

/// **A spline wall as a section reads it**: its net, and the operation's
/// slot for its chart ([`WallCharts`]) where the operation holds one.
/// The slot must be the net's own. The section doors check it in every
/// build (`geom_brep::Section::of_charted`), and since this module
/// builds every pairing, a mispaired one here is a kernel bug: the
/// door's refusal panics at the call site ([`mispaired`]).
#[derive(Clone, Copy)]
pub(crate) struct Wall<'w, 's, T: Real> {
    /// The net.
    pub(crate) net: &'s NurbsSurface<T>,
    /// Its chart's slot, or `None` to mint the chart afresh.
    pub(crate) chart: WallSlot<'w, 's>,
}

/// A `WrongLane` from a charted door, which this module builds every
/// wall/chart pairing for: a kernel bug, not an input the operation
/// can decline (`docs/DESIGN.md` `[loud-failure]`), so it panics here
/// rather than reaching a refusal or a fallback. The `pub` doors keep
/// the typed refusal for callers outside the kernel.
///
/// # Panics
///
/// Always.
#[allow(clippy::panic)]
fn mispaired(door: &str, wall: &str, e: &SsiError) -> ! {
    panic!("kernel invariant: {door} refused {wall} as mispaired with their charts: {e}")
}

/// How a section has `wall`'s chart: from the operation's slot, minting
/// into it the first time, or minted afresh where there is no slot.
fn chart_of<'w, 's>(
    slot: WallSlot<'w, 's>,
) -> impl FnOnce(&'s NurbsSurface<f64>) -> Result<ChartedNurbs<'s, f64>, SsiError> + 'w {
    move |net| match slot {
        None => ChartedNurbs::mint(net),
        Some(cell) => {
            if let Some(chart) = cell.get() {
                return Ok(chart.clone());
            }
            let chart = ChartedNurbs::mint(net)?;
            Ok(cell.get_or_init(|| chart).clone())
        }
    }
}

impl<T: geom_core::Certifies> core::fmt::Debug for SectionLane<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("SectionLane")
    }
}

impl SectionLane<f64> {
    /// The lane: [`plane_wall_section`], [`plane_spline_root`] and
    /// [`pair_section`].
    #[must_use]
    pub fn f64() -> Self {
        Self {
            section: plane_wall_section,
            root: plane_spline_root,
            pair: pair_section,
        }
    }
}

/// **A [`SectionLane`] as a pass that runs at every scalar holds it**:
/// the lane at a scalar that certifies, [`geom_core::NoLane`] (no
/// values) at one that does not (`geom-core` README, DL5.3).
pub trait SectionLaneOf<T: Real>:
    crate::lane_seal::Sealed + Copy + Send + Sync + core::fmt::Debug
{
    /// The plane × spline-wall section (`plane_wall_section`).
    #[allow(private_interfaces)]
    fn section<'w, 's>(
        self,
        plane: &'s Surface<T>,
        wall: Wall<'w, 's, T>,
        old: &Curve3<T>,
        span: (T, T),
        extent: geom_core::Lever<T>,
        band: Band,
    ) -> Result<Result<WallSection<T>, SectionVerdict>, Indeterminate>;

    /// The two-wall section (`pair_section`).
    #[allow(private_interfaces)]
    fn pair<'w, 's>(
        self,
        a: Wall<'w, 's, T>,
        b: Wall<'w, 's, T>,
        old: &Curve3<T>,
        span: (T, T),
        extent: geom_core::Lever<T>,
        band: Band,
    ) -> Result<Result<NurbsCurve3<T>, SectionVerdict>, Indeterminate>;

    /// A corner's root along a spline carrier (`plane_spline_root`).
    #[allow(private_interfaces)]
    fn root(
        self,
        plane: &Surface<T>,
        carrier: &std::sync::Arc<NurbsCurve3<T>>,
        sought: Sought<'_, T>,
        band: Band,
    ) -> Result<Result<SplineRoot<T>, CornerVerdict<T>>, Indeterminate>;
}

impl<T: geom_core::Certifies> SectionLaneOf<T> for SectionLane<T> {
    #[allow(private_interfaces)]
    fn section<'w, 's>(
        self,
        plane: &'s Surface<T>,
        wall: Wall<'w, 's, T>,
        old: &Curve3<T>,
        span: (T, T),
        extent: geom_core::Lever<T>,
        band: Band,
    ) -> Result<Result<WallSection<T>, SectionVerdict>, Indeterminate> {
        (self.section)(plane, wall, old, span, extent, band)
    }

    #[allow(private_interfaces)]
    fn pair<'w, 's>(
        self,
        a: Wall<'w, 's, T>,
        b: Wall<'w, 's, T>,
        old: &Curve3<T>,
        span: (T, T),
        extent: geom_core::Lever<T>,
        band: Band,
    ) -> Result<Result<NurbsCurve3<T>, SectionVerdict>, Indeterminate> {
        (self.pair)(a, b, old, span, extent, band)
    }

    #[allow(private_interfaces)]
    fn root(
        self,
        plane: &Surface<T>,
        carrier: &std::sync::Arc<NurbsCurve3<T>>,
        sought: Sought<'_, T>,
        band: Band,
    ) -> Result<Result<SplineRoot<T>, CornerVerdict<T>>, Indeterminate> {
        (self.root)(plane, carrier, sought, band)
    }
}

impl<T: Real> SectionLaneOf<T> for geom_core::NoLane {
    #[allow(private_interfaces)]
    fn section<'w, 's>(
        self,
        _plane: &'s Surface<T>,
        _wall: Wall<'w, 's, T>,
        _old: &Curve3<T>,
        _span: (T, T),
        _extent: geom_core::Lever<T>,
        _band: Band,
    ) -> Result<Result<WallSection<T>, SectionVerdict>, Indeterminate> {
        match self {}
    }

    #[allow(private_interfaces)]
    fn pair<'w, 's>(
        self,
        _a: Wall<'w, 's, T>,
        _b: Wall<'w, 's, T>,
        _old: &Curve3<T>,
        _span: (T, T),
        _extent: geom_core::Lever<T>,
        _band: Band,
    ) -> Result<Result<NurbsCurve3<T>, SectionVerdict>, Indeterminate> {
        match self {}
    }

    #[allow(private_interfaces)]
    fn root(
        self,
        _plane: &Surface<T>,
        _carrier: &std::sync::Arc<NurbsCurve3<T>>,
        _sought: Sought<'_, T>,
        _band: Band,
    ) -> Result<Result<SplineRoot<T>, CornerVerdict<T>>, Indeterminate> {
        match self {}
    }
}

/// **The marches a derived edge's section is read through**, each where
/// the operation's scalar has it: a spline wall's ([`SectionLaneOf`])
/// and the section value's general rung ([`geom_brep::SsiLaneOf`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SectionMarches<'p, T: Real, S, M> {
    /// The spline walls' section lane ([`crate::AtRestPolicy::section_lane`]).
    pub(crate) walls: Option<S>,
    /// The general rung's march ([`crate::AtRestPolicy::ssi_lane`]).
    pub(crate) general: Option<M>,
    /// The operation's marched sections, each read once.
    pub(crate) pairs: Option<&'p PairSections<T>>,
}

/// The marches the scalar `T` has, reading into `pairs`.
pub(crate) fn section_marches<T: crate::props::AtRestPolicy>(
    pairs: &PairSections<T>,
) -> SectionMarches<'_, T, T::SectionLane, T::SsiLane> {
    SectionMarches {
        walls: T::section_lane(),
        general: T::ssi_lane(),
        pairs: Some(pairs),
    }
}

/// **One operation's marched sections**: a slot per pair of surfaces with
/// more than one edge the operation moves, holding the pair's section once
/// it is marched, so a loop cut into edges is marched once and each edge
/// picks its component. Built and dropped by the operation's own frame, as
/// [`WallCharts`] is, and keyed as it is by structure alone: the two old
/// surface keys, in either order.
#[derive(Debug, Default)]
pub(crate) struct PairSections<T: Real> {
    slots: BTreeMap<(SurfaceKey, SurfaceKey), PairSection<T>>,
}

impl<T: Real> PairSections<T> {
    /// Empty slots for the pairs that more than one of `edges` stands on,
    /// each edge given by its two surfaces.
    pub(crate) fn new(edges: impl IntoIterator<Item = [SurfaceKey; 2]>) -> Self {
        let mut counts: BTreeMap<_, u32> = BTreeMap::new();
        for [a, b] in edges {
            *counts.entry((a.min(b), a.max(b))).or_default() += 1;
        }
        let empty = |key| {
            let marched = OnceCell::new();
            (key, PairSection { marched })
        };
        let shared = counts.into_iter().filter(|&(_, edges)| edges > 1);
        Self {
            slots: shared.map(|(key, _)| empty(key)).collect(),
        }
    }

    /// The slot of the pair of `a` and `b`.
    pub(crate) fn of(&self, a: SurfaceKey, b: SurfaceKey) -> Option<&PairSection<T>> {
        self.slots.get(&(a.min(b), a.max(b)))
    }
}

/// **A pair's section, marched once** ([`PairSections`]), over a ball that
/// holds the whole of it: that of the pair's section
/// ([`geom_brep::pair_section::whole_section_ball`]), or of the wall it is
/// read on. A section read near one edge is not put here.
#[derive(Debug)]
pub(crate) struct PairSection<T: Real> {
    marched: OnceCell<Marched<T>>,
}

#[cfg(test)]
impl<T: Decide> PairSection<T> {
    /// The components of the section marched into the slot, if one was.
    pub(crate) fn components(&self) -> Option<&[geom_brep::CarriedComponent<T>]> {
        let carried = self.marched.get()?.as_ref().ok()?.as_ref().ok()?;
        Some(carried.components())
    }
}

/// What the march of a pair's section gave ([`march_pair`]).
type Marched<T> = Result<Result<geom_brep::CarriedSection<T>, SectionVerdict>, Indeterminate>;

/// `value` metres decided zero at `band`.
fn zero_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    value: T,
    band: Band,
) -> Result<bool, N::Escalation> {
    Ok(matches!(decide(name, Margin::of(value), band)?, Sign::Zero))
}

/// **Whether the held surface is carried onto itself by the move** of
/// `moved` — the decided shortcut under which the moved surface's
/// rigid image of an edge between them is their section, and a moved
/// corner whose every held surface holds is the transported point.
/// Each angle is levered by the move's own length `|d|`: what a wrong
/// shortcut costs is the transported edge standing `|d|·θ` off the held
/// surface, so the shortcut is taken exactly where that is within the
/// band. One lever, so the edge and its corners decide alike.
///
/// A hold is a route, not a claim about the body: where it is not
/// decided (in the band, which a move of about the band's own size puts
/// every levered angle in), the edge takes the section route, which is
/// exact whatever the hold would have said.
///
/// `Some` of the Zero it holds on, which the transported edge and corner
/// rest on: off it they are the section instead.
///
/// Per kind of move: a plane translates along its normal, held by a
/// plane containing that normal, a cylinder along it, or a spline wall
/// that is a translation surface along it; a cylinder's radius change
/// moves each point radially, held by a plane across the axis or one
/// containing it; a sphere's is a homothety about its centre, held by a
/// plane through the centre; a cone's and a torus's move each point in
/// its meridian plane, held by a plane containing the axis, and the
/// torus's also by its equatorial plane. A spline or fitted chart
/// moves each point along its own normal, so it is held along a
/// boundary `row` of its net by a plane containing that normal at
/// every point of the row ([`normal_in_plane_along`]); with no row
/// named (a corner), or beside anything but a plane, it does not hold.
/// Nothing else holds.
pub(crate) fn holds_the_move<T: Decide>(
    moved: &Surface<T>,
    held: &Surface<T>,
    row: Option<(ChartAxis, T)>,
    d: T,
    band: Band,
) -> Option<MarginDiag> {
    let zero_as = |name, value| held_zero_as(name, value, band);
    let reach = d.abs();
    let across = |a: Vec3<T>, b: Vec3<T>| a.cross(b).norm() * reach;
    let through = |q: Point3<T>, m: Vec3<T>, p: Point3<T>| (q - p).dot(m);
    match (moved, held) {
        (
            Surface::Plane {
                frame: plane_frame_2,
                ..
            },
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let normal = plane_frame_2.axis();
            let m = plane_frame.axis();
            zero_as(OffsetDeriveRead::PlanePlane, normal.dot(m) * reach)
        }
        (
            Surface::Plane {
                frame: plane_frame, ..
            },
            Surface::Cylinder {
                frame: cylinder_frame,
                ..
            },
        ) => {
            let normal = plane_frame.axis();
            let axis = cylinder_frame.axis();
            zero_as(OffsetDeriveRead::PlaneCylinder, across(normal, axis))
        }
        (
            Surface::Plane {
                frame: plane_frame, ..
            },
            Surface::Nurbs(wall),
        ) => {
            let normal = plane_frame.axis();
            translates_along(wall, normal, reach, band)
        }
        (
            Surface::Cylinder {
                frame: cylinder_frame,
                ..
            },
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let (origin, axis) = (cylinder_frame.origin(), cylinder_frame.axis());
            let (q, m) = (plane_frame.origin(), plane_frame.axis());
            zero_as(OffsetDeriveRead::CylinderAcross, across(m, axis)).or_else(|| {
                let along = zero_as(OffsetDeriveRead::CylinderAlong, m.dot(axis) * reach)?;
                Some(along.jointly(zero_as(
                    OffsetDeriveRead::CylinderAxis,
                    through(q, m, origin),
                )?))
            })
        }
        (
            Surface::Sphere {
                frame: sphere_frame,
                ..
            },
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let center = sphere_frame.origin();
            let (q, m) = (plane_frame.origin(), plane_frame.axis());
            zero_as(OffsetDeriveRead::SphereCentre, through(q, m, center))
        }
        (
            Surface::Cone(cone),
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let (apex, axis) = (cone.apex(), cone.axis());
            let (q, m) = (plane_frame.origin(), plane_frame.axis());
            let along = zero_as(OffsetDeriveRead::ConeAlong, m.dot(axis) * reach)?;
            Some(along.jointly(zero_as(OffsetDeriveRead::ConeAxis, through(q, m, apex))?))
        }
        (
            Surface::Torus {
                frame: torus_frame, ..
            },
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let (center, axis) = (torus_frame.origin(), torus_frame.axis());
            let (q, m) = (plane_frame.origin(), plane_frame.axis());
            let centre = zero_as(OffsetDeriveRead::TorusCentre, through(q, m, center))?;
            let square = zero_as(OffsetDeriveRead::TorusAlong, m.dot(axis) * reach)
                .or_else(|| zero_as(OffsetDeriveRead::TorusAcross, across(m, axis)))?;
            Some(centre.jointly(square))
        }
        (
            Surface::Nurbs(_) | Surface::Approx(_),
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let m = plane_frame.axis();
            match (moved.spline_chart(), row) {
                (Some(net), Some((axis, at))) => {
                    normal_in_plane_along(net, axis, at, m, reach, band)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether the plane of normal `m` contains `net`'s normal at every
/// point of its boundary row `axis = at`.
///
/// At a clamped end the cross-row derivative is
/// `S_a = k·Σⱼ Nⱼ·wⱼ·(P₁ⱼ − P₀ⱼ) / W` when the first two rows' weights
/// agree pointwise, so where every step `P₁ⱼ − P₀ⱼ` is along `m` and
/// they all point ONE way along it the derivative is too, and the
/// normal `S_u × S_v`, across it, lies in the plane. Steps pointing
/// both ways can cancel in the sum, leaving whatever their small
/// leans off `m` add up to as the derivative, so a row whose steps'
/// senses disagree, or any one of them is undecided, does not hold.
/// Sufficient, not necessary: a cross-row derivative leaning along the
/// row also leaves the normal in the plane, and answers false here,
/// which routes the edge to its section. Each step's direction off `m`
/// is levered by the move, as every hold is.
fn normal_in_plane_along<T: Decide>(
    net: &NurbsSurface<T>,
    axis: ChartAxis,
    at: T,
    m: Vec3<T>,
    reach: T,
    band: Band,
) -> Option<MarginDiag> {
    // A `v` column of the chart is a `u` row of its transpose.
    let transposed;
    let net = match axis {
        ChartAxis::U => net,
        ChartAxis::V => {
            transposed = net.transposed();
            &transposed
        }
    };
    let zero_as = |name, value| held_zero_as(name, value, band);
    let (nu, nv) = net.control_counts();
    if nu < 2 {
        return None;
    }
    let (a0, a1) = net.knot_values_u().domain();
    // The boundary row and the one next in from it.
    let (at_end, first, second) = match zero_as(OffsetDeriveRead::RowAtStart, at - a0) {
        Some(zero) => (zero, 0, 1),
        None => (
            zero_as(OffsetDeriveRead::RowAtEnd, at - a1)?,
            nu - 1,
            nu - 2,
        ),
    };
    let row = |r: usize| r * nv..(r + 1) * nv;
    // The two rows' weights are one, place by place.
    let one_row = net.weights_constant().u
        || (net.point_weights()).is_some_and(|w| w[row(first)] == w[row(second)]);
    if !one_row {
        return None;
    }
    let ctl = net.control();
    let mut sense = None;
    ctl[row(first)]
        .iter()
        .zip(&ctl[row(second)])
        .try_fold(at_end, |zero, (p0, p1)| {
            let step = *p1 - *p0;
            let length = step.norm();
            if zero_as(OffsetDeriveRead::RowStep, length).is_some() {
                return None;
            }
            let along = zero_as(
                OffsetDeriveRead::RowDirection,
                step.cross(m).norm() * reach / length,
            )?;
            match decide(OffsetDeriveRead::RowSense, Margin::of(step.dot(m)), band) {
                Ok(s @ (Sign::Positive | Sign::Negative)) => *sense.get_or_insert(s) == s,
                _ => false,
            }
            .then(|| zero.jointly(along))
        })
}

/// Whether `wall` is a translation surface along `n`:
/// `S(u, v) = C(u) + f(v)·n` (or the same with the parameters
/// exchanged), read off its net — every column's offsets from its first
/// point are one list, parallel to `n`, and the weights do not vary
/// along it.
fn translates_along<T: Decide>(
    wall: &NurbsSurface<T>,
    n: Vec3<T>,
    reach: T,
    band: Band,
) -> Option<MarginDiag> {
    let zero_as = |name, value| held_zero_as(name, value, band);
    let (nu, nv) = wall.control_counts();
    let ctl = wall.control();
    // `at(i, j)` reads the net with `j` the axis the translation runs.
    let along = |at: &dyn Fn(usize, usize) -> usize, (ni, nj): (usize, usize)| {
        let mut zero: Option<MarginDiag> = None;
        for i in 0..ni {
            // `j = 0` is each column's own origin: no step to read.
            for j in 1..nj {
                let step = ctl[at(i, j)] - ctl[at(i, 0)];
                let first = ctl[at(0, j)] - ctl[at(0, 0)];
                // The step's direction off `n`, levered by the move.
                let off = step.cross(n).norm() * reach / step.norm();
                let one_list = zero_as(OffsetDeriveRead::WallStep, (step - first).norm())?;
                let here = one_list.jointly(zero_as(OffsetDeriveRead::WallDirection, off)?);
                zero = Some(zero.map_or(here, |zero| zero.jointly(here)));
            }
        }
        zero
    };
    let constant = wall.weights_constant();
    let by_v = || along(&|i, j| i * nv + j, (nu, nv));
    let by_u = || along(&|i, j| j * nv + i, (nv, nu));
    (constant.v.then(by_v).flatten()).or_else(|| constant.u.then(by_u).flatten())
}

/// `value` metres decided zero at `band`, for a hold: anything short
/// of a decided zero, an undecided margin included, does not hold
/// ([`holds_the_move`]).
fn held_zero_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    value: T,
    band: Band,
) -> Option<MarginDiag> {
    decide_reported(name, Margin::of(value), band)
        .ok()?
        .at_zero()
}

/// `candidate` run with `old`, or reversed: the section's sense is the
/// old carrier's at its middle, read where `candidate` passes nearest.
fn running_with<T: Decide>(
    candidate: Curve3<T>,
    old: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<Result<Curve3<T>, SectionVerdict>, Indeterminate> {
    let half = geom::mid_param(t0, t1);
    let (mid, tangent) = old.ders1(half);
    let Some(at) = candidate.param_near(mid, T::zero()) else {
        return Ok(Err(SectionVerdict::Unsupported {
            what: "a closed-form section whose carrier has no closed-form parameter",
        }));
    };
    let along = candidate.deriv(at);
    let cosine = along.dot(tangent) / (along.norm() * tangent.norm());
    Ok(
        match decide(OffsetDeriveRead::SectionSense, Margin::of(cosine), band)
            .map_err(Escalation::erased)?
        {
            Sign::Positive => Ok(candidate),
            Sign::Negative => Ok(candidate.reversed()),
            Sign::Zero => Err(SectionVerdict::Unsupported {
                what: "the section crosses the old edge rather than running along it",
            }),
        },
    )
}

/// **One closed-form carrier of a section**, and the span of it the
/// section is: `None` for the whole curve. Two arcs of one curve between
/// nodes are two branches on one carrier, told apart only by their spans.
type Branch<T> = (Curve3<T>, Option<(T, T)>);

/// A branch and an upper bound on how far it stands from the point ranked
/// by: the distance to one point of it.
type Reached<T> = (Branch<T>, T);

/// Why neither of two branches is shown nearer ([`nearer`]).
enum Unranked {
    /// A reading the band leaves undecided.
    Read(Indeterminate),
    /// Each may come as near as the other is known to, by decided readings,
    /// or a reading could not run.
    Unshown,
}

/// How many times [`nearer`] reads its two branches: the second time, the
/// farther is held to where it was seen to come near.
// work-bound: cap — neither is shown nearer, which refuses as `SectionVerdict::BranchUnfound`
const NEARER_READS: usize = 2;

/// **Which of two branches passes nearer `mid`**, `Negative` the first: the
/// one known to come within a distance that the other stays past
/// ([`Curve3::clear_by_or`], over the other's whole run). So nothing rests on
/// the distance being a least one, nor on a foot found: a search begun on an
/// oval's axis of symmetry can stop at its farthest point, which bounds that
/// oval's distance badly and says nothing against the other. Where the other
/// is not shown past the distance, the place it was seen to come near bounds
/// it better, and the two are read once more.
fn nearer<T: geom::StoresFoot>(
    mid: Point3<T>,
    (a, b): (&Reached<T>, &Reached<T>),
    band: Band,
) -> Result<Sign, Unranked> {
    let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
    let mut within = [a.1, b.1];
    let mut unshown = Unranked::Unshown;
    // What the walks left open: a member may stop where the box went on, and
    // refuse, so an answer leaves it.
    let mut open = Wanting::default();
    let answer = |sign, open: Wanting| {
        if open.may_settle() {
            let _ = open.rests();
        }
        Ok(sign)
    };
    for _ in 0..NEARER_READS {
        let sign = decide(
            OffsetDeriveRead::SectionBranch,
            Margin::of(within[0] - within[1]),
            band,
        )
        .map_err(|e| Unranked::Read(e.erased()))?;
        let (near, far, other) = match sign {
            Sign::Zero => return answer(sign, open),
            Sign::Negative => (0, 1, b),
            Sign::Positive => (1, 0, a),
        };
        let (carrier, span) = &other.0;
        let gap = |t: T| (mid - carrier.eval(t)).norm();
        let hold = span.map(|(t0, t1)| (t0.min(t1), t0.max(t1)));
        let (read, left) = Wanting::reading(
            "the branch is shown past the distance, or the refusal says what it rests on",
            || {
                carrier.clear_by_or(mid, *span, within[near], band, |t| {
                    carrier
                        .seek_foot(mid, t, hold, band, reach)
                        .map_or_else(|_| gap(t), |place| place.read_by(|t, _| gap(t)))
                })
            },
        );
        open = open.then(left);
        unshown = match read {
            Ok((geom::Clearance::Clear, _)) => return answer(sign, open),
            Ok((geom::Clearance::Near(read), closer)) => {
                if let Some(closer) = closer {
                    within[far] = within[far].min(closer);
                }
                read.map_or_else(Unranked::Read, |_| Unranked::Unshown)
            }
            Err(refusal) => refusal
                .escalation()
                .map_or(Unranked::Unshown, Unranked::Read),
        };
    }
    Err(unshown)
}

/// Of `candidates`, the carrier of the branch shown to pass nearest the old
/// carrier's middle ([`shown_nearest`]). A branch over a span is measured on
/// that span.
fn nearest<T: geom::StoresFoot>(
    candidates: Vec<Branch<T>>,
    old: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<Result<Curve3<T>, SectionVerdict>, Indeterminate> {
    let mid = old.mid_point(t0, t1);
    // The gap at the foot ([`Curve3::foot`]): the unit-coordinate angle
    // alone reads an ellipse's point up to `(1 + a/b)` times farther off. A
    // carrier with no closed-form parameter is refused.
    let within = |(c, span): &Branch<T>| {
        c.param_near(mid, T::zero()).map(|t| match *span {
            None => c.foot(mid, t, band).gap(),
            // A line's or a circle's foot runs on past the span.
            Some(span) => c
                .distance_within(mid, span)
                .unwrap_or_else(|| c.foot_within(mid, span, t, band).gap()),
        })
    };
    let mut reached = Vec::with_capacity(candidates.len());
    for branch in candidates {
        let Some(within) = within(&branch) else {
            return Ok(Err(SectionVerdict::Unsupported {
                what: "a closed-form section whose carrier has no closed-form parameter",
            }));
        };
        reached.push((branch, within));
    }
    let best = shown_nearest(mid, reached.into_iter().map(|r| (r, ())).collect(), band)?;
    Ok(best.map(|(((carrier, _), _), ())| carrier))
}

/// **The one of `reached` shown to pass nearest `mid`**, with what the
/// caller reads of it, free of nothing ([`argmin_decided`]): the pick of a
/// section's branch, closed ([`nearest`]) or marched ([`continuing_at`]).
/// Which of two is nearer is one question
/// (`OffsetDeriveRead::SectionNearer`, [`nearer`]).
/// None is [`SectionVerdict::NoBranch`]; two left in contention refuse, a
/// decided tie as [`SectionVerdict::BranchesTied`], an in-band pair on its
/// margin, and two of which neither is shown nearer as
/// [`SectionVerdict::BranchUnfound`].
fn shown_nearest<T: geom::StoresFoot, X>(
    mid: Point3<T>,
    reached: Vec<(Reached<T>, X)>,
    band: Band,
) -> Result<Result<(Reached<T>, X), SectionVerdict>, Indeterminate> {
    let cmp = |a: &(Reached<T>, X), b: &(Reached<T>, X)| {
        geom_core::k_stats::ask(
            OffsetDeriveRead::SectionNearer,
            || nearer(mid, (&a.0, &b.0), band).map(Answered::<Sign, ()>::bare),
            |why| match why {
                Unranked::Read(diag) => AttemptEnd::Undecided(*diag),
                Unranked::Unshown => AttemptEnd::Unsettled,
            },
        )
        .map(|read| read.answer)
        .map_err(|refused| match refused {
            Unranked::Read(diag) => Undecided::of(diag).map(Unranked::Read),
            // A third branch nearer than both settles it.
            Unranked::Unshown => Undecided::InBand(Unranked::Unshown),
        })
    };
    match argmin_decided(reached, cmp, FreeOf::Nothing) {
        Ok(best) => Ok(best.ok_or(SectionVerdict::NoBranch)),
        Err(unpicked) => match unpicked.carried() {
            Ok(Unranked::Read(diag)) => Err(diag),
            Ok(Unranked::Unshown) => Ok(Err(SectionVerdict::BranchUnfound)),
            Err(Uncarried::Tied(_)) => Ok(Err(SectionVerdict::BranchesTied)),
            // Each sign shown is true of the two distances, which rank in
            // no cycle.
            Err(Uncarried::Cyclic) => unreachable!("a branch's distance ranks in no cycle"),
        },
    }
}

/// **The closed-form section** of the moved analytic surface `new` and
/// the held analytic surface `held`, nearest the old carrier on
/// `[t0, t1]` and running with it: a closed form the section reading
/// states, through the section value ([`geom_brep::pair_section()`], over
/// the ball about `region`) or, where the value reads the pair elsewhere,
/// through the door it names ([`geom_brep::ClosedDoor::read`], across the
/// old edge, [`geom_brep::DoorReach::Edge`]). A section that is no closed
/// form's refuses as [`SectionVerdict::Value`]. Two planes' line is
/// placed at the old carrier's middle.
///
/// `extent` is the old edge's extent from below
/// ([`geom_brep::edge_extent_inf`]), read where a Positive is acted on
/// (the plane pair's crossing); the coaxial cone × sphere and cone ×
/// torus doors take both bounds ([`geom_brep::LeverBounds`]) and act only
/// where they agree. A coaxial cone × cylinder's circles are the value's,
/// its pose read at `region`'s ball from the apex. Plane × cone is read
/// at `region` from the apex and taken as its closed form states it
/// ([`plane_cone_carriers`]).
pub(crate) fn section_closed<'r, T: geom::StoresFoot>(
    new: &Surface<T>,
    held: &Surface<T>,
    (old, span): (&Curve3<T>, (T, T)),
    over: impl Into<SectionOver<'r, T>>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<Result<Curve3<T>, SectionVerdict>, Indeterminate> {
    let candidates = match closed_candidates(new, held, old, span, over.into(), extent, band) {
        Ok(Ok(candidates)) => candidates,
        Ok(Err(verdict)) => return Ok(Err(verdict)),
        Err(geom_brep::SectionError::Escalated(margin)) => return Err(margin.reading()),
        Err(geom_brep::SectionError::RoutesToGeneralRung { .. }) => {
            return Ok(Err(SectionVerdict::Value(ValueAnswer::GeneralRung)));
        }
        Err(e) => return Ok(Err(SectionVerdict::Closed(e))),
    };
    let chosen = match nearest(candidates, old, span, band)? {
        Ok(c) => c,
        Err(v) => return Ok(Err(v)),
    };
    running_with(chosen, old, span, band)
}

/// Each of `carriers` as the branch it is on its whole.
fn whole<T: Real>(carriers: Vec<Curve3<T>>) -> Vec<Branch<T>> {
    carriers.into_iter().map(|c| (c, None)).collect()
}

/// The closed-form branches [`section_closed`] picks among, or the
/// verdict naming why the pair holds none it can carry.
fn closed_candidates<T: Decide>(
    new: &Surface<T>,
    held: &Surface<T>,
    old: &Curve3<T>,
    span: (T, T),
    SectionOver { region, domain }: SectionOver<'_, T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<Result<Vec<Branch<T>>, SectionVerdict>, geom_brep::SectionError> {
    use geom_brep::intersect as c5;
    use geom_brep::{ClosedDoor, ClosedSection, SectionRead};
    // `region` is the ball the moved edge can occupy (`replace_face`'s
    // `moved_region`), which plane × cone reads its pose over. A line
    // pair through a cone's apex is read again over the new edge's span
    // once its ends are known (`replace_face`'s `pair_over_its_span`).
    let lever = geom_brep::LeverBounds::Between {
        below: extent,
        above: geom_brep::edge_extent_sup(old, span.0, span.1),
    };
    // Plane × cone is read at `region` levered from the apex, as
    // `route_pose` reads it, not over the value's ball of it.
    match (new.kind(), held.kind()) {
        (geom::SurfaceKind::Plane, geom::SurfaceKind::Cone) => {
            return c5::plane_cone_section(new, held, region, band)
                .map(|section| plane_cone_carriers(&section).map(whole));
        }
        (geom::SurfaceKind::Cone, geom::SurfaceKind::Plane) => {
            return c5::plane_cone_section(held, new, region, band)
                .map(|section| plane_cone_carriers(&section).map(whole));
        }
        _ => {}
    }
    let door = match geom_brep::pair_section_listed(
        new,
        held,
        (region.ball(), domain),
        None::<geom_core::NoLane>,
        band,
    )? {
        SectionRead::Built(section) => return Ok(listed(&section)),
        SectionRead::Elsewhere(ClosedDoor::Unclassified { why, .. }) => {
            return Ok(Err(SectionVerdict::Unclassified {
                kinds: (new.kind(), held.kind()),
                why,
            }));
        }
        // No closed form restates an edge on two cones of one aperture on
        // parallel axes: the value lists their conic for the Boolean only.
        SectionRead::Elsewhere(ClosedDoor::ConeConeParallel) => {
            return Ok(Err(SectionVerdict::Unclassified {
                kinds: (new.kind(), held.kind()),
                why: geom_brep::pair_section::cones::CONES_PARALLEL,
            }));
        }
        SectionRead::Elsewhere(door) => door,
    };
    let reach = geom_brep::DoorReach::Edge {
        lever,
        at: old.mid_point(span.0, span.1),
    };
    Ok(match door.read(new, held, reach, band)? {
        ClosedSection::PlanePlane(c5::PlanePlaneSection::Line(line)) => Ok(whole(vec![line])),
        ClosedSection::PlanePlane(c5::PlanePlaneSection::Parallel) => {
            Err(SectionVerdict::Unsupported {
                what: "the two planes are parallel",
            })
        }
        ClosedSection::ConeSphere(section) => match section {
            c5::ConeSphereSection::CoaxialCircles(circles) => Ok(whole(circles)),
            c5::ConeSphereSection::TangentCircle(_) => Err(SectionVerdict::Tangent),
            c5::ConeSphereSection::Empty => Err(SectionVerdict::NoBranch),
        },
        ClosedSection::ConeTorus(section) => {
            match (section.crossing.is_empty(), section.tangent.is_empty()) {
                (false, true) => Ok(whole(section.crossing)),
                (true, true) => Err(SectionVerdict::NoBranch),
                // A tangency beside or instead of a crossing: the build's
                // tangent lane reads which the edge is, not this one.
                (_, false) => Err(SectionVerdict::Tangent),
            }
        }
    })
}

/// **The carriers a plane × cone pose's closed form states**: the two
/// generators through the apex, each once, or the conic loop; a tangent
/// generator is [`SectionVerdict::Tangent`], the apex alone
/// [`SectionVerdict::NoBranch`], and a parabola or a hyperbola
/// [`SectionVerdict::OpenConic`].
fn plane_cone_carriers<T: Real>(
    section: &geom_brep::PlaneConeSection<T>,
) -> Result<Vec<Curve3<T>>, SectionVerdict> {
    use geom_brep::PlaneConeSection as Pk;
    match section {
        Pk::ApexLinePair { l1, l2 } => Ok(vec![l1.clone(), l2.clone()]),
        Pk::AxisNormalCircle(c) | Pk::TiltedEllipse(c) => Ok(vec![c.clone()]),
        Pk::ApexTangentLine(_) => Err(SectionVerdict::Tangent),
        Pk::ApexPoint(_) => Err(SectionVerdict::NoBranch),
        Pk::OpenConic(section) => Err(SectionVerdict::OpenConic {
            conic: section.conic(),
        }),
    }
}

/// **The branches a built section lists**: every component a closed
/// form states, whole or over a span. A section with a component it does
/// not state in closed form holds none this lane can carry, wherever that
/// component lies, since no closed-form distance to it ranks it against
/// the rest: a tangency is [`SectionVerdict::Tangent`], no component
/// [`SectionVerdict::NoBranch`], and any other the value's answer
/// ([`ValueAnswer`]).
fn listed<T: Decide>(
    section: &geom_brep::PairSection<T>,
) -> Result<Vec<Branch<T>>, SectionVerdict> {
    use geom_brep::{ClassCarrier, NoCarrier};
    let answer = |a| SectionVerdict::Value(a);
    let components = section.counted().ok_or(answer(ValueAnswer::GeneralRung))?;
    let mut branches = Vec::with_capacity(components.len());
    for component in components {
        match &component.carrier {
            ClassCarrier::Closed(curve) => branches.push((curve.clone(), None)),
            ClassCarrier::Span { curve, span } => branches.push((curve.clone(), Some(*span))),
            ClassCarrier::General | ClassCarrier::Fitted(_) => {
                return Err(answer(ValueAnswer::GeneralRung));
            }
            ClassCarrier::Tangent(_) | ClassCarrier::Unminted(NoCarrier::Tangent) => {
                return Err(SectionVerdict::Tangent);
            }
            &ClassCarrier::Unminted(why) => return Err(answer(ValueAnswer::Unminted(why))),
            ClassCarrier::ArcRefused { conic, .. } => {
                return Err(answer(ValueAnswer::Unminted(NoCarrier::of_open_conic(
                    *conic,
                ))));
            }
        }
    }
    if branches.is_empty() {
        return Err(SectionVerdict::NoBranch);
    }
    let resting = |(curve, span)| (on_its_class(section, curve), span);
    Ok(branches.into_iter().map(resting).collect())
}

/// `form`, a number of `section`'s, naming the coincidences that put the
/// pair in the class that states it: the value hands them to its reader
/// ([`geom_brep::PairSection::coincidences`]), and an offset records none.
fn on_its_class<T: Decide, X: geom_core::scalar_map::MapScalar<T, At<T> = X>>(
    section: &geom_brep::PairSection<T>,
    form: X,
) -> X {
    section.coincidences().fold(form, |form, (_, zero)| {
        geom_core::scalar_map::resting_on(&form, zero)
    })
}

/// **The node of the two surfaces' section nearest `p`**: a point where
/// they are tangent and its arcs cross ([`geom_brep::PairSection::nodes`]),
/// the section read over the ball `region`. `None` where it lists none;
/// two in contention refuse as [`nearest`]'s branches do.
pub(crate) fn node_near<T: Decide>(
    (a, b): (&Surface<T>, &Surface<T>),
    region: geom_brep::ExtentBall<T>,
    p: Point3<T>,
    band: Band,
) -> Result<Result<Option<Point3<T>>, SectionVerdict>, Indeterminate> {
    let read = geom_brep::pair_section(a, b, Some(region), None::<geom_core::NoLane>, band);
    let section = match read {
        Ok(geom_brep::SectionRead::Built(section)) => section,
        Ok(geom_brep::SectionRead::Elsewhere(_)) => return Ok(Ok(None)),
        Err(geom_brep::SectionError::Escalated(margin)) => return Err(margin.reading()),
        Err(e) => return Ok(Err(SectionVerdict::Closed(e))),
    };
    let reached: Vec<(Point3<T>, T)> = section
        .nodes()
        .iter()
        .map(|n| (n.point, n.point.distance(p)))
        .collect();
    let cmp = |x: &(Point3<T>, T), y: &(Point3<T>, T)| {
        decide(OffsetDeriveRead::SectionBranch, Margin::of(x.1 - y.1), band)
            .map_err(|e| Undecided::of(e.erased()))
    };
    match argmin_decided(reached, cmp, FreeOf::Nothing) {
        Ok(best) => Ok(Ok(best.map(|(point, _)| on_its_class(&section, point)))),
        Err(unpicked) => match unpicked.carried() {
            Ok(diag) => Err(diag),
            Err(Uncarried::Tied(_)) => Ok(Err(SectionVerdict::BranchesTied)),
            Err(Uncarried::Cyclic) => unreachable!("a node's distance ranks in no cycle"),
        },
    }
}

/// The steps an old edge's span is walked in when it is read onto a
/// marched carrier ([`feet_of_span`]): each well short of the half turn a
/// loop's parameter ties at.
// work-bound: unspendable — every step is taken, and which lap the span ends on is read off them
const SPAN_STEPS: u32 = 8;

/// **The component of the section that continues the old edge**, run
/// with it, and the parameters its ends' feet stand at: the section value
/// of the two moved analytic surfaces ([`march_pair`]), its closed forms
/// among its components: a marched section's, or a plane and a cone's open
/// conic, whose arcs over the ball need no march.
///
/// **It is read once for all the pair's edges**, into `pair`, where
/// `region` holds the whole section: it is then the same for each of them.
/// Without a slot it is read over `region` for this edge alone.
///
/// The pick is read at the old edge's quarter points, not at its middle
/// alone, and every one must name the same component
/// ([`SectionVerdict::BranchesPart`]). At each it is the component shown
/// nearest over its whole run ([`shown_nearest`]), and it is run the way
/// the old edge turns about the surfaces, by the cross product of their
/// normals, which an offset keeps. One whose way is not read refuses where
/// it is that nearest one: where it stands farther, its way is no matter.
///
/// Which way a marched component runs at its nearest place says nothing
/// against it: a thin loop can slide past itself, and that place is then on
/// its flank, or on the side that runs back. A plane and a cone's open conic
/// has no such side. A hyperbola's two branches are on the two nappes and
/// run opposite ways, and the other nappe's can stand nearer than the
/// edge's own, so there a component is passed over that does not run with
/// the old edge. A cylinder near a cone's tip is not asked for that: in the
/// poses run with the cylinder moved alone past the tip, no edge took the other
/// nappe's component. The move refused at a corner (`CornerSection`), at an edge
/// (`EdgeSection`) or for the tip (`ApexInsideFace`), or gave the right body.
/// No component left is [`SectionVerdict::NoBranch`]. How
/// far one may stand is the bound of the edge's own ball: it is the old
/// edge's, inflated by how far the section may slide (`replace_face`'s
/// `moved_region`), and the moved edge is held inside it (`replace_face`'s
/// `inside_its_reading`).
///
/// A surface with no implicit form has neither normal nor residual here,
/// and its section is refused as the value's answer
/// ([`ValueAnswer::GeneralRung`]).
fn section_components<T: geom_brep::ScalarLanes>(
    (march, pair): (
        Option<impl geom_brep::SsiLaneOf<T>>,
        Option<&PairSection<T>>,
    ),
    walls: (&Surface<T>, &Surface<T>),
    seed: (&Curve3<T>, (T, T)),
    region: &geom_brep::Reach<T>,
    band: Band,
) -> Result<Result<Sectioned<T>, SectionVerdict>, Indeterminate> {
    let picked = |marched: &Marched<T>| match marched {
        Ok(Ok(carried)) => continuing(carried, walls, seed, band),
        Ok(Err(verdict)) => Ok(Err(verdict.clone())),
        Err(diag) => Err(*diag),
    };
    let marched = || march_pair(march, walls, region.ball(), band);
    match pair {
        Some(pair) => picked(pair.marched.get_or_init(marched)),
        None => picked(&marched()),
    }
}

/// **The section of the moved analytic surfaces `new` and `held` read over
/// `ball`**, carried whole ([`geom_brep::PairSection::carry`]).
fn march_pair<T: geom_brep::ScalarLanes>(
    march: Option<impl geom_brep::SsiLaneOf<T>>,
    (new, held): (&Surface<T>, &Surface<T>),
    ball: geom_brep::ExtentBall<T>,
    band: Band,
) -> Marched<T> {
    let unserved = || SectionVerdict::Value(ValueAnswer::GeneralRung);
    if !geom_brep::is_analytic(new) || !geom_brep::is_analytic(held) {
        return Ok(Err(unserved()));
    }
    let read = geom_brep::pair_section(new, held, Some(ball), march, band);
    let section = match read {
        Ok(geom_brep::SectionRead::Built(section)) => section,
        Ok(geom_brep::SectionRead::Elsewhere(_)) => return Ok(Err(unserved())),
        Err(geom_brep::SectionError::Escalated(margin)) => return Err(margin.reading()),
        Err(e) => return Ok(Err(SectionVerdict::Closed(e))),
    };
    match section.carry(march, band) {
        Ok(carried) => Ok(Ok(carried)),
        Err(geom_brep::CarryError::Escalated(margin)) => Err(margin.reading()),
        Err(e) => Ok(Err(SectionVerdict::Carry(e))),
    }
}

/// **The component of `carried` that continues the old edge**
/// ([`section_components`] states the rule).
///
/// The section can hold another loop than the edge's own, as a through
/// hole's far mouth, and that one is never left alone to be picked. Two
/// cylinders, round or elliptic: a ruling of the one that meets the other
/// enters it and leaves it, so there are two loops where every ruling meets
/// it, and otherwise the two are one, or none. A cone's mouth can go alone,
/// where its tip comes inside the other wall, and its face's window then
/// refuses first (`ReplaceFaceError::ApexWindow`).
fn continuing<T: geom::StoresFoot>(
    carried: &geom_brep::CarriedSection<T>,
    walls: (&Surface<T>, &Surface<T>),
    (old, span): (&Curve3<T>, (T, T)),
    band: Band,
) -> Result<Result<Sectioned<T>, SectionVerdict>, Indeterminate> {
    let components = carried.components();
    let quarter = (span.1 - span.0) / T::from_f64(4.0);
    let mut picked: Option<(usize, bool)> = None;
    for k in 1..4 {
        let at = old.ders1(span.0 + quarter * T::integer(k));
        // question-mark: not-a-search — every quarter point must pick alike.
        let here = match continuing_at(components, walls, at, band)? {
            Ok(here) => here,
            Err(verdict) => return Ok(Err(verdict)),
        };
        if picked.is_some_and(|before| before != here) {
            return Ok(Err(SectionVerdict::BranchesPart));
        }
        picked = Some(here);
    }
    let Some((i, back)) = picked else {
        unreachable!("the old edge has three quarter points, and each picked")
    };
    let carrier = components[i].carrier().curve().clone();
    let carrier = if back { carrier.reversed() } else { carrier };
    let over = feet_of_span(&carrier, old, span, band);
    Ok(Ok(Sectioned {
        carrier,
        iso: None,
        over: Some(over),
    }))
}

/// **The component continuing the old edge at one point** of it, `(p, d)`
/// the point and the tangent there, and whether it is run back to turn
/// about the surfaces as the old edge does: the sign of its tangent on the
/// cross product of the surfaces' normals, against the old edge's own
/// ([`section_components`] states the rule). The turn, and the sense where it
/// is asked, are read at the least of its knot spans' feet
/// ([`passes_nearest`]).
pub(crate) fn continuing_at<T: geom::StoresFoot>(
    components: &[geom_brep::CarriedComponent<T>],
    (a, b): (&Surface<T>, &Surface<T>),
    (p, d): (Point3<T>, Vec3<T>),
    band: Band,
) -> Result<Result<(usize, bool), SectionVerdict>, Indeterminate> {
    // The way the section runs at `q`: each surface's level sets are its
    // offsets, so off the moved surfaces it is the old pair's own way.
    let way = |q| {
        let normal = |s| geom_brep::implicit_gradient(s, q).normalize();
        normal(a).cross(normal(b))
    };
    let along = |v: Vec3<T>, w: Vec3<T>| v.dot(w) / (v.norm() * w.norm());
    let turn_of = |v, q| -> Result<Option<bool>, Indeterminate> {
        Ok(
            match decide(
                OffsetDeriveRead::SectionTurn,
                Margin::of(along(v, way(q))),
                band,
            )
            .map_err(Escalation::erased)?
            {
                Sign::Positive => Some(false),
                Sign::Negative => Some(true),
                Sign::Zero => None,
            },
        )
    };
    let Some(old_back) = turn_of(d, p)? else {
        return Ok(Err(SectionVerdict::Tangent));
    };
    let nappes = matches!(
        (a, b),
        (Surface::Plane { .. }, Surface::Cone(_)) | (Surface::Cone(_), Surface::Plane { .. })
    );
    let mut passing = Vec::with_capacity(components.len());
    for (component, c) in components.iter().enumerate() {
        let (t, gap) = passes_nearest(c.carrier(), c.span(), p, band);
        let (q, tangent) = c.carrier().ders1(t);
        // Whether it is run back, or `None` for a crossing beside the edge.
        let way = || -> Result<Result<Option<bool>, SectionVerdict>, Indeterminate> {
            let Some(its_back) = turn_of(tangent, q)? else {
                return Ok(Err(SectionVerdict::Tangent));
            };
            let back = its_back != old_back;
            if !nappes {
                return Ok(Ok(Some(back)));
            }
            let cosine = along(if back { -tangent } else { tangent }, d);
            // question-mark: not-a-search — it ends this component's own reading, which is kept
            // beside it, and every component is read; shown_nearest takes one from them all.
            let sense = decide(OffsetDeriveRead::SectionSense, Margin::of(cosine), band)
                .map_err(Escalation::erased)?;
            Ok(Ok((sense == Sign::Positive).then_some(back)))
        };
        let read = match way() {
            Ok(Ok(None)) => continue,
            Ok(Ok(Some(back))) => Ok(Ok((component, back))),
            Ok(Err(verdict)) => Ok(Err(verdict)),
            Err(diag) => Err(diag),
        };
        let branch = (c.carrier().curve().clone(), Some(c.span()));
        passing.push(((branch, gap), read));
    }
    match shown_nearest(p, passing, band)? {
        Ok((_, read)) => read,
        Err(verdict) => Ok(Err(verdict)),
    }
}

/// **Where `c` passes nearest `p` over `span`**, and its distance there,
/// from above: a closed form's foot, a spline's least over its knot
/// spans' feet ([`geom::Foot::least`], ledger row F32). A loop's span is a whole turn of it, wherever it starts.
pub(crate) fn passes_nearest<T: geom::StoresFoot>(
    c: &Curve3<T>,
    (lo, hi): (T, T),
    p: Point3<T>,
    band: Band,
) -> (T, T) {
    let Some(breaks) = c.knot_breaks() else {
        let near = c
            .param_near(p, geom::mid_param(lo, hi))
            .unwrap_or_else(|| unreachable!("a closed form has a closed-form parameter"));
        let foot = c.foot(p, near, band);
        #[expect(
            clippy::disallowed_methods,
            reason = "a foot's seed: a place on the carrier near the point, and any place on it will do"
        )]
        let at = foot.seed();
        return (at, foot.gap());
    };
    let least = breaks
        .windows(2)
        .map(|w| c.foot_within(p, (w[0], w[1]), geom::mid_param(w[0], w[1]), band))
        .reduce(geom::Foot::least)
        .unwrap_or_else(|| unreachable!("a spline has a knot span"));
    #[expect(
        clippy::disallowed_methods,
        reason = "a foot's seed: a place on the carrier near the point, and any place on it will do"
    )]
    let at = least.seed();
    (at, least.gap())
}

/// **The parameters of `c` under the ends of `old` over its span**: the
/// feet of points walked along the old edge, each named on a carrier that
/// repeats by the copy nearest the last, so a whole turn of the old edge
/// is a whole turn of `c`.
fn feet_of_span<T: geom::StoresFoot>(
    c: &Curve3<T>,
    old: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> (T, T) {
    let whole = match c {
        Curve3::Nurbs(net) => net.knot_values().domain(),
        Curve3::Periodic(turn) => turn.base_span_in(),
        _ => (T::zero(), T::zero()),
    };
    let foot = |t| passes_nearest(c, whole, old.eval(t), band).0;
    let start = foot(t0);
    let mut last = start;
    for k in 1..=SPAN_STEPS {
        let t = t0 + (t1 - t0) * T::share(geom_core::Share::of(k, SPAN_STEPS));
        let at = foot(t);
        last = match c.period() {
            Some(turn) => turn.near(at, last),
            None => at,
        };
    }
    (start, last)
}

/// **A plane × spline-wall section**: its carrier, and, where the
/// section is the wall's own iso ([`level_row`]), that iso's chart image
/// on the carrier's parameter.
#[derive(Clone, Debug)]
pub(crate) struct WallSection<T: Real> {
    carrier: NurbsCurve3<T>,
    iso: Option<geom_brep::Pcurve<T>>,
}

/// **A derived section** ([`section_of`]): its carrier, and the iso of
/// one of the two surfaces it is, where [`level_row`] built it. An edge
/// on such a section is that iso, known in advance, and is stated so
/// (`docs/DESIGN.md` \[edges\]). Of a straight level row the import
/// still states a line section where this states the iso: the ruling
/// reads that row as known in advance too, and the import owes it.
#[derive(Clone, Debug)]
pub(crate) struct Sectioned<T: Real> {
    pub(crate) carrier: Curve3<T>,
    pub(crate) iso: Option<SectionIso<T>>,
    /// The carrier's parameters under the old edge's ends, where the
    /// section is read off its components ([`section_components`]), whose
    /// carrier runs on past the edge.
    pub(crate) over: Option<(T, T)>,
}

/// **Where a section is read**: the region its pose is levered across, and
/// the ball it is listed over ([`geom_brep::section_domain`]), the region's
/// own unless a caller widens it.
#[derive(Clone, Copy, Debug)]
pub struct SectionOver<'a, T: Real> {
    /// The region the pose is levered across.
    pub region: &'a geom_brep::Reach<T>,
    /// The ball the section is listed over.
    pub domain: geom_brep::SectionDomain<T>,
}

impl<'a, T: Real> From<&'a geom_brep::Reach<T>> for SectionOver<'a, T> {
    fn from(region: &'a geom_brep::Reach<T>) -> Self {
        Self {
            region,
            domain: region.ball().into(),
        }
    }
}

/// The surface whose iso a section is, of the two [`section_of`] was
/// handed, and its image on the section's carrier.
#[derive(Clone, Debug)]
pub(crate) struct SectionIso<T: Real> {
    /// Whether the iso is the second surface's.
    pub(crate) on_second: bool,
    /// The iso's chart image on the carrier's parameter.
    pub(crate) image: geom_brep::Pcurve<T>,
}

/// **The section of two surfaces nearest a seed carrier, running with
/// it**: the plane × spline-wall section where one is a plane and the
/// other a spline chart, the two-wall section where both are spline
/// charts, and [`section_closed`] otherwise, or [`section_components`]
/// where the section is no whole closed form's. The seed `old` on `span`
/// picks the branch and the sense, and nothing else: the carrier is the
/// section's own. `lane` is asked only for a spline pair, so a scalar
/// that holds none refuses only there, in the caller's words. `general`
/// is the general rung's march; without it a marched section is
/// [`ValueAnswer::GeneralRung`]. `pair` is the operation's slot for the
/// pair's marched section, or `None` to march it for this edge alone.
#[allow(clippy::too_many_arguments)]
pub(crate) fn section_of<'w, 's, 'r, T: geom_brep::ScalarLanes, E, L: SectionLaneOf<T>>(
    lane: impl FnOnce() -> Result<L, E>,
    (general, pair): (
        Option<impl geom_brep::SsiLaneOf<T>>,
        Option<&PairSection<T>>,
    ),
    (a, slot_a): (&'s Surface<T>, WallSlot<'w, 's>),
    (b, slot_b): (&'s Surface<T>, WallSlot<'w, 's>),
    (old, span): (&Curve3<T>, (T, T)),
    over: impl Into<SectionOver<'r, T>>,
    extent: geom_core::Lever<T>,
    band: Band,
    esc: impl Fn(Indeterminate) -> E,
) -> Result<Result<Sectioned<T>, SectionVerdict>, E> {
    let over = over.into();
    // A fitted surface is its fit as a section operand: its spline
    // chart, as for evaluation and pcurves. Each wall with its own slot
    // (the first arm wins where both are planes).
    let plane_wall = match (a, b) {
        (plane @ Surface::Plane { .. }, wall) => wall
            .spline_chart()
            .map(|net| (plane, Wall { net, chart: slot_b }, true)),
        (wall, plane @ Surface::Plane { .. }) => wall
            .spline_chart()
            .map(|net| (plane, Wall { net, chart: slot_a }, false)),
        _ => None,
    };
    let spline_pair = a.spline_chart().zip(b.spline_chart()).map(|(na, nb)| {
        (
            Wall {
                net: na,
                chart: slot_a,
            },
            Wall {
                net: nb,
                chart: slot_b,
            },
        )
    });
    let bare = |carrier| Sectioned {
        carrier,
        iso: None,
        over: None,
    };
    Ok(match (plane_wall, spline_pair) {
        (Some((plane, wall, on_second)), _) => lane()?
            .section(plane, wall, old, span, extent, band)
            .map_err(esc)?
            .map(|WallSection { carrier, iso }| Sectioned {
                carrier: Curve3::Nurbs(std::sync::Arc::new(carrier)),
                iso: iso.map(|image| SectionIso { on_second, image }),
                over: None,
            }),
        (None, Some((wa, wb))) => lane()?
            .pair(wa, wb, old, span, extent, band)
            .map_err(esc)?
            .map(|c| bare(Curve3::Nurbs(std::sync::Arc::new(c)))),
        (None, None) => {
            match (
                section_closed(a, b, (old, span), over, extent, band).map_err(&esc)?,
                general,
            ) {
                (Err(SectionVerdict::Value(ValueAnswer::GeneralRung)), march @ Some(_))
                | (Err(SectionVerdict::OpenConic { .. }), march) => {
                    section_components((march, pair), (a, b), (old, span), over.region, band)
                        .map_err(esc)?
                }
                (closed, _) => closed.map(bare),
            }
        }
    })
}

/// **The section of `a` and `b` nearest the seed `old` on `span`,
/// running with it** ([`section_of`], each spline wall's chart minted
/// afresh): the kernel's construction of an edge between two surfaces
/// from the surfaces alone, the seed choosing only which branch and
/// which way. `region` and `extent` are the seed's region and its
/// extent from below ([`geom_brep::edge_extent_inf`]), which the pose
/// readings lever, and `domain` the ball the section is listed over
/// ([`SectionOver`]). A plane and a cone's parabola or hyperbola is its exact
/// arc over `region`, on the seed's branch. `lane` is the scalar's spline lane
/// ([`crate::AtRestPolicy::section_lane`]); a spline pair at a scalar
/// that holds none refuses [`SectionVerdict::Unsupported`]. A section the
/// general rung marches is [`ValueAnswer::GeneralRung`]: a caller that
/// carries one reads it off the section value, with its own question of
/// which component it wants.
///
/// # Errors
///
/// An escalated reading at `band`.
pub fn section_near<T: geom_brep::ScalarLanes>(
    lane: Option<impl crate::SectionLaneOf<T>>,
    (a, b): (&Surface<T>, &Surface<T>),
    seed: (&Curve3<T>, (T, T)),
    over: SectionOver<'_, T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<Result<Curve3<T>, SectionVerdict>, Indeterminate> {
    let unlaned = SectionVerdict::Unsupported {
        what: "a spline wall's section has no lane at this scalar",
    };
    match section_of(
        || lane.ok_or(None),
        (None::<geom_core::NoLane>, None),
        (a, None),
        (b, None),
        seed,
        over,
        extent,
        band,
        Some,
    ) {
        Ok(section) => Ok(section.map(|s| s.carrier)),
        Err(Some(escalated)) => Err(escalated),
        Err(None) => Ok(Err(unlaned)),
    }
}

/// **Whether [`root_along`] solves the root of `surface` along `carrier`.** A
/// spline surface has no implicit form for its Newton to run on, and a spline
/// carrier has a lane against a plane alone. It answers
/// [`CornerVerdict::Unsupported`] of every other pair; a root of one is read by
/// [`crate::crossing_along`].
#[must_use]
pub const fn solves_root(surface: &Surface<f64>, carrier: &Curve3<f64>) -> bool {
    match (surface, carrier) {
        (Surface::Nurbs(_), _) => false,
        (Surface::Plane { .. }, Curve3::Nurbs(_)) => true,
        (_, Curve3::Nurbs(_) | Curve3::Periodic(_)) => false,
        _ => true,
    }
}

/// **The root of `surface` along `carrier` nearest `seed`**, at `f64`:
/// the plane's root along a spline carrier through the spline lane
/// ([`SectionLane::f64`]), and [`analytic_root`] along any other
/// carrier. `region` is the edge the root is sought on, as the carrier
/// its sine is read on over its span: the analytic arm levers the graze
/// at its reach from each point the sine is read at, and the spline lane
/// at its extent over the whole span, over which it isolates its roots.
/// The caller hands the topology a view of that geometry, never a lever
/// it made of it.
///
/// Every escalation of the spline lane is [`CornerVerdict::Undecided`]:
/// a reading in the band at a tangency (a turn beside the plane, a carrier
/// within the band of it), an end window beside a root found elsewhere (which
/// root the corner takes is not read), and the storing door's band
/// readings of a transverse root (its residual, its bracket's sign, its
/// slope). None of them is a root the kernel read as the corner's and
/// admitted, so a reader of a vertex's root takes it as fixing nothing
/// there. A touch that it proves, no root being nearer the seed, is
/// [`CornerVerdict::Graze`], which fixes nothing either. Only the analytic
/// arm's escalation is the outer `Err`.
///
/// # Errors
///
/// An escalated reading of the analytic arm at `band`.
pub fn root_along(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    seed: f64,
    region: (&Curve3<f64>, (f64, f64)),
    band: Band,
) -> Result<Result<f64, CornerVerdict<f64>>, Indeterminate> {
    match (surface, carrier) {
        (Surface::Plane { .. }, Curve3::Nurbs(spline)) => Ok(
            match SectionLane::f64().root(surface, spline, Sought::Beside(seed), band) {
                Ok(Ok(SplineRoot::At(stored))) => Ok(stored.into_parts().0),
                Ok(Ok(SplineRoot::Short { .. })) => Err(CornerVerdict::NoRoot),
                Ok(Err(verdict)) => Err(verdict),
                Err(source) => Err(CornerVerdict::Undecided { source }),
            },
        ),
        _ if !solves_root(surface, carrier) => Ok(Err(CornerVerdict::Unsupported {
            what: "a root of a spline surface, or along a spline of a surface that is no plane",
        })),
        _ => analytic_root(surface, carrier, seed, region, band),
    }
}

/// **The root of an analytic surface along a carrier**, nearest `seed`:
/// the line × plane closed form, Newton on the surface's implicit form
/// along any other analytic carrier. A carrier meeting the surface at a
/// decided-zero angle grazes, and a Newton that does not land on the
/// surface has no root there.
///
/// **A touch is no crossing, however near it the Newton stops.** At a
/// double root each step only halves the distance, until the surface's
/// own rounding throws the next one off: the last iterate is beside the
/// touch, at a sine that a large edge or a tight tolerance reads as
/// definite, and on the surface to the last digit or not quite. So where
/// the Newton ends, and before its end is read as a root, the pose of the
/// carrier about it ([`geom_brep::curve_face::pose()`],
/// [`touches_about`]) is asked whether the two touch there, and a touch
/// is a graze. A pose that reads anything else, or is undecided, leaves
/// the Newton's answer.
///
/// The graze's sine is read at a point, the root or an iterate on the way
/// to it, and is levered at `edge`'s reach from that point, `edge` being
/// the edge the root is sought on as a carrier over its span: what the
/// sine moves that edge by. The reading acted on as a claim is the
/// definite sign, which takes the point as transversal (and, at an
/// iterate, lets the step divide by `g·d`), so the reach is read from
/// below ([`crate::cover::piece_reach_bounds`]). Along the Newton every other
/// reading, Zero or in band, is served as a graze, at every iterate and
/// at the root alike; the line × plane closed form serves only a Zero as
/// one and escalates in band. "Every other reading" is a Zero or an
/// in-band reading of a sine and a reach that are both numbers; neither
/// poison is served as a graze. A reach that cannot be read (no cover
/// over its span) escalates. A sine that is no number says the surface
/// has no normal at the Newton's point (its implicit gradient is poison:
/// a cone's apex or axis, a torus's axis, a spline's, which has no
/// implicit form): the root is [`CornerVerdict::Unsupported`] there, which
/// the corner refuses on and the import reads as no answer.
pub(crate) fn analytic_root<T: geom_brep::ScalarLanes>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    seed: T,
    (edge, span): (&Curve3<T>, (T, T)),
    band: Band,
) -> Result<Result<T, CornerVerdict<T>>, Indeterminate> {
    let ends = (edge.eval(span.0), edge.eval(span.1));
    let arm_at = |at: Point3<T>| {
        // cover-reader: two-sided — the edge's reach from the Newton's point, from below, levers the corner graze, whose Positive takes the point as transversal: a looser cover reaches the samples only, so it does not reach the verdict on an inexact kind, and on a line or circle arc the cover is exact
        crate::cover::piece_reach_bounds(edge, span, ends, at).below()
    };
    let read = |sine: T, at: Point3<T>| {
        let arm = arm_at(at);
        (
            decide(
                OffsetDeriveRead::CornerGraze,
                Margin::levered(sine, arm),
                band,
            ),
            geom_core::is_finite_length(arm.length()),
        )
    };
    // Whether the Newton's point reads transversal; a reading short of
    // Positive is a graze, unless the reach was no number: poison is
    // never served as a decision.
    let transversal = |sine: T, at: Point3<T>| -> Result<bool, Indeterminate> {
        match read(sine, at) {
            (Ok(sign), _) => Ok(sign == Sign::Positive),
            (Err(diag), false) => Err(diag.erased()),
            (Err(_), true) => Ok(false),
        }
    };
    if let (
        Surface::Plane {
            frame: plane_frame, ..
        },
        Curve3::Line(geom::Line { origin, dir }),
    ) = (surface, carrier)
    {
        let (q, m) = (plane_frame.origin(), plane_frame.axis());
        let sine = dir.get().dot(m);
        let t = (q - *origin).dot(m) / sine;
        // Read at the root, or at the seed's point where the sine leaves
        // the line no root to stand at.
        let at = carrier.eval(if geom_core::is_finite_length(t) {
            t
        } else {
            seed
        });
        if read(sine.abs(), at).0.map_err(Escalation::erased)? == Sign::Zero {
            return Ok(Err(CornerVerdict::Graze { sine }));
        }
        return Ok(Ok(t));
    }
    if matches!(carrier, Curve3::Nurbs(_)) {
        return Ok(Err(CornerVerdict::Unsupported {
            what: "a moved surface's root along a spline edge is solved for a plane only",
        }));
    }
    // The graze is decided at every iterate before the step divides by
    // `g·d`: a carrier tangent to the surface there has no transversal
    // root to step toward, and a step through a vanishing or undecided
    // `g·d` would carry no number at all.
    let sine_at = |p: Point3<T>, d: Vec3<T>| sine_between(surface, p, d);
    // Each point the Newton stands at is read once, the root (where it
    // stops) included: the read guards the step it divides by and, at the
    // root, is the root's own.
    let mut t = seed;
    for step in 0..=NEWTON_STEPS {
        let (p, d) = carrier.ders1(t);
        let sine = sine_at(p, d);
        if !geom_core::is_finite_length(sine) {
            return Ok(Err(CornerVerdict::Unsupported {
                what: "the surface has no normal where its root is sought: the sine there is \
                       no number",
            }));
        }
        if !transversal(sine.abs(), p)? {
            return Ok(Err(CornerVerdict::Graze { sine }));
        }
        if step == NEWTON_STEPS {
            break;
        }
        let f = geom_brep::implicit_residual(surface, p);
        let g = geom_brep::implicit_gradient(surface, p);
        t = t - f / g.dot(d);
    }
    // From near a turning point a step can go round a closed carrier many
    // times: the root is that point of it, named beside the seed.
    if let Some(turn) = carrier.period() {
        t = turn.near(t, seed);
    }
    let (p, d) = carrier.ders1(t);
    if touches_about(surface, carrier, (t, arm_at(p).length()), band) {
        return Ok(Err(CornerVerdict::Graze {
            sine: sine_at(p, d),
        }));
    }
    let g = geom_brep::implicit_gradient(surface, p);
    let gap = geom_brep::implicit_residual(surface, p).abs() / g.norm();
    if !zero_as(OffsetDeriveRead::CornerOnSurface, gap, band).map_err(Escalation::erased)? {
        return Ok(Err(CornerVerdict::NoRoot));
    }
    Ok(Ok(t))
}

/// **The root a moved corner keeps**: a crossing of the corner's own sense,
/// found from the `seed`. It is [`analytic_root`]'s, where the carrier
/// crosses `surface` there the way the old edge crossed the old surface at
/// the old corner, whose sine is `was`; otherwise another one that does
/// ([`own_crossing`]).
///
/// A line crosses a round wall twice, once into it and once out. As the
/// wall or the line moves, the old corner can come to stand nearer the other
/// one, or past both. An offset turns no surface over and a moved carrier
/// runs with its old one, so a corner goes on at a crossing of its own sense.
///
/// **Each crossing's sense is a question of its own**
/// (`OffsetDeriveRead::CornerSense`): its sine's sign, levered at the edge's
/// reach from there. Two shallow sines are each clear where their product is
/// not.
///
/// **It is not shown to be the first of that sense.** A carrier can cross a
/// torus or a cone more than twice, and the Newton's root is kept wherever
/// its sense agrees, which can be a crossing further on. Where the
/// corner's other edges place it elsewhere, their pairwise agreement
/// refuses it (`ReplaceFaceError::VertexDisagreement`).
///
/// Where the old corner stood at a touch (`was` a decided Zero), it has no
/// sense and the Newton's root is the answer. So it is, off the record, where
/// `was` is in the band at a point: the choice is the reading's there. Over a
/// box a member may have either sense, so an undecided one refuses.
///
/// # Errors
///
/// As [`analytic_root`], and a reading of the senses or the crossings that
/// is left undecided.
pub fn kept_root<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    (seed, was): (T, T),
    span: (T, T),
    moved: &Moved<'_, T>,
    band: Band,
) -> Result<Result<KeptRoot<T>, CornerVerdict<T>>, Indeterminate> {
    let turn = (carrier.period()).filter(|_| !crosses_once_each_way(carrier, surface));
    let found = match analytic_root(surface, carrier, seed, (carrier, span), band)? {
        Ok(found) => Some(found),
        // A round edge is read all the way round, wherever the Newton ran to.
        Err(CornerVerdict::NoRoot) if turn.is_some() => None,
        Err(refused) => return Ok(Err(refused)),
    };
    let ends = (carrier.eval(span.0), carrier.eval(span.1));
    // cover-reader: two-sided — the edge's reach, from below, levers the sines that say which way it crosses, and is the stretch its other crossings are read over: a looser cover reaches the samples only, so it does not reach either on an inexact kind, and on a line or circle arc the cover is exact
    let reach = |at| crate::cover::piece_reach_bounds(carrier, span, ends, at).below();
    let sense = |sine: T, at: Point3<T>| {
        decide(
            OffsetDeriveRead::CornerSense,
            Margin::levered(sine, reach(at)),
            band,
        )
    };
    let start = carrier.eval(seed);
    let Some(was) = old_sense::<T>(|| sense(was, start)).map_err(Escalation::erased)? else {
        return Ok(found.map(|t| (t, None)).ok_or(CornerVerdict::NoRoot));
    };
    if let Some(found) = found {
        let (p, d) = carrier.ders1(found);
        if sense(sine_between(surface, p, d), p).map_err(Escalation::erased)? == was {
            return Ok(Ok((found, None)));
        }
    }
    let far = reach(start).length();
    PROBE[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    match turn {
        Some(turn) => {
            let from = (seed, turn.length());
            round_edges_crossing(surface, carrier, from, (was, &sense), moved, band)
        }
        None => own_crossing(surface, carrier, (seed, far), (was, &sense), band),
    }
}

/// **The sense the old corner crossed its wall in**, by `read`; `None` where
/// it has none to keep and the Newton's root is the answer: at a touch, and in
/// the band at a point, where the reading leaves the record. Undecided over a
/// box, it is the refusal ([`kept_root`]).
fn old_sense<T: Real>(
    read: impl FnOnce() -> Result<Sign, Escalation<OffsetDeriveRead>>,
) -> Result<Option<Sign>, Escalation<OffsetDeriveRead>> {
    let at_a_point = T::WITNESS == geom_core::Witness::Inexact;
    let read = geom_core::k_stats::step(
        "in the band at a point the answer rests on the Newton's own readings",
        read,
        |read| at_a_point && read.is_err(),
    );
    match read {
        Ok(Sign::Zero) => Ok(None),
        Ok(way) => Ok(Some(way)),
        Err(_) if at_a_point => Ok(None),
        Err(undecided) => Err(undecided),
    }
}

/// A root a corner stands on: its parameter along the carrier, and how far
/// along it another candidate of the root may lie, where a search found it.
pub type KeptRoot<T> = (T, Option<geom_core::solved::Reach>);

/// What the storing door's answer is for a corner: the crossing, a reading
/// left in the band, or the verdict of a refusal that is neither.
fn admitted<T: Real>(
    stored: Result<geom_brep::curve_face::Stored<T>, geom_brep::curve_face::StoreRefusal>,
) -> Result<Result<geom_brep::curve_face::Stored<T>, CornerVerdict<T>>, Indeterminate> {
    stored
        .map(Ok)
        .or_else(|why| match (why.fault(), why.diag()) {
            (Some(what), _) => Ok(Err(CornerVerdict::Fault { what })),
            (None, Some(diag)) => Err(diag),
            (None, None) => Ok(Err(CornerVerdict::Unstored { why })),
        })
}

/// The two faces of an edge that neither moves, both `face`.
#[cfg(test)]
fn held<T: Real>(face: &Surface<T>) -> [MovedSide<'_, T>; 2] {
    [0; 2].map(|_| MovedSide {
        old: face,
        new: face,
        by: None,
    })
}

/// Where a stored crossing stands, as a corner's root.
pub(crate) fn root_of<T: Real>(stored: geom_brep::curve_face::Stored<T>) -> KeptRoot<T> {
    use geom_brep::curve_face::Candidates;
    let (t, _, candidates) = stored.into_parts();
    let along = match candidates {
        Candidates::Within(reach) => reach.along(),
        Candidates::Model => None,
    };
    (t, along)
}

/// The crossings of `stretch` with `surface`, in order along it, or why one
/// may be missing.
fn crossings_on<T: geom_brep::ScalarLanes>(
    stretch: &geom_brep::curve_pair::Span<'_, T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<Result<Vec<geom_brep::curve_face::Meeting<T>>, CornerVerdict<T>>, Indeterminate> {
    use geom_brep::curve_face::MeetingKind;
    let read = match geom_brep::curve_face::cross(stretch, surface, band) {
        Ok(read) => read,
        Err(refusal) => {
            let Some(window) = refusal.windows.first() else {
                unreachable!("a refused crossing reading names the window it refused over")
            };
            return match (window.why.fault(), window.why.diag()) {
                (Some(what), _) => Ok(Err(CornerVerdict::Fault { what })),
                (None, Some(diag)) => Err(diag),
                (None, None) => Ok(Err(CornerVerdict::Unread { why: window.why })),
            };
        }
    };
    let is_crossing = |m: &geom_brep::curve_face::Meeting<T>| matches!(m.kind, MeetingKind::Cross);
    Ok(Ok(read.meetings.into_iter().filter(is_crossing).collect()))
}

/// Where a crossing on `stretch` stands and which way it goes, as `sense`
/// reads it.
///
/// A searched crossing may lie anywhere on its bracket, on which the
/// carrier's distance from the wall is monotone: its sense is one there, and it
/// is read at the two ends as well as at the place stored. The three have to
/// agree.
fn way_at<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    meeting: &geom_brep::curve_face::Meeting<T>,
    (stretch, surface): (&geom_brep::curve_pair::Span<'_, T>, &Surface<T>),
    sense: &impl Fn(T, Point3<T>) -> Result<Sign, Escalation<OffsetDeriveRead>>,
    band: Band,
) -> Result<Result<(KeptRoot<T>, Sign), CornerVerdict<T>>, Indeterminate> {
    use geom_brep::curve_face::Place;
    let kept = match admitted(meeting.place.stored(stretch, surface, band))? {
        Ok(stored) => root_of(stored),
        Err(refused) => return Ok(Err(refused)),
    };
    let over = match &meeting.place {
        Place::Proposed(found) => Some(found.along().over()),
        Place::Solved { .. } => None,
    };
    let read = |at: T| {
        let (p, d) = stretch.carrier().ders1(at);
        let sine = sine_between(surface, p, d);
        let way = sense(sine, p).map_err(Escalation::erased)?;
        Ok::<_, Indeterminate>((sine, way))
    };
    let (sine, way) = read(kept.0)?;
    if way == Sign::Zero {
        return Ok(Err(CornerVerdict::Graze { sine }));
    }
    for end in over.into_iter().flat_map(|(lo, hi)| [lo, hi]) {
        let (sine, at_end) = read(end)?;
        if at_end != way {
            return Ok(Err(CornerVerdict::Graze { sine }));
        }
    }
    Ok(Ok((kept, way)))
}

/// **The crossing of `surface` by `carrier` that a corner sought from `seed`
/// keeps**, where the Newton's own is of the other sense: one whose sense, as
/// `sense` reads it, is `was`, within `far` of the seed. The crossings are the
/// table's ([`geom_brep::curve_face::cross()`]).
///
/// Where the carrier crosses the wall at most once in each sense
/// ([`crosses_once_each_way`]) it is the only one, to whichever side of the
/// seed it lies. A round edge on a round wall is read by [`reached`]. Elsewhere
/// (a line on a cone or a torus) one past a crossing of the other sense can be
/// another part of the wall's, so only the one next to the seed is read, on the
/// side that the seed's own side of the wall says
/// (`OffsetDeriveRead::CornerSide`): out of the wall lies ahead of a seed
/// inside it.
///
/// Two of one sense where there is at most one, or a next one of the other
/// sense, say that a crossing between was not found. That refuses, and picks
/// none. So does a stretch that the table leaves unread, wherever it is.
///
/// **`far` is the old edge's reach from the seed**; a carrier that repeats is
/// read over a whole turn to each side, where the table names each crossing
/// once, by its copy nearest the seed. A corner that moved farther than its
/// edge was long has no root here ([`CornerVerdict::NoRoot`]), a true corner
/// included, where the edge's other end moved too
/// (`work/nearcopy/an-offset-corner-past-its-edges-own-length-has-no-root.md`).
fn own_crossing<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    (seed, far): (T, T),
    (was, sense): (
        Sign,
        &impl Fn(T, Point3<T>) -> Result<Sign, Escalation<OffsetDeriveRead>>,
    ),
    band: Band,
) -> Result<Result<KeptRoot<T>, CornerVerdict<T>>, Indeterminate> {
    let once = crosses_once_each_way(carrier, surface);
    let far = carrier.period().map_or(far, |turn| turn.length());
    // Behind the seed, ahead of it, or to both sides.
    let (back, on) = if once {
        (true, true)
    } else {
        let side = Margin::of(geom_brep::implicit_residual(surface, carrier.eval(seed)));
        match decide(OffsetDeriveRead::CornerSide, side, band).map_err(Escalation::erased)? {
            Sign::Zero => return Ok(Err(CornerVerdict::NoRoot)),
            side => (side == was, side != was),
        }
    };
    let ends = (
        if back { seed - far } else { seed },
        if on { seed + far } else { seed },
    );
    let stretch = geom_brep::curve_pair::Span::new(carrier, ends);
    let crossings = match crossings_on(&stretch, surface, band)? {
        Ok(crossings) => crossings.into_iter(),
        Err(refused) => return Ok(Err(refused)),
    };
    let looked_at: Vec<_> = match (back, on) {
        (true, true) => crossings.collect(),
        (true, false) => crossings.last().into_iter().collect(),
        _ => crossings.take(1).collect(),
    };
    let mut ways = Vec::with_capacity(looked_at.len());
    for meeting in &looked_at {
        match way_at(meeting, (&stretch, surface), sense, band)? {
            Ok(way) => ways.push(way),
            Err(refused) => return Ok(Err(refused)),
        }
    }
    Ok(only_one_of(&ways, was, once))
}

/// **How the faces at a corner moved**, for the search of its new place on a
/// round edge: the old wall and how far it was offset; the old edge's carrier
/// and the old corner's parameter on it; and the edge's two faces.
pub struct Moved<'a, T: Real> {
    pub(crate) wall: &'a Surface<T>,
    /// Metres; `None` for a wall that is held.
    pub(crate) by: Option<T>,
    pub(crate) carrier: &'a Curve3<T>,
    pub(crate) from: T,
    pub(crate) sides: [MovedSide<'a, T>; 2],
}

/// A face of an edge before and after a move, and how far it was offset,
/// metres: `None` where it is held.
pub struct MovedSide<'a, T: Real> {
    pub(crate) old: &'a Surface<T>,
    pub(crate) new: &'a Surface<T>,
    pub(crate) by: Option<T>,
}

/// **How far a point `p` of an edge goes at most while its two faces move**,
/// metres, each face with its offset; `None` where no bound is shown.
///
/// The point is followed square to the edge: at every moment of the move it is
/// on both faces, and goes in the plane of their two normals. Where these cross
/// at the sine `s` it goes by at most `(|a| + |b|)/s` for offsets `a` and `b`.
///
/// `s` is not read along the way: it keeps the share `1/m` of what it is at `p`.
/// The normal of a face's level surfaces turns, within `t` of `p`, by at most
/// `t/(R - t)`, `R` the distance from `p` to where they fold: a cylinder's
/// or a cone's axis, a sphere's centre, a torus's tube circle and its axis. A
/// plane's does not turn. Where the two turn by at most `s(1 - 1/m)` together
/// with `t = m(|a| + |b|)/s` (`OffsetDeriveRead::CornerFollowed`), `s` keeps its
/// share within `t`: a sine changes by no more than its angle. So the point goes
/// by at most `(|a| + |b|)/(s/m) = t` while it is within `t`, and never leaves.
///
/// **What `m` is for**: `(|a| + |b|)/s` is the way at the sine read at `p`, and
/// the rest of `t` covers how far that sine can fall on the way. With `m` = 9/8
/// it may lose a ninth. That is asked first, since `t` is what tells one crossing
/// from the next. Where the faces can turn by more, `m` = 2 is asked, by which it
/// may lose a half. Either is a bound: a smaller `m` is only harder to show.
fn goes_at_most<T: geom_brep::ScalarLanes>(
    p: Point3<T>,
    faces: [(&Surface<T>, Option<T>); 2],
    band: Band,
) -> Result<Option<T>, Indeterminate> {
    use geom_brep::curve_face::carrier_distance::{MedialDistance, reach};
    if faces.iter().all(|(_, by)| by.is_none()) {
        return Ok(Some(T::zero()));
    }
    let by = (faces.iter().filter_map(|&(_, by)| by)).fold(T::zero(), |all, by| all + by.abs());
    let [a, b] = faces.map(|(face, _)| geom_brep::implicit_gradient(face, p).normalize());
    let sine = a.cross(b).norm();
    let mut folds = Vec::with_capacity(2);
    for (face, _) in faces {
        folds.push(match (face, reach(face)) {
            (_, Some(MedialDistance::Unbounded)) => continue,
            (_, Some(MedialDistance::Bounded(folds))) => folds,
            // Its level surfaces fold on its axis.
            (Surface::Cone(_), None) => match face.frame() {
                Some(frame) => (p - frame.origin()).cross(frame.axis()).norm(),
                None => { PROBE[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed); return Ok(None) },
            },
            _ => { PROBE[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed); return Ok(None) },
        });
    }
    let Some(least) = folds.iter().copied().reduce(T::min) else {
        return Ok(Some(by / sine));
    };
    let of = T::from_f64;
    let each = if folds.len() == 1 { 1.0 } else { 0.5 };
    for m in [1.125, 2.0] {
        // `t/(R - t) < s·turn`, times `s(R - t)`: it also has `t < R` and `s > 0`.
        let turn = of(each * (1.0 - 1.0 / m));
        let kept = least * sine.powi(2) * turn - of(m) * by * (T::one() + sine * turn);
        let kept = decide(OffsetDeriveRead::CornerFollowed, Margin::of(kept), band);
        if kept.map_err(Escalation::erased)? == Sign::Positive {
            return Ok(Some(of(m) * by / sine));
        }
    }
    PROBE[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Ok(None)
}

/// **The crossings of the sense `was` that a corner at `from` can have come
/// to** on a carrier that closes, or come from: the ones met going round it
/// either way, as far as a point that no corner passed
/// (`OffsetDeriveRead::CornerBarrier`).
///
/// **A point that stands off the wall by more than the wall was offset and the
/// point itself goes** ([`goes_at_most`]) **was off it at every moment of the
/// move, so no corner passed it**: the distance from the wall changes by no more
/// than that. A corner is a point of the edge on the wall, and goes along the
/// edge without a jump while it is one. The same holds of the old wall and the
/// old edge, the move read backwards.
///
/// Off by more than that is decided: a reading left open refuses, and a point
/// whose way has no bound stops nothing.
///
/// One at `from` itself, by a run on the wall if not by a point
/// ([`geom_brep::curve_face::OnSpan`]), is not among them.
fn reached<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    (from, turn): (T, T),
    (was, sense): (
        Sign,
        &impl Fn(T, Point3<T>) -> Result<Sign, Escalation<OffsetDeriveRead>>,
    ),
    (by, sides): (Option<T>, [(&Surface<T>, Option<T>); 2]),
    band: Band,
) -> Result<Result<Vec<KeptRoot<T>>, CornerVerdict<T>>, Indeterminate> {
    use geom_brep::curve_face::{OnSpan, carrier_distance::distance};
    // Whether a point between two places of the edge is such a one.
    let barred = |a: T, b: T| -> Result<bool, Indeterminate> {
        let mut open = None;
        for share in [0.5, 0.25, 0.75] {
            let p = carrier.eval(a + (b - a) * T::from_f64(share));
            let off = match surface {
                // In metres on a cone as it is.
                Surface::Cone(_) => geom_brep::implicit_residual(surface, p),
                _ => match distance(surface, p) {
                    Some((off, ..)) => off,
                    None => return Ok(false),
                },
            };
            let goes = match goes_at_most(p, sides, band) {
                Ok(Some(goes)) => goes,
                Ok(None) => continue,
                Err(left) => {
                    open = open.or(Some(left));
                    continue;
                }
            };
            let past = Margin::of(off.abs() - by.map_or(goes, |by| by.abs() + goes));
            match decide(OffsetDeriveRead::CornerBarrier, past, band) {
                Ok(Sign::Positive) => return Ok(true),
                Ok(_) => {}
                Err(left) => open = open.or(Some(left.erased())),
            }
        }
        open.map_or(Ok(false), Err)
    };
    // Each way round: the crossings met, by how many were met before them.
    let mut met: [Vec<(usize, KeptRoot<T>)>; 2] = [Vec::new(), Vec::new()];
    let mut in_all = [0; 2];
    for (way, (met, in_all)) in [false, true]
        .into_iter()
        .zip(met.iter_mut().zip(&mut in_all))
    {
        let ends = if way {
            (from - turn, from)
        } else {
            (from, from + turn)
        };
        let stretch = geom_brep::curve_pair::Span::new(carrier, ends);
        let mut crossings = match crossings_on(&stretch, surface, band)? {
            Ok(crossings) => crossings,
            Err(refused) => return Ok(Err(refused)),
        };
        // One at an end, which are one point, is where the walk is from.
        crossings.retain(|m| matches!(m.on_span, OnSpan::Inside));
        if way {
            crossings.reverse();
        }
        *in_all = crossings.len();
        let mut last = from;
        for (k, meeting) in crossings.iter().enumerate() {
            let (kept, sign) = match way_at(meeting, (&stretch, surface), sense, band)? {
                Ok(read) => read,
                Err(refused) => return Ok(Err(refused)),
            };
            if barred(last, kept.0)? {
                break;
            }
            if sign == was {
                met.push((k, kept));
            }
            last = kept.0;
        }
    }
    // One met both ways round is one: the k-th ahead of n is the
    // (n - 1 - k)-th back.
    let [ahead, back] = met;
    let twice = |&(k, _): &(usize, KeptRoot<T>)| {
        in_all[0] == in_all[1] && ahead.iter().any(|&(j, _)| j + k + 1 == in_all[0])
    };
    let back: Vec<_> = back.into_iter().filter(|m| !twice(m)).collect();
    let met = ahead.into_iter().chain(back).map(|(_, kept)| kept);
    Ok(Ok(met.collect()))
}

/// **A round edge's own crossing of a round wall**: the one of its sense that
/// the corner can have come to ([`reached`]), where that is the only one, and
/// the old corner was the only one of its sense that can have come there. A
/// wall that the edge crosses in two stretches, as a rod lying across a rim
/// does, is told apart so; two stretches nearer than the move is long are not,
/// and refuse. So does an edge with no such point on it and two crossings of
/// the sense; with one, all the way round, it is that one.
///
/// A stretch can close on the way and open again within the same bounds. The
/// crossing then is not the old corner gone on, and it is still where the moved
/// faces meet there, which is what the moved body's corner is.
fn round_edges_crossing<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    (seed, turn): (T, T),
    way: (
        Sign,
        &impl Fn(T, Point3<T>) -> Result<Sign, Escalation<OffsetDeriveRead>>,
    ),
    moved: &Moved<'_, T>,
    band: Band,
) -> Result<Result<KeptRoot<T>, CornerVerdict<T>>, Indeterminate> {
    PROBE[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if MODE.load(std::sync::atomic::Ordering::Relaxed) == 100 {
        return Ok(Err(CornerVerdict::Unsupported { what: "OLD" }));
    }
    let [a, b] = &moved.sides;
    let sides = [(a.new, a.by), (b.new, b.by)];
    let new = match reached(surface, carrier, (seed, turn), way, (moved.by, sides), band)? {
        Ok(new) => new,
        Err(refused) => return Ok(Err(refused)),
    };
    let sides = [(a.old, a.by), (b.old, b.by)];
    let from = (moved.from, turn);
    let old = match reached(
        moved.wall,
        moved.carrier,
        from,
        way,
        (moved.by, sides),
        band,
    )? {
        Ok(old) => old,
        Err(refused) => return Ok(Err(refused)),
    };
    Ok(match (&new[..], &old[..]) {
        ([], _) => Err(CornerVerdict::NoRoot),
        (&[own], []) => Ok(own),
        _ => Err(CornerVerdict::Unsupported {
            what: "the edge crosses the wall twice in one sense within the move, and which of \
                   the two the corner came to is not told",
        }),
    })
}

/// The one of `ways`, crossings and their senses in order, whose sense is
/// `was`: of all that a carrier has with the wall where it has at most one in
/// each (`once`), else of the one next to the seed.
fn only_one_of<T: Real>(
    ways: &[(KeptRoot<T>, Sign)],
    was: Sign,
    once: bool,
) -> Result<KeptRoot<T>, CornerVerdict<T>> {
    let mut own = ways.iter().filter(|(_, way)| *way == was);
    match (own.next(), own.next()) {
        (Some(&(kept, _)), None) => Ok(kept),
        (None, _) if once || ways.is_empty() => Err(CornerVerdict::NoRoot),
        _ => Err(CornerVerdict::Unsupported {
            what: "the edge's crossings with the moved surface do not alternate in and out, so \
                   one of them was not found",
        }),
    }
}

/// **Whether `carrier` crosses `surface` at most once in each sense**: a line
/// through a wall that bounds a convex solid goes in once and comes out once,
/// and a circle or an ellipse is cut by a plane at two places at most.
const fn crosses_once_each_way<T: Real>(carrier: &Curve3<T>, surface: &Surface<T>) -> bool {
    let (line, conic) = match carrier {
        Curve3::Line(_) => (true, false),
        Curve3::Circle(_) | Curve3::Ellipse(_) => (false, true),
        Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => (false, false),
    };
    match surface {
        Surface::Plane { .. } => line || conic,
        Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. } => line,
        // A line can cross both nappes, and a tube twice.
        Surface::Cone(_)
        | Surface::Torus { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => false,
    }
}

/// The sine between a curve running along `d` at `p` and `surface`: whose
/// sign says which way the curve crosses it.
pub fn sine_between<T: Real>(surface: &Surface<T>, p: Point3<T>, d: Vec3<T>) -> T {
    let g = geom_brep::implicit_gradient(surface, p);
    g.dot(d) / (g.norm() * d.norm())
}

/// **Whether `carrier` touches `surface` about the place a Newton ended**,
/// at the parameter `at`: its pose over the stretch centred there, a
/// line's `reach` to either side, the one the graze there is levered at,
/// and any other carrier's whole turn. The stretch is about the Newton's
/// end and not the edge's own span, since a moved surface's touch may
/// stand past the end of the edge it is sought on.
///
/// Only a touch is recorded: the answer stands on the Newton's own
/// readings where the pose is another, or is undecided.
fn touches_about<T: geom_brep::ScalarLanes>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    (at, reach): (T, T),
    band: Band,
) -> bool {
    use geom_brep::curve_face::Pose;
    let half = carrier
        .period()
        .map_or(reach, geom_core::period::Period::half);
    let about = geom_brep::curve_pair::Span::new(carrier, (at - half, at + half));
    let touch = |read: &Result<Pose<T>, _>| matches!(read, Ok(Pose::Tangent(_)));
    let read = geom_core::k_stats::step(
        "the answer rests on the Newton's own readings where the pose is no touch",
        || geom_brep::curve_face::pose(&about, surface, band),
        |read| !touch(read),
    );
    touch(&read)
}

/// **Where a carrier crosses a line**, nearest `seed`: the root along the
/// carrier of the plane that holds the line and stands square to the two
/// at the seed ([`analytic_root`]), read on the line as well. A carrier
/// running along the line at the seed grazes it, and one that passes the
/// line by has no crossing ([`CornerVerdict::NoRoot`]).
pub(crate) fn line_crossing<T: geom_brep::ScalarLanes>(
    line: geom::Line<T>,
    carrier: &Curve3<T>,
    seed: T,
    span: (T, T),
    band: Band,
) -> Result<Result<T, CornerVerdict<T>>, Indeterminate> {
    let (at, tangent) = carrier.ders1(seed);
    let along = line.dir.get();
    let tangent = tangent.normalize();
    let (across, sine) = (tangent - along * tangent.dot(along)).direction_and_length();
    let ends = (carrier.eval(span.0), carrier.eval(span.1));
    // cover-reader: two-sided — the edge's reach from the seed, from below, levers the crossing's sine, whose Positive divides by it: a looser cover reaches the samples only, so it does not reach the verdict on an inexact kind, and on a line or circle arc the cover is exact
    let arm = crate::cover::piece_reach_bounds(carrier, span, ends, at).below();
    let graze = decide(
        OffsetDeriveRead::CornerGraze,
        Margin::levered(sine, arm),
        band,
    )
    .map_err(Escalation::erased)?;
    if graze != Sign::Positive {
        return Ok(Err(CornerVerdict::Graze { sine }));
    }
    let motion = geom_core::RigidMotion::squared_about_stated;
    let normal = motion(line.origin, line.dir, across).u();
    let plane = Surface::Plane {
        frame: geom::Frame::of_motion(&motion(line.origin, normal, along)),
    };
    let t = match analytic_root(&plane, carrier, seed, (carrier, span), band)? {
        Ok(t) => t,
        Err(verdict) => return Ok(Err(verdict)),
    };
    let off = carrier.eval(t);
    let missed = Margin::of(off.distance(line.foot(off)));
    Ok(
        match decide(OffsetDeriveRead::CrossingOnLine, missed, band).map_err(Escalation::erased)? {
            Sign::Zero => Ok(t),
            Sign::Positive | Sign::Negative => Err(CornerVerdict::NoRoot),
        },
    )
}

/// **The farthest a wall stands from `at`, from above**: the radius of
/// the ball about `at` holding its control net's hull
/// ([`geom::cover::Cover::net`], [`geom_brep::ExtentBall::of_cover_from`]),
/// which holds the wall. A net with a point that is not finite has no
/// hull, and is refused as the SSI door refuses its operand, by that
/// point ([`SsiError::OperandNotFinite`]).
fn net_reach_from(
    wall: &NurbsSurface<f64>,
    at: Point3<f64>,
    operand: &'static str,
) -> Result<f64, SectionVerdict> {
    geom::cover::Cover::net(wall.control().to_vec())
        .map(|net| geom_brep::ExtentBall::of_cover_from(Some(&net), at).radius())
        .ok_or_else(|| {
            let index = wall
                .control()
                .iter()
                .position(|p| !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()))
                .unwrap_or_default();
            SectionVerdict::Ssi(SsiError::OperandNotFinite {
                operand,
                datum: geom_brep::ssi::OperandDatum::ControlPoint(index),
            })
        })
}

/// Newton's fixed step count on an analytic root: quadratic from a seed
/// one offset away, so far more than the digits need.
///
/// All of them run, and the last iterate is what is built.
// work-bound: unspendable — every step is taken, and the root's last bits turn on how many
const NEWTON_STEPS: usize = 24;

/// **The plane × spline-wall section** through `old`'s middle: the
/// wall's exact row where the plane cuts the wall along one (every
/// control row level in the plane's normal, the case of a loft between
/// parallel sections), otherwise what [`geom_brep::ImplicitSection`] reads
/// at that point: the branch whose certified chart tube holds where the
/// middle settles, or the wall's boundary row where a `Side` region
/// holds it (the plane holds that row within the band). A `Corner`
/// region is a point, and refuses.
fn plane_wall_section<'w, 's>(
    plane: &'s Surface<f64>,
    Wall { net: wall, chart }: Wall<'w, 's, f64>,
    old: &Curve3<f64>,
    (t0, t1): (f64, f64),
    extent: geom_core::Lever<f64>,
    band: Band,
) -> Result<Result<WallSection<f64>, SectionVerdict>, Indeterminate> {
    let Surface::Plane { frame, .. } = *plane else {
        unreachable!("the spline lane is handed a plane")
    };
    let origin = frame.origin();
    let mid = old.mid_point(t0, t1);
    let tangent = old.deriv(geom::mid_param(t0, t1));
    let (carrier, line) = match level_row(wall, frame, extent, band)? {
        Some(Ok(LevelRow { fixed, at, row })) => (
            row,
            Some(geom_brep::ChartLine {
                axis: fixed,
                value: at,
            }),
        ),
        Some(Err(v)) => return Ok(Err(v)),
        None => {
            // The chart lane only checks the slab and keys its pass on
            // it (`SsiDomain::half_extent`): the wall's rectangle bounds
            // the search. It is the ball about the plane's origin holding
            // the wall's control net's hull, where the section lies.
            // `level_row` has read every control row already, and refuses a
            // net with a point that is not finite in band, so this refusal
            // is not reached from here; it stands as the pair's does.
            let half_extent = match net_reach_from(wall, origin, "the plane's wall") {
                Ok(half) => half,
                Err(refused) => return Ok(Err(refused)),
            };
            let domain = SsiDomain {
                center: origin,
                half_extent,
                extent: extent.length(),
                floor_scale: 1.0,
            };
            // Read about the pair's own point, the branch written back
            // (`geom_brep::ImplicitSection::read_about`).
            let reading = match geom_brep::ImplicitSection::read_about(
                plane,
                (wall, chart_of(chart)),
                domain,
                band,
                mid,
            ) {
                Ok(r) => r,
                Err(e @ SsiError::WrongLane { .. }) => {
                    mispaired("ImplicitSection::of_charted", "the plane's wall", &e)
                }
                Err(e) => return Ok(Err(SectionVerdict::Ssi(e))),
            };
            let carrier = match reading {
                Ok(SectionAt::Branch(branch)) => branch_carrier(&branch),
                Ok(SectionAt::Region(SsiBoundaryContact::Side { side, .. })) => {
                    let (lo, hi) = match side.fixed {
                        ChartAxis::U => wall.knots_u_f64_interim().domain(),
                        ChartAxis::V => wall.knots_v_f64_interim().domain(),
                    };
                    let at = if side.end == ChartEnd::High { hi } else { lo };
                    match wall_row(wall, side.fixed, at) {
                        Some(row) => row,
                        None => {
                            return Ok(Err(SectionVerdict::Unsupported {
                                what: "the moved plane holds a boundary row of a wall whose \
                                       weights do not factor, which is no exact row",
                            }));
                        }
                    }
                }
                Ok(SectionAt::Region(SsiBoundaryContact::Corner { corner, .. })) => {
                    return Ok(Err(SectionVerdict::Corner { corner }));
                }
                Err(e) => return Ok(Err(seeded(e))),
            };
            (carrier, None)
        }
    };
    // The level row is the wall's iso on its own parameter, run back
    // where the old edge runs against it (`t ↦ −t`).
    Ok(
        running_as(carrier, (mid, tangent), band)?.map(|(carrier, back)| WallSection {
            carrier,
            iso: line.map(|line| geom_brep::Pcurve::IsoLine {
                line,
                at0: 0.0,
                rate: if back { -1.0 } else { 1.0 },
            }),
        }),
    )
}

/// A refusal of the section traced from the old edge's middle, as the
/// door reports it. A middle that settles onto the section outside the
/// neighbour's window is the moved surface no longer meeting the
/// neighbour there, which the exact-row reading reports as
/// [`SectionVerdict::NoBranch`] too; any other refusal is the trace's.
fn seeded(e: SsiError) -> SectionVerdict {
    match e {
        SsiError::SeedOffDomain { .. } => SectionVerdict::NoBranch,
        e => SectionVerdict::FromMiddle(e),
    }
}

/// A certified branch's carrier, as the clamped net over its span.
fn branch_carrier(branch: &geom_brep::SsiBranch) -> NurbsCurve3<f64> {
    (*branch.net()).clone()
}

/// `carrier` in the old carrier's sense, read where it passes nearest
/// the old middle `mid`, whose tangent is `tangent`, and whether it was
/// run back to it ([`NurbsCurve3::reversed`]).
fn running_as(
    carrier: NurbsCurve3<f64>,
    (mid, tangent): (Point3<f64>, Vec3<f64>),
    band: Band,
) -> Result<Result<(NurbsCurve3<f64>, bool), SectionVerdict>, Indeterminate> {
    let (at, _) = nearest_sample(&carrier, mid);
    let along = carrier.deriv(at);
    let cosine = along.dot(tangent) / (along.norm() * tangent.norm());
    Ok(
        match decide(OffsetDeriveRead::SectionSense, Margin::of(cosine), band)
            .map_err(Escalation::erased)?
        {
            Sign::Positive => Ok((carrier, false)),
            Sign::Negative => Ok((carrier.reversed(), true)),
            Sign::Zero => Err(SectionVerdict::Unsupported {
                what: "the section crosses the old edge rather than running along it",
            }),
        },
    )
}

/// **The section of two spline charts** through the old carrier's
/// middle: [`geom_brep::Section`]'s branch at that point, the one whose
/// certified tube holds where the middle settles, in the old carrier's
/// sense. A pair tangent at the seed refuses by the section's own
/// transversality decision, and a section outside either chart's window
/// there by the seed's.
fn pair_section<'w, 's>(
    a: Wall<'w, 's, f64>,
    b: Wall<'w, 's, f64>,
    old: &Curve3<f64>,
    (t0, t1): (f64, f64),
    extent: geom_core::Lever<f64>,
    band: Band,
) -> Result<Result<NurbsCurve3<f64>, SectionVerdict>, Indeterminate> {
    let mid = old.mid_point(t0, t1);
    let tangent = old.deriv(geom::mid_param(t0, t1));
    // The rectangles bound the search, and the chart lane only checks the
    // slab and keys its pass on it (`SsiDomain::half_extent`). It holds
    // the section, which lies in both walls' control nets' hulls.
    let (near_a, near_b) = match (
        net_reach_from(a.net, mid, "the pair's first wall"),
        net_reach_from(b.net, mid, "the pair's second wall"),
    ) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(refused), _) | (_, Err(refused)) => return Ok(Err(refused)),
    };
    let domain = SsiDomain {
        center: mid,
        half_extent: near_a.min(near_b),
        extent: extent.length(),
        floor_scale: 1.0,
    };
    // Read about the pair's own point, the branch written back
    // (`geom_brep::Section::branch_about`).
    let reading = match geom_brep::Section::branch_about(
        (a.net, chart_of(a.chart)),
        (b.net, chart_of(b.chart)),
        domain,
        band,
        mid,
    ) {
        Ok(r) => r,
        Err(e @ SsiError::WrongLane { .. }) => {
            mispaired("Section::of_charted", "the pair's walls", &e)
        }
        Err(e) => return Ok(Err(SectionVerdict::Ssi(e))),
    };
    let carrier = match reading {
        Ok(branch) => branch_carrier(&branch),
        Err(e) => return Ok(Err(seeded(e))),
    };
    Ok(running_as(carrier, (mid, tangent), band)?.map(|(carrier, _)| carrier))
}

/// The parameter of `c`'s sample nearest `p` on a fixed schedule, and
/// its distance: where a section passes beside the old edge's middle,
/// at which its sense is read, is a coarse question a schedule answers
/// without a projection that may not settle.
fn nearest_sample(c: &NurbsCurve3<f64>, p: Point3<f64>) -> (f64, f64) {
    // work-bound: unspendable — every sample is read, and where the sense is read turns on how many
    const SAMPLES: u32 = 64;
    let (lo, hi) = c.domain();
    (0..=SAMPLES)
        .map(|i| {
            let t = lo + (hi - lo) * f64::from(i) / f64::from(SAMPLES);
            (t, c.eval(t).distance(p))
        })
        .fold((lo, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a })
}

/// **The wall's own iso a plane holds**: the chart coordinate it holds
/// fixed, the value it holds, and the row there, extracted exactly on
/// the wall's own running parameter.
#[derive(Clone, Debug)]
pub struct LevelRow {
    /// The chart coordinate the row holds fixed.
    pub fixed: ChartAxis,
    /// The value it holds.
    pub at: f64,
    /// The wall's row there ([`geom_brep::interior_iso_u`]).
    pub row: NurbsCurve3<f64>,
}

/// **The plane × spline-wall section where it is the wall's own iso**,
/// the plane given by its frame: the row [`section_near`] builds for
/// the pair where the wall's control rows (or columns) are each level
/// in the plane's normal at the band, with the coordinate it holds;
/// `None` where the net is not level so, and the section is read
/// otherwise. A caller that states an edge on the section states it on
/// this iso, whose chart image is a coordinate line by construction.
/// The level test is the band's, not exact: a rigidly placed net is
/// level only to its rounding, so the iso lies within the band of the
/// plane, not on it (a boundary row held exactly is still held at its
/// own coordinate, [`bisect`]).
///
/// # Errors
///
/// An escalated level or root reading at `band`.
pub fn plane_wall_level_row(
    plane: geom::Frame<f64>,
    wall: &NurbsSurface<f64>,
    extent: geom_core::Lever<f64>,
    band: Band,
) -> Result<Option<Result<LevelRow, SectionVerdict>>, Indeterminate> {
    level_row(wall, plane, extent, band)
}

/// The wall's row the plane holds, where the wall's control rows are
/// each level in the plane's normal at the band (`None` where
/// they are not): the row at the plane's one root along a column,
/// extracted exactly. A root at a domain end the plane holds exactly is
/// that end ([`bisect`]), so a boundary row is held at its own
/// coordinate.
fn level_row(
    wall: &NurbsSurface<f64>,
    frame: geom::Frame<f64>,
    extent: geom_core::Lever<f64>,
    band: Band,
) -> Result<Option<Result<LevelRow, SectionVerdict>>, Indeterminate> {
    let (origin, normal) = (frame.origin(), frame.axis());
    // A net whose height depends on its `v` alone holds the plane along
    // a row of fixed `v`: the wall's own rows first, then its columns.
    for (net, fixed) in [
        (wall.clone(), ChartAxis::V),
        (wall.transposed(), ChartAxis::U),
    ] {
        let (nu, nv) = net.control_counts();
        let ctl = net.control();
        let mut level = true;
        for j in 0..nv {
            let h0 = (ctl[j] - origin).dot(normal);
            for i in 1..nu {
                if !zero_as(
                    OffsetDeriveRead::SectionLevelRow,
                    (ctl[i * nv + j] - origin).dot(normal) - h0,
                    band,
                )
                .map_err(Escalation::erased)?
                {
                    level = false;
                    break;
                }
            }
            if !level {
                break;
            }
        }
        if !level {
            continue;
        }
        // `net`'s height depends on its `v` alone, so the plane's root
        // along one of its columns is the row the plane holds.
        let (u0, _) = net.knots_u_f64_interim().domain();
        let Some(column) = exact_iso_u(&net, u0) else {
            continue;
        };
        let speed = certified_speed(&column);
        let roots = match geom_brep::boundary_section(
            &column,
            &frame,
            SupSpeed::new(speed),
            band.zero(),
            extent.length(),
            band,
        ) {
            Ok(BoundarySection::Roots {
                interior,
                at_start,
                at_end,
            }) => at_start
                .into_iter()
                .chain(interior)
                .chain(at_end)
                .collect::<Vec<_>>(),
            Ok(BoundarySection::On { .. }) => {
                return Ok(Some(Err(SectionVerdict::Unsupported {
                    what: "the moved plane holds a whole column of the wall",
                })));
            }
            Err(e) => return Ok(Some(Err(SectionVerdict::Ssi(e)))),
        };
        let [root] = roots[..] else {
            return Ok(Some(Err(if roots.is_empty() {
                SectionVerdict::NoBranch
            } else {
                SectionVerdict::Unsupported {
                    what: "the moved plane cuts the wall in more than one row",
                }
            })));
        };
        let v = bisect(&column, origin, normal, root.bracket);
        // A row whose weights vary along both parameters is not exact
        // structure; the march states the section instead.
        return Ok(wall_row(wall, fixed, v).map(|row| Ok(LevelRow { fixed, at: v, row })));
    }
    Ok(None)
}

/// The wall's row where the parameter `fixed` holds `at`, extracted
/// exactly (`None` where the wall's weights do not factor, so no row of
/// it is exact structure).
fn wall_row(wall: &NurbsSurface<f64>, fixed: ChartAxis, at: f64) -> Option<NurbsCurve3<f64>> {
    // `transposed()` puts the `v` axis first, so `interior_iso_u` of it
    // is the row of fixed `v`.
    match fixed {
        ChartAxis::U => exact_iso_u(wall, at),
        ChartAxis::V => exact_iso_u(&wall.transposed(), at),
    }
}

/// [`geom_brep::interior_iso_u`], `None` where the net's weights do not
/// factor, so that no row of it is exact structure.
///
/// # Panics
///
/// On its other refusals, which a net [`NurbsSurface::new`] built does
/// not reach.
fn exact_iso_u(net: &NurbsSurface<f64>, at: f64) -> Option<NurbsCurve3<f64>> {
    use geom_brep::IsoRowError as E;
    match geom_brep::interior_iso_u(net, at) {
        Ok(row) => Some(row),
        Err(E::WeightsNotSeparable { .. }) => None,
        Err(e @ (E::Structure { .. } | E::Interior { .. } | E::Escalated { .. })) => {
            unreachable!("a built net's iso row is spline structure: {e}")
        }
    }
}

/// The halvings that place a plane's crossing of a wall's boundary
/// ([`bisect`]), and so the resolution it is placed to: `2⁻⁶⁴` of the
/// bracket, or adjacent floats where those come first, as they do but for
/// a root near a parameter of zero.
///
/// The end it stops at is the row that is built.
// work-bound: construction — the end reached is the root: adjacent floats come first, save about a root at zero
const ROOT_HALVINGS: usize = 64;

/// The plane distance's root inside `bracket`, placed by
/// [`ROOT_HALVINGS`]; an end of `bracket` the plane holds exactly is that
/// end.
fn bisect(
    c: &NurbsCurve3<f64>,
    origin: Point3<f64>,
    normal: Vec3<f64>,
    bracket: (f64, f64),
) -> f64 {
    let phi = |t: f64| geom::plane_offset(origin, normal, c.eval(t));
    let (mut a, mut b) = bracket;
    let fa = phi(a);
    // An end the plane holds exactly is the root: the sign walk below
    // reads a zero `fa` as positive and would walk away from it.
    if fa == 0.0 {
        return a;
    }
    if phi(b) == 0.0 {
        return b;
    }
    for _ in 0..ROOT_HALVINGS {
        let m = geom::mid_param(a, b);
        if m <= a || m >= b {
            break;
        }
        if (phi(m) < 0.0) == (fa < 0.0) {
            a = m;
        } else {
            b = m;
        }
    }
    if phi(a).abs() <= phi(b).abs() { a } else { b }
}

/// A certified sup of a spline's speed, polynomial or rational: the
/// curve's [`NurbsCurve3::speed_upper_bound`] read at `Interval`, whose
/// upper end bounds the exact quotient bound from above.
fn certified_speed(c: &NurbsCurve3<f64>) -> f64 {
    geom_core::interval::certified_hi(
        geom_core::scalar_map::Included::included::<geom_core::Interval>(c)
            .speed_upper_bound()
            .get(),
    )
}

/// **Which of a plane's roots along a spline carrier is the corner's.**
#[derive(Clone, Copy, Debug)]
pub(crate) enum Sought<'a, T: Real> {
    /// The one nearest this parameter: where a corner is known already and
    /// its place on another carrier is read, or an importer's guess.
    Beside(T),
    /// The one the old corner travels to as the plane moves.
    Along(Travel<'a, T>),
}

/// **An old corner's travel along a held edge, as one plane at it moves.**
///
/// The corner stands at height 0 over the old plane, and the moved plane at
/// height `d`. As the plane moves the corner goes along the edge's carrier
/// the way the height changes toward `d` ([`travel`]), and it lands at the
/// first root met that way, wherever the edge itself ends: an inward move
/// shortens the edge, and an outward one runs it on past its old end.
///
/// **The first root is the right one because of what lies before it.** All of
/// the carrier between the old corner and that root is on one side of the
/// moved plane, the side a cut there takes away or keeps whole. So the edge
/// starts at that root in the body cut at the moved plane, and that holds
/// however the carrier rises and dips on the way.
///
/// **Moved in, the walk runs along the edge itself**, and an edge does not
/// pass its own end face inside the body. So a walk that goes back through the
/// old plane has gone past the edge's other end, and the corner has no root:
/// what lies there is another branch's. One that only touches the old plane
/// and turns back goes on.
///
/// **Moved out, the walk covers carrier the edge has not had**, and the old
/// plane bounds nothing there. The section may go back through it and out
/// again. On the side of the wall that the section dips into, the trough is
/// then material the moved body gives up, a notch that the plane's last place
/// had filled; on the other side it is material the moved body takes, which
/// the last place had left out. Either way the body is the one cut at the
/// moved plane.
///
/// **Where two planes at the corner move together** no edge there is held, and
/// the corner travels along the curve their common line sweeps on the held
/// surface ([`common_line_shift`]). Everything above is as it was, with the
/// line in the plane's place.
///
/// The curve runs inward where each of the two planes, moved by itself, would
/// have run its corner back along the other's old edge. The two old edges
/// bound a wedge of the held surface at the corner, which the held face fills,
/// or, at a reflex corner, leaves empty, and only there does the curve enter
/// it. A return to the old line is then another corner of both old planes: the
/// curve has left the wedge, and what lies past is another branch's. Any other
/// pair of moves, one of them in and the other out among them, takes the curve
/// over carrier outside the wedge, where the first root's own reason is
/// enough.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Travel<'a, T: Real> {
    /// The old corner's parameter.
    pub(crate) from: T,
    /// The way the corner goes.
    pub(crate) way: geom::ParamSide,
    /// The plane before the move.
    pub(crate) old: &'a geom::Frame<T>,
    /// Whether that way leaves the edge, past the end the corner stands at.
    pub(crate) outward: bool,
}

/// **How a corner at `from` travels along `carrier` as the plane `old` moves
/// to `new`**: its way is the side of `from` on which the height over `old`
/// changes toward `new`'s, the rate levered at `arm`, and `outward` says
/// whether a way leaves the edge. A crease reads each side by itself, and one
/// side alone may lead there. A plane that moves by no more than ε carries
/// the corner nowhere: `None`, and it stays at `from`.
///
/// # Errors
///
/// A rate or a move in the band.
pub(crate) fn travel<'a, T: Decide>(
    (old, new): (&'a Surface<T>, &Surface<T>),
    (carrier, from): (&Curve3<T>, T),
    outward: impl FnOnce(geom::ParamSide) -> bool,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<Result<Option<Travel<'a, T>>, CornerVerdict<T>>, Indeterminate> {
    use geom::ParamSide;
    let (Surface::Plane { frame: old }, Surface::Plane { frame: new }) = (old, new) else {
        return Ok(Err(CornerVerdict::Unsupported {
            what: "a moved surface's root along a spline edge is solved for a plane only",
        }));
    };
    let normal = old.axis();
    let up = match decide(
        OffsetDeriveRead::CornerMove,
        Margin::of(geom::plane_offset(old.origin(), normal, new.origin())),
        band,
    )
    .map_err(Escalation::erased)?
    {
        Sign::Positive => T::one(),
        Sign::Negative => -T::one(),
        Sign::Zero => return Ok(Ok(None)),
    };
    let mut leads = [false; 2];
    for (lead, (side, sense)) in leads
        .iter_mut()
        .zip([(ParamSide::Below, -up), (ParamSide::Above, up)])
    {
        let (_, along) = carrier.ders1_from(from, side);
        let sine = along.dot(normal) / along.norm() * sense;
        *lead = match decide(
            OffsetDeriveRead::CornerWay,
            Margin::levered(sine, arm),
            band,
        )
        .map_err(Escalation::erased)?
        {
            Sign::Positive => true,
            Sign::Negative => false,
            Sign::Zero => return Ok(Err(CornerVerdict::Graze { sine })),
        };
    }
    let way = match leads {
        [true, false] => ParamSide::Below,
        [false, true] => ParamSide::Above,
        [true, true] => {
            return Ok(Err(CornerVerdict::Unsupported {
                what: "the edge has a crease at the corner, and both ways along it lead to the \
                       moved plane",
            }));
        }
        [false, false] => return Ok(Err(CornerVerdict::NoRoot)),
    };
    Ok(Ok(Some(Travel {
        from,
        way,
        old,
        outward: outward(way),
    })))
}

/// **Two planes' common line, before and after both move**
/// ([`common_line_shift`]): the plane that holds the two lines, and a plane
/// square to it through each.
pub(crate) struct LineShift<T: Real> {
    /// The plane of the old line and the new.
    pub(crate) through: Surface<T>,
    /// The plane through the old line, facing the new.
    pub(crate) old: Surface<T>,
    /// The plane through the new line, parallel to `old`.
    pub(crate) new: Surface<T>,
    /// From the old corner square to its line, to the new line.
    pub(crate) shift: Vec3<T>,
}

/// **Where two planes that both move at a corner take their common line.**
///
/// The planes keep their normals, so the line keeps its direction and the old
/// line and the new span one plane, `through`. A corner of the two planes and
/// a held surface stays on that line however far along the move it is read, so
/// it travels along one curve, the section of `through` and the held surface.
/// The height over the old line in that plane is the height over `old`, and
/// the new corner is where it reaches `new`: the travel of a corner whose one
/// plane moves ([`Travel`]), with the line in the plane's place.
///
/// `corner` is the old corner, and the new line is read from there, so the
/// corner's own distance from the old planes, within ε, enters nothing. `arm`
/// levers the sine between the two normals.
///
/// # Errors
///
/// That sine in the band.
pub(crate) fn common_line_shift<T: Decide>(
    moves: [(&Surface<T>, &Surface<T>); 2],
    corner: Point3<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<Result<LineShift<T>, CornerVerdict<T>>, Indeterminate> {
    let [
        (Surface::Plane { frame: a }, Surface::Plane { frame: a_new }),
        (Surface::Plane { frame: b }, Surface::Plane { frame: b_new }),
    ] = moves
    else {
        return Ok(Err(CornerVerdict::Unsupported {
            what: "a corner that two moved surfaces share travels where both are planes only",
        }));
    };
    let (na, nb) = (a.axis(), b.axis());
    let line = na.cross(nb);
    let sine = line.norm();
    match decide(
        OffsetDeriveRead::CornerLine,
        Margin::levered(sine, arm),
        band,
    )
    .map_err(Escalation::erased)?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => {
            return Ok(Err(CornerVerdict::Unsupported {
                what: "the two moved planes at the corner share no one line",
            }));
        }
    }
    let height = |n: Vec3<T>, new: &geom::Frame<T>| geom::plane_offset(corner, n, new.origin());
    let shift =
        (nb.cross(line) * height(na, a_new) + line.cross(na) * height(nb, b_new)) / sine.powi(2);
    let (along, ahead) = (line.normalize(), shift.normalize());
    let plane = |origin, normal: Vec3<T>, seam| Surface::Plane {
        frame: geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            origin,
            geom_core::UnitVec3::along(normal),
            seam,
        )),
    };
    Ok(Ok(LineShift {
        through: plane(corner, along.cross(ahead), along),
        old: plane(corner, ahead, along),
        new: plane(corner + shift, ahead, along),
        shift,
    }))
}

/// **The plane's root along a spline carrier** that `sought` names: a
/// crossing the curve × face table proposes over the carrier's whole
/// domain (the ring composite, a spline against a plane), stored through
/// the storing door (`geom_brep::curve_face::StoresCrossing`), which
/// admits it inside the bracket its walk proved and hands it on with that
/// bracket's reach. Where the carrier meets the plane nowhere it reads,
/// or only within the band of one of its ends, where it stops short of
/// the plane: the corner holds that end to ε (`corner_of_root`).
///
/// The table's windows are read by what they are
/// ([`crate::carrier_crossing::Crossings`]). One at an end that carries no
/// root is the end's own reading, which the corner decides at ε as a short
/// root, or, beside a root read elsewhere, leaves which root the corner takes
/// unread.
///
/// **A corner that travels** ([`Travel`]) is read on its walk alone, from the
/// old corner to the first root that way, or to the carrier's end where
/// there is none. A window off the walk is no reading of it, and one on it
/// is read as above. An inward walk that goes back through the old plane has
/// no root for the corner ([`CornerVerdict::NoRoot`]).
///
/// A spline carrier's one pose decided ahead of the composite's pieces is
/// lying in the plane, so a tangent or a through pose is a fault.
///
/// # Errors
///
/// A reading in the band, the table's or the door's.
pub(crate) fn plane_spline_root(
    plane: &Surface<f64>,
    spline: &std::sync::Arc<NurbsCurve3<f64>>,
    sought: Sought<'_, f64>,
    band: Band,
) -> Result<Result<SplineRoot<f64>, CornerVerdict<f64>>, Indeterminate> {
    use crate::carrier_crossing::Crossings;
    let Surface::Plane { frame } = plane else {
        return Ok(Err(CornerVerdict::Unsupported {
            what: "a moved surface's root along a spline edge is solved for a plane only",
        }));
    };
    let carrier = Curve3::Nurbs(std::sync::Arc::clone(spline));
    let domain = spline.knot_values().domain();
    let span = geom_brep::curve_pair::Span::new(&carrier, domain);
    let read = match Crossings::read(&span, plane, band)? {
        Ok(read) => read,
        Err(verdict) => return Ok(Err(verdict)),
    };
    let seed = match sought {
        Sought::Beside(seed) => seed,
        Sought::Along(travel) => travel.from,
    };
    // Whether a root lies the way the corner goes: any does where none is
    // travelled to.
    let ahead = |v: f64| match sought {
        Sought::Beside(_) => true,
        Sought::Along(travel) => match travel.way {
            geom::ParamSide::Below => v < travel.from,
            geom::ParamSide::Above => v > travel.from,
        },
    };
    let off = |v: f64| (seed - v).abs();
    let roots: Vec<(f64, usize)> = read.roots().filter(|&(v, _)| ahead(v)).collect();
    let nearest = roots
        .iter()
        .min_by(|a, b| off(a.0).total_cmp(&off(b.0)))
        .copied();
    // A travelling corner's walk: to its first root, or to the carrier's end.
    let walk = match sought {
        Sought::Beside(_) => None,
        Sought::Along(travel) => {
            let stop = nearest.map_or(
                match travel.way {
                    geom::ParamSide::Below => domain.0,
                    geom::ParamSide::Above => domain.1,
                },
                |(v, _)| v,
            );
            Some((travel, (seed.min(stop), seed.max(stop))))
        }
    };
    let on_the_walk = |window: &(f64, f64)| {
        walk.is_none_or(|(_, (from, to))| window.1 > from && window.0 < to)
            && !read.touch_beyond(window, seed, nearest.map(|(v, _)| v))
    };
    if let Some(inner) = read.unread_inside(on_the_walk) {
        return read.unread(inner);
    }
    let most = geom_core::work::Allowed::fixed(RETURN_PIECES);
    if let Some((travel, over)) = walk
        && !travel.outward
        && let Err(verdict) = stays_off_the_old_plane(&carrier, travel, frame, over, most, band)?
    {
        return Ok(Err(verdict));
    }
    if let Some(end) = read.unread_at_an_end(on_the_walk) {
        // A root read beside an end the reading left open: which the
        // corner takes is not read.
        if !roots.is_empty() {
            return read.unread(end);
        }
    } else if let Some((_, k)) = nearest {
        return Ok(read.stored(k, &span, plane, band)?.map(SplineRoot::At));
    }
    let (origin, normal) = (frame.origin(), frame.axis());
    let gap = |t: f64| geom::plane_offset(origin, normal, carrier.eval(t)).abs();
    if let Sought::Along(travel) = sought {
        let end = match travel.way {
            geom::ParamSide::Below => domain.0,
            geom::ParamSide::Above => domain.1,
        };
        return Ok(Ok(SplineRoot::Short {
            end,
            near_gap: gap(end),
            near: travel.outward,
        }));
    }
    let (near_end, far_end) = if off(domain.0) <= off(domain.1) {
        (domain.0, domain.1)
    } else {
        (domain.1, domain.0)
    };
    Ok(Ok(SplineRoot::Short {
        end: near_end,
        near_gap: gap(near_end),
        near: gap(near_end) <= gap(far_end),
    }))
}

/// The most pieces of a walk [`stays_off_the_old_plane`] reads. A piece of
/// length `h` is bounded to a share of `h²`, so a touch settles in some tens
/// of halvings and a walk of many knots in a few pieces a knot.
// work-bound: cap — the corner refuses as `CornerVerdict::ReturnUnread`
pub(crate) const RETURN_PIECES: geom_core::work::Cap = geom_core::work::Cap::new(
    &geom_core::work::Counted {
        name: "corner_return_pieces",
        unit: "pieces of an edge a moved corner travels along",
    },
    4096,
);

/// **Whether a corner's inward walk `over` its carrier keeps to the moved plane's
/// side of the old one** ([`Travel`]): `Err` with why not. The depth read is
/// how far the walk goes past the old plane, away from the moved one. The
/// corner itself stands at depth zero, and so does a place where the carrier
/// touches the old plane and turns back, so neither ends the travel. A walk
/// that goes deeper than the band has come back through the old plane, and
/// there the travel ends with no root.
///
/// A walk that goes past the old plane by no more than ε goes on. The edge's
/// piece there is within ε of the old face, so at the tolerance the body has
/// it in that face, as it has a touch. The moved plane is past the band from
/// all of it, so where the corner lands does not turn on it.
///
/// The depth is bounded on each piece of the walk: from above by the support
/// of the carrier's cover over it, and from below by its ends. A piece
/// that the two do not settle is halved, and a walk that takes more than
/// `most` pieces is [`CornerVerdict::ReturnUnread`].
///
/// # Errors
///
/// A walk that stands in the band somewhere, and nowhere past it.
fn stays_off_the_old_plane(
    carrier: &Curve3<f64>,
    travel: Travel<'_, f64>,
    new: &geom::Frame<f64>,
    walk: (f64, f64),
    most: geom_core::work::Allowed,
    band: Band,
) -> Result<Result<(), CornerVerdict<f64>>, Indeterminate> {
    let old = travel.old;
    // Which way the plane moves is decided where the travel is ([`travel`]).
    let toward = geom::plane_offset(old.origin(), old.axis(), new.origin()).signum();
    let away = old.axis() * -toward;
    let depth = |t: f64| geom::plane_offset(old.origin(), away, carrier.eval(t));
    // How far past: nothing on the moved plane's side. A depth of no number
    // is kept, and escalates.
    let past = |most: f64, d: f64| {
        if d <= most || most.is_nan() { most } else { d }
    };
    let read = |d: f64| decide(OffsetDeriveRead::CornerReturn, Margin::of(d), band);
    let mut in_band = None;
    let mut pieces = vec![walk];
    let mut work = geom_core::work::Counter::new(most);
    while let Some(piece) = pieces.pop() {
        if !work.admits(1) {
            return Ok(Err(CornerVerdict::ReturnUnread {
                spent: work.ran_out(),
            }));
        }
        work.spend(1);
        let Ok(cover) = carrier.cover_over(geom::cover::ParamWindow::new(piece.0, piece.1)) else {
            return Ok(Err(CornerVerdict::Unsupported {
                what: "the edge's carrier has no cover over the corner's way along it",
            }));
        };
        let most = past(0.0, cover.support_from(old.origin(), away));
        let at_end = read([piece.0, piece.1].map(depth).into_iter().fold(0.0, past));
        if matches!(at_end, Ok(Sign::Positive)) {
            return Ok(Err(CornerVerdict::NoRoot));
        }
        match (read(most), at_end) {
            (Ok(Sign::Zero | Sign::Negative), _) => {}
            // The walk stands in the band at an end, and nowhere on the
            // piece past it. The cover alone in the band is no reading of the
            // walk: it stands off the piece.
            (Err(_), Err(diag)) => in_band = in_band.or(Some(diag)),
            _ => {
                let mid = geom::bracket_mid(piece);
                pieces.extend([(piece.0, mid), (mid, piece.1)]);
            }
        }
    }
    in_band.map_or(Ok(Ok(())), |diag| Err(diag.erased()))
}

#[cfg(test)]
mod wiring {
    use super::{SectionLane, pair_section, plane_spline_root, plane_wall_section};

    /// `Ok(())` when every field holds its routine; otherwise the name
    /// of the first field that does not.
    fn holds_the_section_lane() -> Result<(), &'static str> {
        let lane = SectionLane::f64();
        if !std::ptr::fn_addr_eq(
            lane.section,
            plane_wall_section as fn(_, _, _, _, _, _) -> _,
        ) {
            return Err("section is not `plane_wall_section`");
        }
        if !std::ptr::fn_addr_eq(lane.root, plane_spline_root as fn(_, _, _, _) -> _) {
            return Err("root is not `plane_spline_root`");
        }
        if !std::ptr::fn_addr_eq(lane.pair, pair_section as fn(_, _, _, _, _, _) -> _) {
            return Err("pair is not `pair_section`");
        }
        Ok(())
    }

    #[test]
    fn f64_is_wired_to_the_section_lane() {
        assert_eq!(
            holds_the_section_lane(),
            Ok(()),
            "`SectionLane::f64()` holds something other than its three routines"
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod holds {
    use super::holds_the_move;
    use geom::{NurbsSurface, Surface};
    use geom_brep::ssi::ChartAxis;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};
    use std::sync::Arc;

    /// The bilinear chart whose boundary row runs `0 → x̂` with the
    /// row next in from it `p10 → p11`, beside the plane `z = 0`: laid
    /// out as the `u = 0` row, and as the `v = 0` column of the same
    /// net transposed, which must answer alike.
    fn holds_beside_z0(p10: Point3<f64>, p11: Point3<f64>) -> bool {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("a clamped linear vector");
        let (o, x) = (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let answer = |axis, control| {
            let chart = Surface::Nurbs(Arc::new(
                NurbsSurface::new(kv.clone(), kv.clone(), control, vec![1.0; 4])
                    .expect("a bilinear chart"),
            ));
            holds_the_move(&chart, &plane, Some((axis, 0.0)), 0.1, band).is_some()
        };
        let row = answer(ChartAxis::U, vec![o, x, p10, p11]);
        let column = answer(ChartAxis::V, vec![o, p10, x, p11]);
        assert_eq!(row, column, "the row and its transpose's column disagree");
        row
    }

    /// A row whose cross-row steps all run up `ẑ` holds: the chart's
    /// normal lies in `z = 0` all along it.
    #[test]
    fn steps_running_one_way_along_the_normal_hold() {
        assert!(holds_beside_z0(
            Point3::new(0.0, 0.0, 1.0),
            Point3::new(1.0, 0.0, 2.0)
        ));
    }

    /// **Steps along `±ẑ` that disagree in sense do not hold** (review
    /// of PR 4525, F1). Here `S_u` along the row is `(0, e, 1 − 2v)`:
    /// at `v = ½` its `ẑ` parts cancel and the normal is `−ẑ`, so the
    /// moved row point stands `|d|` off the plane. Each step alone is
    /// along `ẑ` to within its lean `e`, at `e = 0` and below the band.
    #[test]
    fn steps_along_the_normal_that_disagree_in_sense_do_not_hold() {
        for e in [0.0, 1e-13] {
            assert!(
                !holds_beside_z0(Point3::new(0.0, e, 1.0), Point3::new(1.0, e, -1.0)),
                "e = {e}"
            );
        }
    }
}

/// **A held neighbour meets the moved surface square.** Every closed-form
/// pose [`holds_the_move`] admits has the held surface contain the moved
/// surface's normal along the edge, so the two meet at a right angle:
/// the must-carry rule reads the pair `Intersection` there, never
/// under-determined, and the pair routes and serves the pose. So an
/// edge an offset door re-asks beside a held neighbour (`replace_face`'s
/// chart and pair arms) stores the section, which `neighbour_section`'s
/// route question is the precondition of, declared or derived alike.
#[cfg(test)]
#[allow(clippy::expect_used)]
mod square {
    use super::holds_the_move;
    use crate::geometry::SurfaceKey;
    use geom::{Curve3, Surface};
    use geom_core::{Band, Point3, Tol, Vec3};

    /// A pose by name: the moved surface, the held one, and an edge on
    /// both over its span.
    type Pose = (
        &'static str,
        Surface<f64>,
        Surface<f64>,
        Curve3<f64>,
        (f64, f64),
    );

    #[test]
    fn every_held_pose_routes_and_reads_the_section() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let mut keys: slotmap::SlotMap<SurfaceKey, ()> = slotmap::SlotMap::with_key();
        let (ka, kb) = (keys.insert(()), keys.insert(()));
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let o = Point3::origin();
        let plane = |origin, normal: Vec3<f64>, u_ref| Surface::Plane {
            frame: geom::Frame::new(origin, normal, u_ref),
        };
        let line = |origin, dir| Curve3::Line(geom::Line { origin, dir });
        let circle = |center, axis, radius, u_ref| {
            Curve3::Circle(geom::Circle::new(
                geom::Frame::new(center, axis, u_ref),
                geom_core::Size::fixture(radius),
            ))
        };
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(o, z, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let torus = Surface::Torus {
            frame: geom::Frame::new(o, z, x),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let poses: Vec<Pose> = vec![
            (
                "plane beside a plane holding its normal",
                plane(o, z, x),
                plane(o, x, y),
                line(o, geom::stated_direction(y)),
                (0.0, 1.0),
            ),
            (
                "plane beside a cylinder along its normal",
                plane(o, z, x),
                cylinder.clone(),
                circle(o, z, 1.0, x),
                (0.0, 1.0),
            ),
            (
                "cylinder beside a plane across its axis",
                cylinder.clone(),
                plane(o, z, x),
                circle(o, z, 1.0, x),
                (0.0, 1.0),
            ),
            (
                "cylinder beside a plane holding its axis",
                cylinder.clone(),
                plane(o, x, y),
                line(Point3::new(0.0, 1.0, 0.0), geom::stated_direction(z)),
                (0.0, 1.0),
            ),
            (
                "sphere beside a plane through its centre",
                Surface::Sphere {
                    frame: geom::Frame::new(o, z, x),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                },
                plane(o, z, x),
                circle(o, z, 1.0, x),
                (0.0, 1.0),
            ),
            (
                "cone beside a plane holding its axis",
                Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(o, z, x),
                    geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_4),
                )),
                plane(o, x, y),
                line(o, geom::stated_direction(Vec3::new(0.0, s, s))),
                (0.5, 1.5),
            ),
            (
                "torus beside a meridian plane",
                torus.clone(),
                plane(o, x, y),
                circle(Point3::new(0.0, 3.0, 0.0), x, 1.0, y),
                (0.0, 1.0),
            ),
            (
                "torus beside its equatorial plane",
                torus,
                plane(o, z, x),
                circle(o, z, 4.0, x),
                (0.0, 1.0),
            ),
        ];
        for (name, moved, held, carrier, (t0, t1)) in poses {
            assert!(
                holds_the_move(&moved, &held, None, 0.1, band).is_some(),
                "{name}: holds"
            );
            let reach = geom_brep::Reach::of_span(&carrier, (t0, t1)).expect("the span is covered");
            let route = geom_brep::intersect::route_pose(&moved, &held, &reach, band)
                .expect("the pose is decided");
            assert!(route.implemented, "{name}: {}", route.note);
            let read = geom_brep::reask_pair(
                [(ka, &moved), (kb, &held)],
                &carrier,
                (t0, t1),
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                None,
                band,
            )
            .expect("the rule reads the pair");
            assert!(
                matches!(read, geom_brep::EdgeDescriptionSpec::Intersection { .. }),
                "{name}: {read:?}"
            );
        }
    }
}

/// The plane × spline-wall door where the old edge's middle settles in a
/// region the boundary pass reports.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod regions {
    use super::{SectionVerdict, Wall, net_reach_from, pair_section, plane_wall_section, wall_row};
    use geom::{Curve3, NurbsSurface, Surface};
    use geom_brep::ssi::ChartAxis;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};
    use std::sync::Arc;

    /// A biquadratic over `[0, 1]²` whose height is `z(i, j)` at control
    /// point `(i, j)`.
    fn net(z: &dyn Fn(usize, usize) -> f64) -> NurbsSurface<f64> {
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("clamped");
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                Point3::new(0.5 * i as f64, 0.5 * j as f64, z(i, j))
            })
            .collect();
        NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).expect("a biquadratic")
    }

    fn ground() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    /// **A wall whose net holds a point that is not finite is refused by
    /// that point, as the SSI door refuses its operand**: the pair section
    /// refuses a wall whose last control point's height is NaN as
    /// `OperandNotFinite` at control point 8, before any slab is read; the
    /// plane × wall section's level-row reading reads the net first and
    /// refuses in band, so its slab's refusal is not reached. Red against
    /// a slab read from the net regardless (a NaN half-extent then
    /// refuses as the domain's).
    #[test]
    fn a_wall_with_a_point_that_is_not_finite_is_refused_by_that_point() {
        let finite = net(&|_, _| 0.0);
        let corrupt = net(&|i, j| if (i, j) == (2, 2) { f64::NAN } else { 0.0 });
        let row = geom_brep::boundary_iso_v(&finite, false).expect("the bottom row");
        let span = row.domain();
        let old = Curve3::Nurbs(Arc::new(row));
        let is_the_point = |got: &Result<Result<geom::NurbsCurve3<f64>, SectionVerdict>, _>| {
            matches!(
                got,
                Ok(Err(SectionVerdict::Ssi(
                    geom_brep::ssi::SsiError::OperandNotFinite {
                        datum: geom_brep::ssi::OperandDatum::ControlPoint(8),
                        ..
                    }
                )))
            )
        };
        let tilted = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::new(0.0, 0.6, 0.8), Vec3::unit_x()),
        };
        let wall = |net| Wall { net, chart: None };
        let lever = || geom_core::test_support::fixture_lever(1.0);
        let plane = plane_wall_section(&tilted, wall(&corrupt), &old, span, lever(), band());
        assert!(
            matches!(plane, Err(ref e) if e.predicate == crate::offset_derive::OffsetDeriveRead::SectionLevelRow.erased()),
            "the plane's level-row reading refuses the net first: {plane:?}"
        );
        let pair = pair_section(wall(&finite), wall(&corrupt), &old, span, lever(), band());
        assert!(is_the_point(&pair), "the pair's wall: {pair:?}");
    }

    /// **A wall's reach from a point is its control net's far corner**:
    /// the level net over `[0, 1]²` stands `√2` from the origin at its
    /// corner `(1, 1, 0)`, and `√1.25` from `(0.5, 0, 0)`. Red against the
    /// slab read as twice the reach plus a lever, and against a reach
    /// read from the net's own centre.
    #[test]
    fn a_walls_reach_is_its_nets_far_corner() {
        let wall = net(&|_, _| 0.0);
        let close = |got: f64, want: f64| (got - want).abs() <= 1e-12;
        let from_origin = net_reach_from(&wall, Point3::origin(), "a wall").expect("a finite net");
        assert!(
            close(from_origin, 2f64.sqrt()),
            "from the origin: {from_origin}"
        );
        let from_edge =
            net_reach_from(&wall, Point3::new(0.5, 0.0, 0.0), "a wall").expect("a finite net");
        assert!(
            close(from_edge, 1.25f64.sqrt()),
            "from the edge: {from_edge}"
        );
    }

    /// **A plane holding a wall's boundary row is that row.** The wall
    /// rises from `z = 0` along its bottom row and leans along its others,
    /// so no row is level and the march reads the section; the old edge
    /// is that bottom row. Its middle settles in the pass's `Side`
    /// region, and the edge is the wall's exact bottom row, as
    /// `level_row` extracts a row. Red if the region refuses.
    #[test]
    fn a_side_region_is_the_walls_boundary_row() {
        let wall = net(&|i, j| (0.5 + 0.2 * i as f64) * j as f64);
        let row = geom_brep::boundary_iso_v(&wall, false).expect("the bottom row");
        let span = row.domain();
        let old = Curve3::Nurbs(Arc::new(row));
        let carrier = match plane_wall_section(
            &ground(),
            Wall {
                net: &wall,
                chart: None,
            },
            &old,
            span,
            geom_core::test_support::fixture_lever(1.0),
            band(),
        ) {
            Ok(Ok(c)) => c.carrier,
            other => panic!("the bottom row is the section, got {other:?}"),
        };
        let exact = wall_row(&wall, ChartAxis::V, 0.0).expect("an exact row");
        let xyz = |c: &geom::NurbsCurve3<f64>| -> Vec<[f64; 3]> {
            c.control().iter().map(|p| [p.x, p.y, p.z]).collect()
        };
        assert_eq!(
            xyz(&carrier),
            xyz(&exact),
            "the edge is the wall's exact bottom row"
        );
    }

    /// **A plane meeting a wall at a corner only refuses by the corner.**
    /// The tilted wall `z = x + y` meets `z = 0` at its corner `(0, 0)`
    /// alone, and an old edge through that corner settles in the pass's
    /// `Corner` region: a point, which no edge carries.
    #[test]
    fn a_corner_region_refuses_by_the_corner() {
        let wall = net(&|i, j| 0.5 * (i + j) as f64);
        let old = Curve3::line(
            Point3::origin(),
            geom_core::UnitVec3::along(Vec3::new(1.0, -1.0, 0.0) / 2.0_f64.sqrt()),
        );
        let got = plane_wall_section(
            &ground(),
            Wall {
                net: &wall,
                chart: None,
            },
            &old,
            (-0.1, 0.1),
            geom_core::test_support::fixture_lever(1.0),
            band(),
        );
        assert!(
            matches!(got, Ok(Err(SectionVerdict::Corner { .. }))),
            "expected the corner's refusal, got {got:?}"
        );
    }
}

/// **The spline lane reaches rational carriers.** Both doors that meter
/// a spline's speed ([`certified_speed`]) answer on a rational one:
/// `level_row`'s column and `plane_spline_root`'s edge each read the
/// quotient bound, where they refused before it.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod rational_carriers {
    use super::{CornerVerdict, SplineRoot, Wall, plane_spline_root, plane_wall_section};
    use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    fn quad() -> KnotVector {
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("clamped")
    }

    /// A biquadratic wall whose rows are level (height `−½, 0, ½` by
    /// row) and whose weights vary along its columns, so `level_row`
    /// meters a RATIONAL column: `z = 0` holds its middle row.
    fn level_rational_wall() -> NurbsSurface<f64> {
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                #[allow(clippy::cast_precision_loss)]
                Point3::new(0.5 * i as f64, 0.1 * (i * j) as f64, 0.5 * j as f64 - 0.5)
            })
            .collect();
        let weights = (0..9).map(|n| [1.0, 0.5, 1.0][n % 3]).collect();
        NurbsSurface::new(quad(), quad(), control, weights).expect("a rational wall")
    }

    /// The section of `z = 0` and [`level_rational_wall`] near `old`,
    /// with its iso image `(at0, rate)` on the row `v = ½`, and every
    /// carrier control point checked on the plane.
    fn middle_row_iso(old: &Curve3<f64>) -> (NurbsCurve3<f64>, f64, f64) {
        let wall = level_rational_wall();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let row = match plane_wall_section(
            &plane,
            Wall {
                net: &wall,
                chart: None,
            },
            old,
            (0.0, 1.0),
            geom_core::test_support::fixture_lever(1.0),
            band(),
        ) {
            Ok(Ok(c)) => c,
            other => panic!("the middle row is the section, got {other:?}"),
        };
        for p in row.carrier.control() {
            assert!(
                p.z.abs() <= 1e-12,
                "a row control point off the plane: {p:?}"
            );
        }
        match row.iso {
            Some(geom_brep::Pcurve::IsoLine { line, at0, rate }) => {
                assert!(
                    line.axis == geom_brep::ssi::ChartAxis::V && (line.value - 0.5).abs() <= 1e-12,
                    "the section is the row v = ½: {line:?}"
                );
                (row.carrier, at0, rate)
            }
            other => panic!("the level row is answered as the wall's iso, got {other:?}"),
        }
    }

    /// The section is the middle row of a level RATIONAL wall, every
    /// control point on the plane, answered as the wall's iso `v = ½`
    /// on the row's own parameter: the old edge runs with the row, so
    /// the image is `at0 = 0, rate = 1` over the row's own domain.
    #[test]
    fn a_level_row_of_a_rational_wall_is_the_section() {
        let old = Curve3::line(Point3::new(0.0, 0.05, 0.0), geom_core::UnitVec3::exact_x());
        let (carrier, at0, rate) = middle_row_iso(&old);
        assert!(
            at0 == 0.0 && rate == 1.0,
            "a row run forward is the iso on its own parameter: {at0} {rate}"
        );
        assert_eq!(carrier.domain(), (0.0, 1.0), "the row's own domain");
    }

    /// The same row against an old edge that runs against it: the
    /// carrier is the row reversed (`t ↦ −t`, domain `[−1, 0]`), so the
    /// image runs the chart coordinate backwards, `at0 = 0, rate = −1`,
    /// and its point at each `t` is the carrier's. Red if the reversed
    /// carrier kept a forward image.
    #[test]
    fn a_level_row_run_against_the_old_edge_is_the_iso_backwards() {
        let old = Curve3::line(
            Point3::new(1.0, 0.05, 0.0),
            geom_core::UnitVec3::along(Vec3::new(-1.0, 0.0, 0.0)),
        );
        let (carrier, at0, rate) = middle_row_iso(&old);
        assert!(
            at0 == 0.0 && rate == -1.0,
            "a reversed row is the iso run backwards: {at0} {rate}"
        );
        assert_eq!(carrier.domain(), (-1.0, 0.0), "the row's reflected domain");
        let wall = level_rational_wall();
        for t in [-1.0, -0.7, -0.5, -0.2, 0.0] {
            let (on, at) = (carrier.eval(t), wall.eval(at0 + rate * t, 0.5));
            assert!(
                (on - at).norm() <= 1e-12,
                "the carrier at {t} is off the wall's iso: {on:?} vs {at:?}"
            );
        }
    }

    /// **A plane through a level wall's boundary row holds it at the
    /// row's own coordinate, exactly** (`plane_wall_level_row`): the
    /// planes `z = −½` and `z = ½` through the bottom and top rows of a
    /// wall whose rows are level read `at = 0` and `at = 1` to the bit. Red if [`super::bisect`] walks
    /// away from a bracket end the plane holds exactly (it then read
    /// the bottom row at `4.66e-10`, an interior iso stated as the rim).
    #[test]
    fn a_plane_through_a_boundary_row_holds_it_at_its_own_coordinate() {
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                #[allow(clippy::cast_precision_loss)]
                Point3::new(0.5 * i as f64, 0.1 * (i * j) as f64, 0.5 * j as f64 - 0.5)
            })
            .collect();
        let wall = NurbsSurface::new(quad(), quad(), control, vec![1.0; 9]).expect("a wall");
        let lever = || geom_core::test_support::fixture_lever(1.0);
        let at = |origin: Point3<f64>, normal: Vec3<f64>, side: Vec3<f64>| {
            match super::plane_wall_level_row(
                geom::Frame::new(origin, normal, side),
                &wall,
                lever(),
                band(),
            ) {
                Ok(Some(Ok(row))) => (row.fixed, row.at),
                other => panic!("the plane holds a row: {other:?}"),
            }
        };
        let rows = [
            (Point3::new(0.0, 0.0, -0.5), 0.0),
            (Point3::new(0.0, 0.0, 0.5), 1.0),
        ];
        for (origin, want) in rows {
            let (fixed, got) = at(origin, Vec3::unit_z(), Vec3::unit_x());
            assert_eq!(fixed, geom_brep::ssi::ChartAxis::V, "a row of fixed v");
            assert_eq!(
                got.to_bits(),
                f64::to_bits(want),
                "the row at {origin:?}: {got:e}"
            );
        }
    }

    /// **A walk that touches the old plane goes on, and one that goes back
    /// through it ends**: a cubic at height `8t((t - ½)² + δ)` leaves its
    /// corner at `t = 0`, has its second approach to the old plane by `t = ½`,
    /// at height `4δ`, and ends at height 2, with the moved plane at 1. Read
    /// up and down, and with the corner at either end. An outward walk is not
    /// asked.
    #[test]
    fn a_walk_touches_the_old_plane_and_does_not_go_back_through_it() {
        let eps = Tol::witness().eps();
        let root = |by: f64, down: bool, turned: bool, outward: bool| {
            let sense = if down { -1.0 } else { 1.0 };
            let c1 = 2.0 + 2.0 * by;
            let heights = [0.0, c1 / 3.0, (2.0 * c1 - 8.0) / 3.0, c1];
            let mut net: Vec<_> = (heights.iter().zip([0.0, 1.0, 2.0, 3.0]))
                .map(|(&h, x)| Point3::new(x, sense * h, 0.0))
                .collect();
            if turned {
                net.reverse();
            }
            let knots = KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).expect("clamped");
            let cubic = NurbsCurve3::new(knots, net, vec![1.0; 4]).expect("a cubic");
            let level = |h: f64| {
                geom::Frame::new(
                    Point3::new(0.0, sense * h, 0.0),
                    Vec3::unit_y(),
                    Vec3::unit_x(),
                )
            };
            let (old, new) = (level(0.0), Surface::Plane { frame: level(1.0) });
            let (from, way) = if turned {
                (1.0, geom::ParamSide::Below)
            } else {
                (0.0, geom::ParamSide::Above)
            };
            let travel = super::Travel {
                from,
                way,
                old: &old,
                outward,
            };
            let sought = super::Sought::Along(travel);
            plane_spline_root(&new, &std::sync::Arc::new(cubic), sought, band())
        };
        for (down, turned) in [(false, false), (true, false), (false, true), (true, true)] {
            // `by` is the height of the second approach.
            for by in [0.2, 0.0, -0.5 * eps] {
                let got = root(by, down, turned, false);
                assert!(
                    matches!(got, Ok(Ok(SplineRoot::At(_)))),
                    "by {by:e}, down {down}, turned {turned}: {got:?}"
                );
            }
            let past = root(-0.2, down, turned, false);
            assert!(
                matches!(past, Ok(Err(CornerVerdict::NoRoot))),
                "through it, down {down}, turned {turned}: {past:?}"
            );
            let out = root(-0.2, down, turned, true);
            assert!(
                matches!(out, Ok(Ok(SplineRoot::At(_)))),
                "through it and outward, down {down}, turned {turned}: {out:?}"
            );
            let between = root(-3.0 * eps, down, turned, false);
            assert!(
                matches!(&between, Err(diag)
                    if diag.predicate == super::OffsetDeriveRead::CornerReturn.erased()),
                "in the band, down {down}, turned {turned}: {between:?}"
            );
        }
    }

    /// The curve `(3t, h(t), 0)` over `[0, 1]`, `h` the cubic `k(t - a)(t - b)(t - c)`
    /// raised by `up`.
    fn cubic_height(k: f64, [a, b, c]: [f64; 3], up: f64) -> NurbsCurve3<f64> {
        let (p0, p1) = (-k * a * b * c + up, k * (a * b + b * c + c * a));
        let (p2, p3) = (-k * (a + b + c), k);
        let heights = [
            p0,
            p0 + p1 / 3.0,
            p0 + (2.0 * p1 + p2) / 3.0,
            p0 + p1 + p2 + p3,
        ];
        let net = (heights.iter().zip([0.0, 1.0, 2.0, 3.0]))
            .map(|(&h, x)| Point3::new(x, h, 0.0))
            .collect();
        let knots = KnotVector::clamped([[0.0; 4], [1.0; 4]].concat(), 3).expect("clamped");
        NurbsCurve3::new(knots, net, vec![1.0; 4]).expect("a cubic")
    }

    /// The level plane at height `h` under [`cubic_height`].
    fn level(h: f64) -> Surface<f64> {
        Surface::Plane { frame: rise(h) }
    }

    /// [`level`]'s frame.
    fn rise(h: f64) -> geom::Frame<f64> {
        geom::Frame::new(Point3::new(0.0, h, 0.0), Vec3::unit_y(), Vec3::unit_x())
    }

    /// **A walk that comes back at once is still one that comes back**: the
    /// corner at `0.2`, the old plane again a gap past it, and the moved plane
    /// met on the next branch, past `0.7`. Inward that branch is not the
    /// corner's however short the gap, and outward it is.
    #[test]
    fn a_walk_that_comes_back_just_past_its_corner_comes_back() {
        let (old, new) = (rise(0.0), level(0.1));
        for gap in [1e-3, 1e-4, 1e-5, 1e-6] {
            let curve = std::sync::Arc::new(cubic_height(1.0, [0.2, 0.2 + gap, 0.7], 0.0));
            let root = |outward| {
                let sought = super::Sought::Along(super::Travel {
                    from: 0.2,
                    way: geom::ParamSide::Above,
                    old: &old,
                    outward,
                });
                plane_spline_root(&new, &curve, sought, band())
            };
            assert!(
                matches!(root(false), Ok(Err(CornerVerdict::NoRoot))),
                "inward, gap {gap:e}: {:?}",
                root(false)
            );
            match root(true) {
                Ok(Ok(SplineRoot::At(stored))) => {
                    let (t, ..) = stored.into_parts();
                    assert!(t > 0.7, "outward, gap {gap:e}: {t}");
                }
                other => panic!("outward, gap {gap:e}: {other:?}"),
            }
        }
    }

    /// **What the walk does not pass is no reading of it**: the curve touches
    /// the moved plane at `0.2`, behind the corner at `0.7`, and crosses it at
    /// `0.8`, ahead. The same curve asked for its root nearest the corner does
    /// not know which it is.
    #[test]
    fn a_touch_behind_the_corner_is_not_on_its_walk() {
        let (old, new) = (rise(0.0), level(1.0));
        let curve = std::sync::Arc::new(cubic_height(40.0, [0.2, 0.2, 0.8], 1.0));
        let along = super::Sought::Along(super::Travel {
            from: 0.7,
            way: geom::ParamSide::Above,
            old: &old,
            outward: false,
        });
        match plane_spline_root(&new, &curve, along, band()) {
            Ok(Ok(SplineRoot::At(stored))) => {
                let (t, ..) = stored.into_parts();
                assert!((t - 0.8).abs() < 1e-6, "{t}");
            }
            other => panic!("ahead of the corner: {other:?}"),
        }
        let near = plane_spline_root(&new, &curve, super::Sought::Beside(0.5), band());
        assert!(!matches!(near, Ok(Ok(_))), "{near:?}");
    }

    /// An edge that lies along the old plane at its corner leads neither way.
    #[test]
    fn a_corner_on_a_grazing_edge_has_no_way_to_go() {
        let (old, new) = (level(0.0), level(0.1));
        let edge = Curve3::Nurbs(std::sync::Arc::new(cubic_height(1.0, [0.2, 0.2, 0.9], 0.0)));
        let way = super::travel(
            (&old, &new),
            (&edge, 0.2),
            |_| false,
            geom_brep::edge_extent_inf(&edge, 0.0, 1.0),
            band(),
        );
        assert!(
            matches!(way, Ok(Err(CornerVerdict::Graze { .. }))),
            "{way:?}"
        );
    }

    /// **Two moved planes' common line shifts square to itself** onto both
    /// moved planes, and planes that share no one line say so.
    #[test]
    fn two_moved_planes_shift_their_common_line() {
        let side = Vec3::new(0.0, 1.0, 0.0);
        let at = |n: Vec3<f64>, h: f64| Surface::Plane {
            frame: geom::Frame::new(Point3::origin() + n * h, n, side),
        };
        let n = Vec3::new(0.6, 0.0, 0.8);
        let corner = Point3::new(0.0, 0.7, 0.0);
        let arm = || geom_core::test_support::fixture_lever(1.0);
        let shift = |b: Vec3<f64>, (da, db): (f64, f64)| {
            let a = Vec3::unit_x();
            super::common_line_shift(
                [(&at(a, 0.0), &at(a, da)), (&at(b, 0.0), &at(b, db))],
                corner,
                arm(),
                band(),
            )
        };
        for (da, db) in [(-0.3, 0.1), (-0.3, -0.1), (0.2, 0.4)] {
            let got = match shift(n, (da, db)) {
                Ok(Ok(got)) => got,
                other => panic!("({da}, {db}): {:?}", other.map(|r| r.map(|_| ()))),
            };
            let landed = corner + got.shift;
            let by = landed - Point3::origin();
            assert!((by.x - da).abs() < 1e-14 && (by.dot(n) - db).abs() < 1e-14);
            assert!((landed.y - corner.y).abs() < 1e-14, "square to the line");
            let on = |s: &Surface<f64>, p| geom_brep::implicit_residual(s, p).abs() < 1e-14;
            assert!(on(&got.through, corner) && on(&got.through, landed));
            assert!(on(&got.old, corner) && on(&got.new, landed));
        }
        let parallel = shift(Vec3::unit_x(), (0.1, 0.1)).map(|r| r.map(|_| ()));
        assert!(
            matches!(parallel, Ok(Err(CornerVerdict::Unsupported { .. }))),
            "{parallel:?}"
        );
    }

    /// A walk whose return is not settled within the pieces allowed says so:
    /// it touches the old plane inside a piece, whose cover goes past the
    /// plane where its ends do not.
    #[test]
    fn a_walk_past_its_pieces_is_unread() {
        let touch = 0.37;
        let curve = cubic_height(8.0, [0.0, touch, touch], 0.0);
        let cubic = Curve3::Nurbs(std::sync::Arc::new(curve));
        let old = rise(0.0);
        let read = |pieces: usize| {
            let travel = super::Travel {
                from: 0.0,
                way: geom::ParamSide::Above,
                old: &old,
                outward: false,
            };
            let cap = geom_core::work::Cap::new(
                &geom_core::work::Counted {
                    name: "row_pieces",
                    unit: "pieces",
                },
                pieces,
            );
            let most = geom_core::work::Allowed::fixed(cap);
            super::stays_off_the_old_plane(&cubic, travel, &rise(1.5), (0.0, 1.0), most, band())
        };
        assert!(
            matches!(read(1), Ok(Err(CornerVerdict::ReturnUnread { spent })) if spent.spent() == 1),
            "one piece: {:?}",
            read(1)
        );
        assert!(matches!(read(256), Ok(Ok(()))), "{:?}", read(256));
    }

    /// A rational quarter arc crossed by the plane `x = ½`: the root is
    /// the arc's point at 60°.
    #[test]
    fn a_rational_edge_has_its_plane_root() {
        let h = 0.5f64.sqrt();
        let arc = NurbsCurve3::new(
            quad(),
            vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            vec![1.0, h, 1.0],
        )
        .expect("a quarter arc");
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.5, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
        };
        let arc = std::sync::Arc::new(arc);
        match plane_spline_root(&plane, &arc, super::Sought::Beside(0.6), band()) {
            Ok(Ok(SplineRoot::At(stored))) => {
                let (t, _, _) = stored.into_parts();
                let p = arc.eval(t);
                assert!(
                    (p.x - 0.5).abs() <= 1e-9 && (p.y - 0.75f64.sqrt()).abs() <= 1e-9,
                    "the root reads {p:?}"
                );
            }
            Ok(Ok(SplineRoot::Short { .. })) => panic!("the arc crosses the plane; no root read"),
            other => panic!("the rational edge refused: {other:?}"),
        }
    }

    /// An edge lying in the plane has no root along it, a case the door
    /// does not solve and no kernel fault.
    #[test]
    fn an_edge_in_the_plane_has_no_root_along_it() {
        let bow = NurbsCurve3::new(
            quad(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(2.0, 0.0, 0.0),
            ],
            vec![1.0; 3],
        )
        .expect("a bow");
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let got = plane_spline_root(
            &plane,
            &std::sync::Arc::new(bow),
            super::Sought::Beside(0.6),
            band(),
        );
        assert!(
            matches!(got, Ok(Err(CornerVerdict::Unsupported { .. }))),
            "{got:?}"
        );
    }
}

/// **A corner's graze is levered at the edge's reach from where its sine
/// is read** ([`analytic_root`]), never at the edge's diameter.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod graze_reach {
    use super::{CornerVerdict, analytic_root};
    use geom::{Curve3, Surface};
    use geom_core::{Band, Indeterminate, Point3, UnitVec3, Vec3};

    fn plane() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    /// A line meeting `z = 0` at its own origin, at the sine `s`.
    fn line(s: f64) -> Curve3<f64> {
        Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: UnitVec3::along(Vec3::new((1.0 - s * s).sqrt(), 0.0, s)),
        })
    }

    /// **A line's root at the middle of its edge reads the edge's reach
    /// from it, half its length.** The line meets the plane at the sine
    /// `0.8·10⁻⁹`. Over `[−1, 1]` its root stands at the edge's middle,
    /// a metre from either end, and the graze reads `0.8·10⁻⁹` in the
    /// zero band of `(10⁻⁹, 10⁻⁸)`: a graze. The edge's length, its
    /// diameter and its chord alike, would read `1.6·10⁻⁹` in band and
    /// escalate. Over `[0, 2]` the root is at an end and the reach is the
    /// whole edge, in band: half the edge is not the arm either. A line's
    /// reach is exact, so its two bounds are one value here.
    #[test]
    fn a_lines_root_mid_edge_is_levered_at_its_reach_from_the_root() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let carrier = line(0.8e-9);
        let mid = analytic_root(&plane(), &carrier, 0.0, (&carrier, (-1.0, 1.0)), band);
        assert!(
            matches!(mid, Ok(Err(CornerVerdict::Graze { .. }))),
            "mid-edge, the reach 1 reads a graze: got {mid:?}"
        );
        let end = analytic_root(&plane(), &carrier, 0.0, (&carrier, (0.0, 2.0)), band);
        assert!(
            end.is_err(),
            "at an end, the reach 2 reads in band: got {end:?}"
        );
    }

    /// **Where the reach is known only between two bounds the graze is
    /// read at the bound from below.** An ellipse of semi-axes 2 and 1 in
    /// a plane tilted `10⁻⁶` rad about `x̂` meets `z = 0` at `(2, 0, 0)`,
    /// inside its edge over `[−3, 3.2]`, at the sine `sin 10⁻⁶`. The point
    /// farthest from the root, `(−2, 0, 0)`, falls between the edge's
    /// samples, so its reach is known between two bounds. The band is
    /// drawn from them: the graze reads in band at the bound from below
    /// and definite at the one from above, so the Newton serves the root
    /// as a graze, where the bound from above would take it as
    /// transversal.
    #[test]
    fn an_ellipses_root_is_read_transversal_at_its_reach_from_below() {
        let psi = 1e-6_f64;
        let frame = geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, -psi.sin(), psi.cos()),
            Vec3::unit_x(),
        );
        let carrier = Curve3::Ellipse(geom::Ellipse::new(
            frame,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
        ));
        let span = (-3.0, 3.2);
        let root = carrier.eval(0.0);
        assert!(
            root.distance(Point3::new(2.0, 0.0, 0.0)) < 1e-15,
            "the root at {root:?}"
        );
        let bounds = geom_brep::span_reach_bounds(&carrier, span, root);
        let (below, above) = (bounds.below().length(), bounds.above().length());
        assert!(
            above > 1.0 * below,
            "an ellipse's reach is known between {below} and {above}"
        );
        let s = psi.sin();
        let band = Band::new(0.5 * s * below, 0.5 * s * (below + above)).unwrap();
        let got = analytic_root(&plane(), &carrier, 0.0, (&carrier, span), band);
        assert!(
            matches!(got, Ok(Err(CornerVerdict::Graze { .. }))),
            "the bounds {below} and {above} straddle the band: got {got:?}"
        );
    }

    /// **A dip under the band is a touch, and a deeper one a crossing, at
    /// every size.** A standing circle whose top rises past `z = 0` by half
    /// the band's zero, and by twenty times it: its two roots stand
    /// `√(2·r·depth)` either side of the top, 2 µm to 0.4 mm here, at a
    /// sine far over the band. The first is a graze, and the second the
    /// root on the seed's own side. Red for the first where the Newton's
    /// sines alone are read.
    #[test]
    fn a_dip_under_the_band_is_a_touch_and_a_deeper_one_a_crossing() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for r in [0.004, 0.04, 4.0] {
            let circle = |depth: f64| {
                let below = Point3::new(0.0, 0.0, depth - r);
                let frame = geom::Frame::new(below, -Vec3::unit_y(), Vec3::unit_x());
                Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r)))
            };
            let top = core::f64::consts::FRAC_PI_2;
            let span = (top - 0.5, top + 0.5);
            let at = |depth: f64, seed: f64| {
                let carrier = circle(depth);
                let got = analytic_root(&plane(), &carrier, seed, (&carrier, span), band);
                got.unwrap().map(|t| carrier.eval(t))
            };
            for side in [-1.0, 1.0] {
                let touch = at(0.5e-9, top + 0.3 * side);
                assert!(
                    matches!(touch, Err(CornerVerdict::Graze { .. })),
                    "r {r}, side {side}: {touch:?}"
                );
                let depth: f64 = 20e-9;
                let half = (depth * (2.0 * r - depth)).sqrt();
                let root = at(depth, top + 0.3 * side).unwrap();
                assert!(
                    (root.x + half * side).abs() < 1e-3 * half && root.z.abs() < 1e-9,
                    "r {r}, side {side}: {root:?}, want x {}",
                    -half * side
                );
            }
        }
    }

    /// **A miss within the band is a touch too, from every seed.** The
    /// circle's top stands half the band's zero short of the plane, so the
    /// Newton has no root to reach and ends wherever its last step threw
    /// it. Red where its end is read alone: by the radius and the seed that
    /// is a root, no root, or a sine in the band.
    #[test]
    fn a_miss_within_the_band_is_a_touch() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for r in [0.004, 0.04, 0.4, 4.0, 40.0] {
            let below = Point3::new(0.0, 0.0, -0.5e-9 - r);
            let frame = geom::Frame::new(below, -Vec3::unit_y(), Vec3::unit_x());
            let carrier = Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r)));
            let top = core::f64::consts::FRAC_PI_2;
            for off in [-0.3, 0.1, 0.2, 0.3, 0.4] {
                let (seed, span) = (top + off, (top - 0.5, top + 0.5));
                let got = analytic_root(&plane(), &carrier, seed, (&carrier, span), band);
                assert!(
                    matches!(got, Ok(Err(CornerVerdict::Graze { .. }))),
                    "r {r}, seed {off} off the top: {got:?}"
                );
            }
        }
    }

    /// **A touch past the edge's end is a touch.** A line along the side
    /// of a cylinder's wall, sought from an edge that stops short of the
    /// touch, as where a move carries a corner on along its edge. Red
    /// where the pose is asked over the edge's own span: there the two
    /// stand apart.
    #[test]
    fn a_touch_past_the_edges_end_is_no_crossing() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for r in [0.004, 0.04, 4.0] {
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            };
            let line = Curve3::Line(geom::Line {
                origin: Point3::new(0.0, r, 0.0),
                dir: UnitVec3::along(Vec3::unit_x()),
            });
            let span = (0.1 * r, 3.0 * r);
            let got = analytic_root(&wall, &line, span.0, (&line, span), band);
            assert!(
                matches!(got, Ok(Err(CornerVerdict::Graze { .. }))),
                "r {r}: {got:?}"
            );
        }
    }

    fn tilted_circle(psi: f64) -> Curve3<f64> {
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, -psi.sin(), psi.cos()),
                Vec3::unit_x(),
            ),
            geom_core::Size::fixture(1.0),
        ))
    }

    /// **The graze is read from each Newton iterate, not from the seed.**
    /// A unit circle tilted `ψ` about `x̂` meets `z = 0` at `θ = 0` at the
    /// sine `sin ψ = 1.2·10⁻⁸`, inside its edge over `[−π/4, π/4]`, the
    /// sine at `θ` being `sin ψ · cos θ`. Seeded at the edge's end `π/4`,
    /// the seed reads `sin ψ · cos(π/4)` over its reach `√2`, Positive;
    /// the iterates close on the root, whose reach `2 sin(π/8) ≈ 0.77`
    /// reads it in band under `(10⁻⁹, 10⁻⁸)`: a graze, at the iterates
    /// beside the root and at the root itself, where the seed's reach
    /// would read it Positive.
    #[test]
    fn a_circles_graze_is_read_from_the_iterate_not_the_seed() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let carrier = tilted_circle(1.2e-8_f64.asin());
        let quarter = core::f64::consts::FRAC_PI_4;
        let got = crate::root_along(
            &plane(),
            &carrier,
            quarter,
            (&carrier, (-quarter, quarter)),
            band,
        );
        assert!(
            matches!(got, Ok(Err(CornerVerdict::Graze { .. }))),
            "the iterates near the root read the reach 0.77 in band: got {got:?}"
        );
    }

    /// **An iterate's graze is read from the iterate.** The unit circle in
    /// the `xz` plane against the plane `z = 0.2`, its edge the arc of
    /// `0.2` about its top, seeded at `θ₀ ≈ −1.1478`, whose Newton step
    /// lands at `θ₁ = π/2 − 0.01`, beside the top. There the sine,
    /// `cos θ₁ ≈ 0.01`, times the edge's reach from that iterate, about
    /// `0.1`, reads Zero under `(5·10⁻³, 10⁻²)`: a graze. Read from the
    /// seed's point, which the edge reaches about `1.9` from, the same
    /// sine would read Positive, and the Newton would go on to a root far
    /// round the circle.
    #[test]
    fn an_iterates_graze_is_read_from_the_iterate() {
        let band = Band::new(5e-3, 1e-2).unwrap();
        let carrier = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::new(0.0, -1.0, 0.0), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
        ));
        let top = core::f64::consts::FRAC_PI_2;
        assert!(carrier.eval(top).distance(Point3::new(0.0, 0.0, 1.0)) < 1e-15);
        let level = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.2), Vec3::unit_z(), Vec3::unit_x()),
        };
        let seed = -1.147_805_689_028_445_2;
        let got = crate::root_along(
            &level,
            &carrier,
            seed,
            (&carrier, (top - 0.1, top + 0.1)),
            band,
        );
        assert!(
            matches!(got, Ok(Err(CornerVerdict::Graze { .. }))),
            "the iterate beside the top reads a graze from itself: {got:?}"
        );
    }

    /// **A sine that is no number is no graze.** A line through a cone's
    /// apex, seeded there: the cone's gradient vanishes at its apex, so the
    /// Newton's first sine is `0/0`, while the edge's reach from the apex
    /// is a number (1). A graze would stand the corner on its other
    /// candidates, a decision read from poison; the root is unsupported.
    #[test]
    fn a_sine_read_at_a_cones_apex_is_unsupported() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        let carrier = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: UnitVec3::along(Vec3::new(0.3, 0.2, 1.0)),
        });
        let got = crate::root_along(&cone, &carrier, 0.0, (&carrier, (-1.0, 1.0)), band);
        assert!(
            matches!(got, Ok(Err(CornerVerdict::Unsupported { .. }))),
            "a sine that is no number is unsupported: {got:?}"
        );
    }

    /// **A reach that is no number escalates; it is no graze.** A circle
    /// whose edge is handed in over an unbounded span has no cover, so its
    /// reach from any iterate is no number; the sine at the seed, about
    /// `0.6`, is one. Served as a graze, the corner would stand on a
    /// reading of nothing.
    #[test]
    fn a_reach_that_is_no_number_escalates() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let carrier = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::new(0.0, -0.6, 0.8), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
        ));
        let got = crate::root_along(
            &plane(),
            &carrier,
            0.1,
            (&carrier, (0.0, f64::INFINITY)),
            band,
        );
        assert!(got.is_err(), "a reach that is no number escalates: {got:?}");
    }

    /// **A line's graze is read at its root, not at the seed's point.** The
    /// line meets `z = 0` at the sine `0.8·10⁻⁹` at the middle of its edge
    /// over `[−1, 1]`; seeded at the edge's end, the root's reach (1) reads
    /// a graze where the seed's (2) reads in band.
    #[test]
    fn a_lines_graze_is_read_at_its_root_not_its_seed() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let carrier = line(0.8e-9);
        let got = crate::root_along(&plane(), &carrier, 1.0, (&carrier, (-1.0, 1.0)), band);
        assert!(
            matches!(got, Ok(Err(CornerVerdict::Graze { .. }))),
            "read at the root, a graze: got {got:?}"
        );
    }

    /// **A line that the moved wall touches or stands clear of keeps no
    /// corner**, whichever way the old edge crossed and wherever it is
    /// sought from: a graze where it touches, no root where it misses.
    #[test]
    fn a_corner_on_a_line_the_wall_left_has_no_root() {
        let band = Band::linear(geom_core::Tol::witness()).expect("the witness band");
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        for (height, touches) in [(1.0, true), (1.001, false), (1.5, false)] {
            let line = Curve3::Line(geom::Line {
                origin: Point3::new(0.0, 0.0, height),
                dir: UnitVec3::along(Vec3::unit_x()),
            });
            for seed in [-1.6, -0.2, 0.2, 1.6] {
                for was in [-0.4, 0.0, 0.4] {
                    let got = kept_on_a_line((&wall, &line), (seed, was), band);
                    let holds = match &got {
                        Ok(Err(CornerVerdict::Graze { .. })) => touches,
                        Ok(Err(CornerVerdict::NoRoot)) => !touches,
                        _ => false,
                    };
                    assert!(holds, "at {height} from {seed}, crossed at {was}: {got:?}");
                }
            }
        }
    }

    /// [`super::kept_root`] on a straight edge over `[-3, 3]`, which reads
    /// nothing of how far its corner moved.
    fn kept_on_a_line(
        (wall, line): (&Surface<f64>, &Curve3<f64>),
        from: (f64, f64),
        band: Band,
    ) -> Result<Result<super::KeptRoot<f64>, CornerVerdict<f64>>, Indeterminate> {
        let moved = super::Moved {
            wall,
            carrier: line,
            from: from.0,
            by: None,
            sides: super::held(wall),
        };
        super::kept_root(wall, line, from, (-3.0, 3.0), &moved, band)
    }

    /// **A corner keeps its own of a wall's two crossings.** A line along
    /// `x` crosses a cylinder of radius 1 about `y` at `x = ∓1`, into it
    /// and out of it. Sought from either side of the axis, inside the wall,
    /// outside it, or past the other crossing, the root is the one crossed
    /// as the old edge crossed (`was`), and where the old edge touched the
    /// wall it is the Newton's own.
    #[test]
    fn a_corner_keeps_the_crossing_of_its_sense() {
        let band = Band::linear(geom_core::Tol::witness()).expect("the witness band");
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: UnitVec3::along(Vec3::unit_x()),
        });
        for seed in [-1.6, -0.7, -0.2, 0.2, 0.7, 1.6] {
            for (was, want) in [(-0.4, -1.0), (0.4, 1.0), (0.0, f64::signum(seed))] {
                let got = kept_on_a_line((&wall, &line), (seed, was), band);
                let Ok(Ok((got, _))) = got else {
                    panic!("from {seed}, crossed at {was}: {got:?}")
                };
                assert!((got - want).abs() < 1e-9, "from {seed}, {was}: {got}");
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod own_crossing_rows {
    use super::{
        CornerVerdict, KeptRoot, OffsetDeriveRead, decide, held, old_sense, own_crossing,
        sine_between,
    };
    use geom::{Curve3, Surface};
    use geom_core::test_support::fixture;
    use geom_core::test_support::members::{Tally, band, off, trial};
    use geom_core::{
        Decide, Indeterminate, Interval, Margin, ParamSymbol, Point3, Sign, Sym, SymBudget,
        SymRules, Tol, UnitVec3, Vec3,
    };

    /// The line along `x` at height `z`, over the cylinder of radius 1 about
    /// an axis along `y` through `(along, 0, 0)`.
    fn over_a_wall<T: Decide>(along: T, z: f64) -> (Surface<T>, Curve3<T>) {
        let f = fixture::<T>;
        let axis = |x, y, z| Vec3::new(f(x), f(y), f(z));
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(along, f(0.0), f(0.0)),
                axis(0.0, 1.0, 0.0),
                axis(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(f(1.0), Tol::witness()),
        };
        let line = Curve3::Line(geom::Line {
            origin: Point3::new(f(0.0), f(0.0), f(z)),
            dir: UnitVec3::along(axis(1.0, 0.0, 0.0)),
        });
        (wall, line)
    }

    /// The parameter of the root that [`super::kept_root`] keeps.
    fn kept_root<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
        wall: &Surface<T>,
        carrier: &Curve3<T>,
        from: (T, T),
        span: (T, T),
        band: geom_core::Band,
    ) -> Result<Result<T, CornerVerdict<T>>, Indeterminate> {
        // An edge that goes round is asked how far its corner moved; these are
        // straight, or cut by a plane.
        let moved = super::Moved {
            wall,
            carrier,
            from: from.0,
            by: None,
            sides: held(wall),
        };
        super::kept_root(wall, carrier, from, span, &moved, band).map(|kept| kept.map(|(t, _)| t))
    }

    /// Where the corner at `x = side·half` stands once the wall has slid
    /// `along`, the edge running `long` on from the corner, off the wall.
    fn slid<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
        along: T,
        (z, side, long): (f64, f64, f64),
    ) -> Result<Result<T, CornerVerdict<T>>, Indeterminate> {
        let half = (1.0 - z * z).sqrt();
        let at = fixture::<T>(side * half);
        let (stood, line) = over_a_wall::<T>(fixture(0.0), z);
        let (p, d) = line.ders1(at);
        let was = sine_between(&stood, p, d);
        let span = [at, fixture(side * (half + long))];
        let span = if side < 0.0 {
            (span[1], span[0])
        } else {
            (span[0], span[1])
        };
        let (wall, _) = over_a_wall(along, z);
        kept_root(&wall, &line, (at, was), span, band(Tol::witness()))
    }

    /// **A shallow corner keeps its own crossing, however far the wall
    /// slides**: over a groove 100 to 10⁵ zeros deep, short of its middle,
    /// past it, and past the whole of it, either corner, either way, on an
    /// edge that runs on for a thousandth or a half. Red where the two sines
    /// are read as one product (the Newton's crossing is kept, or there is no
    /// root), or where the crossings are read to one side of the old corner.
    #[test]
    fn a_shallow_corner_keeps_its_own_crossing() {
        let eps = Tol::witness().eps();
        let mut past = 0;
        for deep in [100.0, 1e3, 1e5].map(|k| f64::min(k * eps, 0.1)) {
            let z = 1.0 - deep;
            let half = (1.0 - z * z).sqrt();
            for (side, long) in [(1.0, 0.5), (-1.0, 0.5), (1.0, 3.0), (-1.0, 3.0)] {
                for by in [0.5, 1.3, 1.9, 2.4, 7.0] {
                    for way in [1.0, -1.0] {
                        // Off the edge's far end, or back past its own length.
                        let along = way * by * half;
                        if by * half > 0.9 * long {
                            past += 1;
                            continue;
                        }
                        let pose = format!("{deep:e} deep, corner {side}, {by} by {way}, {long}");
                        let got = slid(along, (z, side, long));
                        let Ok(Ok(t)) = got else {
                            panic!("{pose}: {got:?}")
                        };
                        let miss = (t - (along + side * half)).abs();
                        assert!(miss * half < 10.0 * eps, "{pose}: off by {miss:e}");
                    }
                }
            }
        }
        assert!(past <= 20, "{past} of 120 poses left out");
    }

    /// **So does the corner of a round edge that a plane cuts**, the plane
    /// turned about the edge's axis: past the middle of the arc it cuts off,
    /// and half a turn round, where the old corner is as far from its own
    /// crossing as a circle has places. Red where the circle is read for half a
    /// turn to each side.
    #[test]
    fn a_round_edges_corner_keeps_its_own_crossing_of_a_plane() {
        use core::f64::consts::PI;
        let tol = Tol::witness();
        let edge = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        // The plane through the edge's points at `middle ± half`.
        let cut = |middle: f64, half: f64| {
            let out = Vec3::new(middle.cos(), middle.sin(), 0.0);
            Surface::Plane {
                frame: geom::Frame::new(Point3::origin() + out * half.cos(), out, Vec3::unit_z()),
            }
        };
        // Ten zeros off half a turn, where a stretch ending there would leave
        // the crossing in its end's band.
        let near = 10.0 * tol.eps();
        let poses = [
            (0.4, 0.6),
            (0.05, 0.08),
            (1.5, PI),
            (1.5, PI + near),
            (1.5, PI - near),
        ];
        for (half, middle) in poses {
            for side in [1.0, -1.0] {
                let at = side * half;
                let (p, d) = edge.ders1(at);
                let was = sine_between(&cut(0.0, half), p, d);
                let wall = cut(side * middle, half);
                let got = kept_root(&wall, &edge, (at, was), (at - 0.5, at + 0.5), band(tol));
                let Ok(Ok(t)) = got else {
                    panic!("{half} by {middle}: {got:?}")
                };
                let miss = edge.eval(t).distance(edge.eval(side * (middle + half)));
                assert!(miss < 1e-9, "{half} by {middle}: off by {miss:e}");
            }
        }
    }

    /// **A crossing past the edge's reach is no corner**: the wall slid
    /// farther along the edge than it runs.
    #[test]
    fn a_crossing_past_the_edges_reach_is_no_corner() {
        for side in [1.0, -1.0] {
            let got = slid(side, (0.995, side, 0.6));
            assert!(matches!(got, Ok(Err(CornerVerdict::NoRoot))), "{got:?}");
        }
    }

    /// **Where a crossing was not found no corner is picked**: two of one sense
    /// with none between them on a wall that has at most one, and a next one of
    /// the other sense on a wall that has more.
    #[test]
    fn crossings_that_do_not_alternate_pick_no_corner() {
        use Sign::{Negative, Positive};
        let pick = |ways: &[(f64, Sign)], once| {
            let ways: Vec<(KeptRoot<f64>, Sign)> =
                ways.iter().map(|&(t, way)| ((t, None), way)).collect();
            super::only_one_of(&ways, Positive, once).map(|(t, _)| t)
        };
        assert!(matches!(pick(&[(1.0, Negative), (2.0, Positive)], true), Ok(t) if t == 2.0));
        assert!(matches!(pick(&[(2.0, Positive)], false), Ok(t) if t == 2.0));
        let twice = [(1.0, Positive), (2.0, Positive)];
        let lost = [pick(&twice, true), pick(&[(1.0, Negative)], false)];
        for got in lost {
            assert!(
                matches!(got, Err(CornerVerdict::Unsupported { .. })),
                "{got:?}"
            );
        }
        for got in [pick(&[(1.0, Negative)], true), pick(&[], false)] {
            assert!(matches!(got, Err(CornerVerdict::NoRoot)), "{got:?}");
        }
    }

    /// **On a torus a corner past the other crossing has no root**, where a
    /// line crosses the tube twice in one sense and the one beyond may be the
    /// other side's; short of it the corner is the next crossing. A line along
    /// `x` through a ring of radius 1 about `z`, the ring slid along it.
    #[test]
    fn on_a_torus_only_the_next_crossing_is_the_corners() {
        let tol = Tol::witness();
        let ring = |along: f64| Surface::Torus {
            frame: geom::Frame::new(Point3::new(along, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(1.0, 0.2, tol),
        };
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: UnitVec3::along(Vec3::unit_x()),
        });
        // Into the tube at 0.8, the edge running back from there through its
        // far side, which it enters in the same sense.
        let got = kept_root(&ring(-0.3), &line, (0.8, -1.0), (-2.2, 0.8), band(tol));
        assert!(
            matches!(got, Ok(Ok(t)) if (t - 0.5).abs() < 1e-9),
            "{got:?}"
        );
        // Out of the tube at 1.2, the edge running on from there.
        for (along, want) in [(0.1, Some(1.3)), (0.3, Some(1.5)), (0.5, None)] {
            let got = kept_root(&ring(along), &line, (1.2, 1.0), (1.2, 1.9), band(tol));
            match (&got, want) {
                (Ok(Ok(t)), Some(want)) => assert!((t - want).abs() < 1e-9, "{along}: {t}"),
                (Ok(Err(CornerVerdict::NoRoot)), None) => {}
                _ => panic!("{along}: {got:?}"),
            }
        }
    }

    /// A wall of `kind` that bulges in at `(1, 0, 0)`, `deep` past it, its
    /// axis 0.7 rad off `z`; all of it turned about `z` by `by`.
    fn bulging(kind: geom::SurfaceKind, deep: f64, by: f64) -> Surface<f64> {
        use geom::SurfaceKind as Kind;
        let tol = Tol::witness();
        let turn = |v: Vec3<f64>| {
            let (sin, cos) = by.sin_cos();
            Vec3::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos, v.z)
        };
        let from = |x: f64| Vec3::unit_x() * (1.0 - deep + x);
        let axis = Vec3::new(0.0, 0.7_f64.sin(), 0.7_f64.cos());
        let frame = |at: Vec3<f64>, axis: Vec3<f64>| {
            let beside = turn(axis.cross(Vec3::unit_x()).normalize());
            geom::Frame::new(Point3::origin() + turn(at), turn(axis), beside)
        };
        match kind {
            Kind::Cylinder => Surface::Cylinder {
                frame: frame(from(0.3), axis),
                radius: geom::Radius::fixture(0.3, tol),
            },
            Kind::Sphere => Surface::Sphere {
                frame: frame(from(0.3), axis),
                radius: geom::Radius::fixture(0.3, tol),
            },
            Kind::Torus => Surface::Torus {
                frame: frame(from(0.6), axis),
                ring: geom::RingTorus::fixture(0.5, 0.1, tol),
            },
            Kind::Cone => {
                // The generator through the point, a metre from the apex.
                let (sin, cos) = 0.3_f64.sin_cos();
                let along = Vec3::unit_x() * sin + axis * cos;
                let square = (along * sin - Vec3::unit_x()) * (1.0 / cos);
                let apex = from(0.0) - (along * cos + square * sin);
                let slope = geom::ConeSlope::fixture_half_angle(0.3);
                Surface::Cone(geom::Cone::at_apex(frame(apex, along), slope))
            }
            other => unreachable!("no bulge is drawn of {other:?}"),
        }
    }

    /// Where `edge` crosses `wall` between -0.3 and 0.3, ascending: by sign
    /// changes on a grid, each halved.
    fn crossed(edge: &Curve3<f64>, wall: &Surface<f64>) -> Vec<f64> {
        let depth = |t: f64| geom_brep::implicit_residual(wall, edge.eval(t));
        let at = |k: i32| f64::from(k) * 1e-5;
        (-30_000..30_000)
            .filter(|&k| (depth(at(k)) > 0.0) != (depth(at(k + 1)) > 0.0))
            .map(|k| {
                let (mut lo, mut hi) = (at(k), at(k + 1));
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if (depth(mid) > 0.0) == (depth(lo) > 0.0) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                lo
            })
            .collect()
    }

    /// The unit circle about `z`, or the ellipse of semi-axes 1 and 1.4.
    fn round_edge(circle: bool) -> Curve3<f64> {
        let size = geom_core::Size::fixture;
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        if circle {
            Curve3::circle(Point3::origin(), Vec3::unit_z(), size(1.0), Vec3::unit_x())
        } else {
            Curve3::Ellipse(geom::Ellipse::new(frame, size(1.0), size(1.4)))
        }
    }

    /// The root kept from the corner of `edge` with `old` at `at`, on `new`,
    /// whose every point is within `by` of where it was.
    fn moved_on(
        edge: &Curve3<f64>,
        (old, new): (&Surface<f64>, &Surface<f64>),
        (at, by): (f64, f64),
    ) -> Result<Result<KeptRoot<f64>, CornerVerdict<f64>>, Indeterminate> {
        let (p, d) = edge.ders1(at);
        let was = sine_between(old, p, d);
        let span = (at - 0.4, at + 0.4);
        let moved = super::Moved {
            wall: old,
            carrier: edge,
            from: at,
            by: Some(by),
            sides: held(old),
        };
        super::kept_root(new, edge, (at, was), span, &moved, band(Tol::witness()))
    }

    /// **A round edge's corner keeps its own crossing of a round wall past the
    /// middle of the groove**, where the table finds it by a search: a circle
    /// and an ellipse, against each round wall, either corner, either way. Red
    /// where a searched crossing places no corner.
    #[test]
    fn a_round_edges_corner_keeps_its_own_crossing_of_a_round_wall() {
        use geom::SurfaceKind::{Cone, Cylinder, Sphere, Torus};
        let deep = f64::max(1e-4, 1e3 * Tol::witness().eps());
        for (circle, kind) in [
            (true, Cylinder),
            (true, Cone),
            (true, Torus),
            (false, Cylinder),
            (false, Cone),
            (false, Sphere),
            (false, Torus),
        ] {
            let edge = round_edge(circle);
            let old = bulging(kind, deep, 0.0);
            let stood = crossed(&edge, &old);
            let &[a, b] = &stood[..] else {
                panic!("{kind:?}, a circle {circle}: {stood:?}")
            };
            let mut past = 0;
            // The old corner is on the wall within a zero, its root farther along.
            let beside = |at: f64| {
                let (p, d) = edge.ders1(at);
                0.5 * Tol::witness().eps() / sine_between(&old, p, d).abs()
            };
            for by in [0.3, -0.3, 0.65, -0.65] {
                let new = bulging(kind, deep, by * (b - a));
                let gone_to = crossed(&edge, &new);
                let &[c, d] = &gone_to[..] else {
                    panic!("{kind:?}, a circle {circle}, by {by}: {gone_to:?}")
                };
                for (at, want) in [(a, c), (b, d)] {
                    let pose = format!("{kind:?}, a circle {circle}, by {by}, from {at}");
                    let from = at + beside(at);
                    let got = moved_on(&edge, (&old, &new), (from, by * (b - a)));
                    let Ok(Ok((t, along))) = got else {
                        panic!("{pose}: {got:?}")
                    };
                    let miss = edge.eval(t).distance(edge.eval(want));
                    assert!(miss < 1e-9, "{pose}: off by {miss:e}");
                    past += usize::from(along.is_some());
                }
            }
            assert!(past >= 2, "{kind:?}, a circle {circle}: {past} by a search");
        }
    }

    /// The unit circle's groove at `(1, 0, 0)` and, across from it at
    /// `(-1, 0, 0)`, another of the one rod of radius 0.1 that lies over both,
    /// each so deep; the rod turned about `z` by `by`.
    fn rod_over(near: f64, far: f64, by: f64) -> Surface<f64> {
        let rise = 0.5 * (far - near);
        let along = Vec3::new(by.cos(), by.sin(), rise).normalize();
        let over = 0.1 * (1.0 + rise.powi(2)).sqrt() - 0.5 * (near + far);
        let beside = Vec3::new(-by.sin(), by.cos(), 0.0);
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, over), along, beside),
            radius: geom::Radius::fixture(0.1, Tol::witness()),
        }
    }

    /// **A corner past the whole of its groove is its own, and not another
    /// groove's of the wall**, though the next crossing that way is one of its
    /// sense: a rod that lies across a rim cuts it twice. Where the move is
    /// longer than the rim between the two grooves stands off the rod, which it
    /// came to is not told, and it refuses.
    #[test]
    fn a_corner_past_its_groove_is_not_the_next_grooves() {
        let deep = f64::max(1e-4, 1e3 * Tol::witness().eps());
        let edge = round_edge(true);
        let old = rod_over(deep, deep, 0.0);
        let stood = crossed(&edge, &old);
        let &[a, b] = &stood[..] else {
            panic!("{stood:?}")
        };
        for by in [1.3, -1.3, 2.5, -2.5] {
            let turned = by * (b - a);
            let new = rod_over(deep, deep, turned);
            for at in [a, b] {
                let got = moved_on(&edge, (&old, &new), (at, turned));
                let Ok(Ok((t, _))) = got else {
                    panic!("by {by} from {at}: {got:?}")
                };
                let miss = edge.eval(t).distance(edge.eval(at + turned));
                assert!(miss < 1e-9, "by {by} from {at}: off by {miss:e}");
            }
            // As if the rod had been offset by its own height over the rim.
            let far = moved_on(&edge, (&old, &new), (if by > 0.0 { b } else { a }, 1.0));
            assert!(
                matches!(far, Ok(Err(CornerVerdict::Unsupported { .. }))),
                "by {by}: {far:?}"
            );
        }
    }

    /// **A round edge with nothing to stop at is read all the way round**: the
    /// one crossing of the corner's sense on it is the corner's, met from either
    /// side, however long the move.
    #[test]
    fn a_round_edge_near_its_wall_all_round_has_one_corner_of_a_sense() {
        let deep = f64::max(1e-4, 1e3 * Tol::witness().eps());
        let edge = round_edge(true);
        let old = bulging(geom::SurfaceKind::Cylinder, deep, 0.0);
        let stood = crossed(&edge, &old);
        for by in [1.3, -1.3] {
            let turned = by * (stood[1] - stood[0]);
            let new = bulging(geom::SurfaceKind::Cylinder, deep, turned);
            for &at in &stood {
                let got = moved_on(&edge, (&old, &new), (at, 10.0));
                let Ok(Ok((t, _))) = got else {
                    panic!("by {by} from {at}: {got:?}")
                };
                let miss = edge.eval(t).distance(edge.eval(at + turned));
                assert!(miss < 1e-9, "by {by} from {at}: off by {miss:e}");
            }
        }
    }

    /// **A point of a rim is followed no farther than it goes**: between a flat
    /// end offset by `a` and a cylinder by `b` it goes `(a, b)`, square; and
    /// between a slanted end and the cylinder, more than either. An offset that
    /// can turn the two normals through their angle has no bound.
    #[test]
    fn a_rims_point_is_bounded_by_its_faces_offsets() {
        let tol = Tol::witness();
        let size = |r| geom::Radius::fixture(r, tol);
        let frame =
            |axis: Vec3<f64>| geom::Frame::new(Point3::origin(), axis, axis.orthonormal_basis().0);
        let rod = |r| Surface::Cylinder {
            frame: frame(Vec3::unit_z()),
            radius: size(r),
        };
        for slant in [0.0_f64, 0.6, 1.2] {
            let normal = Vec3::new(slant.sin(), 0.0, slant.cos());
            let end = Surface::Plane {
                frame: frame(normal),
            };
            for (a, b) in [
                (1e-3, 1e-3),
                (1e-3, -1e-3),
                (2e-2, 0.0),
                (0.0, 2e-2),
                (0.5, 0.5),
            ] {
                for k in 0..16 {
                    let at = f64::from(k) * core::f64::consts::PI / 8.0;
                    // The point of the slanted rim at `at`, and the farthest that
                    // the same direction's point of the moved one is.
                    let rim = |r: f64, a: f64| {
                        let (x, y) = (r * at.cos(), r * at.sin());
                        Point3::new(x, y, (a - x * normal.x) / normal.z)
                    };
                    let p = rim(1.0, 0.0);
                    let faces = [(&end, Some(a)), (&rod(1.0), Some(b))];
                    let bound = super::goes_at_most(p, faces, band(tol)).expect("decided");
                    // The nearest point of the moved rim: no path to it is shorter.
                    let near = (-2000..2000)
                        .map(|k| {
                            let at = at + f64::from(k) * 1e-3;
                            let (x, y) = ((1.0 + b) * at.cos(), (1.0 + b) * at.sin());
                            p.distance(Point3::new(x, y, (a - x * normal.x) / normal.z))
                        })
                        .fold(f64::INFINITY, f64::min);
                    let pose = format!("slant {slant}, by ({a}, {b}), at {at}");
                    match bound {
                        Some(bound) => assert!(near <= bound, "{pose}: {near} past {bound}"),
                        None => assert!(a + b.abs() > 0.03 || slant > 1.0, "{pose}: no bound"),
                    }
                    if a + b >= 1.0 {
                        assert!(bound.is_none(), "{pose}: {bound:?}");
                    }
                }
            }
        }
    }

    /// **A point near where its face folds is not followed far**: a cone's on
    /// its axis, a torus's on its tube's circle. The rim of a cone 1e-2 m about
    /// its axis, and a latitude of a torus of tube 1e-2 m, are bounded under an
    /// offset that is short beside that, and not under one a fifth as long.
    #[test]
    fn a_point_near_a_fold_has_a_bound_for_a_short_move_alone() {
        let tol = Tol::witness();
        let frame = |at: f64| {
            let at = Point3::new(0.0, 0.0, at);
            geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x())
        };
        let slope = geom::ConeSlope::fixture_half_angle(0.6);
        let cone = Surface::Cone(geom::Cone::at_apex(frame(0.0), slope));
        let torus = Surface::Torus {
            frame: frame(0.0),
            ring: geom::RingTorus::fixture(0.5, 1e-2, tol),
        };
        let up = 1e-2 / 0.6_f64.tan();
        for (face, p) in [
            (&cone, Point3::new(1e-2, 0.0, up)),
            (&torus, Point3::new(0.51, 0.0, 0.0)),
        ] {
            let end = Surface::Plane { frame: frame(p.z) };
            let goes = |by: f64| {
                let faces = [(&end, Some(by)), (face, None)];
                super::goes_at_most(p, faces, band(tol)).expect("decided")
            };
            let short = goes(1e-4);
            assert!(short.is_some_and(|by| by >= 1e-4), "{face:?}: {short:?}");
            assert!(goes(2e-3).is_none(), "{face:?}");
        }
    }

    /// **Two grooves about as far apart as the move is long are never taken for
    /// each other.** A rod lies along `y` over the end of another of radius 1, near
    /// its rim, and grooves it on both sides of the middle. The rim between them
    /// stands off the wall by `apart` times what the faces move by, all told. Each
    /// corner is the one in closed form, or refuses; and well past 9/8 of the move
    /// each is told.
    #[test]
    fn two_grooves_as_near_as_the_move_are_not_taken_for_each_other() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let (over, deep) = (0.3, f64::max(1e-4, 1e3 * eps));
        let high = over - deep;
        let end = |at: f64| Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, at), Vec3::unit_z(), Vec3::unit_x()),
        };
        let about = |r: f64, at: Point3<f64>, axis: Vec3<f64>| Surface::Cylinder {
            frame: geom::Frame::new(at, axis, Vec3::unit_x()),
            radius: geom::Radius::fixture(r, tol),
        };
        let (mut told, mut refused) = (0, 0);
        for apart in [0.6, 0.9, 1.05, 1.2, 1.5, 3.0] {
            for (a, b, c) in [
                (0.0, 0.01, 0.0),
                (0.0, -0.01, 0.0),
                (0.004, 0.006, -0.004),
                (-0.004, -0.006, 0.004),
                (0.003, -0.009, -0.003),
            ] {
                // How far the rim's nearest point to the tool's middle is off it.
                let off = apart * (f64::abs(a) + f64::abs(b) + f64::abs(c));
                let middle = 1.0 - ((over + off).powi(2) - high * high).sqrt();
                // The strip's edge that is `side` of its middle, on the rim.
                let at = |(a, b, c): (f64, f64, f64), side: f64, y: f64| {
                    let wide = ((over + c).powi(2) - (high - a).powi(2)).sqrt();
                    y * ((middle + side * wide) / (1.0 + b)).acos()
                };
                let rim = |a: f64, b: f64| {
                    let at = Point3::new(0.0, 0.0, a);
                    let size = geom_core::Size::fixture(1.0 + b);
                    Curve3::circle(at, Vec3::unit_z(), size, Vec3::unit_x())
                };
                let tool = |c: f64| about(over + c, Point3::new(middle, 0.0, high), Vec3::unit_y());
                let (old, new) = (tool(0.0), tool(c));
                let (flat, moved_flat) = (end(0.0), end(a));
                let [rod, moved_rod] =
                    [0.0, b].map(|b| about(1.0 + b, Point3::origin(), Vec3::unit_z()));
                let (edge, moved_edge) = (rim(0.0, 0.0), rim(a, b));
                for (side, y) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                    let (from, want) = (at((0.0, 0.0, 0.0), side, y), at((a, b, c), side, y));
                    let (p, d) = edge.ders1(from);
                    let was = sine_between(&old, p, d);
                    let given = |by: f64| (by != 0.0).then_some(by);
                    let moved = super::Moved {
                        wall: &old,
                        by: given(c),
                        carrier: &edge,
                        from,
                        sides: [(&flat, &moved_flat, a), (&rod, &moved_rod, b)].map(
                            |(old, new, by)| super::MovedSide {
                                old,
                                new,
                                by: given(by),
                            },
                        ),
                    };
                    let turn = geom_core::period::Period::<f64>::angle().length();
                    let sense = |sine: f64, _| {
                        decide(OffsetDeriveRead::CornerSense, Margin::of(sine), band(tol))
                    };
                    let way = sense(was, p).expect("a clear crossing");
                    let got = super::round_edges_crossing(
                        &new,
                        &moved_edge,
                        (from, turn),
                        (way, &sense),
                        &moved,
                        band(tol),
                    );
                    let pose = format!("{apart} apart, by {:?}, at {side} {y}", (a, b, c));
                    match got {
                        Ok(Ok((t, _))) => {
                            let miss = moved_edge.eval(t).distance(moved_edge.eval(want));
                            assert!(miss < 1e-9, "{pose}: off by {miss:e}");
                            told += 1;
                        }
                        Ok(Err(CornerVerdict::Unsupported { .. })) => {
                            assert!(apart < 1.4, "{pose}: not told");
                            refused += 1;
                        }
                        other => panic!("{pose}: {other:?}"),
                    }
                }
            }
        }
        assert!(
            told >= 40 && refused >= 20,
            "{told} told, {refused} refused"
        );
    }

    /// **A corner whose groove closed is not the other groove's**, though that one
    /// has the only crossing of its sense left within the move: the old wall had
    /// two.
    #[test]
    fn a_corner_whose_groove_closed_is_not_the_other_grooves() {
        let deep = f64::max(1e-4, 1e3 * Tol::witness().eps());
        let edge = round_edge(true);
        let (old, new) = (rod_over(deep, deep, 0.0), rod_over(-deep, deep, 0.0));
        let stood = crossed(&edge, &old);
        assert!(crossed(&edge, &new).is_empty());
        for at in stood {
            let got = moved_on(&edge, (&old, &new), (at, 10.0));
            assert!(!matches!(got, Ok(Ok(_))), "from {at}: {got:?}");
        }
    }

    /// **A stretch left unread refuses the crossing found**, wherever on the
    /// edge it is: the rod across the rim grazes it on the far side, within the
    /// band, and is cut clearly at the near one.
    #[test]
    fn a_crossing_beside_an_unread_stretch_places_no_corner() {
        let eps = Tol::witness().eps();
        let deep = f64::max(1e-4, 1e3 * eps);
        let edge = round_edge(true);
        let old = rod_over(deep, deep, 0.0);
        let stood = crossed(&edge, &old);
        let by = 0.65 * (stood[1] - stood[0]);
        for at in [stood[0], stood[1]] {
            let clear = moved_on(&edge, (&old, &rod_over(deep, deep, by)), (at, by));
            assert!(matches!(clear, Ok(Ok(_))), "from {at}: {clear:?}");
        }
        let unread = moved_on(
            &edge,
            (&old, &rod_over(deep, 3.0 * eps, by)),
            (stood[1], by),
        );
        assert!(!matches!(unread, Ok(Ok(_))), "{unread:?}");
    }

    /// **A crossing whose sense reads Zero is a graze**, and none is picked
    /// beside it.
    #[test]
    fn a_crossing_of_no_sense_is_a_graze() {
        let (wall, line) = over_a_wall::<f64>(0.0, 0.5);
        let ways = |other: Sign| {
            let sense = move |sine: f64, _| Ok(if sine < 0.0 { other } else { Sign::Positive });
            let band = band(Tol::witness());
            own_crossing(&wall, &line, (0.0, 3.0), (Sign::Positive, &sense), band)
        };
        assert!(matches!(ways(Sign::Negative), Ok(Ok((t, _))) if t > 0.0));
        let got = ways(Sign::Zero);
        assert!(
            matches!(got, Ok(Err(CornerVerdict::Graze { .. }))),
            "{got:?}"
        );
    }

    /// **Over a box the crossing kept is every member's**, and leaves their
    /// record: a wall slid by a box, over grooves shallow and deep, to a place
    /// short of the groove's middle, past it and past the whole of it; and a
    /// ring slid so, which asks the seed's side as well.
    #[test]
    fn the_crossing_kept_over_a_box_is_every_members() {
        /// The crossing kept.
        fn kept<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
            along: T,
            (z, side): (f64, f64),
            ring: bool,
        ) -> Option<T> {
            let tol = Tol::witness();
            let f = fixture::<T>;
            let (mut wall, line) = over_a_wall(along, z);
            if ring {
                wall = Surface::Torus {
                    frame: geom::Frame::new(
                        Point3::new(along, f(0.0), f(0.0)),
                        Vec3::new(f(0.0), f(0.0), f(1.0)),
                        Vec3::new(f(1.0), f(0.0), f(0.0)),
                    ),
                    ring: geom::RingTorus::fixture(f(3.0), f(1.0), tol),
                };
            }
            let was = if side > 0.0 {
                Sign::Positive
            } else {
                Sign::Negative
            };
            let from = f(if ring { 3.0 } else { 0.0 } + side * (1.0 - z * z).sqrt());
            // The edge runs 1.9 on, and its senses are read at its reach.
            let span = if side > 0.0 {
                (from, from + f(1.9))
            } else {
                (from - f(1.9), from)
            };
            let ends = (line.eval(span.0), line.eval(span.1));
            let sense = |sine: T, at| {
                let reach = crate::cover::piece_reach_bounds(&line, span, ends, at).below();
                let read = OffsetDeriveRead::CornerSense;
                geom_core::k_stats::decide(read, Margin::levered(sine, reach), band(tol))
            };
            let got = own_crossing(&wall, &line, (from, f(1.9)), (was, &sense), band(tol));
            got.ok()?.ok().map(|(t, _)| t)
        }
        let tol = Tol::witness();
        let eps = tol.eps();
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let mut tally = Tally::default();
        let sides = || [1.0, -1.0].into_iter();
        let slides = || [-2.4, -1.3, 0.5, 1.9].into_iter();
        let poses = [false, true].into_iter().flat_map(|ring| {
            [300.0, 1e6, 1e8].into_iter().flat_map(move |deep| {
                sides().flat_map(move |side| slides().map(move |by| (ring, deep, side, by)))
            })
        });
        for (ring, deep, side, by) in poses {
            let z = 1.0 - f64::min(deep * eps, 0.3);
            let place = (by * (1.0 - z * z).sqrt(), 0.0, 1.0);
            let half = 10.0 * eps;
            let pose = (z, side);
            // Which of the two it is: ahead of the groove's middle, or behind.
            let middle = place.0 + if ring { 3.0 } else { 0.0 };
            trial(
                &mut tally,
                (half, tol),
                |p| {
                    let over = || {
                        let p = Sym::param_over(ParamSymbol::new(1), p, -half, half);
                        let t = kept::<Sym<Interval>>(off(p, place), pose, ring)?;
                        Some(geom_core::Bounds::ends(t)?.lo() > middle)
                    };
                    geom_core::sym::with_session_rules(budget, SymRules::shipped(), over).0
                },
                |p| Some(kept(off(p, place), pose, ring)? > middle),
                || format!("{pose:?}, a ring {ring}, by {by} ±{half:e}"),
            );
        }
        tally.holds("the crossing a corner keeps", 20);
    }

    /// **So is a round edge's**, whose crossing of a round wall is found by a
    /// search: a cylinder over a rim, turned about the rim's axis by a box, to a
    /// place short of the groove's middle, past it and past the whole of it.
    #[test]
    fn a_round_edges_crossing_over_a_box_is_every_members() {
        /// The crossing kept from the corner at `from`, once the wall has turned
        /// by `by`; `most` bounds how far that takes it.
        fn kept<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
            by: T,
            (deep, from, most): (f64, f64, f64),
        ) -> Option<T> {
            let tol = Tol::witness();
            let f = fixture::<T>;
            let wall = |by: T| {
                let (sin, cos) = (by.sin(), by.cos());
                let turn = |x: f64, y: f64, z: f64| {
                    Vec3::new(cos * f(x) - sin * f(y), sin * f(x) + cos * f(y), f(z))
                };
                Surface::Cylinder {
                    frame: geom::Frame::new(
                        Point3::origin() + turn(1.3 - deep, 0.0, 0.0),
                        turn(0.0, 0.6, 0.8),
                        turn(1.0, 0.0, 0.0),
                    ),
                    radius: geom::Radius::fixture(f(0.3), tol),
                }
            };
            let up = Vec3::new(f(0.0), f(0.0), f(1.0));
            let beside = Vec3::new(f(1.0), f(0.0), f(0.0));
            let end = Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), up, beside),
            };
            let size = geom_core::Size::fixture(f(1.0));
            let edge = Curve3::circle(Point3::origin(), up, size, beside);
            let (old, new) = (wall(f(0.0)), wall(by));
            let sense = |sine: T, _| {
                let read = OffsetDeriveRead::CornerSense;
                geom_core::k_stats::decide(read, Margin::of(sine), band(tol))
            };
            let from = f(from);
            let (p, d) = edge.ders1(from);
            let way = sense(sine_between(&old, p, d), p).ok()?;
            let moved = super::Moved {
                wall: &old,
                by: Some(f(most)),
                carrier: &edge,
                from,
                sides: held(&end),
            };
            let turn = edge.period()?.length();
            let from = (from, turn);
            let got =
                super::round_edges_crossing(&new, &edge, from, (way, &sense), &moved, band(tol));
            got.ok()?.ok().map(|(t, _)| t)
        }
        let tol = Tol::witness();
        let eps = tol.eps();
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let mut tally = Tally::default();
        for deep in [300.0, 1e4, 1e6].map(|k| f64::min(k * eps, 1e-2)) {
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(1.3 - deep, 0.0, 0.0),
                    Vec3::new(0.0, 0.6, 0.8),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(0.3, tol),
            };
            let stood = crossed(&round_edge(true), &wall);
            for from in [stood[0], stood[1]] {
                for by in [-2.4, -1.3, 0.5, 1.9] {
                    let to = by * from.abs();
                    let half = 10.0 * eps;
                    let pose = (deep, from, to.abs() + half);
                    trial(
                        &mut tally,
                        (half, tol),
                        |p| {
                            let over = || {
                                let p = Sym::param_over(ParamSymbol::new(1), p, -half, half);
                                let t = kept::<Sym<Interval>>(off(p, (to, 0.0, 1.0)), pose)?;
                                Some(geom_core::Bounds::ends(t)?.lo() > to)
                            };
                            geom_core::sym::with_session_rules(budget, SymRules::shipped(), over).0
                        },
                        |p| Some(kept(off(p, (to, 0.0, 1.0)), pose)? > to),
                        || format!("{pose:?}, by {by} ±{half:e}"),
                    );
                }
            }
        }
        println!("{tally:?}");
        tally.holds("the crossing a round edge's corner keeps", 6);
    }

    /// **An old corner whose sense a box leaves open has no answer over it**,
    /// where its members keep one crossing or the other; a box of one sense
    /// has that one. The reading is asked by itself, since the Newton settles
    /// no root over a box for [`kept_root`] to ask it of
    /// (`work/boxwidth/a-moved-corner-on-a-round-wall-is-never-found-over-a-box.md`).
    /// In the band at a point the Newton's crossing is the answer, with nothing
    /// left open.
    #[test]
    fn an_undecided_sense_is_open_over_a_box_alone() {
        let tol = Tol::witness();
        let boxed = |lo, hi| {
            let was = Margin::of(Interval::from_bounds(lo, hi));
            old_sense::<Interval>(|| decide(OffsetDeriveRead::CornerSense, was, band(tol)))
        };
        let open = boxed(-0.2, 0.3);
        assert!(open.is_err(), "{open:?}");
        assert!(matches!(boxed(0.2, 0.3), Ok(Some(Sign::Positive))));
        assert!(matches!(boxed(-0.3, -0.2), Ok(Some(Sign::Negative))));
        let (wall, line) = over_a_wall::<f64>(0.0, 0.0);
        let at = |was: f64| {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = kept_root(&wall, &line, (0.7, was), (-3.0, 3.0), band(tol));
            assert!(bracket.finish().escalations.is_empty(), "{was}");
            got.expect("a reading").expect("a root")
        };
        for (was, want) in [
            (-0.2, -1.0),
            (0.3, 1.0),
            (tol.eps(), 1.0),
            (-tol.eps(), 1.0),
        ] {
            assert!((at(was) - want).abs() < 1e-9, "{was}: {}", at(was));
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod crossings {
    use super::{CornerVerdict, line_crossing};
    use geom::Curve3;
    use geom_core::{Band, Point3, Size, Tol, UnitVec3, Vec3};

    /// The unit circle in `z = 0`, crossed near `x` from the point at 0.4
    /// with the line through `(1, 0, z)` along `dir`.
    fn cross(z: f64, dir: Vec3<f64>) -> Result<f64, CornerVerdict<f64>> {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let line = geom::Line {
            origin: Point3::new(1.0, 0.0, z),
            dir: UnitVec3::along(dir),
        };
        line_crossing(line, &circle, 0.4, (0.0, 1.0), band).expect("decided")
    }

    /// The line may lie in the circle's plane or stand off it.
    #[test]
    fn a_carrier_is_crossed_where_it_meets_the_line() {
        for dir in [Vec3::unit_x(), Vec3::new(1.0, 0.0, 1.0)] {
            let t = cross(0.0, dir).expect("they meet");
            assert!(t.abs() < 1e-12, "{t}");
        }
    }

    /// **A line passed by is not crossed**: the carrier meets the square
    /// plane through the line all the same, a tenth off it.
    #[test]
    fn a_line_the_carrier_passes_by_is_not_crossed() {
        let missed = cross(0.1, Vec3::unit_x());
        assert!(matches!(missed, Err(CornerVerdict::NoRoot)), "{missed:?}");
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod branches {
    use super::{Branch, SectionVerdict, continuing_at, nearest};
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom::Curve3;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// The unit circle about the axis at height `z`.
    fn circle(z: f64) -> Curve3<f64> {
        let o = Point3::new(0.0, 0.0, z);
        Curve3::circle(
            o,
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )
    }

    /// The pick among `candidates` of an edge whose middle is the unit
    /// circle's point at `angle`, `z = 0`.
    fn pick(candidates: Vec<Branch<f64>>, angle: f64) -> Result<Curve3<f64>, SectionVerdict> {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        nearest(candidates, &circle(0.0), (angle - 0.1, angle + 0.1), band).expect("decided")
    }

    /// **A branch's bad gap ranks nothing**: the nearer branch is picked
    /// whatever its foot's search ended at. The edge's middle is a hundredth
    /// off the centre of an ellipse along its major axis, where the search
    /// stops at a farthest point: the gap there is the semi-axis, twice the
    /// distance. Beside it stands a circle, farther off than the ellipse and
    /// nearer than that gap. Red where the gaps are ranked: the circle.
    #[test]
    fn a_branch_whose_foot_is_not_found_is_ranked_by_what_is_shown() {
        let (middle, up) = (Point3::new(1.0, 0.0, 0.0), Vec3::unit_z());
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(middle - Vec3::unit_x() * 0.01, up, Vec3::unit_x()),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
        ));
        for z in [1.5, -1.5] {
            let (circle, ellipse) = ((circle(z), None), (ellipse.clone(), None));
            for candidates in [
                vec![circle.clone(), ellipse.clone()],
                vec![ellipse.clone(), circle.clone()],
            ] {
                let got = pick(candidates, 0.0);
                assert!(matches!(got, Ok(Curve3::Ellipse(_))), "{z}: {got:?}");
            }
        }
    }

    /// **A marched section's component is ranked by the same reading.** An
    /// ellipse and a unit circle beside it as components, and a point on the
    /// ellipse's major axis off its centre, where the foot's search stops at
    /// the far vertex. The circle is farther off than the ellipse and nearer
    /// than that gap. Red where the gaps are ranked: the circle.
    #[test]
    fn a_component_whose_foot_is_not_found_is_ranked_by_what_is_shown() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let size = geom_core::Size::fixture;
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(frame, size(2.0), size(1.0)));
        let radius = geom::Radius::fixture(1.0, Tol::witness());
        let walls = (
            &geom::Surface::Plane { frame },
            &geom::Surface::Cylinder { frame, radius },
        );
        let at = (Point3::new(-0.37, 0.0, 0.0), -Vec3::unit_y());
        let listed = |c: &Curve3<f64>| {
            geom_brep::CarriedComponent::closed_loop(c, [true, true]).expect("a loop")
        };
        let (near, beside) = (listed(&ellipse), listed(&circle(1.4)));
        let gap = |c: &geom_brep::CarriedComponent<f64>| {
            super::passes_nearest(c.carrier(), c.span(), at.0, band).1
        };
        assert!(
            gap(&near) > gap(&beside),
            "the search finds no foot of the ellipse, or the row shows nothing"
        );
        for (components, right) in [
            ([near.clone(), beside.clone()], 0),
            ([beside.clone(), near.clone()], 1),
        ] {
            let got = continuing_at(&components, walls, at, band).expect("decided");
            assert!(matches!(got, Ok((i, false)) if i == right), "{got:?}");
        }
    }

    /// **A component whose way is not read refuses only where it is the
    /// nearest.** The unit circle's continuation, and beside it a loop
    /// standing across the section's way at its foot, so that which way it
    /// runs is no reading. Far off, the continuation is picked all the same;
    /// nearer than the continuation, the pick refuses. Red where the loop
    /// refuses wherever it stands, and where it is left out.
    #[test]
    fn a_component_of_no_way_refuses_only_where_it_is_nearest() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let radius = geom::Radius::fixture(1.0, Tol::witness());
        let walls = (
            &geom::Surface::Plane { frame },
            &geom::Surface::Cylinder { frame, radius },
        );
        let at = (Point3::new(1.0, 0.0, 0.0), Vec3::unit_y());
        let listed = |c: &Curve3<f64>| {
            geom_brep::CarriedComponent::closed_loop(c, [true, true]).expect("a loop")
        };
        let across = |x: f64| {
            listed(&Curve3::circle(
                Point3::new(x, 0.0, 0.0),
                Vec3::unit_y(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            ))
        };
        let on = listed(&circle(0.5));
        for (x, refuses) in [(5.0, false), (2.1, true)] {
            for (components, right) in [([on.clone(), across(x)], 0), ([across(x), on.clone()], 1)]
            {
                let got = continuing_at(&components, walls, at, band).expect("decided");
                let holds = match &got {
                    Ok((i, false)) => !refuses && *i == right,
                    Err(SectionVerdict::Tangent) => refuses,
                    _ => false,
                };
                assert!(holds, "the loop at {x}: {got:?}");
            }
        }
    }

    /// **A far branch needs no foot.** Two spiric ovals of one plane and
    /// torus, and the point of the near one on the axis of symmetry they
    /// share, a hair off it. Whether the far oval's search stops at its
    /// farthest point there turns on the last bit of the plane's place, so
    /// the plane stands at forty, and some of them stop it, at `f64` and over
    /// a box. Either order, the near oval and one verdict. Red where a branch
    /// with no foot found refuses the pick.
    #[test]
    fn a_far_oval_is_ranked_without_its_foot() {
        use geom_core::Interval;
        /// How many of the far oval's searches found no foot.
        fn at<T: geom::StoresFoot>(name: &str) -> usize {
            let f = T::from_f64;
            let band = Band::linear(Tol::witness()).expect("the witness band");
            let oval = |flip: f64, offset: f64| -> Curve3<T> {
                let oval = Curve3::Spiric {
                    frame: geom::Frame::new(
                        Point3::origin(),
                        Vec3::unit_z() * flip,
                        Vec3::unit_x(),
                    ),
                    ring: geom::RingTorus::fixture(0.05, 0.005, Tol::witness()),
                    offset,
                };
                oval.fixture_at(geom_core::lift::Embed)
            };
            let mut unfound = 0;
            for place in 0..40 {
                let offset = 0.030 + 0.0002 * f64::from(place);
                let (near, far) = (oval(1.0, offset), oval(-1.0, offset));
                // The near oval's own arc on a plane a hair off.
                let old = oval(1.0, offset + 1e-5);
                for middle in [0.0, core::f64::consts::PI] {
                    let span = (f(middle - 0.5), f(middle + 0.5));
                    let mid = old.mid_point(span.0, span.1);
                    let label = format!("{name}, plane at {offset}, {middle}");
                    let seed = far.param_near(mid, f(0.0)).expect("an oval's angle");
                    unfound += usize::from(far.foot(mid, seed, band).unsettled().is_some());
                    for order in [[&near, &far], [&far, &near]] {
                        let candidates = order.map(|c| (c.clone(), None)).to_vec();
                        let bracket = geom_core::k_stats::Bracket::open();
                        let got = nearest(candidates, &old, span, band);
                        let log = bracket.finish();
                        let Ok(Ok(got)) = got else {
                            panic!("{label}: {got:?}");
                        };
                        let q = near.eval(f(middle));
                        let off = (got.eval(f(middle)) - q).norm();
                        assert!(off.middle().is_some_and(|x| x < 1e-9), "{label}: {off:?}");
                        assert_eq!(log.verdicts.len(), 1, "{label}");
                        assert!(log.escalations.is_empty(), "{label}");
                    }
                }
            }
            unfound
        }
        let unfound = [at::<f64>("f64"), at::<Interval>("a box")];
        assert!(
            unfound.iter().all(|&n| n > 0),
            "some search finds no foot, or the row shows nothing: {unfound:?}"
        );
    }

    /// **Over a box a branch is ranked by what holds at every member**: an
    /// ellipse beside a farther circle, about a middle that a box moves by a
    /// third of the ellipse's minor axis, over which no foot of the ellipse
    /// is found. It is picked with one verdict, as at `f64` and over a box
    /// of no width. Over a box that takes the middle as near the circle the
    /// pick escalates.
    #[test]
    fn a_branch_is_ranked_over_a_box_that_finds_no_foot() {
        use geom_core::Interval;
        fn at<T: geom::StoresFoot>(wide: T, z: f64) -> (Option<bool>, usize) {
            let f = T::from_f64;
            let band = Band::linear(Tol::witness()).expect("the witness band");
            let ellipse: Curve3<T> = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(f(2.0)),
                geom_core::Size::fixture(f(1.0)),
            ));
            let circle = |x: T, z: f64, r: f64| -> Curve3<T> {
                Curve3::circle(
                    Point3::new(x, f(0.0), f(z)),
                    Vec3::unit_z(),
                    geom_core::Size::fixture(f(r)),
                    Vec3::unit_x(),
                )
            };
            let old = circle(wide, 0.0, 1.2);
            let bracket = geom_core::k_stats::Bracket::open();
            let candidates = vec![(circle(f(0.0), z, 1.0), None), (ellipse, None)];
            let got = nearest(candidates, &old, (f(0.6), f(0.8)), band);
            let verdicts = bracket.finish().verdicts.len();
            let picked = got.ok().and_then(Result::ok);
            (picked.map(|c| matches!(c, Curve3::Ellipse(_))), verdicts)
        }
        assert_eq!(at(0.0, 3.0), (Some(true), 1), "f64");
        let boxed = |w: f64| Interval::from_bounds(-w, w);
        assert_eq!(at(boxed(0.0), 3.0), (Some(true), 1), "no width");
        assert_eq!(at(boxed(0.3), 3.0), (Some(true), 1), "wide");
        assert_eq!(at(boxed(0.3), 0.5), (None, 0), "as near the circle");
    }

    /// **Which of two branches is nearer is recorded once**, and none of the
    /// feet it is read at: a circle beside an ellipse whose foot is searched.
    /// Red where the ellipse's admission, or a bound of the ranking, is on
    /// the record.
    #[test]
    fn the_nearer_branch_is_recorded_once() {
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
        ));
        let bracket = geom_core::k_stats::Bracket::open();
        let got = pick(vec![(circle(0.25), None), (ellipse, None)], 0.7);
        let log = bracket.finish();
        assert!(matches!(got, Ok(Curve3::Circle(_))), "{got:?}");
        let verdicts: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        assert_eq!(
            verdicts,
            [(
                super::OffsetDeriveRead::SectionNearer.erased(),
                geom_core::Sign::Negative
            )]
        );
    }

    /// The pick's height names which circle it is.
    fn height(pick: Result<Curve3<f64>, SectionVerdict>) -> f64 {
        pick.expect("a branch").eval(0.0).z
    }

    /// **An arc is measured on its span**: the circle through the edge's
    /// middle whose arc lies elsewhere loses to the arc a tenth off, and
    /// wins where nothing else is listed.
    #[test]
    fn an_arc_is_measured_on_its_own_span() {
        let far = (circle(0.0), Some((FRAC_PI_2, PI)));
        let beside = (circle(0.1), Some((-0.5, 0.5)));
        assert_eq!(height(pick(vec![far.clone(), beside], 0.0)), 0.1);
        assert_eq!(height(pick(vec![far], 0.0)), 0.0);
    }

    /// Two arcs of one curve do not tie away from their node, and an edge
    /// whose middle stands on the node refuses.
    #[test]
    fn two_arcs_of_one_circle_tie_only_at_their_node() {
        let arcs = || {
            vec![
                (circle(0.0), Some((-1.0, 0.0))),
                (circle(0.0), Some((0.0, 1.0))),
            ]
        };
        assert_eq!(height(pick(arcs(), 0.5)), 0.0);
        assert!(matches!(
            pick(arcs(), 0.0),
            Err(SectionVerdict::BranchesTied)
        ));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod nearer_rows {
    use super::nearer;
    use geom::Curve3;
    use geom_core::lift::Embed;
    use geom_core::test_support::members::{Draw, Tally, band, off, trial};
    use geom_core::{Interval, Point3, Sign, Tol};

    /// **Which branch passes nearer over a box is every member's**: the farther
    /// one a straight spline whose length moves with the box, so that a piece's
    /// reach straddles the zero, 10 to 11 zeros past the distance it is held
    /// to. A member stops there and refuses. Red where [`nearer`] drops the
    /// reach that the walk leaves open.
    #[test]
    fn the_nearer_branch_over_a_box_is_every_members() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let line = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                vec![Point3::origin(), Point3::new(0.0, 0.0, 1.0)],
                vec![1.0; 2],
            )
            .unwrap(),
        ));
        let boxed: Curve3<Interval> = line.fixture_at(Embed);
        fn read<T: geom::StoresFoot>(
            line: &Curve3<T>,
            p: T,
            (pieces, c, gap, along): (f64, f64, f64, f64),
        ) -> Option<Sign> {
            let eps = Tol::witness().eps();
            let f = T::from_f64;
            let long = off(p, (eps, c, 1.0)) * f(pieces);
            let q = Point3::new(f(0.25 + gap), T::zero(), f(along * pieces * eps));
            let near = ((line.clone(), None), f(0.25));
            let far = ((line.clone(), Some((T::zero(), long))), f(0.5));
            nearer(q, (&near, &far), band(Tol::witness())).ok()
        }
        let mut draw = Draw(0x11_234);
        let mut tally = Tally::default();
        for _ in 0..85 {
            let mut unit = || f64::from(u32::try_from(draw.word() % 1000).unwrap()) / 1000.0;
            let (gap, along) = (eps * (9.9 + 1.2 * unit()), unit());
            let pieces = f64::from(2u32 << draw.pick(&[0, 1, 2]));
            let c = draw.pick(&[-0.3, -0.05, 0.0, 0.05, 0.3]) * eps;
            let half = draw.pick(&[0.02, 0.2]) * eps;
            let pose = (pieces, c, gap, along);
            trial(
                &mut tally,
                (half, tol),
                |p| read(&boxed, p, pose),
                |p| read(&line, p, pose),
                || format!("{pose:?} ±{half:e}"),
            );
        }
        tally.holds("the nearer branch", 5);
        assert!(tally.open > 0, "{tally:?}");
    }
}

/// Rows on which direction of a wall [`translates_along`] and
/// [`normal_in_plane_along`] ask of its weights, where they are intervals.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod weight_direction_rows {
    use super::*;
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::{Interval, Point3, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// Three rows along `x`, bent, by two columns a unit of `z` apart.
    /// Its weights are one bracket to a row, or one to a column.
    fn wall(one_to_a_row: bool) -> NurbsSurface<Interval> {
        let knots = |p: usize| {
            let ends = [vec![0.0; p + 1], vec![1.0; p + 1]].concat();
            let knots = Knots::from(KnotVector::clamped(ends, p).unwrap());
            knots.map(Interval::from_f64).unwrap()
        };
        let brackets = |n: usize| -> Vec<_> {
            [(1.0, 1.0), (0.7, 0.71), (0.9, 0.92)][..n]
                .iter()
                .map(|&(lo, hi)| Interval::from_bounds(lo, hi))
                .collect()
        };
        let at = |i: usize, j: usize| {
            let (x, y) = [(0.0, 0.0), (1.0, 0.5), (2.0, 0.0)][i];
            Point3::new(x, y, [0.0, 1.0][j]).map(Interval::from_f64)
        };
        if one_to_a_row {
            let net = (0..3).flat_map(|i| [0, 1].map(|j| at(i, j))).collect();
            NurbsSurface::over_one_column(knots(2), knots(1), net, &brackets(3)).unwrap()
        } else {
            let net = [0, 1]
                .into_iter()
                .flat_map(|j| (0..3).map(move |i| at(i, j)))
                .collect();
            let turned = NurbsSurface::over_one_column(knots(1), knots(2), net, &brackets(2));
            turned.unwrap().transposed()
        }
    }

    /// **A wall moves along itself where its weights do not change along the
    /// move**, whichever parameter runs that way. *Breaks if* the weights are
    /// asked about the other direction.
    #[test]
    fn a_wall_translates_along_the_direction_its_weights_hold_in() {
        let z = Vec3::unit_z().map(Interval::from_f64);
        for (one_to_a_row, moves) in [(true, true), (false, false)] {
            let wall = wall(one_to_a_row);
            for wall in [wall.transposed(), wall] {
                let got = translates_along(&wall, z, Interval::from_f64(1.0), band());
                assert_eq!(got.is_some(), moves, "one weight to a row: {one_to_a_row}");
            }
        }
    }

    /// **A row's normal lies across the step to the next row where the two
    /// rows' weights are one**, whichever parameter counts the rows.
    /// *Breaks if* the weights are asked about along the row.
    #[test]
    fn a_rows_normal_is_read_where_the_weights_hold_across_it() {
        let z = Vec3::unit_z().map(Interval::from_f64);
        for (one_to_a_row, reads) in [(true, true), (false, false)] {
            let wall = wall(one_to_a_row);
            for (wall, axis) in [(wall.transposed(), ChartAxis::U), (wall, ChartAxis::V)] {
                for at in [0.0, 1.0].map(Interval::from_f64) {
                    let got =
                        normal_in_plane_along(&wall, axis, at, z, Interval::from_f64(1.0), band());
                    assert_eq!(got.is_some(), reads, "one weight to a row: {one_to_a_row}");
                }
            }
        }
    }
}

/// PROBE
pub static PROBE: [std::sync::atomic::AtomicUsize; 4] = [const { std::sync::atomic::AtomicUsize::new(0) }; 4];
/// PROBE
pub static MODE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
