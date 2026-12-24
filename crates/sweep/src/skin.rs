//! §10.3 skinned (lofted) and §10.4 swept NURBS surfaces — the
//! DEFINITIONAL geometry behind the `Loft` and `Sweep` feature nodes
//! (M5 PR 10; C11, The NURBS Book ch. 10).
//!
//! # Q8, stated where the geometry is made
//!
//! **The produced NURBS *is* the definition.** The recipe (the
//! sections, the path, the degrees) is PROVENANCE: it says how the
//! surface was chosen, not what it approximates. There is no residual
//! obligation to some "true" swept locus, no approximating-surface
//! machinery, and no tolerance attached to the construction itself.
//! Only DERIVED items — intersections with these walls, pcurves of
//! non-iso edges — carry certificates, because only they make a claim
//! about something other than themselves.
//!
//! That is why §10.4's general sweep is honestly implemented as
//! *instantiate and skin*: placing rigid copies of the profile along
//! the path and skinning them does not approximate a swept surface,
//! it DEFINES one. The Book presents the same construction; we simply
//! decline to pretend the result is anything but itself.
//!
//! # Placement in this crate (M5 PR 10, numbered deviation 1)
//!
//! Not "constructions live here" — `geom` builds NURBS payloads too
//! (`geom::curves::fit`, which this module calls). The binding reason
//! is the layering: skinning reads a `profile::ValidatedProfile`
//! through a `SketchPlane` and a `geom_brep::SketchSegment`, so it
//! depends on two layers ABOVE `geom` and cannot live below them. Of
//! the crates that sit above both, `sweep` is the one whose subject
//! this is — §10.3/§10.4 are sweep operations by name. The import list
//! below is the check: nothing in it may be pushed down.
//!
//! The produced payload is `geom::NurbsSurface`, so nothing about the
//! surface type moved.
//!
//! # Structure selection is f64 (C6/D9)
//!
//! Degrees, knot multiplicities, the degree raise, the merged knots and
//! the parameters' order are chosen in `f64`, deterministically, on the
//! value channel of the data ([`SpanLocate::point_value`]): same
//! sections in, same structure out. An arc's sub-arc count and its turn
//! and endpoint branches are decided over the brackets they read, for
//! every member ([`SegmentError::ArcSweepUndecided`]).
//! A positivity the structure asks of a value (a chord that is not
//! empty, a parameter step that ascends) holds for every value it
//! stands for ([`SpanLocate::structure_positive`]), so at an enclosure
//! scalar a value wider than a point passes where its whole bracket
//! does. Where the answer selects a branch rather than refusing (a
//! control row that abstains from the parameterization), a value whose
//! members would not all take one branch refuses
//! ([`SkinError::RowMotionUndecided`]).
//!
//! # The values are computed in the sections' scalar
//!
//! Every value is formed in the scalar the sections are held in, under
//! those decisions: an arc's weight `cos(Δ/2)` and its poles
//! ([`segment_curve`]), the compatible nets through the knot algebra
//! ([`make_compatible`]), a loft's chord-length parameters
//! ([`skin_parameters`]), the averaged knots and the banded collocation
//! solve ([`skin_on`], `geom::curves::fit::interpolate_columns_in`). So
//! a section whose arc sweep is a function of a document's variables
//! gives a wall whose weights, knots and poles are functions of them
//! too, and at an enclosure scalar a section over a box gives walls
//! that enclose the box's family. The sines and cosines are `Real`'s,
//! the pure-Rust `libm` D9 prescribes. A path sweep's path is `f64`
//! data, a constant of the model: its stations' parameters
//! (`v = i/(n − 1)`) and their rolls are selected in `f64`, and its
//! points, tangents and station frames are minted in the sections'
//! scalar from the path read there (`PathCarry`).
//!
//! A carrier's weights and knots are points at every scalar for now, so
//! at an enclosure scalar an arc whose weight `cos(Δ/2)` is wider than a
//! point refuses at the carrier's door
//! (`SplineError::CarrierWeightNotAPoint`, until C6's S4/S5), as does an
//! interior averaged knot wider than a point (`CarrierKnotNotAPoint`:
//! the fit encloses over it, C6 S5c, and the wall's carrier refuses it
//! until S5z). An arc's sweep structure
//! (non-zero, its sub-arc count, a turn) is certified for every value
//! it stands for ([`SegmentError::ArcSweepUndecided`]). The knot algebra
//! that makes sections compatible runs homogeneous at an enclosure
//! scalar ([`make_compatible`], C6 S4), and its result enters through
//! the same door. No topology decision is made here. A path sweep's
//! decisions read their margins against the band through `k_stats`,
//! under `PathCarryRead::Tangent`, `PathCarryRead::Chord` and `PathCarryRead::Turn`
//! for the carry, and `PathCarryRead::StationRoll` and `PathCarryRead::StationStill`
//! for each station minted ([`sweep_places`]); the raw `f64`
//! comparisons below are structure selection under C6.

use core::num::NonZeroUsize;
use std::sync::Arc;

use geom::NurbsCurve3;
use geom::NurbsSurface;
use geom::curves::fit::{
    FitError, interpolate_columns_in, interpolate_columns_over, uniform_averaged_knots,
};
use geom_brep::SketchSegment;
use geom_core::Tol;
use geom_core::spline::{Built, KnotAlgebraError, Knots, SpanLocate, SplineError};
use geom_core::{
    Arc2, Band, BandError, Decide, Indeterminate, KERNEL_DEFECT_ENDING, KERNEL_LIMIT_RECOURSE,
    Lever, MOVE_RECOURSE, MarginDiag, Point2, Point3, RANGE_ENDING, Real, RigidMotion, Share, Sign,
    TurnError, Turns, UnitVec3, UnitVec3Error, Vec3, ordinal,
};
use profile::{
    CanonicalStructure, ConstructedLoop, ConstructedProfile, Profile, ProfileError, ProfileLoop,
    Segment, SketchPlane, ValidatedProfile,
};

/// η, the slack above a quarter turn one sub-arc may take (C6's
/// sub-arc rule): the count's breakpoints sit at `k·(π/2)(1 + η)`, off
/// the multiples of π/2 where documents' sweeps sit, so an arc whose
/// true sweep is `k·π/2` counts `k` for every value it stands for.
/// `1/16` is exact, keeps `k·π/2` at count `k` for every `k ≤ 4` (a
/// full turn: it needs `4/(1 + η) > 3`), and keeps a sub-arc's
/// tangent-intersection point well conditioned.
const SUB_ARC_ETA: f64 = 1.0 / 16.0;

/// The ceiling on one rational-quadratic arc span, `(π/2)(1 + η)`: every
/// sub-arc of a converted profile arc is at most this wide, so the
/// tangent-intersection control point stays finite and well
/// conditioned (`cos(Δ/2) ≥ cos((π/4)(1 + η))`).
const MAX_SUB_ARC: f64 = core::f64::consts::FRAC_PI_2 * (1.0 + SUB_ARC_ETA);

/// Which of an arc's sweep decisions [`SegmentError::ArcSweepUndecided`]
/// names: each is structure read off the sweep, certified for every
/// value it stands for (C6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArcSweepDecision {
    /// That the sweep is not zero.
    NonZero,
    /// How many sub-arcs it takes: one sub-arc reaches `(π/2)(1 + η)`.
    SubArcCount,
    /// That an arc between two points stops short of a full turn.
    TurnBetweenPoints,
    /// That an arc back to its own start is one full turn, nearer one
    /// than none or two.
    TurnToItself,
    /// Whether the arc ends where it starts (its endpoints' distance
    /// is zero) or between two points: the branch the two turn checks
    /// above select between.
    Endpoints,
}

impl core::fmt::Display for ArcSweepDecision {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NonZero => "whether its sweep is zero",
            Self::SubArcCount => "how many sub-arcs its sweep takes",
            Self::TurnBetweenPoints => "whether its sweep stops short of a full turn",
            Self::TurnToItself => "whether its sweep is one full turn",
            Self::Endpoints => "whether it ends where it starts",
        })
    }
}

/// Which of a path sweep's decisions [`SkinError::PathUndecided`]
/// names ([`sweep_places`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathDecision {
    /// Whether the path's tangent at the station vanishes.
    Tangent,
    /// Whether the station coincides with the one before it.
    Chord,
    /// Whether the path folds back across the chord between the station
    /// and the one before it.
    FoldBack,
    /// Whether the station's roll reference stands off its tangent.
    Roll,
}

impl core::fmt::Display for PathDecision {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Tangent => "whether the path's tangent vanishes at station",
            Self::Chord => "whether the path's stations coincide at station",
            Self::FoldBack => "whether the path folds back across its chord into station",
            Self::Roll => "whether the path's roll stands off its tangent at station",
        })
    }
}

/// **Why one segment does not convert to a curve** ([`segment_curve`]):
/// a refusal about the segment alone, which names no place it sits —
/// the door that knows where the segment is wraps it
/// ([`ProfileRefusal::Segment`]).
#[derive(Clone, Debug, PartialEq)]
pub enum SegmentError {
    /// The segment is degenerate (`what` says how): a zero-length
    /// chord, a zero or non-finite sweep, an arc whose start is no
    /// finite, positive distance from its centre, an arc between two
    /// points sweeping a full turn or more, or an arc back to its own
    /// start that is not one full turn. A section's validation decides
    /// its segments' degeneracy under the band before a loft or sweep
    /// converts them (`profile::validate`'s `profile::Gate::VertexSeparation`,
    /// `profile::Gate::SegmentStraightness` and `profile::Gate::ArcDiameterClearance`), and this
    /// arm names the same recourse those doors do.
    Degenerate {
        /// What was degenerate.
        what: &'static str,
    },
    /// The arc's structure is not decided over the values it stands
    /// for (C6): the bracket a decision reads (`which` names it; the
    /// sweep's, or for [`ArcSweepDecision::Endpoints`] the endpoints'
    /// distance) straddles that decision's breakpoint. The margin is
    /// the bracket's distance to the breakpoint, as read; inputs narrow
    /// enough that it clears zero lift the refusal. A bracket may be
    /// wide from rounding alone: a constant sweep of exactly a full turn
    /// between two points reads `T::tau()`'s own enclosure, which no
    /// narrower input clears.
    ArcSweepUndecided {
        /// The decision.
        which: ArcSweepDecision,
        /// The sweep's distance to the breakpoint, as read.
        margin: MarginDiag,
    },
    /// The curve's spline refused validated construction
    /// (`CarrierWeightNotAPoint` for a weight wider than a point, C6's
    /// interim until S4/S5).
    Structure(Built<SplineError>),
}

impl core::fmt::Display for SegmentError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Degenerate { what } => {
                write!(f, "a segment is degenerate ({what}). {MOVE_RECOURSE}")
            }
            Self::ArcSweepUndecided { which, margin } => write!(
                f,
                "an arc leaves {which} undecided over the values it stands for, reading \
                 {margin} from the breakpoint. Recourse: narrow the range of the arc's endpoints \
                 or bulge until that reading clears the breakpoint; if the width is rounding \
                 alone (a constant sweep of exactly a full turn), {SEGMENT_SCALAR_LEVER}"
            ),
            Self::Structure(e) => spline_refused(f, "a segment's", e, SEGMENT_SCALAR_LEVER),
        }
    }
}

impl core::error::Error for SegmentError {}

/// **Why one profile does not skin**, read off that profile alone: it
/// names no place, and the door that knows where the profile is says
/// where ([`Locus`]): a loft's section ([`SkinError::Section`]), a path
/// sweep's one profile ([`SkinError::Profile`]). Each arm renders a
/// whole sentence of its own; the wrapper puts its locus in front as a
/// prepositional phrase ([`Locus`]'s Display), never as a subject the
/// arm's words must continue, so an arm reads right under either
/// wrapper whatever it opens on.
#[derive(Clone, Debug, PartialEq)]
pub enum ProfileRefusal {
    /// The profile failed the profile crate's validation door — the
    /// same gate every extruded/revolved profile passes (one profile
    /// vocabulary for all four body ops, so a profile that would not
    /// extrude does not skin either). Open chains are not a case this
    /// door can meet: [`ProfileLoop`] closes by construction, so the
    /// former open/closed-mixed refusal has nothing left to refuse and
    /// the mixed skin is unrepresentable.
    Invalid(ProfileError),
    /// A profile with no loops: the empty region, which sweeps nothing.
    Empty,
    /// One of the profile's segments does not convert to a curve.
    Segment(SegmentError),
}

impl core::fmt::Display for ProfileRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Invalid(e) => write!(f, "{e}"),
            Self::Empty => f.write_str(crate::EMPTY_PROFILE),
            Self::Segment(e) => write!(f, "{e}"),
        }
    }
}

/// **Where a [`ProfileRefusal`] happened**, as the skin's two doors know
/// it, rendered as the phrase its wrapper opens on.
enum Locus {
    /// A loft's section, by index.
    Section(usize),
    /// A path sweep's one profile.
    Swept,
}

impl core::fmt::Display for Locus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Section(i) => write!(f, "in loft section {}", ordinal(*i)),
            Self::Swept => f.write_str("in the path sweep"),
        }
    }
}

impl core::error::Error for ProfileRefusal {}

/// Typed refusal of the §10.3/§10.4 constructions (closed enum, D4 ¶3).
///
/// A refusal about one profile's own data is a [`ProfileRefusal`], and
/// the door that knows which profile it is names it: a loft's section
/// ([`SkinError::Section`], from [`loft_geometry`] and the loft body),
/// a path sweep's one profile ([`SkinError::Profile`], from
/// [`sweep_geometry`] and the sweep body). The flat arms are refusals
/// across sections — counts, shapes, the parameterization, the fit and
/// the knot algebra — and the path's. The path sweep decides its
/// station tangents, chords and fold-backs under the band
/// ([`sweep_places`]), so [`SkinError::PathTangentVanishes`],
/// [`SkinError::PathStationsCoincide`] and [`SkinError::PathFoldsBack`]
/// have their in-band twin, [`SkinError::PathUndecided`].
#[derive(Clone, Debug, PartialEq)]
pub enum SkinError {
    /// Fewer sections than a skin needs (≥ 2 always; ≥ `degree + 1`
    /// for the requested v-degree).
    TooFewSections {
        /// Sections supplied.
        have: usize,
        /// Sections required.
        need: usize,
    },
    /// The loft's sections do not describe the same thing: their loop
    /// counts, or one loop's vertex counts, differ. A skin matches
    /// vertex `j` of every section to vertex `j` of every other; there
    /// is no honest way to guess a correspondence that was not given.
    SectionShapeMismatch {
        /// The section that disagrees with the first.
        section: usize,
        /// What differs.
        mismatch: SectionMismatch,
    },
    /// A loft was given placements that are not one per section.
    PlacementCount {
        /// The sections given.
        sections: usize,
        /// The placements given.
        placements: usize,
    },
    /// Section curves handed to the skin do not share one knot vector
    /// and one control-point count, so they did not come out of
    /// [`make_compatible`].
    NotCompatible {
        /// The section that disagrees with the first.
        section: usize,
        /// The first section's control-point count.
        expected: usize,
        /// This section's.
        found: usize,
    },
    /// Loft section `section` does not skin, for a reason read off it
    /// alone.
    Section {
        /// The section.
        section: usize,
        /// Why.
        source: ProfileRefusal,
    },
    /// The path sweep's one profile does not skin, for a reason read
    /// off it alone.
    Profile(ProfileRefusal),
    /// A section curve does not live on the unit parameter domain the
    /// compatibility pass requires (`[0, 1]`, clamped).
    DomainNotUnit {
        /// The offending section.
        section: usize,
        /// Its domain.
        domain: (f64, f64),
    },
    /// The chord-length v-parameterization takes no `f64` step from
    /// section `section − 1` to section `section`: the control rows it
    /// is measured on do not move between them, or move by less than
    /// `f64` resolves against their whole travel. A structure question
    /// about the parameters, decided exactly (C6), and NOT a verdict
    /// that the sections coincide — whether two sections are apart is
    /// a banded question this module has no band for, and the loft's
    /// stacking door asks it before skinning
    /// (`LoftError::DegenerateStacking`, `LoftError::SectionsTouch`).
    NoParameterStep {
        /// The second section of the stepless pair.
        section: usize,
    },
    /// The requested v-degree is 0, or ≥ the section count.
    BadDegree {
        /// The requested degree.
        degree: usize,
        /// The sections available.
        sections: usize,
    },
    /// The path's tangent at a station has no direction: its length
    /// is not finite and decided positive ([`sweep_places`]).
    PathTangentVanishes {
        /// The station where the tangent vanished.
        station: usize,
    },
    /// The path's station coincides with the one before it: the chord
    /// between them is decided zero, so no reflection carries the
    /// frame across it ([`sweep_places`]).
    PathStationsCoincide {
        /// The later station of the pair.
        station: usize,
    },
    /// The path folds back across the chord between a station and the
    /// one before it: the later tangent is decided to be the earlier
    /// one mirrored in the plane normal to their chord, so it leaves
    /// along the chord and arrives back against it, and the step's
    /// second reflection has no plane ([`sweep_places`]). A smooth
    /// half turn spread over the step (a semicircle) is not this case;
    /// a hairpin is.
    PathFoldsBack {
        /// The later station of the pair.
        station: usize,
    },
    /// A station's roll reference, selected by the carry at `f64`, lies
    /// along the station's tangent read at the lane scalar: the
    /// residual that rolls the station's frame is decided zero, so the
    /// station has no frame ([`sweep_places`]).
    PathRollAlongTangent {
        /// The station whose frame has no roll.
        station: usize,
    },
    /// One of the path sweep's decisions at a station could not be
    /// taken under the band ([`sweep_places`]).
    PathUndecided {
        /// The station where the decision escalated.
        station: usize,
        /// Which decision.
        which: PathDecision,
        /// The decision's own diagnostic.
        source: Indeterminate,
    },
    /// A station's placement is not a finite number: the start frame
    /// carried along the path overflowed.
    StationNotFinite {
        /// The station whose placement overflowed.
        station: usize,
    },
    /// The tolerance gave no band for the path sweep's decisions.
    Band(BandError),
    /// Whether control row `row` moves between the sections is not
    /// the same for every value they stand for: its chord-length total
    /// is wider than a point and reaches zero. A row that never moves
    /// abstains from the parameterization, so the members would not
    /// share one, and the skin refuses rather than stand for those
    /// whose row moves.
    RowMotionUndecided {
        /// The control row, counted down the rows the
        /// parameterization reads.
        row: usize,
    },
    /// The parameterization a caller gave [`skin_on`] is not one per
    /// section, clamped `0 → 1` and strictly ascending.
    ParametersInvalid {
        /// The parameters given.
        params: usize,
        /// The sections they are for.
        sections: usize,
    },
    /// The v-direction interpolation over the kernel's parameters
    /// refused.
    Fit(Built<FitError>),
    /// A knot-algebra operation the skin asked of its sections (degree
    /// elevation, refinement) refused.
    KnotAlgebra(Built<KnotAlgebraError>),
    /// The spline structure the skin built refused validated
    /// construction — notably a non-positive interpolated weight, which
    /// would break the convex-hull invariant every C9 bound stands on.
    Structure(Built<SplineError>),
}

