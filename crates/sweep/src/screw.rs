//! **A section swept along a screw** (`crates/sweep/README.md`,
//! `[sweep.screw]`): a finished body between two planes square to an
//! axis, whose walls each know the screw and the curve that it moves.
//!
//! # What the author writes
//!
//! A screw is an axis, the climb for each turn, whose sign is the hand
//! (positive is right-handed), and how far it goes ([`ScrewExtent`]). How the section
//! stands to the axis is one datum with it, [`ScrewSection`], because each
//! stance places the axis where its own section can be read:
//!
//! - [`ScrewSection::Beside`]: a closed profile drawn in a plane that
//!   holds the axis, clear of it. A spring's wire.
//! - [`ScrewSection::Around`]: an open outline in such a plane, one climb
//!   long, whose end is its start moved along the axis by one climb. The
//!   screw closes it about the axis, and the body is what it encloses. A
//!   threaded rod.
//! - [`ScrewSection::Across`]: a closed profile drawn in the plane square
//!   to the axis, which crosses it at a point. A twisted bar.
//!
//! The body starts at the plane through the axis' origin (the sketch's own
//! plane, for a profile across the axis) and rises along the axis by the
//! climb's size for each turn, whichever the hand. So sliding the section
//! along the axis turns the body about it, and nothing else states a start
//! angle.
//!
//! # How it is built
//!
//! Every plane square to the axis cuts the sweep in one shape turned, the
//! *flat section* (`geom::SweptByScrew`). Each segment of the section is
//! one wall, or two where its loop has no other, fitted and certified in
//! `geom::surfaces::screw_fit`. Two walls that meet hold the end of their flat
//! sections as one point and the turn in one count of spans, so their
//! shared strut is one column of both nets, stated as the row of both
//! charts that it is (`loft`'s junction rule). A rim is its wall's first
//! or last row, and is stated in the wall's chart.
//!
//! A straight side of the section that runs along the axis keeps one
//! distance from it, so its wall is no fit but a cylinder about the axis,
//! one face however many turns there are: a thread's crest and its root.
//! It is so only where the numbers that the sketch holds, the side's two
//! ends and the axis' direction, cannot say otherwise than by their own
//! rounding, and never because the band cannot tell ([`runs_along`]). Two
//! such sides in one line, one after the other, are both fits. Its rims are arcs. The strut between it and the wall
//! beside is that wall's column, which goes round the cylinder by all the
//! turns, and is cut every half turn ([`ScrewSeam::ByHalfTurns`]), since an
//! edge that goes once round a cylinder or more is placed on it by no one reading.
//!
//! The loops are walked so that the flat section lies to their left as
//! the axis is looked down. The hand and the side of the axis that the
//! section stands on decide which way that is, so every wall's chart
//! normal points out of the material.
//!
//! # The walls stand apart only where the section says so
//!
//! The flat section of a profile in a plane with the axis winds it round
//! the axis, a whole turn for each climb. It meets itself exactly where
//! the profile meets itself moved along the axis by a whole number of
//! climbs. A profile across the axis is its own flat section, which its
//! validation proved simple. But a gap in the section is not the gap between
//! the walls, which lean through its plane and stand nearer than that by a
//! factor that the axis' distance and the climb set
//! ([`topo::screw_turns`]). So the section is read against itself, and
//! against its copy one climb on, for the distance that says it of the
//! walls, and each curve of it for how wide it is
//! ([`ScrewSweepError::TurnsMeet`], [`ScrewSweepError::TurnsUndecided`]).
//! No two walls are searched for a meeting.

use core::fmt;
use std::sync::Arc;

use geom::cover::{Core, Cover, Site};
use geom::{Curve3, NurbsCurve3, NurbsSurface, Screw, SweptByScrew};
use geom_brep::curve_pair::SpanEnd;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, FlatFit, Pcurve, ScrewFitError};
use geom_core::Bounds as _;
use geom_core::interval::Interval;
use geom_core::spline::SplineError;
use geom_core::{
    ArcSweep, Band, BandError, Decide, Indeterminate, Margin, Point2, Point3, Real, RigidMotion,
    Sign, Size, Tol, UnitVec3,
};
use profile::{ConstructedSegment, PlanarChain, SketchPlane, ValidatedProfile};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::screw_turns::{Nearness, SectionsUnread, Stance};
use topo::{Body, EdgeKey, EulerOpError, FaceKey, HalfEdgeKey, ShellKey, SolidKey, SurfaceSlot};

use crate::loft::{LoopSegment, clear_across, state_junction, strut_row};
use crate::revolve::axis::{AxisFrame, RadialReach};
use crate::revolve::{RevolveAxis, RevolveError};
use crate::swept::{
    CapEnd, EllipseUnbuilt, SweptKind, SweptSeg, cap_plane, decide, face_surface_key,
    placed_segment_spec, plant_hole_ring, transient_disc,
};

/// **A section, and how it stands to the screw's axis** (module docs).
///
/// The axis' origin is where the body starts: its near end lies in the
/// plane square to the axis there. Of an axis in the sketch
/// ([`Self::Beside`], [`Self::Around`]) nothing else is read off the origin,
/// so the same section with the origin elsewhere along the axis is the
/// same body cut at other heights, which is that body turned.
#[derive(Clone, Copy, Debug)]
pub enum ScrewSection<'a, T: Real> {
    /// A closed profile in a plane that holds the axis, clear of it.
    Beside {
        /// The profile, on its plane.
        profile: &'a ValidatedProfile<T>,
        /// The axis, in the profile's sketch.
        axis: RevolveAxis<T>,
    },
    /// An open outline in a plane that holds the axis, clear of it, whose
    /// end is its start moved along the axis by one climb.
    Around {
        /// The outline.
        outline: &'a PlanarChain<T>,
        /// Its plane.
        plane: SketchPlane<T>,
        /// The axis, in the outline's sketch.
        axis: RevolveAxis<T>,
    },
    /// A closed profile in the plane square to the axis. The axis is the
    /// plane's normal, and the body starts at the profile.
    Across {
        /// The profile, on its plane.
        profile: &'a ValidatedProfile<T>,
        /// Where the axis crosses the sketch.
        at: Point2<T>,
    },
}

/// **How far a screw goes**, in one of the forms that people state it in.
/// Either is positive: the climb's sign is the hand.
#[derive(Clone, Copy, Debug)]
pub enum ScrewExtent<T: Real> {
    /// How many turns it makes, whole or not.
    Turns(T),
    /// How long the body is, along the axis.
    Length(T),
}

/// What [`screw_sweep`] built, keyed.
#[derive(Debug)]
pub struct ScrewSwept<T: topo::AtRestPolicy> {
    /// The body, the door's leaf ([`topo::AtRestPolicy::leaf`]).
    pub body: T::Leaf,
    /// The solid.
    pub solid: SolidKey,
    /// Its outer shell.
    pub shell: ShellKey,
    /// The flat end at the far plane, facing along the axis.
    pub top: FaceKey,
    /// The flat end at the near plane, facing against the axis.
    pub bottom: FaceKey,
    /// The walls, `[loop][segment][part]`: the section's own loops and
    /// segments, in its own order. A segment has one part, or two where it
    /// is all of its loop.
    pub walls: Vec<Vec<Vec<FaceKey>>>,
    /// The edge that each corner of the section draws, `[loop][corner]`,
    /// corner `j` where segment `j` starts. An outline's last end is its
    /// first corner one turn on, and is not listed.
    pub seams: Vec<Vec<ScrewSeam>>,
    /// The edge between the two parts of a segment, `[loop][segment]`.
    pub joints: Vec<Vec<Option<EdgeKey>>>,
}

/// The edge that a corner of the section draws ([`ScrewSwept::seams`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScrewSeam {
    /// One edge from end to end.
    Whole(EdgeKey),
    /// The edge beside a wall that is a cylinder about the axis, in pieces:
    /// the first is [`ScrewSeam::FIRST_CUT`] of a turn long and each after it
    /// half a turn, so piece `k` starts at one place whatever the number of
    /// turns. The last runs to the far end: where there are several it is from
    /// a quarter to three quarters of a turn long, and where there is one it is
    /// as long as the screw.
    ByHalfTurns(Vec<EdgeKey>),
}

impl ScrewSeam {
    /// **Where the first cut of a seam in half turns stands**
    /// ([`ScrewSeam::ByHalfTurns`]), in turns from the near end. The names of
    /// the pieces and of the vertices between them stand by it.
    ///
    /// A vertex stands at each cut, and a plane, a tool's end or the thread's
    /// own end within ten tolerances of one is refused, so the cuts keep off
    /// the heights that people write. Above all they keep off the whole, half
    /// and quarter turns: at a tolerance of 1e-6 such a height is ten
    /// micrometres or more from every cut, at every pitch from 0.25 mm.
    /// Of other heights there, as the mean over twelve of those pitches (0.25,
    /// 0.35, 0.45, 0.5, 0.7, 0.8, 1, 1.25, 1.5, 1.75, 2 and 3 mm) and from either
    /// end, 3.2 % in steps of 0.1 mm come so near a cut, 3.9 % in steps of
    /// 0.05 mm and 8.1 % of `k/n` of a turn to `n` = 24
    /// (`the_cuts_keep_off_the_heights_that_are_written`).
    ///
    /// A cut just beside a quarter turn, at 0.249, would come near 2.9, 2.6 and
    /// 5.2 % of them. But those would be the quarter turns, at every pitch.
    pub const FIRST_CUT: f64 = 0.451_213_7;

    /// Its edges, from the near end to the far one.
    #[must_use]
    pub fn edges(&self) -> &[EdgeKey] {
        match self {
            Self::Whole(edge) => core::slice::from_ref(edge),
            Self::ByHalfTurns(edges) => edges,
        }
    }
}

