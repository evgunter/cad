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
//! ([`SkinError::RowMotionUndecided`]), and so does a count of equal
//! weights that selects the kind of wall ([`SkinError::WallFormUndecided`]).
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
//! A wall holds an arc's weight `cos(Δ/2)` as the scalar does, an interval
//! at an enclosure scalar. Its knots are points at every scalar for now, so
//! an interior averaged knot wider than a point refuses at the carrier's
//! door (`SplineError::CarrierKnotNotAPoint`: the fit encloses over it, C6
//! S5c, and the wall's carrier refuses it until S5z). An arc's sweep structure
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
use std::borrow::Cow;
use std::sync::Arc;

use crate::strut::{LoftMatch, MatchError, RimPiece, Struts, cut_sections, resolve};
use crate::swept::{EllipseUnbuilt, SweptKind, SweptSeg, sketch_segment, swept_segments};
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

/// **The greatest degree around the section at which a wall is held
/// exactly** (`crates/sweep/README.md`, "What a loft's wall is"): the
/// highest at which the finish, a Boolean across a rim and the volume
/// after it reached their targets when last measured
/// (`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`).
/// Every loft body and path sweep reads it here, off its sections alone.
///
/// Past it a wall is still the interpolant of the sections' weighted
/// control points ([`one_weight_of`] answers `None`), which is another
/// surface between the sections, until the fit that is to stand there is
/// built (`work/lathe/the-fitted-wall-of-a-loft-past-the-readers-degree.md`).
// work-bound: unspendable — no loop: a degree, past which a wall is written another way
pub(crate) const EXACT_WALL_DEGREE: usize = 7;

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
    /// The segment is an ellipse arc, whose curve and wall are not built
    /// yet
    /// (`work/splinewall/extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment.md`):
    /// the profile may be valid.
    EllipseUnbuilt,
    /// The curve's spline refused validated construction.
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
            Self::EllipseUnbuilt => write!(f, "a segment {}", crate::swept::ELLIPSE_UNBUILT),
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
    /// A profile of several regions, or an island in a hole: a skin
    /// builds one region. Of a loft's sections, nothing says which region
    /// of one goes with which of the next. A station sweep's one profile
    /// leaves no such question, and there this is a limit
    /// (`work/newverbs/a-station-sweep-builds-one-region-of-several.md`).
    SeveralRegions {
        /// How many regions the profile holds.
        regions: usize,
    },
    /// One of the profile's segments does not convert to a curve.
    Segment(SegmentError),
}