/// **What differs between two sections of a loft** that a pairing by
/// order cannot join ([`SkinError::SectionShapeMismatch`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionMismatch {
    /// How many loops each has.
    Loops {
        /// The first section's.
        first: usize,
        /// The disagreeing section's.
        this: usize,
    },
    /// How many vertices one loop has in two of the sections, the pair
    /// [`Self::among`] sets against each other.
    Vertices {
        /// Which loop, in canonical order (the outer first, the holes as
        /// written).
        loop_index: usize,
        /// The earlier section's loop.
        first: LoopOutline,
        /// The later section's loop.
        this: LoopOutline,
    },
}

/// **A loop as a loft pairs it, and as its author can change it.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopOutline {
    /// Which section it is of, the loft's first `0`.
    pub section: usize,
    /// How many vertices the loop holds.
    pub vertices: usize,
    /// How the loop is written.
    pub form: LoopForm,
    /// The number a sentence tells the loop from its section's others
    /// by, or `None` where there is no other.
    pub number: Option<usize>,
}

/// **How a loop is written**, which decides what can give it more
/// vertices. The kernel holds vertices and segments alone, so only a
/// caller that holds the written loop says more than [`Self::Unsaid`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopForm {
    /// The kernel's own reading: vertices, however they were written.
    Unsaid,
    /// A `circle`: its vertices are its lowering's, not its author's.
    Circle,
    /// A `circle_split`: as many arcs as it is given, from its phase.
    SplitCircle,
    /// A `rectangle`: one step, which takes no point and starts at one
    /// corner.
    Rectangle,
    /// A path, one step after another.
    Path,
}

impl LoopOutline {
    /// Whether it takes any count of vertices by being split: a circle,
    /// a split circle, and the one-vertex loop, which is a full turn.
    fn splits(self) -> bool {
        matches!(self.form, LoopForm::Circle | LoopForm::SplitCircle) || self.vertices == 1
    }
}

/// `n` and its noun, `1 loop`, `4 vertices`.
fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl SectionMismatch {
    /// **The pair to say of one loop across all of a loft's sections**,
    /// `outlines` in section order; `None` where the counts agree.
    ///
    /// Every section is asked to come to ONE count, so that following
    /// each refusal in turn ends: the largest among the loops that
    /// cannot be split, which can only gain vertices, or the largest of
    /// all where every loop splits. The pair is the first section off
    /// that count and the first of those that set it.
    #[must_use]
    pub fn among(loop_index: usize, outlines: &[LoopOutline]) -> Option<Self> {
        let sets = |o: &&LoopOutline| !o.splits() || outlines.iter().all(|o| o.splits());
        let count = outlines.iter().filter(sets).map(|o| o.vertices).max()?;
        let off = *outlines.iter().find(|o| o.vertices != count)?;
        let on = *outlines.iter().filter(sets).find(|o| o.vertices == count)?;
        let (first, this) = if off.section < on.section {
            (off, on)
        } else {
            (on, off)
        };
        Some(Self::Vertices {
            loop_index,
            first,
            this,
        })
    }

    /// **The refusal's one sentence**, each section named by the caller:
    /// `name` writes the name of the section at a position, and
    /// `section` is the error's own, which a loop count disagrees at. The
    /// kernel's own `Display` numbers them and a document names their
    /// profiles, so both say one thing.
    ///
    /// The recourse is the change the loop's form admits
    /// ([`LoopForm`]), and it always aims the changed loop's start:
    /// equal counts from starts that face apart build a twisted body.
    ///
    /// # Errors
    ///
    /// The writer's.
    pub fn write_naming<W: core::fmt::Write>(
        &self,
        section: usize,
        out: &mut W,
        name: impl Fn(&mut W, usize) -> core::fmt::Result,
    ) -> core::fmt::Result {
        match *self {
            Self::Loops { first: a, this: b } => {
                out.write_str("a loft joins its sections loop by loop, but ")?;
                name(out, 0)?;
                write!(out, " has {} and ", counted(a, "loop", "loops"))?;
                name(out, section)?;
                write!(
                    out,
                    " has {b}. Recourse: give both the same number of loops"
                )
            }
            Self::Vertices {
                first: a, this: b, ..
            } => {
                let loop_of = |out: &mut W, is_first: bool| {
                    let outline = if is_first { a } else { b };
                    if let Some(number) = outline.number {
                        write!(out, "loop {number} of ")?;
                    }
                    name(out, outline.section)
                };
                out.write_str(
                    "a loft joins its sections vertex by vertex, in order from where each \
                     outline starts, but ",
                )?;
                loop_of(out, true)?;
                let holds = |n| counted(n, "vertex", "vertices");
                match (a.form, b.form) {
                    (LoopForm::Circle, _) => {
                        write!(
                            out,
                            " is a circle, with no vertices of its own to join the {} of ",
                            holds(b.vertices)
                        )?;
                        loop_of(out, false)?;
                        out.write_str(" to")?;
                    }
                    (_, LoopForm::Circle) => {
                        write!(out, " has {} and ", holds(a.vertices))?;
                        loop_of(out, false)?;
                        write!(
                            out,
                            " is a circle, with no vertices of its own to join {} to",
                            if a.vertices == 1 { "it" } else { "them" }
                        )?;
                    }
                    _ => {
                        write!(out, " has {} and ", holds(a.vertices))?;
                        loop_of(out, false)?;
                        write!(out, " has {}", b.vertices)?;
                    }
                }
                out.write_str(". Recourse: ")?;
                if a.form == LoopForm::Unsaid || b.form == LoopForm::Unsaid {
                    return out.write_str(
                        "give both as many vertices (a circle by `circle_split`), and start \
                         both at vertices that should join",
                    );
                }
                // The loop to change: one that splits, whatever its
                // count, else the one short of vertices.
                let first_changes = if a.splits() == b.splits() {
                    a.vertices < b.vertices
                } else {
                    a.splits()
                };
                let (from, to) = if first_changes { (a, b) } else { (b, a) };
                let short = to.vertices.saturating_sub(from.vertices);
                match from.form {
                    LoopForm::SplitCircle => {
                        out.write_str("split ")?;
                        loop_of(out, first_changes)?;
                        write!(out, " into {} arcs, turned to start", to.vertices)?;
                    }
                    _ if from.splits() => {
                        out.write_str("write ")?;
                        loop_of(out, first_changes)?;
                        write!(
                            out,
                            " as a split circle of {} arcs, turned to start",
                            to.vertices
                        )?;
                    }
                    form => {
                        if form == LoopForm::Rectangle {
                            out.write_str("draw ")?;
                            loop_of(out, first_changes)?;
                            write!(
                                out,
                                " as a path with {short} more {}",
                                if short == 1 { "point" } else { "points" }
                            )?;
                        } else {
                            write!(out, "add {} to ", counted(short, "point", "points"))?;
                            loop_of(out, first_changes)?;
                        }
                        write!(
                            out,
                            " where the extra {} of ",
                            if short == 1 { "vertex" } else { "vertices" }
                        )?;
                        loop_of(out, !first_changes)?;
                        out.write_str(if form == LoopForm::Rectangle {
                            " should join, starting"
                        } else {
                            " should join, and start it"
                        })?;
                    }
                }
                out.write_str(" where it should join the start of ")?;
                loop_of(out, !first_changes)
            }
        }
    }
}

/// The lever a loft or path sweep refused over a value that is no point
/// holds: the scalar it is evaluated in.
const POINT_SCALAR_LEVER: &str = "evaluate the loft or sweep at a point scalar";

/// The same lever in a segment's own words, which name no door: a
/// segment converts alone ([`segment_curve`]) as well as inside a loft or
/// path sweep, and its refusal names no loft.
const SEGMENT_SCALAR_LEVER: &str = "evaluate at a point scalar";

/// Whether a spline's refusal is over a value that is no point, or
/// undecided over the values it stands for: the scalar the loft or path
/// sweep is evaluated in decides it, whether the spline is one segment's
/// curve ([`SegmentError::Structure`]) or what the skin built
/// ([`SkinError::Structure`]).
const fn scalar_limit(e: &SplineError) -> bool {
    matches!(
        e,
        SplineError::CarrierKnotNotAPoint { .. }
            | SplineError::CarrierWeightNotAPoint { .. }
            | SplineError::KnotRunsUndecided { .. }
            | SplineError::WeightSignUndecided { .. }
    )
}

/// **A spline's refusal of validated construction**, `whose` spline it
/// is: `lever`, the scalar lever in the refuser's own words, where
/// [`scalar_limit`] holds, the kernel's limit otherwise. The one sentence
/// a segment's curve and the skin's built spline refuse in.
fn spline_refused(
    f: &mut core::fmt::Formatter<'_>,
    whose: &str,
    e: &Built<SplineError>,
    lever: &str,
) -> core::fmt::Result {
    if scalar_limit(e.refusal()) {
        write!(f, "{whose} spline refused: {e}. Recourse: {lever}")
    } else {
        write!(f, "{whose} spline refused: {e}. {KERNEL_LIMIT_RECOURSE}")
    }
}

/// The ending of a knot edit the skin asked of its sections, decided on
/// the payload: the scalar for a value the scalar leaves undecided, the
/// last resort for a weight the format's range lost, and the defect
/// ending for an edit no valid section reaches.
fn knot_edit_ending(e: &KnotAlgebraError) -> String {
    match e {
        KnotAlgebraError::Structure(s) if scalar_limit(s) => {
            format!("Recourse: {POINT_SCALAR_LEVER}")
        }
        KnotAlgebraError::ParameterUndecided { .. }
        | KnotAlgebraError::UnboundedAtEnclosure { .. } => {
            format!("Recourse: {POINT_SCALAR_LEVER}")
        }
        KnotAlgebraError::WeightCollapse { .. } => KERNEL_LIMIT_RECOURSE.to_owned(),
        _ => KERNEL_DEFECT_ENDING.to_owned(),
    }
}

/// The recourse a path sweep's vanishing tangent ends with.
const PATH_RECOURSE: &str = "smooth the path there";

/// The recourse a path sweep's fold-back between two stations ends
/// with: closer stations cure a smooth fold, and only smoothing cures a
/// kink that doubles back on itself.
const FOLD_BACK_RECOURSE: &str = "smooth the path's kink there, or add stations";

/// The recourse a path sweep's coincident stations end with.
const COINCIDENT_STATIONS_RECOURSE: &str = "change the station count so consecutive stations \
                                            are apart, or smooth the path there";

/// The recourse a path sweep's undecided decision ends with.
const PATH_UNDECIDED_RECOURSE: &str = "add stations, or smooth the path there";

impl core::fmt::Display for SkinError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooFewSections { have, need } => write!(
                f,
                "{have} sections were given and at least {need} are needed. Recourse: supply \
                 more sections"
            ),
            Self::SectionShapeMismatch { section, mismatch } => {
                mismatch.write_naming(*section, f, |f, at| write!(f, "section {}", ordinal(at)))
            }
            Self::PlacementCount {
                sections,
                placements,
            } => write!(
                f,
                "the loft was given {} and {}, and each section stands on one of its own. \
                 Recourse: give one placement per section",
                counted(*sections, "section", "sections"),
                counted(*placements, "placement", "placements"),
            ),
            Self::NotCompatible {
                section,
                expected,
                found,
            } => write!(
                f,
                "the curves of sections {} and {} are not on the same knots and control points \
                 ({expected} and {found} points), which a skin reads across them. Recourse: \
                 make the section curves compatible first",
                ordinal(0),
                ordinal(*section),
            ),
            Self::Section { section, source } => {
                write!(f, "{}, {source}", Locus::Section(*section))
            }
            Self::Profile(source) => write!(f, "{}, {source}", Locus::Swept),
            Self::DomainNotUnit { section, domain } => write!(
                f,
                "section {} lives on [{}, {}], not the unit domain the sections are \
                 matched on",
                ordinal(*section),
                domain.0,
                domain.1
            ),
            Self::NoParameterStep { section } => write!(
                f,
                "the skin's chord-length parameterization takes no step from section {} to \
                 section {section}: the curves it is measured on do not move between them by \
                 anything f64 resolves against their whole travel. Recourse: move section \
                 {section} away from section {}",
                ordinal(section.saturating_sub(1)),
                ordinal(section.saturating_sub(1)),
                section = ordinal(*section),
            ),
            Self::BadDegree { degree, sections } => write!(
                f,
                "degree {degree} is not usable for {sections} sections (it must be at least 1 \
                 and below the section count)"
            ),
            Self::PathTangentVanishes { station } => write!(
                f,
                "the path's tangent vanishes at station {station}, so no rigid frame carries \
                 the profile through it. Recourse: {PATH_RECOURSE}"
            ),
            Self::PathStationsCoincide { station } => write!(
                f,
                "the path's stations {} and {station} coincide, so no chord carries the frame \
                 between them. Recourse: {COINCIDENT_STATIONS_RECOURSE}",
                station.saturating_sub(1),
            ),
            Self::PathFoldsBack { station } => write!(
                f,
                "the path folds back across its chord between stations {} and {station}, so \
                 no rotation-minimizing step carries the frame across it. Recourse: \
                 {FOLD_BACK_RECOURSE}",
                station.saturating_sub(1),
            ),
            Self::PathRollAlongTangent { station } => write!(
                f,
                "the path's roll at station {station} lies along its tangent, so the station \
                 has no frame. {KERNEL_DEFECT_ENDING}"
            ),
            Self::PathUndecided {
                station,
                which,
                source,
            } => source
                .undecided(
                    format_args!("{which} {station}"),
                    source.lever_ending(PATH_UNDECIDED_RECOURSE),
                )
                .fmt(f),
            Self::StationNotFinite { station } => write!(
                f,
                "the profile's placement at station {station} is not a finite number. \
                 {RANGE_ENDING}"
            ),
            Self::Band(e) => write!(f, "{e}"),
            Self::RowMotionUndecided { row } => write!(
                f,
                "whether control row {row} moves between the sections is not decided over the \
                 values they stand for, so the skin's parameterization is not one for them \
                 all. Recourse: narrow the range, or {POINT_SCALAR_LEVER}"
            ),
            Self::ParametersInvalid { params, sections } if params == sections => write!(
                f,
                "the skin's {params} parameters do not ascend strictly from exactly 0 to exactly \
                 1, and it needs that of them. Recourse: supply that, or skin through the door \
                 that parameterizes the sections itself"
            ),
            Self::ParametersInvalid { params, sections } => write!(
                f,
                "the skin was given {params} parameters for {sections} sections, and it needs \
                 one strictly-ascending parameter per section running exactly 0 to 1. \
                 Recourse: supply that, or skin through the door that parameterizes the \
                 sections itself"
            ),
            // The fit ran over the kernel's own parameters and rows: an
            // approximation the kernel chose, or a knot edit no valid
            // section reaches.
            Self::Fit(e) => match e.refusal() {
                FitError::KnotAlgebra(_) => write!(
                    f,
                    "the skin's interpolation refused: {e}. {KERNEL_DEFECT_ENDING}"
                ),
                _ => write!(
                    f,
                    "the skin's interpolation refused: {e}. {KERNEL_LIMIT_RECOURSE}"
                ),
            },
            Self::KnotAlgebra(e) => write!(
                f,
                "a knot edit of the sections refused: {e}. {}",
                knot_edit_ending(e.refusal())
            ),
            Self::Structure(e) => spline_refused(f, "the skin's", e, POINT_SCALAR_LEVER),
        }
    }
}

impl core::error::Error for SkinError {}

// ---------------------------------------------------------------------
// Analytic → NURBS: the section curves
// ---------------------------------------------------------------------

/// How many rational-quadratic sub-arcs an arc of sweep `|θ| = x`
/// takes: `⌈x / MAX_SUB_ARC⌉`, at least one. [`segment_curve`] decides
/// it over `|θ|`'s bracket, and the loft's sub-arc walls read it back
/// for a sweep that decision already admitted.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(crate) fn sub_arc_count(x: f64) -> usize {
    ((x / MAX_SUB_ARC).ceil() as usize).max(1)
}