geom_core::decisions! {
    /// What a screw sweep decides of its screw and its section.
    pub enum ScrewRead {
        /// The climb's sign, which is the hand.
        Climb,
        /// The rise over every turn is a height.
        Rise,
        /// The section's least distance from the axis.
        AxisClearance,
        /// An outline's end stands off its start by one climb.
        OutlineCloses,
        /// Which way an outline runs along the axis.
        OutlineRuns,
        /// Which way an outline's arc turns.
        ArcSense,
        /// Which way a side of the section that runs along the axis does.
        SideRuns,
    }
}

/// Why a section was not swept along a screw.
#[derive(Clone, Debug)]
pub enum ScrewSweepError {
    /// The run's tolerance could not form a classification band.
    Band(BandError),
    /// The profile has no loops.
    EmptyProfile,
    /// The profile bounds several regions. Each would sweep a solid of its
    /// own, and whether one region's turns stand clear of another's is not
    /// asked yet
    /// (`work/newverbs/a-screw-sweep-builds-one-region-of-several.md`).
    SeveralRegions {
        /// How many regions the profile bounds.
        regions: usize,
    },
    /// A segment is an ellipse arc, whose wall is not built yet: the
    /// profile may be valid.
    EllipseUnbuilt {
        /// The segment.
        segment: LoopSegment,
    },
    /// The scalar certifies nothing, and a screw's wall is a certified fit.
    NotCertifying,
    /// The axis has no direction.
    Axis {
        /// The axis' refusal.
        source: Box<RevolveError>,
    },
    /// The climb is zero at tolerance: a sweep about the axis alone.
    NoClimb,
    /// The turns are not a positive number, or rise by nothing at
    /// tolerance.
    NoRise,
    /// The length along the axis is not positive at tolerance.
    NoLength,
    /// The section touches or crosses the axis.
    MeetsAxis,
    /// The outline's end is not its start moved along the axis by one
    /// climb.
    OutlineOpen,
    /// An outline's arc has no radius, or no sweep, at tolerance.
    DegenerateArc {
        /// The leg.
        segment: usize,
    },
    /// A decision about the screw or its section fell in the band.
    Undecided {
        /// What was asked.
        read: ScrewRead,
        /// The escalation.
        source: Indeterminate,
    },
    /// Two walls would share points, or stand nearer than the tolerance
    /// tells from that: the section, moved along the axis by `turns` climbs,
    /// comes too near itself for a screw of this climb.
    TurnsMeet {
        /// Whether the section is an outline, whose end the climb fixes.
        outline: bool,
        /// How many climbs apart, 0 for two places of one section.
        turns: usize,
        /// The two segments, one twice where it is too narrow itself.
        segments: [LoopSegment; 2],
    },
    /// Whether two walls stand apart was not decided.
    TurnsUndecided {
        /// Whether the section is an outline, whose end the climb fixes.
        outline: bool,
        /// How many climbs apart.
        turns: usize,
        /// The two segments.
        segments: [LoopSegment; 2],
        /// The escalation, where a margin fell in the band.
        source: Option<Indeterminate>,
    },
    /// The kernel's readings of where two turns stand contradict each
    /// other.
    TurnsFault {
        /// The two segments.
        segments: [LoopSegment; 2],
        /// The readings.
        readings: &'static str,
    },
    /// A wall was not fitted, or its fit not certified.
    Wall {
        /// The segment whose wall it is.
        segment: LoopSegment,
        /// The refusal.
        source: ScrewFitError,
    },
    /// The count of spans that the turn needs was refused.
    Turn(ScrewFitError),
    /// A wall's boundary row did not stand as a curve.
    SeamStructure {
        /// The extraction's refusal.
        source: geom_core::spline::Built<SplineError>,
    },
    /// The body is not a finished body.
    NotFinished {
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// An Euler operator or a certified attach refused.
    Op {
        /// The refusal.
        source: EulerOpError,
    },
}

/// The question a [`ScrewRead`] asks, as a refusal's subject.
fn question(read: ScrewRead) -> &'static str {
    match read {
        ScrewRead::Climb => "whether the screw climbs along its axis",
        ScrewRead::Rise => "whether the screw rises by any height",
        ScrewRead::AxisClearance => "whether the section stands clear of the screw's axis",
        ScrewRead::OutlineCloses => "whether the outline's end is its start one climb on",
        ScrewRead::OutlineRuns => "which way the outline runs along the screw's axis",
        ScrewRead::ArcSense => "which way an arc of the outline turns",
        ScrewRead::SideRuns => "which way a side of the section runs along the screw's axis",
    }
}

/// An outline's leg as the section's segment: an outline is one loop.
fn outline_leg(segment: usize) -> LoopSegment {
    LoopSegment {
        loop_index: 0,
        segment,
    }
}

/// **One stretch of a refusal's sentence** ([`ScrewSweepError::parts`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalPart {
    /// Words, as they stand.
    Words(String),
    /// A segment of the section, where the sentence names it.
    Segment(LoopSegment),
}

/// A sentence being put together, in order.
struct Parts(Vec<RefusalPart>);

impl Parts {
    fn said(words: impl fmt::Display) -> Self {
        Self(Vec::new()).words(words)
    }

    fn words(mut self, words: impl fmt::Display) -> Self {
        self.0.push(RefusalPart::Words(words.to_string()));
        self
    }

    fn segment(mut self, segment: LoopSegment) -> Self {
        self.0.push(RefusalPart::Segment(segment));
        self
    }

    /// `[a, b]` as two places of the section `turns` climbs apart, which
    /// an `outline` is called by its own name.
    fn pair(self, outline: bool, turns: usize, [a, b]: [LoopSegment; 2]) -> Self {
        let whose = if outline {
            "the outline's "
        } else {
            "the section's "
        };
        let on = match turns {
            0 if a == b => return self.words("two places of ").words(whose).segment(a),
            0 => return self.words(whose).segment(a).words(" and ").segment(b),
            1 => " one climb on".to_owned(),
            k => format!(" {k} climbs on"),
        };
        let own = self.words(whose).segment(a).words(" and its ");
        own.segment(b).words(on)
    }
}

/// The way through for two walls that stand too near: `turns` climbs apart,
/// and `itself` for two places of one segment.
///
/// A longer climb moves a turn off the next, and leans the walls of one
/// turn further. An outline rises by its climb, so it takes a longer one
/// only with its end moved.
fn stand_further(outline: bool, turns: usize, itself: bool) -> &'static str {
    match (outline, turns, itself) {
        (false, 0, _) => "Recourse: widen the section there, or draw it wide or narrow of the axis",
        (false, ..) => "Recourse: give a longer climb, or a section that is shorter along the axis",
        (true, 0, true) => {
            "Recourse: draw it longer, or on a larger circle where it is more than half of one"
        }
        (true, 0, false) => "Recourse: draw the outline so that it keeps clear of itself",
        (true, ..) => {
            "Recourse: draw an outline that overhangs its climb by less, or give a longer climb \
             and end the outline as much further along the axis"
        }
    }
}