impl core::fmt::Display for ProfileRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Invalid(e) => write!(f, "{e}"),
            Self::Empty => f.write_str(crate::EMPTY_PROFILE),
            Self::SeveralRegions { regions } => write!(
                f,
                "the profile bounds {regions} separate regions, and a skinned body is built of \
                 one region. Recourse: skin each region from a profile of its own"
            ),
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
/// across sections — counts, the match, the parameterization, the fit and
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
    /// The loft's match does not decide its walls.
    Match(MatchError),
    /// Two consecutive struts of the author's list share a point on both
    /// sections of a slab, one of them part way along a side, so they are
    /// one edge there. An edge that ends part way along a side is named by
    /// its strut, and this one would be both. Where both points are
    /// vertices the vertices name it, and it is built.
    StrutsShareASlab {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The wall: from strut `wall` to the next.
        wall: usize,
        /// The slab — the pair [`crate::loft::SlabPair`] names.
        slab: usize,
    },
    /// Section `section` gives a wall one corner, under a skin of
    /// v-degree 2 or more. The wall meant is known: a corner is one point
    /// at every `u` (`crates/sweep/README.md`, "What a loft's wall is").
    /// It is not built, since the skin interpolates weighted control
    /// points, and a corner has no weights of its own.
    CornerRimDegree {
        /// The loop, in canonical order (the outer first).
        loop_index: usize,
        /// The wall.
        wall: usize,
        /// The first section that gives it a corner.
        section: usize,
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
    /// Which of a wall's sections have arcs of one angle is not the same for
    /// every value they stand for, and it settles whether the wall
    /// interpolates the sections' points or, past the limit of degree, their
    /// weighted control points. Those are two surfaces, so the skin refuses
    /// rather than take one for all.
    WallFormUndecided,
    /// A wall's sections have arcs of more angles, all nearly one, than one
    /// exact surface holds. At plain numbers the angles are taken for one,
    /// within ε/2 of the definition. Where an angle carries a derivative or
    /// a symbol, a neighbour's carries another, so the exact surface is the
    /// only one, and its degree is past the greatest whose coefficients
    /// multiply exactly.
    WallAnglesPastExact {
        /// The greatest degree the exact surface can have.
        limit: usize,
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

/// `n` and its noun, `1 loop`, `4 vertices`.
pub(crate) fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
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

impl SkinError {
    /// **The same refusal, each loop it names at `at` of its canonical
    /// index**, as [`crate::ExtrudeError::renumbered`]. A wall is of one
    /// loop of every section, and `at` gives that loop one number.
    /// A match's refusal is left as it is: it says a loop of one
    /// section, which its reader looks up in that section's own profile
    /// ([`crate::MatchSite`]).
    #[must_use]
    pub fn renumbered(mut self, at: &dyn Fn(usize) -> usize) -> Self {
        match &mut self {
            Self::StrutsShareASlab { loop_index, .. }
            | Self::CornerRimDegree { loop_index, .. } => *loop_index = at(*loop_index),
            Self::TooFewSections { .. }
            | Self::Match(_)
            | Self::PlacementCount { .. }
            | Self::NotCompatible { .. }
            | Self::Section { .. }
            | Self::Profile(_)
            | Self::DomainNotUnit { .. }
            | Self::NoParameterStep { .. }
            | Self::BadDegree { .. }
            | Self::PathTangentVanishes { .. }
            | Self::PathStationsCoincide { .. }
            | Self::PathFoldsBack { .. }
            | Self::PathRollAlongTangent { .. }
            | Self::PathUndecided { .. }
            | Self::StationNotFinite { .. }
            | Self::Band(_)
            | Self::RowMotionUndecided { .. }
            | Self::WallFormUndecided
            | Self::WallAnglesPastExact { .. }
            | Self::ParametersInvalid { .. }
            | Self::Fit(_)
            | Self::KnotAlgebra(_)
            | Self::Structure(_) => {}
        }
        self
    }
}

impl core::fmt::Display for SkinError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooFewSections { have, need } => write!(
                f,
                "{have} sections were given and at least {need} are needed. Recourse: supply \
                 more sections"
            ),
            Self::Match(e) => write!(f, "{e}"),
            Self::StrutsShareASlab {
                loop_index,
                wall,
                slab,
            } => write!(
                f,
                "both struts of wall {} of loop {} between {} join the same two points, so it has no width there. \
                 Recourse: give the two struts different points on one of those sections, or \
                 write one strut in place of both",
                geom_core::ordinal(*wall),
                loop_index,
                crate::loft::SlabPair(*slab)
            ),
            Self::CornerRimDegree {
                loop_index,
                wall,
                section,
            } => write!(
                f,
                "section {} gives wall {} of loop {} one point and no side, and at \
                 v-degree 2 or more a wall through every section is not built from one. \
                 Recourse: loft at v-degree 1",
                geom_core::ordinal(*section),
                geom_core::ordinal(*wall),
                loop_index
            ),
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
            Self::WallFormUndecided => write!(
                f,
                "how many different angles the sections' arcs have along one wall is not decided \
                 over the values they stand for, and the wall's form depends on it. Recourse: \
                 narrow the range, or {POINT_SCALAR_LEVER}"
            ),
            Self::WallAnglesPastExact { limit } => write!(
                f,
                "the sections' arcs along one wall have too many angles, nearly but not \
                 exactly equal, for one surface of degree {limit} to hold them with their \
                 derivatives or symbols. Recourse: give the arcs that are meant to be alike one \
                 angle, or {POINT_SCALAR_LEVER}"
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

/// **A spline's C⁰ joints in one direction**: for each interior run of
/// multiplicity equal to the degree ([`Knots::crease_values`]), its
/// value on the value channel and the control index the spline
/// interpolates there (a run of multiplicity `p` starting at knot index
/// `i` passes through control `i − 1`). The skin's sub-arc joints, read
/// once for the loft's cut ([`crate::loft`]'s `sub_arc_walls`), the
/// stacking door's joint classes and the skin's pinned joints.
///
/// `knots` are a section curve's or a wall's: each section is continuous
/// ([`segment_curve`]) and the union keeps the greatest multiplicity any
/// of them has, so no run exceeds the degree.
pub(crate) fn crease_columns<T: SpanLocate>(knots: &Knots<T>) -> Vec<(f64, usize)> {
    let structure = knots.structure();
    let (p, mults) = (knots.degree(), structure.multiplicities());
    let values = knots
        .breakpoint_values()
        .unwrap_or_else(|| unreachable!("a carrier's knots are finite points: {knots:?}"));
    structure
        .crease_runs()
        .map(|r| {
            if mults[r] != p {
                unreachable!("a skin of continuous sections is continuous: {knots:?}")
            }
            (values[r], mults[..r].iter().sum::<usize>() - 1)
        })
        .collect()
}

/// One profile segment as a NURBS curve in WORLD space, exactly.
///
/// - **Line** → degree 1, two control points, unit weights: the start
///   and the stride's far end ([`geom_brep::SketchLine::eval`] at 1), gated on the
///   stride's length, with the segment's own affine parameter. A
///   profile's own walls take the side's two vertices instead
///   ([`stretch_curve`]): the stride's far end is a box at `Interval`
///   wherever its director is a chord's quotient, and a wall's net is
///   points where the profile's vertices are.
/// - **Arc** → the standard rational-quadratic circular representation
///   (Book §7.5 / A7.1), split into `⌈|θ| / ((π/2)(1+η))⌉` equal
///   sub-arcs, η = 1/16 (`geom_brep::MAX_SUB_ARC`), so every tangent-intersection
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
/// [`SegmentError::Structure`] if validated construction refuses.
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
        SketchSegment::Ellipse { .. } => Err(SegmentError::EllipseUnbuilt),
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
            let count = geom_brep::sub_arc_count;
            let m = count(lo);
            if count(hi) != m {
                #[allow(clippy::cast_precision_loss)]
                let at = m as f64 * geom_brep::MAX_SUB_ARC;
                return Err(undecided(ArcSweepDecision::SubArcCount, lo - at, hi - at));
            }
            let delta = theta / T::integer(m);
            let half = T::from_f64(0.5);
            // The weight `cos(Δ/2)` is held in `T`, an interval at an
            // enclosure scalar by rounding alone.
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
/// scalar the result enters through the carrier's door: a rational
/// section's refined weights are enclosures, and a polynomial one keeps
/// its unit weights exactly.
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

/// A section curve as Bernstein rows over a strip's spans, in the form
/// [`one_weight_of`] multiplies: the weighted coordinates and the weight.
struct Spans<T> {
    /// Per span, `x·w`, `y·w`, `z·w`.
    coords: Vec<[Vec<T>; 3]>,
    /// Per span, `w`; `None` for a section of one constant weight, whose
    /// `coords` are then its points.
    weights: Option<Vec<Vec<T>>>,
}

impl<T: SpanLocate> Spans<T> {
    /// The rows of `curve`, whose every interior knot has the degree's
    /// multiplicity, so its control net is its Bernstein net. `degree` is
    /// what the section's own curve was raised from: a line's points are
    /// read at degree 1, off its ends in each span, and a corner's one point
    /// at degree 0, whatever weights its row was written in.
    fn of(curve: &NurbsCurve3<T>, degree: usize) -> Self {
        let p = curve.degree();
        let spans = (curve.control().len() - 1) / p;
        let net = |i: usize| i * p..=(i + 1) * p;
        let w = curve.held_weights();
        let still = degree == 0 || w.iter().all(|&x| x.same_in_every_channel(w[0]));
        let along = |i: usize, f: &dyn Fn(&Point3<T>) -> T| -> Vec<T> {
            let row = &curve.control()[net(i)];
            if !still {
                return row.iter().zip(&w[net(i)]).map(|(q, &w)| f(q) * w).collect();
            }
            if degree == 0 {
                return vec![f(&row[0])];
            }
            if degree == 1 {
                return vec![f(&row[0]), f(&row[p])];
            }
            row.iter().map(f).collect()
        };
        Self {
            coords: (0..spans)
                .map(|i| [along(i, &|q| q.x), along(i, &|q| q.y), along(i, &|q| q.z)])
                .collect(),
            weights: (!still).then(|| (0..spans).map(|i| w[net(i)].to_vec()).collect()),
        }
    }
}

/// **Per section, the first whose weights are its own under `same`**, `None`
/// for a section of one constant weight.
///
/// A section's weights are its own by being its own, and no value is asked:
/// a weight held over a box is not known to be one number, so compared with
/// itself it is not known to be itself. Only another section's are compared.
/// So where two equal brackets are not known to hold one value (at plain
/// `Interval`; at `Sym` one symbol is one value), two sections of one angle
/// count as two: the surface is the same, at a degree two higher than at a
/// point.
///
/// `copies` says which sections hold a copy of one row, by the section that
/// each took it from: those are one with no value asked.
fn firsts_with<T: SpanLocate>(
    sections: &[Spans<T>],
    copies: &[usize],
    same: &dyn Fn(T, T) -> bool,
) -> Vec<Option<usize>> {
    sections
        .iter()
        .enumerate()
        .map(|(k, section)| {
            let own = section.weights.as_ref()?;
            let one = |j: usize| {
                sections[j].weights.as_ref().is_some_and(|theirs| {
                    let mut both = theirs.iter().flatten().zip(own.iter().flatten());
                    copies[j] == copies[k] || both.all(|(&p, &q)| same(p, q))
                })
            };
            Some((0..k).find(|&j| one(j)).unwrap_or(k))
        })
        .collect()
}

/// The sections of `firsts` that are the first with their weights.
fn distinct(firsts: &[Option<usize>]) -> Vec<usize> {
    let own = firsts.iter().enumerate();
    own.filter(|&(k, &d)| d == Some(k))
        .map(|(k, _)| k)
        .collect()
}

/// **Whether a strip is held over one weight**: `within` says it of how many
/// distinct weights its sections have. Past the limit the wall is another
/// surface, so the answer has to be one for every value the weights stand
/// for. They are counted twice, as many as there can be (two are one only
/// where they are known to be) and as few (two are apart only where their
/// brackets are), and where the two counts part the limit the strip refuses.
///
/// # Errors
///
/// [`SkinError::WallFormUndecided`].
fn one_form<T: SpanLocate>(
    sections: &[Spans<T>],
    copies: &[usize],
    within: &dyn Fn(usize) -> bool,
) -> Result<bool, SkinError> {
    let count = |same: &dyn Fn(T, T) -> bool| distinct(&firsts_with(sections, copies, same)).len();
    if within(count(&|a, b| {
        a.same_structure(b) || a.same_in_every_channel(b)
    })) {
        return Ok(true);
    }
    let may_be_one = |a: T, b: T| {
        let ends = |x: T| x.structure_ends().map(geom_core::Ends::pair);
        let (Some((a_lo, a_hi)), Some((b_lo, b_hi))) = (ends(a), ends(b)) else {
            return true;
        };
        a_lo <= b_hi && b_lo <= a_hi
    };
    if within(count(&may_be_one)) {
        return Err(SkinError::WallFormUndecided);
    }
    Ok(false)
}

/// **How far a section's error moves a skin**: per section `k`, a bound of
/// `|L_k(v)|` over the loft, `L_k` the interpolation's own basis (the skin is
/// `Σ L_k(v)·P_k(u)`), and how far a wall may lie from the one its sections
/// define.
struct Spread {
    reach: Vec<f64>,
    within: f64,
}

impl Spread {
    /// Over the parameters and knots that the skin interpolates at. `L_k` is
    /// the spline through 1 at section `k` and 0 at the others, and a spline
    /// is nowhere past its largest coefficient. A wall may take half of ε:
    /// its rims are certified within ε of the sections' own arcs, and other
    /// things are paid there too.
    ///
    /// # Errors
    ///
    /// The interpolation's own.
    fn of<T: SpanLocate>(
        params: &[T],
        v_degree: usize,
        stated: Option<&Knots<T>>,
        tol: Tol,
    ) -> Result<Self, SkinError> {
        let k = params.len();
        let one = |i: usize| (0..k).map(move |j| if i == j { T::one() } else { T::zero() });
        let rows: Vec<Vec<T>> = (0..k).map(|i| one(i).collect()).collect();
        let (_, basis) = match stated {
            Some(knots) => interpolate_columns_over(params, knots.clone(), &rows),
            None => interpolate_columns_in(params, v_degree, &rows),
        }
        .map_err(|e| SkinError::Fit(Built::new(e)))?;
        let reach = (0..k)
            .map(|i| {
                basis
                    .iter()
                    .map(|row| greatest(row[i].abs()))
                    .fold(0.0, f64::max)
            })
            .collect();
        Ok(Self {
            reach,
            within: 0.5 * tol.eps(),
        })
    }
}

/// The greatest value `x` stands for, `+∞` where it certifies none.
fn greatest<T: SpanLocate>(x: T) -> f64 {
    (x.structure_ends()).map_or(f64::INFINITY, geom_core::Ends::hi)
}

/// **[`one_weight_of`], and past the limit the fit that needs least**: sections
/// whose arcs are nearly of one angle written over one weight.
///
/// Up to the limit nothing is fitted, and the wall is exact. Past it, a
/// section's curve gives way to a neighbour's, turned and scaled onto its own
/// chord ([`onto_chord`]): it runs between the same two points, over the
/// neighbour's weights, and lies off the section by a distance that is
/// bounded over every span ([`apart`]). The wall lies off its definition by no
/// more than the sum of those, each times how far its section reaches
/// ([`Spread`]). The sections that cost least give way first, until the
/// degree is within the limit; where that sum passes what a wall may take,
/// the answer is `None`, as [`one_weight_of`]'s. So two angles that differ by a
/// rounding, as two computed from one outline do, build the wall that one
/// angle builds.
///
/// **Where a weight carries more than its value** (a derivative, a symbol)
/// the neighbour's would carry another, so there the wall is exact at the
/// degree it takes. It lies within the same distance of the `f64` one. Past
/// the degree that products are exact at there is none, and the weighted wall
/// that the caller would build for `None` is another surface than the `f64`
/// one, so the strip refuses.
///
/// **Two arcs of one angle at an enclosure scalar** are two brackets a
/// rounding wide that are not known to hold one value, which leaves the count
/// of angles open ([`one_form`]). Where the fit holds over the whole of both,
/// every member has the exact wall or one within the same distance of it, so
/// there too the wall is exact at the degree it takes.
///
/// # Errors
///
/// [`one_weight_of`]'s, and [`SkinError::WallAnglesPastExact`].
fn one_weight_within<T: SpanLocate>(
    strip: &[NurbsCurve3<T>],
    degrees: &[usize],
    limit: usize,
    spread: &Spread,
    held: SectionWeights,
) -> Result<Option<Vec<NurbsCurve3<T>>>, SkinError> {
    let copies = held.copies(strip.len());
    let past = one_weight_of(strip, degrees, limit, &copies);
    if !matches!(past, Ok(None) | Err(SkinError::WallFormUndecided)) {
        return past;
    }
    let Some(Fitted { rows, .. }) = fitted(strip, degrees, limit, spread, copies.clone())? else {
        return past;
    };
    let plain =
        |c: &NurbsCurve3<T>| (c.held_weights().iter()).all(|w| w.plain_constant().is_some());
    if strip.iter().all(plain) {
        return Ok(Some(rows));
    }
    let limit = geom_core::spline::pieces::BINOMIAL_EXACT_MAX;
    match one_weight_of(strip, degrees, limit, &copies)? {
        None => Err(SkinError::WallAnglesPastExact { limit }),
        exact => Ok(exact),
    }
}

/// A section that gives way: which, its curve over the neighbour's weights,
/// and how far that lies from its own.
type GaveWay<T> = (usize, NurbsCurve3<T>, f64);

/// A strip within the limit of degree, and how far a skin through its rows
/// can lie from one through the sections.
struct Fitted<T: Real> {
    rows: Vec<NurbsCurve3<T>>,
    /// A bound, read by the rows that hold it against what is measured.
    #[cfg_attr(not(test), allow(dead_code))]
    off: f64,
}

/// [`one_weight_within`]'s fit of a strip past the limit; `None` where it
/// would lie farther off than `spread` allows.
///
/// # Errors
///
/// [`one_weight_of`]'s.
fn fitted<T: SpanLocate>(
    strip: &[NurbsCurve3<T>],
    degrees: &[usize],
    limit: usize,
    spread: &Spread,
    copies: Vec<usize>,
) -> Result<Option<Fitted<T>>, SkinError> {
    let same = |a: &NurbsCurve3<T>, b: &NurbsCurve3<T>| {
        (a.held_weights().iter().zip(b.held_weights())).all(|(&x, &y)| x.same_structure(y))
    };
    let arc = |c: &NurbsCurve3<T>, d: usize| {
        d > 1
            && !c
                .held_weights()
                .iter()
                .all(|&w| w.same_structure(c.held_weights()[0]))
    };
    // Each section's stand-in, itself until it gives way.
    let mut stand: Vec<usize> = (0..strip.len())
        .map(|k| {
            (0..k)
                .find(|&j| copies[j] == copies[k] || same(&strip[j], &strip[k]))
                .unwrap_or(k)
        })
        .collect();
    let mut curves: Vec<NurbsCurve3<T>> = strip.to_vec();
    let mut moved = vec![0.0; strip.len()];
    loop {
        let firsts: Vec<usize> = (0..strip.len())
            .filter(|&k| stand[k] == k && arc(&strip[k], degrees[k]))
            .collect();
        // The weight `gone` that costs least to give up, for `to`'s.
        let mut best: Option<(f64, usize, Vec<GaveWay<T>>)> = None;
        for &gone in &firsts {
            for &to in firsts.iter().filter(|&&to| to != gone) {
                let moves: Option<Vec<_>> = (0..strip.len())
                    .filter(|&k| stand[k] == gone)
                    .map(|k| {
                        let near = onto_chord(&strip[to], &strip[k])?;
                        let off = apart(&strip[k], &near)?;
                        Some((k, near, off))
                    })
                    .collect();
                let Some(moves) = moves else { continue };
                let cost: f64 = (0..strip.len())
                    .map(|k| {
                        let off = moves.iter().find(|m| m.0 == k).map_or(moved[k], |m| m.2);
                        // An unmoved section costs nothing, however far it reaches.
                        if off > 0.0 {
                            off * spread.reach[k]
                        } else {
                            0.0
                        }
                    })
                    .sum();
                if best.as_ref().is_none_or(|b| cost < b.0) {
                    best = Some((cost, to, moves));
                }
            }
        }
        let Some((cost, to, moves)) = best else {
            return Ok(None);
        };
        if cost.is_nan() || cost > spread.within {
            return Ok(None);
        }
        for (k, near, off) in moves {
            (stand[k], curves[k], moved[k]) = (to, near, off);
        }
        match one_weight_of(&curves, degrees, limit, &stand) {
            Ok(Some(rows)) => return Ok(Some(Fitted { rows, off: cost })),
            // More angles than the limit holds, or that may be: one more
            // gives way.
            Ok(None) | Err(SkinError::WallFormUndecided) => {}
            Err(refused) => return Err(refused),
        }
    }
}

/// `arc` turned and scaled onto the chord of `onto`, over its own weights:
/// the ends are `onto`'s, stored. `None` where either has no chord, or runs
/// straight along it.
fn onto_chord<T: SpanLocate>(
    arc: &NurbsCurve3<T>,
    onto: &NurbsCurve3<T>,
) -> Option<NurbsCurve3<T>> {
    let last = arc.control().len() - 1;
    let from_chord = |c: &NurbsCurve3<T>| {
        let start = c.control()[0];
        let chord = c.control()[last] - start;
        chord
            .norm_squared()
            .structure_positive()
            .then_some((start, chord))
    };
    let ((a, along), (b, chord)) = (from_chord(arc)?, from_chord(onto)?);
    let square = |c: &NurbsCurve3<T>, i: usize, start: Point3<T>, chord: Vec3<T>| {
        let v = c.control()[i] - start;
        v - chord * (v.dot(chord) / chord.norm_squared())
    };
    // The direction square to the chord is read off the control point that
    // stands farthest from it, the same one of both.
    let far = (1..last).max_by(|&i, &j| {
        let height = |i| greatest(square(arc, i, a, along).norm_squared());
        height(i).total_cmp(&height(j))
    })?;
    let (up, over) = (square(arc, far, a, along), square(onto, far, b, chord));
    if !(up.norm_squared().structure_positive() && over.norm_squared().structure_positive()) {
        return None;
    }
    let scale = chord.norm() / along.norm();
    let (up, over) = (up.normalize(), over.normalize() * scale);
    let mut control: Vec<Point3<T>> = (arc.control().iter())
        .map(|&q| {
            let v = q - a;
            b + chord * (v.dot(along) / along.norm_squared()) + over * v.dot(up)
        })
        .collect();
    (control[0], control[last]) = (onto.control()[0], onto.control()[last]);
    NurbsCurve3::new(
        onto.knot_values().clone(),
        control,
        arc.held_weights().to_vec(),
    )
    .ok()
}

/// **A bound of the distance between two compatible curves at one
/// parameter**, over the whole of them: on each span the difference is a
/// quotient of polynomials, and is nowhere past the largest quotient of their
/// Bernstein coefficients.
fn apart<T: SpanLocate>(one: &NurbsCurve3<T>, other: &NurbsCurve3<T>) -> Option<f64> {
    let p = one.degree();
    let origin = one.control()[0];
    let spans = (one.control().len() - 1) / p;
    let rows = |c: &NurbsCurve3<T>, i: usize| -> ([Vec<T>; 3], Vec<T>) {
        let net = i * p..=(i + 1) * p;
        let w = c.held_weights()[net.clone()].to_vec();
        let along = |f: &dyn Fn(Vec3<T>) -> T| -> Vec<T> {
            (c.control()[net.clone()].iter().zip(&w))
                .map(|(&q, &w)| f(q - origin) * w)
                .collect()
        };
        ([along(&|v| v.x), along(&|v| v.y), along(&|v| v.z)], w)
    };
    let mut worst = 0.0_f64;
    for i in 0..spans {
        let ((a, u), (b, v)) = (rows(one, i), rows(other, i));
        let below = times(&u, &v);
        let off: [Vec<T>; 3] = core::array::from_fn(|c| {
            (times(&a[c], &v).into_iter().zip(times(&b[c], &u)))
                .map(|(x, y)| x - y)
                .collect()
        });
        for (j, &e) in below.iter().enumerate() {
            let d = Vec3::new(off[0][j], off[1][j], off[2][j]);
            worst = worst.max(greatest(d.norm() / e));
        }
    }
    worst.is_finite().then_some(worst)
}

/// The Bernstein product, at degrees far below the ceiling its door has.
fn times<T: Real>(x: &[T], y: &[T]) -> Vec<T> {
    geom_core::spline::derivative::row_product(x, y).unwrap_or_else(|| {
        unreachable!(
            "a strip's product of degree {} is read",
            x.len() + y.len() - 2
        )
    })
}

/// **The factor that takes a strip's joints out of its knots**: `e`,
/// linear on each span (its two end values), 1 at both ends of the strip,
/// with `e·w` of one derivative on both sides of every joint. `weight` is
/// `w`'s row over each span, `lens` the spans' lengths.
///
/// At each joint the two one-sided derivatives of `e·w` agree: a
/// tridiagonal system in `e`'s joint values. An arc's weight falls into
/// each of its pieces from both ends, so `w′₋ − w′₊ > 0` at its joints, the
/// system is an M-matrix with a positive right-hand side, and every joint
/// value is positive and at most 1.
fn joint_factor<T: Real>(weight: &[Vec<T>], lens: &[T]) -> Vec<[T; 2]> {
    let joints = weight.len() - 1;
    let n = T::integer(weight[0].len() - 1);
    // Row `j`: `−a·e₍ⱼ₋₁₎ + b·eⱼ − c·e₍ⱼ₊₁₎ = 0`, eliminated forward to
    // `eⱼ = up[j]·e₍ⱼ₊₁₎ + rhs[j]`, with `e₀ = 1`.
    let (mut up, mut rhs): (Vec<T>, Vec<T>) = (Vec::new(), Vec::new());
    for j in 0..joints {
        let (left, right) = (&weight[j], &weight[j + 1]);
        let at = right[0];
        let (a, c) = (at / lens[j], at / lens[j + 1]);
        let before = (at - left[left.len() - 2]) * n / lens[j];
        let after = (right[1] - at) * n / lens[j + 1];
        let b = a + c + (before - after);
        let (prev_up, prev_rhs) = match j {
            0 => (T::zero(), T::one()),
            _ => (up[j - 1], rhs[j - 1]),
        };
        let pivot = b - a * prev_up;
        up.push(c / pivot);
        rhs.push(a * prev_rhs / pivot);
    }
    let mut ends = vec![T::one(); weight.len() + 1];
    for j in (0..joints).rev() {
        ends[j + 1] = up[j] * ends[j + 2] + rhs[j];
    }
    ends.windows(2).map(|e| [e[0], e[1]]).collect()
}

/// **A strip's sections over one weight**: the same curves at the same
/// parameters, every one with the weights of every other, so that a skin
/// through them interpolates their points and nothing about how each is
/// written (`crates/sweep/README.md`, "What a loft's wall is"). `strip` is
/// the compatible curves of one segment, a line or an arc in each
/// section, and `degrees` each section's degree before they were made
/// compatible. `None` where that form's degree around the section passes
/// `limit` ([`EXACT_WALL_DEGREE`] for a body's wall). `copies` is which
/// sections are known to hold one row of weights ([`SectionWeights::copies`]).
///
/// The one weight is `W = e·∏ w`, the product of the strip's distinct
/// weights, and section `k`'s net is `P_k·W`, a polynomial, since `W` holds
/// its own `w_k` as a factor. `e` ([`joint_factor`]) makes `W` smooth at
/// the joints between an arc's pieces. A section's points are smooth there
/// already, at one speed on both sides (its pieces are equal), so the
/// joints leave the knots: what is left of each is C¹, and the wall is not
/// cut there. The degree is two for each distinct weight, one more where
/// the strip has a joint, and one more where a line runs beside an arc.
///
/// **A strip that needs none of it is returned as it is**: lines alone, or
/// arcs of one weight and one piece in every section. A skin through equal
/// weights interpolates the points already.
///
/// **Whether two weights are one is economy and not a decision**: taking
/// equal ones for distinct gives the same surface at a higher degree. So
/// they are one only where they are the same value in every channel
/// ([`SpanLocate::same_in_every_channel`]), with no tolerance: sections
/// whose weights agree here and part as a variable moves have no common
/// form at the lower degree that holds their derivatives. The limit is
/// another matter, since past it the wall is another surface: it is read on
/// the value channel, and refused where that leaves it open ([`one_form`]),
/// so every scalar builds the same kind of wall.
///
/// # Errors
///
/// [`SkinError::Structure`] where a curve rebuilt over the weight is refused,
/// and [`SkinError::WallFormUndecided`] ([`one_form`]).
fn one_weight_of<T: SpanLocate>(
    strip: &[NurbsCurve3<T>],
    degrees: &[usize],
    limit: usize,
    copies: &[usize],
) -> Result<Option<Vec<NurbsCurve3<T>>>, SkinError> {
    let p = strip[0].degree();
    let runs: Vec<(T, usize)> = strip[0].knot_values().runs().collect();
    let last = runs.len() - 1;
    if !runs[1..last].iter().all(|r| r.1 == p) {
        unreachable!("a strip of lines and arcs joins at knots of its whole degree");
    }
    let sections: Vec<Spans<T>> = strip
        .iter()
        .zip(degrees)
        .map(|(c, &d)| Spans::of(c, d))
        .collect();
    let spans = last;
    // The degree the sections of one constant weight add over the common
    // weight: their points' own.
    let still = sections
        .iter()
        .filter(|s| s.weights.is_none())
        .map(|s| s.coords[0][0].len() - 1)
        .max()
        .unwrap_or(0);
    let firsts = firsts_with(&sections, copies, &|a, b| a.same_in_every_channel(b));
    let own = distinct(&firsts);
    if own.is_empty() || (own.len() == 1 && spans == 1 && still == 0) {
        return Ok(Some(strip.to_vec()));
    }
    let within = |count: usize| p * count + usize::from(spans > 1) + still <= limit;
    if !one_form(&sections, copies, &within)? {
        return Ok(None);
    }
    let product = |span: usize, but: Option<usize>| {
        own.iter()
            .filter(|&&d| Some(d) != but)
            .filter_map(|&d| sections[d].weights.as_ref())
            .fold(vec![T::one()], |acc, w| times(&acc, &w[span]))
    };
    let whole: Vec<Vec<T>> = (0..spans).map(|i| product(i, None)).collect();
    let lens: Vec<T> = runs.windows(2).map(|r| r[1].0 - r[0].0).collect();
    // What every section's row is multiplied by beside the weights: the
    // joints' factor, and a raise by a line's degree.
    let extra: Vec<Vec<T>> = if spans > 1 {
        joint_factor(&whole, &lens)
            .into_iter()
            .map(Vec::from)
            .collect()
    } else {
        vec![vec![T::one()]]
    };
    let raised = vec![T::one(); still + 1];
    let common: Vec<Vec<T>> = (0..spans)
        .map(|i| times(&times(&whole[i], &extra[i]), &raised))
        .collect();
    let degree = common[0].len() - 1;
    let mult = |m: usize| NonZeroUsize::new(m).unwrap_or(NonZeroUsize::MIN);
    let knots: Vec<(T, NonZeroUsize)> = runs
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let end = i == 0 || i == last;
            (r.0, mult(if end { degree + 1 } else { degree - 1 }))
        })
        .collect();
    // A joint's own coefficient is the mean of its neighbours that the
    // knot of one less multiplicity states, so it leaves the net.
    let kept = |i: usize| usize::from(i > 0)..=degree - usize::from(i + 1 < spans);
    let weight_row: Vec<T> = (0..spans)
        .flat_map(|i| common[i][kept(i)].to_vec())
        .collect();
    sections
        .iter()
        .zip(&firsts)
        .map(|(section, &at)| {
            let mut control = Vec::with_capacity(weight_row.len());
            for i in 0..spans {
                // The weights this section does not hold itself, and for an
                // arc the raise a line's points do for themselves.
                let mut factor = times(&product(i, at), &extra[i]);
                let own_degree = section.coords[i][0].len() - 1;
                let short = degree + 1 - factor.len() - own_degree;
                factor = times(&factor, &vec![T::one(); short + 1]);
                let [x, y, z] = section.coords[i].each_ref().map(|row| times(&factor, row));
                // A corner is its one point at every control, as it is
                // stored: the two products of the weights part by a
                // rounding, and a row that is not one point bit for bit
                // is no collapsed side of the wall.
                let corner = (own_degree == 0).then(|| {
                    let [x, y, z] = section.coords[i].each_ref().map(|row| row[0]);
                    Point3::new(x, y, z)
                });
                for a in kept(i) {
                    let w = common[i][a];
                    control
                        .push(corner.unwrap_or_else(|| Point3::new(x[a] / w, y[a] / w, z[a] / w)));
                }
            }
            let knots = Knots::new(knots.clone(), degree).map_err(built)?;
            NurbsCurve3::new(knots, control, weight_row.clone()).map_err(built)
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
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
/// own bits — its weights as numbers ([`SpanLocate::point_value`]): C6
/// structure selection about what the caller handed in, never a
/// predicate, never a tolerance. The
/// output weights of a constant-weight row are section 0's weight for
/// that row (the constant `1` for an integral row), and never a solved
/// value but at `Sym` over a dual whose weight moves, where a value is the
/// one its node writes ([`SpanLocate::moving_as`]). No build runs there:
/// a symbol takes no seed.
///
/// The constancy is of the weights' values, and at a dual one section's
/// weight may move where another's does not. The row then has the lane's
/// values and the tangent of its homogeneous solve: its points and its
/// weight channel are rational at every other value of the parameter. The
/// tangent is divided by an enclosure of the solved weight where the value
/// is not, so over a box it is wider than the value, and unbounded where
/// that enclosure reaches zero.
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
    skin_with(sections, v_degree, &params, None, SectionWeights::Each)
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
    skin_with(sections, v_degree, params, None, SectionWeights::Each)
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

/// **What the sections of a wall hold of each other's weights**, by how
/// they were made. Two sections' equal enclosures do not say that they are
/// one weight, and a wall whose sections are known to hold one row says so
/// itself ([`NurbsSurface::over_one_column`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SectionWeights {
    /// Every section holds a copy of one row: a path sweep's one profile on
    /// its stations, or a side beside corners, whose rows take the side's
    /// ([`row`]).
    OneRow,
    /// Each section's weights were computed from its own profile. Where they
    /// are numbers they are compared.
    Each,
}

impl SectionWeights {
    /// What the rims of one strip hold: `self`, or one row where at most one
    /// of them is a side.
    fn of<T: Real>(self, rims: &[RimCurve<T>]) -> Self {
        if rims.iter().filter_map(RimCurve::side).nth(1).is_none() {
            Self::OneRow
        } else {
            self
        }
    }

    /// Which section's weights each of `count` sections holds a copy of.
    fn copies(self, count: usize) -> Vec<usize> {
        match self {
            Self::OneRow => vec![0; count],
            Self::Each => (0..count).collect(),
        }
    }
}

/// What `rows` hold of each other's weights: one row where they were written
/// over one (`written`, [`one_weight_of`]), and otherwise `held`. Lines alone
/// come back as they were, each with weights of its own that are numbers.
fn held_weights_of<T: SpanLocate>(
    rows: &[NurbsCurve3<T>],
    written: bool,
    held: SectionWeights,
) -> SectionWeights {
    let even = |c: &NurbsCurve3<T>| {
        let w = c.held_weights();
        w.iter().all(|&x| x.same_in_every_channel(w[0]))
    };
    if written && !rows.iter().all(even) {
        SectionWeights::OneRow
    } else {
        held
    }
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
    held: SectionWeights,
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
    // Per row: `Some(c)` for a constant-weight row (see the docs). Weights
    // that are not numbers are one where they are one value in every
    // channel, which equal brackets are not shown to be; a row not shown
    // constant is solved with its weights.
    let one_row = held == SectionWeights::OneRow;
    let constant: Vec<Option<T>> = (0..n)
        .map(|i| {
            let first = sections[0].held_weights()[i];
            if one_row {
                return Some(first);
            }
            let ws: Option<Vec<f64>> = sections
                .iter()
                .map(|s| s.held_weights()[i].point_value())
                .collect();
            let Some(ws) = ws else {
                return sections
                    .iter()
                    .all(|s| first.same_in_every_channel(s.held_weights()[i]))
                    .then_some(first);
            };
            geom_core::spline::constant_weight(&ws).map(|c| if c == 1.0 { T::one() } else { first })
        })
        .collect();
    let rows = |constant: &[Option<T>]| -> Vec<Vec<T>> {
        sections
            .iter()
            .map(|c| {
                let mut row = Vec::new();
                for ((p, w), lane) in c.control().iter().zip(c.held_weights()).zip(constant) {
                    if lane.is_some() {
                        row.extend(p.to_array());
                    } else {
                        row.extend([p.x * *w, p.y * *w, p.z * *w, *w]);
                    }
                }
                row
            })
            .collect()
    };
    let solve = |rows: &[Vec<T>]| {
        match stated {
            Some(knots) => interpolate_columns_over(params, knots.clone(), rows),
            None => interpolate_columns_in(params, v_degree, rows),
        }
        .map_err(|e| SkinError::Fit(Built::new(e)))
    };
    let (knots_v, solved) = solve(&rows(&constant))?;
    // Every lane solved with its weights: how a constant lane moves where
    // one of its sections' weights does.
    let weighted = std::cell::OnceCell::new();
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
        let by: Vec<T> = sections.iter().map(|s| s.held_weights()[i]).collect();
        for (iv, row) in solved.iter().enumerate() {
            let (point, weight) = if let (Some(c), true) = (lane, one_row) {
                // One weight in every section leaves the points' solve.
                (Point3::new(row[at], row[at + 1], row[at + 2]), *c)
            } else if let Some(c) = lane {
                let [x, y, z, w] =
                    T::moving_as([row[at], row[at + 1], row[at + 2], *c], &by, || {
                        let whole = weighted.get_or_init(|| solve(&rows(&vec![None; n])));
                        // The lanes' own solve was not refused, so what
                        // is refused here is a point times its weight past
                        // the largest number. The tangent is then poison.
                        let Ok((_, whole)) = whole else {
                            return [geom_core::spline::poison_from(*c); 4];
                        };
                        let [x, y, z, w] = core::array::from_fn(|c| whole[iv][4 * i + c]);
                        [x / w, y / w, z / w, w]
                    });
                (Point3::new(x, y, z), w)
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
    // Either is the `w > 0` door (and the count door). `new` sees one column
    // in weights that are numbers, or one symbol to a row.
    if one_row {
        NurbsSurface::over_one_column(knots_u, knots_v, control, sections[0].held_weights())
    } else {
        NurbsSurface::new(knots_u, knots_v, control, weights)
    }
    .map_err(built)
}

// ---------------------------------------------------------------------
// §10.3/§10.4 as FEATURE geometry: the walls of a lofted body
// ---------------------------------------------------------------------

/// The definitional geometry of a loft or a path sweep: one skinned
/// wall from each strut to the next, plus the v-parameters the sections
/// sit at.
///
/// The **struts are the u-direction's structure**: wall `[l][j]` runs
/// across every section from loop `l`'s strut `j` to the next. Every
/// vertex lies on a strut, so a profile corner is a wall–wall seam by
/// construction, and every edge is an iso-parameter curve of the walls it
/// bounds: `v = 0` and `v = 1` for the caps, `u = 0` and `u = 1` for the
/// seams. Those edges' pcurves are therefore exact straight lines in UV,
/// with no fit.
#[derive(Clone, Debug)]
pub struct LoftGeometry<T: Real = f64> {
    /// Skinned walls, per loop (outer first, then holes in canonical
    /// order), wall `k` between struts `k` and `k + 1` ([`Struts`]).
    pub walls: Vec<Vec<Arc<NurbsSurface<T>>>>,
    /// The v-parameter each section sits at (`params[0] = 0`,
    /// `params[k - 1] = 1`), shared by every wall — the sections are
    /// planar cross-sections of the whole loft at these values.
    pub section_params: Vec<T>,
    /// The compatible section curves per (loop, wall), kept because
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
    /// The struts the match gave over them, which say what each wall has
    /// on each section.
    pub struts: Struts<T>,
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

impl<T: geom::StoresFoot> SectionLoop<T> for ProfileLoop<T> {
    type Channel = ProfileLoop<f64>;

    fn channel(&self) -> ProfileLoop<f64> {
        self.value_channel()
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

impl<T: geom::StoresFoot> SectionLoop<T> for ConstructedLoop<T> {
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
/// `matching` says which point of one section joins which point of the
/// next ([`LoftMatch`]). It gives the struts, and wall `k` of a loop runs
/// between struts `k` and `k + 1`. No section holds that, and no rule
/// could recover it: a square rotated 90° about its centre is the same
/// point set, and the untwisted and quarter-twisted lofts between it and
/// the original are different solids.
///
/// The canonical form decides only what validity forces: each loop's
/// traversal sense, outer counterclockwise and holes clockwise about the
/// section's OWN plane normal. Each loop starts at its authored vertex 0
/// and holes keep their authored order. Whether two sections' senses
/// agree depends on how their normals face along the stack, which this
/// door does not check: the loft body door decides every section's normal
/// against its slabs (`crate::loft`'s stacking door).
///
/// # Errors
///
/// [`SkinError::TooFewSections`], [`SkinError::Match`] where the match
/// does not decide the walls,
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
    matching: &LoftMatch<f64>,
    v_degree: usize,
    params: &[f64],
    tol: Tol,
) -> Result<LoftGeometry, SkinError> {
    let (validated, _) = validate_loft(sections, places, v_degree, tol)?;
    check_parameters(params, sections.len())?;
    let sides = section_sides(&validated)?;
    let struts = resolve(&sides, places, matching, v_degree, tol)?;
    let curves = loft_curves(&cut_sections(&sides, &struts), places)?;
    skin_strips(
        validated,
        struts,
        &curves,
        grid_rows(&compatible_strips(&curves)?)?,
        v_degree,
        params,
        None,
        tol,
    )
}

/// [`loft_geometry`]'s first half: every refusal that reads the
/// sections one at a time or by count — section and placement counts,
/// the degree and each section's profile door. What it returns is the canonical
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

/// A loft's placements are finite, refused in the words the profile door
/// has for a plane that is not ([`ProfileError::PlaneNotFinite`]): the
/// body door's check, which has to know it before a section is validated.
///
/// # Errors
///
/// [`SkinError::Section`], naming the first section whose plane is not
/// finite.
pub(crate) fn check_planes<T: Real>(places: &[SketchPlane<T>]) -> Result<(), SkinError> {
    match places.iter().position(|p| !p.is_finite()) {
        Some(section) => Err(section_refusal(
            section,
            ProfileRefusal::Invalid(ProfileError::PlaneNotFinite),
        )),
        None => Ok(()),
    }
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

/// **The one region a skin takes of a profile**: what [`sides`]
/// reads of each loft section and of the station sweep's one profile.
///
/// # Errors
///
/// [`ProfileRefusal::Empty`] for a profile of no regions,
/// [`ProfileRefusal::SeveralRegions`] for one of more than one.
fn sole_region<T: Real>(
    profile: &ValidatedProfile<T>,
) -> Result<&profile::ValidatedRegion<T>, ProfileRefusal> {
    match profile.regions() {
        [] => Err(ProfileRefusal::Empty),
        [region] => Ok(region),
        several => Err(ProfileRefusal::SeveralRegions {
            regions: several.len(),
        }),
    }
}

/// Loft section `section`'s refusal of its own data.
const fn section_refusal(section: usize, source: ProfileRefusal) -> SkinError {
    SkinError::Section { section, source }
}

/// One section's sides `[loop][side]`, as its loops are walked: its one
/// region's outer loop and then the holes, so loops pair outer to outer.
pub(crate) type Sides<T> = Vec<Vec<SweptSeg<T>>>;

/// A validated section's sides.
///
/// # Errors
///
/// [`sole_region`]'s, then [`ellipse_refusal`]'s.
fn sides<T: Real>(section: &ValidatedProfile<T>) -> Result<Sides<T>, ProfileRefusal> {
    let walked = sole_region(section)?.loops();
    walked
        .map(|lp| swept_segments(lp, false).map_err(ellipse_refusal))
        .collect()
}

/// Every loft section's sides.
///
/// # Errors
///
/// [`SkinError::Section`] of a section that is no one region or has an
/// ellipse arc, which no match of the sections would let build.
pub(crate) fn section_sides<T: Real>(
    sections: &[ValidatedProfile<T>],
) -> Result<Vec<Sides<T>>, SkinError> {
    sections
        .iter()
        .enumerate()
        .map(|(i, s)| sides(s).map_err(|refusal| section_refusal(i, refusal)))
        .collect()
}

/// A path sweep's one profile's sides, on each of `stations` stations.
///
/// # Errors
///
/// [`SkinError::Profile`] of a profile that is no one region or has an
/// ellipse arc.
pub(crate) fn station_sides<T: Real>(
    profile: &ValidatedProfile<T>,
    stations: usize,
) -> Result<Vec<Sides<T>>, SkinError> {
    let one = sides(profile).map_err(SkinError::Profile)?;
    Ok(vec![one; stations])
}

/// An ellipse arc in a section, in the words of the conversion that has
/// no curve for it ([`segment_curve`]).
const fn ellipse_refusal(EllipseUnbuilt { .. }: EllipseUnbuilt) -> ProfileRefusal {
    ProfileRefusal::Segment(SegmentError::EllipseUnbuilt)
}

/// Curves three levels deep: a loft's section curves
/// `[section][loop][segment]`, or its strips `[loop][segment][section]`.
pub(crate) type CurveGrid<T> = Vec<Vec<Vec<NurbsCurve3<T>>>>;

/// Walls three levels deep, `[loop][segment][slab]`.
pub(crate) type WallGrid<T> = Vec<Vec<Vec<Arc<NurbsSurface<T>>>>>;

/// **A line's degree-1 net from `a` to `b`**, gated on the stride's
/// `length`: the one spelling [`segment_curve`] and [`stretch_curve`]
/// share.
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

/// **What a wall has on one section, as the wall's curve**: a line's net
/// on the stretch's own two ends, which are points where the profile's
/// are, gated on its stride's length ([`line_net`]); an arc through
/// [`segment_curve`].
fn stretch_curve<T: SpanLocate>(stretch: &SweptSeg<T>) -> Result<NurbsCurve3<T>, SegmentError> {
    match stretch.kind.get() {
        SweptKind::Line { stride } => line_net(stretch.a, stretch.b, stride.length()),
        SweptKind::Arc { .. } => segment_curve(sketch_segment(stretch)),
    }
}

/// What a section gives a wall ([`RimPiece`]), as the skin takes it. A
/// corner stays a corner until a wall's row is written of it ([`row`]).
#[derive(Clone, Debug)]
#[allow(clippy::large_enum_variant)] // one a wall and section, dropped with the skin
pub(crate) enum RimCurve<T: Real> {
    /// The stretch's curve.
    Side(NurbsCurve3<T>),
    /// The corner's point.
    Corner(Point3<T>),
}

impl<T: Real> RimCurve<T> {
    /// The curve, and `None` for a corner.
    const fn side(&self) -> Option<&NurbsCurve3<T>> {
        match self {
            Self::Side(curve) => Some(curve),
            Self::Corner(_) => None,
        }
    }

    /// The control point at `at` of its row, a corner's being its one
    /// point.
    fn point(&self, at: usize) -> Point3<T> {
        match self {
            Self::Side(curve) => curve.control()[at],
            Self::Corner(p) => *p,
        }
    }

    /// The last index of its row, for [`Self::point`].
    fn last(&self) -> usize {
        self.side().map_or(0, |curve| curve.control().len() - 1)
    }
}

/// One section's curves and corners, `[loop][wall]`, in its sketch
/// coordinates ([`stretch_curve`]).
fn sketch_curves<T: SpanLocate>(
    section: &[Vec<RimPiece<T>>],
) -> Result<Vec<Vec<RimCurve<T>>>, SegmentError> {
    section
        .iter()
        .map(|lp| {
            lp.iter()
                .map(|rim| match rim {
                    RimPiece::Side(stretch) => stretch_curve(stretch).map(RimCurve::Side),
                    RimPiece::Corner(p) => Ok(RimCurve::Corner(Point3::new(p.x, p.y, T::zero()))),
                })
                .collect()
        })
        .collect()
}

/// **Sketch curves and corners set on a plane**: every control point mapped through
/// its placement, the one way a section curve is placed. A placement is
/// affine, so the weights and knots stay and the result is the segment's
/// curve on that plane.
fn placed_curves<T: SpanLocate>(
    sketch: &[Vec<RimCurve<T>>],
    place: &SketchPlane<T>,
) -> Vec<Vec<RimCurve<T>>> {
    let place = place.placement();
    sketch
        .iter()
        .map(|lp| {
            lp.iter()
                .map(|rim| match rim {
                    RimCurve::Side(c) => RimCurve::Side(c.map_points(|p| place.transform_point(p))),
                    RimCurve::Corner(p) => RimCurve::Corner(place.transform_point(*p)),
                })
                .collect()
        })
        .collect()
}

/// The curves and corners of every section, `[section][loop][wall]`, and
/// what the sections hold of each other's weights.
pub(crate) struct SectionCurves<T: Real> {
    sections: Vec<Vec<Vec<RimCurve<T>>>>,
    /// Kept by [`compatible_strips`], which writes each section's curve on
    /// the union of their knots: copies of one curve have one knot vector.
    pub(crate) weights: SectionWeights,
}

/// A loft's section curves: each section's stretches
/// ([`cut_sections`]) converted in its sketch coordinates and placed on
/// its own plane, a refusal naming the section.
pub(crate) fn loft_curves<T: SpanLocate>(
    stretches: &[Vec<Vec<RimPiece<T>>>],
    places: &[SketchPlane<T>],
) -> Result<SectionCurves<T>, SkinError> {
    let sections = stretches
        .iter()
        .zip(places)
        .enumerate()
        .map(|(i, (s, place))| {
            sketch_curves(s)
                .map(|c| placed_curves(&c, place))
                .map_err(|e| section_refusal(i, ProfileRefusal::Segment(e)))
        })
        .collect::<Result<_, _>>()?;
    Ok(SectionCurves {
        sections,
        weights: SectionWeights::Each,
    })
}

/// A path sweep's section curves: the one profile's stretches converted
/// once in its sketch coordinates and placed on every station's plane.
pub(crate) fn swept_curves<T: SpanLocate>(
    profile: &[Vec<RimPiece<T>>],
    places: &[SketchPlane<T>],
) -> Result<SectionCurves<T>, SkinError> {
    let sketch =
        sketch_curves(profile).map_err(|e| SkinError::Profile(ProfileRefusal::Segment(e)))?;
    Ok(SectionCurves {
        sections: places.iter().map(|p| placed_curves(&sketch, p)).collect(),
        weights: SectionWeights::OneRow,
    })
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

/// What each section gives each strip, `[loop][wall][section]`.
pub(crate) type RimGrid<T> = Vec<Vec<Vec<RimCurve<T>>>>;

/// Every strip's rims, its sides brought to one knot vector, from what
/// each section gives each wall `[section][loop][wall]`. A corner has no
/// curve to bring there, and is written on the sides' knots with its row
/// ([`row`]).
pub(crate) fn compatible_strips<T: SpanLocate>(
    curves: &SectionCurves<T>,
) -> Result<RimGrid<T>, SkinError> {
    let sections = &curves.sections;
    let strip = |l: usize, wall: usize| {
        let rims = || sections.iter().map(move |s| &s[l][wall]);
        let sides: Vec<NurbsCurve3<T>> = rims().filter_map(RimCurve::side).cloned().collect();
        // One side beside corners is compatible as it is.
        let sides = if sides.len() == 1 && sections.len() > 1 {
            sides
        } else {
            make_compatible(&sides)?
        };
        let mut sides = sides.into_iter();
        Ok(rims()
            .map(|rim| match rim {
                RimCurve::Side(_) => RimCurve::Side(
                    sides
                        .next()
                        .unwrap_or_else(|| unreachable!("one compatible curve per side")),
                ),
                RimCurve::Corner(at) => RimCurve::Corner(*at),
            })
            .collect())
    };
    (0..sections[0].len())
        .map(|l| {
            (0..sections[0][l].len())
                .map(|wall| strip(l, wall))
                .collect()
        })
        .collect()
}

/// **The row of control points a rim gives a wall that runs to `beside`**:
/// a side's own curve, and for a corner its one point at every control
/// point, with the knots and the weights of `beside`. Weights of a row of
/// one point move none of its points, and under the side's own the wall
/// is `(1 − v)·corner + v·side(u)`, the cone over the side's curve in its
/// own parameter, whatever weights the side is written in.
fn row<'a, T: SpanLocate>(
    rim: &'a RimCurve<T>,
    beside: &NurbsCurve3<T>,
) -> Result<Cow<'a, NurbsCurve3<T>>, SkinError> {
    match rim {
        RimCurve::Side(curve) => Ok(Cow::Borrowed(curve)),
        RimCurve::Corner(at) => NurbsCurve3::new(
            beside.knot_values().clone(),
            vec![*at; beside.control().len()],
            beside.held_weights().to_vec(),
        )
        .map(Cow::Owned)
        .map_err(built),
    }
}

/// A strip as one curve per section: each corner's [`row`] beside the
/// last side before it, or the first after it where none is.
fn strip_rows<T: SpanLocate>(strip: &[RimCurve<T>]) -> Result<Vec<NurbsCurve3<T>>, SkinError> {
    let mut beside = strip
        .iter()
        .find_map(RimCurve::side)
        .unwrap_or_else(|| unreachable!("a wall has a side on one of two adjacent sections"));
    strip
        .iter()
        .map(|rim| {
            beside = rim.side().unwrap_or(beside);
            row(rim, beside).map(Cow::into_owned)
        })
        .collect()
}

/// Every strip as one curve per section ([`strip_rows`]).
pub(crate) fn grid_rows<T: SpanLocate>(strips: &RimGrid<T>) -> Result<CurveGrid<T>, SkinError> {
    strips
        .iter()
        .map(|lp| lp.iter().map(|strip| strip_rows(strip)).collect())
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

/// The degree of what each section gives loop `l`'s wall `j`: its curve's,
/// and 0 for a corner, which is one point at every `u`.
fn section_degrees<T: Real>(curves: &SectionCurves<T>, l: usize, j: usize) -> Vec<usize> {
    let degree = |rim: &RimCurve<T>| rim.side().map_or(0, NurbsCurve3::degree);
    (curves.sections.iter().map(|s| degree(&s[l][j]))).collect()
}

/// Skins every strip at `params` into the loft's geometry, over the
/// `stated` v knots where the parameters are stated shares
/// ([`skin_with`]). `curves` are the section curves the strips were made
/// compatible from, `[section][loop][segment]`. A wall past the exact
/// form's limit keeps its joints in its knots ([`one_weight_of`]).
#[allow(clippy::too_many_arguments)] // one parameter per named quantity
fn skin_strips<T: SpanLocate>(
    validated: Vec<ValidatedProfile<T>>,
    struts: Struts<T>,
    curves: &SectionCurves<T>,
    strips: CurveGrid<T>,
    v_degree: usize,
    params: &[T],
    stated: Option<&Knots<T>>,
    tol: Tol,
) -> Result<LoftGeometry<T>, SkinError> {
    // At v-degree 1 the body's walls are the slabs, each of two sections and
    // under the limit, so this one surface through all of them is held as far
    // as the products' binomials are exact.
    let limit = match v_degree {
        1 => geom_core::spline::pieces::BINOMIAL_EXACT_MAX,
        _ => EXACT_WALL_DEGREE,
    };
    let spread = Spread::of(params, v_degree, stated, tol)?;
    let walls = strips
        .iter()
        .enumerate()
        .map(|(l, lp)| {
            lp.iter()
                .enumerate()
                .map(|(j, strip)| {
                    let degrees = section_degrees(curves, l, j);
                    let held = one_weight_within(strip, &degrees, limit, &spread, curves.weights)?;
                    let rows = held.as_deref().unwrap_or(strip);
                    let over = held_weights_of(rows, held.is_some(), curves.weights);
                    skin_with(rows, v_degree, params, stated, over).map(Arc::new)
                })
                .collect()
        })
        .collect::<Result<_, _>>()?;
    Ok(LoftGeometry {
        walls,
        section_params: params.to_vec(),
        sections: strips,
        canonical: validated,
        struts,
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
    strips: &mut [Vec<Vec<RimCurve<T>>>],
    pinned: &dyn Fn(usize, usize, usize) -> bool,
    joint: &dyn Fn(usize, usize, usize, usize) -> bool,
    columns: &[Vec<Vec<usize>>],
) -> Result<(), SkinError> {
    let with_point = |rim: &RimCurve<T>, at: usize, p: Point3<T>| {
        let RimCurve::Side(c) = rim else {
            return Ok(RimCurve::Corner(p));
        };
        let mut control = c.control().to_vec();
        control[at] = p;
        NurbsCurve3::new(c.knot_values().clone(), control, c.held_weights().to_vec())
            .map(RimCurve::Side)
            .map_err(built)
    };
    for (l, lp) in strips.iter_mut().enumerate() {
        let n = lp.len();
        let k = lp.first().map_or(0, Vec::len);
        for j in 0..n {
            let prev = (j + n - 1) % n;
            let starts: Vec<Point3<T>> = lp[j].iter().map(|rim| rim.point(0)).collect();
            for (rim, point) in lp[prev].iter_mut().zip(starts) {
                *rim = with_point(rim, rim.last(), point)?;
            }
            for s in 0..k.saturating_sub(1) {
                if !pinned(l, j, s) {
                    continue;
                }
                let point = lp[j][s].point(0);
                for section in [s, s + 1] {
                    lp[j][section] = with_point(&lp[j][section], 0, point)?;
                    let last = lp[prev][section].last();
                    lp[prev][section] = with_point(&lp[prev][section], last, point)?;
                }
            }
            for (i, &at) in columns[l][j].iter().enumerate() {
                for s in 0..k.saturating_sub(1) {
                    if !joint(l, j, i, s) {
                        continue;
                    }
                    let point = lp[j][s].point(at);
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
    strips: &RimGrid<T>,
    shares: Option<StationShares>,
) -> Result<Vec<T>, SkinError> {
    match shares {
        Some(shares) => Ok(shares.iter().map(T::share).collect()),
        None => strip_parameters(&grid_rows(strips)?),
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
/// `s + 1` on `v ∈ [0, 1]`, with no carrier through every section built to
/// be cut. Each slab is written from its own two sections, over their own
/// common weight ([`slab_rows`]). So two neighbours can be of two degrees,
/// and hold the section between them as one curve at one parameter in other
/// poles and weights. No body wall holds a section's parameter as a
/// knot: the parameters still say where along the stack the skin puts
/// each section ([`loft_geometry`]'s walls hold them). A slab in which the
/// segment is a corner at both ends has no wall, and what is written for it
/// is on no face.
///
/// `held` is what the sections hold of each other's weights
/// ([`SectionCurves`]).
///
/// `pinned(l, j, s)` is the loft door's verdict that loop `l`'s corner
/// `j` is one world point in sections `s` and `s + 1`: every section of
/// such a run holds the corner as its first section's stored point
/// ([`pin_strips`]), so each wall beside it has a collapsed side;
/// `joint(l, j, i, s)` is the door's verdict on strip `j`'s sub-arc joint
/// `i`, written the same way at control column `columns[l][j][i]`, the
/// door's own reading of the joints (`loft::strip_joints`), and
/// `flat(l, j, s)` its verdict that the segment is held flat in the slab,
/// where it has no wall.
///
/// **A wall interpolates its sections' points** ([`one_weight_of`]), and no
/// joint between an arc's pieces is a crease of it: a segment has one
/// wall, but for a loop of one side, whose wall closes on itself and is cut
/// in the middle ([`halved`]). `curves` are the section curves the strips were made compatible
/// from, `[section][loop][segment]`. The v parameters are read off the
/// compatible strips.
///
/// **Three kinds of segment keep the compatible strips' own weights and
/// joints**, so their walls interpolate the sections' *weighted* control
/// points, and the loft cuts them at each joint:
/// - one whose exact form passes [`EXACT_WALL_DEGREE`];
/// - one with a joint pinned in a slab where it has a wall. There the two
///   sections touch inside the segment, so one wall over it would pinch to
///   a point inside its own chart, and the cut is what makes that point a
///   corner;
/// - one of a loop to which some section gives one side and corners. The
///   side is that section's whole turn, and the lamina lays a loop from two
///   edges or sweeps it as one wall.
///
/// # Errors
///
/// [`skin_on`]'s past its parameter check, and [`pin_strips`]';
/// [`compatible_strips`]' answer is the caller's to have taken.
#[allow(clippy::too_many_arguments)] // the door's verdicts, one closure each
pub(crate) fn body_walls<T: SpanLocate>(
    curves: &SectionCurves<T>,
    mut strips: RimGrid<T>,
    v_degree: usize,
    shares: Option<StationShares>,
    pinned: &dyn Fn(usize, usize, usize) -> bool,
    joint: &dyn Fn(usize, usize, usize, usize) -> bool,
    flat: &dyn Fn(usize, usize, usize) -> bool,
    columns: &[Vec<Vec<usize>>],
    tol: Tol,
) -> Result<(WallGrid<T>, Vec<T>), SkinError> {
    pin_strips(&mut strips, pinned, joint, columns)?;
    let params = section_parameters(&strips, shares)?;
    let stated = shares
        .filter(|_| !(v_degree == 1 && params.len() >= 3))
        .map(|shares| stated_knots::<T>(shares, v_degree))
        .transpose()?;
    let spread = Spread::of(&params, v_degree, stated.as_ref(), tol)?;
    let walls = strips
        .iter()
        .enumerate()
        .map(|(l, lp)| {
            // A section that gives this loop one side and corners: the side is
            // its whole turn, one closed edge between two walls' struts.
            let whole_turn = lp.len() > 1
                && (0..lp[0].len())
                    .any(|s| lp.iter().filter(|strip| strip[s].side().is_some()).count() == 1);
            // One side that closes on itself in every section.
            let closed = lp.len() == 1;
            lp.iter()
                .enumerate()
                .map(|(j, strip)| {
                    let slabs = strip.len() - 1;
                    let touches = (0..columns[l][j].len())
                        .any(|i| (0..slabs).any(|s| joint(l, j, i, s) && !flat(l, j, s)));
                    if v_degree == 1 && slabs >= 2 {
                        let void = |s: usize| strip[s..s + 2].iter().all(|r| r.side().is_none());
                        let held = if touches || whole_turn {
                            None
                        } else {
                            strip
                                .windows(2)
                                .enumerate()
                                .filter(|&(s, _)| !void(s))
                                .map(|(s, held)| {
                                    let raw = [s, s + 1].map(|s| &curves.sections[s][l][j]);
                                    let degrees = &section_degrees(curves, l, j)[s..s + 2];
                                    let rows = slab_rows(raw, held)?;
                                    let copies = curves.weights.copies(rows.len());
                                    let held =
                                        one_weight_of(&rows, degrees, EXACT_WALL_DEGREE, &copies)?;
                                    if closed { halved(held) } else { Ok(held) }
                                })
                                .collect::<Result<Option<Vec<_>>, _>>()?
                        };
                        // A slab with no wall is written beside a side of one
                        // that has, in its form: the cuts are the segment's.
                        let any = held.as_ref().map_or_else(
                            || strip.iter().find_map(RimCurve::side).cloned(),
                            |slabs| slabs.first().map(|rows| rows[0].clone()),
                        );
                        let mut held = held.map(Vec::into_iter);
                        return (0..slabs)
                            .map(|s| {
                                let own = held.as_mut().filter(|_| !void(s));
                                match own.and_then(Iterator::next) {
                                    Some(rows) => {
                                        let over = held_weights_of(&rows, true, curves.weights);
                                        let sides: Vec<_> =
                                            rows.into_iter().map(RimCurve::Side).collect();
                                        section_slab(&sides, any.as_ref(), over)
                                    }
                                    None => {
                                        section_slab(&strip[s..s + 2], any.as_ref(), curves.weights)
                                    }
                                }
                            })
                            .collect();
                    }
                    let rows = strip_rows(strip)?;
                    let held = if touches || whole_turn {
                        None
                    } else {
                        let degrees = section_degrees(curves, l, j);
                        let held = one_weight_within(
                            &rows,
                            &degrees,
                            EXACT_WALL_DEGREE,
                            &spread,
                            curves.weights,
                        )?;
                        if closed { halved(held)? } else { held }
                    };
                    let own = curves.weights.of(strip);
                    let rows = held.as_deref().unwrap_or(&rows);
                    let over = held_weights_of(rows, held.is_some(), own);
                    skin_with(rows, v_degree, &params, stated.as_ref(), over)
                        .map(|w| vec![Arc::new(w)])
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<_, _>>()?;
    Ok((walls, params))
}

/// **The rows of a wall that closes on itself, with a joint in the middle of
/// their knots**, where the loft cuts it in two faces (`loft`'s
/// `sub_arc_walls`): the same curves, and the same weights as each other. No
/// join reads a section that runs round such a wall, or crosses its seam
/// (`work/lathe/a-join-does-not-read-a-spline-wall-that-closes-on-itself.md`).
///
/// # Errors
///
/// [`SkinError::KnotAlgebra`] where the knot is refused.
fn halved<T: SpanLocate>(
    rows: Option<Vec<NurbsCurve3<T>>>,
) -> Result<Option<Vec<NurbsCurve3<T>>>, SkinError> {
    let Some(rows) = rows else { return Ok(None) };
    rows.iter()
        .map(|row| {
            let knots = row.knot_values().structure();
            let there = (knots
                .multiplicities()
                .iter()
                .zip(row.knot_values().breakpoint_values().into_iter().flatten()))
            .find_map(|(&m, at)| (at == 0.5).then_some(m))
            .unwrap_or(0);
            row.insert_knot(0.5, row.degree().saturating_sub(there))
                .map_err(|e| SkinError::KnotAlgebra(Built::new(e)))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

/// **A slab's two rows, made compatible with each other alone**: `raw` what
/// its sections give the wall, `held` the same two in the strip that every
/// section shares, whose end points are the corners as the door wrote them
/// ([`pin_strips`]). So a joint or an angle that only another section has
/// costs the slab nothing.
fn slab_rows<T: SpanLocate>(
    raw: [&RimCurve<T>; 2],
    held: &[RimCurve<T>],
) -> Result<Vec<NurbsCurve3<T>>, SkinError> {
    let rims = raw
        .into_iter()
        .zip(held)
        .map(|(rim, held)| {
            let Some(c) = rim.side() else {
                return Ok(held.clone());
            };
            let mut control = c.control().to_vec();
            let n = control.len() - 1;
            control[0] = held.point(0);
            control[n] = held.point(held.last());
            NurbsCurve3::new(c.knot_values().clone(), control, c.held_weights().to_vec())
                .map(RimCurve::Side)
                .map_err(built)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let sides: Vec<NurbsCurve3<T>> = rims.iter().filter_map(RimCurve::side).cloned().collect();
    // Beside a corner the one side has nothing to be made compatible with.
    let sides = match sides.len() {
        1 => sides,
        _ => make_compatible(&sides)?,
    };
    let mut sides = sides.into_iter();
    let rims: Vec<RimCurve<T>> = rims
        .into_iter()
        .map(|rim| match rim {
            RimCurve::Side(own) => RimCurve::Side(sides.next().unwrap_or(own)),
            corner @ RimCurve::Corner(_) => corner,
        })
        .collect();
    strip_rows(&rims)
}

/// The ruled wall between two sections' rims of one compatible strip,
/// `pair[0]` its row `v = 0` and `pair[1]` its row `v = 1`: their poles
/// and weights copied, a corner's being the [`row`] it gives beside the
/// other, and the `u` knots `pair[0]`'s. So a section that is a corner
/// between two slabs is written in each beside that slab's side. Where
/// both are corners the slab has no wall there, and what is written, on the
/// knots of the strip's `any` side, is on no face. [`compatible_strips`]
/// refines a strip's curves onto one knot vector, so the two rows have one
/// pole count.
fn section_slab<T: SpanLocate>(
    pair: &[RimCurve<T>],
    any: Option<&NurbsCurve3<T>>,
    held: SectionWeights,
) -> Result<Arc<NurbsSurface<T>>, SkinError> {
    let held = held.of(pair);
    let [lower, upper] = pair else {
        unreachable!("`windows(2)` yields pairs")
    };
    let Some(side) = lower.side().or(upper.side()).or(any) else {
        unreachable!("no strut is another's twin on every section ([`resolve`])")
    };
    let (lower, upper) = (row(lower, side)?, row(upper, side)?);
    let n = lower.control().len();
    if upper.control().len() != n {
        unreachable!(
            "a strip's curves are on one knot vector ([`compatible_strips`]), and hold {n} and \
             {} poles",
            upper.control().len()
        )
    }
    let two = core::num::NonZeroUsize::MIN.saturating_add(1);
    let knots_v =
        geom_core::spline::Knots::new(vec![(T::zero(), two), (T::one(), two)], 1).map_err(built)?;
    let rows = |c: &NurbsCurve3<T>, i: usize| (c.control()[i], c.held_weights()[i]);
    let (control, weights) = (0..n)
        .flat_map(|i| [rows(&lower, i), rows(&upper, i)])
        .unzip();
    let knots_u = lower.knot_values().clone();
    match held {
        SectionWeights::OneRow => {
            NurbsSurface::over_one_column(knots_u, knots_v, control, lower.held_weights())
        }
        SectionWeights::Each => NurbsSurface::new(knots_u, knots_v, control, weights),
    }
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
/// [`SkinError::Match`],
/// [`SkinError::Section`],
/// [`SkinError::BadDegree`], and every refusal
/// [`make_compatible`] and [`skin_parameters`] carry.
///
/// ```
/// use geom_core::{Point2, Point3, Tol};
/// use profile::{SketchPlane, Start, start};
/// use sweep::{LoftMatch, ProfileLoop, Section, loft_parameters};
///
/// let tol = Tol::witness();
/// // A section is authored through the PATHS lattice, which classifies
/// // each corner as it is written; the loop it lowers to is the vertex
/// // table this door consumes.
/// let quad = |pts: [(f64, f64); 4]| -> Section {
///     let p = |i: usize| Point2::new(pts[i].0, pts[i].1);
///     let loop_: ProfileLoop<f64> = start(p(0))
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
/// let params = loft_parameters(&sections, &places, &LoftMatch::InOrder, 2, tol).expect("the sections skin");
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
    matching: &LoftMatch<f64>,
    v_degree: usize,
    tol: Tol,
) -> Result<Vec<f64>, SkinError> {
    let (validated, _) = validate_loft(sections, places, v_degree, tol)?;
    let sides = section_sides(&validated)?;
    let struts = resolve(&sides, places, matching, v_degree, tol)?;
    let curves = loft_curves(&cut_sections(&sides, &struts), places)?;
    strip_parameters(&grid_rows(&compatible_strips(&curves)?)?)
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
    let stations = on_stations(&validated, &places);
    let sides = station_sides(&validated, places.len())?;
    let struts = resolve(&sides, &places, &LoftMatch::InOrder, v_degree, tol)?;
    let one = cut_sections(&sides[..1], &struts);
    let curves = swept_curves(&one[0], &places)?;
    let compat = grid_rows(&compatible_strips(&curves)?)?;
    // The carry's parameters are its station shares, `i / (stations −
    // 1)`: exactly 0 and 1 at the ends and strictly ascending by
    // construction, so they pass the fit's rule unchecked.
    let shares = carry.params();
    skin_strips(
        stations,
        struts,
        &curves,
        compat,
        v_degree,
        &shares.iter().map(Share::get).collect::<Vec<_>>(),
        Some(&stated_knots(shares, v_degree)?),
        tol,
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
                // there, aimed along it (`Self::minted`). No claim consumes the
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
    /// onto the path — its origin `pᵢ + Cᵢ·(o − p₀)`. A `plane` that is
    /// not finite is the profile's own fault, and no station's.
    pub(crate) fn place<T: Decide>(
        &self,
        plane: SketchPlane<T>,
    ) -> Result<Vec<SketchPlane<T>>, SkinError> {
        if !plane.is_finite() {
            return Err(SkinError::Profile(ProfileRefusal::Invalid(
                ProfileError::PlaneNotFinite,
            )));
        }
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
/// [`SkinError::Profile`] for a `plane` that is not finite,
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
        let no_point = SplineError::CarrierKnotNotAPoint { index: 1 };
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
#[allow(clippy::unwrap_used)]
mod moving_weight_tests {
    use super::*;
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::{Dual64, Dual64x4, TangentSlot, Vec3};

    /// Three quadratic sections, a point's coordinate `x` at `point(x)` and
    /// the weights `1, w, 1`, the sections' `w` equal in value.
    fn sections<T: SpanLocate>(point: impl Fn(f64) -> T, w: [T; 3]) -> Vec<NurbsCurve3<T>> {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        (0..3)
            .map(|k| {
                let z = [0.0, 0.7, 2.0][k];
                let net = [
                    [0.0, 0.1 * z, z],
                    [1.0, 2.0 + z, z],
                    [2.0 + 0.3 * z, 0.0, z],
                ];
                NurbsCurve3::new(
                    Knots::from(knots.clone()).fixture_at(T::from_f64),
                    net.map(|p| Point3::from_array(p.map(&point))).to_vec(),
                    vec![T::one(), w[k], T::one()],
                )
                .unwrap()
            })
            .collect()
    }

    /// The rate of coordinate `x` in slot `slot`.
    fn rate(slot: usize, x: f64) -> f64 {
        (1.0 + x * x) * [0.1, -0.2, 0.05, 0.3][slot]
    }

    /// **A constant-weight row moves as the skin of its sections does**:
    /// in each of four slots every point moves, and in the first three one
    /// section's weight, equal to the others, does too. The skinned wall
    /// keeps the plain skin's bits, and its tangent is the central
    /// difference of the plain skin, which is rational on both sides. A
    /// four-slot skin gives each slot the one-slot skin's tangent bit for
    /// bit, the slot whose weights hold still among them. Red where the
    /// lane drops a section's weight's tangent, and where one slot's
    /// weight changes how another slot moves.
    #[test]
    fn a_constant_weight_row_moves_with_one_sections_weight() {
        const H: f64 = 1e-5;
        let plain = |slot: usize, h: f64| {
            let w = [0, 1, 2].map(|k| if k == slot { 0.8 + h } else { 0.8 });
            skin(&sections(|x| x + h * rate(slot, x), w), 2).unwrap()
        };
        let base = plain(3, 0.0);
        let four = skin(
            &sections(
                |x| {
                    (0..4).fold(Dual64x4::still(x), |sum, slot| {
                        let unit = Dual64x4::seeded(0.0, TangentSlot(slot)).unwrap();
                        sum + unit * Dual64x4::still(rate(slot, x))
                    })
                },
                [0, 1, 2].map(|k| Dual64x4::seeded(0.8, TangentSlot(k)).unwrap()),
            ),
            2,
        )
        .unwrap();
        for slot in 0..4 {
            let w = [0, 1, 2].map(|k| Dual64::new(0.8, if k == slot { 1.0 } else { 0.0 }));
            let dual = skin(&sections(|x| Dual64::new(x, rate(slot, x)), w), 2).unwrap();
            let (ahead, behind) = (plain(slot, H), plain(slot, -H));
            for (u, v) in [(0.2, 0.1), (0.4, 0.5), (0.5, 0.8), (0.7, 0.3), (0.5, 1.0)] {
                let c = Dual64::constant;
                let got = dual.eval(c(u), c(v)).to_array();
                let fd: Vec3<f64> = (ahead.eval(u, v) - behind.eval(u, v)) * (0.5 / H);
                for (g, fd) in got.iter().zip(fd.to_array()) {
                    assert!(
                        (g.deriv - fd).abs() < 1e-8,
                        "slot {slot} at ({u}, {v}): {g:?}, {fd}"
                    );
                }
            }
            fn flat<T: SpanLocate>(s: &NurbsSurface<T>) -> Vec<T> {
                let points = s.control().iter().flat_map(|p| p.to_array());
                points.chain(s.held_weights().iter().copied()).collect()
            }
            let all = flat(&dual).into_iter().zip(flat(&four)).zip(flat(&base));
            for (i, ((one, four), want)) in all.enumerate() {
                let tangent = four.slot(TangentSlot(slot)).unwrap();
                assert_eq!(one.value.to_bits(), want.to_bits(), "slot {slot}, {i}");
                assert_eq!(four.value.to_bits(), want.to_bits(), "four slots, {i}");
                assert_eq!(one.deriv.to_bits(), tangent.to_bits(), "slot {slot}, {i}");
            }
        }
    }

    /// **A boxed skin holds the skin of every member**, value and tangent:
    /// every coordinate a box, and one section's weight's tangent a box,
    /// over stated parameters. Red where the lane drops the weight's
    /// tangent.
    #[test]
    fn a_boxed_skin_holds_every_members_skin() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{DualInterval, Interval};
        const REACH: f64 = 1e-3;
        let at = [0.0, 0.35, 1.0];
        let rates = [0.5, 1.0];
        for k in 0..3 {
            let w = [0, 1, 2].map(|j| {
                let tangent = if j == k { rates } else { [0.0; 2] };
                DualInterval::new(
                    Interval::from_f64(0.8),
                    Interval::from_bounds(tangent[0], tangent[1]),
                )
            });
            let point =
                |x: f64| DualInterval::constant(Interval::from_bounds(x - REACH, x + REACH));
            let boxed = skin_on(&sections(point, w), 2, &at.map(DualInterval::from_f64)).unwrap();
            for (share, tangent) in [-1.0, 0.0, 0.6, 1.0]
                .into_iter()
                .flat_map(|share| [0.5, 0.8, 1.0].map(|t| (share, t)))
            {
                let w = [0, 1, 2].map(|j| Dual64::new(0.8, if j == k { tangent } else { 0.0 }));
                // Another place in its box for each coordinate.
                let point = |x: f64| Dual64::constant(x + REACH * share * (7.0 * x).cos());
                let one = skin_on(&sections(point, w), 2, &at.map(Dual64::constant)).unwrap();
                let points = |s: &NurbsSurface<Dual64>| -> Vec<Dual64> {
                    s.control().iter().flat_map(|p| p.to_array()).collect()
                };
                let held = boxed.control().iter().flat_map(|p| p.to_array());
                let pairs = points(&one)
                    .into_iter()
                    .chain(one.held_weights().iter().copied())
                    .zip(held.chain(boxed.held_weights().iter().copied()));
                for (m, held) in pairs {
                    let within =
                        |x: f64, held: Interval| held.lo() - 1e-12 <= x && x <= held.hi() + 1e-12;
                    assert!(
                        within(m.value, held.value) && within(m.deriv, held.deriv),
                        "section {k}, {share}, {tangent}: {m:?} in {held:?}"
                    );
                }
            }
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod one_weight_tests {
    use super::*;
    use geom_core::dual::Dual64;

    /// [`one_weight_of`] sections that say nothing of each other.
    fn one_weight<T: SpanLocate>(
        strip: &[NurbsCurve3<T>],
        degrees: &[usize],
        limit: usize,
    ) -> Result<Option<Vec<NurbsCurve3<T>>>, SkinError> {
        let copies = SectionWeights::Each.copies(strip.len());
        one_weight_of(strip, degrees, limit, &copies)
    }

    /// The arc about the origin from angle 0.3 through `sweep`, at height
    /// `z`, as the skin writes it.
    fn arc<T: SpanLocate>(radius: f64, sweep: T, z: f64) -> NurbsCurve3<T> {
        let at = T::from_f64;
        let a = Point2::new(at(radius * 0.3f64.cos()), at(radius * 0.3f64.sin()));
        let arc = Arc2 {
            centre: Point2::new(T::zero(), T::zero()),
            radius: at(radius),
            sweep,
        };
        let b = arc.point_from(a, T::one());
        segment_curve(SketchSegment::Arc { a, b, arc })
            .unwrap()
            .map_points(|p| Point3::new(p.x, p.y, at(z)))
    }

    /// The wall through `curves` at even parameters, through one weight.
    fn wall<T: SpanLocate>(curves: &[NurbsCurve3<T>]) -> NurbsSurface<T> {
        let degrees: Vec<usize> = curves.iter().map(NurbsCurve3::degree).collect();
        let strip = make_compatible(curves).unwrap();
        let held = one_weight(&strip, &degrees, EXACT_WALL_DEGREE)
            .unwrap()
            .unwrap();
        let last = curves.len() - 1;
        let params: Vec<T> = (0..=last)
            .map(|i| T::integer(i) / T::integer(last))
            .collect();
        skin_with(&held, last, &params, None, SectionWeights::OneRow).unwrap()
    }

    fn apart(a: &NurbsSurface<f64>, b: &NurbsSurface<f64>) -> f64 {
        let mut worst = 0.0f64;
        for i in 0..=24 {
            for j in 0..=8 {
                let (u, v) = (f64::from(i) / 24.0, f64::from(j) / 8.0);
                worst = worst.max(a.eval(u, v).distance(b.eval(u, v)));
            }
        }
        worst
    }

    /// **A corner is one stored point in every column of the wall that
    /// comes to it**, bit for bit, whatever arc stands across from it: the
    /// chart's side is collapsed only where its controls are one point. Red
    /// where the corner's row is multiplied out and divided again: a half
    /// circle's row is then two points an ulp apart, and the loft refuses.
    #[test]
    fn a_corner_is_one_stored_point_in_the_wall_that_comes_to_it() {
        let at = Point3::new(1.0 / 3.0, -0.7, 1.1);
        let bits = |p: Point3<f64>| p.to_array().map(f64::to_bits);
        for k in 1..=120 {
            let side = arc(2.0, 0.05 * f64::from(k), 0.0);
            let strip = [
                side.clone(),
                row(&RimCurve::Corner(at), &side).unwrap().into_owned(),
            ];
            let held = one_weight(&strip, &[side.degree(), 0], EXACT_WALL_DEGREE)
                .unwrap()
                .unwrap();
            assert!(
                held[1].control().iter().all(|&p| bits(p) == bits(at)),
                "an arc of {}: {:?}",
                0.05 * f64::from(k),
                held[1].control()
            );
        }
    }

    /// **A wall over a box has the form it has at a point**: two arcs whose
    /// angles differ are two weights whether each is a number or a bracket,
    /// and a line is none. No net holds a wide weight yet
    /// (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`),
    /// so the choice is asked alone. Red where a section's own weights are
    /// found by comparing them: over a box every section then has none, and
    /// the strip comes back as it was written.
    #[test]
    fn a_section_over_a_box_holds_its_own_weights() {
        fn firsts<T: SpanLocate>(at: impl Fn(f64) -> T) -> Vec<Option<usize>> {
            let section = |middle: Option<f64>| Spans {
                coords: vec![core::array::from_fn(|_| vec![T::zero(); 3])],
                weights: middle.map(|w| vec![vec![T::one(), at(w), T::one()]]),
            };
            let sections = [Some(0.8), None, Some(0.6), Some(0.9)].map(section);
            let exact = firsts_with(&sections, &[0, 1, 2, 3], &|a, b| a.same_in_every_channel(b));
            assert_eq!(
                exact,
                firsts_with(&sections, &[0, 1, 2, 3], &|a, b| a.same_structure(b))
            );
            exact
        }
        let point = firsts::<f64>(|w| w);
        assert_eq!(point, [Some(0), None, Some(2), Some(3)]);
        let wide = |w: f64| geom_core::Interval::from_bounds(w - 1e-3, w + 1e-3);
        assert_eq!(firsts(wide), point);
    }

    /// **Sections of one angle are one wall at an enclosure scalar too**,
    /// however many there are: each weight is a bracket a rounding wide, and no
    /// two are known to be one, yet over the whole of both the arcs are one but
    /// for that rounding. Sections that are copies of one row are one with
    /// nothing asked, at the degree of one. Red where the count that may be four
    /// angles refuses the strip.
    #[test]
    fn sections_of_one_angle_build_at_an_enclosure() {
        use geom_core::Interval;
        let params = [0.0, 0.25, 0.5, 0.75, 1.0].map(Interval::from_f64);
        let spread = Spread::of(&params, 3, None, Tol::witness()).unwrap();
        let curves: Vec<_> = (0..5)
            .map(|k| arc(1.0, Interval::from_f64(1.1), f64::from(k)))
            .collect();
        let strip = make_compatible(&curves).unwrap();
        let built = |held| {
            one_weight_within(&strip, &[2; 5], EXACT_WALL_DEGREE, &spread, held)
                .unwrap()
                .unwrap()
        };
        assert_eq!(built(SectionWeights::OneRow)[0].degree(), 2);
        let each = built(SectionWeights::Each);
        let at: Vec<f64> = vec![0.0, 0.25, 0.5, 0.75, 1.0];
        let point: Vec<_> = (0..5).map(|k| arc(1.0, 1.1, f64::from(k))).collect();
        let want = skin_with(&point, 3, &at, None, SectionWeights::Each).unwrap();
        let got = skin_with(&each, 3, &params, None, SectionWeights::OneRow).unwrap();
        for (u, v) in [(0.0, 0.3), (0.4, 0.5), (0.7, 0.9), (1.0, 1.0)] {
            let (p, q) = (
                got.eval(Interval::from_f64(u), Interval::from_f64(v)),
                want.eval(u, v),
            );
            for (held, x) in p.to_array().into_iter().zip(q.to_array()) {
                let (lo, hi) = held.structure_ends().unwrap().pair();
                assert!(
                    lo - 1e-12 <= x && x <= hi + 1e-12 && hi - lo < 1e-9,
                    "({u}, {v}): {x} in [{lo}, {hi}]"
                );
            }
        }
    }

    /// **The kind of wall is one for the whole box, or refused.** Four
    /// sections of three angles are within the limit at a point. Over a box
    /// the two equal ones are not known to be one, which would make four and
    /// pass it: undecided. Four angles that are apart pass it at either, and
    /// one symbol is one weight however wide. Red where the count with the
    /// most distinct weights is taken for the answer: the box then holds
    /// another surface than its members.
    #[test]
    fn a_kind_of_wall_that_hangs_on_an_unsure_count_refuses() {
        use geom_core::{Interval, ParamSymbol, Sym, SymBudget, sym::with_session};
        fn form<T: SpanLocate>(middles: [T; 4]) -> Result<bool, SkinError> {
            let sections = middles.map(|w| Spans {
                coords: vec![core::array::from_fn(|_| vec![T::zero(); 3])],
                weights: Some(vec![vec![T::one(), w, T::one()]]),
            });
            one_form(&sections, &[0, 1, 2, 3], &|count| {
                2 * count <= EXACT_WALL_DEGREE
            })
        }
        let (three, four) = ([0.8, 0.6, 0.8, 0.9], [0.8, 0.6, 0.7, 0.9]);
        assert!(matches!(form(three), Ok(true)));
        assert!(matches!(form(four), Ok(false)));
        let wide = |w: f64| Interval::from_bounds(w - 1e-3, w + 1e-3);
        let got = form(three.map(wide));
        assert!(matches!(got, Err(SkinError::WallFormUndecided)), "{got:?}");
        assert!(matches!(form(four.map(wide)), Ok(false)));
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 16,
        };
        let (got, _) = with_session(budget, || {
            let [a, b, _, c] = [0u8, 1, 2, 3].map(|k| {
                let w = three[usize::from(k)];
                let (lo, hi) = (w - 1e-3, w + 1e-3);
                Sym::param_over(ParamSymbol::new(0x5a0 + u64::from(k)), wide(w), lo, hi)
            });
            form([a, b, a, c])
        });
        assert!(matches!(got, Ok(true)), "one symbol is one weight: {got:?}");
    }

    /// The arc on the chord from `(1, −1)` to `(1, 1)`, bulging out of the
    /// square to its left, at height `z`: a loft's side between fixed
    /// corners.
    fn side(sweep: f64, z: f64) -> NurbsCurve3<f64> {
        let half = 0.5 * sweep;
        let a = Point2::new(1.0, -1.0);
        let arc = Arc2 {
            centre: Point2::new(1.0 - half.cos() / half.sin(), 0.0),
            radius: 1.0 / half.sin(),
            sweep,
        };
        let b = arc.point_from(a, 1.0);
        segment_curve(SketchSegment::Arc { a, b, arc })
            .unwrap()
            .map_points(|p| Point3::new(p.x, p.y, z))
    }

    /// The wall that the sections define, `Σ L_k(v)·P_k(u)`, with nothing of
    /// a wall's own net: each section by its own curve, each `L_k` as the
    /// interpolant of a one among zeros.
    fn defined(
        strip: &[NurbsCurve3<f64>],
        params: &[f64],
        v_degree: usize,
    ) -> impl Fn(f64, f64) -> Point3<f64> {
        let k = params.len();
        let rows: Vec<Vec<f64>> = (0..k)
            .map(|i| (0..k).map(|j| f64::from(u8::from(i == j))).collect())
            .collect();
        let (knots, basis) = interpolate_columns_in(params, v_degree, &rows).unwrap();
        let along: Vec<NurbsCurve3<f64>> = (0..k)
            .map(|i| {
                let net = basis
                    .iter()
                    .map(|row| Point3::new(row[i], 0.0, 0.0))
                    .collect();
                NurbsCurve3::new(knots.clone(), net, vec![1.0; k]).unwrap()
            })
            .collect();
        let strip = strip.to_vec();
        move |u, v| {
            let sum = strip.iter().zip(&along).fold(Vec3::zero(), |sum, (c, l)| {
                sum + (c.eval(u) - Point3::origin()) * l.eval(v).x
            });
            Point3::origin() + sum
        }
    }

    /// The farthest `wall` is measured from what its sections define.
    fn measured(
        wall: &NurbsSurface<f64>,
        strip: &[NurbsCurve3<f64>],
        params: &[f64],
        v_degree: usize,
    ) -> f64 {
        let defined = defined(strip, params, v_degree);
        let mut worst = 0.0_f64;
        for i in 0..=48 {
            for j in 0..=40 {
                let (u, v) = (f64::from(i) / 48.0, f64::from(j) / 40.0);
                worst = worst.max(wall.eval(u, v).distance(defined(u, v)));
            }
        }
        worst
    }

    /// **A rounding in one angle does not change the wall.** Four sections of
    /// three angles are at the limit, and a fourth angle passes it. Where it
    /// is the first one's but for its last bits, as when two sections compute
    /// one angle apart, the wall is still the one that the sections define;
    /// where the arc is three ε away it is a fourth angle, and the strip is
    /// past the limit. Red where the weights are counted bit for bit alone:
    /// one last bit then answers `None`, and the loft builds the other
    /// surface, up to 2.9e-2 away.
    #[test]
    fn a_rounding_in_one_angle_does_not_change_the_wall() {
        let tol = Tol::witness();
        let params = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
        let spread = Spread::of(&params, 3, None, tol).unwrap();
        for pose in [
            [60.0, 170.0, 110.0, 60.0],
            [90.0, 30.0, 60.0, 90.0],
            [30.0, 50.0, 40.0, 30.0],
        ] {
            let angles = pose.map(f64::to_radians);
            // The wall whose last angle is `last`, and how far it is from
            // what those sections define.
            let built = |last: f64| {
                let curves: Vec<_> = [angles[0], angles[1], angles[2], last]
                    .into_iter()
                    .zip(0u8..)
                    .map(|(t, z)| side(t, f64::from(z)))
                    .collect();
                let strip = make_compatible(&curves).unwrap();
                let held = one_weight_within(
                    &strip,
                    &[2; 4],
                    EXACT_WALL_DEGREE,
                    &spread,
                    SectionWeights::Each,
                )
                .unwrap()?;
                let wall = skin_with(&held, 3, &params, None, SectionWeights::OneRow).unwrap();
                let off = measured(&wall, &strip, &params, 3);
                Some((wall, off))
            };
            let bits = |n: usize| (0..n).fold(angles[0], |t, _| t.next_up());
            // The angle whose arc stands `by` farther out at its crown.
            let out = |by: f64| angles[0] + by * 4.0 * (0.25 * angles[0]).cos().powi(2);
            let (one, off) = built(angles[0]).expect("three angles are within the limit");
            assert!(off < 1e-13, "{pose:?}: {off:e}");
            for (what, last) in [("1 bit", bits(1)), ("4 bits", bits(4))] {
                let (wall, off) = built(last).unwrap_or_else(|| panic!("{pose:?}, {what}"));
                assert_eq!(wall.knot_values_u().degree(), one.knot_values_u().degree());
                assert!(
                    off < 1e-13,
                    "{pose:?}, {what}: {off:e} off its sections' wall"
                );
                let moved = apart(&wall, &one);
                assert!(moved < 1e-13, "{pose:?}, {what}: moved by {moved:e}");
            }
            for by in [0.05, 0.1, 0.25, 0.5] {
                if let Some((_, off)) = built(out(by * tol.eps())) {
                    assert!(off <= spread.within + 1e-13, "{pose:?}, {by} ε: {off:e}");
                } else {
                    assert!(
                        by > 0.1,
                        "{pose:?}: {by} ε is well within what a wall may take"
                    );
                }
            }
            assert!(
                built(out(3.0 * tol.eps())).is_none(),
                "{pose:?}: a fourth angle"
            );
        }
    }

    /// **The bound on a fitted wall holds**, over random counts of sections,
    /// spacings, radii and angles: no sampled point lies farther from what the
    /// sections define, and the bound is not idle. The nudges are far over ε,
    /// so what is measured is the fit and not its rounding. Red where a
    /// section's error is not multiplied by how far it reaches, or where one
    /// that gave way twice is charged for its last step alone.
    #[test]
    fn a_fitted_walls_bound_holds_over_random_lofts() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut draw = |lo: f64, hi: f64| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            #[allow(clippy::cast_precision_loss)]
            let unit = (seed >> 11) as f64 / (1u64 << 53) as f64;
            lo + (hi - lo) * unit
        };
        let (mut tight, mut fits) = (0.0_f64, 0);
        for case in 0..150 {
            let n = 5 + case % 6;
            let v_degree = 2 + case % 2;
            let mut params = vec![0.0];
            for _ in 1..n {
                let step = draw(0.15, 1.0);
                params.push(params.last().unwrap() + step);
            }
            let whole = *params.last().unwrap();
            params.iter_mut().for_each(|p| *p /= whole);
            params[n - 1] = 1.0;
            let base = [draw(0.4, 1.5), draw(0.4, 1.5)];
            let curves: Vec<_> = (0..n)
                .map(|k| {
                    let sweep = base[k % 2] + draw(-1e-4, 1e-4);
                    arc(draw(0.5, 1.5), sweep, 3.0 * params[k])
                })
                .collect();
            let strip = make_compatible(&curves).unwrap();
            let mut spread = Spread::of(&params, v_degree, None, Tol::witness()).unwrap();
            spread.within = 1.0;
            let Some(got) = fitted(
                &strip,
                &vec![2; n],
                EXACT_WALL_DEGREE,
                &spread,
                (0..n).collect(),
            )
            .unwrap() else {
                panic!("case {case}: nothing is fitted");
            };
            let wall =
                skin_with(&got.rows, v_degree, &params, None, SectionWeights::OneRow).unwrap();
            let off = measured(&wall, &strip, &params, v_degree);
            assert!(
                off <= got.off,
                "case {case}: {off:e} past the bound {:e}",
                got.off
            );
            tight = tight.max(off / got.off);
            fits += 1;
        }
        assert_eq!(fits, 150);
        assert!(
            tight > 0.2,
            "the bound is within five times the worst: {tight}"
        );
    }

    /// **Angles that are nearly one and carry derivatives refuse past the
    /// degree products are exact at**, and the same loft at plain numbers has
    /// its fit. Red where the strip answers `None`, for which the loft builds
    /// the wall through the weighted points: another surface.
    #[test]
    fn too_many_near_angles_with_derivatives_refuse() {
        let tol = Tol::witness();
        fn strip<T: SpanLocate>(n: usize, turn: &dyn Fn(usize) -> T) -> Vec<NurbsCurve3<T>> {
            let curves: Vec<_> = (0..n).map(|k| arc(1.0, turn(k), k as f64)).collect();
            make_compatible(&curves).unwrap()
        }
        let nudge = 1e-3 * tol.eps();
        for (n, builds) in [(27, true), (29, false)] {
            let at: Vec<f64> = (0..n).map(|k| k as f64 / (n - 1) as f64).collect();
            let value = |k: usize| 1.0 + nudge * k as f64;
            let plain = strip::<f64>(n, &value);
            let spread = Spread::of(&at, 1, None, tol).unwrap();
            let held = one_weight_within(
                &plain,
                &vec![2; n],
                EXACT_WALL_DEGREE,
                &spread,
                SectionWeights::Each,
            );
            assert!(matches!(held, Ok(Some(_))), "{n} at plain numbers");
            let dual = strip::<Dual64>(n, &|k| Dual64::new(value(k), k as f64));
            let held = one_weight_within(
                &dual,
                &vec![2; n],
                EXACT_WALL_DEGREE,
                &spread,
                SectionWeights::Each,
            );
            match held {
                Ok(Some(rows)) if builds => assert_eq!(rows[0].degree(), 2 * n),
                Err(SkinError::WallAnglesPastExact { limit: 56 }) if !builds => {}
                other => panic!("{n} at a dual: {:?}", other.map(|rows| rows.is_some())),
            }
        }
    }

    /// **A loft given from its other end is the same wall**, to what a wall
    /// may take from each end.
    #[test]
    fn a_fitted_wall_is_one_from_either_end() {
        let tol = Tol::witness();
        let params = [0.0, 0.2, 0.5, 0.6, 1.0];
        let nudge = 0.02 * tol.eps();
        let sweeps = [1.0, 0.7, 1.0 + nudge, 1.3, 0.7 - nudge];
        let build = |back: bool| {
            let mut curves: Vec<_> = (sweeps.iter().zip(params))
                .map(|(&t, v)| arc(1.0, t, 2.0 * v))
                .collect();
            let mut at: Vec<f64> = params.to_vec();
            if back {
                curves.reverse();
                at = at.iter().rev().map(|v| 1.0 - v).collect();
            }
            let strip = make_compatible(&curves).unwrap();
            let spread = Spread::of(&at, 3, None, tol).unwrap();
            let held = one_weight_within(
                &strip,
                &[2; 5],
                EXACT_WALL_DEGREE,
                &spread,
                SectionWeights::Each,
            )
            .unwrap()
            .expect("three angles but for a rounding");
            skin_with(&held, 3, &at, None, SectionWeights::OneRow).unwrap()
        };
        let (there, back) = (build(false), build(true));
        for i in 0..=24 {
            for j in 0..=24 {
                let (u, v) = (f64::from(i) / 24.0, f64::from(j) / 24.0);
                let gap = there.eval(u, v).distance(back.eval(u, 1.0 - v));
                assert!(gap <= tol.eps() + 1e-13, "at {u}, {v}: {gap:e}");
            }
        }
    }

    /// **How a section is written moves no point of a wall**, at given
    /// places of the sections: its weights doubled or tripled, or its arc
    /// cut at joints it does not need. Red where the wall interpolates
    /// weighted points: the same three rewritings move it by 1e-2 and more.
    #[test]
    fn a_wall_reads_no_sections_writing() {
        let plain = [arc(1.0, 1.0, 0.0), arc(1.4, 2.6, 1.0), arc(0.9, 1.0, 2.0)];
        let want = wall(&plain);
        let scaled = |by: f64| {
            let mut out = plain.clone();
            let c = &plain[1];
            out[1] = NurbsCurve3::new(
                c.knot_values().clone(),
                c.control().to_vec(),
                c.held_weights().iter().map(|w| by * w).collect(),
            )
            .unwrap();
            out
        };
        let cut = |at: &[f64]| {
            let mut out = plain.clone();
            for &u in at {
                out[2] = out[2].insert_knot(u, 2).unwrap();
            }
            out
        };
        for (what, curves) in [
            ("weights doubled", scaled(2.0)),
            ("weights tripled", scaled(3.0)),
            ("cut at a half", cut(&[0.5])),
            ("cut at thirds", cut(&[1.0 / 3.0, 2.0 / 3.0])),
        ] {
            let off = apart(&wall(&curves), &want);
            assert!(off < 2e-14, "{what}: the wall moves by {off:e}");
        }
    }

    /// **A wall's derivative is its sections' own**, where two sections have
    /// one angle and only one of them is moving. At the value their weights
    /// are one; the derivative of the common form of the lower degree is not
    /// the wall's, so the dual writes the wall over both weights. Against
    /// central differences of the `f64` walls.
    #[test]
    fn a_dual_wall_carries_the_derivative_of_one_of_two_equal_angles() {
        let at = |x: f64| wall(&[arc(1.0, 1.0 + x, 0.0), arc(1.4, 1.0, 1.0)]);
        let dual = wall(&[
            arc(1.0, Dual64::variable(1.0), 0.0),
            arc(1.4, Dual64::constant(1.0), 1.0),
        ]);
        assert_eq!(at(0.0).knot_values_u().degree(), 2);
        assert_eq!(dual.knot_values_u().degree(), 4);
        let h = 1e-6;
        let (up, down) = (at(h), at(-h));
        for i in 0..=8 {
            for j in 0..=4 {
                let (u, v) = (f64::from(i) / 8.0, f64::from(j) / 4.0);
                let got = dual.eval(Dual64::constant(u), Dual64::constant(v));
                assert!(
                    Point3::new(got.x.value, got.y.value, got.z.value).distance(at(0.0).eval(u, v))
                        < 1e-14
                );
                let want = (up.eval(u, v) - down.eval(u, v)) * (0.5 / h);
                let off = Vec3::new(got.x.deriv, got.y.deriv, got.z.deriv) - want;
                assert!(off.norm() < 1e-8, "({u}, {v}): {off:?}");
            }
        }
    }

    /// **One wall over arcs of three sub-arcs and two is a function of the
    /// angle, in the sections' scalar**: at `Sym`, with the first arc's
    /// angle a parameter, the common weight and every pole re-value to the
    /// `f64` wall's at another angle. Its joints stand at `1/3`, `1/2` and
    /// `2/3`, so the weight, the factor that smooths it there and both arcs'
    /// cuts inside their sub-arcs are all in the net.
    #[test]
    fn a_wall_over_unlike_arcs_is_a_function_of_the_angle() {
        use geom_core::sym::revalue::revalue;
        use geom_core::sym::with_session;
        use geom_core::{ParamSymbol, Sym, SymBudget};
        type S = Sym<f64>;
        let (t0, t1) = (4.4, 4.5);
        let symbol = ParamSymbol::new(0x3a1);
        let want = wall(&[arc(1.0, t1, 0.0), arc(1.3, 3.0, 1.0)]);
        assert_eq!(want.knot_values_u().degree(), 5);
        let at_t1 = |s: ParamSymbol| (s == symbol).then_some(t1);
        let near = |got: S, want: f64| {
            revalue(got.node(), &at_t1).is_some_and(|g| (g - want).abs() <= 1e-12)
        };
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let ((), _) = with_session(budget, || {
            let sym = wall(&[
                arc(1.0, S::param(symbol, t0), 0.0),
                arc(1.3, S::from_f64(3.0), 1.0),
            ]);
            assert_eq!(sym.held_weights().len(), want.weights().len());
            for (i, (&got, &w)) in sym.held_weights().iter().zip(want.weights()).enumerate() {
                assert!(near(got, w), "weight {i} is not {w} at the other angle");
            }
            for (i, (got, p)) in sym.control().iter().zip(want.control()).enumerate() {
                assert!(
                    near(got.x, p.x) && near(got.y, p.y) && near(got.z, p.z),
                    "pole {i} is not {p:?} at the other angle"
                );
            }
        });
    }

    /// **The limit is one number, read off the sections**: three angles, one
    /// of them in two pieces, are at it, and a line beside them is past it.
    #[test]
    fn the_limit_counts_angles_joints_and_lines() {
        let line = line_net(Point2::new(1.0, 0.0), Point2::new(0.0, 1.0), 1.0).unwrap();
        let degree = |curves: &[NurbsCurve3<f64>]| {
            let degrees: Vec<usize> = curves.iter().map(NurbsCurve3::degree).collect();
            one_weight(
                &make_compatible(curves).unwrap(),
                &degrees,
                EXACT_WALL_DEGREE,
            )
            .unwrap()
            .map(|c| c[0].degree())
        };
        let (a, b, wide) = (arc(1.0, 0.7, 0.0), arc(1.0, 0.9, 1.0), arc(1.0, 2.6, 2.0));
        assert_eq!(degree(&[line.clone(), line.clone()]), Some(1));
        assert_eq!(degree(&[a.clone(), a.clone()]), Some(2));
        assert_eq!(degree(&[a.clone(), line.clone()]), Some(3));
        assert_eq!(degree(&[wide.clone(), wide.clone()]), Some(3));
        assert_eq!(degree(&[a.clone(), b.clone(), wide.clone()]), Some(7));
        assert_eq!(degree(&[a, b, wide, line]), None);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod section_weight_tests {
    use super::*;
    use geom_core::Interval;

    /// **A slab from an arc to a corner holds the arc's one row of weights,
    /// and one between two arcs only where they are copies of one**: two
    /// arcs' equal brackets do not show it. *Breaks if* a corner's row is
    /// taken for a section of its own, or two sections' weights for one row
    /// by their brackets.
    #[test]
    fn a_slab_says_its_weights_are_one_row_where_they_were_copied() {
        let at = |x: f64, y: f64| Point2::new(x, y).map(Interval::from_f64);
        let (a, b) = (at(1.0, 0.0), at(0.0, 1.0));
        let zero = Interval::from_f64(0.0);
        let drawn =
            profile::test_support::bulge_loop(vec![(a, Interval::from_f64(0.4)), (b, zero)]);
        let profile::Segment::Arc(arc) = drawn.segments()[0] else {
            panic!("a bulge is an arc")
        };
        let arc = segment_curve(SketchSegment::Arc { a, b, arc }).unwrap();
        let up = Vec3::unit_z().map(Interval::from_f64);
        let side = || RimCurve::Side(arc.clone());
        let above = || RimCurve::Side(arc.map_points(|p| p + up));
        let corner = || RimCurve::Corner(Point3::new(0.0, 0.0, 1.0).map(Interval::from_f64));
        for (pair, held, one) in [
            ([side(), corner()], SectionWeights::Each, true),
            ([corner(), side()], SectionWeights::Each, true),
            ([side(), above()], SectionWeights::Each, false),
            ([side(), above()], SectionWeights::OneRow, true),
        ] {
            let slab = section_slab(&pair, None, held).unwrap();
            assert!(
                slab.point_weights().is_none(),
                "an arc's weight is an interval"
            );
            assert_eq!(slab.weights_constant().v, one, "{pair:?}, held as {held:?}");
        }
    }
}