/// **A spline's C⁰ joints in one direction**: for each interior run of
/// multiplicity equal to the degree ([`Knots::crease_values`]), its
/// value on the value channel and the control index the spline
/// interpolates there (a run of multiplicity `p` starting at knot index
/// `i` passes through control `i − 1`). The skin's sub-arc joints, read
/// once for the loft's cut ([`crate::loft`]'s `sub_arc_walls`), the
/// stacking door's joint classes and the skin's pinned joints.
///
/// `None` where an interior run's multiplicity exceeds the degree (a
/// discontinuity no skin of continuous sections has) or a crease value
/// is no finite point.
pub(crate) fn crease_columns<T: SpanLocate>(knots: &Knots<T>) -> Option<Vec<(f64, usize)>> {
    let structure = knots.structure();
    let (p, mults) = (knots.degree(), structure.multiplicities());
    let values = knots.breakpoint_values()?;
    structure
        .crease_runs()
        .map(|r| (mults[r] == p).then(|| (values[r], mults[..r].iter().sum::<usize>() - 1)))
        .collect()
}

/// One profile segment as a NURBS curve in WORLD space, exactly.
///
/// - **Line** → degree 1, two control points, unit weights: the start
///   and the stride's far end ([`geom_brep::SketchLine::eval`] at 1), gated on the
///   stride's length, with the segment's own affine parameter. A
///   profile's own walls take the side's two vertices instead
///   ([`side_curve`]): the stride's far end is a box at `Interval`
///   wherever its director is a chord's quotient, and a wall's net is
///   points where the profile's vertices are.
/// - **Arc** → the standard rational-quadratic circular representation
///   (Book §7.5 / A7.1), split into `⌈|θ| / ((π/2)(1+η))⌉` equal
///   sub-arcs, η = 1/16 (`MAX_SUB_ARC`), so every tangent-intersection
///   control point stays finite and the interior weights `cos(Δ/2)`
///   stay ≥ `cos((π/4)(1+η))`. Exact in ℝ: the
///   locus IS the carrier circle, not a fit of it. The circle is the
///   one [`SketchSegment::eval`] describes — `a` turned about the
///   centre through the sweep — so the control points are `a − centre`
///   rotated about the centre, and the stored radius is not read: the
///   curve and the evaluation certification meters cannot describe two
///   different circles.
///
/// The curve is the segment's in its sketch coordinates: the 2-D
/// control points at `z = 0`, which no placement has touched. A door
/// that sets the curve in space maps its control points through the
/// placement ([`placed_curves`]): an affine map, under which a NURBS is
/// exactly a NURBS with the same weights and knots, so a segment
/// refuses alike wherever it is placed, by construction.
///
/// # Errors
///
/// [`SegmentError::Degenerate`] for a line whose length is not
/// decided positive, a zero
/// or non-finite sweep, an arc whose start is not a finite, positive
/// distance from its centre, an arc between two points sweeping a full
/// turn or more, or an arc back to its own start that is not one full
/// turn (D1's full turn, one segment at one vertex, is the one that
/// converts); [`SegmentError::ArcSweepUndecided`] for an arc whose sweep
/// or endpoints leave one of those decisions, or its sub-arc count,
/// undecided over the values they stand for;
/// [`SegmentError::Structure`] if validated construction refuses
/// (`CarrierWeightNotAPoint` for a weight wider than a point, C6's
/// interim until S4/S5).
// `!(x > 0)` and `!(a < b)` are deliberate NaN-catching (the
// geom-core::spline::algebra note): a poisoned coordinate must take
// the refusal arm, not slip through a negated comparison.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn segment_curve<T: SpanLocate>(seg: SketchSegment<T>) -> Result<NurbsCurve3<T>, SegmentError> {
    let degenerate = |what: &'static str| SegmentError::Degenerate { what };
    let built = |e| SegmentError::Structure(Built::new(e));
    let sketch = |p: Point2<T>| Point3::new(p.x, p.y, T::zero());
    let (two, three) = (
        NonZeroUsize::MIN.saturating_add(1),
        NonZeroUsize::MIN.saturating_add(2),
    );
    match seg {
        SketchSegment::Line(line) => line_net(line.start(), line.eval(T::one()), line.length()),
        SketchSegment::Arc { a, b, arc } => {
            let Arc2 {
                centre,
                sweep: theta,
                ..
            } = arc;
            // The arc's structure is decided for every value it stands
            // for (C6), over |θ|'s bracket: that it is not zero, how many
            // sub-arcs it takes, and that it is short of a turn (an arc
            // between two points) or one turn (an arc back to its start);
            // and over the endpoints' distance, which of those two it is.
            // A bracket that straddles a breakpoint refuses typed, with
            // the margin a narrower box lifts.
            let undecided = |which, lo: f64, hi: f64| SegmentError::ArcSweepUndecided {
                which,
                margin: MarginDiag::enclosure(lo, hi),
            };
            let Some((lo, hi)) = theta.abs().structure_ends().map(geom_core::Ends::pair) else {
                return Err(degenerate("zero or non-finite sweep"));
            };
            // A sweep with no finite member, or none but zero, is
            // degenerate for every member; one some of whose members are
            // finite and others not straddles every count's breakpoint
            // and refuses below as the count undecided.
            if !lo.is_finite() || hi == 0.0 {
                return Err(degenerate("zero or non-finite sweep"));
            }
            if lo == 0.0 {
                return Err(undecided(ArcSweepDecision::NonZero, lo, hi));
            }
            let count = sub_arc_count;
            let m = count(lo);
            if count(hi) != m {
                #[allow(clippy::cast_precision_loss)]
                let at = m as f64 * MAX_SUB_ARC;
                return Err(undecided(ArcSweepDecision::SubArcCount, lo - at, hi - at));
            }
            let delta = theta / T::integer(m);
            let half = T::from_f64(0.5);
            // The weight `cos(Δ/2)` is held in `T`; where it is no point
            // (at an enclosure scalar, by rounding alone), the carrier's
            // door refuses it (`CarrierWeightNotAPoint`) until C6's S4/S5.
            let (_, half_w) = (delta * half).sin_cos();
            // An arc that ends where it starts lands there after whole
            // turns, and converts only as ONE (D1's full turn): its
            // sweep is nearer one turn than none or two. An arc between
            // two points stops short of a turn. Both read the true 2π's
            // bracket.
            let Some((tau_lo, tau_hi)) = T::tau().structure_ends().map(geom_core::Ends::pair)
            else {
                unreachable!("τ is a number at every scalar")
            };
            let chord = a.distance(b);
            let between = chord.structure_positive();
            #[expect(
                clippy::disallowed_methods,
                reason = "domain: a distance, read for a refusal's margin"
            )]
            if !between
                && let Some((chord_lo, chord_hi)) = chord.unasked_ends()
                && chord_hi > 0.0
            {
                return Err(undecided(ArcSweepDecision::Endpoints, chord_lo, chord_hi));
            }
            if between {
                if lo >= tau_hi {
                    return Err(degenerate("a full turn or more between two points"));
                }
                if hi >= tau_lo {
                    return Err(undecided(
                        ArcSweepDecision::TurnBetweenPoints,
                        lo - tau_lo,
                        hi - tau_lo,
                    ));
                }
            } else {
                let (half_lo, half_hi) = (0.5 * tau_lo, 0.5 * tau_hi);
                let (three_lo, three_hi) = (1.5 * tau_lo, 1.5 * tau_hi);
                if hi <= half_lo || lo >= three_hi {
                    return Err(degenerate(
                        "an arc from a point back to itself that is not one full turn",
                    ));
                }
                if lo <= half_hi {
                    return Err(undecided(
                        ArcSweepDecision::TurnToItself,
                        lo - half_hi,
                        hi - half_hi,
                    ));
                }
                if hi >= three_lo {
                    return Err(undecided(
                        ArcSweepDecision::TurnToItself,
                        lo - three_lo,
                        hi - three_lo,
                    ));
                }
            }
            let spoke = a - centre;
            let rim = spoke.norm();
            if !rim.structure_positive() || !rim.is_bounded() {
                return Err(degenerate(
                    "arc start is not a finite, positive distance from its centre",
                ));
            }
            // The on-arc control points are the evaluation's own points
            // ([`Arc2::point_from`], `a` itself at the start); the
            // tangent-intersection points are the spoke `a − centre`
            // turned to mid-span about the centre and pushed out by
            // 1/cos(Δ/2).
            let tangent_point = |ang: T| {
                let (s, c) = ang.sin_cos();
                let (x, y) = (spoke.x / half_w, spoke.y / half_w);
                sketch(Point2::new(
                    centre.x + (x * c - y * s),
                    centre.y + (x * s + y * c),
                ))
            };
            let mut control = vec![sketch(a)];
            let mut weights = vec![T::one()];
            for k in 0..m {
                // The joint's control point is the arc's point at the
                // exact part `(k + 1)/m` of the sweep, the angle the
                // tangent points beside it are built from.
                let base = delta * T::integer(k);
                let next = geom_brep::sub_arc_joint_part::<T>(k + 1, m);
                control.push(tangent_point(base + delta * half));
                weights.push(half_w);
                control.push(sketch(arc.point_from(a, next)));
                weights.push(T::one());
            }
            let mut runs = vec![(T::zero(), three)];
            // The sub-arc's breakpoints `k/m` are structure: the share
            // the knot vector holds, knot merging enters for the same
            // breakpoint, and the mesher's chord schedule reads to land
            // on the joint.
            for k in 1..m {
                runs.push((T::share(geom_brep::sub_arc_joint(k, m)), two));
            }
            runs.push((T::one(), three));
            NurbsCurve3::new(Knots::new(runs, 2).map_err(built)?, control, weights).map_err(built)
        }
    }
}

// ---------------------------------------------------------------------
// §5.3 + §5.5: compatibility
// ---------------------------------------------------------------------

/// Makes section curves COMPATIBLE (Book §10.3's precondition): one
/// common degree (§5.5 degree elevation) on one common knot vector
/// (§5.3 knot merging — refine each section by whatever the union
/// needs).
///
/// Both operations are **exact in ℝ**: they change the representation,
/// never the locus. Afterwards every section has the same degree, the
/// same knots, and therefore the same control-point count — which is
/// what makes a tensor-product skin possible at all.
/// In floating point, elevation agrees with the authored section to
/// about `1e-12` of its largest control coordinate up to degree 10 and
/// a few `1e-11` at degree 12, and surfaces no bound
/// (`geom_core::spline::algebra::elevate_plan`).
///
/// They are the knot algebra, at every scalar: projective at an
/// evaluation scalar, homogeneous at an enclosure scalar (C6 S4: the
/// net as `(w·P, w)`, no weight quotient formed). At an enclosure
/// scalar the result enters through the carrier's door, so a rational
/// section, whose refined weights are enclosures from rounding alone,
/// refuses there ([`SplineError::CarrierWeightNotAPoint`], C6's interim
/// until S5), while a polynomial one keeps its unit weights exactly and
/// is admitted.
///
/// # Errors
///
/// [`SkinError::TooFewSections`], [`SkinError::DomainNotUnit`] for a
/// section off the unit domain, and the propagated knot-algebra /
/// structure refusals.
pub fn make_compatible<T: SpanLocate>(
    sections: &[NurbsCurve3<T>],
) -> Result<Vec<NurbsCurve3<T>>, SkinError> {
    if sections.len() < 2 {
        return Err(SkinError::TooFewSections {
            have: sections.len(),
            need: 2,
        });
    }
    for (i, c) in sections.iter().enumerate() {
        let domain = c.domain();
        if domain.0 != 0.0 || domain.1 != 1.0 {
            return Err(SkinError::DomainNotUnit { section: i, domain });
        }
    }
    // §5.5: one common degree.
    let degree = sections.iter().map(NurbsCurve3::degree).max().unwrap_or(0);
    let elevated: Vec<NurbsCurve3<T>> = sections
        .iter()
        .map(|c| {
            let raise = degree - c.degree();
            if raise == 0 {
                Ok(c.clone())
            } else {
                c.elevate_degree(raise)
                    .map_err(|e| SkinError::KnotAlgebra(Built::new(e)))
            }
        })
        .collect::<Result<_, _>>()?;
    // §5.3: one common knot vector — the union, at one degree and on
    // one domain by the two checks above.
    NurbsCurve3::refine_to_union(&elevated).map_err(|e| SkinError::KnotAlgebra(Built::new(e)))
}

/// A refusal of a spline the skin built.
fn built(e: SplineError) -> SkinError {
    SkinError::Structure(Built::new(e))
}

// ---------------------------------------------------------------------
// §10.3: the skinned surface
// ---------------------------------------------------------------------

/// The v-direction parameters Book Eq. 10.8 chooses for a set of
/// COMPATIBLE sections: chord lengths accumulated down each control
/// row, then **averaged across the rows** — one parameterization for
/// the whole surface, which is what keeps the u-columns' solves
/// consistent. A row that does not move abstains, read by an exact
/// compare: a row that moves only by rounding counts as moving, and its
/// shares are that rounding's ratios. This door decides nothing under a
/// band; the loft body decides its corners pinned under one first, and
/// refuses a pinned one before its skin.
///
/// # Errors
///
/// [`SkinError::TooFewSections`], [`SkinError::NotCompatible`]
/// for sections that did not come out of [`make_compatible`], and
/// [`SkinError::NoParameterStep`] where the parameters do not strictly
/// ascend.
pub fn skin_parameters<T: SpanLocate>(sections: &[NurbsCurve3<T>]) -> Result<Vec<T>, SkinError> {
    let k = sections.len();
    if k < 2 {
        return Err(SkinError::TooFewSections { have: k, need: 2 });
    }
    let n = sections[0].control().len();
    // Every section must present the same control row count — the
    // caller's `make_compatible` obligation, checked rather than
    // assumed (an out-of-range index would be a panic, and this
    // entry is public).
    for (i, c) in sections.iter().enumerate().skip(1) {
        if c.control().len() != n {
            return Err(SkinError::NotCompatible {
                section: i,
                expected: n,
                found: c.control().len(),
            });
        }
    }
    chord_length_parameters(k, (0..n).map(|i| control_row(sections, i)))
}

/// Control row `i` of compatible `sections`: the `i`-th control point
/// of each section, in section order.
fn control_row<T: SpanLocate>(sections: &[NurbsCurve3<T>], i: usize) -> Vec<Point3<T>> {
    sections.iter().map(|c| c.control()[i]).collect()
}

/// Book Eq. 10.8 over `rows`, each one control row of `k` points: the
/// chord lengths accumulated down the row, normalised to `[0, 1]`,
/// averaged across the rows. Each section's per-row shares are SORTED
/// before they are summed, so the answer is a function of the multiset
/// of rows, bit for bit — the order the rows arrive in cannot move it.
///
/// # Errors
///
/// [`SkinError::NoParameterStep`] when every row is pinned or the
/// parameters do not strictly ascend.
fn chord_length_parameters<T: SpanLocate>(
    k: usize,
    rows: impl IntoIterator<Item = Vec<Point3<T>>>,
) -> Result<Vec<T>, SkinError> {
    let mut shares: Vec<Vec<T>> = vec![Vec::new(); k];
    let mut counted = 0usize;
    for (index, row) in rows.into_iter().enumerate() {
        let chords: Vec<T> = row.windows(2).map(|w| w[0].distance(w[1])).collect();
        // Summed from `+0`: every chord is a length, `+0` or above, so
        // this is `f64`'s `Sum` (which starts at `-0`) bit for bit.
        let total = chords.iter().fold(T::zero(), |acc, c| acc + *c);
        // A row that never moves carries no parameterization
        // information and abstains from the average: a row of one
        // stored point (a corner the loft's door decided pinned, and
        // wrote as one point), or one whose chords sum to zero. Read
        // here, that is an exact compare, unbanded: a row that moves only
        // by rounding counts as moving. A row that moves for some values
        // its bracket stands for and not others would abstain for some
        // members only, so it refuses.
        if geom_brep::chart_singularity::one_stored_row(&row) {
            continue;
        }
        if !total.structure_positive() {
            if total.point_value().is_none() && !total.is_poison() {
                return Err(SkinError::RowMotionUndecided { row: index });
            }
            continue;
        }
        counted += 1;
        let mut acc = T::zero();
        for (j, chord) in chords.iter().enumerate() {
            acc = acc + *chord;
            shares[j + 1].push(acc / total);
        }
    }
    if counted == 0 {
        return Err(SkinError::NoParameterStep { section: 1 });
    }
    let denom = T::integer(counted);
    // Each section's mean is taken as `min + Σ (sᵢ − min) / m` over its
    // shares sorted on the value channel: a function of the multiset,
    // and EXACT when the rows agree (evenly stacked identical sections
    // give every row the same share, and the mean must not round it to
    // a neighbour). Every `sᵢ − min` is `+0` or above, so the sum from
    // `+0` is `f64`'s `Sum` bit for bit.
    let mut params: Vec<T> = shares
        .iter_mut()
        .map(|s| {
            s.sort_by(|a, b| (*a).value_channel().total_cmp(&(*b).value_channel()));
            let lo = s.first().copied().unwrap_or_else(T::zero);
            lo + s.iter().fold(T::zero(), |acc, x| acc + (*x - lo)) / denom
        })
        .collect();
    // The averaged accumulation pins 0 and 1 in exact arithmetic; make
    // the ends EXACT so the averaged-knot construction's clamped
    // `0 → 1` precondition holds bit-for-bit (D9 structure selection).
    params[0] = T::zero();
    params[k - 1] = T::one();
    for j in 1..k {
        if !geom_core::structure_ascends(params[j - 1], params[j]) {
            return Err(SkinError::NoParameterStep { section: j });
        }
    }
    Ok(params)
}