impl ScrewSweepError {
    /// Its sentence, each segment as the kernel counts it.
    fn write(
        &self,
        f: &mut fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> fmt::Result {
        self.parts(at).iter().try_for_each(|part| match part {
            RefusalPart::Words(words) => f.write_str(words),
            RefusalPart::Segment(segment) => write!(f, "{segment}"),
        })
    }

    /// **This refusal's sentence as its parts, in order**: a door whose
    /// author counts the section's segments another way writes each
    /// [`RefusalPart::Segment`] in its own count and the words as they
    /// stand. `Display` joins the parts with the kernel's count. `at` reads
    /// the ending as `render` does; `None` is the payload alone.
    #[must_use]
    pub fn parts(&self, at: Option<geom_brep::recourse::ReadAt>) -> Vec<RefusalPart> {
        use geom_brep::recourse::read_at;
        let said = match self {
            Self::Band(e) => Parts::said(e),
            Self::EmptyProfile => Parts::said(crate::EMPTY_PROFILE),
            Self::SeveralRegions { regions } => Parts::said(format_args!(
                "the profile bounds {regions} separate regions, and a screw sweep builds one. \
                 Recourse: sweep each region from a profile of its own"
            )),
            Self::EllipseUnbuilt { segment } => Parts::said("the section's ")
                .segment(*segment)
                .words(format_args!(" {}", crate::swept::ELLIPSE_UNBUILT)),
            Self::NotCertifying => Parts::said(format_args!(
                "a screw's wall is a certified fit, and a derivative carries no certificate. {}",
                geom_core::NOT_YET_ENDING
            )),
            Self::Axis { source } => Parts::said(format_args!(
                "the screw's axis: {}",
                read_at(source.as_ref(), at)
            )),
            Self::NoClimb => Parts::said(
                "the screw's climb is zero at tolerance, so it does not leave its own turn. \
                 Recourse: give a climb, or revolve the section",
            ),
            Self::NoRise => Parts::said(
                "the screw's turns are not a positive number that rises by a height at \
                 tolerance. Recourse: give a positive number of turns; the climb's sign is the \
                 hand",
            ),
            Self::NoLength => Parts::said(
                "the screw's length along its axis is not positive at tolerance. Recourse: give \
                 a positive length; the climb's sign is the hand",
            ),
            Self::MeetsAxis => Parts::said(
                "the section touches or crosses the screw's axis. Recourse: move it clear of \
                 the axis",
            ),
            Self::OutlineOpen => Parts::said(
                "the outline's end is not its start moved along the axis by one climb, so a \
                 turn does not close onto the next. Recourse: end the outline one climb from \
                 its start, at the same distance from the axis",
            ),
            Self::DegenerateArc { segment } => Parts::said("the arc of the outline's ")
                .segment(outline_leg(*segment))
                .words(format_args!(
                    " has no radius or no sweep at tolerance. {}",
                    geom_core::MOVE_RECOURSE
                )),
            Self::Undecided { read, source } => Parts::said(source.undecided(
                question(*read),
                source.ending(geom_core::COINCIDENCE_RECOURSE),
            )),
            Self::TurnsMeet {
                outline,
                turns,
                segments,
            } => {
                let what = match (outline, turns) {
                    (true, 0) => "the outline would meet itself, or come",
                    _ => "two walls of the sweep would meet, or stand",
                };
                Parts::said(what)
                    .words(" nearer than the tolerance tells apart: ")
                    .pair(*outline, *turns, *segments)
                    .words(". ")
                    .words(stand_further(*outline, *turns, segments[0] == segments[1]))
            }
            Self::TurnsUndecided {
                outline,
                turns,
                segments,
                source,
            } => {
                let asked = Parts::said(
                    "whether the walls stand apart that a screw of this climb makes of ",
                )
                .pair(*outline, *turns, *segments);
                match source {
                    // The question is said already, so its verdict follows it.
                    Some(source) => asked.words(source.undecided(
                        "",
                        stand_further(*outline, *turns, segments[0] == segments[1]),
                    )),
                    None => asked.words(format_args!(
                        " has no answer here. {}",
                        geom_core::NOT_YET_ENDING
                    )),
                }
            }
            Self::TurnsFault { segments, readings } => {
                Parts::said("the kernel's readings of where the section's ")
                    .segment(segments[0])
                    .words(" and ")
                    .segment(segments[1])
                    .words(format_args!(
                        " meet a turn on contradict each other ({readings}). {}",
                        geom_core::KERNEL_DEFECT_ENDING
                    ))
            }
            Self::Wall { segment, source } => Parts::said("the wall of the section's ")
                .segment(*segment)
                .words(format_args!(": {source}. {}", source.recourse())),
            Self::Turn(source) => Parts::said(format_args!(
                "the screw's turn: {source}. {}",
                source.recourse()
            )),
            Self::SeamStructure { source } => Parts::said(format_args!(
                "a wall's boundary row did not stand as a curve: {source}. {}",
                geom_core::KERNEL_DEFECT_ENDING
            )),
            Self::NotFinished { findings } => Parts::said(format_args!(
                "the swept body is not a finished body: {}",
                read_at(findings, at)
            )),
            Self::Op { source } => Parts::said(format_args!(
                "an Euler operation of the screw sweep refused: {}",
                read_at(source, at)
            )),
        };
        said.0
    }
}

geom_brep::ended_by_write!(ScrewSweepError);

impl std::error::Error for ScrewSweepError {}

impl From<EulerOpError> for ScrewSweepError {
    fn from(source: EulerOpError) -> Self {
        Self::Op {
            source: source.from_driver(),
        }
    }
}

/// A decision, its escalation as this door's refusal.
fn ask<T: Decide>(read: ScrewRead, margin: Margin<T>, band: Band) -> Result<Sign, ScrewSweepError> {
    decide(read, margin, band).map_err(|escalation| ScrewSweepError::Undecided {
        read,
        source: escalation.erased(),
    })
}

/// One segment of the section, or one of the two halves that a loop of one
/// segment is cut into, as it stands in space.
#[derive(Clone)]
struct Piece<T: Real> {
    at: LoopSegment,
    part: usize,
    /// The section's corner that the piece starts at, as its loop is
    /// walked. `None` at a cut.
    corner: Option<usize>,
    curve: Curve3<T>,
    span: (T, T),
}

/// The section's loops in the plane, in its own order, and which corner of
/// the loop each segment ends at.
struct Flat<T: Real> {
    loops: Vec<Vec<SweptSeg<T>>>,
    motion: RigidMotion<T>,
    /// Whether it is an outline, which runs on into its copy.
    outline: bool,
}

impl<T: Decide> Flat<T> {
    fn of_profile(profile: &ValidatedProfile<T>) -> Result<Self, ScrewSweepError> {
        let segs = |(loop_index, lp): (usize, &profile::ValidatedLoop<T>)| {
            (0..lp.segments().len())
                .map(|j| SweptSeg::forward(lp, j))
                .collect::<Result<Vec<_>, _>>()
                .map_err(
                    |EllipseUnbuilt { segment_index }| ScrewSweepError::EllipseUnbuilt {
                        segment: LoopSegment {
                            loop_index,
                            segment: segment_index,
                        },
                    },
                )
        };
        Ok(Self {
            loops: profile
                .loops()
                .enumerate()
                .map(segs)
                .collect::<Result<_, _>>()?,
            motion: profile.plane().frame(),
            outline: false,
        })
    }