/// **§10.3, the skinned surface.** Interpolates COMPATIBLE section
/// curves v-directionally at `v_degree`, in homogeneous ℝ⁴ — the
/// Book's rational treatment: the weighted control points are the data,
/// one shared collocation solve carries every column, and the
/// projective divide happens once at the end.
///
/// # No synthesized weight channel
///
/// The homogeneous treatment above is the RATIONAL lane, and it is
/// chosen per control ROW: row `i` is the `i`-th control point of every
/// section, which is the net's `u`-index-`i` line and the iso line a
/// seam at that `u` reads. A row whose weight is the same constant `c`
/// in every section is **constant-weight**: it is interpolated in plain
/// Cartesian ℝ³ and every weight of its output row is exactly `c`.
/// `c = 1` is the **integral** case. Every other row takes the
/// homogeneous lane, so an input whose rows are all integral skins to an
/// integral surface.
///
/// The two lanes agree exactly in ℝ: with `w ≡ c` the homogeneous data
/// is `c` times the Cartesian data, and the weight's interpolant is the
/// constant control vector `c` by partition of unity (`Σⱼ Nⱼ(u) = 1` at
/// every parameter, so a right-hand side of `c`s has the vector of `c`s
/// as its exact solution); the `c` cancels in the projective divide.
/// They do NOT agree in `f64`: solving the weight by LU and dividing
/// every coordinate through by the result is a normalization ROUND-TRIP,
/// and it lands off `c` by an ulp for most parameterizations — measured
/// `1.0000000000000002` and `0.9999999999999998` on plain polyline
/// sections at unevenly spaced stations.
///
/// That ulp is a **change of kind**, not a small error. On an integral
/// wall it makes the wall bitwise rational: the seam carrier
/// `geom_brep::boundary_iso_u` reads back rational,
/// `NurbsCurve::speed_lower_bound` returns its documented poison (the
/// derivative of a rational B-spline is not a convex combination of any
/// control net), the `geom_brep::CertifyRead::NurbsSpanMeter` margin is `Invalid`, and the
/// body refuses at assembly. On a rational wall it lands on the wall's
/// corner rows — an arc segment's ends, which carry weight `1.0` in
/// every section and are the rows the wall shares with its neighbours.
/// The seam certificate (`topo::mint_pcurves`) needs the two walls'
/// rows in one spline space, knots and weights compared exactly, and a
/// corner row an ulp off its neighbour's `1.0` is a different space. So
/// constant-weight-in ⇒ constant-weight-out holds row by row, for every
/// row a seam can read.
///
/// The lane never manufactures a constant-weight row's weight channel,
/// rather than solving for it and snapping the answer back to `c` — a
/// silent heal, which would also leave the control points divided by the
/// pre-snap denominator. A row's lane is decided by `==` on the input's
/// own bits — its weights' value channel
/// ([`NurbsCurve3::weights_f64_interim`]): C6 structure selection about
/// what the caller handed in, never a predicate, never a tolerance. The
/// output weights of a constant-weight row are section 0's weight for
/// that row (the constant `1` for an integral row), never a solved value.
///
/// A rational row comes out bitwise as a whole-surface homogeneous solve
/// would give it: the collocation solve factors the matrix once from the
/// parameters alone and substitutes each right-hand-side column
/// independently, so one row's layout cannot move another row's
/// columns. A uniformly spaced loft skins to bit-identical walls
/// (`m7_skin_integral::the_uniform_loft_is_bitwise_unchanged`); the lane
/// split is pinned by
/// `m7_skin_integral::an_arc_walls_rows_each_skin_cartesian_at_their_own_weight`
/// and `m7_skin_integral::each_row_takes_its_own_lane`.
///
/// # The solve is banded
///
/// The collocation system is `k × k` in the SECTION count `k` — not in
/// the control count — with `3` simultaneous right-hand sides per
/// constant-weight row and `4` per rational one (`3·n` to `4·n` in all,
/// `n` = control points per section).
/// `interpolate_columns_in` factors it by the fit's fixed-order banded LU
/// (`geom::Collocation`): `O(k·q²)` for the
/// factorization at v-degree `q`, plus `O(k·q·n)` for the
/// substitutions, in `O(k·q + k·n)` memory.
///
/// The u-direction structure is the sections' shared one, untouched.
/// The result therefore passes through every section exactly (in ℝ) at
/// its own v-parameter — the property the acceptance suite verifies by
/// evaluation, not by assertion.
///
/// # Errors
///
/// [`SkinError::TooFewSections`], [`SkinError::BadDegree`],
/// [`SkinError::NotCompatible`] for sections that did not come
/// out of [`make_compatible`], [`SkinError::NoParameterStep`],
/// [`SkinError::Fit`] for a degenerate collocation system (at an
/// enclosure scalar, also one whose elimination over the sections'
/// enclosures leaves a pivot undecided, though every member's system is
/// regular), and
/// [`SkinError::Structure`] — notably a non-positive interpolated
/// weight, refused at the door because the convex-hull invariant every
/// C9 bound stands on requires `w > 0`.
pub fn skin<T: SpanLocate>(
    sections: &[NurbsCurve3<T>],
    v_degree: usize,
) -> Result<NurbsSurface<T>, SkinError> {
    let k = sections.len();
    if k < 2 {
        return Err(SkinError::TooFewSections { have: k, need: 2 });
    }
    if v_degree == 0 || v_degree >= k {
        return Err(SkinError::BadDegree {
            degree: v_degree,
            sections: k,
        });
    }
    let knots_u = sections[0].knots_f64_interim().clone();
    let n = sections[0].control().len();
    for (i, c) in sections.iter().enumerate().skip(1) {
        if c.control().len() != n || c.knots_f64_interim().knots() != knots_u.knots() {
            return Err(SkinError::NotCompatible {
                section: i,
                expected: n,
                found: c.control().len(),
            });
        }
    }
    let params = skin_parameters(sections)?;
    skin_with(sections, v_degree, &params, None)
}

/// [`skin`] on an EXPLICIT v-parameterization — the entry a multi-wall
/// body needs, so every wall of one loft agrees on where its sections
/// sit (see [`loft_geometry`]).
///
/// # Errors
///
/// Exactly [`skin`]'s, plus [`SkinError::ParametersInvalid`] for a
/// parameterization that is not one per section, clamped `0 → 1` and
/// strictly ascending.
pub fn skin_on<T: SpanLocate>(
    sections: &[NurbsCurve3<T>],
    v_degree: usize,
    params: &[T],
) -> Result<NurbsSurface<T>, SkinError> {
    let k = sections.len();
    if k < 2 {
        return Err(SkinError::TooFewSections { have: k, need: 2 });
    }
    check_parameters(params, k)?;
    skin_with(sections, v_degree, params, None)
}

/// The caller's parameterization of `sections` sections, checked by the
/// fit's one rule ([`geom::curves::fit::check_parameterization`]).
fn check_parameters<T: SpanLocate>(params: &[T], sections: usize) -> Result<(), SkinError> {
    geom::curves::fit::check_parameterization(params, sections).map_err(|_| {
        SkinError::ParametersInvalid {
            params: params.len(),
            sections,
        }
    })
}

/// [`skin_on`] past its check of the caller's parameters: the body
/// [`skin`] and the loft reach with parameters the kernel chose, so a
/// refusal of the fit over them is the kernel's. `stated` is the v
/// knots where the parameters are stated shares ([`stated_knots`]);
/// otherwise the fit averages the parameters in `T`.
fn skin_with<T: SpanLocate>(
    sections: &[NurbsCurve3<T>],
    v_degree: usize,
    params: &[T],
    stated: Option<&Knots<T>>,
) -> Result<NurbsSurface<T>, SkinError> {
    let k = sections.len();
    if k < 2 {
        return Err(SkinError::TooFewSections { have: k, need: 2 });
    }
    if v_degree == 0 || v_degree >= k {
        return Err(SkinError::BadDegree {
            degree: v_degree,
            sections: k,
        });
    }
    let knots_u = sections[0].knot_values().clone();
    let n = sections[0].control().len();
    for (i, c) in sections.iter().enumerate().skip(1) {
        if c.control().len() != n
            || c.knots_f64_interim().knots() != knots_u.structure_f64_interim().knots()
        {
            return Err(SkinError::NotCompatible {
                section: i,
                expected: n,
                found: c.control().len(),
            });
        }
    }
    // Per row: `Some(c)` for a constant-weight row (see the docs).
    let constant: Vec<Option<T>> = (0..n)
        .map(|i| {
            let ws: Vec<f64> = sections
                .iter()
                .map(|s| s.weights_f64_interim()[i])
                .collect();
            geom_core::spline::constant_weight(&ws).map(|c| {
                if c == 1.0 {
                    T::one()
                } else {
                    sections[0].weights()[i]
                }
            })
        })
        .collect();
    let rows: Vec<Vec<T>> = sections
        .iter()
        .map(|c| {
            let mut row = Vec::new();
            for ((p, w), lane) in c.control().iter().zip(c.weights()).zip(&constant) {
                if lane.is_some() {
                    row.extend(p.to_array());
                } else {
                    row.extend([p.x * *w, p.y * *w, p.z * *w, *w]);
                }
            }
            row
        })
        .collect();
    let (knots_v, solved) = match stated {
        Some(knots) => interpolate_columns_over(params, knots.clone(), &rows),
        None => interpolate_columns_in(params, v_degree, &rows),
    }
    .map_err(|e| SkinError::Fit(Built::new(e)))?;
    // Into the surface's u-major layout, `idx = iu · nv + iv`. A lane
    // whose sections all hold one stored point (a pinned corner) is that
    // point in every row, passed through unsolved, so a corner the loft
    // wrote as one point is a collapsed side of the net exactly (DESIGN
    // `[extensibility]`).
    let nv = solved.len();
    let mut control = Vec::with_capacity(n * nv);
    let mut weights = Vec::with_capacity(n * nv);
    let mut at = 0;
    for (i, lane) in constant.iter().enumerate() {
        let first = sections[0].control()[i];
        let one_point = geom_brep::chart_singularity::one_stored_row(
            &sections.iter().map(|c| c.control()[i]).collect::<Vec<_>>(),
        );
        for row in &solved {
            let (point, weight) = if let Some(c) = lane {
                (Point3::new(row[at], row[at + 1], row[at + 2]), *c)
            } else {
                let (x, y, z, w) = (row[at], row[at + 1], row[at + 2], row[at + 3]);
                (Point3::new(x / w, y / w, z / w), w)
            };
            let (point, weight) = if one_point {
                (first, weight)
            } else {
                (point, weight)
            };
            control.push(point);
            weights.push(weight);
        }
        at += if lane.is_some() { 3 } else { 4 };
    }
    // `NurbsSurface::new` is the `w > 0` door (and the count door).
    NurbsSurface::new(knots_u, knots_v, control, weights).map_err(built)
}

// ---------------------------------------------------------------------
// §10.3/§10.4 as FEATURE geometry: the walls of a lofted body
// ---------------------------------------------------------------------

/// The definitional geometry of a loft or a path sweep: one skinned
/// wall per profile segment, plus the v-parameters the sections sit
/// at.
///
/// The **segment structure is the u-direction** (spec §3): wall `[l][j]`
/// spans profile loop `l`'s segment `j` across every section, so a
/// profile corner is a wall–wall seam by construction and every
/// cap–wall and wall–wall edge is an ISO-PARAMETER curve of the wall
/// it bounds — `v = 0` / `v = 1` for the caps, `u = 0` / `u = 1` for
/// the seams. That is the definitional payoff: those edges' pcurves are
/// exact straight lines in UV, no fit anywhere.
#[derive(Clone, Debug)]
pub struct LoftGeometry<T: Real = f64> {
    /// Skinned walls, per loop (outer first, then holes in canonical
    /// order), per segment in canonical order.
    pub walls: Vec<Vec<Arc<NurbsSurface<T>>>>,
    /// The v-parameter each section sits at (`params[0] = 0`,
    /// `params[k - 1] = 1`), shared by every wall — the sections are
    /// planar cross-sections of the whole loft at these values.
    pub section_params: Vec<T>,
    /// The compatible section curves per (loop, segment), kept because
    /// the cap and rim geometry is exactly section 0's and section
    /// `k − 1`'s — no re-derivation, no drift.
    pub sections: Vec<Vec<Vec<NurbsCurve3<T>>>>,
    /// **Each input section's canonical form**, in input order — the
    /// `ValidatedProfile` [`validate_sections`] decided at the door and
    /// the walls were skinned from; a path sweep's one profile's, on
    /// each station's plane. Kept for the same reason
    /// [`Self::sections`] is: the body assembly's end caps ARE section
    /// 0's and section `k − 1`'s profiles, so handing the decided form
    /// over is what makes the caps the walls' own sections rather than
    /// a second validation of the same data agreeing by determinism.
    pub canonical: Vec<ValidatedProfile<T>>,
}

/// One section of a loft or sweep: its loops in the profile
/// vocabulary — outer boundary first, holes after, each a
/// [`ProfileLoop`] (closed by construction; segment `j` runs from
/// vertex `j` to vertex `(j + 1) mod n`, as the loop's segment `j`)
/// — the same vocabulary extrude and revolve speak. Each
/// interior joint has exactly one naming, so a walls-vs-caps
/// disagreement is unrepresentable.
pub type Section<L = ProfileLoop<f64>> = Vec<L>;

/// **A loop a section is made of, at the scalar `T`**, and the
/// provenance its validation reads: a [`ProfileLoop`] is a table, whose
/// arcs [`Profile::validate`] checks against their vertices, and a
/// [`ConstructedLoop`] is the path lattice's own output, whose arcs
/// were verified at their construction (D1) and validate through
/// [`ConstructedProfile::validate`] without being decided again. A
/// section is all one or all the other.
///
/// At a projective scalar a section's structure is decided once, at
/// `f64`, on its loops' value channel ([`SectionLoop::channel`]), and
/// at `T` the section is validated GUIDED by that record
/// ([`SectionLoop::validate_guided`]), so its canonical form is the
/// `f64` one and its values are the loops' own. At an enclosure scalar
/// it is validated at `T` with each decision certified there
/// (`validate_at_t`).
pub trait SectionLoop<T: Decide = f64>: Clone {
    /// The loop at `f64`.
    type Channel: SectionLoop<f64>;

    /// This loop's value channel ([`SpanLocate::point_value`]), each
    /// value's one `f64`; NaN for a value that has none (poison, a wide
    /// enclosure), which validation refuses.
    fn channel(&self) -> Self::Channel;

    /// The loop's vertices, as authored.
    fn vertices(&self) -> &[Point2<T>];

    /// Each segment's kind and carrier, as authored, in order: segment
    /// `k` leaves vertex `k`.
    fn stored_segments(&self) -> impl Iterator<Item = Segment<T>> + '_;

    /// Validates `loops` as one section on `plane`, by their
    /// provenance, keeping the structure record.
    ///
    /// # Errors
    ///
    /// [`ProfileError`], as [`Profile::validate`].
    fn validate_recording(
        plane: SketchPlane<T>,
        loops: Vec<Self>,
        tol: Tol,
    ) -> Result<(ValidatedProfile<T>, CanonicalStructure), ProfileError>;

    /// Validates `loops` as one section on `plane`, by their
    /// provenance, consuming `structure`'s decisions
    /// ([`ConstructedProfile::validate_guided`]).
    ///
    /// # Errors
    ///
    /// [`ProfileError`], as [`ConstructedProfile::validate_guided`].
    fn validate_guided(
        plane: SketchPlane<T>,
        loops: Vec<Self>,
        tol: Tol,
        structure: &CanonicalStructure,
    ) -> Result<ValidatedProfile<T>, ProfileError>;
}

impl<T: Decide> SectionLoop<T> for ProfileLoop<T> {
    type Channel = ProfileLoop<f64>;

    fn channel(&self) -> ProfileLoop<f64> {
        geom_core::scalar_map::Reads::point_values(self)
    }

    fn vertices(&self) -> &[Point2<T>] {
        ProfileLoop::vertices(self)
    }

    fn stored_segments(&self) -> impl Iterator<Item = Segment<T>> + '_ {
        self.segments().iter().copied()
    }

    fn validate_recording(
        plane: SketchPlane<T>,
        loops: Vec<Self>,
        tol: Tol,
    ) -> Result<(ValidatedProfile<T>, CanonicalStructure), ProfileError> {
        Profile::new(plane, loops).validate_recording(tol)
    }

    fn validate_guided(
        plane: SketchPlane<T>,
        loops: Vec<Self>,
        tol: Tol,
        structure: &CanonicalStructure,
    ) -> Result<ValidatedProfile<T>, ProfileError> {
        Profile::new(plane, loops).validate_guided(tol, structure)
    }
}

impl<T: Decide> SectionLoop<T> for ConstructedLoop<T> {
    type Channel = ConstructedLoop<f64>;

    fn channel(&self) -> ConstructedLoop<f64> {
        self.value_channel()
    }

    fn vertices(&self) -> &[Point2<T>] {
        ConstructedLoop::vertices(self)
    }

    fn stored_segments(&self) -> impl Iterator<Item = Segment<T>> + '_ {
        self.segments().iter().map(|s| s.segment())
    }

    fn validate_recording(
        plane: SketchPlane<T>,
        loops: Vec<Self>,
        tol: Tol,
    ) -> Result<(ValidatedProfile<T>, CanonicalStructure), ProfileError> {
        ConstructedProfile::new(plane, loops).validate_recording(tol)
    }

    fn validate_guided(
        plane: SketchPlane<T>,
        loops: Vec<Self>,
        tol: Tol,
        structure: &CanonicalStructure,
    ) -> Result<ValidatedProfile<T>, ProfileError> {
        ConstructedProfile::new(plane, loops).validate_guided(tol, structure)
    }
}

/// The section's world-space traversal data for segment `j`, as the
/// [`SketchSegment`] [`segment_curve`] consumes (`segment_curve` stays
/// public as the exact-path-leg door, and routing every wall through
/// it keeps the produced NURBS on one code path). The carrier is
/// selected by the validated segment's kind; an arc crosses into the
/// sketch-segment form with its carrier and sweep.
fn vertex_segment<T: Real>(lp: &profile::ValidatedLoop<T>, j: usize) -> SketchSegment<T> {
    crate::swept::sketch_segment(&crate::swept::SweptSeg::forward(lp, j))
}

/// Validates every section at the door: each section runs through
/// its loops' validation ([`SectionLoop`]) against its own placement —
/// the same gate extrude and revolve profiles pass — and the CANONICAL
/// loops (outer counterclockwise first, holes clockwise, canonical
/// start vertex) are what the skin consumes, so the walls and the
/// body assembly's caps read the same traversal by construction.
fn validate_sections<T: Decide, L: SectionLoop<T>>(
    sections: &[Section<L>],
    places: &[SketchPlane<T>],
    tol: Tol,
) -> Result<Vec<(ValidatedProfile<T>, CanonicalStructure)>, SkinError> {
    sections
        .iter()
        .zip(places)
        .enumerate()
        .map(|(i, (loops, place))| {
            L::validate_recording(*place, loops.clone(), tol)
                .map_err(|e| section_refusal(i, ProfileRefusal::Invalid(e)))
        })
        .collect()
}

/// Each section validated at `T`, its decisions taken there: the door
/// for every section at an enclosure scalar, a point one included.
///
/// # Errors
///
/// [`SkinError::Section`] for a section that does not validate.
pub(crate) fn validate_at_t<T: Decide, L: SectionLoop<T>>(
    sections: &[Section<L>],
    places: &[SketchPlane<T>],
    tol: Tol,
) -> Result<Vec<ValidatedProfile<T>>, SkinError> {
    Ok(validate_sections(sections, places, tol)?
        .into_iter()
        .map(|(validated, _)| validated)
        .collect())
}

/// Each section at `T`, validated guided by `structures[i]`, the record
/// its value channel's validation kept ([`validate_loft`]): the
/// canonical form the `f64` pass decided, holding the loops' own
/// values.
///
/// # Errors
///
/// [`SkinError::Section`] for a section whose values this scalar
/// cannot validate along the record.
pub(crate) fn validate_guided<T: Decide, L: SectionLoop<T>>(
    sections: &[Section<L>],
    places: &[SketchPlane<T>],
    structures: &[CanonicalStructure],
    tol: Tol,
) -> Result<Vec<ValidatedProfile<T>>, SkinError> {
    sections
        .iter()
        .zip(places)
        .zip(structures)
        .enumerate()
        .map(|(i, ((loops, place), structure))| {
            L::validate_guided(*place, loops.clone(), tol, structure)
                .map_err(|e| section_refusal(i, ProfileRefusal::Invalid(e)))
        })
        .collect()
}

/// Builds the definitional walls of a loft (§10.3) from profile-loop
/// sections, their placements, and the v-parameter each section sits
/// at.
///
/// `sections[k][l]` is section `k`, loop `l` (a [`ProfileLoop`]) in
/// the section's own sketch coordinates; `places[k]` is that
/// section's rigid placement; `params[k]` is its v-parameter, shared
/// by every wall — as [`skin_on`] takes it one layer down, and checked
/// there (clamped `0 → 1`, strictly ascending, one per section). Each
/// section passes [`Profile::validate`] at the door (fail loud — a
/// section that would not extrude does not skin either), and the
/// canonical loops are what get skinned.
///
/// The walls interpolate their sections, so section `k` is the body's
/// cross-section at `v = params[k]` for any parameters: the parameters
/// shape only the surface between sections. A loft body's, and a path
/// sweep's ([`sweep_geometry`]), are [`loft_parameters`].
///
/// # The correspondence is the author's
///
/// Wall `j` of loop `l` skins canonical segment `j` of canonical loop
/// `l` in every section, so every section must present the same loop
/// and vertex counts. The canonical form decides only what validity
/// forces — each loop's traversal sense, outer counterclockwise and
/// holes clockwise about the section's OWN plane normal — and keeps
/// everything else as authored. Whether two sections' senses agree
/// depends on how their normals face along the stack, which this door
/// does not check: the loft body door decides every section's normal
/// against its slabs (`crate::loft`'s stacking door). Beyond the sense, each loop starts
/// at its authored vertex 0 and holes keep their authored order. So segment `j` is
/// counted from the author's start in every section, and which edges
/// line up — the loft's twist — is the author's choice, carried by
/// where each section's loop starts. No per-section rule could recover
/// it: a square rotated 90° about its centre is the same point set,
/// and the untwisted and quarter-twisted lofts between it and the
/// original are different solids.
///
/// # Errors
///
/// [`SkinError::TooFewSections`], [`SkinError::SectionShapeMismatch`]
/// naming the disagreeing section and what differs,
/// [`SkinError::PlacementCount`],
/// [`SkinError::Section`] for a section the profile door refuses or one
/// with no loops (at `f64` no segment that passes the banded profile
/// validation is refused by [`segment_curve`], so the
/// [`ProfileRefusal::Segment`] arm is the loft body's at a lane scalar),
/// [`SkinError::BadDegree`], [`SkinError::ParametersInvalid`] for
/// `params` that are not one per section, clamped `0 → 1` and strictly
/// ascending, and every refusal [`make_compatible`] and [`skin_on`]
/// carry.
pub fn loft_geometry<L: SectionLoop>(
    sections: &[Section<L>],
    places: &[SketchPlane<f64>],
    v_degree: usize,
    params: &[f64],
    tol: Tol,
) -> Result<LoftGeometry, SkinError> {
    let (validated, _) = validate_loft(sections, places, v_degree, tol)?;
    check_parameters(params, sections.len())?;
    let compat = compatible_strips(&loft_curves(&validated, places)?)?;
    skin_strips(validated, compat, v_degree, params, None)
}

/// [`loft_geometry`]'s first half: every refusal that reads the
/// sections one at a time or by count — section and placement counts,
/// the degree, each section's profile door, and the loop and segment
/// counts every section must share. What it returns is the canonical
/// form the walls are built from, so a caller can decide something
/// about the validated sections (the loft's stacking door) before any
/// wall is built, and each section's structure record, which a lane
/// scalar's sections are validated along ([`validate_guided`]).
#[allow(clippy::type_complexity)]
pub(crate) fn validate_loft<L: SectionLoop>(
    sections: &[Section<L>],
    places: &[SketchPlane<f64>],
    v_degree: usize,
    tol: Tol,
) -> Result<(Vec<ValidatedProfile<f64>>, Vec<CanonicalStructure>), SkinError> {
    check_counts(sections.len(), places.len(), v_degree)?;
    let (validated, structures): (Vec<_>, Vec<_>) = validate_sections(sections, places, tol)?
        .into_iter()
        .unzip();
    check_shapes(&validated)?;
    Ok((validated, structures))
}

/// The counts a loft needs before any section is read: at least two
/// sections, one placement each, and a v-degree in `1..k`.
///
/// # Errors
///
/// [`SkinError::TooFewSections`], [`SkinError::PlacementCount`] and
/// [`SkinError::BadDegree`].
pub(crate) fn check_counts(k: usize, places: usize, v_degree: usize) -> Result<(), SkinError> {
    if k < 2 {
        return Err(SkinError::TooFewSections { have: k, need: 2 });
    }
    if places != k {
        return Err(SkinError::PlacementCount {
            sections: k,
            placements: places,
        });
    }
    check_degree(v_degree, k)
}

/// A v-degree in `1..k` for `k` sections.
///
/// # Errors
///
/// [`SkinError::BadDegree`].
pub(crate) const fn check_degree(v_degree: usize, k: usize) -> Result<(), SkinError> {
    if v_degree == 0 || v_degree >= k {
        return Err(SkinError::BadDegree {
            degree: v_degree,
            sections: k,
        });
    }
    Ok(())
}

/// Every canonical section has a loop, section 0's loop count and then,
/// loop by loop, its vertex count: the shape a by-index pairing needs.
///
/// # Errors
///
/// [`SkinError::Section`] naming the first section with no loops, then
/// [`SkinError::SectionShapeMismatch`] naming the disagreeing section
/// and what differs.
pub(crate) fn check_shapes<T: Real>(validated: &[ValidatedProfile<T>]) -> Result<(), SkinError> {
    if let Some(section) = validated.iter().position(|s| s.loops().is_empty()) {
        return Err(section_refusal(section, ProfileRefusal::Empty));
    }
    let loops = validated[0].loops().len();
    for (i, s) in validated.iter().enumerate().skip(1) {
        if s.loops().len() != loops {
            return Err(SkinError::SectionShapeMismatch {
                section: i,
                mismatch: SectionMismatch::Loops {
                    first: loops,
                    this: s.loops().len(),
                },
            });
        }
    }
    for l in 0..loops {
        let outlines: Vec<LoopOutline> = validated
            .iter()
            .enumerate()
            .map(|(section, s)| LoopOutline {
                section,
                vertices: s.loops()[l].vertices().len(),
                form: LoopForm::Unsaid,
                number: (loops > 1).then_some(l),
            })
            .collect();
        let Some(section) = outlines
            .iter()
            .position(|o| o.vertices != outlines[0].vertices)
        else {
            continue;
        };
        if let Some(mismatch) = SectionMismatch::among(l, &outlines) {
            return Err(SkinError::SectionShapeMismatch { section, mismatch });
        }
    }
    Ok(())
}

/// Loft section `section`'s refusal of its own data.
const fn section_refusal(section: usize, source: ProfileRefusal) -> SkinError {
    SkinError::Section { section, source }
}

/// Curves three levels deep: a loft's section curves
/// `[section][loop][segment]`, or its strips `[loop][segment][section]`.
pub(crate) type CurveGrid<T> = Vec<Vec<Vec<NurbsCurve3<T>>>>;

/// Walls three levels deep, `[loop][segment][slab]`.
pub(crate) type WallGrid<T> = Vec<Vec<Vec<Arc<NurbsSurface<T>>>>>;

/// **A line's degree-1 net from `a` to `b`**, gated on the stride's
/// `length`: the one spelling [`segment_curve`] and [`side_curve`] share.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn line_net<T: SpanLocate>(
    a: Point2<T>,
    b: Point2<T>,
    length: T,
) -> Result<NurbsCurve3<T>, SegmentError> {
    if !length.abs().structure_positive() {
        return Err(SegmentError::Degenerate {
            what: "line length not decided positive",
        });
    }
    let built = |e| SegmentError::Structure(Built::new(e));
    let two = NonZeroUsize::MIN.saturating_add(1);
    let sketch = |p: Point2<T>| Point3::new(p.x, p.y, T::zero());
    let knots = Knots::new(vec![(T::zero(), two), (T::one(), two)], 1).map_err(built)?;
    NurbsCurve3::new(knots, vec![sketch(a), sketch(b)], vec![T::one(), T::one()]).map_err(built)
}

/// **Side `j` of a validated loop as a wall's curve**: a line's net on
/// the side's own two vertices, which are points where the profile's
/// are, gated on its stride's length ([`line_net`]); an arc through
/// [`segment_curve`].
fn side_curve<T: SpanLocate>(
    lp: &profile::ValidatedLoop<T>,
    j: usize,
) -> Result<NurbsCurve3<T>, SegmentError> {
    let side = &lp.segments()[j];
    match side.kind {
        profile::SegmentKind::Line { stride } => line_net(side.start, side.end, stride.length()),
        profile::SegmentKind::Arc { .. } => segment_curve(vertex_segment(lp, j)),
    }
}

/// A profile's curves, `[loop][segment]`, in its sketch coordinates:
/// each canonical segment converted ([`side_curve`]).
fn sketch_curves<T: SpanLocate>(
    profile: &ValidatedProfile<T>,
) -> Result<Vec<Vec<NurbsCurve3<T>>>, SegmentError> {
    profile
        .loops()
        .iter()
        .map(|lp| {
            (0..lp.vertices().len())
                .map(|j| side_curve(lp, j))
                .collect()
        })
        .collect()
}

/// **Sketch curves set on a plane**: every control point mapped through
/// its placement, the one way a section curve is placed. A placement is
/// affine, so the weights and knots stay and the result is the segment's
/// curve on that plane.
fn placed_curves<T: SpanLocate>(
    sketch: &[Vec<NurbsCurve3<T>>],
    place: &SketchPlane<T>,
) -> Vec<Vec<NurbsCurve3<T>>> {
    let place = place.placement();
    sketch
        .iter()
        .map(|lp| {
            lp.iter()
                .map(|c| c.map_points(|p| place.transform_point(p)))
                .collect()
        })
        .collect()
}

/// A loft's section curves: each section converted in its sketch
/// coordinates and placed on its own plane, a refusal naming the
/// section.
pub(crate) fn loft_curves<T: SpanLocate>(
    validated: &[ValidatedProfile<T>],
    places: &[SketchPlane<T>],
) -> Result<CurveGrid<T>, SkinError> {
    validated
        .iter()
        .zip(places)
        .enumerate()
        .map(|(i, (s, place))| {
            sketch_curves(s)
                .map(|c| placed_curves(&c, place))
                .map_err(|e| section_refusal(i, ProfileRefusal::Segment(e)))
        })
        .collect()
}

/// A path sweep's section curves: the one profile converted once in its
/// sketch coordinates and placed on every station's plane.
pub(crate) fn swept_curves<T: SpanLocate>(
    profile: &ValidatedProfile<T>,
    places: &[SketchPlane<T>],
) -> Result<CurveGrid<T>, SkinError> {
    let sketch =
        sketch_curves(profile).map_err(|e| SkinError::Profile(ProfileRefusal::Segment(e)))?;
    Ok(places.iter().map(|p| placed_curves(&sketch, p)).collect())
}

/// **A path sweep's one profile on every station**: validation is 2-D
/// (it reads its plane only for finiteness), so the canonical form
/// validated on station 0 holds on every station's plane
/// ([`ValidatedProfile::on_plane`]). The one home of this map, for
/// [`sweep_geometry`] and the sweep body.
pub(crate) fn on_stations<T: Real>(
    validated: &ValidatedProfile<T>,
    places: &[SketchPlane<T>],
) -> Vec<ValidatedProfile<T>> {
    places
        .iter()
        .map(|p| validated.clone().on_plane(*p))
        .collect()
}

/// The compatible section curves of every strip, `[loop][segment]`,
/// each strip one curve per section, from each section's curves
/// `[section][loop][segment]`.
pub(crate) fn compatible_strips<T: SpanLocate>(
    sections: &[Vec<Vec<NurbsCurve3<T>>>],
) -> Result<CurveGrid<T>, SkinError> {
    (0..sections[0].len())
        .map(|l| {
            (0..sections[0][l].len())
                .map(|j| {
                    let raw: Vec<NurbsCurve3<T>> =
                        sections.iter().map(|s| s[l][j].clone()).collect();
                    make_compatible(&raw)
                })
                .collect()
        })
        .collect()
}

/// A loft's v-parameters: Book Eq. 10.8 over every compatible control
/// row of the OUTER loop's strips; every hole is interpolated at those
/// parameters. One vector per loop is forced — the seam at a vertex is
/// one wall's `u = 0` iso and its neighbour's `u = 1` iso, one curve
/// only if both walls interpolate at the same parameters — and taking
/// it over the whole loop makes it a function of the section set: no
/// strip, and so no authored start vertex, roll or sense, is singled
/// out. The outer loop is the one whose role validation fixes, so
/// reading it is still label-free; and a hole cannot move the outer
/// walls, so a hole that is the outer loop scaled lofts to the outer
/// surface scaled.
fn strip_parameters<T: SpanLocate>(
    strips: &[Vec<Vec<NurbsCurve3<T>>>],
) -> Result<Vec<T>, SkinError> {
    let k = strips[0][0].len();
    chord_length_parameters(
        k,
        strips[0]
            .iter()
            .flat_map(|strip| (0..strip[0].control().len()).map(move |i| control_row(strip, i))),
    )
}

/// Skins every strip at `params` into the loft's geometry, over the
/// `stated` v knots where the parameters are stated shares
/// ([`skin_with`]).
fn skin_strips<T: SpanLocate>(
    validated: Vec<ValidatedProfile<T>>,
    strips: CurveGrid<T>,
    v_degree: usize,
    params: &[T],
    stated: Option<&Knots<T>>,
) -> Result<LoftGeometry<T>, SkinError> {
    let walls = strips
        .iter()
        .map(|lp| {
            lp.iter()
                .map(|strip| skin_with(strip, v_degree, params, stated).map(Arc::new))
                .collect()
        })
        .collect::<Result<_, _>>()?;
    Ok(LoftGeometry {
        walls,
        section_params: params.to_vec(),
        sections: strips,
        canonical: validated,
    })
}