    /// The outline's legs, each arc's radius read as a size and its sense
    /// decided: an open path's doors decide neither.
    fn of_outline(
        outline: &PlanarChain<T>,
        plane: SketchPlane<T>,
        band: Band,
    ) -> Result<Self, ScrewSweepError> {
        let legs = outline
            .legs()
            .enumerate()
            .map(|(j, leg)| {
                let turn = match leg.segment {
                    // Neither turn is read: `of_leg` refuses an ellipse arc.
                    ConstructedSegment::Line { .. } | ConstructedSegment::Ellipse { .. } => {
                        ArcSweep::Ccw
                    }
                    ConstructedSegment::Arc { arc, .. } => {
                        let none = ScrewSweepError::DegenerateArc { segment: j };
                        if Size::new(arc.radius).is_err() {
                            return Err(none);
                        }
                        match ask(
                            ScrewRead::ArcSense,
                            Margin::of(arc.sweep * arc.radius),
                            band,
                        )? {
                            Sign::Positive => ArcSweep::Ccw,
                            Sign::Negative => ArcSweep::Cw,
                            Sign::Zero => return Err(none),
                        }
                    }
                };
                SweptSeg::of_leg(&leg, j, turn).map_err(|EllipseUnbuilt { segment_index }| {
                    ScrewSweepError::EllipseUnbuilt {
                        segment: LoopSegment {
                            loop_index: 0,
                            segment: segment_index,
                        },
                    }
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            loops: vec![legs],
            motion: plane.frame(),
            outline: true,
        })
    }

    /// Loop `l`'s segments placed, the whole section moved by `along` in
    /// space.
    fn placed(&self, l: usize, along: geom_core::Vec3<T>, tol: Tol) -> Vec<Piece<T>> {
        let motion = self.motion.with_origin(self.motion.origin() + along);
        self.loops[l]
            .iter()
            .enumerate()
            .map(|(j, seg)| {
                let from = motion.transform_point(Point3::new(seg.a.x, seg.a.y, T::zero()));
                let spec = placed_segment_spec(seg, motion, from, tol);
                Piece {
                    at: LoopSegment {
                        loop_index: l,
                        segment: j,
                    },
                    part: 0,
                    corner: Some(j),
                    curve: spec.carrier.curve().clone(),
                    span: (spec.param_start, spec.param_end),
                }
            })
            .collect()
    }

    /// Loop `l` as the sweep walks it: backwards where `back`, and a lone
    /// segment in two halves, since a wall runs between two struts.
    fn walked(&self, l: usize, back: bool, tol: Tol) -> Vec<Piece<T>> {
        let zero = geom_core::Vec3::new(T::zero(), T::zero(), T::zero());
        let mut pieces = self.placed(l, zero, tol);
        if let [whole] = &pieces[..] {
            let (a, b) = whole.span;
            let mid = geom_core::bracket_mid((a, b));
            let half = |part, corner, span| Piece {
                part,
                corner,
                span,
                ..whole.clone()
            };
            pieces = vec![half(0, Some(0), (a, mid)), half(1, None, (mid, b))];
        }
        if !back {
            return pieces;
        }
        // A piece walked backwards starts where the next one started.
        let starts: Vec<Option<usize>> = pieces.iter().map(|p| p.corner).collect();
        let n = pieces.len();
        for (j, p) in pieces.iter_mut().enumerate() {
            p.corner = starts[(j + 1) % n];
            p.span = (p.span.1, p.span.0);
        }
        pieces.reverse();
        pieces
    }

    /// The section's least signed distance from `frame`'s axis, over its
    /// segments. An open outline's last point starts none, and stands as
    /// far as its first.
    fn reach(&self, frame: &AxisFrame<T>) -> RadialReach<T> {
        let starts = self.loops.iter().flatten().map(|s| (s.a, s.kind.get()));
        RadialReach::over(starts, frame)
    }

    /// Where segment `s` stands along the axis, as point values: between
    /// its ends for a line, and for an arc within its circle and within its
    /// own length of its start.
    fn heights(s: &SweptSeg<T>, frame: &AxisFrame<T>) -> Option<(f64, f64)> {
        let read = |x: T| x.structure_ends().map(|e| (e.lo(), e.hi()));
        let from = frame.axial(s.a);
        let (a, b) = (read(from)?, read(frame.axial(s.b))?);
        let SweptKind::Arc { arc, .. } = s.kind.get() else {
            return Some((a.0.min(b.0), a.1.max(b.1)));
        };
        let about = |at: T, by: T| Some((read(at - by)?.0, read(at + by)?.1));
        let circle = about(frame.axial(arc.centre), arc.radius)?;
        let length = about(from, arc.sweep.abs() * arc.radius)?;
        Some((circle.0.max(length.0), circle.1.min(length.1)))
    }

    /// The most that segment `s` stands from `at` in the sketch, an arc as
    /// far as its whole circle. `None` where a number is not finite.
    fn farthest(s: &SweptSeg<T>, at: Point2<T>) -> Option<T> {
        let zero = T::zero();
        let lift = |p: Point2<T>| Point3::new(p.x, p.y, zero);
        let cover = match s.kind.get() {
            SweptKind::Line { .. } => Cover::segment(lift(s.a), lift(s.b)),
            SweptKind::Arc { arc, .. } => Cover::circle(Core {
                axis: geom::Line {
                    origin: lift(arc.centre),
                    dir: UnitVec3::exact_z(),
                },
                radius: arc.radius,
            }),
            SweptKind::Ellipse(none) => match none {},
        }?;
        Some(cover.farthest_from(&Site::Point(lift(at))))
    }
}

/// A section stood to its axis ([`stand`]), with what [`walls_apart`] reads
/// it by.
struct Stood<T: Real> {
    flat: Flat<T>,
    /// The screw's frame.
    frame: geom::Frame<T>,
    /// Whether its loops are walked backwards.
    back: bool,
    stance: Placed<T>,
}

/// A side of the section that runs along the axis: its wall is a cylinder.
#[derive(Clone, Copy)]
struct Round<T: Real> {
    /// How far it stands from the axis.
    radius: geom::Radius<T>,
    /// The angle, about the screw's axis, that its wall goes round by in
    /// one flat section, from where the walk enters it to where it leaves.
    /// Not zero.
    turn: T,
    /// Whether that is counterclockwise, and so the material is inside it.
    ccw: bool,
}

impl<T: Decide> Stood<T> {
    /// **The cylinder that the wall of `piece` is**, or `None` where it is a
    /// fit: its segment is a line that [`runs_along`] the axis.
    fn round(&self, piece: &Piece<T>, rate: T, band: Band, tol: Tol) -> Option<Round<T>> {
        let Placed::Along { about, axis, .. } = &self.stance else {
            return None;
        };
        let s = &self.flat.loops[piece.at.loop_index][piece.at.segment];
        let SweptKind::Line { .. } = s.kind.get() else {
            return None;
        };
        if !runs_along((s.a, s.b), *axis, tol.eps()) {
            return None;
        }
        let radius = about.r(s.a);
        let radius = geom::Radius::new(radius, band).ok()?;
        // The flat section of a point that rises is turned back by its rise.
        let rises = about.axis.get().dot(self.frame.axis()) * (about.axial(s.b) - about.axial(s.a));
        let rises = if self.back { T::zero() - rises } else { rises };
        let turn = T::zero() - rate * rises;
        let ccw = match ask(ScrewRead::SideRuns, Margin::of(turn * radius.get()), band).ok()? {
            Sign::Positive => true,
            Sign::Negative => false,
            Sign::Zero => return None,
        };
        Some(Round { radius, turn, ccw })
    }

    /// Which walls of `pieces`, a loop as it is walked, are cylinders. Two
    /// sides in one line, one after the other, are not: the strut between
    /// them would lie in one cylinder on both of its sides.
    fn rounds(&self, pieces: &[Piece<T>], rate: T, band: Band, tol: Tol) -> Vec<Option<Round<T>>> {
        let rounds: Vec<_> = (pieces.iter())
            .map(|p| self.round(p, rate, band, tol))
            .collect();
        let n = rounds.len();
        (0..n)
            .map(|j| {
                let alone = rounds[(j + 1) % n].is_none() && rounds[(j + n - 1) % n].is_none();
                rounds[j].filter(|_| alone)
            })
            .collect()
    }
}

/// The most that rounding leans a side that runs along the axis, over the
/// side: so many times the unit roundoff `u` of the farther of its ends from
/// the sketch's origin and of its length together.
///
/// It is counted from what a section turned in its sketch goes through. A
/// corner is two products and their sum in each coordinate, which puts it off
/// across the axis by `(1 + √2)·u` of its distance at most, and a side has two
/// corners: 4.9. A sine and a cosine are each within an ulp, `2u`, which turns
/// the side by `2u` and the axis by as much again, and an angle of up to half a
/// turn in radians is held to `2u`: 6 of the length. Over twenty thousand
/// angles a thread's crest and root lean by 1.9 at most.
const ROUNDINGS: f64 = 6.0;

/// How wide the lean of a side that runs along the axis may be known, over what
/// [`ROUNDINGS`] allow, where its numbers are intervals.
///
/// **It is a choice, and no bound.** An interval does not say whether it is wide
/// by rounding or by a parameter that moves, so some width has to part the two.
/// A section turned by an angle known to a point is up to 8.3 allowances wide,
/// over a hundred thousand of them, and one turned by a product or by a sum of
/// two angles formed in intervals up to 12.2. A box of a parameter that turns
/// the whole sketch by more than some `1e-14` is wider than this; one that turns
/// the axis alone beside a short side may be wider and pass. What
/// bounds the lean of every side that passes is the hundredth of the tolerance
/// that [`runs_along`] holds it to, whatever is allowed here.
///
/// What it misses, an angle made in many steps, is a fit there and a cylinder
/// at `f64`. Both are the one body, within its tolerance, and each says what it
/// is. But an edge beside the cylinder is in pieces and one beside the fit is
/// whole, so a name of the one, or a radius, is refused over the other.
const INTERVAL_ROUNDINGS: f64 = 16.0;

/// **Whether the side from `a` to `b` runs along `axis`**, by the numbers that
/// the sketch holds and what rounding does to them: how much nearer to the axis
/// one end stands than the other is no more than [`ROUNDINGS`] allow.
///
/// Nothing is measured against the tolerance `eps` to say that it does. Where
/// the allowance, or all that the lean may be, is not small beside it, as some
/// tens of metres from the sketch's origin at the finest one, the answer is
/// that it does not, and the wall is a fit.
///
/// A number known to an interval is read at its middle, and the whole of what
/// the intervals allow is no wider than [`INTERVAL_ROUNDINGS`] of the
/// allowances. A side that a parameter moves over a box is therefore no
/// cylinder.
fn runs_along<T: Decide>(
    (a, b): (Point2<T>, Point2<T>),
    axis: geom_core::Vec2<T>,
    eps: f64,
) -> bool {
    let ends = |x: T| x.structure_ends().map(|e| (e.lo(), e.hi()));
    let held = [a.x, a.y, b.x, b.y, axis.x, axis.y].map(ends);
    let [Some(ax), Some(ay), Some(bx), Some(by), Some(dx), Some(dy)] = held else {
        return false;
    };
    let lean = |[ax, ay, bx, by, dx, dy]: [(f64, f64); 6]| {
        let [ax, ay, bx, by, dx, dy] =
            [ax, ay, bx, by, dx, dy].map(|(lo, hi)| Interval::from_bounds(lo, hi));
        ((bx - ax) * dy - (by - ay) * dx)
            .ends()
            .map(|e| (e.lo(), e.hi()))
    };
    let whole = [ax, ay, bx, by, dx, dy];
    let middles = whole.map(|(lo, hi)| {
        let at = geom_core::mid_param(lo, hi);
        (at, at)
    });
    let (Some(at), Some(over)) = (lean(middles), lean(whole)) else {
        return false;
    };
    let [ax, ay, bx, by, dx, dy] = middles.map(|(at, _)| at);
    let reach = ax.hypot(ay).max(bx.hypot(by)) + (bx - ax).hypot(by - ay);
    let allowed = ROUNDINGS * 0.5 * f64::EPSILON * reach;
    let along = dx.hypot(dy);
    // The whole of what the lean may be, which the edge beside is charged.
    let most = over.1.max(-over.0);
    allowed <= 0.01 * eps
        && most <= 0.01 * eps * along
        && at.0.max(-at.1) <= allowed * along
        && over.1 - over.0 <= INTERVAL_ROUNDINGS * allowed * along
}

/// How a section stands to the axis, as [`walls_apart`] reads it.
enum Placed<T: Real> {
    /// Across the axis, which crosses the sketch here.
    Across(Point2<T>),
    /// In a plane with the axis.
    Along {
        /// The section's side of the axis, to its left.
        about: AxisFrame<T>,
        /// The axis' direction in the sketch, as the author wrote it.
        axis: geom_core::Vec2<T>,
        /// One climb along the axis, in space, and as `about` measures it.
        step: (geom_core::Vec3<T>, T),
    },
}

/// **Whether the walls stand apart** (module docs), each within ε of its
/// screw.
///
/// The section is read against itself, all of its loops, and against its
/// copies along the axis. The outer loop is connected, so one climb
/// answers for each ([`topo::screw_turns`]), and a hole cannot reach
/// another turn before the loop round it does. An outline is one curve
/// through all its turns: the end of each copy is the start of the next.
/// It is read against each copy that its heights reach. One that crosses a
/// later copy crosses the first too, since a loop once round a cylinder or
/// more that never crosses itself goes round once, so only how near it
/// comes to a later copy, about the corner that it shares with the first,
/// is left to those questions.
fn walls_apart<T: geom::StoresFoot>(
    stood: &Stood<T>,
    climb: T,
    band: Band,
    tol: Tol,
) -> Result<(), ScrewSweepError> {
    let flat = &stood.flat;
    let zero = geom_core::Vec3::new(T::zero(), T::zero(), T::zero());
    let whole: Vec<Vec<Piece<T>>> = (0..flat.loops.len())
        .map(|l| flat.placed(l, zero, tol))
        .collect();
    let strays = 2.0 * tol.eps();
    let along = match &stood.stance {
        Placed::Across(_) => None,
        Placed::Along { about, .. } => Some(Stance::Along {
            axis: about.axis,
            nearest: flat.reach(about).lo,
        }),
    };
    let unread = |turns: usize, segments| ScrewSweepError::TurnsUndecided {
        outline: flat.outline,
        turns,
        segments,
        source: None,
    };
    // What two segments are asked for, `turns` climbs apart.
    let wide = |turns: usize, x: LoopSegment, y: LoopSegment| {
        let of = |s: LoopSegment| &flat.loops[s.loop_index][s.segment];
        let stance = match (&stood.stance, along) {
            (Placed::Across(at), _) => {
                let far = |s| Flat::farthest(of(s), *at).ok_or_else(|| unread(turns, [x, y]));
                Stance::Across {
                    farthest: far(x)?.min(far(y)?),
                }
            }
            (Placed::Along { .. }, Some(along)) => along,
            (Placed::Along { .. }, None) => unreachable!("a section along the axis has a reach"),
        };
        stance
            .nearness(climb, strays, band)
            .ok_or_else(|| unread(turns, [x, y]))
    };
    // The corner that an end of a segment is, its copy's own: an outline's
    // are numbered on through its copies.
    let corner = |at: LoopSegment, copy: usize, end: SpanEnd| {
        let n = flat.loops[at.loop_index].len();
        let next = at.segment + usize::from(end == SpanEnd::Stop);
        if flat.outline {
            (0, 0, copy * n + next)
        } else {
            (at.loop_index, copy, next % n)
        }
    };
    let ask = |x: &Piece<T>, y: &Piece<T>, turns: usize| {
        let joined = |on_x, on_y| corner(x.at, 0, on_x) == corner(y.at, turns, on_y);
        pair_apart(
            flat.outline,
            (x, y),
            joined,
            turns,
            &wide(turns, x.at, y.at)?,
        )
    };

    // ---- The section against itself. ----
    let all: Vec<&Piece<T>> = whole.iter().flatten().collect();
    for (i, x) in all.iter().enumerate() {
        wide_enough(flat, x, &wide(0, x.at, x.at)?)?;
        for y in &all[i + 1..] {
            ask(x, y, 0)?;
        }
    }

    // ---- And against its copies. ----
    let Placed::Along { about, step, .. } = &stood.stance else {
        return Ok(());
    };
    if !flat.outline {
        let moved = flat.placed(0, step.0, tol);
        for x in &whole[0] {
            for y in &moved {
                ask(x, y, 1)?;
            }
        }
        return Ok(());
    }
    let heights: Vec<Option<(f64, f64)>> = flat.loops[0]
        .iter()
        .map(|s| Flat::heights(s, about))
        .collect();
    let pitch = step.1.structure_ends().map(|e| (e.lo(), e.hi()));
    for (i, x) in whole[0].iter().enumerate() {
        for (j, y) in whole[0].iter().enumerate() {
            let asked = wide(1, x.at, y.at)?.most();
            let copies = match (heights[i], heights[j], pitch) {
                (Some(x), Some(y), Some(pitch)) => reached(x, y, pitch, asked),
                _ => None,
            }
            .ok_or_else(|| unread(1, [x.at, y.at]))?;
            for turns in copies {
                // The copy's distance is a count of climbs.
                let moved = &flat.placed(0, step.0 * T::integer(turns), tol)[j];
                ask(x, moved, turns)?;
            }
        }
    }
    Ok(())
}

/// The copies, from the first on, whose heights `y` come within `asked` of
/// `x` where each stands `pitch` further along the axis than the last.
/// `None` where a number is not finite. A segment that a wall was fitted
/// to is no more than some hundreds of climbs tall, so they are few.
fn reached(
    x: (f64, f64),
    y: (f64, f64),
    pitch: (f64, f64),
    asked: f64,
) -> Option<core::ops::RangeInclusive<usize>> {
    // Climbs down the axis are the same question with it turned over.
    let ((x, y), pitch) = if pitch.0 > 0.0 {
        ((x, y), pitch)
    } else {
        let over = |(lo, hi): (f64, f64)| (-hi, -lo);
        ((over(x), over(y)), over(pitch))
    };
    let first = ((x.0 - y.1 - asked) / pitch.1).floor().max(1.0);
    let last = ((x.1 - y.0 + asked) / pitch.0).ceil().max(0.0);
    if !(pitch.0 > 0.0 && first.is_finite() && last.is_finite()) {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // finite, not negative
    Some(first as usize..=last as usize)
}

/// Whether one segment is wide enough for its wall to stand apart from
/// itself, and the edges at its two ends from each other: its ends, where
/// they are two corners, and across its circle, where it is more than half
/// of one. A shorter arc is nowhere nearer itself than at its ends.
fn wide_enough<T: Decide>(
    flat: &Flat<T>,
    x: &Piece<T>,
    near: &Nearness<T>,
) -> Result<(), ScrewSweepError> {
    let lp = &flat.loops[x.at.loop_index];
    let mut asked = Vec::new();
    if lp.len() > 1 {
        let (a, b) = x.span;
        let ends = (x.curve.eval(a), x.curve.eval(b));
        asked.push(topo::screw_turns::stands_apart(ends.0, ends.1, near));
    }
    if let SweptKind::Arc { arc, .. } = lp[x.at.segment].kind.get() {
        let sweep = arc.sweep.abs().structure_ends();
        if sweep.is_none_or(|e| e.hi() > core::f64::consts::PI) {
            asked.push(topo::screw_turns::circle_stands_apart(arc.radius, near));
        }
    }
    let segments = [x.at; 2];
    let outline = flat.outline;
    for read in asked {
        match read {
            Ok(true) => {}
            Ok(false) => {
                return Err(ScrewSweepError::TurnsMeet {
                    outline,
                    turns: 0,
                    segments,
                });
            }
            Err(source) => {
                return Err(ScrewSweepError::TurnsUndecided {
                    outline,
                    turns: 0,
                    segments,
                    source: Some(source),
                });
            }
        }
    }
    Ok(())
}

/// One pair of [`walls_apart`]: `joined` answers whether two ends are the
/// one point that both segments hold.
fn pair_apart<T: geom::StoresFoot>(
    outline: bool,
    (x, y): (&Piece<T>, &Piece<T>),
    joined: impl Fn(SpanEnd, SpanEnd) -> bool,
    turns: usize,
    near: &Nearness<T>,
) -> Result<(), ScrewSweepError> {
    let segments = [x.at, y.at];
    let meets =
        topo::screw_turns::sections_meet([(&x.curve, x.span), (&y.curve, y.span)], joined, near)
            .map_err(|refusal| match refusal {
                SectionsUnread::Undecided(source) => ScrewSweepError::TurnsUndecided {
                    outline,
                    turns,
                    segments,
                    source,
                },
                SectionsUnread::Fault(readings) => {
                    ScrewSweepError::TurnsFault { segments, readings }
                }
            })?;
    if meets {
        return Err(ScrewSweepError::TurnsMeet {
            outline,
            turns,
            segments,
        });
    }
    Ok(())
}

/// One wall as it is built: its net, for the rows that its edges run
/// along, and its slot, which the face takes.
struct Wall<T: Real> {
    net: NurbsSurface<T>,
    stands: Stands<T>,
}

/// What a wall's face stands on.
enum Stands<T: Real> {
    /// The fit's own slot, until the face has taken it.
    Fit(Option<SurfaceSlot<T>>),
    /// A cylinder about the axis.
    Round(Round<T>),
}

impl<T: Real> Wall<T> {
    fn round(&self) -> Option<&Round<T>> {
        match &self.stands {
            Stands::Fit(_) => None,
            Stands::Round(round) => Some(round),
        }
    }
}

/// **A section swept along a screw** (module docs): `climb` is the height
/// gained for each turn, whose sign is the hand, and `extent` how far it
/// goes, up to about 680 turns: a wall is one fit of at least 24 spans
/// for each turn, and of 16384 at most
/// ([`ScrewFitError::TooManySpans`]). The body starts at the axis' origin
/// ([`ScrewSection`]).
///
/// # Errors
///
/// [`ScrewSweepError`]: a screw with no climb or no rise, a section that
/// touches the axis it is drawn beside, two walls that meet or stand too
/// near to tell from that, a wall whose
/// fit is not certified within ε of its screw, a scalar that certifies
/// nothing, and the operators' own refusals.
///
/// # Panics
///
/// On a kernel bug: an edge the operation stored whose own span or winding
/// reads certainly refused where it is re-described.
pub fn screw_sweep<T: Decide + topo::AtRestPolicy>(
    section: ScrewSection<'_, T>,
    climb: T,
    extent: ScrewExtent<T>,
    tol: Tol,
) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let band = Band::linear(tol).map_err(ScrewSweepError::Band)?;
    let Some(lane) = T::screw_lane() else {
        return Err(ScrewSweepError::NotCertifying);
    };
    let right_handed = match ask(ScrewRead::Climb, Margin::of(climb), band)? {
        Sign::Positive => true,
        Sign::Negative => false,
        Sign::Zero => return Err(ScrewSweepError::NoClimb),
    };
    let pitch = if right_handed {
        climb
    } else {
        T::zero() - climb
    };
    // A length written is the body's own, and is not read through the turns.
    let (rise, none) = match extent {
        ScrewExtent::Turns(turns) => (pitch * turns, ScrewSweepError::NoRise),
        ScrewExtent::Length(length) => (length, ScrewSweepError::NoLength),
    };
    if ask(ScrewRead::Rise, Margin::of(rise), band)? != Sign::Positive {
        return Err(none);
    }

    let stood = stand(&section, pitch, right_handed, band)?;
    let (flat, back) = (&stood.flat, stood.back);
    let screw = Screw {
        frame: stood.frame,
        climb,
    };

    // ---- The walls: the flat sections fitted, their ends made one point
    // where they meet, and the turn in one count of spans for all. ----
    let loops: Vec<Vec<Piece<T>>> = (0..flat.loops.len())
        .map(|l| flat.walked(l, back, tol))
        .collect();
    let described = |p: &Piece<T>| SweptByScrew {
        screw,
        curve: p.curve.clone(),
        span: p.span,
        rise,
    };
    let refused = |p: &Piece<T>| {
        let segment = p.at;
        move |source| ScrewSweepError::Wall { segment, source }
    };
    let mut fits: Vec<Vec<FlatFit<T>>> = Vec::with_capacity(loops.len());
    for pieces in &loops {
        let raw = pieces
            .iter()
            .map(|p| lane.section(&described(p), tol).map_err(refused(p)))
            .collect::<Result<Vec<_>, _>>()?;
        let starts: Vec<(T, T)> = raw.iter().map(|f| f.ends()[0]).collect();
        let n = starts.len();
        fits.push(
            raw.into_iter()
                .enumerate()
                .map(|(j, f)| f.between([starts[j], starts[(j + 1) % n]]))
                .collect(),
        );
    }
    // Asked before a wall is stood, and after the fits, which say what a
    // section too tall for one is refused for.
    walls_apart(&stood, climb, band, tol)?;
    let far = fits
        .iter()
        .flatten()
        .map(FlatFit::reach)
        .fold(0.0, f64::max);
    let spans = geom::surfaces::screw_fit::turn_spans(&screw, rise, far, tol)
        .map_err(ScrewSweepError::Turn)?;
    let walls = loops
        .iter()
        .zip(&fits)
        .map(|(pieces, fits)| {
            pieces
                .iter()
                .zip(fits)
                .zip(stood.rounds(pieces, screw.rate(), band, tol))
                .map(|((p, fit), round)| {
                    let spec = geom::surfaces::screw_fit::wall(&described(p), fit, spans)
                        .map_err(refused(p))?;
                    let net = spec.fit.clone();
                    // A cylinder's net is certified too: it is read for the
                    // corners and the strut that it shares.
                    let slot = SurfaceSlot::certify_screw(spec, lane, tol).map_err(refused(p))?;
                    let stands = round.map_or(Stands::Fit(Some(slot)), Stands::Round);
                    Ok(Wall { net, stands })
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, ScrewSweepError>>()?;
    assemble(&screw, (pitch, rise), &loops, walls, tol)
}

/// Refuses a profile that does not bound one region
/// ([`ScrewSweepError::SeveralRegions`]). Of one that does, loop 0 is the
/// outer loop, which [`walls_apart`] and [`assemble`] read.
fn one_region<T: Real>(profile: &ValidatedProfile<T>) -> Result<(), ScrewSweepError> {
    match profile.regions().len() {
        0 => Err(ScrewSweepError::EmptyProfile),
        1 => Ok(()),
        regions => Err(ScrewSweepError::SeveralRegions { regions }),
    }
}

/// The section in its plane and how it stands to the axis, with what is
/// asked of that.
fn stand<T: geom::StoresFoot>(
    section: &ScrewSection<'_, T>,
    pitch: T,
    right_handed: bool,
    band: Band,
) -> Result<Stood<T>, ScrewSweepError> {
    let (flat, axis, plane, runs_on) = match *section {
        ScrewSection::Across { profile, at } => {
            one_region(profile)?;
            let flat = Flat::of_profile(profile)?;
            let motion = flat.motion;
            let on_axis = motion.transform_point(Point3::new(at.x, at.y, T::zero()));
            let frame = geom::Frame::of_motion(&motion.with_origin(on_axis));
            return Ok(Stood {
                flat,
                frame,
                back: false,
                stance: Placed::Across(at),
            });
        }
        ScrewSection::Beside { profile, axis } => {
            one_region(profile)?;
            (Flat::of_profile(profile)?, axis, *profile.plane(), None)
        }
        ScrewSection::Around {
            outline,
            plane,
            axis,
        } => (
            Flat::of_outline(outline, plane, band)?,
            axis,
            plane,
            Some((outline.start(), outline.end())),
        ),
    };
    let authored =
        AxisFrame::build(plane, &axis, band).map_err(|source| ScrewSweepError::Axis {
            source: Box::new(source),
        })?;
    let left = flat.reach(&authored).lies_left(band);
    let about = if left { authored.reflected() } else { authored };
    if ask(
        ScrewRead::AxisClearance,
        Margin::of(flat.reach(&about).lo),
        band,
    )? != Sign::Positive
    {
        return Err(ScrewSweepError::MeetsAxis);
    }
    let (one, back) = match runs_on {
        // The sketch's own frame carries the section's side to its left,
        // and laying it flat runs it against the hand. A section on the
        // axis' other side is that reflected.
        None => (pitch, right_handed != left),
        // The flat outline goes round the axis counterclockwise where it
        // runs against the climb.
        Some((start, end)) => {
            let along = authored.axial(end) - authored.axial(start);
            let rises = match ask(ScrewRead::OutlineRuns, Margin::of(along), band)? {
                Sign::Positive => true,
                Sign::Negative => false,
                Sign::Zero => return Err(ScrewSweepError::OutlineOpen),
            };
            let one = if rises { pitch } else { T::zero() - pitch };
            let off = (end - start) - authored.dir_sk * one;
            if ask(ScrewRead::OutlineCloses, Margin::norm2(off), band)? != Sign::Zero {
                return Err(ScrewSweepError::OutlineOpen);
            }
            (one, rises == right_handed)
        }
    };
    Ok(Stood {
        flat,
        frame: about.chart(),
        back,
        stance: Placed::Along {
            about,
            axis: axis.dir,
            step: (
                authored.axis.get() * one,
                about.axis.get().dot(authored.axis.get()) * one,
            ),
        },
    })
}

/// The body: the near end's loops, a strut from every corner, the walls
/// between them, and then every edge stated where it rests.
fn assemble<T: Decide + topo::AtRestPolicy>(
    screw: &Screw<T>,
    (pitch, rise): (T, T),
    loops: &[Vec<Piece<T>>],
    mut walls: Vec<Vec<Wall<T>>>,
    tol: Tol,
) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let corners = |top: bool| -> Vec<Vec<Point3<T>>> {
        walls
            .iter()
            .map(|lp| {
                lp.iter()
                    .map(|w| {
                        let nv = w.net.control_counts().1;
                        w.net.control()[if top { nv - 1 } else { 0 }]
                    })
                    .collect()
            })
            .collect()
    };
    let (near, far) = (corners(false), corners(true));
    let station = screw.frame.motion();
    let cap = |end: CapEnd, at: T| FaceSurface::New {
        surface: cap_plane(
            station.with_origin(screw.frame.at_local((T::zero(), T::zero(), at))),
            false,
            end,
        ),
        sense: FaceSense::ALONG,
    };

    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    // ---- The near end: each loop's chain, straight until its walls
    // exist to state its rims in. ----
    let seed = body.mvfs(near[0][0], FaceSense::ALONG)?;
    let (mut bases, mut rims) = (Vec::new(), Vec::new());
    let mut bottom: Option<FaceKey> = None;
    for (l, at) in near.iter().enumerate() {
        let (ring, surface) = match bottom {
            None => (seed.r#loop, cap(CapEnd::Start, T::zero())),
            Some(cap_face) => {
                let anchor: HalfEdgeKey = {
                    let outer: &Vec<HalfEdgeKey> = &bases[0];
                    outer[0]
                };
                let (ring, _) = plant_hole_ring(&mut body, anchor, at[0], tol)?;
                (ring, transient_disc(face_surface_key(&body, cap_face)))
            }
        };
        let (hes, edges, face) = straight_chain(&mut body, ring, at, surface, tol)?;
        match bottom {
            None => bottom = Some(face),
            Some(cap_face) => {
                body.kfmrh(cap_face, face)?;
            }
        }
        debug_assert_eq!(hes.len(), loops[l].len());
        bases.push(hes);
        rims.push(edges);
    }
    let Some(bottom) = bottom else {
        return Err(ScrewSweepError::EmptyProfile);
    };

    // ---- The struts and the walls. ----
    let mut struts: Vec<Vec<EdgeKey>> = Vec::with_capacity(loops.len());
    let mut faces: Vec<Vec<FaceKey>> = Vec::with_capacity(loops.len());
    let mut tops: Vec<Vec<EdgeKey>> = Vec::with_capacity(loops.len());
    for (l, base) in bases.iter().enumerate() {
        let n = base.len();
        let (mut edges, mut heads) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for (&he, &to) in base.iter().zip(&far[l]) {
            let m = body.mev_line(MevSite::Fan { he1: he, he2: he }, to, tol)?;
            edges.push(m.edge);
            heads.push(m.he_minus);
        }
        let (mut f_l, mut t_l) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for j in 0..n {
            let surface = match &mut walls[l][j].stands {
                Stands::Fit(slot) => {
                    let Some(slot) = slot.take() else {
                        unreachable!("each wall's slot is taken once, by its own face")
                    };
                    FaceSurface::Slot {
                        slot,
                        sense: FaceSense::ALONG,
                    }
                }
                Stands::Round(round) => FaceSurface::New {
                    surface: geom::Surface::Cylinder {
                        frame: screw.frame,
                        radius: round.radius,
                    },
                    sense: if round.ccw {
                        FaceSense::ALONG
                    } else {
                        FaceSense::AGAINST
                    },
                },
            };
            let next = (j + 1) % n;
            let m = body.mef(
                MefSite::Chords {
                    he1: heads[j],
                    he2: heads[next],
                },
                EdgeCurveSpec::line_between(far[l][j], far[l][next]),
                surface,
                tol,
            )?;
            heads[j] = m.he_plus;
            f_l.push(m.face);
            t_l.push(m.edge);
        }
        struts.push(edges);
        faces.push(f_l);
        tops.push(t_l);
    }
    body.set_face_surface(seed.face, cap(CapEnd::End, rise))?;

    // ---- Every edge where it rests. ----
    let mut seams: Vec<Vec<ScrewSeam>> = Vec::with_capacity(loops.len());
    for (l, lp) in walls.iter().enumerate() {
        let n = lp.len();
        let mut drawn = Vec::with_capacity(n);
        for (j, wall) in lp.iter().enumerate() {
            let key = face_surface_key(&body, faces[l][j]);
            let zero = T::zero();
            let right = wall.net.knot_values_u().domain().1;
            let top = wall.net.knot_values_v().domain().1;
            for (end, edge, v) in [(false, rims[l][j], zero), (true, tops[l][j], top)] {
                if let Some(round) = wall.round() {
                    let (cap, height, from) = if end {
                        (seed.face, rise, far[l][j])
                    } else {
                        (bottom, zero, near[l][j])
                    };
                    let faces = geom_brep::SurfacePair::new(face_surface_key(&body, cap), key);
                    let arc = rim_arc(screw, round, (height, from), faces);
                    body.set_edge_curve(edge, arc, tol)?;
                    continue;
                }
                let row = geom_brep::boundary_iso_v(&wall.net, end)
                    .map_err(|source| ScrewSweepError::SeamStructure { source })?;
                let image = Pcurve::iso_row(v, (zero, right), (zero, right));
                let description = EdgeDescriptionSpec::chart_image(key, image);
                body.set_edge_curve(edge, along(row, right, description), tol)?;
            }
            let prev = (j + n - 1) % n;
            let before = &lp[prev].net;
            let strut = struts[l][j];
            let column = |net: &NurbsSurface<T>, end: bool| -> Result<NurbsCurve3<T>, _> {
                geom_brep::boundary_iso_u(net, end)
                    .map_err(|source| ScrewSweepError::SeamStructure { source })
            };
            // Beside a cylinder the strut is the other wall's column.
            let beside = match (wall.round(), lp[prev].round()) {
                (None, None) => None,
                (None, Some(_)) => Some((key, wall.net.knot_values_u().domain().0, false)),
                (Some(_), _) => Some((
                    face_surface_key(&body, faces[l][prev]),
                    before.knot_values_u().domain().1,
                    true,
                )),
            };
            if let Some((fit, across, end)) = beside {
                let net = if end { before } else { &wall.net };
                let image = Pcurve::iso_column(across, (zero, top), (zero, top));
                let description = EdgeDescriptionSpec::chart_image(fit, image);
                body.set_edge_curve(strut, along(column(net, end)?, top, description), tol)?;
                let cuts = half_turns(pitch, rise, top);
                drawn.push(ScrewSeam::ByHalfTurns(cut_at(
                    &mut body, strut, &cuts, tol,
                )?));
                continue;
            }
            drawn.push(ScrewSeam::Whole(strut));
            let own = column(&wall.net, false)?;
            let shared = clear_across([&wall.net, before], geom_brep::ChartAxis::V).map(|()| {
                let kb = face_surface_key(&body, faces[l][prev]);
                strut_row(key, (kb, before), top)
            });
            let alone = EdgeDescriptionSpec::chart_image(
                key,
                Pcurve::iso_column(zero, (zero, top), (zero, top)),
            );
            state_junction(shared, alone, |description| {
                body.set_edge_curve(strut, along(own.clone(), top, description), tol)
                    .map(drop)
            })?;
        }
        seams.push(drawn);
    }
    body.close_already_checked();
    let keys = by_segment(loops, &faces, &seams);
    Ok(ScrewSwept {
        body: T::leaf(topo::Built::of(built), tol)
            .map_err(|findings| ScrewSweepError::NotFinished { findings })?,
        solid: seed.solid,
        shell: seed.shell,
        top: seed.face,
        bottom,
        walls: keys.0,
        seams: keys.1,
        joints: keys.2,
    })
}

/// **A rim of a wall that is a cylinder**, in the cap at `height` and that
/// wall (`faces`): the arc that starts at `from`.
fn rim_arc<T: Decide>(
    screw: &Screw<T>,
    round: &Round<T>,
    (height, from): (T, Point3<T>),
    faces: geom_brep::SurfacePair,
) -> EdgeCurveSpec<T> {
    let centre = screw.frame.at_local((T::zero(), T::zero(), height));
    let foot = screw.frame.with_origin(centre);
    let (frame, stop) = if round.ccw {
        (foot, round.turn)
    } else {
        (foot.reversed(), T::zero() - round.turn)
    };
    let circle = geom::Circle::new(frame.turned_onto(from - centre), round.radius.size());
    let carrier = geom_brep::StatedCurve::new(Curve3::Circle(circle));
    let witness = carrier.eval(stop * T::from_f64(0.5));
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: faces,
            selector: geom_brep::CurveSelector::Witness(witness),
        },
        carrier,
        param_start: T::zero(),
        param_end: stop,
    }
}

/// **Where a strut beside a cylinder is cut**, in the chart's `v`, which
/// reaches `top` at the height `rise`: at [`ScrewSeam::FIRST_CUT`] and every
/// half turn on, but not within a quarter of a turn of the far end. Each is one
/// number, whatever `rise` and `pitch` are known to: where the cut stands is a
/// choice, and the vertex is put on the edge there.
///
/// Nowhere where a turn is no part of the strut's length that can be counted:
/// the strut is then one piece.
fn half_turns<T: Decide>(pitch: T, rise: T, top: T) -> Vec<T> {
    let mid = |x: T| {
        let ends = x.structure_ends()?;
        Some(geom_core::mid_param(ends.lo(), ends.hi()))
    };
    let (Some(pitch), Some(rise), Some(top)) = (mid(pitch), mid(rise), mid(top)) else {
        return Vec::new();
    };
    let each = 0.5 * pitch / rise;
    if !(each.is_finite() && each > 0.0) {
        return Vec::new();
    }
    let cuts = (0..).map(|k| (f64::from(k) + 2.0 * ScrewSeam::FIRST_CUT) * each);
    // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place:
    // where on its edge a cut stands, chosen at f64
    cuts.take_while(|at| at + 0.5 * each <= 1.0)
        .map(|at| T::from_f64(at * top))
        .collect()
}

/// `edge` cut at the parameters `cuts`, in order: its pieces.
fn cut_at<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    cuts: &[T],
    tol: Tol,
) -> Result<Vec<EdgeKey>, EulerOpError> {
    let mut pieces = vec![edge];
    let mut rest = edge;
    for &at in cuts {
        rest = body.split_edge(rest, at, tol)?.new_edge;
        pieces.push(rest);
    }
    Ok(pieces)
}

/// An edge along a wall's boundary row, on the row's own parameter.
fn along<T: Real>(
    row: NurbsCurve3<T>,
    end: T,
    description: EdgeDescriptionSpec<T>,
) -> EdgeCurveSpec<T> {
    EdgeCurveSpec {
        description,
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(row))),
        param_start: T::zero(),
        param_end: end,
    }
}

/// A closed chain of straight edges through `at`, grown in `ring` from its
/// one vertex and closed by a face on `surface`: its half-edges and edges
/// in order, and the face.
fn straight_chain<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    ring: topo::LoopKey,
    at: &[Point3<T>],
    surface: FaceSurface<T>,
    tol: Tol,
) -> Result<(Vec<HalfEdgeKey>, Vec<EdgeKey>, FaceKey), EulerOpError> {
    let n = at.len();
    let first = body.mev_line(MevSite::Lone { r#loop: ring }, at[1], tol)?;
    let (mut hes, mut edges) = (vec![first.he_plus], vec![first.edge]);
    let mut prev = first.he_minus;
    for &p in &at[2..] {
        let m = body.mev_line(
            MevSite::Fan {
                he1: prev,
                he2: prev,
            },
            p,
            tol,
        )?;
        hes.push(m.he_plus);
        edges.push(m.edge);
        prev = m.he_minus;
    }
    let close = body.mef(
        MefSite::Chords {
            he1: prev,
            he2: hes[0],
        },
        EdgeCurveSpec::line_between(at[n - 1], at[0]),
        surface,
        tol,
    )?;
    hes.push(close.he_plus);
    edges.push(close.edge);
    Ok((hes, edges, close.face))
}

/// The keys as [`ScrewSwept`] lists them.
type Keys = (
    Vec<Vec<Vec<FaceKey>>>,
    Vec<Vec<ScrewSeam>>,
    Vec<Vec<Option<EdgeKey>>>,
);

/// The walls and struts regrouped under the section's own segments and
/// corners, whichever way its loops were walked.
fn by_segment<T: Real>(
    loops: &[Vec<Piece<T>>],
    faces: &[Vec<FaceKey>],
    struts: &[Vec<ScrewSeam>],
) -> Keys {
    let mut keys: Keys = (Vec::new(), Vec::new(), Vec::new());
    for ((pieces, faces), struts) in loops.iter().zip(faces).zip(struts) {
        let segments = 1 + pieces.iter().map(|p| p.at.segment).max().unwrap_or(0);
        let mut order: Vec<(usize, usize, FaceKey)> = pieces
            .iter()
            .zip(faces)
            .map(|(p, &f)| (p.at.segment, p.part, f))
            .collect();
        order.sort_by_key(|&(segment, part, _)| (segment, part));
        let mut of = vec![Vec::new(); segments];
        for (segment, _, face) in order {
            of[segment].push(face);
        }
        let mut seams: Vec<(usize, ScrewSeam)> = Vec::new();
        let mut joints = vec![None; segments];
        for (p, strut) in pieces.iter().zip(struts) {
            match p.corner {
                Some(corner) => seams.push((corner, strut.clone())),
                // Between two halves of an arc, and so of no cylinder.
                None => joints[p.at.segment] = strut.edges().first().copied(),
            }
        }
        seams.sort_by_key(|&(corner, _)| corner);
        keys.0.push(of);
        keys.1.push(seams.into_iter().map(|(_, e)| e).collect());
        keys.2.push(joints);
    }
    keys
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Vec2;
    use profile::{SketchPlane, Via, start};

    /// **A segment's heights hold it**, and are not far wider: an arc's,
    /// which stands above both its ends, and a line's.
    #[test]
    fn a_segments_heights_hold_it() {
        let tol = Tol::witness();
        let at = |x: f64, y: f64| Point2::new(x, y);
        let chain = start(at(1.0, 0.0))
            .line_to(at(1.3, 0.2), tol)
            .unwrap()
            .arc_to(
                Via {
                    q: at(1.5, 1.4),
                    p: at(1.7, 0.2),
                },
                tol,
            )
            .unwrap()
            .line_to(at(1.0, 1.0), tol)
            .unwrap()
            .end(tol)
            .unwrap()
            .chain;
        let band = Band::linear(tol).unwrap();
        let plane = SketchPlane::<f64>::zx();
        let flat = Flat::of_outline(&chain, plane, band).unwrap();
        let axis = RevolveAxis {
            origin: at(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        let frame = AxisFrame::build(plane, &axis, band).unwrap();
        let heights: Vec<(f64, f64)> = flat.loops[0]
            .iter()
            .map(|s| Flat::heights(s, &frame).unwrap())
            .collect();
        assert_eq!(heights[0], (0.0, 0.2));
        assert!(heights[1].1 >= 1.4 && heights[1].1 < 1.5, "{heights:?}");
        assert!(heights[1].0 <= 0.2 && heights[1].0 > -0.2, "{heights:?}");
        assert_eq!(heights[2], (0.2, 1.0));
    }

    /// **The copies asked are those whose heights come near**, up the axis
    /// and down it.
    #[test]
    fn the_copies_reached_are_those_whose_heights_meet() {
        let up = |x, y, asked| reached(x, y, (1.0, 1.0), asked).unwrap();
        let of = |r: core::ops::RangeInclusive<usize>| (*r.start(), *r.end());
        assert_eq!(of(up((0.0, 2.5), (0.0, 0.5), 0.0)), (1, 3));
        assert_eq!(of(up((4.2, 4.6), (0.1, 0.4), 0.0)), (3, 5));
        // Below the first copy, by more and by less than what is asked.
        assert!(up((0.0, 0.2), (0.3, 0.5), 0.0).is_empty());
        assert!(up((0.0, 0.2), (0.1, 0.5), 0.95).contains(&1));
        let down = reached((-2.5, 0.0), (-0.5, 0.0), (-1.0, -1.0), 0.0).unwrap();
        assert_eq!(of(down), (1, 3));
        assert!(reached((0.0, f64::INFINITY), (0.0, 1.0), (1.0, 1.0), 0.0).is_none());
        assert!(reached((0.0, 1.0), (0.0, 1.0), (-0.1, 0.1), 0.0).is_none());
    }

    const LOW: f64 = 2.458_734_123e-3;

    /// The side at `r` from `h` to `k` along its axis, and the axis, turned by
    /// `angle` in the sketch and then set down at `far`, with the second end
    /// `off` further from the axis.
    fn turned<T: Decide>(
        angle: T,
        (r, h, k): (f64, f64, f64),
        off: f64,
        far: f64,
    ) -> ((Point2<T>, Point2<T>), geom_core::Vec2<T>) {
        let (sin, cos) = angle.sin_cos();
        let at = |x: f64, y: f64| {
            let (x, y, far) = (T::from_f64(x), T::from_f64(y), T::from_f64(far));
            Point2::new(cos * x - sin * y + far, sin * x + cos * y + far)
        };
        let axis = geom_core::Vec2::new(T::zero() - sin, cos);
        ((at(r, h), at(r + off, k)), axis)
    }

    /// **However a sketch is turned, a side along its axis is one**, at both
    /// scalars, by what rounding leaves, and one that is written to lean is
    /// not, though far under any tolerance.
    #[test]
    fn a_side_runs_along_its_axis_at_every_angle() {
        let eps = 1.0e-9;
        let crest = (3.0e-3, 0.1e-3, 0.225e-3);
        let sides = [crest, (LOW, 0.5375e-3, 0.7875e-3), (4.5e-3, -0.01, 0.01)];
        for k in -500..=500 {
            let angle = 0.006_283 * f64::from(k);
            for side in sides {
                for far in [0.0, 1.0, -37.0] {
                    let (ends, axis) = turned(angle, side, 0.0, far);
                    assert!(runs_along(ends, axis, eps), "{angle}, {side:?}, {far}");
                    let (ends, axis) = turned(Interval::from_f64(angle), side, 0.0, far);
                    assert!(
                        runs_along(ends, axis, eps),
                        "{angle}, {side:?}, {far}: an interval"
                    );
                }
                let (ends, axis) = turned(angle, side, 1.0e-14, 0.0);
                assert!(!runs_along(ends, axis, eps), "{angle}, {side:?}: leans");
            }
        }
        // The axis alone, spun by a half turn in radians.
        let (ends, _) = turned(0.0, crest, 0.0, 0.0);
        let (_, axis) = turned(core::f64::consts::PI, crest, 0.0, 0.0);
        assert!(runs_along(ends, axis, eps));
    }

    /// **An angle made in intervals turns a side as far as one that is written**:
    /// known to a point, made by a product, as out of degrees, or by a sum. So a
    /// side is a cylinder in both lanes.
    ///
    /// *Red where* as little is allowed for an interval's width as eight times
    /// the rounding.
    #[test]
    fn a_side_runs_along_its_axis_where_its_angle_is_known_to_an_interval() {
        let eps = 1.0e-9;
        let of = Interval::from_f64;
        let degree = of(core::f64::consts::PI / 180.0);
        let all = |angle: f64| {
            [
                of(angle),
                of(angle.to_degrees()) * degree,
                of(0.3 * angle) + of(0.7 * angle),
            ]
        };
        let (r, from, to) = (
            0.111_160_838_674_007_f64,
            0.100_197_623_927_083_28,
            0.100_314_772_533_332_67,
        );
        let widest = (-2.447_000_726_673_077_8, (r, from, to));
        // A fixed walk over the angles, and over sides of every shape.
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = |lo: f64, hi: f64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[allow(clippy::cast_precision_loss)]
            let at = (state >> 11) as f64 / (1_u64 << 53) as f64;
            lo + at * (hi - lo)
        };
        let walk = (0..20_000).map(|_| {
            let size = 10.0_f64.powf(next(-4.0, -1.0));
            let long = size * 10.0_f64.powf(next(-3.0, 1.0));
            let low = next(-1.0, 1.0) * size;
            (next(-3.2, 3.2), (size, low, low + long))
        });
        for (angle, side) in core::iter::once(widest).chain(walk) {
            let (ends, axis) = turned(angle, side, 0.0, 0.0);
            assert!(runs_along(ends, axis, eps), "{angle}, {side:?}");
            for (made, angle) in all(angle).into_iter().enumerate() {
                let (ends, axis) = turned(angle, side, 0.0, 0.0);
                assert!(
                    runs_along(ends, axis, eps),
                    "{angle:?}, {side:?}, made by {made}"
                );
            }
        }
    }

    /// A side that a parameter moves over a box is none, though the box holds
    /// where it runs along; nor is one so far off that the rounding there is
    /// not small beside the tolerance.
    #[test]
    fn a_side_known_too_widely_runs_along_nothing() {
        let eps = 1.0e-9;
        let crest = (3.0e-3, 0.1e-3, 0.225e-3);
        let (ends, _) = turned(Interval::zero(), crest, 0.0, 0.0);
        let (_, axis) = turned(Interval::from_bounds(-1.0e-9, 1.0e-9), crest, 0.0, 0.0);
        assert!(!runs_along(ends, axis, eps));
        let (ends, axis) = turned(0.0, crest, 0.0, 1.0e5);
        assert!(!runs_along(ends, axis, eps));
        for (far, runs) in [(1.0, true), (100.0, false)] {
            let (ends, axis) = turned(0.0, crest, 0.0, far);
            assert_eq!(runs_along(ends, axis, 1.37e-12), runs, "{far}");
        }
    }

    /// **What is said of [`ScrewSeam::FIRST_CUT`]**: no whole, half or quarter
    /// turn comes within the band of a cut at 1e-6, at any ISO pitch, and the
    /// share of other heights that does is as stated there.
    #[test]
    fn the_cuts_keep_off_the_heights_that_are_written() {
        const PITCHES: [f64; 12] = [
            0.25, 0.35, 0.45, 0.5, 0.7, 0.8, 1.0, 1.25, 1.5, 1.75, 2.0, 3.0,
        ];
        // The band's reach at 1e-6 and a twentieth, in millimetres.
        let near = |turns: f64, pitch: f64, cut: f64| {
            let off = (turns - cut).rem_euclid(0.5);
            off.min(0.5 - off) * pitch < 0.0105
        };
        // Whole turns of a height in steps of `step`, and the distinct `k/n`.
        let steps = |step: f64, pitch: f64| -> Vec<f64> {
            let many = (60.0 / step) as u32;
            (1..=many).map(|i| f64::from(i) * step / pitch).collect()
        };
        let mut parts: Vec<f64> = (1..=24_u32)
            .flat_map(|n| (0..n).map(move |k| f64::from(k) / f64::from(n)))
            .collect();
        parts.sort_by(f64::total_cmp);
        parts.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        let shares = |cut: f64| {
            let mean = |heights: &dyn Fn(f64) -> Vec<f64>| {
                let share = |&pitch: &f64| {
                    let heights = heights(pitch);
                    let hit: usize = (heights.iter())
                        .map(|h| {
                            usize::from(near(*h, pitch, cut)) + usize::from(near(-h, pitch, cut))
                        })
                        .sum();
                    50.0 * hit as f64 / heights.len() as f64
                };
                PITCHES.iter().map(share).sum::<f64>() / 12.0
            };
            [
                mean(&|p| steps(0.1, p)),
                mean(&|p| steps(0.05, p)),
                mean(&|_| parts.clone()),
            ]
        };
        let quarters = |cut: f64| {
            let at = |&p: &f64| (0..4).any(|k| near(0.25 * f64::from(k), p, cut));
            PITCHES.iter().filter(|p| at(p)).count()
        };
        for (cut, said, met) in [
            (ScrewSeam::FIRST_CUT, [3.2, 3.9, 8.1], 0),
            (0.249, [2.9, 2.6, 5.2], 12),
        ] {
            for (found, said) in shares(cut).into_iter().zip(said) {
                assert!((found - said).abs() < 0.06, "{cut}: {found} for {said}");
            }
            assert_eq!(quarters(cut), met, "{cut}");
        }
    }
}