/// **Every corner written as one point, and the loft door's pinned
/// corners held across sections**: in every section, strip `j − 1` of a
/// loop ends on the point strip `j` starts on (its stored vertex, placed),
/// so the two walls that meet at a corner are skinned through one column
/// and hold one junction row bit for bit at every v-degree. An arc's own
/// end is its evaluation ([`segment_curve`]): a constructed arc lands on
/// its vertex to the rotation's rounding, and a table arc validated under
/// `Consistency::Decide` lands within the tolerance band of it (its
/// `profile::Gate::ArcLanding` margin is Zero at the band), so the share moves the end
/// by up to ε. The wall stays within ε of its segment: a clamped curve's
/// last control point is its end point, and moving one control point
/// moves every point of the curve by at most that distance, since a
/// rational basis function is at most one. Where
/// `pinned(l, j, s)`, corner `j` of loop `l` (the start of strip `j`'s
/// curves and the end of strip `j − 1`'s) holds in section `s + 1` the
/// point it holds in section `s`, slab after slab, so a run of pinned
/// slabs holds its first section's point throughout; and in each section
/// of the run strip `j − 1` ends on the point strip `j` starts on.
/// Where `joint(l, j, i, s)`, strip `j`'s sub-arc joint `i` (its `i`-th
/// C⁰ knot, at control column `columns[l][j][i]`, the stacking door's
/// one reading of [`crease_columns`]) holds its section-`s` point the
/// same way, so the two walls the loft cuts there each have a collapsed
/// side.
///
/// # Errors
///
/// [`SkinError::Structure`] where a curve rebuilt with the point is refused,
/// which a curve of the counts it was read from cannot be.
fn pin_strips<T: SpanLocate>(
    strips: &mut [Vec<Vec<NurbsCurve3<T>>>],
    pinned: &dyn Fn(usize, usize, usize) -> bool,
    joint: &dyn Fn(usize, usize, usize, usize) -> bool,
    columns: &[Vec<Vec<usize>>],
) -> Result<(), SkinError> {
    let with_point = |c: &NurbsCurve3<T>, at: usize, p: Point3<T>| {
        let mut control = c.control().to_vec();
        control[at] = p;
        NurbsCurve3::new(c.knot_values().clone(), control, c.weights().to_vec()).map_err(built)
    };
    for (l, lp) in strips.iter_mut().enumerate() {
        let n = lp.len();
        let k = lp.first().map_or(0, Vec::len);
        for j in 0..n {
            let prev = (j + n - 1) % n;
            let starts: Vec<Point3<T>> = lp[j].iter().map(|c| c.control()[0]).collect();
            for (curve, point) in lp[prev].iter_mut().zip(starts) {
                let last = curve.control().len() - 1;
                *curve = with_point(curve, last, point)?;
            }
            for s in 0..k.saturating_sub(1) {
                if !pinned(l, j, s) {
                    continue;
                }
                let point = lp[j][s].control()[0];
                for section in [s, s + 1] {
                    lp[j][section] = with_point(&lp[j][section], 0, point)?;
                    let last = lp[prev][section].control().len() - 1;
                    lp[prev][section] = with_point(&lp[prev][section], last, point)?;
                }
            }
            for (i, &at) in columns[l][j].iter().enumerate() {
                for s in 0..k.saturating_sub(1) {
                    if !joint(l, j, i, s) {
                        continue;
                    }
                    let point = lp[j][s].control()[at];
                    lp[j][s + 1] = with_point(&lp[j][s + 1], at, point)?;
                }
            }
        }
    }
    Ok(())
}

/// The v each section sits at: `shares` where the caller states them (a
/// path sweep's station shares, structure, the same constants at every
/// scalar) and otherwise [`loft_parameters`]' answer over the
/// compatible strips.
fn section_parameters<T: SpanLocate>(
    strips: &[Vec<Vec<NurbsCurve3<T>>>],
    shares: Option<StationShares>,
) -> Result<Vec<T>, SkinError> {
    match shares {
        Some(shares) => Ok(shares.iter().map(T::share).collect()),
        None => strip_parameters(strips),
    }
}

/// The v knots of a skin over stated shares: the averages of the shares
/// (Book Eq. 9.8), each one share of its own
/// ([`uniform_averaged_knots`]). The shares are a station count's
/// fractions and read no value of the model, so their averages are
/// structure, points at every scalar; a loft's chord-length parameters
/// are read from its sections at `T`, and their averages are formed
/// there ([`interpolate_columns_in`]). At `Sym` each stated knot is a
/// literal.
fn stated_knots<T: SpanLocate>(
    shares: StationShares,
    v_degree: usize,
) -> Result<Knots<T>, SkinError> {
    uniform_averaged_knots(shares.stations(), v_degree).map_err(|e| SkinError::Fit(Built::new(e)))
}

/// **The walls a loft body stands on**, `[loop][segment][slab]`, and the
/// v each section sits at.
///
/// At v-degree ≥ 2, and through two sections, each segment has one
/// wall, skinned through every section at those parameters
/// ([`skin_on`]'s body). At v-degree 1 through three or more sections
/// it has one wall per slab: the skin there is not C¹ at an interior
/// section by its knot structure, which is where DESIGN \[topology\]
/// lets the kernel cut ("the kernel adds none, except where a face or
/// edge carrier is not C¹ by its knot structure"), and a degree-1 skin's
/// control rows are its sections. So slab `s` is sections `s` and
/// `s + 1` on `v ∈ [0, 1]`: their poles and weights as the section
/// curves hold them, with no arithmetic and no carrier through every
/// section built to be cut. Adjacent slabs share their section's row
/// bit for bit, and no body wall holds a section's parameter as a
/// knot: the parameters still say where along the stack the skin puts
/// each section ([`loft_geometry`]'s walls hold them).
///
/// `pinned(l, j, s)` is the loft door's verdict that loop `l`'s corner
/// `j` is one world point in sections `s` and `s + 1`: every section of
/// such a run holds the corner as its first section's stored point
/// ([`pin_strips`]), so each wall beside it has a collapsed side;
/// `joint(l, j, i, s)` is the door's verdict on strip `j`'s sub-arc joint
/// `i`, written the same way at control column `columns[l][j][i]`, the
/// door's own reading of the joints (`loft::strip_joints`, which refuses
/// a strip whose joints do not read).
///
/// # Errors
///
/// [`skin_on`]'s past its parameter check, and [`pin_strips`]';
/// [`compatible_strips`]' answer is the caller's to have taken.
pub(crate) fn body_walls<T: SpanLocate>(
    mut strips: CurveGrid<T>,
    v_degree: usize,
    shares: Option<StationShares>,
    pinned: &dyn Fn(usize, usize, usize) -> bool,
    joint: &dyn Fn(usize, usize, usize, usize) -> bool,
    columns: &[Vec<Vec<usize>>],
) -> Result<(WallGrid<T>, Vec<T>), SkinError> {
    pin_strips(&mut strips, pinned, joint, columns)?;
    let mut params = section_parameters(&strips, shares)?;
    if std::env::var_os("LOFT_PROBE_EVEN").is_some() {
        let last = params.len() - 1;
        for (i, v) in params.iter_mut().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let at = i as f64 / last as f64;
            *v = T::from_f64(at);
        }
    }
    // PROBE: the strips re-written in the form asked, after the
    // v-parameters are read off the sections' own nets.
    for lp in &mut strips {
        for strip in lp.iter_mut() {
            *strip = probe_form(strip)?;
        }
    }
    let stated = shares
        .filter(|_| !(v_degree == 1 && params.len() >= 3))
        .map(|shares| stated_knots::<T>(shares, v_degree))
        .transpose()?;
    let walls = strips
        .iter()
        .map(|lp| {
            lp.iter()
                .map(|strip| {
                    if v_degree == 1 && strip.len() >= 3 {
                        strip.windows(2).map(section_slab).collect()
                    } else {
                        skin_with(strip, v_degree, &params, stated.as_ref())
                            .map(|w| vec![Arc::new(w)])
                    }
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<_, _>>()?;
    Ok((walls, params))
}

/// The ruled wall between two section curves of one compatible strip,
/// `pair[0]` its row `v = 0` and `pair[1]` its row `v = 1`: their poles
/// and weights copied, the `u` knots `pair[0]`'s. The pole counts are
/// checked and the `u` knots are not: [`compatible_strips`] refines a
/// strip's curves onto one knot vector, and comparing two curves' knots
/// here would read them as `f64` past the carrier's interim funnel
/// (`scripts/gates/knots-f64-interim.sh`).
fn section_slab<T: SpanLocate>(pair: &[NurbsCurve3<T>]) -> Result<Arc<NurbsSurface<T>>, SkinError> {
    let [lower, upper] = pair else {
        unreachable!("`windows(2)` yields pairs")
    };
    let n = lower.control().len();
    if upper.control().len() != n {
        return Err(SkinError::NotCompatible {
            section: 1,
            expected: n,
            found: upper.control().len(),
        });
    }
    let two = core::num::NonZeroUsize::MIN.saturating_add(1);
    let knots_v =
        geom_core::spline::Knots::new(vec![(T::zero(), two), (T::one(), two)], 1).map_err(built)?;
    let rows = |c: &NurbsCurve3<T>, i: usize| (c.control()[i], c.weights()[i]);
    let (control, weights) = (0..n)
        .flat_map(|i| [rows(lower, i), rows(upper, i)])
        .unzip();
    NurbsSurface::new(lower.knot_values().clone(), knots_v, control, weights)
        .map(Arc::new)
        .map_err(built)
}

/// **What v-parameters will a loft put my sections at?** — the
/// read-back door for [`LoftGeometry::section_params`] of a
/// [`loft_body`](crate::loft_body), answerable from what a section
/// author already holds ([`Section`]s and their placements), before
/// any surface is built, and the parameters to hand [`loft_geometry`]
/// for the loft body's walls.
///
/// Book Eq. 10.8 over every compatible control row of the outer
/// loop's walls (holes read the outer loop's parameters): chord
/// lengths accumulated down each row, normalised, averaged. The
/// answer is a function of the section SET — re-spelling a section
/// from another vertex, or rolling it by one of its own symmetries,
/// does not move it. It is literally the computation `loft_body` runs
/// (one shared helper), so the answer is the construction's, not a
/// re-derivation of it — and it is NOT the z-spacing, which is why
/// it is worth asking rather than deriving by hand.
///
/// `v_degree` is not used to place the sections; it is validated with
/// everything else [`loft_geometry`] checks before skinning, so this
/// door refuses every section, count and degree fault
/// [`loft_geometry`] would. It does NOT run the loft's stacking door:
/// it answers for a reversed stack, a sliver slab, a hinged section or
/// sections that cross, all of which [`loft_body`](crate::loft_body)
/// refuses; two sections that coincide reach it as
/// [`SkinError::NoParameterStep`]. Every control row is read as
/// [`skin_parameters`] reads one, unbanded. The body's door writes a
/// corner it decides pinned as one point before the skin, where its row
/// abstains; this door reads no band, so a corner whose placements
/// differ by rounding counts here as moving, and on such a loft the two
/// answers differ.
///
/// # Errors
///
/// [`SkinError::TooFewSections`], [`SkinError::PlacementCount`],
/// [`SkinError::SectionShapeMismatch`] (loop and vertex counts),
/// [`SkinError::Section`],
/// [`SkinError::BadDegree`], and every refusal
/// [`make_compatible`] and [`skin_parameters`] carry.
///
/// ```
/// use geom_core::{Point2, Point3, Tol};
/// use profile::{Open, SketchPlane, Start};
/// use sweep::{ProfileLoop, Section, loft_parameters};
///
/// let tol = Tol::witness();
/// // A section is authored through the PATHS lattice, which classifies
/// // each corner as it is written; the loop it lowers to is the vertex
/// // table this door consumes.
/// let quad = |pts: [(f64, f64); 4]| -> Section {
///     let p = |i: usize| Point2::new(pts[i].0, pts[i].1);
///     let loop_: ProfileLoop<f64> = Open
///         .at(p(0))
///         .line_to(p(1), tol).expect("a definitely-sharp corner")
///         .line_to(p(2), tol).expect("a definitely-sharp corner")
///         .line_to(p(3), tol).expect("a definitely-sharp corner")
///         .line_to(Start, tol).expect("the seam closes")
///         .into();
///     vec![loop_]
/// };
/// // The corpus's non-uniform prism: square, flared trapezoid,
/// // square — placed at z = 0, 1, 3.
/// let sections = vec![
///     quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]),
///     quad([(-1.375, -1.0), (1.375, -1.0), (1.0, 1.0), (-1.0, 1.0)]),
///     quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]),
/// ];
/// let places: Vec<SketchPlane<f64>> = [0.0, 1.0, 3.0]
///     .iter()
///     .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, *z)))
///     .collect();
///
/// let params = loft_parameters(&sections, &places, 2, tol).expect("the sections skin");
/// // Ends pinned; the middle is the CHORD-length share averaged over
/// // every corner, not the z-share (which would be 1/3): the flare
/// // lengthens the first chord at the two bottom corners, giving
/// // t = (√73 / (√73 + √265) + 1/3) / 2.
/// assert_eq!(params[0], 0.0);
/// assert_eq!(params[2], 1.0);
/// assert_eq!(params[1], 0.33876641703757304);
/// ```
pub fn loft_parameters<L: SectionLoop>(
    sections: &[Section<L>],
    places: &[SketchPlane<f64>],
    v_degree: usize,
    tol: Tol,
) -> Result<Vec<f64>, SkinError> {
    let (validated, _) = validate_loft(sections, places, v_degree, tol)?;
    strip_parameters(&compatible_strips(&loft_curves(&validated, places)?)?)
}

// ---------------------------------------------------------------------
// §10.4: the swept surface, by instantiate-and-skin
// ---------------------------------------------------------------------

/// **§10.4, the path sweep.** Places rigid copies of `profile` at
/// `stations` points along `path` and skins them (Book §10.4's
/// instantiate-and-skin; C11's scope box, verbatim: rigid profile,
/// path-following, **no** variable sections and **no** scaling laws).
///
/// The stations are placed by the path's carry of `plane`
/// ([`sweep_places`]; the law is `crates/sweep/README.md`
/// `[sweep.frame]`), and station `i`'s section sits at
/// `v = i / (stations − 1)`, the share of the path's parameter it was
/// sampled at.
///
/// `plane` — the STARTING frame the rest is carried from — is the
/// caller's: with no roll in mind, the world frame at the path's start
/// turned onto the start tangent by the least turn
/// (`RigidMotion::turned_onto`). A caller wanting a different roll
/// composes a rotation about the tangent onto that frame; there is no
/// second door.
///
/// Under Q8 the produced skin is not an approximation of a swept
/// locus — it IS the sweep (crate-module docs).
///
/// # Errors
///
/// [`SkinError::Profile`] for a profile with no loops or one the
/// profile door refuses (no segment past that door is refused by
/// [`segment_curve`] at `f64`);
/// [`SkinError::TooFewSections`] for `stations < 2`, every refusal
/// [`sweep_places`] makes, [`SkinError::BadDegree`], and every refusal
/// [`make_compatible`] and [`skin_on`] carry.
pub fn sweep_geometry<L: SectionLoop>(
    profile: &[L],
    plane: SketchPlane<f64>,
    path: &NurbsCurve3<f64>,
    stations: usize,
    v_degree: usize,
    tol: Tol,
) -> Result<LoftGeometry, SkinError> {
    if profile.is_empty() {
        return Err(SkinError::Profile(ProfileRefusal::Empty));
    }
    let carry = PathCarry::of(path, stations, tol)?;
    let places = carry.place(plane)?;
    check_degree(v_degree, places.len())?;
    let (validated, _) = L::validate_recording(places[0], profile.to_vec(), tol)
        .map_err(|e| SkinError::Profile(ProfileRefusal::Invalid(e)))?;
    let compat = compatible_strips(&swept_curves(&validated, &places)?)?;
    // The carry's parameters are its station shares, `i / (stations −
    // 1)`: exactly 0 and 1 at the ends and strictly ascending by
    // construction, so they pass the fit's rule unchecked.
    let shares = carry.params();
    skin_strips(
        on_stations(&validated, &places),
        compat,
        v_degree,
        &shares.iter().map(Share::get).collect::<Vec<_>>(),
        Some(&stated_knots(shares, v_degree)?),
    )
}

geom_core::decisions! {
    /// What a path sweep's carry decides at its stations.
    pub enum PathCarryRead {
        /// A station's tangent: the path's derivative has a direction.
        Tangent,
        /// A chord: the step from one station to the next has a
        /// direction.
        Chord,
        /// A step's turn: the pole verdict of the least turn carrying
        /// `m`, the tangent `tᵢ` mirrored in the chord, onto `tᵢ₊₁`
        /// ([`RigidMotion::least_turn_selected`]).
        Turn,
        /// A station's roll: the residual of its reference across its
        /// tangent, read at the lane scalar, has a direction
        /// ([`RigidMotion::from_aim_and_reference`]).
        StationRoll,
        /// A still station's check at the lane scalar: each component of
        /// its tangent less its predecessor's is zero.
        StationStill,
    }
}

/// **The path's carry**: for each station, where the path is and the
/// rotation carrying the start frame there — `crates/sweep/README.md`
/// `[sweep.frame]`, the rotation-minimizing frame by double reflection.
///
/// The path is a constant of the model, so the carry runs once at
/// `f64` ([`Self::of`]) and selects each station's roll as one
/// reference vector. Each scalar lane then mints every station's frame
/// alone, from the path's tangent read at that scalar and that
/// reference ([`Self::place`]): a frame exists at a scalar only by
/// being minted there. A still station reuses its predecessor's
/// rotation, one expression; no frame is composed from another's.
pub(crate) struct PathCarry {
    /// The path, its data entering each lane as the constants it is.
    path: NurbsCurve3<f64>,
    /// Each station's selection.
    stations: Vec<Selected>,
    /// The stations' shares of the path.
    shares: StationShares,
    band: Band,
}

/// What the `f64` carry selects at one station.
struct Selected {
    /// The station's parameter on the path.
    at: f64,
    /// The station's tangent at `f64`, the value a still step's reused
    /// tangent must enclose.
    tangent: Vec3<f64>,
    /// The start reference carried to the station: the station's roll.
    reference: Vec3<f64>,
    /// Whether the station shares one span, straight by its data, with
    /// the one before it, so that its step may be still.
    straight: bool,
}

impl PathCarry {
    /// The carry of `path` sampled at `stations` uniform shares of its
    /// parameter, selected at `f64`.
    ///
    /// Each step from station `i` to `i + 1` is Wang, Jüttler, Zheng and
    /// Liu's double reflection (ACM TOG 2008): the reflection in the
    /// plane normal to the chord `c`, then the reflection carrying the
    /// mirrored tangent onto `tᵢ₊₁`. Their product is evaluated as the
    /// product of the half turns about `tᵢ` and about `ĉ` (the two
    /// reflections' product with `H_tᵢ` inserted), followed by the
    /// minimal rotation carrying `m = H_c·H_tᵢ·tᵢ` onto `tᵢ₊₁`
    /// ([`RigidMotion::least_turn_selected`], its pole verdict over the
    /// session box's lever, with no conditioning: the step selects a roll
    /// no claim consumes), whose decision is the second reflection's. A
    /// step whose two tangents are the same exactly
    /// ([`UnitVec3::is_exactly`]) is the identity with no rounding, as the
    /// exact law makes it (the second reflection is then the first). The
    /// carried rotation `Cᵢ` takes the start reference `r₀` (the world
    /// `x̂` aimed along the start tangent, [`RigidMotion::aimed`]) to the
    /// station's reference `rᵢ`. `r₀` cancels from every station's
    /// rotation `Fᵢ∘F₀⁻¹` (`Self::minted`) up to rounding.
    ///
    /// Three decisions, each under the band:
    ///
    /// - **the tangent** at each station (`PathCarryRead::Tangent`): a
    ///   vanishing, overflowed or poisoned derivative has no direction;
    /// - **the chord** into each station after the first
    ///   (`PathCarryRead::Chord`): coincident stations have no chord to
    ///   reflect in;
    /// - **the fold-back** (`PathCarryRead::Turn`): the chord `|m + tᵢ₊₁|`
    ///   levered over the session box past the band. The step decides no
    ///   conditioning: its turn selects a roll no claim consumes.
    ///   Where `tᵢ₊₁` is `tᵢ` mirrored in the plane normal to the
    ///   chord (the path leaves along the chord and comes back against
    ///   it), `m` is opposed to `tᵢ₊₁` and the second reflection has no
    ///   plane.
    pub(crate) fn of(
        path: &NurbsCurve3<f64>,
        stations: usize,
        tol: Tol,
    ) -> Result<Self, SkinError> {
        let Some(shares) = StationShares::of(stations) else {
            return Err(SkinError::TooFewSections {
                have: stations,
                need: 2,
            });
        };
        let band = Band::linear(tol).map_err(SkinError::Band)?;
        let (lo, hi) = path.domain();
        let at: Vec<f64> = shares
            .iter()
            .map(|s| (hi - lo).mul_add(s.get(), lo))
            .collect();
        let samples = at
            .iter()
            .enumerate()
            .map(|(station, t)| read_tangent(path, station, *t, band))
            .collect::<Result<Vec<_>, _>>()?;
        let half = Turns::new(1, 2).unwrap_or_else(|| unreachable!("a nonzero denominator"));
        let o = Point3::origin();
        let start = RigidMotion::aimed(o, samples[0].1)
            .map_err(not_finite(0))?
            .u()
            .get();
        // A station on its span's right knot reads the next span at
        // `span_at`, so it is looked up just left of that knot: the two
        // stations share a span when the later lies in the earlier's
        // closed span.
        let span = |t: f64| path.span_at(t).map(|w| w.first_control());
        let closed_span = |t: f64| span(t.next_down().max(lo));
        let mut turn: Option<RigidMotion<f64>> = None;
        let mut selected = vec![Selected {
            at: at[0],
            tangent: samples[0].1.get(),
            reference: start,
            straight: false,
        }];
        for (i, pair) in samples.windows(2).enumerate() {
            let station = i + 1;
            let ((p, t), (q, next)) = (pair[0], pair[1]);
            let chord = UnitVec3::new(q - p, PathCarryRead::Chord, band)
                .map_err(|e| direction_refusal(e, station, PathDirection::Chord))?;
            let b = next.get();
            // The least turn's own identity predicate (`+0` and `−0`
            // agree): a still step is the identity with no rounding.
            if !t.is_exactly(next) {
                let mirror = RigidMotion::turned(o, chord, half)
                    .compose(RigidMotion::turned(o, t, half))
                    .map_err(not_finite(station))?;
                // The step is a selection at `f64` from the path alone: it
                // selects the station's roll as a reference vector (fork 266),
                // and each lane mints the station's frame from the tangent read
                // there, aimed verbatim (`Self::minted`). No claim consumes the
                // step's landing, so it owes no conditioning: it decides the
                // pole alone (`RigidMotion::least_turn_selected`), over the
                // session box's lever, with no geometry in hand.
                let step = RigidMotion::least_turn_selected(
                    mirror.turn(t),
                    next,
                    o,
                    Lever::session_box(),
                    PathCarryRead::Turn,
                    band,
                )
                .map_err(|e| match e {
                    TurnError::Opposed => SkinError::PathFoldsBack { station },
                    TurnError::Undecided(source) => SkinError::PathUndecided {
                        station,
                        which: PathDecision::FoldBack,
                        source,
                    },
                    TurnError::NonFinite(_) => SkinError::StationNotFinite { station },
                    TurnError::IllConditioned { .. } | TurnError::ConditioningUndecided(_) => {
                        unreachable!(
                            "least_turn_selected decides no conditioning, so it refuses \
                             neither ill-conditioned nor conditioning-undecided"
                        )
                    }
                })?
                .compose(mirror)
                .map_err(not_finite(station))?;
                turn = Some(match turn {
                    None => step,
                    Some(c) => step.compose(c).map_err(not_finite(station))?,
                });
            }
            let first = span(at[i]);
            selected.push(Selected {
                at: at[station],
                tangent: b,
                reference: turn.map_or(start, |c| c.linear() * start),
                straight: first.is_some()
                    && first == closed_span(at[station])
                    && first.is_some_and(|f| straight_by_data(path, f)),
            });
        }
        Ok(Self {
            path: path.clone(),
            stations: selected,
            shares,
            band,
        })
    }

    /// Each station's normalised path parameter, its share of the
    /// path: the v its section sits at.
    pub(crate) fn params(&self) -> StationShares {
        self.shares
    }

    /// **Each station's rotation, minted at `T`**: its point on the path
    /// and the rotation carrying the start frame there, about the
    /// coordinate origin, `None` for the identity.
    ///
    /// Station `i`'s frame is `Fᵢ`, aimed along the tangent `tᵢ` read at
    /// `T` with its roll from the station's reference (selected from
    /// the path alone, so a constant of the model as the path is, and
    /// entered as one)
    /// ([`RigidMotion::from_aim_and_reference`], under
    /// `PathCarryRead::StationRoll`), and its rotation is `Cᵢ = Fᵢ∘F₀⁻¹`. A
    /// station the `f64` carry selected on one straight span with its
    /// predecessor is still where its tangent is its predecessor's at
    /// `T`: each component of the difference decides zero under
    /// `PathCarryRead::StationStill`, and the predecessor's tangent encloses the
    /// `f64` one. A still station reuses its predecessor's rotation, one
    /// expression; any other is minted.
    fn minted<T: Decide>(&self) -> Result<Vec<Station<T>>, SkinError> {
        let band = self.band;
        let structure = |e| SkinError::Structure(Built::new(e));
        // from_f64: owed(f64-data-left-lifted-when-the-built-at-t-unit-closed) — data built at f64:
        //   a path sweep's path (control net, knots, weights): f64 data, a constant of the model,
        //   entering each lane its stations are minted at; and each station's roll reference,
        //   selected at f64 from that path alone (PathCarry::of), so a constant of the model as the
        //   path is; and stated_knots: the averaged v knots of a path sweep's station shares, a
        //   function of the station count alone
        let path = NurbsCurve3::new(
            self.path
                .knot_values()
                .map(T::from_f64)
                .map_err(structure)?,
            self.path
                .control()
                .iter()
                .map(|p| p.map(T::from_f64))
                .collect(),
            self.path
                .weights()
                .iter()
                .map(|&w| T::from_f64(w))
                .collect(),
        )
        .map_err(structure)?;
        let o = Point3::origin();
        let read = |station: usize, s: f64| read_tangent(&path, station, s, band);
        let frame = |station: usize, t: UnitVec3<T>, r: Vec3<f64>| {
            // from_f64: owed(f64-data-left-lifted-when-the-built-at-t-unit-closed) — data built at
            //   f64: a path sweep's path (control net, knots, weights): f64 data, a constant of the
            //   model, entering each lane its stations are minted at; and each station's roll
            //   reference, selected at f64 from that path alone (PathCarry::of), so a constant of
            //   the model as the path is; and stated_knots: the averaged v knots of a path sweep's
            //   station shares, a function of the station count alone
            RigidMotion::from_aim_and_reference(
                o,
                t,
                r.map(T::from_f64),
                PathCarryRead::StationRoll,
                band,
            )
            .map_err(|e| direction_refusal(e.error, station, PathDirection::Roll))
        };
        let first = &self.stations[0];
        let (p0, t0) = read(0, first.at)?;
        let unturn = frame(0, t0, first.reference)?
            .inverse()
            .map_err(not_finite(0))?;
        let mut carried = vec![(p0, None)];
        let (mut tangent, mut turn) = (t0, None);
        for (station, selected) in self.stations.iter().enumerate().skip(1) {
            let (p, t) = read(station, selected.at)?;
            if !(selected.straight && still(tangent, t, selected.tangent, band)) {
                turn = Some(
                    frame(station, t, selected.reference)?
                        .compose(unturn)
                        .map_err(not_finite(station))?,
                );
                tangent = t;
            }
            carried.push((p, turn));
        }
        Ok(carried)
    }

    /// The carry minted at `T` and composed onto `plane`: station 0 is
    /// `plane` itself; station `i` is `plane` turned about the path's
    /// start point `p₀` by the station's rotation `Cᵢ`, then translated
    /// onto the path — its origin `pᵢ + Cᵢ·(o − p₀)`.
    pub(crate) fn place<T: Decide>(
        &self,
        plane: SketchPlane<T>,
    ) -> Result<Vec<SketchPlane<T>>, SkinError> {
        let stations = self.minted::<T>()?;
        let start = plane.frame();
        let p0 = stations[0].0;
        let back = Point3::origin() - p0;
        stations
            .into_iter()
            .enumerate()
            .map(|(station, (p, turn))| {
                if station == 0 {
                    return Ok(plane);
                }
                match turn {
                    None => start.translated(p - p0),
                    Some(turn) => start
                        .translated(back)
                        .and_then(|f| turn.compose(f)?.translated(p - Point3::origin())),
                }
                .map(SketchPlane::from_frame)
                .map_err(|_| SkinError::StationNotFinite { station })
            })
            .collect()
    }
}

/// A station of a path's carry at `T`: its point on the path and the
/// rotation carrying the start frame there, `None` for the identity.
type Station<T> = (Point3<T>, Option<RigidMotion<T>>);

/// Station `station`'s point on `path` at the parameter `at` and its
/// tangent, decided into a direction under `PathCarryRead::Tangent`: the
/// path's point ([`NurbsCurve3::eval`]) and its derivative through the
/// hodograph ([`NurbsCurve3::derivative_at`]). The `f64` carry and every
/// lane read this one expression.
fn read_tangent<T: Decide>(
    path: &NurbsCurve3<T>,
    station: usize,
    at: f64,
    band: Band,
) -> Result<(Point3<T>, UnitVec3<T>), SkinError> {
    // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place: a path
    //   station's parameter, its uniform share of the path's domain selected at f64: the point the
    //   carry samples
    let t = T::from_f64(at);
    UnitVec3::new(path.derivative_at(at), PathCarryRead::Tangent, band)
        .map(|d| (path.eval(t), d))
        .map_err(|e| direction_refusal(e, station, PathDirection::Tangent))
}

/// A station's placement that left the format.
fn not_finite<E>(station: usize) -> impl Fn(E) -> SkinError {
    move |_| SkinError::StationNotFinite { station }
}

/// Whether the span whose first control point is `first` is straight
/// by its data: every control point of the span on the line through
/// its first two distinct ones, exactly.
fn straight_by_data(path: &NurbsCurve3<f64>, first: usize) -> bool {
    let window = &path.control()[first..=first + path.degree()];
    let zero = |v: Vec3<f64>| v.x == 0.0 && v.y == 0.0 && v.z == 0.0;
    let base = window[0];
    let Some(along) = window.iter().map(|p| *p - base).find(|d| !zero(*d)) else {
        return true;
    };
    window.iter().all(|p| zero((*p - base).cross(along)))
}

/// Whether a station's tangent `t`, read at `T`, is its predecessor's
/// `kept`: each component of `t − kept` decides zero (ledger row F42:
/// a dimensionless defect of a pair of directions against the metre
/// band), and `kept` encloses the `f64` selection.
///
/// It decides only reuse. A station on a span straight only to its
/// data's rounding, or whose tangents differ, is minted alone, which
/// is always sound; so is one whose check escalates.
fn still<T: Decide>(kept: UnitVec3<T>, t: UnitVec3<T>, selected: Vec3<f64>, band: Band) -> bool {
    let (k, d) = (kept.get(), t.get() - kept.get());
    let encloses = [(k.x, selected.x), (k.y, selected.y), (k.z, selected.z)]
        .into_iter()
        .all(|(x, s)| {
            x.structure_ends()
                .map(geom_core::Ends::pair)
                .is_some_and(|(lo, hi)| lo <= s && s <= hi)
        });
    encloses
        && [d.x, d.y, d.z].into_iter().all(|c| {
            match geom_core::k_stats::decide_flagged(PathCarryRead::StationStill, c, band, "F42") {
                Ok(Sign::Zero) => true,
                Ok(Sign::Positive | Sign::Negative) => false,
                // Not provably still: the station is re-minted from its
                // own tangent, the conservative branch, so the
                // escalation has nothing to refuse.
                Err(_) => false,
            }
        })
}

/// **The uniform shares of two or more stations along a path**:
/// station `i` sits at `i` of the `gaps` between them, `0` and `1`
/// exactly at the ends. The path's `f64` stations and the skin's v
/// parameters read the one value each ([`Share`]). Held as the count of
/// gaps, which is not zero: one station has no share of a path.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StationShares {
    gaps: NonZeroUsize,
}

impl StationShares {
    /// The shares of `stations` stations, `None` for fewer than two.
    fn of(stations: usize) -> Option<Self> {
        NonZeroUsize::new(stations.checked_sub(1)?).map(|gaps| Self { gaps })
    }

    /// How many stations there are.
    fn stations(self) -> usize {
        self.gaps.get() + 1
    }

    fn iter(self) -> impl Iterator<Item = Share> {
        (0..=self.gaps.get()).map(move |i| Share::of(i, self.gaps.get()))
    }
}

/// The two path decisions that normalize a vector: the fold-back is
/// a turn's margin, not a direction, so it has no arm here.
#[derive(Clone, Copy)]
enum PathDirection {
    Tangent,
    Chord,
    Roll,
}

/// A path direction's refusal at `station`: a vector with no direction
/// refuses as its decision's own arm, and an undecided one names it.
fn direction_refusal(e: UnitVec3Error, station: usize, which: PathDirection) -> SkinError {
    match (e, which) {
        (UnitVec3Error::Escalated(source), _) => SkinError::PathUndecided {
            station,
            which: match which {
                PathDirection::Tangent => PathDecision::Tangent,
                PathDirection::Chord => PathDecision::Chord,
                PathDirection::Roll => PathDecision::Roll,
            },
            source,
        },
        (_, PathDirection::Chord) => SkinError::PathStationsCoincide { station },
        // `rᵢ = Cᵢ·r₀` with `r₀ ⊥ t₀` and `Cᵢ` carrying `t₀` onto `tᵢ`,
        // so the reference stands off the tangent to rounding: only a
        // carry defect reaches this arm (its text ends as one).
        (_, PathDirection::Roll) => SkinError::PathRollAlongTangent { station },
        (_, PathDirection::Tangent) => SkinError::PathTangentVanishes { station },
    }
}

/// The rigid section planes of a §10.4 path sweep: `plane` carried
/// along `path` to each of `stations` uniform shares of its parameter
/// (`crates/sweep/README.md` `[sweep.frame]`). The body assembly
/// ([`crate::sweep_body`]) and [`sweep_geometry`] place their stations
/// here.
///
/// # Errors
///
/// [`SkinError::TooFewSections`] for `stations < 2`,
/// [`SkinError::Band`] for a tolerance with no band,
/// [`SkinError::PathTangentVanishes`] naming the station whose
/// tangent vanishes, [`SkinError::PathStationsCoincide`] the station
/// that coincides with the one before it, [`SkinError::PathFoldsBack`]
/// the station the path folds back into,
/// [`SkinError::PathUndecided`] naming the station and decision that
/// could not be taken, and [`SkinError::StationNotFinite`] for a
/// station whose placement overflows.
pub fn sweep_places<T: Decide>(
    plane: SketchPlane<T>,
    path: &NurbsCurve3<f64>,
    stations: usize,
    tol: Tol,
) -> Result<Vec<SketchPlane<T>>, SkinError> {
    PathCarry::of(path, stations, tol)?.place(plane)
}

#[cfg(test)]
mod ending_tests {
    use super::*;

    /// **What the skin built ends at the skin's door, decided on the
    /// payload**: a value the scalar leaves no point or undecided ends in
    /// the lever the loft's user holds, the scalar; a weight the format's
    /// range lost, or the kernel's own interpolation, in the last resort;
    /// an edit no valid section reaches in the defect ending; and none
    /// passes the payload's caller recourse on.
    #[test]
    fn a_refusal_of_what_the_skin_built_ends_on_its_payload() {
        let no_point = SplineError::CarrierWeightNotAPoint { index: 1 };
        let other = SplineError::DomainInvalid { lo: 1.0, hi: 0.0 };
        let rows = [
            (
                SkinError::Structure(Built::new(no_point.clone())),
                POINT_SCALAR_LEVER,
            ),
            (
                SkinError::Structure(Built::new(other)),
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                SkinError::KnotAlgebra(Built::new(KnotAlgebraError::Structure(no_point))),
                POINT_SCALAR_LEVER,
            ),
            (
                SkinError::KnotAlgebra(Built::new(KnotAlgebraError::KnotNotPresent { u: 0.5 })),
                KERNEL_DEFECT_ENDING,
            ),
            (
                SkinError::KnotAlgebra(Built::new(KnotAlgebraError::WeightCollapse { index: 1 })),
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                SkinError::KnotAlgebra(Built::new(KnotAlgebraError::UnboundedAtEnclosure {
                    index: 1,
                })),
                POINT_SCALAR_LEVER,
            ),
            (
                SkinError::Fit(Built::new(FitError::TooFewPoints { have: 1, need: 2 })),
                KERNEL_LIMIT_RECOURSE,
            ),
        ];
        for (refusal, ending) in &rows {
            let text = refusal.to_string();
            assert!(text.ends_with(ending), "the door's ending: {text}");
            assert_eq!(
                test_utils::refusal::recourse_markers(&text),
                1,
                "one repair, the door's: {text}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod still_step_tests {
    use super::*;

    /// **A still step whose tangents differ only in a zero's sign keeps
    /// its predecessor's reference, bit for bit**: an oblique straight
    /// path whose first span rises by the least subnormal in z, so the
    /// tangent read there is `(a, b, −0)` and on the second span
    /// `(a, b, +0)`. The step between them is one direction exactly
    /// ([`UnitVec3::is_exactly`]: `+0` and `−0` agree), so it is the
    /// identity with no rounding and every station's reference is the
    /// start's. *Breaks if* the still test is bitwise, as on main: the
    /// pair then takes the two half turns about the oblique tangent and
    /// the least turn, and the reference moves by a few ulps.
    #[test]
    fn a_still_step_across_a_signed_zero_keeps_its_reference_bits() {
        let tiny = -f64::from_bits(1);
        let path = NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 2.0], 1)
                .expect("a knot vector"),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(2.0, 3.0, tiny),
                Point3::new(4.0, 6.0, tiny),
            ],
            vec![1.0; 3],
        )
        .expect("a path");
        let carry = PathCarry::of(&path, 3, Tol::witness()).expect("the carry");
        let bits = |v: Vec3<f64>| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()];
        let s = &carry.stations;
        assert_eq!(
            [s[0].tangent.z.to_bits(), s[1].tangent.z.to_bits()],
            [(-0.0_f64).to_bits(), 0.0_f64.to_bits()],
            "the fixture's tangents differ only in z's sign"
        );
        for (i, st) in s.iter().enumerate() {
            assert_eq!(
                bits(st.reference),
                bits(s[0].reference),
                "station {i}'s reference is the start's"
            );
        }
    }
}

// ---------------------------------------------------------------------
// PROBE (lathe/loft-probe): throwaway, never merges.
// ---------------------------------------------------------------------

/// The form the walls are written in: `0` today's; `1` B's quartic,
/// homogeneous skin, one wall; `2` the point skin over one weight, one
/// wall (degree 2n+1); `3` the point skin, cut at each joint (2n);
/// `100 + d` today's raised to u-degree `d` by plain elevation; `200 + d`
/// form 2 with its common weight multiplied by more arcs' weight
/// quadratics over all of `u`, to degree `d` (odd).
pub static LOFT_PROBE_FORM: core::sync::atomic::AtomicUsize =
    core::sync::atomic::AtomicUsize::new(0);

/// Bernstein product.
pub fn probe_bern_mul<T: Real>(a: &[T], b: &[T]) -> Vec<T> {
    let (p, q) = (a.len() - 1, b.len() - 1);
    let binom = |n: usize, k: usize| -> f64 {
        (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64)
    };
    (0..=p + q)
        .map(|k| {
            let mut acc = T::zero();
            for i in k.saturating_sub(q)..=k.min(p) {
                acc = acc
                    + a[i]
                        * b[k - i]
                        * T::from_f64(binom(p, i) * binom(q, k - i) / binom(p + q, k));
            }
            acc
        })
        .collect()
}

#[allow(clippy::too_many_lines)]
fn probe_form<T: SpanLocate>(strip: &[NurbsCurve3<T>]) -> Result<Vec<NurbsCurve3<T>>, SkinError> {
    let form = LOFT_PROBE_FORM.load(core::sync::atomic::Ordering::Relaxed);
    let f = |x: T| x.value_channel();
    if form == 0 || strip[0].degree() != 2 {
        return Ok(strip.to_vec());
    }
    let near = |a: &[Vec<T>], b: &[Vec<T>]| {
        a.iter()
            .flatten()
            .zip(b.iter().flatten())
            .all(|(x, y)| (f(*x) - f(*y)).abs() < 1e-13)
    };
    let runs: Vec<(T, usize)> = strip[0].knot_values().runs().collect();
    let spans = runs.len() - 1;
    assert!(
        runs[1..spans].iter().all(|r| r.1 == 2),
        "PROBE: a compatible strip's joints are double"
    );
    // Weights per section, per span, quadratic.
    let ws: Vec<Vec<Vec<T>>> = strip
        .iter()
        .map(|c| {
            (0..spans)
                .map(|i| c.weights()[2 * i..=2 * i + 2].to_vec())
                .collect()
        })
        .collect();
    let ones = vec![vec![T::one(); 3]; spans];
    let mut distinct: Vec<Vec<Vec<T>>> = Vec::new();
    let which: Vec<Option<usize>> = ws
        .iter()
        .map(|w| {
            if near(w, &ones) {
                return None;
            }
            Some(distinct.iter().position(|d| near(d, w)).unwrap_or_else(|| {
                distinct.push(w.clone());
                distinct.len() - 1
            }))
        })
        .collect();
    if distinct.is_empty() {
        return Ok(strip.to_vec());
    }
    if (100..200).contains(&form) {
        return strip
            .iter()
            .map(|c| {
                c.elevate_degree(form - 100 - 2)
                    .map_err(|e| SkinError::KnotAlgebra(Built::new(e)))
            })
            .collect();
    }
    let lens: Vec<T> = runs.windows(2).map(|r| r[1].0 - r[0].0).collect();
    if form >= 300 {
        return probe_fit(strip, form - 300);
    }
    // Each section's multiplier per span, then the weights to divide by.
    let n = distinct.len();
    let product = |i: usize, skip: Option<usize>| {
        distinct
            .iter()
            .enumerate()
            .filter(|(d, _)| Some(*d) != skip)
            .fold(vec![T::one()], |acc, (_, d)| probe_bern_mul(&acc, &d[i]))
    };
    let mut extra: Vec<Vec<T>> = vec![vec![T::one()]; spans];
    let point = form != 1;
    if point && form != 3 && spans > 1 {
        // e: linear per span, 1 at both ends, making e W C1.
        let w: Vec<Vec<T>> = (0..spans).map(|i| product(i, None)).collect();
        let deg = T::integer(2 * n);
        let m = spans - 1;
        let (mut a, mut b, mut c, mut r) = (vec![], vec![], vec![], vec![]);
        for j in 0..m {
            let (hl, hr) = (lens[j], lens[j + 1]);
            let at = w[j][2 * n];
            let dl = deg * (at - w[j][2 * n - 1]) / hl;
            let dr = deg * (w[j + 1][1] - at) / hr;
            a.push(-(at / hl));
            c.push(-(at / hr));
            b.push(at / hl + at / hr + dl - dr);
            r.push(T::zero());
        }
        r[0] = r[0] - a[0];
        r[m - 1] = r[m - 1] - c[m - 1];
        for j in 1..m {
            let k = a[j] / b[j - 1];
            b[j] = b[j] - k * c[j - 1];
            r[j] = r[j] - k * r[j - 1];
        }
        let mut e = vec![T::one(); spans + 1];
        for j in (0..m).rev() {
            let up = if j + 1 == m {
                T::zero()
            } else {
                c[j] * e[j + 2]
            };
            e[j + 1] = (r[j] - up) / b[j];
        }
        for i in 0..spans {
            extra[i] = vec![e[i], e[i + 1]];
        }
    }
    if form >= 200 {
        let base = 2 * n + usize::from(spans > 1);
        assert!(
            form - 200 >= base && (form - 200 - base) % 2 == 0,
            "PROBE: degree {form} on base {base}"
        );
        for q in 0..(form - 200 - base) / 2 {
            let k = T::from_f64(2.0 * (0.28 - 0.03 * q as f64).max(0.02));
            let polar = |x: T, y: T| T::one() - k * ((x + y) * T::from_f64(0.5) - x * y);
            for i in 0..spans {
                let (x, y) = (runs[i].0, runs[i + 1].0);
                extra[i] = probe_bern_mul(&extra[i], &[polar(x, x), polar(x, y), polar(y, y)]);
            }
        }
    }
    let keep = form == 3;
    let common: Vec<Vec<T>> = (0..spans)
        .map(|i| probe_bern_mul(&product(i, None), &extra[i]))
        .collect();
    strip
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let (mut control, mut weights) = (Vec::new(), Vec::new());
            let mut degree = 0;
            for i in 0..spans {
                let own = &ws[k][i];
                let factor = if point {
                    probe_bern_mul(&product(i, which[k]), &extra[i])
                } else {
                    own.iter().map(|w| T::from_f64(2.0) - *w).collect()
                };
                // A section of unit weight stays quadratic: the product
                // over every distinct weight is its factor.
                let hom = |g: &dyn Fn(Point3<T>) -> T| -> Vec<T> {
                    let q: Vec<T> = (0..3).map(|a| g(c.control()[2 * i + a]) * own[a]).collect();
                    probe_bern_mul(&factor, &q)
                };
                let (mut x, mut y, mut z) = (hom(&|p| p.x), hom(&|p| p.y), hom(&|p| p.z));
                let mut w = if point {
                    common[i].clone()
                } else {
                    hom(&|_| T::one())
                };
                if point && which[k].is_none() {
                    // factor already holds every weight; q is degree 2, so
                    // take it at its polynomial degree 1 when it is a line.
                    let (a, b) = (c.control()[2 * i], c.control()[2 * i + 2]);
                    let line = |g: &dyn Fn(Point3<T>) -> T| probe_bern_mul(&factor, &[g(a), g(b)]);
                    let up = |v: Vec<T>| probe_bern_mul(&v, &[T::one(), T::one()]);
                    (x, y, z) = (line(&|p| p.x), line(&|p| p.y), line(&|p| p.z));
                    // One degree over the common weight: raise the weight
                    // is not allowed, so this case raises the whole strip.
                    let _ = up;
                    w = common[i].clone();
                    assert!(
                        x.len() == w.len(),
                        "PROBE: a line among arcs is not handled"
                    );
                }
                degree = w.len() - 1;
                let first = usize::from(i > 0); // the joint is span i-1's last, or dropped
                let last = if i + 1 < spans && !keep {
                    degree - 1
                } else {
                    degree
                };
                for a in first..=last {
                    control.push(Point3::new(x[a] / w[a], y[a] / w[a], z[a] / w[a]));
                    weights.push(w[a]);
                }
            }
            let mult = |m: usize| NonZeroUsize::new(m).unwrap_or(NonZeroUsize::MIN);
            let last = runs.len() - 1;
            let kn = runs
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    (
                        r.0,
                        mult(if i == 0 || i == last {
                            degree + 1
                        } else if keep {
                            degree
                        } else {
                            degree - 1
                        }),
                    )
                })
                .collect();
            NurbsCurve3::new(Knots::new(kn, degree).map_err(built)?, control, weights)
                .map_err(built)
        })
        .collect()
}

/// PROBE: form `300 + d`. Each section's arcs, at the point skin's own
/// `u`, as ONE polynomial spline of degree `d` (3, 5 or 7): the Hermite
/// interpolant on `N` equal pieces per sub-arc, joined at multiplicity
/// `d - 1` (C1). `N` is the least whose error, sampled at 17 places a
/// piece in every section, is within `LOFT_PROBE_FIT` (default 0.25) of
/// eps. The ends are exact, so the seam columns are the point skin's own.
fn probe_fit<T: SpanLocate>(
    strip: &[NurbsCurve3<T>],
    d: usize,
) -> Result<Vec<NurbsCurve3<T>>, SkinError> {
    assert!(
        matches!(d, 3 | 5 | 7),
        "PROBE: a fit is of degree 3, 5 or 7"
    );
    let env = |k: &str, or: f64| {
        std::env::var(k)
            .ok()
            .and_then(|x| x.parse::<f64>().ok())
            .unwrap_or(or)
    };
    let bound = env("CAD_TOLERANCE_EPS", 1e-9) * env("LOFT_PROBE_FIT", 0.25);
    let f = |x: T| x.value_channel();
    let runs: Vec<(T, usize)> = strip[0].knot_values().runs().collect();
    let spans = runs.len() - 1;
    // S, S', S'' of a rational quadratic at s in [0, 1].
    type V = [f64; 3];
    let arcs: Vec<Vec<([V; 3], [f64; 3])>> = strip
        .iter()
        .map(|c| {
            (0..spans)
                .map(|i| {
                    (
                        core::array::from_fn(|a| {
                            let p = c.control()[2 * i + a];
                            [f(p.x), f(p.y), f(p.z)]
                        }),
                        core::array::from_fn(|a| f(c.weights()[2 * i + a])),
                    )
                })
                .collect()
        })
        .collect();
    let jet = |(p, w): &([V; 3], [f64; 3]), s: f64| -> [V; 4] {
        let (r, o) = (1.0 - s, p[0]);
        let b = [r * r, 2.0 * s * r, s * s];
        let b1 = [-2.0 * r, 2.0 * (r - s), 2.0 * s];
        let b2 = [2.0, -4.0, 2.0];
        let sum =
            |b: &[f64; 3], c: usize| (0..3).map(|a| b[a] * w[a] * (p[a][c] - o[c])).sum::<f64>();
        let sw = |b: &[f64; 3]| (0..3).map(|a| b[a] * w[a]).sum::<f64>();
        let (w0, w1, w2) = (sw(&b), sw(&b1), sw(&b2));
        let mut out = [[0.0; 3]; 4];
        for c in 0..3 {
            let v = sum(&b, c) / w0;
            let v1 = (sum(&b1, c) - v * w1) / w0;
            let v2 = (sum(&b2, c) - v * w2 - 2.0 * v1 * w1) / w0;
            let v3 = -(3.0 * v1 * w2 + 3.0 * v2 * w1) / w0;
            (out[0][c], out[1][c], out[2][c], out[3][c]) = (v + o[c], v1, v2, v3);
        }
        if s == 0.0 {
            out[0] = p[0];
        }
        if s == 1.0 {
            out[0] = p[2];
        }
        out
    };
    let bezier = |arc: &([V; 3], [f64; 3]), n: usize, k: usize| -> Vec<V> {
        let h = 1.0 / n as f64;
        let end = if k + 1 == n { 1.0 } else { (k + 1) as f64 * h };
        let (a, b) = (jet(arc, k as f64 * h), jet(arc, end));
        // The j-th difference at an end is h^j (d - j)!/d! of the j-th
        // derivative there.
        let side = |e: &[V; 4], sign: f64, i: usize| -> V {
            core::array::from_fn(|c| {
                let (mut acc, mut choose, mut scale) = (0.0, 1.0, 1.0);
                for j in 0..=i {
                    acc += choose * scale * e[j][c];
                    choose *= (i - j) as f64 / (j + 1) as f64;
                    scale *= sign * h / (d - j) as f64;
                }
                acc
            })
        };
        let r = (d - 1) / 2;
        (0..=r)
            .map(|i| side(&a, 1.0, i))
            .chain((0..=r).rev().map(|i| side(&b, -1.0, i)))
            .collect()
    };
    let error = |n: usize| -> f64 {
        let mut worst = 0.0f64;
        for arc in arcs.iter().flatten() {
            for k in 0..n {
                let net = bezier(arc, n, k);
                for j in 1..=17 {
                    let t = j as f64 / 18.0;
                    let mut q = net.clone();
                    for m in (1..q.len()).rev() {
                        for i in 0..m {
                            q[i] = core::array::from_fn(|c| q[i][c] + t * (q[i + 1][c] - q[i][c]));
                        }
                    }
                    let x = jet(arc, (k as f64 + t) / n as f64)[0];
                    let e = (0..3).map(|c| (x[c] - q[0][c]).powi(2)).sum::<f64>().sqrt();
                    worst = worst.max(e);
                }
            }
        }
        worst
    };
    let mut hi = 1;
    while error(hi) > bound {
        hi *= 2;
        assert!(hi <= 4096, "PROBE: no fit within {bound:e}");
    }
    let mut lo = hi / 2;
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if error(mid) > bound {
            lo = mid
        } else {
            hi = mid
        }
    }
    let n = hi;
    if std::env::var_os("LOFT_PROBE_SAY").is_some() {
        println!(
            "    fit degree {d}: {n} pieces per sub-arc x {spans} sub-arcs, sampled section error {:.2e}",
            error(n)
        );
    }
    let mult = |m: usize| NonZeroUsize::new(m).unwrap_or(NonZeroUsize::MIN);
    let mut kn = vec![(runs[0].0, mult(d + 1))];
    for i in 0..spans {
        for k in 1..=n {
            let last = i + 1 == spans && k == n;
            let at = if k == n {
                runs[i + 1].0
            } else {
                runs[i].0 + (runs[i + 1].0 - runs[i].0) * T::from_f64(k as f64 / n as f64)
            };
            kn.push((at, mult(if last { d + 1 } else { d - 1 })));
        }
    }
    arcs.iter()
        .map(|arcs| {
            let mut control = Vec::new();
            for (i, arc) in arcs.iter().enumerate() {
                for k in 0..n {
                    let net = bezier(arc, n, k);
                    let first = usize::from(i + k > 0);
                    let last = if i + 1 == spans && k + 1 == n {
                        d
                    } else {
                        d - 1
                    };
                    for p in &net[first..=last] {
                        control.push(Point3::new(
                            T::from_f64(p[0]),
                            T::from_f64(p[1]),
                            T::from_f64(p[2]),
                        ));
                    }
                }
            }
            let weights = vec![T::one(); control.len()];
            NurbsCurve3::new(Knots::new(kn.clone(), d).map_err(built)?, control, weights)
                .map_err(built)
        })
        .collect()
}
